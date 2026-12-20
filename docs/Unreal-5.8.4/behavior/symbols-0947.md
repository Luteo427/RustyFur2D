# Записи 946001–947000

[По модулям](README.md) · [Предыдущий том](symbols-0946.md) · [Следующий том](symbols-0948.md)

<a id="sym-946001"></a>

## DirectoryWatcher::FTimeLimit::FTimeLimit

Source/Developer/DirectoryWatcher/Public/FileCacheUtilities.h, строка 86 · function

```
DirectoryWatcher::FTimeLimit::FTimeLimit()
```

AST · строки 86–86

```
86 Инициализирует — : Delay(-1)
86 Вызывает Reset()
```

<a id="sym-946002"></a>

## DirectoryWatcher::FTimeLimit::FTimeLimit

Source/Developer/DirectoryWatcher/Public/FileCacheUtilities.h, строка 89 · function

```
DirectoryWatcher::FTimeLimit::FTimeLimit(float NumSeconds)
```

AST · строки 89–89

```
89 Инициализирует — : Delay(NumSeconds)
89 Вызывает Reset()
```

<a id="sym-946003"></a>

## DirectoryWatcher::FTimeLimit::IsValid

Source/Developer/DirectoryWatcher/Public/FileCacheUtilities.h, строка 92 · function

```
bool DirectoryWatcher::FTimeLimit::IsValid() const
```

Результат определяет оператор != для левого операнда Delay и правого операнда -1.

AST · строки 92–92

```
92 Возвращает Delay != -1
```

<a id="sym-946004"></a>

## DirectoryWatcher::FTimeLimit::Exceeded

Source/Developer/DirectoryWatcher/Public/FileCacheUtilities.h, строка 95 · function

```
bool DirectoryWatcher::FTimeLimit::Exceeded() const
```

AST · строки 95–95

```
95 Возвращает IsValid() && FPlatformTime::Seconds() >= StartTime + Delay
```

<a id="sym-946005"></a>

## DirectoryWatcher::FTimeLimit::Reset

Source/Developer/DirectoryWatcher/Public/FileCacheUtilities.h, строка 98 · function

```
void DirectoryWatcher::FTimeLimit::Reset()
```

AST · строки 98–98

```
98 Записывает в StartTime значение FPlatformTime::Seconds()
```

<a id="sym-946006"></a>

## DirectoryWatcher::IMatchRule::Serialize

Source/Developer/DirectoryWatcher/Public/FileCacheUtilities.h, строка 113 · prototype

```
void DirectoryWatcher::IMatchRule::Serialize(FArchive & Ar)
```

Явное объявление · строки 113–113

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-946007"></a>

## DirectoryWatcher::IMatchRule::IsFileApplicable

Source/Developer/DirectoryWatcher/Public/FileCacheUtilities.h, строка 116 · prototype

```
TOptional<bool> DirectoryWatcher::IMatchRule::IsFileApplicable(const TCHAR * Filename) const
```

Явное объявление · строки 116–116

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-946008"></a>

## DirectoryWatcher::FMatchRules::FMatchRules

Source/Developer/DirectoryWatcher/Public/FileCacheUtilities.h, строка 122 · function

```
DirectoryWatcher::FMatchRules::FMatchRules()
```

AST · строки 122–122

```
122 Инициализирует — : bDefaultIncludeState(true)
122 Пустое тело функции.
```

<a id="sym-946009"></a>

## DirectoryWatcher::FMatchRules::AddWildcardRule

Source/Developer/DirectoryWatcher/Public/FileCacheUtilities.h, строка 125 · prototype

```
void DirectoryWatcher::FMatchRules::AddWildcardRule(const FWildcardString & WildcardString,bool bInclude)
```

[Разбор связанной реализации](symbols-0946.md#sym-945776)

Комментарий исходника

```
Specify a wildcard match to include or exclude
```

<a id="sym-946010"></a>

## DirectoryWatcher::FMatchRules::SetApplicableExtensions

Source/Developer/DirectoryWatcher/Public/FileCacheUtilities.h, строка 128 · prototype

```
void DirectoryWatcher::FMatchRules::SetApplicableExtensions(const FString & InExtensions)
```

[Разбор связанной реализации](symbols-0946.md#sym-945777)

Комментарий исходника

```
Specify a set of applicable extensions, ; separated. Provided as an optimization to early-out on files we're not interested in.
```

<a id="sym-946011"></a>

## DirectoryWatcher::FMatchRules::IsFileApplicable

Source/Developer/DirectoryWatcher/Public/FileCacheUtilities.h, строка 131 · prototype

```
bool DirectoryWatcher::FMatchRules::IsFileApplicable(const TCHAR * Filename) const
```

[Разбор связанной реализации](symbols-0946.md#sym-945779)

Комментарий исходника

```
Check whether the specified file is applicable based on these rules or not
```

<a id="sym-946012"></a>

## DirectoryWatcher::operator <<

Source/Developer/DirectoryWatcher/Public/FileCacheUtilities.h, строка 133 · function

```
void DirectoryWatcher::operator <<(FArchive & Ar,FMatchRules & Rules)
```

AST · строки 133–138

```
135 Операция — Ar << Rules.bDefaultIncludeState
136 Операция — Ar << Rules.ApplicableExtensions
137 Операция — Ar << Rules.Impls
```

<a id="sym-946013"></a>

## DirectoryWatcher::FMatchRules::FMatchRule::Serialize

Source/Developer/DirectoryWatcher/Public/FileCacheUtilities.h, строка 152 · prototype

```
void DirectoryWatcher::FMatchRules::FMatchRule::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0946.md#sym-945778)

<a id="sym-946014"></a>

## DirectoryWatcher::FMatchRules::operator <<

Source/Developer/DirectoryWatcher/Public/FileCacheUtilities.h, строка 153 · function

```
void DirectoryWatcher::FMatchRules::operator <<(FArchive & Ar,FMatchRule & Rule)
```

Передаёт управление Rule.Serialize с аргументами Ar. Сам вызов записан как отдельная инструкция.

AST · строки 153–156

```
155 Вызывает Rule.Serialize(Ar)
```

<a id="sym-946015"></a>

## FFileChangeData::FFileChangeData

Source/Developer/DirectoryWatcher/Public/IDirectoryWatcher.h, строка 19 · function

```
FFileChangeData::FFileChangeData(const FString & InFilename,EFileChangeAction InAction)
```

AST · строки 19–24

```
20 Инициализирует — : Filename(InFilename) , Action(InAction)
23 Вызывает FPaths::MakeStandardFilename(Filename)
```

<a id="sym-946016"></a>

## IDirectoryWatcher::DECLARE_DELEGATE_OneParam

Source/Developer/DirectoryWatcher/Public/IDirectoryWatcher.h, строка 59 · prototype

```
IDirectoryWatcher::DECLARE_DELEGATE_OneParam(FDirectoryChanged,const TArray<struct FFileChangeData> &)
```

Явное объявление · строки 59–59

```
Объявляет одноадресный делегат. Аргументы объявления — (FDirectoryChanged,const TArray<struct FFileChangeData> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-946017"></a>

## IDirectoryWatcher::~IDirectoryWatcher

Source/Developer/DirectoryWatcher/Public/IDirectoryWatcher.h, строка 62 · prototype

```
IDirectoryWatcher::~IDirectoryWatcher()
```

Явное объявление · строки 62–62

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-946018"></a>

## IDirectoryWatcher::RegisterDirectoryChangedCallback_Handle

Source/Developer/DirectoryWatcher/Public/IDirectoryWatcher.h, строка 72 · prototype

```
bool IDirectoryWatcher::RegisterDirectoryChangedCallback_Handle(const FString & Directory,const FDirectoryChanged & InDelegate,FDelegateHandle & OutHandle,uint32 Flags=0)
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-946019"></a>

## IDirectoryWatcher::UnregisterDirectoryChangedCallback_Handle

Source/Developer/DirectoryWatcher/Public/IDirectoryWatcher.h, строка 80 · prototype

```
bool IDirectoryWatcher::UnregisterDirectoryChangedCallback_Handle(const FString & Directory,FDelegateHandle InHandle)
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-946020"></a>

## IDirectoryWatcher::Tick

Source/Developer/DirectoryWatcher/Public/IDirectoryWatcher.h, строка 85 · function

```
void IDirectoryWatcher::Tick(float DeltaSeconds)
```

AST · строки 85–87

```
86 Пустое тело функции.
```

<a id="sym-946021"></a>

## IDirectoryWatcher::DumpStats

Source/Developer/DirectoryWatcher/Public/IDirectoryWatcher.h, строка 92 · function

```
bool IDirectoryWatcher::DumpStats()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 92–95

```
94 Возвращает false
```

<a id="sym-946022"></a>

## FDistributedBuildTask::FDistributedBuildTask

Source/Developer/DistributedBuildInterface/Public/DistributedBuildControllerInterface.h, строка 55 · function

```
FDistributedBuildTask::FDistributedBuildTask(uint32 ID,const FTaskCommandData & CommandData,TPromise<FDistributedBuildTaskResult> && Promise)
```

AST · строки 55–60

```
56 Инициализирует — : ID(ID) , CommandData(CommandData) , Promise(MoveTemp(Promise))
59 Пустое тело функции.
```

<a id="sym-946023"></a>

## FDistributedBuildTask::Cancel

Source/Developer/DistributedBuildInterface/Public/DistributedBuildControllerInterface.h, строка 63 · function

```
void FDistributedBuildTask::Cancel()
```

AST · строки 63–69

```
65 Объявляет — FDistributedBuildTaskResult Result;
66 Записывает в Result.ReturnCode значение 0
67 Записывает в Result.bCompleted значение false
68 Вызывает Promise.SetValue(Result)
```

<a id="sym-946024"></a>

## FDistributedBuildTask::Finalize

Source/Developer/DistributedBuildInterface/Public/DistributedBuildControllerInterface.h, строка 72 · function

```
void FDistributedBuildTask::Finalize(int32 InReturnCode,TArray<uint8> && OutputData={})
```

AST · строки 72–79

```
74 Объявляет — FDistributedBuildTaskResult Result;
75 Записывает в Result.ReturnCode значение InReturnCode
76 Записывает в Result.bCompleted значение true
77 Записывает в Result.OutputData значение MoveTemp(OutputData)
78 Вызывает Promise.SetValue(Result)
```

<a id="sym-946025"></a>

## IDistributedBuildController::SupportsDynamicReloading

Source/Developer/DistributedBuildInterface/Public/DistributedBuildControllerInterface.h, строка 91 · function

```
bool IDistributedBuildController::SupportsDynamicReloading()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 91–91

```
91 Возвращает false
```

<a id="sym-946026"></a>

## IDistributedBuildController::SupportsLocalWorkers

Source/Developer/DistributedBuildInterface/Public/DistributedBuildControllerInterface.h, строка 94 · function

```
bool IDistributedBuildController::SupportsLocalWorkers()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 94–94

```
94 Возвращает false
```

<a id="sym-946027"></a>

## IDistributedBuildController::RequiresRelativePaths

Source/Developer/DistributedBuildInterface/Public/DistributedBuildControllerInterface.h, строка 96 · function

```
bool IDistributedBuildController::RequiresRelativePaths()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 96–96

```
96 Возвращает false
```

<a id="sym-946028"></a>

## IDistributedBuildController::SupportsVirtualFiles

Source/Developer/DistributedBuildInterface/Public/DistributedBuildControllerInterface.h, строка 100 · function

```
bool IDistributedBuildController::SupportsVirtualFiles() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 100–100

```
100 Возвращает false
```

<a id="sym-946029"></a>

## IDistributedBuildController::SetMaxLocalWorkers

Source/Developer/DistributedBuildInterface/Public/DistributedBuildControllerInterface.h, строка 103 · function

```
void IDistributedBuildController::SetMaxLocalWorkers(int32 InMaxNumLocalWorkers)
```

AST · строки 103–103

```
103 Пустое тело функции.
```

<a id="sym-946030"></a>

## IDistributedBuildController::InitializeController

Source/Developer/DistributedBuildInterface/Public/DistributedBuildControllerInterface.h, строка 105 · prototype

```
void IDistributedBuildController::InitializeController()
```

Явное объявление · строки 105–105

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-946031"></a>

## IDistributedBuildController::IsSupported

Source/Developer/DistributedBuildInterface/Public/DistributedBuildControllerInterface.h, строка 108 · prototype

```
bool IDistributedBuildController::IsSupported()
```

Явное объявление · строки 108–108

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-946032"></a>

## IDistributedBuildController::GetName

Source/Developer/DistributedBuildInterface/Public/DistributedBuildControllerInterface.h, строка 111 · prototype

```
const FString IDistributedBuildController::GetName()
```

Явное объявление · строки 111–111

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-946033"></a>

## IDistributedBuildController::RemapPath

Source/Developer/DistributedBuildInterface/Public/DistributedBuildControllerInterface.h, строка 113 · function

```
FString IDistributedBuildController::RemapPath(const FString & SourcePath) const
```

AST · строки 113–113

```
113 Возвращает SourcePath
```

<a id="sym-946034"></a>

## IDistributedBuildController::Tick

Source/Developer/DistributedBuildInterface/Public/DistributedBuildControllerInterface.h, строка 115 · function

```
void IDistributedBuildController::Tick(float DeltaSeconds)
```

AST · строки 115–115

```
115 Пустое тело функции.
```

<a id="sym-946035"></a>

## IDistributedBuildController::CreateUniqueFilePath

Source/Developer/DistributedBuildInterface/Public/DistributedBuildControllerInterface.h, строка 118 · prototype

```
FString IDistributedBuildController::CreateUniqueFilePath()
```

Явное объявление · строки 118–118

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-946036"></a>

## IDistributedBuildController::PollStats

Source/Developer/DistributedBuildInterface/Public/DistributedBuildControllerInterface.h, строка 121 · function

```
bool IDistributedBuildController::PollStats(FDistributedBuildStats & OutStats)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 121–121

```
121 Возвращает false
```

<a id="sym-946037"></a>

## IDistributedBuildController::EnqueueTask

Source/Developer/DistributedBuildInterface/Public/DistributedBuildControllerInterface.h, строка 124 · prototype

```
TFuture<FDistributedBuildTaskResult> IDistributedBuildController::EnqueueTask(const FTaskCommandData & CommandData)
```

Явное объявление · строки 124–124

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-946038"></a>

## IDistributedBuildController::GetModularFeatureType

Source/Developer/DistributedBuildInterface/Public/DistributedBuildControllerInterface.h, строка 126 · function

```
const FName & IDistributedBuildController::GetModularFeatureType()
```

Границы Ctags · строки 126–130

```
128 Объявляет — static FName FeatureTypeName = FName(TEXT("DistributedBuildController"));
129 Возвращает FeatureTypeName
```

<a id="sym-946039"></a>

## UDrawPrimitiveDebuggerUserSettings::SetFontSize

Source/Developer/DrawPrimitiveDebugger/Private/DrawPrimitiveDebuggerConfig.cpp, строка 8 · function

```
void UDrawPrimitiveDebuggerUserSettings::SetFontSize(const int32 InFontSize)
```

AST · строки 8–16

```
10 Объявляет — UDrawPrimitiveDebuggerUserSettings* Settings = GetMutableDefault<UDrawPrimitiveDebuggerUserSettings>();
11 Записывает в Settings->FontSize значение FMath::Clamp(InFontSize, 1, 100)
13 Объявляет — const FString ConfigFileName = Settings->GetProjectUserConfigFilename();
14 Вызывает GConfig->SetInt(TEXT("/Script/DrawPrimitiveDebugger.DrawPrimitiveDebuggerUserSettings"), TEXT("FontSize"), Settings->FontSize, *ConfigFileName)
15 Вызывает GConfig->Flush(false)
```

<a id="sym-946040"></a>

## __anonea4090620102

Source/Developer/DrawPrimitiveDebugger/Private/DrawPrimitiveDebuggerModule.cpp, строка 18 · function

```
__anonea4090620102()
```

Лямбда AST · строки 18–18

```
18 Захват лямбды — []
18 Вызывает IDrawPrimitiveDebugger::Get().OpenDebugWindow()
```

<a id="sym-946041"></a>

## DEFINE_LOG_CATEGORY

Source/Developer/DrawPrimitiveDebugger/Private/DrawPrimitiveDebuggerModule.cpp, строка 12 · prototype

```
DEFINE_LOG_CATEGORY(LogDrawPrimitiveDebugger)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-946042"></a>

## __anonea4090620202

Source/Developer/DrawPrimitiveDebugger/Private/DrawPrimitiveDebuggerModule.cpp, строка 33 · function

```
__anonea4090620202()
```

Лямбда AST · строки 33–33

```
33 Захват лямбды — []
33 Вызывает IDrawPrimitiveDebugger::Get().CaptureSingleFrame()
```

<a id="sym-946043"></a>

## FDrawPrimitiveDebuggerModule::StartupModule

Source/Developer/DrawPrimitiveDebugger/Private/DrawPrimitiveDebuggerModule.cpp, строка 40 · prototype

```
void FDrawPrimitiveDebuggerModule::StartupModule()
```

Реализация для этой записи пока не установлена.

<a id="sym-946044"></a>

## FDrawPrimitiveDebuggerModule::ShutdownModule

Source/Developer/DrawPrimitiveDebugger/Private/DrawPrimitiveDebuggerModule.cpp, строка 41 · prototype

```
void FDrawPrimitiveDebuggerModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0947.md#sym-946059)

<a id="sym-946045"></a>

## FDrawPrimitiveDebuggerModule::CaptureSingleFrame

Source/Developer/DrawPrimitiveDebugger/Private/DrawPrimitiveDebuggerModule.cpp, строка 43 · prototype

```
void FDrawPrimitiveDebuggerModule::CaptureSingleFrame()
```

[Разбор связанной реализации](symbols-0947.md#sym-946060)

<a id="sym-946046"></a>

## FDrawPrimitiveDebuggerModule::IsLiveCaptureEnabled

Source/Developer/DrawPrimitiveDebugger/Private/DrawPrimitiveDebuggerModule.cpp, строка 44 · prototype

```
bool FDrawPrimitiveDebuggerModule::IsLiveCaptureEnabled() const
```

[Разбор связанной реализации](symbols-0947.md#sym-946061)

<a id="sym-946047"></a>

## FDrawPrimitiveDebuggerModule::EnableLiveCapture

Source/Developer/DrawPrimitiveDebugger/Private/DrawPrimitiveDebuggerModule.cpp, строка 45 · prototype

```
void FDrawPrimitiveDebuggerModule::EnableLiveCapture()
```

[Разбор связанной реализации](symbols-0947.md#sym-946062)

<a id="sym-946048"></a>

## FDrawPrimitiveDebuggerModule::DisableLiveCapture

Source/Developer/DrawPrimitiveDebugger/Private/DrawPrimitiveDebuggerModule.cpp, строка 46 · prototype

```
void FDrawPrimitiveDebuggerModule::DisableLiveCapture()
```

[Разбор связанной реализации](symbols-0947.md#sym-946063)

<a id="sym-946049"></a>

## FDrawPrimitiveDebuggerModule::DiscardCaptureData

Source/Developer/DrawPrimitiveDebugger/Private/DrawPrimitiveDebuggerModule.cpp, строка 47 · prototype

```
void FDrawPrimitiveDebuggerModule::DiscardCaptureData()
```

[Разбор связанной реализации](symbols-0947.md#sym-946064)

<a id="sym-946050"></a>

## FDrawPrimitiveDebuggerModule::OpenDebugWindow

Source/Developer/DrawPrimitiveDebugger/Private/DrawPrimitiveDebuggerModule.cpp, строка 48 · prototype

```
void FDrawPrimitiveDebuggerModule::OpenDebugWindow()
```

[Разбор связанной реализации](symbols-0947.md#sym-946066)

<a id="sym-946051"></a>

## FDrawPrimitiveDebuggerModule::CloseDebugWindow

Source/Developer/DrawPrimitiveDebugger/Private/DrawPrimitiveDebuggerModule.cpp, строка 49 · prototype

```
void FDrawPrimitiveDebuggerModule::CloseDebugWindow()
```

[Разбор связанной реализации](symbols-0947.md#sym-946067)

<a id="sym-946052"></a>

## FDrawPrimitiveDebuggerModule::GetViewDebugInfo

Source/Developer/DrawPrimitiveDebugger/Private/DrawPrimitiveDebuggerModule.cpp, строка 51 · prototype

```
const FViewDebugInfo & FDrawPrimitiveDebuggerModule::GetViewDebugInfo()
```

[Разбор связанной реализации](symbols-0947.md#sym-946065)

<a id="sym-946053"></a>

## FDrawPrimitiveDebuggerModule::MakeDrawPrimitiveDebuggerTab

Source/Developer/DrawPrimitiveDebugger/Private/DrawPrimitiveDebuggerModule.cpp, строка 63 · prototype

```
TSharedRef<SDockTab> FDrawPrimitiveDebuggerModule::MakeDrawPrimitiveDebuggerTab(const FSpawnTabArgs &)
```

[Разбор связанной реализации](symbols-0947.md#sym-946068)

<a id="sym-946054"></a>

## FDrawPrimitiveDebuggerModule::OnTabClosed

Source/Developer/DrawPrimitiveDebugger/Private/DrawPrimitiveDebuggerModule.cpp, строка 65 · prototype

```
void FDrawPrimitiveDebuggerModule::OnTabClosed(TSharedRef<SDockTab> Tab)
```

[Разбор связанной реализации](symbols-0947.md#sym-946069)

<a id="sym-946055"></a>

## FDrawPrimitiveDebuggerModule::OnUpdateViewInformation

Source/Developer/DrawPrimitiveDebugger/Private/DrawPrimitiveDebuggerModule.cpp, строка 67 · prototype

```
void FDrawPrimitiveDebuggerModule::OnUpdateViewInformation()
```

[Разбор связанной реализации](symbols-0947.md#sym-946070)

<a id="sym-946056"></a>

## FDrawPrimitiveDebuggerModule::HandleWorldDestroyed

Source/Developer/DrawPrimitiveDebugger/Private/DrawPrimitiveDebuggerModule.cpp, строка 69 · prototype

```
void FDrawPrimitiveDebuggerModule::HandleWorldDestroyed(UWorld * World)
```

[Разбор связанной реализации](symbols-0947.md#sym-946071)

<a id="sym-946057"></a>

## FDrawPrimitiveDebuggerModule::HandleWorldAdded

Source/Developer/DrawPrimitiveDebugger/Private/DrawPrimitiveDebuggerModule.cpp, строка 70 · prototype

```
void FDrawPrimitiveDebuggerModule::HandleWorldAdded(UWorld * World)
```

[Разбор связанной реализации](symbols-0947.md#sym-946072)

<a id="sym-946058"></a>

## IMPLEMENT_MODULE

Source/Developer/DrawPrimitiveDebugger/Private/DrawPrimitiveDebuggerModule.cpp, строка 74 · function

```
IMPLEMENT_MODULE(FDrawPrimitiveDebuggerModule,DrawPrimitiveDebugger)
```

Границы Ctags · строки 74–83

```
78 Записывает в bLiveCaptureEnabled значение false
79 Ветка препроцессора — #if WITH_PRIMITIVE_DEBUGGER
80   Записывает в UpdateDelegateHandle значение FViewDebugInfo::Instance.AddUpdateHandler(this, &FDrawPrimitiveDebuggerModule::OnUpdateViewInformation)
81   Вызывает FGlobalTabmanager::Get()->RegisterNomadTabSpawner("Primitive Debugger", FOnSpawnTab::CreateRaw(this, &FDrawPrimitiveDebuggerModule::MakeDrawPrimitiveDebuggerTab) )
```

<a id="sym-946059"></a>

## FDrawPrimitiveDebuggerModule::ShutdownModule

Source/Developer/DrawPrimitiveDebugger/Private/DrawPrimitiveDebuggerModule.cpp, строка 85 · function

```
void FDrawPrimitiveDebuggerModule::ShutdownModule()
```

AST · строки 85–90

```
87 Ветка препроцессора — #if WITH_PRIMITIVE_DEBUGGER
88   Вызывает FViewDebugInfo::Instance.RemoveUpdateHandler(UpdateDelegateHandle)
```

<a id="sym-946060"></a>

## FDrawPrimitiveDebuggerModule::CaptureSingleFrame

Source/Developer/DrawPrimitiveDebugger/Private/DrawPrimitiveDebuggerModule.cpp, строка 92 · function

```
void FDrawPrimitiveDebuggerModule::CaptureSingleFrame()
```

AST · строки 92–98

```
94 Ветка препроцессора — #if WITH_PRIMITIVE_DEBUGGER
95   Вызывает UE_LOGF(LogDrawPrimitiveDebugger, Log, "Collecting a single frame graphics data capture")
96   Вызывает FViewDebugInfo::Instance.CaptureNextFrame()
```

<a id="sym-946061"></a>

## FDrawPrimitiveDebuggerModule::IsLiveCaptureEnabled

Source/Developer/DrawPrimitiveDebugger/Private/DrawPrimitiveDebuggerModule.cpp, строка 100 · function

```
bool FDrawPrimitiveDebuggerModule::IsLiveCaptureEnabled() const
```

AST · строки 100–103

```
102 Возвращает bLiveCaptureEnabled
```

<a id="sym-946062"></a>

## FDrawPrimitiveDebuggerModule::EnableLiveCapture

Source/Developer/DrawPrimitiveDebugger/Private/DrawPrimitiveDebuggerModule.cpp, строка 105 · function

```
void FDrawPrimitiveDebuggerModule::EnableLiveCapture()
```

AST · строки 105–115

```
107 Ветка препроцессора — #if WITH_PRIMITIVE_DEBUGGER
108   Если (!bLiveCaptureEnabled)
110     Вызывает UE_LOGF(LogDrawPrimitiveDebugger, Log, "Enabling live graphics data capture")
111     Записывает в bLiveCaptureEnabled значение true
112     Вызывает FViewDebugInfo::Instance.EnableLiveCapture()
```

<a id="sym-946063"></a>

## FDrawPrimitiveDebuggerModule::DisableLiveCapture

Source/Developer/DrawPrimitiveDebugger/Private/DrawPrimitiveDebuggerModule.cpp, строка 117 · function

```
void FDrawPrimitiveDebuggerModule::DisableLiveCapture()
```

AST · строки 117–127

```
119 Ветка препроцессора — #if WITH_PRIMITIVE_DEBUGGER
120   Если (bLiveCaptureEnabled)
122     Вызывает UE_LOGF(LogDrawPrimitiveDebugger, Log, "Disabling live graphics data capture")
123     Записывает в bLiveCaptureEnabled значение false
124     Вызывает FViewDebugInfo::Instance.DisableLiveCapture()
```

<a id="sym-946064"></a>

## FDrawPrimitiveDebuggerModule::DiscardCaptureData

Source/Developer/DrawPrimitiveDebugger/Private/DrawPrimitiveDebuggerModule.cpp, строка 129 · function

```
void FDrawPrimitiveDebuggerModule::DiscardCaptureData()
```

AST · строки 129–135

```
131 Ветка препроцессора — #if WITH_PRIMITIVE_DEBUGGER
132   Вызывает UE_LOGF(LogDrawPrimitiveDebugger, Log, "Clearing the captured graphics data from the Primitive Debugger")
133   Вызывает FViewDebugInfo::Instance.ClearCaptureData()
```

<a id="sym-946065"></a>

## FDrawPrimitiveDebuggerModule::GetViewDebugInfo

Source/Developer/DrawPrimitiveDebugger/Private/DrawPrimitiveDebuggerModule.cpp, строка 138 · function

```
const FViewDebugInfo & FDrawPrimitiveDebuggerModule::GetViewDebugInfo()
```

Возвращает результат FViewDebugInfo::Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 138–141

```
140 Возвращает FViewDebugInfo::Get()
```

<a id="sym-946066"></a>

## FDrawPrimitiveDebuggerModule::OpenDebugWindow

Source/Developer/DrawPrimitiveDebugger/Private/DrawPrimitiveDebuggerModule.cpp, строка 144 · function

```
void FDrawPrimitiveDebuggerModule::OpenDebugWindow()
```

AST · строки 144–159

```
146 Ветка препроцессора — #if WITH_PRIMITIVE_DEBUGGER
147   Если (!DebuggerTab.IsValid())
149     Вызывает UE_LOGF(LogDrawPrimitiveDebugger, Log, "Opening the Primitive Debugger")
150     Записывает в OnWorldDestroyedHandle значение GEngine->OnWorldDestroyed().AddRaw(this, &FDrawPrimitiveDebuggerModule::HandleWorldDestroyed)
151     Записывает в OnWorldAddedHandle значение FCoreUObjectDelegates::PostLoadMapWithWorld.AddRaw(this, &FDrawPrimitiveDebuggerModule::HandleWorldAdded)
152     Если (!FViewDebugInfo::Instance.HasEverUpdated())
154       Вызывает CaptureSingleFrame()
156     Вызывает FGlobalTabmanager::Get()->TryInvokeTab(FTabId("Primitive Debugger"))
```

<a id="sym-946067"></a>

## FDrawPrimitiveDebuggerModule::CloseDebugWindow

Source/Developer/DrawPrimitiveDebugger/Private/DrawPrimitiveDebuggerModule.cpp, строка 161 · function

```
void FDrawPrimitiveDebuggerModule::CloseDebugWindow()
```

AST · строки 161–172

```
163 Ветка препроцессора — #if WITH_PRIMITIVE_DEBUGGER
164   Если (DebuggerTab.IsValid())
166     Вызывает UE_LOGF(LogDrawPrimitiveDebugger, Log, "Closing the Primitive Debugger")
167     Вызывает DebuggerTab->RequestCloseTab()
168     Вызывает GEngine->OnWorldDestroyed().Remove(OnWorldDestroyedHandle)
169     Вызывает FCoreUObjectDelegates::PostLoadMapWithWorld.Remove(OnWorldAddedHandle)
```

<a id="sym-946068"></a>

## FDrawPrimitiveDebuggerModule::MakeDrawPrimitiveDebuggerTab

Source/Developer/DrawPrimitiveDebugger/Private/DrawPrimitiveDebuggerModule.cpp, строка 175 · function

```
TSharedRef<SDockTab> FDrawPrimitiveDebuggerModule::MakeDrawPrimitiveDebuggerTab(const FSpawnTabArgs &)
```

AST · строки 175–188

```
177 Записывает в DebuggerTab значение SNew(SDockTab) .TabRole(ETabRole::NomadTab) .OnTabClosed(SDockTab::FOnTabClosedCallback::CreateRaw(this, &FDrawPrimitiveDebuggerModule::OnTabClosed))
181 Если (!DebuggerWidget.IsValid())
183   Записывает в DebuggerWidget значение SNew(SDrawPrimitiveDebugger)
184   Вызывает DebuggerWidget->SetActiveWorld(GEngine->GetCurrentPlayWorld())
185   Вызывает DebuggerTab->SetContent(DebuggerWidget.ToSharedRef())
187 Возвращает DebuggerTab.ToSharedRef()
```

<a id="sym-946069"></a>

## FDrawPrimitiveDebuggerModule::OnTabClosed

Source/Developer/DrawPrimitiveDebugger/Private/DrawPrimitiveDebuggerModule.cpp, строка 190 · function

```
void FDrawPrimitiveDebuggerModule::OnTabClosed(TSharedRef<SDockTab> Tab)
```

AST · строки 190–196

```
192 Вызывает DebuggerTab.Reset()
193 Записывает в DebuggerTab значение nullptr
194 Вызывает DebuggerWidget.Reset()
195 Записывает в DebuggerWidget значение nullptr
```

<a id="sym-946070"></a>

## FDrawPrimitiveDebuggerModule::OnUpdateViewInformation

Source/Developer/DrawPrimitiveDebugger/Private/DrawPrimitiveDebuggerModule.cpp, строка 198 · function

```
void FDrawPrimitiveDebuggerModule::OnUpdateViewInformation()
```

AST · строки 198–204

```
200 Если (DebuggerWidget && DebuggerWidget.IsValid())
202   Вызывает DebuggerWidget->Refresh()
```

<a id="sym-946071"></a>

## FDrawPrimitiveDebuggerModule::HandleWorldDestroyed

Source/Developer/DrawPrimitiveDebugger/Private/DrawPrimitiveDebuggerModule.cpp, строка 206 · function

```
void FDrawPrimitiveDebuggerModule::HandleWorldDestroyed(UWorld * World)
```

AST · строки 206–223

```
208 Ветка препроцессора — #if WITH_EDITOR
209   Если (IsValid(World) && !World->IsGameWorld())
212     Завершает вызов без значения
215 Если (DebuggerWidget.IsValid())
218   Вызывает DebuggerWidget->ClearAllEntries()
220   Вызывает DebuggerWidget->SetActiveWorld(nullptr)
222 Вызывает DiscardCaptureData()
```

<a id="sym-946072"></a>

## FDrawPrimitiveDebuggerModule::HandleWorldAdded

Source/Developer/DrawPrimitiveDebugger/Private/DrawPrimitiveDebuggerModule.cpp, строка 225 · function

```
void FDrawPrimitiveDebuggerModule::HandleWorldAdded(UWorld * World)
```

AST · строки 225–238

```
227 Ветка препроцессора — #if WITH_EDITOR
228   Если (IsValid(World) && !World->IsGameWorld())
231     Завершает вызов без значения
234 Если (DebuggerWidget.IsValid())
236   Вызывает DebuggerWidget->SetActiveWorld(World)
```

<a id="sym-946073"></a>

## SPrimitiveDebuggerDetailView::~SPrimitiveDebuggerDetailView

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.cpp, строка 49 · prototype

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION SPrimitiveDebuggerDetailView::~SPrimitiveDebuggerDetailView()
```

Явное объявление · строки 49–49

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-946074"></a>

## SPrimitiveDebuggerDetailView::Construct

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.cpp, строка 51 · function

```
void SPrimitiveDebuggerDetailView::Construct(const FArguments & InArgs)
```

AST · строки 51–124

```
53 Объявляет — static const FMargin Margin(5, 2, 5, 2);
54 Объявляет — static const FMargin MarginInterior(5, 2, 0, 2);
55 Записывает в PrimitiveDebugger значение InArgs._PrimitiveDebugger
56 Операция — ChildSlot [ SNew(SScrollBox) .Orientation(Orient_Vertical) .ConsumeMouseWheel(EConsumeMouseWheel::Always) + SScrollBox::Slot() [ SAssignNew(DetailPropertiesWidget, SVerticalBox) ] ]
66 Вызывает GenerateDetailPanelEntry(LOCTEXT("DetailPanel_NameLabel", "Name:"), &SPrimitiveDebuggerDetailView::GetSelectedPrimitiveName, nullptr, &SPrimitiveDebuggerDetailView::GetSelectedPrimitiveName, /* bSupportHighlighting */ true)
68 Вызывает GenerateDetailPanelEntry(LOCTEXT("DetailPanel_TypeLabel", "Type:"), &SPrimitiveDebuggerDetailView::GetSelectedPrimitiveType, nullptr, &SPrimitiveDebuggerDetailView::GetSelectedPrimitiveType, /* bSupportHighlighting */ true)
70 Вызывает GenerateDetailPanelEntry(LOCTEXT("DetailPanel_ActorLabel", "Actor:"), &SPrimitiveDebuggerDetailView::GetSelectedActorName, nullptr, &SPrimitiveDebuggerDetailView::GetSelectedActorToolTip, /* bSupportHighlighting */ true)
72 Вызывает GenerateDetailPanelEntry(LOCTEXT("DetailPanel_ActorClassLabel", "Actor Class:"), &SPrimitiveDebuggerDetailView::GetSelectedActorClassName, nullptr, &SPrimitiveDebuggerDetailView::GetSelectedActorClassToolTip, /* bSupportHighlighting */ true)
74 Вызывает GenerateDetailPanelEntry(LOCTEXT("DetailPanel_LocationLabel", "Location:"), &SPrimitiveDebuggerDetailView::GetSelectedLocation)
75 Вызывает GenerateDetailPanelEntry(LOCTEXT("DetailPanel_NaniteSupportLabel", "Supports Nanite:"), &SPrimitiveDebuggerDetailView::GetSelectedPrimitiveSupportsNanite, &SPrimitiveDebuggerDetailView::StaticMeshDataVisibility)
77 Вызывает GenerateDetailPanelEntry(LOCTEXT("DetailPanel_NaniteEnabledLabel", "Nanite Enabled:"), &SPrimitiveDebuggerDetailView::GetSelectedPrimitiveNaniteEnabled, &SPrimitiveDebuggerDetailView::StaticMeshDataVisibility)
79 Вызывает GenerateDetailPanelEntry(LOCTEXT("DetailPanel_CurrentLODLabel", "Current LOD:"), &SPrimitiveDebuggerDetailView::GetSelectedLOD, &SPrimitiveDebuggerDetailView::NonNaniteDataVisibility)
81 Вызывает GenerateDetailPanelEntry(LOCTEXT("DetailPanel_AvailableLODsLabel", "Available LODs:"), &SPrimitiveDebuggerDetailView::GetSelectedNumLODs, &SPrimitiveDebuggerDetailView::NonNaniteDataVisibility)
83 Вызывает GenerateDetailPanelEntry(LOCTEXT("DetailPanel_DrawCallsLabel", "Draw Calls:"), &SPrimitiveDebuggerDetailView::GetSelectedDrawCallCount, &SPrimitiveDebuggerDetailView::NonNaniteDataVisibility)
85 Вызывает GenerateDetailPanelEntry(LOCTEXT("DetailPanel_TrianglesLabel", "Triangles:"), &SPrimitiveDebuggerDetailView::GetSelectedTriangleCount, &SPrimitiveDebuggerDetailView::NonNaniteDataVisibility)
87 Вызывает GenerateDetailPanelEntry(LOCTEXT("DetailPanel_BonesLabel", "Bones:"), &SPrimitiveDebuggerDetailView::GetSelectedBoneCount, &SPrimitiveDebuggerDetailView::SkeletalMeshDataVisibility)
90 Операция — DetailPropertiesWidget->AddSlot() .Padding(Margin) .AutoHeight() [ SNew(SExpandableArea) .Padding(MarginInterior) .HeaderContent() [ SNew(STextBlock) .Text(LOCTEXT("DetailPanel_MaterialsLabel", "Materials")) ] .BodyContent() [ GetSelectedMaterialsWidget() ] ]
107 Операция — DetailPropertiesWidget->AddSlot() .Padding(Margin) .AutoHeight() [ SNew(SExpandableArea) .Padding(MarginInterior) .InitiallyCollapsed(false) .HeaderContent() [ SNew(STextBlock) .Text(LOCTEXT("DetailPanel_AdvancedOptionsLabel", "Advanced")) ] .BodyContent() [ GetAdvancedOptionsWidget() ] ]
```

<a id="sym-946075"></a>

## SPrimitiveDebuggerDetailView::Tick

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.cpp, строка 126 · function

```
void SPrimitiveDebuggerDetailView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 126–152

```
129 Вызывает SCompoundWidget::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
131 Если (!PrimitiveDebugger.IsValid())
133   Завершает вызов без значения
135 Объявляет — const TSharedPtr<SDrawPrimitiveDebugger> DebuggerInstance = PrimitiveDebugger.Pin();
136 Объявляет — const FPrimitiveRowDataPtr Selection = DebuggerInstance->GetCurrentSelection();
137 Если (Selection.IsValid() && Selection->Owner.IsValid())
139   Записывает в CurrentLOD значение Selection->GetCurrentLOD(PlayerIndex, ViewIndex)
140   Записывает в bSelectionIsNaniteEnabledThisFrame значение false
141   Если (bSelectionSupportsNanite && Selection->IsPrimitiveValid())
143     Объявляет — const FPrimitiveSceneProxy* Proxy = Selection->ComponentInterface->GetSceneProxy();
144     Записывает в bSelectionIsNaniteEnabledThisFrame значение Proxy && Proxy->IsNaniteMesh()
147 Иначе
149   Записывает в CurrentLOD значение nullptr
150   Записывает в bSelectionIsNaniteEnabledThisFrame значение false
```

<a id="sym-946076"></a>

## SPrimitiveDebuggerDetailView::UpdateSelection

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.cpp, строка 159 · function

```
void SPrimitiveDebuggerDetailView::UpdateSelection()
```

AST · строки 159–208

```
161 Записывает в CurrentLOD значение nullptr
162 Записывает в SelectedActorName значение PlaceholderValue
163 Записывает в SelectedActorPath значение PlaceholderValue
164 Записывает в SelectedActorClassName значение PlaceholderValue
165 Записывает в SelectedActorClassPath значение PlaceholderValue
166 Записывает в SelectedPrimitiveType значение PlaceholderValue
167 Записывает в bSelectionSupportsNanite значение false
168 Записывает в SelectedComponentType значение nullptr
169 Записывает в SelectedAsStaticMesh значение nullptr
170 Записывает в SelectedAsSkinnedMesh значение nullptr
171 Если (PrimitiveDebugger.IsValid())
173   Объявляет — const TSharedPtr<SDrawPrimitiveDebugger> DebuggerInstance = PrimitiveDebugger.Pin();
174   Объявляет — const FPrimitiveRowDataPtr Selection = DebuggerInstance->GetCurrentSelection();
175   Если (Selection.IsValid() && Selection->Owner.IsValid())
177     Записывает в CurrentLOD значение Selection->GetCurrentLOD(PlayerIndex, ViewIndex)
178     Записывает в SelectedActorName значение FText::FromString(Selection->GetOwnerName())
179     Записывает в SelectedActorPath значение FText::FromString(Selection->Owner->GetPathName())
180     Записывает в SelectedActorClassName значение FText::FromString(Selection->Owner->GetClass()->GetName())
181     Записывает в SelectedActorClassPath значение FText::FromString(Selection->Owner->GetClass()->GetPathName())
182     Если (Selection->IsPrimitiveValid())
184       Объявляет — UObject* Component = Selection->ComponentInterface->GetUObject();
185       Записывает в SelectedComponentType значение Component->GetClass()
186       Записывает в SelectedAsStaticMesh значение Cast<UStaticMeshComponent>(Component)
187       Записывает в SelectedAsSkinnedMesh значение Cast<USkinnedMeshComponent>(Component)
188       Записывает в SelectedPrimitiveType значение FText::FromString(SelectedComponentType->GetName())
189       Если (SelectedAsStaticMesh.IsValid())
191         Записывает в bSelectionSupportsNanite значение SelectedAsStaticMesh->GetStaticMesh()->HasValidNaniteData()
194       Ветка препроцессора — #if PRIMITIVE_DEBUGGER_SUPPORT_DEBUG_VISUALIZATIONS
195         Если (SelectedAsSkinnedMesh.IsValid() && DebuggerInstance->IsEntryShowingDebugBones(Selection->ComponentId) && SelectedAsSkinnedMesh->ShouldDrawDebugSkeleton())
197           Вызывает SelectedAsSkinnedMesh->SetDebugDrawColor(FLinearColor(FColor::Yellow))
198           Вызывает SelectedAsSkinnedMesh->MarkRenderStateDirty()
201       Объявляет — const FPrimitiveSceneProxy* Proxy = Selection->ComponentInterface->GetSceneProxy();
202       Записывает в bSelectionIsNaniteEnabledThisFrame значение Proxy && Proxy->IsNaniteMesh()
206 Вызывает GetSelectedMaterialsWidget()
207 Вызывает GetAdvancedOptionsWidget()
```

<a id="sym-946077"></a>

## SPrimitiveDebuggerDetailView::ReleaseSelection

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.cpp, строка 210 · function

```
void SPrimitiveDebuggerDetailView::ReleaseSelection()
```

AST · строки 210–228

```
212 Если (!PrimitiveDebugger.IsValid())
214   Завершает вызов без значения
216 Объявляет — const TSharedPtr<SDrawPrimitiveDebugger> DebuggerInstance = PrimitiveDebugger.Pin();
217 Объявляет — const FPrimitiveRowDataPtr Selection = DebuggerInstance->GetCurrentSelection();
218 Ветка препроцессора — #if PRIMITIVE_DEBUGGER_SUPPORT_DEBUG_VISUALIZATIONS
219   Если (Selection.IsValid())
221     Если (SelectedAsSkinnedMesh.IsValid() && DebuggerInstance->IsEntryShowingDebugBones(Selection->ComponentId) && SelectedAsSkinnedMesh->ShouldDrawDebugSkeleton())
223       Вызывает SelectedAsSkinnedMesh->SetDebugDrawColor(FLinearColor(FColor::Orange))
224       Вызывает SelectedAsSkinnedMesh->MarkRenderStateDirty()
```

<a id="sym-946078"></a>

## SPrimitiveDebuggerDetailView::GetSelectedPrimitiveName

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.cpp, строка 230 · function

```
FText SPrimitiveDebuggerDetailView::GetSelectedPrimitiveName() const
```

AST · строки 230–238

```
232 Если (!PrimitiveDebugger.IsValid())
234   Возвращает FText::GetEmpty()
236 Объявляет — const FPrimitiveRowDataPtr Selection = PrimitiveDebugger.Pin()->GetCurrentSelection();
237 Возвращает Selection.IsValid() ? FText::FromString(Selection->Name) : PlaceholderValue
```

<a id="sym-946079"></a>

## SPrimitiveDebuggerDetailView::GetSelectedPrimitiveType

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.cpp, строка 240 · function

```
FText SPrimitiveDebuggerDetailView::GetSelectedPrimitiveType() const
```

AST · строки 240–247

```
242 Если (!PrimitiveDebugger.IsValid())
244   Возвращает FText::GetEmpty()
246 Возвращает SelectedPrimitiveType
```

<a id="sym-946080"></a>

## SPrimitiveDebuggerDetailView::GetSelectedActorName

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.cpp, строка 249 · function

```
FText SPrimitiveDebuggerDetailView::GetSelectedActorName() const
```

AST · строки 249–256

```
251 Если (!PrimitiveDebugger.IsValid())
253   Возвращает FText::GetEmpty()
255 Возвращает SelectedActorName
```

<a id="sym-946081"></a>

## SPrimitiveDebuggerDetailView::GetSelectedActorToolTip

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.cpp, строка 258 · function

```
FText SPrimitiveDebuggerDetailView::GetSelectedActorToolTip() const
```

AST · строки 258–265

```
260 Если (!PrimitiveDebugger.IsValid())
262   Возвращает FText::GetEmpty()
264 Возвращает SelectedActorPath
```

<a id="sym-946082"></a>

## SPrimitiveDebuggerDetailView::GetSelectedActorClassName

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.cpp, строка 267 · function

```
FText SPrimitiveDebuggerDetailView::GetSelectedActorClassName() const
```

AST · строки 267–274

```
269 Если (!PrimitiveDebugger.IsValid())
271   Возвращает FText::GetEmpty()
273 Возвращает SelectedActorClassName
```

<a id="sym-946083"></a>

## SPrimitiveDebuggerDetailView::GetSelectedActorClassToolTip

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.cpp, строка 276 · function

```
FText SPrimitiveDebuggerDetailView::GetSelectedActorClassToolTip() const
```

AST · строки 276–283

```
278 Если (!PrimitiveDebugger.IsValid())
280   Возвращает FText::GetEmpty()
282 Возвращает SelectedActorClassPath
```

<a id="sym-946084"></a>

## SPrimitiveDebuggerDetailView::GetSelectedPrimitiveNaniteEnabled

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.cpp, строка 285 · function

```
FText SPrimitiveDebuggerDetailView::GetSelectedPrimitiveNaniteEnabled() const
```

AST · строки 285–292

```
287 Если (!PrimitiveDebugger.IsValid())
289   Возвращает FText::GetEmpty()
291 Возвращает bSelectionIsNaniteEnabledThisFrame ? TrueTextValue : FalseTextValue
```

<a id="sym-946085"></a>

## SPrimitiveDebuggerDetailView::GetSelectedPrimitiveSupportsNanite

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.cpp, строка 294 · function

```
FText SPrimitiveDebuggerDetailView::GetSelectedPrimitiveSupportsNanite() const
```

AST · строки 294–301

```
296 Если (!PrimitiveDebugger.IsValid())
298   Возвращает FText::GetEmpty()
300 Возвращает bSelectionSupportsNanite ? TrueTextValue : FalseTextValue
```

<a id="sym-946086"></a>

## SPrimitiveDebuggerDetailView::GetSelectedDrawCallCount

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.cpp, строка 303 · function

```
FText SPrimitiveDebuggerDetailView::GetSelectedDrawCallCount() const
```

AST · строки 303–310

```
305 Если (!CurrentLOD)
307   Возвращает PlaceholderValue
309 Возвращает FText::FromString(FString::FromInt(CurrentLOD->GetDrawCount()))
```

<a id="sym-946087"></a>

## SPrimitiveDebuggerDetailView::GetSelectedLocation

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.cpp, строка 312 · function

```
FText SPrimitiveDebuggerDetailView::GetSelectedLocation() const
```

AST · строки 312–322

```
314 Если (!PrimitiveDebugger.IsValid())
316   Возвращает FText::GetEmpty()
318 Объявляет — const FPrimitiveRowDataPtr Selection = PrimitiveDebugger.Pin()->GetCurrentSelection();
319 Возвращает Selection.IsValid() && Selection->IsPrimitiveValid() ? FText::FromString(Selection->GetPrimitiveLocation().ToString()) : PlaceholderValue
```

<a id="sym-946088"></a>

## SPrimitiveDebuggerDetailView::GetSelectedLOD

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.cpp, строка 324 · function

```
FText SPrimitiveDebuggerDetailView::GetSelectedLOD() const
```

AST · строки 324–328

```
326 Объявляет — TOptional<int> LOD = GetSelectedLODValue();
327 Возвращает LOD.IsSet() && LOD.GetValue() >= 0 ? FText::FromString(FString::FromInt(LOD.GetValue())) : PlaceholderValue
```

<a id="sym-946089"></a>

## SPrimitiveDebuggerDetailView::GetSelectedNumLODs

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.cpp, строка 330 · function

```
FText SPrimitiveDebuggerDetailView::GetSelectedNumLODs() const
```

AST · строки 330–340

```
332 Если (!PrimitiveDebugger.IsValid())
334   Возвращает FText::GetEmpty()
336 Объявляет — const FPrimitiveRowDataPtr Selection = PrimitiveDebugger.Pin()->GetCurrentSelection();
337 Возвращает Selection.IsValid() ? FText::FromString(FString::FromInt(Selection->GetNumLODs())) : PlaceholderValue
```

<a id="sym-946090"></a>

## SPrimitiveDebuggerDetailView::GetSelectedLODValue

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.cpp, строка 342 · function

```
TOptional<int> SPrimitiveDebuggerDetailView::GetSelectedLODValue() const
```

AST · строки 342–349

```
344 Если (!CurrentLOD)
346   Возвращает TOptional<int>()
348 Возвращает CurrentLOD->LODIndex
```

<a id="sym-946091"></a>

## SPrimitiveDebuggerDetailView::GetSelectedForcedLODValue

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.cpp, строка 351 · function

```
TOptional<int> SPrimitiveDebuggerDetailView::GetSelectedForcedLODValue() const
```

AST · строки 351–375

```
353 Если (!PrimitiveDebugger.IsValid())
355   Возвращает TOptional<int>()
357 Объявляет — const FPrimitiveRowDataPtr Selection = PrimitiveDebugger.Pin()->GetCurrentSelection();
358 Если (Selection.IsValid())
360   Объявляет — int ForcedLOD = 0;
361   Если (SelectedAsStaticMesh.IsValid())
363     Записывает в ForcedLOD значение SelectedAsStaticMesh->ForcedLodModel
365   Если (SelectedAsSkinnedMesh.IsValid())
367     Записывает в ForcedLOD значение SelectedAsSkinnedMesh->GetForcedLOD()
369   Если (ForcedLOD > 0)
371     Возвращает FMath::Clamp(ForcedLOD - 1, 0, GetSelectedNumLODsValue().Get(0) - 1)
374 Возвращает TOptional<int>()
```

<a id="sym-946092"></a>

## SPrimitiveDebuggerDetailView::GetSelectedNumLODsValue

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.cpp, строка 377 · function

```
TOptional<int> SPrimitiveDebuggerDetailView::GetSelectedNumLODsValue() const
```

AST · строки 377–390

```
379 Если (!PrimitiveDebugger.IsValid())
381   Возвращает 0
383 Объявляет — const FPrimitiveRowDataPtr Selection = PrimitiveDebugger.Pin()->GetCurrentSelection();
384 Если (Selection.IsValid())
386   Объявляет — int NumLODs = Selection->GetNumLODs();
387   Возвращает NumLODs
389 Возвращает 0
```

<a id="sym-946093"></a>

## SPrimitiveDebuggerDetailView::GetSelectedForcedLODSliderMaxValue

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.cpp, строка 392 · function

```
TOptional<int> SPrimitiveDebuggerDetailView::GetSelectedForcedLODSliderMaxValue() const
```

AST · строки 392–404

```
394 Если (!PrimitiveDebugger.IsValid())
396   Возвращает 0
398 Объявляет — const FPrimitiveRowDataPtr Selection = PrimitiveDebugger.Pin()->GetCurrentSelection();
399 Если (Selection.IsValid())
401   Возвращает Selection->GetNumLODs() - 1
403 Возвращает 0
```

<a id="sym-946094"></a>

## SPrimitiveDebuggerDetailView::GetSelectedTriangleCount

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.cpp, строка 406 · function

```
FText SPrimitiveDebuggerDetailView::GetSelectedTriangleCount() const
```

AST · строки 406–413

```
408 Если (!CurrentLOD)
410   Возвращает PlaceholderValue
412 Возвращает FText::FromString(FString::FromInt(CurrentLOD->Triangles))
```

<a id="sym-946095"></a>

## SPrimitiveDebuggerDetailView::GetSelectedBoneCount

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.cpp, строка 415 · function

```
FText SPrimitiveDebuggerDetailView::GetSelectedBoneCount() const
```

AST · строки 415–424

```
417 Если (!PrimitiveDebugger.IsValid())
419   Возвращает FText::GetEmpty()
421 Возвращает SelectedAsSkinnedMesh.IsValid() ? FText::FromString(FString::FromInt(SelectedAsSkinnedMesh->GetNumBones())) : PlaceholderValue
```

<a id="sym-946096"></a>

## SPrimitiveDebuggerDetailView::GenerateDetailPanelEntry

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.cpp, строка 426 · function

```
void SPrimitiveDebuggerDetailView::GenerateDetailPanelEntry(const FText & Label,FText (SPrimitiveDebuggerDetailView::* ValueGetter)()const,EVisibility (SPrimitiveDebuggerDetailView::* VisibilityGetter)()const,FText (SPrimitiveDebuggerDetailView::* TooltipGetter)()const,bool bSupportHighlighting) const
```

AST · строки 426–480

```
432 Объявляет — static const FMargin Margin(5, 2, 5, 2);
433 Объявляет — static constexpr int32 LabelColumnWidth = 1;
434 Объявляет — static constexpr int32 ValueColumnWidth = 2;
436 Объявляет — TSharedRef<STextBlock> EntryValue = SNew(STextBlock) .Text(this, ValueGetter) .Justification(ETextJustify::Left) .OverflowPolicy(ETextOverflowPolicy::Ellipsis);
441 Если (TooltipGetter)
443   Объявляет — TAttribute<FText> TooltipTextAttribute = TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateSP(this, TooltipGetter));
444   Вызывает EntryValue->SetToolTipText(TooltipTextAttribute)
446 Если (bSupportHighlighting)
448   Объявляет — TAttribute<FText> HighlightTextAttribute = TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateSP(PrimitiveDebugger.Pin().Get(), &SDrawPrimitiveDebugger::GetFilterText));
449   Вызывает EntryValue->SetHighlightText(HighlightTextAttribute)
452 Объявляет — TSharedRef<SHorizontalBox> Entry = SNew(SHorizontalBox) +SHorizontalBox::Slot() .HAlign(HAlign_Left) .FillWidth(LabelColumnWidth) [ SNew(STextBlock) .Text(Label) .Justification(ETextJustify::Left) ] +SHorizontalBox::Slot() .HAlign(HAlign_Right) .FillWidth(ValueColumnWidth) [ EntryValue ];
468 Если (VisibilityGetter)
470   Объявляет — TAttribute<EVisibility> EntryVisibilityAttribute = TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP(this, VisibilityGetter));
471   Вызывает Entry->SetVisibility(EntryVisibilityAttribute)
474 Операция — DetailPropertiesWidget->AddSlot() .Padding(Margin) .AutoHeight() [ Entry ]
```

<a id="sym-946097"></a>

## SPrimitiveDebuggerDetailView::GetSelectedMaterialsWidget

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.cpp, строка 482 · function

```
TSharedRef<SVerticalBox> SPrimitiveDebuggerDetailView::GetSelectedMaterialsWidget()
```

AST · строки 482–525

```
484 Если (!MaterialsWidget.IsValid())
484   Вызывает SAssignNew(MaterialsWidget, SVerticalBox)
485 Иначе
487   Вызывает MaterialsWidget->ClearChildren()
490 Если (!PrimitiveDebugger.IsValid())
492   Возвращает MaterialsWidget.ToSharedRef()
495 Объявляет — const FPrimitiveRowDataPtr Selection = PrimitiveDebugger.Pin()->GetCurrentSelection();
496 Если (Selection.IsValid())
498   Если (CurrentLOD)
500     Объявляет — const int32 Count = CurrentLOD->MaterialIndices.Num();
502     Цикл — for (int i = 0; i < Count; i++)
504       Вызывает CreateMaterialEntry(Selection->GetMaterial(CurrentLOD->MaterialIndices[i]), i, false)
506     Если (Selection->OverlayMaterial.IsValid())
508       Вызывает CreateMaterialEntry(Selection->OverlayMaterial.Get(), -1, true)
511   Иначе
511     Если (bSelectionIsNaniteEnabledThisFrame)
513       Объявляет — const int32 Count = Selection->Materials.Num();
514       Цикл — for (int i = 0; i < Count; i++)
516         Вызывает CreateMaterialEntry(Selection->Materials[i].Get(), i, false)
518       Если (Selection->OverlayMaterial.IsValid())
520         Вызывает CreateMaterialEntry(Selection->OverlayMaterial.Get(), -1, true)
524 Возвращает MaterialsWidget.ToSharedRef()
```

<a id="sym-946098"></a>

## SPrimitiveDebuggerDetailView::CreateMaterialEntry

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.cpp, строка 527 · function

```
void SPrimitiveDebuggerDetailView::CreateMaterialEntry(const UMaterialInterface * MI,int Index,bool bIsOverlay)
```

AST · строки 527–634

```
529 Объявляет — static const FMargin Margin(5, 2, 5, 2);
530 Объявляет — static const FMargin MarginInterior(10, 2, 0, 2);
531 Объявляет — static constexpr int32 LabelColumnWidth = 1;
532 Объявляет — static constexpr int32 ValueColumnWidth = 2;
534 Объявляет — FString MaterialName = "NULL";
535 Объявляет — FString MaterialPath = "NULL";
536 Объявляет — const TSharedRef<SVerticalBox> TextureList = SNew(SVerticalBox);
538 Если (MI && MI->GetMaterial())
540   Записывает в MaterialName значение MI->GetMaterial()->GetName()
541   Записывает в MaterialPath значение MI->GetMaterial()->GetPathName().LeftChop(MaterialName.Len() + 1)
543   Объявляет — TArray<UTexture*> Textures;
544   Вызывает MI->GetUsedTextures(Textures, GetCurrentMaterialQualityLevelChecked(), GetMaxShaderPlatformChecked())
545   Объявляет — const int32 TexCount = Textures.Num();
546   Цикл — for (int t = 0; t < TexCount; t++)
548     Если (IsValid(Textures[t]))
550       Объявляет — FString TextureName = Textures[t]->GetName();
552       Операция — TextureList->AddSlot() .Padding(Margin) .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .HAlign(HAlign_Right) [ SNew(STextBlock) .Text(FText::FromString(TextureName)) .Justification(ETextJustify::Right) .ToolTipText(FText::FromString(Textures[t]->GetPathName().LeftChop(TextureName.Len() + 1))) .OverflowPolicy(ETextOverflowPolicy::Ellipsis) .HighlightText(PrimitiveDebugger.Pin().Get(), &SDrawPrimitiveDebugger::GetFilterText) ] ]
569     Иначе
571       Операция — TextureList->AddSlot() .Padding(Margin) .AutoHeight() [ SNew(STextBlock) .Text(InvalidTextValue) .Justification(ETextJustify::Left) ]
582 Операция — MaterialsWidget->AddSlot() .Padding(MarginInterior) .AutoHeight() [ SNew(SExpandableArea) .Padding(MarginInterior) .InitiallyCollapsed(true) .HeaderContent() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .HAlign(HAlign_Left) .FillWidth(LabelColumnWidth) [ SNew(STextBlock) .Text(bIsOverlay ? LOCTEXT("DetailPanel_OverlayLabel", "Overlay") : FText::FromString(FString::FromInt(Index))) .Justification(ETextJustify::Left) ] +SHorizontalBox::Slot() .HAlign(HAlign_Right) .FillWidth(ValueColumnWidth) [ SNew(STextBlock) .Text(FText::FromString(MaterialName)) .Justification(ETextJustify::Left) .ToolTipText(FText::FromString(MaterialPath)) .OverflowPolicy(ETextOverflowPolicy::Ellipsis) .HighlightText(PrimitiveDebugger.Pin().Get(), &SDrawPrimitiveDebugger::GetFilterText) ] ] .BodyContent() [ SNew(SVerticalBox) +SVerticalBox::Slot() .Padding(MarginInterior) .AutoHeight() [ SNew(SExpandableArea) .Padding(MarginInterior) .InitiallyCollapsed(true) .HeaderContent() [ SNew(STextBlock) .Text(LOCTEXT("DetailPanel_TexturesLabel", "Textures")) ] .BodyContent() [ TextureList ] ] ] ]
```

<a id="sym-946099"></a>

## SPrimitiveDebuggerDetailView::GetAdvancedOptionsWidget

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.cpp, строка 636 · function

```
TSharedRef<SVerticalBox> SPrimitiveDebuggerDetailView::GetAdvancedOptionsWidget()
```

AST с фрагментами · строки 636–805

```
638 Объявляет — static const FMargin Margin(5, 2, 5, 2);
639 Объявляет — static constexpr int32 LabelColumnWidth = 1;
640 Объявляет — static constexpr int32 ValueColumnWidth = 2;
642 Если (!AdvancedOptionsWidget.IsValid())
642   Вызывает SAssignNew(AdvancedOptionsWidget, SVerticalBox)
643 Иначе
645   Вызывает AdvancedOptionsWidget->ClearChildren()
648 Если (!PrimitiveDebugger.IsValid())
650   Возвращает AdvancedOptionsWidget.ToSharedRef()
653 Объявляет — const FPrimitiveRowDataPtr Selection = PrimitiveDebugger.Pin()->GetCurrentSelection();
654 Если (Selection.IsValid() && Selection->IsPrimitiveValid())
656   Объявляет — const FText ShowBoundsTooltip = LOCTEXT("DetailPanel_ShowBoundsTooltip", "Should a debug box of this mesh's bounds be displayed? DEVELOPMENT BUILDS ONLY");
657   Объявляет — const FText ShowBonesTooltip = LOCTEXT("DetailPanel_ShowBonesTooltip", "Should a debug display of this mesh's skeleton be displayed? DEVELOPMENT BUILDS ONLY");
658   Объявляет — const FText ForcedLODTooltip = LOCTEXT("DetailPanel_ForcedLODTooltip", "Should a specific LOD level be forced on this primitive?.");
659   Объявляет — const FText ForcedLODIndexTooltip = LOCTEXT("DetailPanel_ForcedLODIndexTooltip", "Controls the forced LOD level of this primitive.");
660   Объявляет — const FText ForceDisableNaniteTooltip = LOCTEXT("DetailPanel_ForcedDisableNaniteTooltip", "Should nanite be force disabled on this component?");
662   Операция — AdvancedOptionsWidget->AddSlot() .Padding(Margin) .AutoHeight() [ SNew(SHorizontalBox) #if !PRIMITIVE_DEBUGGER_SUPPORT_DEBUG_VISUALIZATIONS .IsEnabled(false) #endif +SHorizontalBox::Slot() .HAlign(HAlign_Left) .FillWidth(LabelColumnWidth) [ SNew(STextBlock) .Text(LOCTEXT("DetailPanel_ShowBoundsLabel", "Show Bounds")) .Justification(ETextJustify::Left) .ToolTipText(ShowBoundsTooltip) ] +SHorizontalBox::Slot() .HAlign(HAlign_Right) .FillWidth(ValueColumnWidth) [ SNew(SCheckBox) .IsChecked(this, &SPrimitiveDebuggerDetailView::ShowDebugBoundsState) .OnCheckStateChanged(this, &SPrimitiveDebuggerDetailView::OnToggleDebugBounds) .ToolTipText(ShowBoundsTooltip) ] ]
689   Операция — AdvancedOptionsWidget->AddSlot() .Padding(Margin) .AutoHeight() [ SNew(SHorizontalBox) .Visibility(this, &SPrimitiveDebuggerDetailView::SkeletalMeshDataVisibility) #if !PRIMITIVE_DEBUGGER_SUPPORT_DEBUG_VISUALIZATIONS .IsEnabled(false) #endif +SHorizontalBox::Slot() .HAlign(HAlign_Left) .FillWidth(LabelColumnWidth) [ SNew(STextBlock) .Text(LOCTEXT("DetailPanel_ShowBonesLabel", "Show Bones")) .Justification(ETextJustify::Left) .ToolTipText(ShowBonesTooltip) ] +SHorizontalBox::Slot() .HAlign(HAlign_Right) .FillWidth(ValueColumnWidth) [ SNew(SCheckBox) .IsChecked(this, &SPrimitiveDebuggerDetailView::ShowDebugBonesState) .OnCheckStateChanged(this, &SPrimitiveDebuggerDetailView::OnToggleDebugBones) .ToolTipText(ShowBonesTooltip) ] ]
717   Операция — AdvancedOptionsWidget->AddSlot() .Padding(Margin) .AutoHeight() [ SNew(SHorizontalBox) .Visibility(this, &SPrimitiveDebuggerDetailView::OptionVisibilityForceLOD) +SHorizontalBox::Slot() .HAlign(HAlign_Left) .FillWidth(LabelColumnWidth) [ SNew(STextBlock) .Text(LOCTEXT("DetailPanel_ForceLODLabel", "Force LOD")) .Justification(ETextJustify::Left) .ToolTipText(ForcedLODTooltip) ] +SHorizontalBox::Slot() .HAlign(HAlign_Right) .FillWidth(ValueColumnWidth) [ SNew(SCheckBox) .IsChecked(this, &SPrimitiveDebuggerDetailView::ForceLODState) .OnCheckStateChanged(this, &SPrimitiveDebuggerDetailView::OnToggleForceLOD) .ToolTipText(ForcedLODTooltip) ] ]
742   Операция — AdvancedOptionsWidget->AddSlot() .Padding(Margin) .AutoHeight() [ SNew(SHorizontalBox) .Visibility(this, &SPrimitiveDebuggerDetailView::OptionVisibilityForceLOD) +SHorizontalBox::Slot() .HAlign(HAlign_Left) .FillWidth(LabelColumnWidth * 2) [ SNew(STextBlock) .Text(LOCTEXT("DetailPanel_ForcedLODIndexLabel", "Forced LOD Index")) .Justification(ETextJustify::Left) .ToolTipText(ForcedLODIndexTooltip) ] +SHorizontalBox::Slot() .HAlign(HAlign_Fill) .FillWidth(ValueColumnWidth / 2) [ SNew(SNumericEntryBox<int>) .Value(this, &SPrimitiveDebuggerDetailView::GetSelectedForcedLODValue) .MinValue(0) .MaxValue(this, &SPrimitiveDebuggerDetailView::GetSelectedForcedLODSliderMaxValue) .MinSliderValue(0) .MaxSliderValue(this, &SPrimitiveDebuggerDetailView::GetSelectedForcedLODSliderMaxValue) .Delta(1) .AllowSpin(true) .AllowWheel(true) .WheelStep(1) .UndeterminedString(LOCTEXT("DetailPanel_AutomaticLODPlaceholder", "Auto")) .IsEnabled(this, &SPrimitiveDebuggerDetailView::IsForceLODIndexSliderEnabled) .OnValueChanged(this, &SPrimitiveDebuggerDetailView::HandleForceLOD) .ToolTipText(ForcedLODIndexTooltip) .Justification(ETextJustify::Right) ] ]
778   Операция — AdvancedOptionsWidget->AddSlot() .Padding(Margin) .AutoHeight() [ SNew(SHorizontalBox) .Visibility(this, &SPrimitiveDebuggerDetailView::OptionVisibilityForceDisableNanite) +SHorizontalBox::Slot() .HAlign(HAlign_Left) .FillWidth(LabelColumnWidth) [ SNew(STextBlock) .Text(LOCTEXT("DetailPanel_ForceDisableNaniteLabel", "Force Disable Nanite")) .Justification(ETextJustify::Left) .ToolTipText(ForceDisableNaniteTooltip) ] +SHorizontalBox::Slot() .HAlign(HAlign_Right) .FillWidth(ValueColumnWidth) [ SNew(SCheckBox) .IsChecked(this, &SPrimitiveDebuggerDetailView::ForceDisableNaniteState) .OnCheckStateChanged(this, &SPrimitiveDebuggerDetailView::OnToggleForceDisableNanite) .ToolTipText(ForceDisableNaniteTooltip) ] ]
804 Возвращает AdvancedOptionsWidget.ToSharedRef()
```

<a id="sym-946100"></a>

## SPrimitiveDebuggerDetailView::OptionVisibilityForceLOD

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.cpp, строка 807 · function

```
EVisibility SPrimitiveDebuggerDetailView::OptionVisibilityForceLOD() const
```

AST · строки 807–811

```
809 Объявляет — TOptional<int> NumLODs = GetSelectedNumLODsValue();
810 Возвращает !bSelectionIsNaniteEnabledThisFrame && NumLODs.IsSet() && NumLODs.GetValue() > 1 ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-946101"></a>

## SPrimitiveDebuggerDetailView::OptionVisibilityForceDisableNanite

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.cpp, строка 813 · function

```
EVisibility SPrimitiveDebuggerDetailView::OptionVisibilityForceDisableNanite() const
```

AST · строки 813–816

```
815 Возвращает bSelectionSupportsNanite && SelectedAsStaticMesh.IsValid() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-946102"></a>

## SPrimitiveDebuggerDetailView::ForceLODState

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.cpp, строка 818 · function

```
ECheckBoxState SPrimitiveDebuggerDetailView::ForceLODState() const
```

AST · строки 818–827

```
820 Если (!PrimitiveDebugger.IsValid())
822   Возвращает ECheckBoxState::Undetermined
824 Объявляет — const TSharedPtr<SDrawPrimitiveDebugger> DebuggerInstance = PrimitiveDebugger.Pin();
825 Объявляет — const FPrimitiveComponentId Selection = DebuggerInstance->GetCurrentSelectionId();
826 Возвращает DebuggerInstance->DoesEntryHaveForcedLOD(Selection) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-946103"></a>

## SPrimitiveDebuggerDetailView::IsForceLODIndexSliderEnabled

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.cpp, строка 829 · function

```
bool SPrimitiveDebuggerDetailView::IsForceLODIndexSliderEnabled() const
```

AST · строки 829–834

```
831 Объявляет — const TSharedPtr<SDrawPrimitiveDebugger> DebuggerInstance = PrimitiveDebugger.Pin();
832 Объявляет — const FPrimitiveComponentId Selection = DebuggerInstance->GetCurrentSelectionId();
833 Возвращает DebuggerInstance->DoesEntryHaveForcedLOD(Selection)
```

<a id="sym-946104"></a>

## SPrimitiveDebuggerDetailView::OnToggleForceLOD

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.cpp, строка 836 · function

```
void SPrimitiveDebuggerDetailView::OnToggleForceLOD(ECheckBoxState state)
```

AST · строки 836–852

```
838 Если (!PrimitiveDebugger.IsValid())
840   Завершает вызов без значения
842 Объявляет — const TSharedPtr<SDrawPrimitiveDebugger> DebuggerInstance = PrimitiveDebugger.Pin();
843 Объявляет — const FPrimitiveComponentId Selection = DebuggerInstance->GetCurrentSelectionId();
844 Если (state == ECheckBoxState::Unchecked)
846   Вызывает DebuggerInstance->SetForcedLODForEntry(Selection, 0)
848 Иначе
848   Если (state == ECheckBoxState::Checked)
850     Вызывает DebuggerInstance->SetForcedLODForEntry(Selection, CurrentLOD->LODIndex + 1)
```

<a id="sym-946105"></a>

## SPrimitiveDebuggerDetailView::ForceDisableNaniteState

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.cpp, строка 854 · function

```
ECheckBoxState SPrimitiveDebuggerDetailView::ForceDisableNaniteState() const
```

AST · строки 854–861

```
856 Если (SelectedAsStaticMesh.IsValid())
858   Возвращает SelectedAsStaticMesh->bForceDisableNanite ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
860 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-946106"></a>

## SPrimitiveDebuggerDetailView::OnToggleForceDisableNanite

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.cpp, строка 863 · function

```
void SPrimitiveDebuggerDetailView::OnToggleForceDisableNanite(ECheckBoxState state)
```

AST · строки 863–875

```
865 Если (!PrimitiveDebugger.IsValid())
867   Завершает вызов без значения
869 Объявляет — const TSharedPtr<SDrawPrimitiveDebugger> DebuggerInstance = PrimitiveDebugger.Pin();
870 Объявляет — const FPrimitiveComponentId Selection = DebuggerInstance->GetCurrentSelectionId();
871 Если (state != ECheckBoxState::Undetermined)
873   Вызывает DebuggerInstance->SetForceDisabledNaniteForEntry(Selection, state == ECheckBoxState::Checked)
```

<a id="sym-946107"></a>

## SPrimitiveDebuggerDetailView::StaticMeshDataVisibility

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.cpp, строка 877 · function

```
EVisibility SPrimitiveDebuggerDetailView::StaticMeshDataVisibility() const
```

AST · строки 877–884

```
879 Если (!PrimitiveDebugger.IsValid())
881   Возвращает EVisibility::Collapsed
883 Возвращает SelectedAsStaticMesh.IsValid() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-946108"></a>

## SPrimitiveDebuggerDetailView::HandleForceLOD

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.cpp, строка 886 · function

```
void SPrimitiveDebuggerDetailView::HandleForceLOD(int ForcedLOD)
```

AST · строки 886–895

```
888 Если (!PrimitiveDebugger.IsValid())
890   Завершает вызов без значения
892 Объявляет — const TSharedPtr<SDrawPrimitiveDebugger> DebuggerInstance = PrimitiveDebugger.Pin();
893 Объявляет — const FPrimitiveComponentId Selection = DebuggerInstance->GetCurrentSelectionId();
894 Вызывает DebuggerInstance->SetForcedLODForEntry(Selection, ForcedLOD + 1)
```

<a id="sym-946109"></a>

## SPrimitiveDebuggerDetailView::ShowDebugBoundsState

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.cpp, строка 897 · function

```
ECheckBoxState SPrimitiveDebuggerDetailView::ShowDebugBoundsState() const
```

AST · строки 897–910

```
899 Ветка препроцессора — #if PRIMITIVE_DEBUGGER_SUPPORT_DEBUG_VISUALIZATIONS
900   Если (!PrimitiveDebugger.IsValid())
902     Возвращает ECheckBoxState::Unchecked
904   Объявляет — const TSharedPtr<SDrawPrimitiveDebugger> DebuggerInstance = PrimitiveDebugger.Pin();
905   Объявляет — const FPrimitiveComponentId Selection = DebuggerInstance->GetCurrentSelectionId();
906   Возвращает DebuggerInstance->IsEntryShowingDebugBounds(Selection) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
907   Ветка препроцессора — #else
908     Возвращает ECheckBoxState::Unchecked
```

<a id="sym-946110"></a>

## SPrimitiveDebuggerDetailView::OnToggleDebugBounds

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.cpp, строка 912 · function

```
void SPrimitiveDebuggerDetailView::OnToggleDebugBounds(ECheckBoxState state)
```

AST · строки 912–926

```
914 Ветка препроцессора — #if PRIMITIVE_DEBUGGER_SUPPORT_DEBUG_VISUALIZATIONS
915   Если (!PrimitiveDebugger.IsValid())
917     Завершает вызов без значения
919   Объявляет — const TSharedPtr<SDrawPrimitiveDebugger> DebuggerInstance = PrimitiveDebugger.Pin();
920   Объявляет — const FPrimitiveComponentId Selection = DebuggerInstance->GetCurrentSelectionId();
921   Если (state != ECheckBoxState::Undetermined)
923     Вызывает DebuggerInstance->SetShowDebugBoundsForEntry(Selection, state == ECheckBoxState::Checked)
```

<a id="sym-946111"></a>

## SPrimitiveDebuggerDetailView::SkeletalMeshDataVisibility

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.cpp, строка 928 · function

```
EVisibility SPrimitiveDebuggerDetailView::SkeletalMeshDataVisibility() const
```

AST · строки 928–935

```
930 Если (!PrimitiveDebugger.IsValid())
932   Возвращает EVisibility::Collapsed
934 Возвращает SelectedAsSkinnedMesh.IsValid() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-946112"></a>

## SPrimitiveDebuggerDetailView::ShowDebugBonesState

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.cpp, строка 937 · function

```
ECheckBoxState SPrimitiveDebuggerDetailView::ShowDebugBonesState() const
```

AST · строки 937–948

```
939 Ветка препроцессора — #if PRIMITIVE_DEBUGGER_SUPPORT_DEBUG_VISUALIZATIONS
940   Если (!PrimitiveDebugger.IsValid())
942     Возвращает ECheckBoxState::Unchecked
944   Возвращает SelectedAsSkinnedMesh.IsValid() && SelectedAsSkinnedMesh->ShouldDrawDebugSkeleton() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
945   Ветка препроцессора — #else
946     Возвращает ECheckBoxState::Unchecked
```

<a id="sym-946113"></a>

## SPrimitiveDebuggerDetailView::OnToggleDebugBones

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.cpp, строка 950 · function

```
void SPrimitiveDebuggerDetailView::OnToggleDebugBones(ECheckBoxState state)
```

AST · строки 950–964

```
952 Ветка препроцессора — #if PRIMITIVE_DEBUGGER_SUPPORT_DEBUG_VISUALIZATIONS
953   Если (!PrimitiveDebugger.IsValid())
955     Завершает вызов без значения
957   Объявляет — const TSharedPtr<SDrawPrimitiveDebugger> DebuggerInstance = PrimitiveDebugger.Pin();
958   Объявляет — const FPrimitiveComponentId Selection = DebuggerInstance->GetCurrentSelectionId();
959   Если (state != ECheckBoxState::Undetermined)
961     Вызывает DebuggerInstance->SetShowDebugBonesForEntry(Selection, state == ECheckBoxState::Checked)
```

<a id="sym-946114"></a>

## SPrimitiveDebuggerDetailView::NaniteDataVisibility

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.cpp, строка 966 · function

```
EVisibility SPrimitiveDebuggerDetailView::NaniteDataVisibility() const
```

AST · строки 966–969

```
968 Возвращает bSelectionSupportsNanite && bSelectionIsNaniteEnabledThisFrame ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-946115"></a>

## SPrimitiveDebuggerDetailView::NonNaniteDataVisibility

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.cpp, строка 971 · function

```
EVisibility SPrimitiveDebuggerDetailView::NonNaniteDataVisibility() const
```

AST · строки 971–974

```
973 Возвращает !bSelectionSupportsNanite || !bSelectionIsNaniteEnabledThisFrame ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-946116"></a>

## SDrawPrimitiveDebugger::~SDrawPrimitiveDebugger

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.cpp, строка 976 · function

```
SDrawPrimitiveDebugger::~SDrawPrimitiveDebugger()
```

Передаёт управление SetActiveWorld с аргументами nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 976–979

```
978 Вызывает SetActiveWorld(nullptr)
```

<a id="sym-946117"></a>

## SDrawPrimitiveDebugger::Construct

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.cpp, строка 981 · function

```
void SDrawPrimitiveDebugger::Construct(const FArguments & InArgs)
```

AST · строки 981–1082

```
983 Объявляет — const TSharedRef<SScrollBar> VerticalScrollBar = SNew(SScrollBar) .Orientation(Orient_Vertical) .Thickness(FVector2D(12.0f, 12.0f));
987 Записывает в ColumnHeader значение SNew(SHeaderRow).ResizeMode(ESplitterResizeMode::Fill)
988 Объявляет — const FName VisibilityColumn("Visible");
989 Объявляет — const FName PinColumn("Pin");
990 Объявляет — const FName NameColumn("Name");
991 Объявляет — const FName ActorColumn("Actor");
992 Вызывает AddColumn(LOCTEXT("VisbleColumnLabel", "Visible"), VisibilityColumn)
993 Вызывает AddColumn(LOCTEXT("PinnedColumnLabel", "Pinned"), PinColumn)
994 Вызывает AddColumn(LOCTEXT("NameColumnLabel", "Name"), NameColumn)
995 Вызывает AddColumn(LOCTEXT("ActorColumnLabel", "Actor"), ActorColumn)
997 Записывает в FilterText значение FText::GetEmpty()
998 Вызывает IDrawPrimitiveDebugger::Get().CaptureSingleFrame()
1000 Записывает в Table значение SNew(SListView<FPrimitiveRowDataPtr>) .ListItemsSource(&VisibleEntries) .HeaderRow(ColumnHeader) .OnGenerateRow(this, &SDrawPrimitiveDebugger::MakeRowWidget) .OnSelectionChanged(this, &SDrawPrimitiveDebugger::OnRowSelectionChanged) .ExternalScrollbar(VerticalScrollBar) .Orientation(Orient_Vertical) .ConsumeMouseWheel(EConsumeMouseWheel::Never) .SelectionMode(ESelectionMode::SingleToggle)
1010 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(6, 6) .HAlign(HAlign_Fill) .FillWidth(2) [ SAssignNew(SearchBox, SSearchBox) .InitialText(this, &SDrawPrimitiveDebugger::GetFilterText) .OnTextChanged(this, &SDrawPrimitiveDebugger::OnFilterTextChanged) .OnTextCommitted(this, &SDrawPrimitiveDebugger::OnFilterTextCommitted) ] + SHorizontalBox::Slot() .Padding(6, 6) .AutoWidth() [ SNew(SButton) .Text(LOCTEXT("RefreshButtonLabel", "Refresh")) .IsEnabled(this, &SDrawPrimitiveDebugger::CanCaptureSingleFrame) .OnClicked(this, &SDrawPrimitiveDebugger::OnRefreshClick) ] + SHorizontalBox::Slot() .Padding(6, 6) .AutoWidth() [ SNew(SButton) .Text(LOCTEXT("SaveToCSVButtonLabel", "Save to CSV")) .OnClicked(this, &SDrawPrimitiveDebugger::OnSaveClick) ] /*+ SHorizontalBox::Slot() .Padding(6, 6) .AutoWidth() [ SNew(SCheckBox) [ SNew(STextBlock) .Text(FText::FromString("Enable Live Capture")) .Font(FSlateFontInfo(FCoreStyle::GetDefaultFont(), UDrawPrimitiveDebuggerUserSettings::GetFontSize())) ] .IsChecked(this, &SDrawPrimitiveDebugger::IsLiveCaptureChecked) .OnCheckStateChanged(this, &SDrawPrimitiveDebugger::OnToggleLiveCapture) ]*/ // TODO: Re-enable after the performance issues have been fixed ] +SVerticalBox::Slot() .Padding(6, 6) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(5) [ SNew(SScrollBox) .Orientation(Orient_Vertical) .ConsumeMouseWheel(EConsumeMouseWheel::Always) +SScrollBox::Slot() [ Table.ToSharedRef() ] ] + SHorizontalBox::Slot() .FillWidth(5) [ SAssignNew(DetailView, SPrimitiveDebuggerDetailView) .PrimitiveDebugger(SharedThis(this)) .Visibility(this, &SDrawPrimitiveDebugger::DetailsPanelVisibility) ] ] ]
```

<a id="sym-946118"></a>

## SDrawPrimitiveDebugger::Tick

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.cpp, строка 1084 · function

```
void SDrawPrimitiveDebugger::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 1084–1088

```
1086 Вызывает SCompoundWidget::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
1087 Вызывает RedrawAllDebugBounds()
```

<a id="sym-946119"></a>

## SDrawPrimitiveDebugger::GetFilterText

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.cpp, строка 1090 · function

```
FText SDrawPrimitiveDebugger::GetFilterText() const
```

AST · строки 1090–1093

```
1092 Возвращает FilterText
```

<a id="sym-946120"></a>

## SDrawPrimitiveDebugger::OnFilterTextChanged

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.cpp, строка 1095 · function

```
void SDrawPrimitiveDebugger::OnFilterTextChanged(const FText & InFilterText)
```

AST · строки 1095–1103

```
1097 Записывает в FilterText значение InFilterText
1098 Вызывает UpdateVisibleRows()
1099 Если (Table.IsValid())
1101   Вызывает Table->RequestListRefresh()
```

<a id="sym-946121"></a>

## SDrawPrimitiveDebugger::OnFilterTextCommitted

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.cpp, строка 1105 · function

```
void SDrawPrimitiveDebugger::OnFilterTextCommitted(const FText & NewText,ETextCommit::Type CommitInfo)
```

AST · строки 1105–1112

```
1107 Если (CommitInfo == ETextCommit::OnCleared)
1109   Вызывает SearchBox->SetText(FText::GetEmpty())
1110   Вызывает OnFilterTextChanged(FText::GetEmpty())
```

<a id="sym-946122"></a>

## SDrawPrimitiveDebugger::MakeRowWidget

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.cpp, строка 1114 · function

```
TSharedRef<ITableRow> SDrawPrimitiveDebugger::MakeRowWidget(FPrimitiveRowDataPtr InRowDataPtr,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 1114–1119

```
1116 Возвращает SNew(SDrawPrimitiveDebuggerListViewRow, OwnerTable) .DrawPrimitiveDebugger(SharedThis(this)) .RowDataPtr(InRowDataPtr)
```

<a id="sym-946123"></a>

## SDrawPrimitiveDebugger::UpdateVisibleRows

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.cpp, строка 1121 · function

```
void SDrawPrimitiveDebugger::UpdateVisibleRows()
```

AST · строки 1121–1189

```
1123 Если (FilterText.IsEmptyOrWhitespace())
1125   Записывает в VisibleEntries значение AvailableEntries
1127 Иначе
1129   Вызывает VisibleEntries.Empty()
1131   Объявляет — const FString& ActiveFilterString = FilterText.ToString();
1132   Перебор — for (const FPrimitiveRowDataPtr& RowData : AvailableEntries)
1134     Если (!RowData.IsValid() || !RowData->IsPrimitiveValid())
1136       Переходит к следующей итерации — continue;
1138     Объявляет — bool bPassesFilter = false;
1139     Объявляет — UObject* Component = RowData->ComponentInterface->GetUObject();
1141     Если (RowData->Name.Contains(ActiveFilterString))
1143       Записывает в bPassesFilter значение true
1145     Иначе
1145       Если (RowData->Owner.IsValid() && (RowData->Owner->GetClass()->GetName().Contains(ActiveFilterString) || RowData->Owner->GetFullName().Contains(ActiveFilterString)))
1149         Записывает в bPassesFilter значение true
1151       Иначе
1151         Если (IsValid(Component->GetClass()) && Component->GetClass()->GetName().Contains(ActiveFilterString))
1153           Записывает в bPassesFilter значение true
1155         Иначе
1157           Перебор — for (const TWeakObjectPtr<UMaterialInterface> Material : RowData->Materials)
1159             Если (Material.IsValid() && IsValid(Material->GetMaterial()))
1161               Если (Material->GetMaterial()->GetName().Contains(ActiveFilterString))
1163                 Записывает в bPassesFilter значение true
1164                 Выходит из ближайшего цикла или switch — break;
1166               Объявляет — TArray<UTexture*> Textures;
1167               Вызывает Material->GetUsedTextures(Textures, GetCurrentMaterialQualityLevelChecked(), GetMaxShaderPlatformChecked())
1168               Объявляет — const int32 TexCount = Textures.Num();
1169               Цикл — for (int t = 0; t < TexCount; t++)
1171                 Если (IsValid(Textures[t]) && Textures[t]->GetName().Contains(ActiveFilterString))
1173                   Записывает в bPassesFilter значение true
1174                   Выходит из ближайшего цикла или switch — break;
1177               Если (bPassesFilter)
1177                 Выходит из ближайшего цикла или switch — break;
1182     Если (bPassesFilter)
1184       Вызывает VisibleEntries.Add(RowData)
1188 Вызывает SortRows()
```

<a id="sym-946124"></a>

## SDrawPrimitiveDebugger::SortRows

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.cpp, строка 1191 · function

```
void SDrawPrimitiveDebugger::SortRows()
```

AST · строки 1191–1199

```
1193 Вызывает VisibleEntries.Sort([this](FPrimitiveRowDataPtr A, FPrimitiveRowDataPtr B) { const bool bPinnedA = IsEntryPinned(A->ComponentId); const bool bPinnedB = IsEntryPinned(B->ComponentId); return (bPinnedA && !bPinnedB) || ((bPinnedA == bPinnedB) && *A < *B); // Put pinned entries first })
```

<a id="sym-946125"></a>

## SDrawPrimitiveDebugger::SortRows::__anon85a36e6f0102

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.cpp, строка 1194 · function

```
SDrawPrimitiveDebugger::SortRows::__anon85a36e6f0102(FPrimitiveRowDataPtr A, FPrimitiveRowDataPtr B)
```

Лямбда AST · строки 1194–1198

```
1193 Захват лямбды — [this]
1195 Объявляет — const bool bPinnedA = IsEntryPinned(A->ComponentId);
1196 Объявляет — const bool bPinnedB = IsEntryPinned(B->ComponentId);
1197 Возвращает (bPinnedA && !bPinnedB) || ((bPinnedA == bPinnedB) && *A < *B)
```

<a id="sym-946126"></a>

## SDrawPrimitiveDebugger::Refresh

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.cpp, строка 1201 · function

```
void SDrawPrimitiveDebugger::Refresh()
```

AST · строки 1201–1260

```
1203 Вызывает SCOPE_CYCLE_COUNTER(STAT_PrimitiveDebuggerRefresh)
1204 Вызывает OnRowSelectionChanged(nullptr, ESelectInfo::Direct)
1205 Вызывает AvailableEntries.Empty()
1207 Объявляет — TSet<FPrimitiveComponentId> OutdatedEntries;
1209 Вызывает Entries.GetKeys(OutdatedEntries)
1213 Вызывает SCOPE_CYCLE_COUNTER(STAT_PrimitiveDebuggerRefreshGather)
1214 Вызывает FViewDebugInfo::Get().ForEachPrimitive([this, &OutdatedEntries](const FViewDebugInfo::FPrimitiveInfo& Primitive) { FPrimitiveDebuggerEntry* ExistingEntry = Entries.Find(Primitive.ComponentId); if (!ExistingEntry && Primitive.PrimitiveSceneInfo && Primitive.IsPrimitiveValid()) { // Add the new entry FPrimitiveDebuggerEntry& NewEntry = Entries.Add(Primitive.ComponentId, FPrimitiveDebuggerEntry(Primitive)); const UPrimitiveComponent* Component = Primitive.ComponentInterface->GetUObject<UPrimitiveComponent>(); if (IsValid(Component) && !Component->GetVisibleFlag()) { NewEntry.bHidden = true; NewEntry.bRetainDuringRefresh = true; } AvailableEntries.Add(NewEntry.Data); } else if (ExistingEntry) { // Get the latest version of the primitive data and make the entry available ExistingEntry->Data = MakeShared<const FViewDebugInfo::FPrimitiveInfo>(Primitive); AvailableEntries.Add(ExistingEntry->Data); OutdatedEntries.Remove(Primitive.ComponentId); } })
1240 Перебор — for (const FPrimitiveComponentId& EntryId : OutdatedEntries)
1242   Объявляет — const FPrimitiveDebuggerEntry* Entry = Entries.Find(EntryId);
1243   Если (Entry && Entry->bRetainDuringRefresh && Entry->Data.IsValid() && Entry->Data->IsPrimitiveValid())
1245     Вызывает AvailableEntries.Add(Entry->Data)
1247   Иначе
1247     Если (Entry)
1249       Вызывает FlushDebugVisualizationsForEntry(EntryId)
1250       Вызывает Entries.Remove(EntryId)
1254 Вызывает SCOPE_CYCLE_COUNTER(STAT_PrimitiveDebuggerUpdateVis)
1255 Вызывает UpdateVisibleRows()
1256 Если (Table.IsValid())
1258   Вызывает Table->RequestListRefresh()
```

<a id="sym-946127"></a>

## SDrawPrimitiveDebugger::Refresh::__anon85a36e6f0202

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.cpp, строка 1215 · function

```
SDrawPrimitiveDebugger::Refresh::__anon85a36e6f0202(const FViewDebugInfo::FPrimitiveInfo& Primitive)
```

Лямбда AST · строки 1215–1236

```
1214 Захват лямбды — [this, &OutdatedEntries]
1216 Объявляет — FPrimitiveDebuggerEntry* ExistingEntry = Entries.Find(Primitive.ComponentId);
1217 Если (!ExistingEntry && Primitive.PrimitiveSceneInfo && Primitive.IsPrimitiveValid())
1220   Объявляет — FPrimitiveDebuggerEntry& NewEntry = Entries.Add(Primitive.ComponentId, FPrimitiveDebuggerEntry(Primitive));
1221   Объявляет — const UPrimitiveComponent* Component = Primitive.ComponentInterface->GetUObject<UPrimitiveComponent>();
1222   Если (IsValid(Component) && !Component->GetVisibleFlag())
1224     Записывает в NewEntry.bHidden значение true
1225     Записывает в NewEntry.bRetainDuringRefresh значение true
1227   Вызывает AvailableEntries.Add(NewEntry.Data)
1229 Иначе
1229   Если (ExistingEntry)
1232     Записывает в ExistingEntry->Data значение MakeShared<const FViewDebugInfo::FPrimitiveInfo>(Primitive)
1233     Вызывает AvailableEntries.Add(ExistingEntry->Data)
1234     Вызывает OutdatedEntries.Remove(Primitive.ComponentId)
```

<a id="sym-946128"></a>

## SDrawPrimitiveDebugger::ClearAllEntries

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.cpp, строка 1262 · function

```
void SDrawPrimitiveDebugger::ClearAllEntries()
```

AST · строки 1262–1274

```
1264 Вызывает DetailView->ReleaseSelection()
1265 Записывает в Selection значение nullptr
1266 Вызывает ResetDebuggerChanges()
1267 Вызывает Entries.Empty()
1268 Вызывает AvailableEntries.Empty()
1269 Вызывает UpdateVisibleRows()
1270 Если (Table.IsValid())
1272   Вызывает Table->RequestListRefresh()
```

<a id="sym-946129"></a>

## SDrawPrimitiveDebugger::SetActiveWorld

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.cpp, строка 1276 · function

```
void SDrawPrimitiveDebugger::SetActiveWorld(UWorld * World)
```

AST · строки 1276–1292

```
1278 Если (ActiveWorld == World)
1280   Завершает вызов без значения
1282 Вызывает ResetDebuggerChanges()
1283 Если (ActiveWorld.IsValid())
1285   Вызывает ActiveWorld->RemoveOnPreUnregisterAllActorComponentsHandler(ActorComponentsUnregisteredHandle)
1287 Если (IsValid(World))
1289   Записывает в ActorComponentsUnregisteredHandle значение World->AddOnPreUnregisterAllActorComponentsHandler(FOnPreUnregisterAllActorComponents::FDelegate::CreateRaw(this, &SDrawPrimitiveDebugger::HandleActorCleanup))
1291 Записывает в ActiveWorld значение World
```

<a id="sym-946130"></a>

## SDrawPrimitiveDebugger::RemoveEntry

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.cpp, строка 1294 · function

```
void SDrawPrimitiveDebugger::RemoveEntry(FPrimitiveRowDataPtr Entry)
```

AST · строки 1294–1312

```
1296 Если (!Entry.IsValid())
1298   Завершает вызов без значения
1300 Вызывает AvailableEntries.Remove(Entry)
1301 Если (Selection && Selection->Data->ComponentId == Entry->ComponentId)
1303   Вызывает OnRowSelectionChanged(nullptr, ESelectInfo::Direct)
1305 Вызывает FlushDebugVisualizationsForEntry(Entry->ComponentId)
1306 Вызывает Entries.Remove(Entry->ComponentId)
1307 Вызывает VisibleEntries.Remove(Entry)
1308 Если (Table.IsValid())
1310   Вызывает Table->RequestListRefresh()
```

<a id="sym-946131"></a>

## SDrawPrimitiveDebugger::AddColumn

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.cpp, строка 1314 · function

```
void SDrawPrimitiveDebugger::AddColumn(const FText & Name,const FName & ColumnId)
```

AST · строки 1314–1328

```
1316 Объявляет — const TSharedRef<FSlateFontMeasure> FontMeasure = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
1317 Объявляет — const FSlateFontInfo FontInfo = FSlateFontInfo(FCoreStyle::GetDefaultFont(), 12);
1318 Объявляет — const FName VisibilityColumn("Visible");
1319 Объявляет — const FName PinColumn("Pin");
1320 Объявляет — SHeaderRow::FColumn::FArguments& NewColumnArgs = SHeaderRow::Column(ColumnId) .DefaultLabel(Name);
1323 Если (ColumnId.IsEqual(VisibilityColumn) || ColumnId.IsEqual(PinColumn))
1325   Записывает в NewColumnArgs значение NewColumnArgs.FixedWidth(FontMeasure->Measure(Name, FontInfo).X)
1327 Вызывает ColumnHeader->AddColumn(NewColumnArgs)
```

<a id="sym-946132"></a>

## SDrawPrimitiveDebugger::OnChangeEntryVisibility

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.cpp, строка 1330 · function

```
void SDrawPrimitiveDebugger::OnChangeEntryVisibility(ECheckBoxState State,FPrimitiveRowDataPtr Data)
```

AST · строки 1330–1352

```
1332 Если (!Data.IsValid() || !Data->IsPrimitiveValid())
1334   Завершает вызов без значения
1336 Объявляет — FPrimitiveDebuggerEntry* Entry = Data.IsValid() ? Entries.Find(Data->ComponentId) : nullptr;
1337 Объявляет — UPrimitiveComponent* Component = Data->ComponentInterface->GetUObject<UPrimitiveComponent>();
1338 Если (Entry && IsValid(Component) && State != ECheckBoxState::Undetermined)
1340   Вызывает Component->SetVisibility(State == ECheckBoxState::Checked)
1341   Если (State == ECheckBoxState::Unchecked)
1343     Записывает в Entry->bHidden значение true
1344     Записывает в Entry->bRetainDuringRefresh значение true
1346   Иначе
1346     Если (State == ECheckBoxState::Checked)
1348       Записывает в Entry->bHidden значение false
1349       Записывает в Entry->bRetainDuringRefresh значение false
```

<a id="sym-946133"></a>

## SDrawPrimitiveDebugger::IsEntryVisible

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.cpp, строка 1354 · function

```
bool SDrawPrimitiveDebugger::IsEntryVisible(FPrimitiveComponentId EntryId) const
```

AST · строки 1354–1358

```
1356 Объявляет — const FPrimitiveDebuggerEntry* Entry = Entries.Find(EntryId);
1357 Возвращает Entry && !Entry->bHidden
```

<a id="sym-946134"></a>

## SDrawPrimitiveDebugger::IsEntryVisible

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.cpp, строка 1360 · function

```
bool SDrawPrimitiveDebugger::IsEntryVisible(FPrimitiveRowDataPtr Data) const
```

AST · строки 1360–1363

```
1362 Возвращает Data.IsValid() ? IsEntryVisible(Data->ComponentId) : false
```

<a id="sym-946135"></a>

## SDrawPrimitiveDebugger::OnRowSelectionChanged

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.cpp, строка 1365 · function

```
void SDrawPrimitiveDebugger::OnRowSelectionChanged(FPrimitiveRowDataPtr InNewSelection,ESelectInfo::Type InSelectInfo)
```

AST · строки 1365–1388

```
1367 Если (Selection && Selection->Data == InNewSelection)
1369   Завершает вызов без значения
1371 Вызывает DetailView->ReleaseSelection()
1373 Если (Selection)
1375   Записывает в Selection->bSelected значение false
1378 Если (InNewSelection.IsValid())
1380   Записывает в Selection значение Entries.Find(InNewSelection->ComponentId)
1381   Записывает в Selection->bSelected значение true
1383 Иначе
1385   Записывает в Selection значение nullptr
1387 Вызывает DetailView->UpdateSelection()
```

<a id="sym-946136"></a>

## SDrawPrimitiveDebugger::DetailsPanelVisibility

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.cpp, строка 1390 · function

```
EVisibility SDrawPrimitiveDebugger::DetailsPanelVisibility() const
```

AST · строки 1390–1393

```
1392 Возвращает Selection && Selection->Data.IsValid() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-946137"></a>

## SDrawPrimitiveDebugger::OnChangeEntryPinned

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.cpp, строка 1395 · function

```
void SDrawPrimitiveDebugger::OnChangeEntryPinned(ECheckBoxState State,FPrimitiveRowDataPtr Data)
```

AST · строки 1395–1407

```
1397 Если (State != ECheckBoxState::Undetermined && Data.IsValid())
1399   Объявляет — FPrimitiveDebuggerEntry* Entry = Entries.Find(Data->ComponentId);
1400   Записывает в Entry->bPinned значение State == ECheckBoxState::Checked
1402 Вызывает UpdateVisibleRows()
1403 Если (Table.IsValid())
1405   Вызывает Table->RequestListRefresh()
```

<a id="sym-946138"></a>

## SDrawPrimitiveDebugger::IsEntryPinned

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.cpp, строка 1409 · function

```
bool SDrawPrimitiveDebugger::IsEntryPinned(FPrimitiveComponentId EntryId) const
```

AST · строки 1409–1413

```
1411 Объявляет — const FPrimitiveDebuggerEntry* Entry = Entries.Find(EntryId);
1412 Возвращает Entry && Entry->bPinned
```

<a id="sym-946139"></a>

## SDrawPrimitiveDebugger::IsEntryPinned

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.cpp, строка 1415 · function

```
bool SDrawPrimitiveDebugger::IsEntryPinned(FPrimitiveRowDataPtr Data) const
```

AST · строки 1415–1418

```
1417 Возвращает Data.IsValid() ? IsEntryPinned(Data->ComponentId) : false
```

<a id="sym-946140"></a>

## SDrawPrimitiveDebugger::SetForcedLODForEntry

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.cpp, строка 1420 · function

```
void SDrawPrimitiveDebugger::SetForcedLODForEntry(FPrimitiveComponentId EntryId,int32 NewForcedLOD)
```

AST · строки 1420–1470

```
1422 Если (FPrimitiveDebuggerEntry* Entry = Entries.Find(EntryId))
1424   Если (!Entry->Data.IsValid() || !Entry->Data->IsPrimitiveValid())
1426     Завершает вызов без значения
1428   Если (UStaticMeshComponent* StaticMesh = Cast<UStaticMeshComponent>(Entry->Data->ComponentUObject.Get()))
1430     Если (StaticMesh->ForcedLodModel == NewForcedLOD)
1432       Завершает вызов без значения
1435     Если (!Entry->bHasForcedLOD)
1438       Записывает в Entry->DesiredForcedLOD значение StaticMesh->ForcedLodModel
1439       Записывает в Entry->bHasForcedLOD значение true
1442     Вызывает StaticMesh->SetForcedLodModel(NewForcedLOD)
1445   Иначе
1445     Если (USkinnedMeshComponent* SkinnedMesh = Cast<USkinnedMeshComponent>(Entry->Data->ComponentUObject.Get()))
1447       Если (SkinnedMesh->GetForcedLOD() == NewForcedLOD)
1449         Завершает вызов без значения
1451       Если (!Entry->bHasForcedLOD)
1454         Записывает в Entry->DesiredForcedLOD значение SkinnedMesh->GetForcedLOD()
1455         Записывает в Entry->bHasForcedLOD значение true
1458       Вызывает SkinnedMesh->SetForcedLOD(NewForcedLOD)
1461     Иначе
1461       Завершает вызов без значения
1463   Если (NewForcedLOD == Entry->DesiredForcedLOD)
1467     Записывает в Entry->bHasForcedLOD значение false
```

<a id="sym-946141"></a>

## SDrawPrimitiveDebugger::ResetForcedLODForEntry

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.cpp, строка 1472 · function

```
void SDrawPrimitiveDebugger::ResetForcedLODForEntry(FPrimitiveComponentId EntryId)
```

AST · строки 1472–1490

```
1474 Если (FPrimitiveDebuggerEntry* Entry = Entries.Find(EntryId))
1476   Если (!Entry->bHasForcedLOD || !Entry->Data.IsValid() || !Entry->Data->IsPrimitiveValid())
1478     Завершает вызов без значения
1480   Если (UStaticMeshComponent* StaticMesh = Cast<UStaticMeshComponent>(Entry->Data->ComponentUObject.Get()))
1482     Вызывает StaticMesh->SetForcedLodModel(Entry->DesiredForcedLOD)
1484   Иначе
1484     Если (USkinnedMeshComponent* SkinnedMesh = Cast<USkinnedMeshComponent>(Entry->Data->ComponentUObject.Get()))
1486       Вызывает SkinnedMesh->SetForcedLOD(Entry->DesiredForcedLOD)
1488   Записывает в Entry->bHasForcedLOD значение false
```

<a id="sym-946142"></a>

## SDrawPrimitiveDebugger::DoesEntryHaveForcedLOD

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.cpp, строка 1492 · function

```
bool SDrawPrimitiveDebugger::DoesEntryHaveForcedLOD(FPrimitiveComponentId EntryId) const
```

AST · строки 1492–1508

```
1494 Если (const FPrimitiveDebuggerEntry* Entry = Entries.Find(EntryId))
1496   Объявляет — bool bHasForcedLOD = false;
1497   Если (const UStaticMeshComponent* StaticMesh = Cast<UStaticMeshComponent>(Entry->Data->ComponentUObject.Get()))
1499     Записывает в bHasForcedLOD значение StaticMesh->ForcedLodModel != 0
1501   Иначе
1501     Если (const USkinnedMeshComponent* SkinnedMesh = Cast<USkinnedMeshComponent>(Entry->Data->ComponentUObject.Get()))
1503       Записывает в bHasForcedLOD значение SkinnedMesh->GetForcedLOD() != 0
1505   Возвращает bHasForcedLOD
1507 Возвращает false
```

<a id="sym-946143"></a>

## SDrawPrimitiveDebugger::SetForceDisabledNaniteForEntry

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.cpp, строка 1510 · function

```
void SDrawPrimitiveDebugger::SetForceDisabledNaniteForEntry(FPrimitiveComponentId EntryId,bool bForceDisableNanite)
```

AST · строки 1510–1543

```
1512 Если (FPrimitiveDebuggerEntry* Entry = Entries.Find(EntryId))
1514   Если (!Entry->Data.IsValid() || !Entry->Data->IsPrimitiveValid())
1516     Завершает вызов без значения
1518   Объявляет — UStaticMeshComponent* StaticMesh = Cast<UStaticMeshComponent>(Entry->Data->ComponentUObject.Get());
1519   Если (!IsValid(StaticMesh))
1521     Завершает вызов без значения
1524   Если (StaticMesh->bForceDisableNanite == bForceDisableNanite)
1526     Завершает вызов без значения
1528   Если (!Entry->bHasForceDisabledNanite)
1531     Записывает в Entry->bDesiredForceDisabledNaniteState значение StaticMesh->bForceDisableNanite
1532     Записывает в Entry->bHasForceDisabledNanite значение true
1535   Вызывает StaticMesh->SetForceDisableNanite(bForceDisableNanite)
1537   Если (bForceDisableNanite == Entry->bDesiredForceDisabledNaniteState)
1540     Записывает в Entry->bHasForceDisabledNanite значение false
```

<a id="sym-946144"></a>

## SDrawPrimitiveDebugger::SetShowDebugBoundsForEntry

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.cpp, строка 1545 · function

```
void SDrawPrimitiveDebugger::SetShowDebugBoundsForEntry(FPrimitiveComponentId EntryId,bool bShowDebugBounds)
```

AST · строки 1545–1575

```
1547 Ветка препроцессора — #if PRIMITIVE_DEBUGGER_SUPPORT_DEBUG_VISUALIZATIONS
1548   Если (ActiveWorld.IsValid() && EntryId.IsValid())
1550     Объявляет — FPrimitiveDebuggerEntry* Entry = Entries.Find(EntryId);
1551     Если (Entry && bShowDebugBounds != Entry->bShowingDebugBounds)
1553       Если (ULineBatchComponent* const LineBatcher = ActiveWorld->GetLineBatcher(UWorld::ELineBatcherType::WorldPersistent))
1555         Если (bShowDebugBounds && Entry->Data.IsValid() && Entry->Data->IsPrimitiveValid())
1557           Объявляет — const FBoxSphereBounds Bounds = Entry->Data->ComponentInterface->GetBounds();
1558           Объявляет — const FColor Color = Entry->bSelected ? FColor::Yellow : FColor::Orange;
1559           Объявляет — const float Thickness = Entry->bSelected ? 1.25f : 1.0f;
1560           Вызывает LineBatcher->DrawBox(Bounds.Origin, Bounds.BoxExtent, Entry->Data->ComponentInterface->GetTransform().GetRotation(), Color, -1.0f, SDPG_World, Thickness, EntryId.PrimIDValue)
1562           Записывает в Entry->bShowingDebugBounds значение true
1563           Вызывает EntriesShowingDebugBounds.Add(EntryId)
1565         Иначе
1567           Вызывает LineBatcher->ClearBatch(EntryId.PrimIDValue)
1568           Записывает в Entry->bShowingDebugBounds значение false
1569           Вызывает EntriesShowingDebugBounds.Remove(EntryId)
```

<a id="sym-946145"></a>

## SDrawPrimitiveDebugger::IsEntryShowingDebugBounds

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.cpp, строка 1577 · function

```
bool SDrawPrimitiveDebugger::IsEntryShowingDebugBounds(FPrimitiveComponentId EntryId) const
```

AST · строки 1577–1585

```
1579 Ветка препроцессора — #if PRIMITIVE_DEBUGGER_SUPPORT_DEBUG_VISUALIZATIONS
1580   Объявляет — const FPrimitiveDebuggerEntry* Entry = Entries.Find(EntryId);
1581   Возвращает Entry && Entry->bShowingDebugBounds
1582   Ветка препроцессора — #else
1583     Возвращает false
```

<a id="sym-946146"></a>

## SDrawPrimitiveDebugger::RedrawAllDebugBounds

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.cpp, строка 1587 · function

```
void SDrawPrimitiveDebugger::RedrawAllDebugBounds() const
```

AST · строки 1587–1610

```
1589 Ветка препроцессора — #if PRIMITIVE_DEBUGGER_SUPPORT_DEBUG_VISUALIZATIONS
1590   Если (ActiveWorld.IsValid())
1592     Если (ULineBatchComponent* const LineBatcher = ActiveWorld->GetLineBatcher(UWorld::ELineBatcherType::WorldPersistent))
1594       Перебор — for (const FPrimitiveComponentId EntryId : EntriesShowingDebugBounds)
1596         Объявляет — const FPrimitiveDebuggerEntry* Entry = Entries.Find(EntryId);
1597         Если (Entry && Entry->Data.IsValid() && Entry->Data->IsPrimitiveValid())
1599           Объявляет — const FBoxSphereBounds Bounds = Entry->Data->ComponentInterface->GetBounds();
1600           Вызывает LineBatcher->ClearBatch(EntryId.PrimIDValue)
1601           Объявляет — const FColor Color = Entry->bSelected ? FColor::Yellow : FColor::Orange;
1602           Объявляет — const float Thickness = Entry->bSelected ? 1.25f : 1.0f;
1603           Вызывает LineBatcher->DrawBox(Bounds.Origin, Bounds.BoxExtent, Entry->Data->ComponentInterface->GetTransform().GetRotation(), Color, -1.0f, SDPG_World, Thickness, EntryId.PrimIDValue)
```

<a id="sym-946147"></a>

## SDrawPrimitiveDebugger::FlushAllDebugBounds

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.cpp, строка 1612 · function

```
void SDrawPrimitiveDebugger::FlushAllDebugBounds()
```

AST · строки 1612–1627

```
1614 Ветка препроцессора — #if PRIMITIVE_DEBUGGER_SUPPORT_DEBUG_VISUALIZATIONS
1615   Если (ActiveWorld.IsValid())
1617     Если (ULineBatchComponent* const LineBatcher = ActiveWorld->GetLineBatcher(UWorld::ELineBatcherType::WorldPersistent))
1619       Перебор — for (const FPrimitiveComponentId Entry : EntriesShowingDebugBounds)
1621         Вызывает LineBatcher->ClearBatch(Entry.PrimIDValue)
1625   Вызывает EntriesShowingDebugBounds.Empty()
```

<a id="sym-946148"></a>

## SDrawPrimitiveDebugger::SetShowDebugBonesForEntry

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.cpp, строка 1629 · function

```
void SDrawPrimitiveDebugger::SetShowDebugBonesForEntry(FPrimitiveComponentId EntryId,bool bShowDebugBones)
```

AST · строки 1629–1661

```
1631 Ветка препроцессора — #if PRIMITIVE_DEBUGGER_SUPPORT_DEBUG_VISUALIZATIONS
1632   Если (FPrimitiveDebuggerEntry* Entry = Entries.Find(EntryId))
1634     Если (!Entry->Data.IsValid() || !Entry->Data->IsPrimitiveValid())
1636       Завершает вызов без значения
1639     Объявляет — USkinnedMeshComponent* SkinnedMesh = Cast<USkinnedMeshComponent>(Entry->Data->ComponentUObject.Get());
1640     Если (!IsValid(SkinnedMesh))
1642       Завершает вызов без значения
1645     Объявляет — const bool bCurrentState = SkinnedMesh->ShouldDrawDebugSkeleton();
1646     Если (bCurrentState && !bShowDebugBones)
1648       Вызывает SkinnedMesh->SetDebugDrawColor(FLinearColor::Transparent)
1649       Вызывает SkinnedMesh->SetDrawDebugSkeleton(false)
1650       Вызывает SkinnedMesh->MarkRenderStateDirty()
1652     Иначе
1652       Если (!bCurrentState && bShowDebugBones)
1654         Вызывает SkinnedMesh->SetDebugDrawColor(Entry->bSelected ? FLinearColor::Yellow : FLinearColor(FColor::Orange))
1655         Вызывает SkinnedMesh->SetDrawDebugSkeleton(true)
1656         Вызывает SkinnedMesh->MarkRenderStateDirty()
1658     Записывает в Entry->bShowingDebugBones значение bShowDebugBones
```

<a id="sym-946149"></a>

## SDrawPrimitiveDebugger::IsEntryShowingDebugBones

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.cpp, строка 1663 · function

```
bool SDrawPrimitiveDebugger::IsEntryShowingDebugBones(FPrimitiveComponentId EntryId) const
```

AST · строки 1663–1671

```
1665 Ветка препроцессора — #if PRIMITIVE_DEBUGGER_SUPPORT_DEBUG_VISUALIZATIONS
1666   Объявляет — const FPrimitiveDebuggerEntry* Entry = Entries.Find(EntryId);
1667   Возвращает Entry ? Entry->bShowingDebugBones : false
1668   Ветка препроцессора — #else
1669     Возвращает false
```

<a id="sym-946150"></a>

## SDrawPrimitiveDebugger::FlushAllDebugBones

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.cpp, строка 1673 · function

```
void SDrawPrimitiveDebugger::FlushAllDebugBones()
```

AST · строки 1673–1691

```
1675 Ветка препроцессора — #if PRIMITIVE_DEBUGGER_SUPPORT_DEBUG_VISUALIZATIONS
1676   Перебор — for (auto& [PrimitiveId, Entry] : Entries)
1678     Если (!Entry.bShowingDebugBones || !Entry.Data.IsValid() || !Entry.Data->IsPrimitiveValid())
1680       Переходит к следующей итерации — continue;
1682     Если (USkinnedMeshComponent* SkinnedMesh = Cast<USkinnedMeshComponent>(Entry.Data->ComponentUObject.Get()))
1684       Вызывает SkinnedMesh->SetDebugDrawColor(FLinearColor::Transparent)
1685       Вызывает SkinnedMesh->SetDrawDebugSkeleton(false)
1686       Вызывает SkinnedMesh->MarkRenderStateDirty()
1688     Записывает в Entry.bShowingDebugBones значение false
```

<a id="sym-946151"></a>

## SDrawPrimitiveDebugger::FlushDebugVisualizationsForEntry

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.cpp, строка 1693 · function

```
void SDrawPrimitiveDebugger::FlushDebugVisualizationsForEntry(FPrimitiveComponentId EntryId)
```

AST · строки 1693–1697

```
1695 Вызывает SetShowDebugBoundsForEntry(EntryId, false)
1696 Вызывает SetShowDebugBonesForEntry(EntryId, false)
```

<a id="sym-946152"></a>

## SDrawPrimitiveDebugger::FlushAllDebugVisualizations

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.cpp, строка 1699 · function

```
void SDrawPrimitiveDebugger::FlushAllDebugVisualizations()
```

AST · строки 1699–1703

```
1701 Вызывает FlushAllDebugBounds()
1702 Вызывает FlushAllDebugBones()
```

<a id="sym-946153"></a>

## SDrawPrimitiveDebugger::ResetDebuggerChanges

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.cpp, строка 1705 · function

```
void SDrawPrimitiveDebugger::ResetDebuggerChanges()
```

AST · строки 1705–1753

```
1707 Перебор — for (auto& [PrimitiveId, Entry] : Entries)
1709   Если (!Entry.Data.IsValid() || !Entry.Data->IsPrimitiveValid())
1711     Переходит к следующей итерации — continue;
1713   Объявляет — UPrimitiveComponent* Component = Entry.Data->ComponentInterface->GetUObject<UPrimitiveComponent>();
1714   Если (Entry.bHidden)
1716     Вызывает Component->SetVisibility(true)
1717     Записывает в Entry.bHidden значение false
1718     Записывает в Entry.bRetainDuringRefresh значение false
1720   Если (Entry.bHasForcedLOD)
1722     Вызывает ResetForcedLODForEntry(PrimitiveId)
1724   Если (Entry.bHasForceDisabledNanite)
1726     Вызывает SetForceDisabledNaniteForEntry(PrimitiveId, Entry.bDesiredForceDisabledNaniteState)
1728   Ветка препроцессора — #if PRIMITIVE_DEBUGGER_SUPPORT_DEBUG_VISUALIZATIONS
1729     Если (Entry.bShowingDebugBones)
1731       Если (USkinnedMeshComponent* SkinnedMesh = Cast<USkinnedMeshComponent>(Component))
1733         Вызывает SkinnedMesh->SetDebugDrawColor(FLinearColor::Transparent)
1734         Вызывает SkinnedMesh->SetDrawDebugSkeleton(false)
1735         Вызывает SkinnedMesh->MarkRenderStateDirty()
1737       Записывает в Entry.bShowingDebugBones значение false
1739     Если (Entry.bShowingDebugBounds)
1741       Если (ActiveWorld.IsValid())
1743         Если (ULineBatchComponent* const LineBatcher = ActiveWorld->GetLineBatcher(UWorld::ELineBatcherType::WorldPersistent))
1745           Вызывает LineBatcher->ClearBatch(PrimitiveId.PrimIDValue)
1748       Записывает в Entry.bShowingDebugBounds значение false
1752 Вызывает EntriesShowingDebugBounds.Empty()
```

<a id="sym-946154"></a>

## SDrawPrimitiveDebugger::CanCaptureSingleFrame

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.cpp, строка 1755 · function

```
bool SDrawPrimitiveDebugger::CanCaptureSingleFrame() const
```

AST · строки 1755–1758

```
1757 Возвращает IDrawPrimitiveDebugger::IsAvailable() && !IDrawPrimitiveDebugger::Get().IsLiveCaptureEnabled()
```

<a id="sym-946155"></a>

## SDrawPrimitiveDebugger::OnRefreshClick

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.cpp, строка 1760 · function

```
FReply SDrawPrimitiveDebugger::OnRefreshClick()
```

AST · строки 1760–1764

```
1762 Вызывает IDrawPrimitiveDebugger::Get().CaptureSingleFrame()
1763 Возвращает FReply::Handled()
```

<a id="sym-946156"></a>

## SDrawPrimitiveDebugger::OnSaveClick

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.cpp, строка 1766 · function

```
FReply SDrawPrimitiveDebugger::OnSaveClick()
```

AST · строки 1766–1770

```
1768 Вызывает FViewDebugInfo::Get().DumpToCSV()
1769 Возвращает FReply::Handled()
```

<a id="sym-946157"></a>

## SDrawPrimitiveDebugger::IsLiveCaptureChecked

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.cpp, строка 1772 · function

```
ECheckBoxState SDrawPrimitiveDebugger::IsLiveCaptureChecked() const
```

AST · строки 1772–1775

```
1774 Возвращает IDrawPrimitiveDebugger::Get().IsLiveCaptureEnabled() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-946158"></a>

## SDrawPrimitiveDebugger::OnToggleLiveCapture

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.cpp, строка 1777 · function

```
void SDrawPrimitiveDebugger::OnToggleLiveCapture(ECheckBoxState state)
```

AST · строки 1777–1787

```
1779 Если (state == ECheckBoxState::Checked)
1781   Вызывает IDrawPrimitiveDebugger::Get().EnableLiveCapture()
1783 Иначе
1783   Если (state == ECheckBoxState::Unchecked)
1785     Вызывает IDrawPrimitiveDebugger::Get().DisableLiveCapture()
```

<a id="sym-946159"></a>

## SDrawPrimitiveDebugger::GetCurrentSelection

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.cpp, строка 1789 · function

```
FPrimitiveRowDataPtr SDrawPrimitiveDebugger::GetCurrentSelection() const
```

Выбирает возвращаемое выражение по условию Selection. При истинном условии вычисляется Selection->Data, при ложном — nullptr.

AST · строки 1789–1792

```
1791 Возвращает Selection ? Selection->Data : nullptr
```

<a id="sym-946160"></a>

## SDrawPrimitiveDebugger::GetCurrentSelectionId

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.cpp, строка 1794 · function

```
FPrimitiveComponentId SDrawPrimitiveDebugger::GetCurrentSelectionId() const
```

AST · строки 1794–1797

```
1796 Возвращает Selection ? Selection->Data->ComponentId : FPrimitiveComponentId()
```

<a id="sym-946161"></a>

## SDrawPrimitiveDebugger::HandleActorCleanup

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.cpp, строка 1799 · function

```
void SDrawPrimitiveDebugger::HandleActorCleanup(AActor * Actor)
```

AST · строки 1799–1833

```
1801 Объявляет — TArray<UPrimitiveComponent*> PrimitiveComponents;
1802 Объявляет — TSet<FPrimitiveComponentId> PrimitiveComponentIds;
1804 Вызывает Actor->GetComponents<UPrimitiveComponent>(PrimitiveComponents)
1806 Вызывает PrimitiveComponentIds.Reserve(PrimitiveComponents.Num())
1808 Перебор — for (const UPrimitiveComponent* Component : PrimitiveComponents)
1810   Объявляет — FPrimitiveComponentId ComponentId = Component->GetPrimitiveSceneId();
1811   Вызывает FlushDebugVisualizationsForEntry(ComponentId)
1812   Вызывает Entries.Remove(ComponentId)
1813   Вызывает PrimitiveComponentIds.Add(ComponentId)
1816 Объявляет — auto CheckForMatch = [PrimitiveComponentIds](FPrimitiveRowDataPtr Entry) -> bool { return PrimitiveComponentIds.Contains(Entry->ComponentId); };
1821 Вызывает AvailableEntries.RemoveAll(CheckForMatch)
1822 Вызывает VisibleEntries.RemoveAll(CheckForMatch)
1824 Если (Selection && Selection->Data.IsValid() && PrimitiveComponentIds.Contains(Selection->Data->ComponentId))
1826   Вызывает this->OnRowSelectionChanged(nullptr, ESelectInfo::Direct)
1829 Если (Table.IsValid())
1831   Вызывает Table->RequestListRefresh()
```

<a id="sym-946162"></a>

## SDrawPrimitiveDebugger::HandleActorCleanup::__anon85a36e6f0302

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.cpp, строка 1817 · function

```
bool SDrawPrimitiveDebugger::HandleActorCleanup::__anon85a36e6f0302(FPrimitiveRowDataPtr Entry)
```

Лямбда AST · строки 1817–1819

```
1816 Захват лямбды — [PrimitiveComponentIds]
1818 Возвращает PrimitiveComponentIds.Contains(Entry->ComponentId)
```

<a id="sym-946163"></a>

## SDrawPrimitiveDebugger::FPrimitiveDebuggerEntry::FPrimitiveDebuggerEntry

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.cpp, строка 1835 · function

```
SDrawPrimitiveDebugger::FPrimitiveDebuggerEntry::FPrimitiveDebuggerEntry(const FPrimitiveRowDataPtr & Data)
```

Границы Ctags · строки 1835–1847

```
1837 Записывает в bHidden значение false
1838 Записывает в bPinned значение false
1839 Записывает в bSelected значение false
1840 Записывает в bShowingDebugBones значение false
1841 Записывает в bShowingDebugBounds значение false
1842 Записывает в bHasForceDisabledNanite значение false
1843 Записывает в bHasForcedLOD значение false
1844 Записывает в bRetainDuringRefresh значение false
1845 Записывает в DesiredForcedLOD значение 0
1846 Записывает в bDesiredForceDisabledNaniteState значение false
```

<a id="sym-946164"></a>

## SDrawPrimitiveDebugger::FPrimitiveDebuggerEntry::FPrimitiveDebuggerEntry

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.cpp, строка 1849 · function

```
SDrawPrimitiveDebugger::FPrimitiveDebuggerEntry::FPrimitiveDebuggerEntry(const FViewDebugInfo::FPrimitiveInfo & Primitive)
```

Границы Ctags · строки 1849–1852

```
1851 Пустое тело функции.
```

<a id="sym-946165"></a>

## SDrawPrimitiveDebuggerListViewRow::Construct

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.cpp, строка 1854 · function

```
void SDrawPrimitiveDebuggerListViewRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView)
```

AST · строки 1854–1863

```
1857 Записывает в RowDataPtr значение InArgs._RowDataPtr
1858 Записывает в DrawPrimitiveDebugger значение InArgs._DrawPrimitiveDebugger
1859 Вызывает SMultiColumnTableRow<FPrimitiveRowDataPtr>::Construct( FSuperRowType::FArguments(), InOwnerTableView )
```

<a id="sym-946166"></a>

## SDrawPrimitiveDebuggerListViewRow::GenerateWidgetForColumn

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.cpp, строка 1865 · function

```
TSharedRef<SWidget> SDrawPrimitiveDebuggerListViewRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 1865–1871

```
1867 Объявляет — const TSharedPtr<SDrawPrimitiveDebugger> DrawPrimitiveDebuggerPtr = DrawPrimitiveDebugger.Pin();
1868 Возвращает (DrawPrimitiveDebuggerPtr.IsValid()) ? MakeCellWidget(IndexInList, ColumnName) : SNullWidget::NullWidget
```

<a id="sym-946167"></a>

## SDrawPrimitiveDebuggerListViewRow::MakeCellWidget

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.cpp, строка 1873 · function

```
TSharedRef<SWidget> SDrawPrimitiveDebuggerListViewRow::MakeCellWidget(const int32 InRowIndex,const FName & InColumnId)
```

AST · строки 1873–1955

```
1875 Объявляет — static const FName VisibilityColumn("Visible");
1876 Объявляет — static const FName PinColumn("Pin");
1877 Объявляет — static const FName NameColumn("Name");
1878 Объявляет — static const FName ActorClassColumn("ActorClass");
1879 Объявляет — static const FName ActorColumn("Actor");
1881 Объявляет — static const FMargin Margin(5, 2, 5, 2);
1882 Объявляет — const TSharedRef<FSlateFontMeasure> FontMeasure = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
1883 Объявляет — const FSlateFontInfo FontInfo = FSlateFontInfo(FCoreStyle::GetDefaultFont(), UDrawPrimitiveDebuggerUserSettings::GetFontSize());
1885 Вызывает SCOPE_CYCLE_COUNTER(STAT_PrimitiveDebuggerMakeCell)
1886 Объявляет — SDrawPrimitiveDebugger* DrawPrimitiveDebuggerPtr = DrawPrimitiveDebugger.Pin().Get();
1887 Если (DrawPrimitiveDebuggerPtr && RowDataPtr.IsValid())
1889   Объявляет — FText Value;
1890   Если (InColumnId.IsEqual(VisibilityColumn))
1892     Вызывает SCOPE_CYCLE_COUNTER(STAT_PrimitiveDebuggerMakeCellVisible)
1893     Возвращает SNew(SBox) .Padding(Margin) .HAlign(HAlign_Center) [ SNew(SCheckBox) .IsChecked(this, &SDrawPrimitiveDebuggerListViewRow::IsVisible) .OnCheckStateChanged(DrawPrimitiveDebuggerPtr, &SDrawPrimitiveDebugger::OnChangeEntryVisibility, RowDataPtr) .HAlign(HAlign_Center) ]
1903   Если (InColumnId.IsEqual(PinColumn))
1905     Вызывает SCOPE_CYCLE_COUNTER(STAT_PrimitiveDebuggerMakeCellPinned)
1906     Возвращает SNew(SBox) .Padding(Margin) .HAlign(HAlign_Center) [ SNew(SCheckBox) .IsChecked(this, &SDrawPrimitiveDebuggerListViewRow::IsPinned) .OnCheckStateChanged(DrawPrimitiveDebuggerPtr, &SDrawPrimitiveDebugger::OnChangeEntryPinned, RowDataPtr) .HAlign(HAlign_Center) ]
1916   Если (InColumnId.IsEqual(NameColumn))
1918     Вызывает SCOPE_CYCLE_COUNTER(STAT_PrimitiveDebuggerMakeCellName)
1919     Записывает в Value значение FText::FromString(RowDataPtr->Name)
1921   Иначе
1921     Если (InColumnId.IsEqual(ActorClassColumn))
1923       Вызывает SCOPE_CYCLE_COUNTER(STAT_PrimitiveDebuggerMakeCellActorClass)
1924       Записывает в Value значение RowDataPtr->Owner.IsValid() && IsValid(RowDataPtr->Owner->GetClass()) ? FText::FromString(RowDataPtr->Owner->GetClass()->GetName()) : InvalidTextValue
1928     Иначе
1928       Если (InColumnId.IsEqual(ActorColumn))
1930         Вызывает SCOPE_CYCLE_COUNTER(STAT_PrimitiveDebuggerMakeCellActor)
1931         Записывает в Value значение RowDataPtr->Owner.IsValid() ? FText::FromString(RowDataPtr->GetOwnerName()) : InvalidTextValue
1935       Иначе
1938         Возвращает SNullWidget::NullWidget
1940   Возвращает SNew(SBox) .Padding(Margin) .HAlign(HAlign_Fill) [ SNew(STextBlock) .ColorAndOpacity(FSlateColor::UseForeground()) .Text(Value) .ToolTipText(Value) .Font(FontInfo) .IsEnabled(DrawPrimitiveDebuggerPtr, &SDrawPrimitiveDebugger::IsEntryVisible, RowDataPtr) .Justification(ETextJustify::Left) .HighlightText(DrawPrimitiveDebuggerPtr, &SDrawPrimitiveDebugger::GetFilterText) ]
1954 Возвращает SNullWidget::NullWidget
```

<a id="sym-946168"></a>

## SDrawPrimitiveDebuggerListViewRow::IsVisible

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.cpp, строка 1957 · function

```
ECheckBoxState SDrawPrimitiveDebuggerListViewRow::IsVisible() const
```

AST · строки 1957–1961

```
1959 Объявляет — const SDrawPrimitiveDebugger* DrawPrimitiveDebuggerPtr = DrawPrimitiveDebugger.Pin().Get();
1960 Возвращает DrawPrimitiveDebuggerPtr && DrawPrimitiveDebuggerPtr->IsEntryVisible(RowDataPtr) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-946169"></a>

## SDrawPrimitiveDebuggerListViewRow::IsPinned

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.cpp, строка 1963 · function

```
ECheckBoxState SDrawPrimitiveDebuggerListViewRow::IsPinned() const
```

AST · строки 1963–1967

```
1965 Объявляет — const SDrawPrimitiveDebugger* DrawPrimitiveDebuggerPtr = DrawPrimitiveDebugger.Pin().Get();
1966 Возвращает DrawPrimitiveDebuggerPtr && DrawPrimitiveDebuggerPtr->IsEntryPinned(RowDataPtr) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-946170"></a>

## SPrimitiveDebuggerDetailView::SLATE_BEGIN_ARGS

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.h, строка 27 · function

```
SPrimitiveDebuggerDetailView::SLATE_BEGIN_ARGS(SPrimitiveDebuggerDetailView)
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-946171"></a>

## SPrimitiveDebuggerDetailView::SLATE_ARGUMENT

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.h, строка 29 · prototype

```
SPrimitiveDebuggerDetailView::SLATE_ARGUMENT(TWeakPtr<SDrawPrimitiveDebugger>,PrimitiveDebugger)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
The primitive we're currently focused on.
```

<a id="sym-946172"></a>

## SPrimitiveDebuggerDetailView::Construct

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.h, строка 35 · prototype

```
void SPrimitiveDebuggerDetailView::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0947.md#sym-946074)

Комментарий исходника

```
Constructs this widget with InArgs
```

<a id="sym-946173"></a>

## SPrimitiveDebuggerDetailView::Tick

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.h, строка 37 · prototype

```
void SPrimitiveDebuggerDetailView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0947.md#sym-946075)

<a id="sym-946174"></a>

## SPrimitiveDebuggerDetailView::UpdateSelection

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.h, строка 39 · prototype

```
void SPrimitiveDebuggerDetailView::UpdateSelection()
```

[Разбор связанной реализации](symbols-0947.md#sym-946076)

<a id="sym-946175"></a>

## SPrimitiveDebuggerDetailView::ReleaseSelection

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.h, строка 40 · prototype

```
void SPrimitiveDebuggerDetailView::ReleaseSelection()
```

[Разбор связанной реализации](symbols-0947.md#sym-946077)

<a id="sym-946176"></a>

## SPrimitiveDebuggerDetailView::GetSelectedPrimitiveName

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.h, строка 67 · prototype

```
FText SPrimitiveDebuggerDetailView::GetSelectedPrimitiveName() const
```

[Разбор связанной реализации](symbols-0947.md#sym-946078)

<a id="sym-946177"></a>

## SPrimitiveDebuggerDetailView::GetSelectedPrimitiveType

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.h, строка 68 · prototype

```
FText SPrimitiveDebuggerDetailView::GetSelectedPrimitiveType() const
```

[Разбор связанной реализации](symbols-0947.md#sym-946079)

<a id="sym-946178"></a>

## SPrimitiveDebuggerDetailView::GetSelectedActorName

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.h, строка 69 · prototype

```
FText SPrimitiveDebuggerDetailView::GetSelectedActorName() const
```

[Разбор связанной реализации](symbols-0947.md#sym-946080)

<a id="sym-946179"></a>

## SPrimitiveDebuggerDetailView::GetSelectedActorToolTip

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.h, строка 70 · prototype

```
FText SPrimitiveDebuggerDetailView::GetSelectedActorToolTip() const
```

[Разбор связанной реализации](symbols-0947.md#sym-946081)

<a id="sym-946180"></a>

## SPrimitiveDebuggerDetailView::GetSelectedActorClassName

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.h, строка 71 · prototype

```
FText SPrimitiveDebuggerDetailView::GetSelectedActorClassName() const
```

[Разбор связанной реализации](symbols-0947.md#sym-946082)

<a id="sym-946181"></a>

## SPrimitiveDebuggerDetailView::GetSelectedActorClassToolTip

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.h, строка 72 · prototype

```
FText SPrimitiveDebuggerDetailView::GetSelectedActorClassToolTip() const
```

[Разбор связанной реализации](symbols-0947.md#sym-946083)

<a id="sym-946182"></a>

## SPrimitiveDebuggerDetailView::GetSelectedPrimitiveNaniteEnabled

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.h, строка 73 · prototype

```
FText SPrimitiveDebuggerDetailView::GetSelectedPrimitiveNaniteEnabled() const
```

[Разбор связанной реализации](symbols-0947.md#sym-946084)

<a id="sym-946183"></a>

## SPrimitiveDebuggerDetailView::GetSelectedPrimitiveSupportsNanite

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.h, строка 74 · prototype

```
FText SPrimitiveDebuggerDetailView::GetSelectedPrimitiveSupportsNanite() const
```

[Разбор связанной реализации](symbols-0947.md#sym-946085)

<a id="sym-946184"></a>

## SPrimitiveDebuggerDetailView::GetSelectedDrawCallCount

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.h, строка 75 · prototype

```
FText SPrimitiveDebuggerDetailView::GetSelectedDrawCallCount() const
```

[Разбор связанной реализации](symbols-0947.md#sym-946086)

<a id="sym-946185"></a>

## SPrimitiveDebuggerDetailView::GetSelectedLocation

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.h, строка 76 · prototype

```
FText SPrimitiveDebuggerDetailView::GetSelectedLocation() const
```

[Разбор связанной реализации](symbols-0947.md#sym-946087)

<a id="sym-946186"></a>

## SPrimitiveDebuggerDetailView::GetSelectedLOD

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.h, строка 77 · prototype

```
FText SPrimitiveDebuggerDetailView::GetSelectedLOD() const
```

[Разбор связанной реализации](symbols-0947.md#sym-946088)

<a id="sym-946187"></a>

## SPrimitiveDebuggerDetailView::GetSelectedNumLODs

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.h, строка 78 · prototype

```
FText SPrimitiveDebuggerDetailView::GetSelectedNumLODs() const
```

[Разбор связанной реализации](symbols-0947.md#sym-946089)

<a id="sym-946188"></a>

## SPrimitiveDebuggerDetailView::GetSelectedLODValue

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.h, строка 79 · prototype

```
TOptional<int> SPrimitiveDebuggerDetailView::GetSelectedLODValue() const
```

[Разбор связанной реализации](symbols-0947.md#sym-946090)

<a id="sym-946189"></a>

## SPrimitiveDebuggerDetailView::GetSelectedForcedLODValue

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.h, строка 80 · prototype

```
TOptional<int> SPrimitiveDebuggerDetailView::GetSelectedForcedLODValue() const
```

[Разбор связанной реализации](symbols-0947.md#sym-946091)

<a id="sym-946190"></a>

## SPrimitiveDebuggerDetailView::GetSelectedNumLODsValue

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.h, строка 81 · prototype

```
TOptional<int> SPrimitiveDebuggerDetailView::GetSelectedNumLODsValue() const
```

[Разбор связанной реализации](symbols-0947.md#sym-946092)

<a id="sym-946191"></a>

## SPrimitiveDebuggerDetailView::GetSelectedForcedLODSliderMaxValue

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.h, строка 82 · prototype

```
TOptional<int> SPrimitiveDebuggerDetailView::GetSelectedForcedLODSliderMaxValue() const
```

[Разбор связанной реализации](symbols-0947.md#sym-946093)

<a id="sym-946192"></a>

## SPrimitiveDebuggerDetailView::GetSelectedTriangleCount

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.h, строка 83 · prototype

```
FText SPrimitiveDebuggerDetailView::GetSelectedTriangleCount() const
```

[Разбор связанной реализации](symbols-0947.md#sym-946094)

<a id="sym-946193"></a>

## SPrimitiveDebuggerDetailView::GetSelectedBoneCount

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.h, строка 84 · prototype

```
FText SPrimitiveDebuggerDetailView::GetSelectedBoneCount() const
```

[Разбор связанной реализации](symbols-0947.md#sym-946095)

<a id="sym-946194"></a>

## SPrimitiveDebuggerDetailView::GenerateDetailPanelEntry

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.h, строка 86 · prototype

```
void SPrimitiveDebuggerDetailView::GenerateDetailPanelEntry(const FText & Label,FText (SPrimitiveDebuggerDetailView::* ValueGetter)()const,EVisibility (SPrimitiveDebuggerDetailView::* VisibilityGetter)()const=nullptr,FText (SPrimitiveDebuggerDetailView::* TooltipGetter)()const=nullptr,bool bSupportHighlighting=false) const
```

[Разбор связанной реализации](symbols-0947.md#sym-946096)

<a id="sym-946195"></a>

## SPrimitiveDebuggerDetailView::GetSelectedMaterialsWidget

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.h, строка 92 · prototype

```
TSharedRef<SVerticalBox> SPrimitiveDebuggerDetailView::GetSelectedMaterialsWidget()
```

[Разбор связанной реализации](symbols-0947.md#sym-946097)

<a id="sym-946196"></a>

## SPrimitiveDebuggerDetailView::GetAdvancedOptionsWidget

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.h, строка 93 · prototype

```
TSharedRef<SVerticalBox> SPrimitiveDebuggerDetailView::GetAdvancedOptionsWidget()
```

[Разбор связанной реализации](symbols-0947.md#sym-946099)

<a id="sym-946197"></a>

## SPrimitiveDebuggerDetailView::OptionVisibilityForceLOD

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.h, строка 95 · prototype

```
EVisibility SPrimitiveDebuggerDetailView::OptionVisibilityForceLOD() const
```

[Разбор связанной реализации](symbols-0947.md#sym-946100)

<a id="sym-946198"></a>

## SPrimitiveDebuggerDetailView::OptionVisibilityForceDisableNanite

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.h, строка 96 · prototype

```
EVisibility SPrimitiveDebuggerDetailView::OptionVisibilityForceDisableNanite() const
```

[Разбор связанной реализации](symbols-0947.md#sym-946101)

<a id="sym-946199"></a>

## SPrimitiveDebuggerDetailView::ForceLODState

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.h, строка 98 · prototype

```
ECheckBoxState SPrimitiveDebuggerDetailView::ForceLODState() const
```

[Разбор связанной реализации](symbols-0947.md#sym-946102)

<a id="sym-946200"></a>

## SPrimitiveDebuggerDetailView::IsForceLODIndexSliderEnabled

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.h, строка 99 · prototype

```
bool SPrimitiveDebuggerDetailView::IsForceLODIndexSliderEnabled() const
```

[Разбор связанной реализации](symbols-0947.md#sym-946103)

<a id="sym-946201"></a>

## SPrimitiveDebuggerDetailView::OnToggleForceLOD

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.h, строка 100 · prototype

```
void SPrimitiveDebuggerDetailView::OnToggleForceLOD(ECheckBoxState state)
```

[Разбор связанной реализации](symbols-0947.md#sym-946104)

<a id="sym-946202"></a>

## SPrimitiveDebuggerDetailView::HandleForceLOD

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.h, строка 101 · prototype

```
void SPrimitiveDebuggerDetailView::HandleForceLOD(int ForcedLOD)
```

[Разбор связанной реализации](symbols-0947.md#sym-946108)

<a id="sym-946203"></a>

## SPrimitiveDebuggerDetailView::ShowDebugBoundsState

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.h, строка 103 · prototype

```
ECheckBoxState SPrimitiveDebuggerDetailView::ShowDebugBoundsState() const
```

[Разбор связанной реализации](symbols-0947.md#sym-946109)

<a id="sym-946204"></a>

## SPrimitiveDebuggerDetailView::OnToggleDebugBounds

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.h, строка 104 · prototype

```
void SPrimitiveDebuggerDetailView::OnToggleDebugBounds(ECheckBoxState state)
```

[Разбор связанной реализации](symbols-0947.md#sym-946110)

<a id="sym-946205"></a>

## SPrimitiveDebuggerDetailView::ForceDisableNaniteState

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.h, строка 106 · prototype

```
ECheckBoxState SPrimitiveDebuggerDetailView::ForceDisableNaniteState() const
```

[Разбор связанной реализации](symbols-0947.md#sym-946105)

<a id="sym-946206"></a>

## SPrimitiveDebuggerDetailView::OnToggleForceDisableNanite

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.h, строка 107 · prototype

```
void SPrimitiveDebuggerDetailView::OnToggleForceDisableNanite(ECheckBoxState state)
```

[Разбор связанной реализации](symbols-0947.md#sym-946106)

<a id="sym-946207"></a>

## SPrimitiveDebuggerDetailView::StaticMeshDataVisibility

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.h, строка 109 · prototype

```
EVisibility SPrimitiveDebuggerDetailView::StaticMeshDataVisibility() const
```

[Разбор связанной реализации](symbols-0947.md#sym-946107)

<a id="sym-946208"></a>

## SPrimitiveDebuggerDetailView::SkeletalMeshDataVisibility

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.h, строка 110 · prototype

```
EVisibility SPrimitiveDebuggerDetailView::SkeletalMeshDataVisibility() const
```

[Разбор связанной реализации](symbols-0947.md#sym-946111)

<a id="sym-946209"></a>

## SPrimitiveDebuggerDetailView::ShowDebugBonesState

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.h, строка 111 · prototype

```
ECheckBoxState SPrimitiveDebuggerDetailView::ShowDebugBonesState() const
```

[Разбор связанной реализации](symbols-0947.md#sym-946112)

<a id="sym-946210"></a>

## SPrimitiveDebuggerDetailView::OnToggleDebugBones

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.h, строка 112 · prototype

```
void SPrimitiveDebuggerDetailView::OnToggleDebugBones(ECheckBoxState state)
```

[Разбор связанной реализации](symbols-0947.md#sym-946113)

<a id="sym-946211"></a>

## SPrimitiveDebuggerDetailView::NaniteDataVisibility

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.h, строка 114 · prototype

```
EVisibility SPrimitiveDebuggerDetailView::NaniteDataVisibility() const
```

[Разбор связанной реализации](symbols-0947.md#sym-946114)

<a id="sym-946212"></a>

## SPrimitiveDebuggerDetailView::NonNaniteDataVisibility

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.h, строка 115 · prototype

```
EVisibility SPrimitiveDebuggerDetailView::NonNaniteDataVisibility() const
```

[Разбор связанной реализации](symbols-0947.md#sym-946115)

<a id="sym-946213"></a>

## SPrimitiveDebuggerDetailView::CreateMaterialEntry

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.h, строка 117 · prototype

```
void SPrimitiveDebuggerDetailView::CreateMaterialEntry(const UMaterialInterface * MI,int Index,bool bIsOverlay=false)
```

[Разбор связанной реализации](symbols-0947.md#sym-946098)

<a id="sym-946214"></a>

## SDrawPrimitiveDebugger::SLATE_BEGIN_ARGS

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.h, строка 123 · function

```
SDrawPrimitiveDebugger::SLATE_BEGIN_ARGS(SDrawPrimitiveDebugger)
```

AST · строки 123–125

```
124 Пустое тело функции.
```

<a id="sym-946215"></a>

## SDrawPrimitiveDebugger::~SDrawPrimitiveDebugger

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.h, строка 129 · prototype

```
SLATE_END_ARGS () SDrawPrimitiveDebugger::~SDrawPrimitiveDebugger()
```

Реализация для этой записи пока не установлена.

<a id="sym-946216"></a>

## SDrawPrimitiveDebugger::Construct

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.h, строка 132 · prototype

```
void SDrawPrimitiveDebugger::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0947.md#sym-946117)

Комментарий исходника

```
Constructs this widget with InArgs
```

<a id="sym-946217"></a>

## SDrawPrimitiveDebugger::Tick

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.h, строка 134 · prototype

```
void SDrawPrimitiveDebugger::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0947.md#sym-946118)

<a id="sym-946218"></a>

## SDrawPrimitiveDebugger::GetFilterText

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.h, строка 136 · prototype

```
FText SDrawPrimitiveDebugger::GetFilterText() const
```

[Разбор связанной реализации](symbols-0947.md#sym-946119)

<a id="sym-946219"></a>

## SDrawPrimitiveDebugger::OnFilterTextChanged

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.h, строка 137 · prototype

```
void SDrawPrimitiveDebugger::OnFilterTextChanged(const FText & InFilterText)
```

[Разбор связанной реализации](symbols-0947.md#sym-946120)

<a id="sym-946220"></a>

## SDrawPrimitiveDebugger::OnFilterTextCommitted

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.h, строка 138 · prototype

```
void SDrawPrimitiveDebugger::OnFilterTextCommitted(const FText & NewText,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-0947.md#sym-946121)

<a id="sym-946221"></a>

## SDrawPrimitiveDebugger::MakeRowWidget

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.h, строка 140 · prototype

```
TSharedRef<ITableRow> SDrawPrimitiveDebugger::MakeRowWidget(FPrimitiveRowDataPtr InRowDataPtr,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0947.md#sym-946122)

<a id="sym-946222"></a>

## SDrawPrimitiveDebugger::OnRowSelectionChanged

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.h, строка 141 · prototype

```
void SDrawPrimitiveDebugger::OnRowSelectionChanged(FPrimitiveRowDataPtr InNewSelection,ESelectInfo::Type InSelectInfo)
```

[Разбор связанной реализации](symbols-0947.md#sym-946135)

<a id="sym-946223"></a>

## SDrawPrimitiveDebugger::UpdateVisibleRows

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.h, строка 142 · prototype

```
void SDrawPrimitiveDebugger::UpdateVisibleRows()
```

[Разбор связанной реализации](symbols-0947.md#sym-946123)

<a id="sym-946224"></a>

## SDrawPrimitiveDebugger::SortRows

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.h, строка 143 · prototype

```
void SDrawPrimitiveDebugger::SortRows()
```

[Разбор связанной реализации](symbols-0947.md#sym-946124)

<a id="sym-946225"></a>

## SDrawPrimitiveDebugger::Refresh

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.h, строка 144 · prototype

```
void SDrawPrimitiveDebugger::Refresh()
```

[Разбор связанной реализации](symbols-0947.md#sym-946126)

<a id="sym-946226"></a>

## SDrawPrimitiveDebugger::ClearAllEntries

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.h, строка 145 · prototype

```
void SDrawPrimitiveDebugger::ClearAllEntries()
```

[Разбор связанной реализации](symbols-0947.md#sym-946128)

<a id="sym-946227"></a>

## SDrawPrimitiveDebugger::SetActiveWorld

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.h, строка 146 · prototype

```
void SDrawPrimitiveDebugger::SetActiveWorld(UWorld * World)
```

[Разбор связанной реализации](symbols-0947.md#sym-946129)

<a id="sym-946228"></a>

## SDrawPrimitiveDebugger::RemoveEntry

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.h, строка 147 · prototype

```
void SDrawPrimitiveDebugger::RemoveEntry(FPrimitiveRowDataPtr Entry)
```

[Разбор связанной реализации](symbols-0947.md#sym-946130)

<a id="sym-946229"></a>

## SDrawPrimitiveDebugger::AddColumn

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.h, строка 148 · prototype

```
void SDrawPrimitiveDebugger::AddColumn(const FText & Name,const FName & ColumnId)
```

[Разбор связанной реализации](symbols-0947.md#sym-946131)

<a id="sym-946230"></a>

## SDrawPrimitiveDebugger::OnChangeEntryVisibility

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.h, строка 150 · prototype

```
void SDrawPrimitiveDebugger::OnChangeEntryVisibility(ECheckBoxState state,FPrimitiveRowDataPtr Data)
```

[Разбор связанной реализации](symbols-0947.md#sym-946132)

<a id="sym-946231"></a>

## SDrawPrimitiveDebugger::IsEntryVisible

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.h, строка 151 · prototype

```
bool SDrawPrimitiveDebugger::IsEntryVisible(FPrimitiveComponentId EntryId) const
```

[Разбор связанной реализации](symbols-0947.md#sym-946133)

<a id="sym-946232"></a>

## SDrawPrimitiveDebugger::IsEntryVisible

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.h, строка 152 · prototype

```
bool SDrawPrimitiveDebugger::IsEntryVisible(FPrimitiveRowDataPtr Data) const
```

[Разбор связанной реализации](symbols-0947.md#sym-946134)

<a id="sym-946233"></a>

## SDrawPrimitiveDebugger::OnChangeEntryPinned

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.h, строка 153 · prototype

```
void SDrawPrimitiveDebugger::OnChangeEntryPinned(ECheckBoxState State,FPrimitiveRowDataPtr Data)
```

[Разбор связанной реализации](symbols-0947.md#sym-946137)

<a id="sym-946234"></a>

## SDrawPrimitiveDebugger::IsEntryPinned

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.h, строка 154 · prototype

```
bool SDrawPrimitiveDebugger::IsEntryPinned(FPrimitiveComponentId EntryId) const
```

[Разбор связанной реализации](symbols-0947.md#sym-946138)

<a id="sym-946235"></a>

## SDrawPrimitiveDebugger::IsEntryPinned

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.h, строка 155 · prototype

```
bool SDrawPrimitiveDebugger::IsEntryPinned(FPrimitiveRowDataPtr Data) const
```

[Разбор связанной реализации](symbols-0947.md#sym-946139)

<a id="sym-946236"></a>

## SDrawPrimitiveDebugger::SetForcedLODForEntry

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.h, строка 157 · prototype

```
void SDrawPrimitiveDebugger::SetForcedLODForEntry(FPrimitiveComponentId EntryId,int32 NewForcedLOD)
```

[Разбор связанной реализации](symbols-0947.md#sym-946140)

<a id="sym-946237"></a>

## SDrawPrimitiveDebugger::ResetForcedLODForEntry

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.h, строка 158 · prototype

```
void SDrawPrimitiveDebugger::ResetForcedLODForEntry(FPrimitiveComponentId EntryId)
```

[Разбор связанной реализации](symbols-0947.md#sym-946141)

<a id="sym-946238"></a>

## SDrawPrimitiveDebugger::DoesEntryHaveForcedLOD

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.h, строка 159 · prototype

```
bool SDrawPrimitiveDebugger::DoesEntryHaveForcedLOD(FPrimitiveComponentId EntryId) const
```

[Разбор связанной реализации](symbols-0947.md#sym-946142)

<a id="sym-946239"></a>

## SDrawPrimitiveDebugger::SetForceDisabledNaniteForEntry

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.h, строка 160 · prototype

```
void SDrawPrimitiveDebugger::SetForceDisabledNaniteForEntry(FPrimitiveComponentId EntryId,bool bForceDisableNanite)
```

[Разбор связанной реализации](symbols-0947.md#sym-946143)

<a id="sym-946240"></a>

## SDrawPrimitiveDebugger::SetShowDebugBoundsForEntry

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.h, строка 162 · prototype

```
void SDrawPrimitiveDebugger::SetShowDebugBoundsForEntry(FPrimitiveComponentId EntryId,bool bShowDebugBounds)
```

[Разбор связанной реализации](symbols-0947.md#sym-946144)

<a id="sym-946241"></a>

## SDrawPrimitiveDebugger::IsEntryShowingDebugBounds

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.h, строка 163 · prototype

```
bool SDrawPrimitiveDebugger::IsEntryShowingDebugBounds(FPrimitiveComponentId EntryId) const
```

[Разбор связанной реализации](symbols-0947.md#sym-946145)

<a id="sym-946242"></a>

## SDrawPrimitiveDebugger::RedrawAllDebugBounds

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.h, строка 164 · prototype

```
void SDrawPrimitiveDebugger::RedrawAllDebugBounds() const
```

[Разбор связанной реализации](symbols-0947.md#sym-946146)

<a id="sym-946243"></a>

## SDrawPrimitiveDebugger::FlushAllDebugBounds

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.h, строка 165 · prototype

```
void SDrawPrimitiveDebugger::FlushAllDebugBounds()
```

[Разбор связанной реализации](symbols-0947.md#sym-946147)

<a id="sym-946244"></a>

## SDrawPrimitiveDebugger::SetShowDebugBonesForEntry

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.h, строка 167 · prototype

```
void SDrawPrimitiveDebugger::SetShowDebugBonesForEntry(FPrimitiveComponentId EntryId,bool bShowDebugBones)
```

[Разбор связанной реализации](symbols-0947.md#sym-946148)

<a id="sym-946245"></a>

## SDrawPrimitiveDebugger::IsEntryShowingDebugBones

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.h, строка 168 · prototype

```
bool SDrawPrimitiveDebugger::IsEntryShowingDebugBones(FPrimitiveComponentId EntryId) const
```

[Разбор связанной реализации](symbols-0947.md#sym-946149)

<a id="sym-946246"></a>

## SDrawPrimitiveDebugger::FlushAllDebugBones

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.h, строка 169 · prototype

```
void SDrawPrimitiveDebugger::FlushAllDebugBones()
```

[Разбор связанной реализации](symbols-0947.md#sym-946150)

<a id="sym-946247"></a>

## SDrawPrimitiveDebugger::FlushDebugVisualizationsForEntry

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.h, строка 171 · prototype

```
void SDrawPrimitiveDebugger::FlushDebugVisualizationsForEntry(FPrimitiveComponentId EntryId)
```

[Разбор связанной реализации](symbols-0947.md#sym-946151)

<a id="sym-946248"></a>

## SDrawPrimitiveDebugger::FlushAllDebugVisualizations

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.h, строка 172 · prototype

```
void SDrawPrimitiveDebugger::FlushAllDebugVisualizations()
```

[Разбор связанной реализации](symbols-0947.md#sym-946152)

<a id="sym-946249"></a>

## SDrawPrimitiveDebugger::ResetDebuggerChanges

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.h, строка 175 · prototype

```
void SDrawPrimitiveDebugger::ResetDebuggerChanges()
```

[Разбор связанной реализации](symbols-0947.md#sym-946153)

Комментарий исходника

```
Resets any changes made to the scene by the debugger and clears all debugger related debug visualizations.
```

<a id="sym-946250"></a>

## SDrawPrimitiveDebugger::CanCaptureSingleFrame

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.h, строка 177 · prototype

```
bool SDrawPrimitiveDebugger::CanCaptureSingleFrame() const
```

[Разбор связанной реализации](symbols-0947.md#sym-946154)

<a id="sym-946251"></a>

## SDrawPrimitiveDebugger::OnRefreshClick

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.h, строка 178 · prototype

```
FReply SDrawPrimitiveDebugger::OnRefreshClick()
```

[Разбор связанной реализации](symbols-0947.md#sym-946155)

<a id="sym-946252"></a>

## SDrawPrimitiveDebugger::OnSaveClick

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.h, строка 179 · prototype

```
FReply SDrawPrimitiveDebugger::OnSaveClick()
```

[Разбор связанной реализации](symbols-0947.md#sym-946156)

<a id="sym-946253"></a>

## SDrawPrimitiveDebugger::IsLiveCaptureChecked

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.h, строка 180 · prototype

```
ECheckBoxState SDrawPrimitiveDebugger::IsLiveCaptureChecked() const
```

[Разбор связанной реализации](symbols-0947.md#sym-946157)

<a id="sym-946254"></a>

## SDrawPrimitiveDebugger::OnToggleLiveCapture

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.h, строка 181 · prototype

```
void SDrawPrimitiveDebugger::OnToggleLiveCapture(ECheckBoxState State)
```

[Разбор связанной реализации](symbols-0947.md#sym-946158)

<a id="sym-946255"></a>

## SDrawPrimitiveDebugger::GetCurrentSelection

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.h, строка 182 · prototype

```
FPrimitiveRowDataPtr SDrawPrimitiveDebugger::GetCurrentSelection() const
```

[Разбор связанной реализации](symbols-0947.md#sym-946159)

<a id="sym-946256"></a>

## SDrawPrimitiveDebugger::GetCurrentSelectionId

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.h, строка 183 · prototype

```
FPrimitiveComponentId SDrawPrimitiveDebugger::GetCurrentSelectionId() const
```

[Разбор связанной реализации](symbols-0947.md#sym-946160)

<a id="sym-946257"></a>

## SDrawPrimitiveDebugger::DetailsPanelVisibility

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.h, строка 184 · prototype

```
EVisibility SDrawPrimitiveDebugger::DetailsPanelVisibility() const
```

[Разбор связанной реализации](symbols-0947.md#sym-946136)

<a id="sym-946258"></a>

## SDrawPrimitiveDebugger::FPrimitiveDebuggerEntry::FPrimitiveDebuggerEntry

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.h, строка 206 · prototype

```
SDrawPrimitiveDebugger::FPrimitiveDebuggerEntry::FPrimitiveDebuggerEntry(const FPrimitiveRowDataPtr & Data=nullptr)
```

[Разбор связанной реализации](symbols-0947.md#sym-946163)

<a id="sym-946259"></a>

## SDrawPrimitiveDebugger::FPrimitiveDebuggerEntry::FPrimitiveDebuggerEntry

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.h, строка 207 · prototype

```
SDrawPrimitiveDebugger::FPrimitiveDebuggerEntry::FPrimitiveDebuggerEntry(const FViewDebugInfo::FPrimitiveInfo & Primitive)
```

[Разбор связанной реализации](symbols-0947.md#sym-946164)

<a id="sym-946260"></a>

## SDrawPrimitiveDebugger::FPrimitiveDebuggerEntry::FPrimitiveDebuggerEntry

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.h, строка 209 · prototype

```
SDrawPrimitiveDebugger::FPrimitiveDebuggerEntry::FPrimitiveDebuggerEntry(const FPrimitiveDebuggerEntry & Other)
```

Явное объявление · строки 209–209

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-946261"></a>

## SDrawPrimitiveDebugger::FPrimitiveDebuggerEntry::FPrimitiveDebuggerEntry

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.h, строка 210 · prototype

```
SDrawPrimitiveDebugger::FPrimitiveDebuggerEntry::FPrimitiveDebuggerEntry(FPrimitiveDebuggerEntry && Other)
```

Явное объявление · строки 210–210

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-946262"></a>

## SDrawPrimitiveDebugger::FPrimitiveDebuggerEntry::operator =

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.h, строка 212 · prototype

```
FPrimitiveDebuggerEntry & SDrawPrimitiveDebugger::FPrimitiveDebuggerEntry::operator =(const FPrimitiveDebuggerEntry & RHS)
```

Явное объявление · строки 212–212

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-946263"></a>

## SDrawPrimitiveDebugger::FPrimitiveDebuggerEntry::operator =

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.h, строка 213 · prototype

```
FPrimitiveDebuggerEntry & SDrawPrimitiveDebugger::FPrimitiveDebuggerEntry::operator =(FPrimitiveDebuggerEntry && RHS)
```

Явное объявление · строки 213–213

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-946264"></a>

## SDrawPrimitiveDebugger::HandleActorCleanup

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.h, строка 234 · prototype

```
void SDrawPrimitiveDebugger::HandleActorCleanup(AActor * Actor)
```

[Разбор связанной реализации](symbols-0947.md#sym-946161)

<a id="sym-946265"></a>

## SDrawPrimitiveDebuggerListViewRow::SLATE_BEGIN_ARGS

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.h, строка 245 · function

```
SDrawPrimitiveDebuggerListViewRow::SLATE_BEGIN_ARGS(SDrawPrimitiveDebuggerListViewRow)
```

AST · строки 245–247

```
246 Пустое тело функции.
```

<a id="sym-946266"></a>

## SDrawPrimitiveDebuggerListViewRow::SLATE_ARGUMENT

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.h, строка 249 · prototype

```
SDrawPrimitiveDebuggerListViewRow::SLATE_ARGUMENT(TWeakPtr<SDrawPrimitiveDebugger>,DrawPrimitiveDebugger)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
The owning object. This allows us access to the actual data table being edited as well as some other API functions.
```

<a id="sym-946267"></a>

## SDrawPrimitiveDebuggerListViewRow::GenerateWidgetForColumn

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.h, строка 256 · prototype

```
TSharedRef<SWidget> SDrawPrimitiveDebuggerListViewRow::GenerateWidgetForColumn(const FName & ColumnName)
```

[Разбор связанной реализации](symbols-0947.md#sym-946166)

<a id="sym-946268"></a>

## SDrawPrimitiveDebuggerListViewRow::MakeCellWidget

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.h, строка 260 · prototype

```
TSharedRef<SWidget> SDrawPrimitiveDebuggerListViewRow::MakeCellWidget(const int32 InRowIndex,const FName & InColumnId)
```

[Разбор связанной реализации](symbols-0947.md#sym-946167)

<a id="sym-946269"></a>

## SDrawPrimitiveDebuggerListViewRow::IsVisible

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.h, строка 262 · prototype

```
ECheckBoxState SDrawPrimitiveDebuggerListViewRow::IsVisible() const
```

[Разбор связанной реализации](symbols-0947.md#sym-946168)

<a id="sym-946270"></a>

## SDrawPrimitiveDebuggerListViewRow::IsPinned

Source/Developer/DrawPrimitiveDebugger/Private/SDrawPrimitiveDebugger.h, строка 263 · prototype

```
ECheckBoxState SDrawPrimitiveDebuggerListViewRow::IsPinned() const
```

[Разбор связанной реализации](symbols-0947.md#sym-946169)

<a id="sym-946271"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Developer/DrawPrimitiveDebugger/Public/DrawPrimitiveDebugger.h, строка 16 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogDrawPrimitiveDebugger,All,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-946272"></a>

## IDrawPrimitiveDebugger::Get

Source/Developer/DrawPrimitiveDebugger/Public/DrawPrimitiveDebugger.h, строка 28 · function

```
IDrawPrimitiveDebugger & IDrawPrimitiveDebugger::Get()
```

Границы Ctags · строки 28–31

```
30 Возвращает FModuleManager::LoadModuleChecked< IDrawPrimitiveDebugger >("DrawPrimitiveDebugger")
```

<a id="sym-946273"></a>

## IDrawPrimitiveDebugger::IsAvailable

Source/Developer/DrawPrimitiveDebugger/Public/DrawPrimitiveDebugger.h, строка 38 · function

```
bool IDrawPrimitiveDebugger::IsAvailable()
```

AST · строки 38–41

```
40 Возвращает FModuleManager::Get().IsModuleLoaded("DrawPrimitiveDebugger")
```

<a id="sym-946274"></a>

## IDrawPrimitiveDebugger::CaptureSingleFrame

Source/Developer/DrawPrimitiveDebugger/Public/DrawPrimitiveDebugger.h, строка 46 · prototype

```
void IDrawPrimitiveDebugger::CaptureSingleFrame()
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-946275"></a>

## IDrawPrimitiveDebugger::IsLiveCaptureEnabled

Source/Developer/DrawPrimitiveDebugger/Public/DrawPrimitiveDebugger.h, строка 52 · prototype

```
bool IDrawPrimitiveDebugger::IsLiveCaptureEnabled() const
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-946276"></a>

## IDrawPrimitiveDebugger::EnableLiveCapture

Source/Developer/DrawPrimitiveDebugger/Public/DrawPrimitiveDebugger.h, строка 57 · prototype

```
void IDrawPrimitiveDebugger::EnableLiveCapture()
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-946277"></a>

## IDrawPrimitiveDebugger::DisableLiveCapture

Source/Developer/DrawPrimitiveDebugger/Public/DrawPrimitiveDebugger.h, строка 61 · prototype

```
void IDrawPrimitiveDebugger::DisableLiveCapture()
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-946278"></a>

## IDrawPrimitiveDebugger::DiscardCaptureData

Source/Developer/DrawPrimitiveDebugger/Public/DrawPrimitiveDebugger.h, строка 66 · prototype

```
void IDrawPrimitiveDebugger::DiscardCaptureData()
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-946279"></a>

## IDrawPrimitiveDebugger::OpenDebugWindow

Source/Developer/DrawPrimitiveDebugger/Public/DrawPrimitiveDebugger.h, строка 71 · prototype

```
void IDrawPrimitiveDebugger::OpenDebugWindow()
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-946280"></a>

## IDrawPrimitiveDebugger::CloseDebugWindow

Source/Developer/DrawPrimitiveDebugger/Public/DrawPrimitiveDebugger.h, строка 75 · prototype

```
void IDrawPrimitiveDebugger::CloseDebugWindow()
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-946281"></a>

## UDrawPrimitiveDebuggerUserSettings::GetCategoryName

Source/Developer/DrawPrimitiveDebugger/Public/DrawPrimitiveDebuggerConfig.h, строка 16 · function

```
FName UDrawPrimitiveDebuggerUserSettings::GetCategoryName() const
```

Возвращает результат TEXT с аргументами "Advanced". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–16

```
16 Возвращает TEXT("Advanced")
```

<a id="sym-946282"></a>

## UDrawPrimitiveDebuggerUserSettings::GetFontSize

Source/Developer/DrawPrimitiveDebugger/Public/DrawPrimitiveDebuggerConfig.h, строка 20 · function

```
int32 UDrawPrimitiveDebuggerUserSettings::GetFontSize()
```

AST · строки 20–20

```
20 Возвращает GetDefault<UDrawPrimitiveDebuggerUserSettings>()->FontSize
```

<a id="sym-946283"></a>

## UDrawPrimitiveDebuggerUserSettings::SetFontSize

Source/Developer/DrawPrimitiveDebugger/Public/DrawPrimitiveDebuggerConfig.h, строка 21 · prototype

```
UE_API void UDrawPrimitiveDebuggerUserSettings::SetFontSize(const int32 InFontSize)
```

[Разбор связанной реализации](symbols-0947.md#sym-946039)

<a id="sym-946284"></a>

## IMPLEMENT_MODULE

Source/Developer/EditorAnalyticsSession/Private/EditorAnalyticsSession.cpp, строка 17 · prototype

```
IMPLEMENT_MODULE(FEditorAnalyticsSessionModule,EditorAnalyticsSession)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-946285"></a>

## EditorAnalyticsUtils::StringToTimestamp

Source/Developer/EditorAnalyticsSession/Private/EditorAnalyticsSession.cpp, строка 49 · function

```
FDateTime EditorAnalyticsUtils::StringToTimestamp(FString InString)
```

AST · строки 49–57

```
51 Объявляет — int64 TimestampUnix;
52 Если (LexTryParseString(TimestampUnix, *InString))
54   Возвращает FDateTime::FromUnixTimestamp(TimestampUnix)
56 Возвращает FDateTime::MinValue()
```

<a id="sym-946286"></a>

## EditorAnalyticsUtils::GetSessionEventLogDir

Source/Developer/EditorAnalyticsSession/Private/EditorAnalyticsSession.cpp, строка 59 · function

```
FString EditorAnalyticsUtils::GetSessionEventLogDir()
```

AST · строки 59–62

```
61 Возвращает FString::Printf(TEXT("%sAnalytics"), FPlatformProcess::ApplicationSettingsDir())
```

<a id="sym-946287"></a>

## EditorAnalyticsUtils::DeleteLogEvents

Source/Developer/EditorAnalyticsSession/Private/EditorAnalyticsSession.cpp, строка 64 · function

```
void EditorAnalyticsUtils::DeleteLogEvents(const FString & SessionId)
```

AST · строки 64–85

```
67 Объявляет — TArray<FString> SessionEventPaths;
68 Вызывает IFileManager::Get().IterateDirectoryRecursively(*EditorAnalyticsUtils::GetSessionEventLogDir(), [&SessionId, &SessionEventPaths](const TCHAR* Pathname, bool bIsDir) { if (bIsDir) { if (FPaths::GetCleanFilename(Pathname).StartsWith(SessionId)) { SessionEventPaths.Emplace(Pathname); } } return true; // Continue })
81 Перебор — for (const FString& EventPathname : SessionEventPaths)
83   Вызывает IFileManager::Get().DeleteDirectory(*EventPathname, /*RequiredExist*/false, /*Tree*/false)
```

<a id="sym-946288"></a>

## EditorAnalyticsUtils::DeleteLogEvents::__anon81de5d6a0102

Source/Developer/EditorAnalyticsSession/Private/EditorAnalyticsSession.cpp, строка 69 · function

```
EditorAnalyticsUtils::DeleteLogEvents::__anon81de5d6a0102(const TCHAR* Pathname, bool bIsDir)
```

Лямбда AST · строки 69–78

```
68 Захват лямбды — [&SessionId, &SessionEventPaths]
70 Если (bIsDir)
72   Если (FPaths::GetCleanFilename(Pathname).StartsWith(SessionId))
74     Вызывает SessionEventPaths.Emplace(Pathname)
77 Возвращает true
```

<a id="sym-946289"></a>

## EditorAnalyticsUtils::GetSessionList

Source/Developer/EditorAnalyticsSession/Private/EditorAnalyticsSession.cpp, строка 87 · function

```
TArray<FString> EditorAnalyticsUtils::GetSessionList()
```

AST · строки 87–96

```
89 Объявляет — FString SessionListString;
90 Вызывает FPlatformMisc::GetStoredValue(EditorAnalyticsDefs::StoreId, EditorAnalyticsDefs::SessionSummarySection, EditorAnalyticsDefs::SessionListStoreKey, SessionListString)
92 Объявляет — TArray<FString> SessionIDs;
93 Вызывает SessionListString.ParseIntoArray(SessionIDs, TEXT(","))
95 Возвращает MoveTemp(SessionIDs)
```

<a id="sym-946290"></a>

## CleanupDeprecatedAnalyticSessions

Source/Developer/EditorAnalyticsSession/Private/EditorAnalyticsSession.cpp, строка 99 · function

```
void CleanupDeprecatedAnalyticSessions(const FTimespan & MaxAge)
```

AST · строки 99–181

```
101 Объявляет — FSystemWideCriticalSection SysWideLock(EditorAnalyticsDefs::GlobalLockName, FTimespan::Zero());
102 Если (!SysWideLock.IsValid())
104   Завершает вызов без значения
108 Объявляет — auto CleanupVersionedSection = [&MaxAge](const FString& SectionVersion) { // Try to retreive the session list corresponding the specified session format. FString SessionListString; FPlatformMisc::GetStoredValue(EditorAnalyticsDefs::StoreId, SectionVersion, EditorAnalyticsDefs::SessionListStoreKey, SessionListString); if (!SessionListString.IsEmpty()) { TArray<FString> SessionIDs; SessionListString.ParseIntoArray(SessionIDs, TEXT(",")); for (const FString& SessionID : SessionIDs) { // All versions had a 'Timestamp' field. If it is not found, the session was partially deleted and should be cleaned up. FString SessionSectionName = SectionVersion / SessionID; FString TimestampStr; if (FPlatformMisc::GetStoredValue(EditorAnalyticsDefs::StoreId, SessionSectionName, EditorAnalyticsDefs::TimestampStoreKey, TimestampStr)) { const FTimespan SessionAge = FDateTime::UtcNow() - EditorAnalyticsUtils::StringToTimestamp(TimestampStr); if (SessionAge < MaxAge) { // Don't delete the section yet, it contains a session young enough that could be sent if the user launch the Editor corresponding to this session format again. return; } // Clean up the log events (if any) left-over by this session. EditorAnalyticsUtils::DeleteLogEvents(SessionID); } } } // Nothing in the section is worth keeping, delete it entirely. FPlatformMisc::DeleteStoredSection(EditorAnalyticsDefs::StoreId, SectionVersion); };
143 Если (IFileManager::Get().DirectoryExists(*EditorAnalyticsUtils::GetSessionEventLogDir()))
145   Объявляет — int32 FileCount = 0;
147   Объявляет — FRegexPattern Pattern(TEXT(R"((^[a-fA-F0-9-]+)_([0-9]+)_([0-9]+)_([0-9]+)_([0-9]+)_([0-9]+)_([0-9]+))"));
148   Вызывает IFileManager::Get().IterateDirectory(*EditorAnalyticsUtils::GetSessionEventLogDir(), [&Pattern, &MaxAge, &FileCount](const TCHAR* Pathname, bool bIsDir) { ++FileCount; if (bIsDir) // Log events were encoded in the directory name. { FRegexMatcher Matcher(Pattern, FPaths::GetCleanFilename(Pathname)); if (Matcher.FindNext()) { FFileStatData DirStats = IFileManager::Get().GetStatData(Pathname); if ((FDateTime::UtcNow() - DirStats.CreationTime).GetTotalSeconds() >= MaxAge.GetTotalSeconds()) { if (IFileManager::Get().DeleteDirectory(Pathname)) { --FileCount; } } } } return true; // Continue. })
169   Если (FileCount == 0)
171     Вызывает IFileManager::Get().DeleteDirectory(*EditorAnalyticsUtils::GetSessionEventLogDir())
177 Цикл — for (int i = 0; i < UE_ARRAY_COUNT(EditorAnalyticsDefs::DeprecatedVersions); ++i)
179   Вызывает CleanupVersionedSection(EditorAnalyticsDefs::DeprecatedVersions[i])
```

<a id="sym-946291"></a>

## CleanupDeprecatedAnalyticSessions::__anon81de5d6a0202

Source/Developer/EditorAnalyticsSession/Private/EditorAnalyticsSession.cpp, строка 109 · function

```
CleanupDeprecatedAnalyticSessions::__anon81de5d6a0202(const FString& SectionVersion)
```

Лямбда AST · строки 109–141

```
108 Захват лямбды — [&MaxAge]
111 Объявляет — FString SessionListString;
112 Вызывает FPlatformMisc::GetStoredValue(EditorAnalyticsDefs::StoreId, SectionVersion, EditorAnalyticsDefs::SessionListStoreKey, SessionListString)
114 Если (!SessionListString.IsEmpty())
116   Объявляет — TArray<FString> SessionIDs;
117   Вызывает SessionListString.ParseIntoArray(SessionIDs, TEXT(","))
119   Перебор — for (const FString& SessionID : SessionIDs)
122     Объявляет — FString SessionSectionName = SectionVersion / SessionID;
123     Объявляет — FString TimestampStr;
124     Если (FPlatformMisc::GetStoredValue(EditorAnalyticsDefs::StoreId, SessionSectionName, EditorAnalyticsDefs::TimestampStoreKey, TimestampStr))
126       Объявляет — const FTimespan SessionAge = FDateTime::UtcNow() - EditorAnalyticsUtils::StringToTimestamp(TimestampStr);
127       Если (SessionAge < MaxAge)
130         Завершает вызов без значения
134       Вызывает EditorAnalyticsUtils::DeleteLogEvents(SessionID)
140 Вызывает FPlatformMisc::DeleteStoredSection(EditorAnalyticsDefs::StoreId, SectionVersion)
```

<a id="sym-946292"></a>

## CleanupDeprecatedAnalyticSessions::__anon81de5d6a0302

Source/Developer/EditorAnalyticsSession/Private/EditorAnalyticsSession.cpp, строка 149 · function

```
CleanupDeprecatedAnalyticSessions::__anon81de5d6a0302(const TCHAR* Pathname, bool bIsDir)
```

Лямбда AST · строки 149–167

```
148 Захват лямбды — [&Pattern, &MaxAge, &FileCount]
150 Операция — ++FileCount
151 Если (bIsDir)
153   Объявляет — FRegexMatcher Matcher(Pattern, FPaths::GetCleanFilename(Pathname));
154   Если (Matcher.FindNext())
156     Объявляет — FFileStatData DirStats = IFileManager::Get().GetStatData(Pathname);
157     Если ((FDateTime::UtcNow() - DirStats.CreationTime).GetTotalSeconds() >= MaxAge.GetTotalSeconds())
159       Если (IFileManager::Get().DeleteDirectory(Pathname))
161         Операция — --FileCount
166 Возвращает true
```

<a id="sym-946293"></a>

## CleanupDeprecatedAnalyticSessions

Source/Developer/EditorAnalyticsSession/Public/EditorAnalyticsSession.h, строка 17 · prototype

```
void CleanupDeprecatedAnalyticSessions(const FTimespan & MaxAge)
```

[Разбор связанной реализации](symbols-0947.md#sym-946290)

Комментарий исходника

```
This function removes expired sessions that were created by the deprecated system.
```

<a id="sym-946294"></a>

## FExternalImagePickerModule::MakeEditorWidget

Source/Developer/ExternalImagePicker/Private/ExternalImagePickerModule.cpp, строка 16 · function

```
TSharedRef<SWidget> FExternalImagePickerModule::MakeEditorWidget(const FExternalImagePickerConfiguration & InConfiguration)
```

AST · строки 16–30

```
18 Возвращает SNew(SExternalImagePicker) .TargetImagePath(InConfiguration.TargetImagePath) .DefaultImagePath(InConfiguration.DefaultImagePath) .OnExternalImagePicked(InConfiguration.OnExternalImagePicked) .OnGetPickerPath(InConfiguration.OnGetPickerPath) .MaxDisplayedImageDimensions(InConfiguration.MaxDisplayedImageDimensions) .RequiresSpecificSize(InConfiguration.bRequiresSpecificSize) .RequiredImageDimensions(InConfiguration.RequiredImageDimensions) .Extensions(InConfiguration.FileExtensions) .GenerateImageVisibility(InConfiguration.GenerateImageVisibility) .GenerateImageToolTipText(InConfiguration.GenerateImageToolTipText) .OnGenerateImageClicked(InConfiguration.OnGenerateImageClicked)
```

<a id="sym-946295"></a>

## SExternalImagePicker::Construct

Source/Developer/ExternalImagePicker/Private/SExternalImagePicker.cpp, строка 18 · function

```
void SExternalImagePicker::Construct(const FArguments & InArgs)
```

AST · строки 18–131

```
20 Записывает в TargetImagePath значение InArgs._TargetImagePath
21 Записывает в DefaultImagePath значение InArgs._DefaultImagePath
22 Записывает в Extensions значение InArgs._Extensions
24 Объявляет — FString TargetImagePathExtension = FPaths::GetExtension(TargetImagePath);
25 Если (!Extensions.Contains(TargetImagePathExtension))
27   Вызывает Extensions.Add(TargetImagePathExtension)
30 Записывает в OnExternalImagePicked значение InArgs._OnExternalImagePicked
31 Записывает в OnGetPickerPath значение InArgs._OnGetPickerPath
32 Записывает в MaxDisplayedImageDimensions значение InArgs._MaxDisplayedImageDimensions
33 Записывает в bRequiresSpecificSize значение InArgs._RequiresSpecificSize
34 Записывает в RequiredImageDimensions значение InArgs._RequiredImageDimensions
36 Объявляет — TSharedPtr<SHorizontalBox> HorizontalBoxWidget = nullptr;
38 Операция — ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() [ SAssignNew(HorizontalBoxWidget, SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("ExternalImagePicker.ThumbnailShadow")) .Padding(4.0f) .Content() [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("ExternalImagePicker.BlankImage")) .Padding(0.0f) .Content() [ SNew(SBox) .WidthOverride(this, &SExternalImagePicker::GetImageWidth) .HeightOverride(this, &SExternalImagePicker::GetImageHeight) [ SNew(SEnableBox) [ SNew(SImage) .Image(this, &SExternalImagePicker::GetImage) .ToolTipText(this, &SExternalImagePicker::GetImageTooltip) ] ] ] ] ] +SHorizontalBox::Slot() .AutoWidth() .Padding(2.0f) .VAlign(VAlign_Center) [ SNew(SButton) .ButtonStyle( FAppStyle::Get(), "HoverHintOnly" ) .ToolTipText( LOCTEXT( "FileButtonToolTipText", "Choose a file from this computer") ) .OnClicked( FOnClicked::CreateSP(this, &SExternalImagePicker::OnPickFile) ) .ContentPadding( 2.0f ) .ForegroundColor( FSlateColor::UseForeground() ) .IsFocusable( false ) [ SNew( SImage ) .Image( FAppStyle::Get().GetBrush("ExternalImagePicker.PickImageButton") ) .ColorAndOpacity( FSlateColor::UseForeground() ) ] ] +SHorizontalBox::Slot() .AutoWidth() .Padding(2.0f) .VAlign(VAlign_Center) [ SNew( SButton ) .Visibility(InArgs._GenerateImageVisibility) .ButtonStyle( FAppStyle::Get(), "HoverHintOnly" ) .ToolTipText(InArgs._GenerateImageToolTipText ) .OnClicked(FOnClicked::CreateSP(this, &SExternalImagePicker::OnGenerateImageClickedInternal, InArgs._OnGenerateImageClicked)) .ContentPadding( 2.0f ) .ForegroundColor( FSlateColor::UseForeground() ) .IsFocusable( false ) [ SNew( SImage ) .Image( FAppStyle::Get().GetBrush("ExternalImagePicker.GenerateImageButton") ) .ColorAndOpacity( FSlateColor::UseForeground() ) ] ] ] +SVerticalBox::Slot() .AutoHeight() [ SAssignNew(ErrorHintWidget, SErrorText) ] ]
116 Если (HorizontalBox.IsValid() && DefaultImagePath.Len() > 0)
118   Операция — HorizontalBoxWidget->AddSlot() .AutoWidth() .Padding(2.0f) .VAlign(VAlign_Center) [ SNew(SResetToDefaultMenu) .OnResetToDefault(FSimpleDelegate::CreateSP(this, &SExternalImagePicker::HandleResetToDefault)) .OnGetResetToDefaultText(FOnGetResetToDefaultText::CreateSP(this, &SExternalImagePicker::GetResetToDefaultText)) .DiffersFromDefault(this, &SExternalImagePicker::DiffersFromDefault) ]
130 Вызывает ApplyFirstValidImage()
```

<a id="sym-946296"></a>

## SExternalImagePicker::GetImage

Source/Developer/ExternalImagePicker/Private/SExternalImagePicker.cpp, строка 133 · function

```
const FSlateBrush * SExternalImagePicker::GetImage() const
```

AST · строки 133–136

```
135 Возвращает ImageBrush.IsValid() ? ImageBrush.Get() : FAppStyle::Get().GetBrush("ExternalImagePicker.BlankImage")
```

<a id="sym-946297"></a>

## SExternalImagePicker::GetImageTooltip

Source/Developer/ExternalImagePicker/Private/SExternalImagePicker.cpp, строка 138 · function

```
FText SExternalImagePicker::GetImageTooltip() const
```

AST · строки 138–160

```
140 Объявляет — const FVector2D Size = ImageBrush.IsValid() ? ImageBrush->ImageSize : FVector2D::ZeroVector;
142 Объявляет — FText XText = FText::AsNumber((int32)Size.X);
143 Объявляет — FText YText = FText::AsNumber((int32)Size.Y);
145 Объявляет — FText ImageTooltip;
146 Выбор ветви — switch (TypeOfImage)
148   Ветка UsingDummyPlaceholderImage
149     Записывает в ImageTooltip значение LOCTEXT("ImageTooltip_Missing", "Warning: No Image Available!")
150     Выходит из ближайшего цикла или switch — break;
151   Ветка UsingDefaultImage
152     Записывает в ImageTooltip значение FText::Format(LOCTEXT("ImageTooltip_Default", "Default Image\n({0})\nDimensions: {1} x {2}"), FText::FromString(DefaultImagePath), XText, YText)
153     Выходит из ближайшего цикла или switch — break;
154   Ветка UsingTargetImage
155     Записывает в ImageTooltip значение FText::Format(LOCTEXT("ImageTooltip_Target", "Target Image\n({0})\nDimensions: {1} x {2}"), FText::FromString(TargetImagePath), XText, YText)
156     Выходит из ближайшего цикла или switch — break;
159 Возвращает ImageTooltip
```

<a id="sym-946298"></a>

## SExternalImagePicker::GetConstrainedImageSize

Source/Developer/ExternalImagePicker/Private/SExternalImagePicker.cpp, строка 162 · function

```
FVector2D SExternalImagePicker::GetConstrainedImageSize() const
```

AST · строки 162–173

```
164 Объявляет — const FVector2D Size = GetImage()->ImageSize;
167 Объявляет — const FVector2D ValidSize( FMath::Max(Size.X, 32.0f), FMath::Max(Size.Y, 32.0f) );
170 Объявляет — const float ImageAspect = ValidSize.X / ValidSize.Y;
171 Объявляет — const FVector2D ConstrainedSize( FMath::Min(ValidSize.X, MaxDisplayedImageDimensions.X), FMath::Min(ValidSize.Y, MaxDisplayedImageDimensions.Y) );
172 Возвращает FVector2D( FMath::Min(ConstrainedSize.X, ConstrainedSize.Y * ImageAspect), FMath::Min(ConstrainedSize.Y, ConstrainedSize.X / ImageAspect) )
```

<a id="sym-946299"></a>

## SExternalImagePicker::GetImageWidth

Source/Developer/ExternalImagePicker/Private/SExternalImagePicker.cpp, строка 175 · function

```
FOptionalSize SExternalImagePicker::GetImageWidth() const
```

AST · строки 175–178

```
177 Возвращает GetConstrainedImageSize().X
```

<a id="sym-946300"></a>

## SExternalImagePicker::GetImageHeight

Source/Developer/ExternalImagePicker/Private/SExternalImagePicker.cpp, строка 180 · function

```
FOptionalSize SExternalImagePicker::GetImageHeight() const
```

AST · строки 180–183

```
182 Возвращает GetConstrainedImageSize().Y
```

<a id="sym-946301"></a>

## SExternalImagePicker::ApplyImageWithExtenstion

Source/Developer/ExternalImagePicker/Private/SExternalImagePicker.cpp, строка 185 · function

```
void SExternalImagePicker::ApplyImageWithExtenstion(const FString & Extension)
```

AST · строки 185–192

```
188 Записывает в TargetImagePath значение FPaths::GetPath(TargetImagePath) / FPaths::GetBaseFilename(TargetImagePath) + TEXT(".")
189 Вызывает TargetImagePath.Append(Extension)
191 Вызывает ApplyImage()
```

<a id="sym-946302"></a>

## SExternalImagePicker::ApplyFirstValidImage

Source/Developer/ExternalImagePicker/Private/SExternalImagePicker.cpp, строка 194 · function

```
void SExternalImagePicker::ApplyFirstValidImage()
```

AST · строки 194–210

```
196 Объявляет — FString NewTargetImagePathNoExtension = FPaths::GetPath(TargetImagePath) / FPaths::GetBaseFilename(TargetImagePath) + TEXT(".");
198 Перебор — for (FString Ex : Extensions)
200   Объявляет — FString NewTargetImagePath = NewTargetImagePathNoExtension + Ex;
202   Если (FPlatformFileManager::Get().GetPlatformFile().FileExists(*NewTargetImagePath))
204     Записывает в TargetImagePath значение NewTargetImagePath
205     Выходит из ближайшего цикла или switch — break;
209 Вызывает ApplyImage()
```

<a id="sym-946303"></a>

## SExternalImagePicker::ApplyImage

Source/Developer/ExternalImagePicker/Private/SExternalImagePicker.cpp, строка 212 · function

```
void SExternalImagePicker::ApplyImage()
```

AST · строки 212–252

```
214 Вызывает ErrorHintWidget->SetError(FText::GetEmpty())
215 Если (FPlatformFileManager::Get().GetPlatformFile().FileExists(*TargetImagePath))
217   Записывает в TypeOfImage значение UsingTargetImage
218   Вызывает ApplyImage(TargetImagePath)
220 Иначе
220   Если (FPlatformFileManager::Get().GetPlatformFile().FileExists(*DefaultImagePath))
222     Записывает в TypeOfImage значение UsingDefaultImage
223     Вызывает ApplyImage(DefaultImagePath)
225   Иначе
228     Объявляет — FString DefaultImagePathString(DefaultImagePath);
229     Если (DefaultImagePathString.IsEmpty())
231       Завершает вызов без значения
234     Записывает в TypeOfImage значение UsingDummyPlaceholderImage
236     Если (bRequiresSpecificSize)
238       Вызывает ErrorHintWidget->SetError(FText::Format( LOCTEXT("BadSizeNoImageHint", "No image at '{0}' ({1}x{2})"), FText::FromString(TargetImagePath), FText::AsNumber(RequiredImageDimensions.X), FText::AsNumber(RequiredImageDimensions.Y) ))
245     Иначе
247       Вызывает ErrorHintWidget->SetError(FText::Format(LOCTEXT("NoImageErrorHint", "No image at '{0}'"), FText::FromString(TargetImagePath)))
250     Вызывает ApplyPlaceholderImage()
```

<a id="sym-946304"></a>

## SExternalImagePicker::ApplyImage

Source/Developer/ExternalImagePicker/Private/SExternalImagePicker.cpp, строка 254 · function

```
void SExternalImagePicker::ApplyImage(const FString & ImagePath)
```

AST · строки 254–263

```
256 Если (ImageBrush.IsValid())
258   Вызывает FSlateApplication::Get().GetRenderer()->ReleaseDynamicResource(*ImageBrush.Get())
259   Вызывает ImageBrush.Reset()
262 Записывает в ImageBrush значение LoadImageAsBrush(ImagePath)
```

<a id="sym-946305"></a>

## SExternalImagePicker::ApplyPlaceholderImage

Source/Developer/ExternalImagePicker/Private/SExternalImagePicker.cpp, строка 265 · function

```
void SExternalImagePicker::ApplyPlaceholderImage()
```

AST · строки 265–273

```
267 Если (ImageBrush.IsValid())
269   Вызывает FSlateApplication::Get().GetRenderer()->ReleaseDynamicResource(*ImageBrush.Get())
272 Вызывает ImageBrush.Reset()
```

<a id="sym-946306"></a>

## SExternalImagePicker::LoadImageAsBrush

Source/Developer/ExternalImagePicker/Private/SExternalImagePicker.cpp, строка 275 · function

```
TSharedPtr<FSlateDynamicImageBrush> SExternalImagePicker::LoadImageAsBrush(const FString & ImagePath)
```

AST · строки 275–327

```
277 Объявляет — TSharedPtr< FSlateDynamicImageBrush > Brush;
278 Объявляет — bool bSucceeded = false;
280 Объявляет — TArray64<uint8> RawFileData;
281 Если ( FFileHelper::LoadFileToArray( RawFileData, *ImagePath ) )
283   Объявляет — IImageWrapperModule& ImageWrapperModule = FModuleManager::LoadModuleChecked<IImageWrapperModule>( FName("ImageWrapper") );
285   Объявляет — FImage Image;
286   Если ( ImageWrapperModule.DecompressImage(RawFileData.GetData(), RawFileData.Num(), Image) )
288     Вызывает Image.ChangeFormat(ERawImageFormat::BGRA8,EGammaSpace::sRGB)
291     Объявляет — TArray<uint8> ImageRawData32( MoveTemp(Image.RawData) );
292     Если (FSlateApplication::Get().GetRenderer()->GenerateDynamicImageResource(*ImagePath, Image.SizeX, Image.SizeY, ImageRawData32))
294       Записывает в Brush значение MakeShareable(new FSlateDynamicImageBrush(*ImagePath, FVector2D(Image.SizeX, Image.SizeY)))
295       Записывает в bSucceeded значение true
299   Если (!bSucceeded)
301     Вызывает UE_LOGF(LogSlate, Log, "External Image Picker: DecompressImage failed")
302     Вызывает ErrorHintWidget->SetError(LOCTEXT("BadFormatHint", "Unsupported image format"))
304   Иначе
306     Если (bRequiresSpecificSize)
308       Если (Brush->ImageSize != RequiredImageDimensions)
310         Вызывает ErrorHintWidget->SetError(FText::Format( LOCTEXT("BadSizeHint", "Incorrect size ({0}x{1} but should be {2}x{3})"), FText::AsNumber((int32)Brush->ImageSize.X), FText::AsNumber((int32)Brush->ImageSize.Y), FText::AsNumber(RequiredImageDimensions.X), FText::AsNumber(RequiredImageDimensions.Y) ))
321 Иначе
323   Вызывает UE_LOGF(LogSlate, Log, "Could not find file for image: %ls", *ImagePath)
326 Возвращает Brush
```

<a id="sym-946307"></a>

## SExternalImagePicker::OnPickFile

Source/Developer/ExternalImagePicker/Private/SExternalImagePicker.cpp, строка 330 · function

```
FReply SExternalImagePicker::OnPickFile()
```

AST · строки 330–381

```
332 Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
333 Если (DesktopPlatform)
335   Объявляет — FText Title;
336   Объявляет — FString TitleExtensions;
337   Объявляет — FString AssociatedExtensions;
338   Если (Extensions.Num() > 1)
340     Записывает в Title значение LOCTEXT("Image", "Image")
341     Записывает в TitleExtensions значение TEXT("*.") + FString::Join(Extensions, TEXT(", *."))
342     Записывает в AssociatedExtensions значение TitleExtensions.Replace(TEXT(", "), TEXT(";"))
344   Иначе
346     Записывает в Title значение FText::FromString(Extensions[0])
347     Записывает в TitleExtensions значение TEXT("*.") + Extensions[0]
348     Записывает в AssociatedExtensions значение TitleExtensions
351   Объявляет — TArray<FString> OutFiles;
352   Объявляет — const FString Filter = FString::Printf(TEXT("%s files (%s)|%s"), *Title.ToString(), *TitleExtensions, *AssociatedExtensions);
353   Объявляет — const FString DefaultPath = OnGetPickerPath.IsBound() ? OnGetPickerPath.Execute() : FPaths::GetPath(FPaths::GetProjectFilePath());
355   Объявляет — TSharedPtr<SWindow> ParentWindow = FSlateApplication::Get().FindWidgetWindow(AsShared());
356   Объявляет — void* ParentWindowHandle = (ParentWindow.IsValid() && ParentWindow->GetNativeWindow().IsValid()) ? ParentWindow->GetNativeWindow()->GetOSWindowHandle() : nullptr;
358   Если (DesktopPlatform->OpenFileDialog(ParentWindowHandle, FText::Format(LOCTEXT("ImagePickerDialogTitle", "Choose a {0} file"), Title).ToString(), DefaultPath, TEXT(""), Filter, EFileDialogFlags::None, OutFiles))
360     Вызывает check(OutFiles.Num() == 1)
363     Объявляет — FString SourceImagePath = FPaths::ConvertRelativePathToFull(OutFiles[0]);
364     Если (SourceImagePath != TargetImagePath)
366       Если ( ! OnExternalImagePicked.Execute(SourceImagePath, TargetImagePath) )
370         Вызывает UE_LOGF(LogSlate, Warning, "OnExternalImagePicked.Execute failed : %ls, %ls", *SourceImagePath, *TargetImagePath)
372       Иначе
374         Вызывает ApplyImageWithExtenstion(FPaths::GetExtension(SourceImagePath))
380 Возвращает FReply::Handled()
```

<a id="sym-946308"></a>

## SExternalImagePicker::OnGenerateImageClickedInternal

Source/Developer/ExternalImagePicker/Private/SExternalImagePicker.cpp, строка 383 · function

```
FReply SExternalImagePicker::OnGenerateImageClickedInternal(FOnClicked UserOnGenerateImageClicked)
```

AST · строки 383–397

```
385 Если (UserOnGenerateImageClicked.IsBound())
387   Если (!UserOnGenerateImageClicked.Execute().IsEventHandled())
389     Вызывает ErrorHintWidget->SetError(LOCTEXT("IconGenerationFailed", "Image generation failed"))
391   Иначе
393     Вызывает ApplyImage()
396 Возвращает FReply::Handled()
```

<a id="sym-946309"></a>

## SExternalImagePicker::HandleResetToDefault

Source/Developer/ExternalImagePicker/Private/SExternalImagePicker.cpp, строка 399 · function

```
void SExternalImagePicker::HandleResetToDefault()
```

AST · строки 399–405

```
401 Если (OnExternalImagePicked.Execute(DefaultImagePath, TargetImagePath))
403   Вызывает ApplyImage()
```

<a id="sym-946310"></a>

## SExternalImagePicker::GetResetToDefaultText

Source/Developer/ExternalImagePicker/Private/SExternalImagePicker.cpp, строка 407 · function

```
FText SExternalImagePicker::GetResetToDefaultText() const
```

Возвращает результат FText::FromString с аргументами DefaultImagePath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 407–410

```
409 Возвращает FText::FromString(DefaultImagePath)
```

<a id="sym-946311"></a>

## SExternalImagePicker::DiffersFromDefault

Source/Developer/ExternalImagePicker/Private/SExternalImagePicker.cpp, строка 412 · function

```
bool SExternalImagePicker::DiffersFromDefault() const
```

Результат определяет оператор != для левого операнда TargetImagePath и правого операнда DefaultImagePath.

AST · строки 412–415

```
414 Возвращает TargetImagePath != DefaultImagePath
```

<a id="sym-946312"></a>

## SExternalImagePicker::SLATE_BEGIN_ARGS

Source/Developer/ExternalImagePicker/Private/SExternalImagePicker.h, строка 21 · function

```
SExternalImagePicker::SLATE_BEGIN_ARGS(SExternalImagePicker)
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-946313"></a>

## SExternalImagePicker::SLATE_ARGUMENT

Source/Developer/ExternalImagePicker/Private/SExternalImagePicker.h, строка 24 · prototype

```
SExternalImagePicker::SLATE_ARGUMENT(FString,TargetImagePath)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
The path to the image we will be editing
```

<a id="sym-946314"></a>

## SExternalImagePicker::SLATE_ARGUMENT

Source/Developer/ExternalImagePicker/Private/SExternalImagePicker.h, строка 54 · prototype

```
SExternalImagePicker::SLATE_ARGUMENT(FOnClicked,OnGenerateImageClicked)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
Delegate fired when an Generate Image button is pressed
```

<a id="sym-946315"></a>

## SExternalImagePicker::ApplyImageWithExtenstion

Source/Developer/ExternalImagePicker/Private/SExternalImagePicker.h, строка 62 · prototype

```
void SExternalImagePicker::ApplyImageWithExtenstion(const FString & Extension)
```

[Разбор связанной реализации](symbols-0947.md#sym-946301)

Комментарий исходника

```
Applies the target image with the given extension to the preview, or the default if the target is missing
```

<a id="sym-946316"></a>

## SExternalImagePicker::ApplyFirstValidImage

Source/Developer/ExternalImagePicker/Private/SExternalImagePicker.h, строка 65 · prototype

```
void SExternalImagePicker::ApplyFirstValidImage()
```

[Разбор связанной реализации](symbols-0947.md#sym-946302)

Комментарий исходника

```
Applies the first valid image that matches one of the supported extensions
```

<a id="sym-946317"></a>

## SExternalImagePicker::ApplyImage

Source/Developer/ExternalImagePicker/Private/SExternalImagePicker.h, строка 68 · prototype

```
void SExternalImagePicker::ApplyImage()
```

[Разбор связанной реализации](symbols-0947.md#sym-946303)

Комментарий исходника

```
Applies the target image to the preview, or the default if the target is missing
```

<a id="sym-946318"></a>

## SExternalImagePicker::ApplyImage

Source/Developer/ExternalImagePicker/Private/SExternalImagePicker.h, строка 71 · prototype

```
void SExternalImagePicker::ApplyImage(const FString & ImagePath)
```

[Разбор связанной реализации](symbols-0947.md#sym-946304)

Комментарий исходника

```
Applies the image to the preview
```

<a id="sym-946319"></a>

## SExternalImagePicker::ApplyPlaceholderImage

Source/Developer/ExternalImagePicker/Private/SExternalImagePicker.h, строка 74 · prototype

```
void SExternalImagePicker::ApplyPlaceholderImage()
```

[Разбор связанной реализации](symbols-0947.md#sym-946305)

Комментарий исходника

```
Applies image used to indicate 'no image'
```

<a id="sym-946320"></a>

## SExternalImagePicker::OnPickFile

Source/Developer/ExternalImagePicker/Private/SExternalImagePicker.h, строка 77 · prototype

```
FReply SExternalImagePicker::OnPickFile()
```

[Разбор связанной реализации](symbols-0947.md#sym-946307)

Комментарий исходника

```
Delegate invoked when the 'pick file' button is clicked
```

<a id="sym-946321"></a>

## SExternalImagePicker::OnGenerateImageClickedInternal

Source/Developer/ExternalImagePicker/Private/SExternalImagePicker.h, строка 80 · prototype

```
FReply SExternalImagePicker::OnGenerateImageClickedInternal(FOnClicked UserOnGenerateImageClicked)
```

[Разбор связанной реализации](symbols-0947.md#sym-946308)

Комментарий исходника

```
Internal delegate invoked when the 'generate image' button is clicked, triggers supplied user delegate
```

<a id="sym-946322"></a>

## SExternalImagePicker::GetImage

Source/Developer/ExternalImagePicker/Private/SExternalImagePicker.h, строка 83 · prototype

```
const FSlateBrush * SExternalImagePicker::GetImage() const
```

[Разбор связанной реализации](symbols-0947.md#sym-946296)

Комментарий исходника

```
Delegate to retrieve the image to display
```

<a id="sym-946323"></a>

## SExternalImagePicker::GetImageTooltip

Source/Developer/ExternalImagePicker/Private/SExternalImagePicker.h, строка 86 · prototype

```
FText SExternalImagePicker::GetImageTooltip() const
```

[Разбор связанной реализации](symbols-0947.md#sym-946297)

Комментарий исходника

```
Returns a tooltip for the selected image, indicating the size
```

<a id="sym-946324"></a>

## SExternalImagePicker::GetConstrainedImageSize

Source/Developer/ExternalImagePicker/Private/SExternalImagePicker.h, строка 89 · prototype

```
FVector2D SExternalImagePicker::GetConstrainedImageSize() const
```

[Разбор связанной реализации](symbols-0947.md#sym-946298)

Комментарий исходника

```
Helper function to resize the image while retaining aspect ratio
```

<a id="sym-946325"></a>

## SExternalImagePicker::GetImageWidth

Source/Developer/ExternalImagePicker/Private/SExternalImagePicker.h, строка 92 · prototype

```
FOptionalSize SExternalImagePicker::GetImageWidth() const
```

[Разбор связанной реализации](symbols-0947.md#sym-946299)

Комментарий исходника

```
Delegate used to constrain the width of the displayed image
```

<a id="sym-946326"></a>

## SExternalImagePicker::GetImageHeight

Source/Developer/ExternalImagePicker/Private/SExternalImagePicker.h, строка 95 · prototype

```
FOptionalSize SExternalImagePicker::GetImageHeight() const
```

[Разбор связанной реализации](symbols-0947.md#sym-946300)

Комментарий исходника

```
Delegate used to constrain the height of the displayed image
```

<a id="sym-946327"></a>

## SExternalImagePicker::LoadImageAsBrush

Source/Developer/ExternalImagePicker/Private/SExternalImagePicker.h, строка 98 · prototype

```
TSharedPtr<FSlateDynamicImageBrush> SExternalImagePicker::LoadImageAsBrush(const FString & ImagePath)
```

[Разбор связанной реализации](symbols-0947.md#sym-946306)

Комментарий исходника

```
Load an image off disk & make a Slate brush out of it
```

<a id="sym-946328"></a>

## SExternalImagePicker::HandleResetToDefault

Source/Developer/ExternalImagePicker/Private/SExternalImagePicker.h, строка 101 · prototype

```
void SExternalImagePicker::HandleResetToDefault()
```

[Разбор связанной реализации](symbols-0947.md#sym-946309)

Комментарий исходника

```
Delegate handler for resetting the image to default
```

<a id="sym-946329"></a>

## SExternalImagePicker::GetResetToDefaultText

Source/Developer/ExternalImagePicker/Private/SExternalImagePicker.h, строка 104 · prototype

```
FText SExternalImagePicker::GetResetToDefaultText() const
```

[Разбор связанной реализации](symbols-0947.md#sym-946310)

Комментарий исходника

```
Delegate handler for getting the text to use when resetting to default
```

<a id="sym-946330"></a>

## SExternalImagePicker::DiffersFromDefault

Source/Developer/ExternalImagePicker/Private/SExternalImagePicker.h, строка 107 · prototype

```
bool SExternalImagePicker::DiffersFromDefault() const
```

[Разбор связанной реализации](symbols-0947.md#sym-946311)

Комментарий исходника

```
Check to see if we differ from the default
```

<a id="sym-946331"></a>

## DECLARE_DELEGATE_RetVal_TwoParams

Source/Developer/ExternalImagePicker/Public/IExternalImagePickerModule.h, строка 17 · prototype

```
DECLARE_DELEGATE_RetVal_TwoParams(bool,FOnExternalImagePicked,const FString &,const FString &)
```

Явное объявление · строки 17–17

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnExternalImagePicked,const FString &,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-946332"></a>

## DECLARE_DELEGATE_RetVal

Source/Developer/ExternalImagePicker/Public/IExternalImagePickerModule.h, строка 23 · prototype

```
DECLARE_DELEGATE_RetVal(FString,FOnGetPickerPath)
```

Явное объявление · строки 23–23

```
Объявляет одноадресный делегат. Аргументы объявления — (FString,FOnGetPickerPath). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-946333"></a>

## FExternalImagePickerConfiguration::FExternalImagePickerConfiguration

Source/Developer/ExternalImagePicker/Public/IExternalImagePickerModule.h, строка 30 · function

```
FExternalImagePickerConfiguration::FExternalImagePickerConfiguration()
```

AST · строки 30–34

```
31 Инициализирует — : MaxDisplayedImageDimensions(400.0f, 400.0f) , bRequiresSpecificSize(false)
33 Пустое тело функции.
```

<a id="sym-946334"></a>

## IExternalImagePickerModule::MakeEditorWidget

Source/Developer/ExternalImagePicker/Public/IExternalImagePickerModule.h, строка 85 · prototype

```
TSharedRef<class SWidget> IExternalImagePickerModule::MakeEditorWidget(const FExternalImagePickerConfiguration & InConfiguration)
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-946335"></a>

## IExternalImagePickerModule::Get

Source/Developer/ExternalImagePicker/Public/IExternalImagePickerModule.h, строка 92 · function

```
IExternalImagePickerModule & IExternalImagePickerModule::Get()
```

Границы Ctags · строки 92–95

```
94 Возвращает FModuleManager::LoadModuleChecked<IExternalImagePickerModule>("ExternalImagePicker")
```

<a id="sym-946336"></a>

## IMPLEMENT_MODULE

Source/Developer/FileUtilities/Private/FileUtilities.cpp, строка 5 · prototype

```
IMPLEMENT_MODULE(FDefaultModuleImpl,FileUtilities)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-946337"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Developer/FileUtilities/Private/Tests/ZipArchiveTest.cpp, строка 13 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogAutomationZipArchive,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-946338"></a>

## FZipArchiveTest::RunTest

Source/Developer/FileUtilities/Private/Tests/ZipArchiveTest.cpp, строка 21 · function

```
bool FZipArchiveTest::RunTest(const FString & InParameter)
```

AST с фрагментами · строки 21–89

```
23 Объявляет — const FString TempDir = FPaths::AutomationTransientDir();
24 Объявляет — const FString Prefix = TEXT("ZipArchiveTest");
25 Объявляет — const FString TxtExtension = TEXT(".txt");
26 Объявляет — const FString TempFileToZip = FPaths::CreateTempFilename(*TempDir, *Prefix, *TxtExtension);
29 Объявляет — const FString FileContents = TEXT("FileUtilities ZipArchive Test");
31 Объявляет — const FString ZipExtension = TEXT(".zip");
32 Объявляет — const FString ZipFilePath = FPaths::ConvertRelativePathToFull(FPaths::CreateTempFilename(*TempDir, *Prefix, *ZipExtension));
33 Объявляет — const FString TestDirectory = FPaths::GetPath(ZipFilePath);
36 Объявляет — const bool bMakeTree = true;
37 Вызывает UTEST_TRUE("Making directory tree", IFileManager::Get().MakeDirectory(*TestDirectory, bMakeTree))
39 Операция — ON_SCOPE_EXIT { // Make sure the Tmp folder gets deleted when the tests finishes const bool bRequireExists = true
43 Объявляет — const bool bRemoveTree = true;
44 Вызывает IFileManager::Get().DeleteDirectory(*TestDirectory, bRequireExists, bRemoveTree)
```

<a id="sym-946339"></a>

## FZipArchiveCompressTest::RunTest

Source/Developer/FileUtilities/Private/Tests/ZipArchiveTest.cpp, строка 94 · function

```
bool FZipArchiveCompressTest::RunTest(const FString & InParameter)
```

AST с фрагментами · строки 94–202

```
96 Объявляет — IFileManager& FileManager = IFileManager::Get();
97 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
99 Объявляет — FString FileExt = TEXT("");
100 Объявляет — FString FileDir = TEXT("");
101 Объявляет — bool bCompress = false;
102 Объявляет — FString CmdLine = FCommandLine::Get();
103 Вызывает FParse::Value(*CmdLine, TEXT("zipArchiveExt="), FileExt, false)
104 Вызывает FParse::Value(*CmdLine, TEXT("zipArchiveDir="), FileDir, false)
105 Записывает в bCompress значение FParse::Param(FCommandLine::Get(), TEXT("zipArchiveCompress"))
108 Если (FileExt.IsEmpty() || FileDir.IsEmpty())
110   Возвращает true
113 Объявляет — const FString TestDirectory = FPaths::AutomationTransientDir();
114 Вызывает PlatformFile.CreateDirectory(*TestDirectory)
116 Объявляет — const FString ZipFilePath = FPaths::ConvertRelativePathToFull(FPaths::CreateTempFilename(*TestDirectory, TEXT("ZipArchiveCompressTest"), TEXT(".zip")));
119 Объявляет — const bool bMakeTree = true;
120 Вызывает UTEST_TRUE("Making directory tree", IFileManager::Get().MakeDirectory(*TestDirectory, bMakeTree))
122 Операция — ON_SCOPE_EXIT { // Make sure the Tmp folder gets deleted when the tests finishes const bool bRequireExists = true
126 Объявляет — const bool bRemoveTree = true;
127 Вызывает FileManager.DeleteDirectory(*TestDirectory, bRequireExists, bRemoveTree)
```

<a id="sym-946340"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Developer/FileUtilities/Private/ZipArchivePrivate.h, строка 9 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogZipArchive,Display,Display)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-946341"></a>

## FZipArchiveReader::FImpl::Destruct

Source/Developer/FileUtilities/Private/ZipArchiveReader.cpp, строка 27 · prototype

```
void FZipArchiveReader::FImpl::Destruct()
```

[Разбор связанной реализации](symbols-0947.md#sym-946356)

<a id="sym-946342"></a>

## FZipArchiveReader::FImpl::ZipSourceFunctionReader

Source/Developer/FileUtilities/Private/ZipArchiveReader.cpp, строка 28 · prototype

```
zip_int64_t FZipArchiveReader::FImpl::ZipSourceFunctionReader(void * OutData,zip_uint64_t DataLen,zip_source_cmd_t Command)
```

[Разбор связанной реализации](symbols-0947.md#sym-946361)

<a id="sym-946343"></a>

## FZipArchiveReader::FImpl::ZipSourceFunctionReaderStatic

Source/Developer/FileUtilities/Private/ZipArchiveReader.cpp, строка 30 · prototype

```
zip_int64_t FZipArchiveReader::FImpl::ZipSourceFunctionReaderStatic(void * InUserData,void * OutData,zip_uint64_t DataLen,zip_source_cmd_t Command)
```

[Разбор связанной реализации](symbols-0947.md#sym-946360)

<a id="sym-946344"></a>

## FZipArchiveReader::FImpl::FImpl

Source/Developer/FileUtilities/Private/ZipArchiveReader.cpp, строка 34 · prototype

```
FZipArchiveReader::FImpl::FImpl(IFileHandle * InFileHandle,FOutputDevice * ErrorHandler)
```

[Разбор связанной реализации](symbols-0947.md#sym-946354)

<a id="sym-946345"></a>

## FZipArchiveReader::FImpl::~FImpl

Source/Developer/FileUtilities/Private/ZipArchiveReader.cpp, строка 35 · prototype

```
FZipArchiveReader::FImpl::~FImpl()
```

[Разбор связанной реализации](symbols-0947.md#sym-946355)

<a id="sym-946346"></a>

## FZipArchiveReader::FImpl::IsValid

Source/Developer/FileUtilities/Private/ZipArchiveReader.cpp, строка 37 · prototype

```
bool FZipArchiveReader::FImpl::IsValid() const
```

[Разбор связанной реализации](symbols-0947.md#sym-946357)

<a id="sym-946347"></a>

## FZipArchiveReader::FImpl::GetFileNames

Source/Developer/FileUtilities/Private/ZipArchiveReader.cpp, строка 38 · prototype

```
TArray<FString> FZipArchiveReader::FImpl::GetFileNames() const
```

[Разбор связанной реализации](symbols-0947.md#sym-946358)

<a id="sym-946348"></a>

## FZipArchiveReader::FImpl::TryReadFile

Source/Developer/FileUtilities/Private/ZipArchiveReader.cpp, строка 39 · prototype

```
bool FZipArchiveReader::FImpl::TryReadFile(FStringView FileName,TArray<uint8> & OutData,FOutputDevice * ErrorHandler,UE::FileUtilities::FZipFileMetaData * OutMetadata) const
```

[Разбор связанной реализации](symbols-0947.md#sym-946359)

<a id="sym-946349"></a>

## FZipArchiveReader::FZipArchiveReader

Source/Developer/FileUtilities/Private/ZipArchiveReader.cpp, строка 43 · function

```
FZipArchiveReader::FZipArchiveReader(IFileHandle * InFileHandle,FOutputDevice * ErrorHandler)
```

AST · строки 43–46

```
44 Инициализирует — : Impl(MakeUnique<FZipArchiveReader::FImpl>(InFileHandle, ErrorHandler))
45 Пустое тело функции.
```

<a id="sym-946350"></a>

## FZipArchiveReader::~FZipArchiveReader

Source/Developer/FileUtilities/Private/ZipArchiveReader.cpp, строка 49 · prototype

```
FZipArchiveReader::~FZipArchiveReader()
```

Явное объявление · строки 49–49

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-946351"></a>

## FZipArchiveReader::IsValid

Source/Developer/FileUtilities/Private/ZipArchiveReader.cpp, строка 51 · function

```
bool FZipArchiveReader::IsValid() const
```

Возвращает результат Impl->IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–54

```
53 Возвращает Impl->IsValid()
```

<a id="sym-946352"></a>

## FZipArchiveReader::GetFileNames

Source/Developer/FileUtilities/Private/ZipArchiveReader.cpp, строка 56 · function

```
TArray<FString> FZipArchiveReader::GetFileNames() const
```

Возвращает результат Impl->GetFileNames без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–59

```
58 Возвращает Impl->GetFileNames()
```

<a id="sym-946353"></a>

## FZipArchiveReader::TryReadFile

Source/Developer/FileUtilities/Private/ZipArchiveReader.cpp, строка 61 · function

```
bool FZipArchiveReader::TryReadFile(FStringView FileName,TArray<uint8> & OutData,FOutputDevice * ErrorHandler,UE::FileUtilities::FZipFileMetaData * OutMetadata) const
```

Возвращает результат Impl->TryReadFile с аргументами FileName, OutData, ErrorHandler, OutMetadata. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–66

```
65 Возвращает Impl->TryReadFile(FileName, OutData, ErrorHandler, OutMetadata)
```

<a id="sym-946354"></a>

## FZipArchiveReader::FImpl::FImpl

Source/Developer/FileUtilities/Private/ZipArchiveReader.cpp, строка 68 · function

```
FZipArchiveReader::FImpl::FImpl(IFileHandle * InFileHandle,FOutputDevice * ErrorHandler)
```

Границы Ctags · строки 68–152

```
71 Если (!FileHandle)
73   Вызывает Destruct()
74   Завершает вызов без значения
77 Если (FileHandle->Tell() != 0)
79   Вызывает FileHandle->Seek(0)
81 Записывает в FilePos значение 0
82 Записывает в FileSize значение FileHandle->Size()
83 Объявляет — zip_error_t ZipError;
84 Вызывает zip_error_init(&ZipError)
85 Записывает в ZipFileSource значение zip_source_function_create(ZipSourceFunctionReaderStatic, this, &ZipError)
86 Если (!ZipFileSource)
88   Если (ErrorHandler)
90     Вызывает ErrorHandler->Log(LogZipArchive.GetCategoryName(), ELogVerbosity::Display, FString::Printf(TEXT("Could not create ZipSourceFunction: %hs"), zip_error_strerror(&ZipError)))
93   Вызывает zip_error_fini(&ZipError)
94   Вызывает Destruct()
95   Завершает вызов без значения
98 Вызывает zip_error_init(&ZipError)
99 Записывает в ZipFile значение zip_open_from_source(ZipFileSource, ZIP_RDONLY, &ZipError)
100 Если (!ZipFile)
102   Если (ErrorHandler)
104     Вызывает ErrorHandler->Log(LogZipArchive.GetCategoryName(), ELogVerbosity::Display, FString::Printf(TEXT("Could not parse zip file: %hs"), zip_error_strerror(&ZipError)))
107   Вызывает zip_error_fini(&ZipError)
108   Вызывает Destruct()
109   Завершает вызов без значения
112 Объявляет — zip_int64_t NumberOfFiles = zip_get_num_entries(ZipFile, 0);
113 Если (NumberOfFiles < 0 || MAX_int32 < NumberOfFiles)
115   Если (ErrorHandler)
117     Вызывает ErrorHandler->Log(LogZipArchive.GetCategoryName(), ELogVerbosity::Display, TEXT("Invalid number of embedded files in the zip."))
120   Вызывает Destruct()
121   Завершает вызов без значения
123 Вызывает EmbeddedFileToIndex.Reserve(NumberOfFiles)
126 Цикл — for (zip_int64_t i = 0; i < NumberOfFiles; i++)
128   Объявляет — zip_stat_t ZipFileStat;
129   Если (zip_stat_index(ZipFile, i, 0, &ZipFileStat) != 0)
131     Если (ErrorHandler)
133       Вызывает ErrorHandler->Log(LogZipArchive.GetCategoryName(), ELogVerbosity::Display, TEXT("Could not get stat for embedded file."))
136     Вызывает Destruct()
137     Завершает вызов без значения
139   Объявляет — zip_uint64_t ValidStat = ZipFileStat.valid;
140   Если (!(ValidStat & ZIP_STAT_NAME))
142     Если (ErrorHandler)
144       Вызывает ErrorHandler->Log(LogZipArchive.GetCategoryName(), ELogVerbosity::Display, TEXT("Stat for embedded file does not include name."))
147     Вызывает Destruct()
148     Завершает вызов без значения
150   Вызывает EmbeddedFileToIndex.Add(FString(ANSI_TO_TCHAR(ZipFileStat.name)), i)
```

<a id="sym-946355"></a>

## FZipArchiveReader::FImpl::~FImpl

Source/Developer/FileUtilities/Private/ZipArchiveReader.cpp, строка 154 · function

```
FZipArchiveReader::FImpl::~FImpl()
```

Передаёт управление Destruct без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 154–157

```
156 Вызывает Destruct()
```

<a id="sym-946356"></a>

## FZipArchiveReader::FImpl::Destruct

Source/Developer/FileUtilities/Private/ZipArchiveReader.cpp, строка 159 · function

```
void FZipArchiveReader::FImpl::Destruct()
```

Границы Ctags · строки 159–174

```
161 Вызывает EmbeddedFileToIndex.Empty()
162 Если (ZipFile)
164   Вызывает zip_close(ZipFile)
165   Записывает в ZipFile значение nullptr
167 Если (ZipFileSource)
169   Вызывает zip_source_close(ZipFileSource)
170   Записывает в ZipFileSource значение nullptr
172 Операция — delete FileHandle
173 Записывает в FileHandle значение nullptr
```

<a id="sym-946357"></a>

## FZipArchiveReader::FImpl::IsValid

Source/Developer/FileUtilities/Private/ZipArchiveReader.cpp, строка 176 · function

```
bool FZipArchiveReader::FImpl::IsValid() const
```

Результат определяет оператор != для левого операнда ZipFile и правого операнда nullptr.

Границы Ctags · строки 176–179

```
178 Возвращает ZipFile != nullptr
```

<a id="sym-946358"></a>

## FZipArchiveReader::FImpl::GetFileNames

Source/Developer/FileUtilities/Private/ZipArchiveReader.cpp, строка 181 · function

```
TArray<FString> FZipArchiveReader::FImpl::GetFileNames() const
```

Границы Ctags · строки 181–186

```
183 Объявляет — TArray<FString> Result;
184 Вызывает EmbeddedFileToIndex.GenerateKeyArray(Result)
185 Возвращает Result
```

<a id="sym-946359"></a>

## FZipArchiveReader::FImpl::TryReadFile

Source/Developer/FileUtilities/Private/ZipArchiveReader.cpp, строка 188 · function

```
bool FZipArchiveReader::FImpl::TryReadFile(FStringView FileName,TArray<uint8> & OutData,FOutputDevice * ErrorHandler,UE::FileUtilities::FZipFileMetaData * OutMetadata) const
```

Границы Ctags с фрагментами · строки 188–274

```
192 Вызывает OutData.Reset()
194 Объявляет — const zip_int64_t* Index = EmbeddedFileToIndex.FindByHash(GetTypeHash(FileName), FileName);
195 Если (!Index)
197   Если (ErrorHandler)
199     Вызывает ErrorHandler->Log(LogZipArchive.GetCategoryName(), ELogVerbosity::Display, FString::Printf(TEXT("File %.*s was not found in the zip file's list of embedded files."), FileName.Len(), FileName.GetData()))
203   Возвращает false
206 Объявляет — zip_stat_t ZipFileStat;
207 Если (zip_stat_index(ZipFile, *Index, 0, &ZipFileStat) != 0)
209   Если (ErrorHandler)
211     Вызывает ErrorHandler->Log(LogZipArchive.GetCategoryName(), ELogVerbosity::Display, TEXT("Could not get stat for embedded file."))
214   Возвращает false
217 Если (!(ZipFileStat.valid & ZIP_STAT_SIZE))
219   Если (ErrorHandler)
221     Вызывает ErrorHandler->Log(LogZipArchive.GetCategoryName(), ELogVerbosity::Display, TEXT("Stat for embedded file does not include size."))
224   Возвращает false
227 Если (ZipFileStat.size == 0)
229   Возвращает true
231 Если (ZipFileStat.size > MAX_int32)
233   Если (ErrorHandler)
235     Вызывает ErrorHandler->Log(LogZipArchive.GetCategoryName(), ELogVerbosity::Display, FString::Printf(TEXT("Embedded file %.*s has size %" UINT64_FMT " which is too large to store in a TArray."), FileName.Len(), FileName.GetData(), ZipFileStat.size))
239   Возвращает false
242 Вызывает OutData.SetNumUninitialized(ZipFileStat.size, EAllowShrinking::No)
244 Объявляет — zip_file* EmbeddedFile = zip_fopen_index(ZipFile, *Index, 0 /* flags */);
245 Если (!EmbeddedFile)
247   Если (ErrorHandler)
249     Вызывает ErrorHandler->Log(LogZipArchive.GetCategoryName(), ELogVerbosity::Display, TEXT("zip_fopen_index failed."))
252   Вызывает OutData.Reset()
253   Возвращает false
255 Объявляет — bool bReadSuccess = zip_fread(EmbeddedFile, OutData.GetData(), ZipFileStat.size) == ZipFileStat.size;
256 Вызывает zip_fclose(EmbeddedFile)
257 Если (!bReadSuccess)
259   Если (ErrorHandler)
261     Вызывает ErrorHandler->Log(LogZipArchive.GetCategoryName(), ELogVerbosity::Display, TEXT("zip_fread failed."))
264   Вызывает OutData.Reset()
265   Возвращает false
268 Если (OutMetadata && ZipFileStat.valid & ZIP_STAT_MTIME)
270   Записывает в OutMetadata->Timestamp значение FDateTime::FromUnixTimestamp(ZipFileStat.mtime)
273 Возвращает true
```

<a id="sym-946360"></a>

## FZipArchiveReader::FImpl::ZipSourceFunctionReaderStatic

Source/Developer/FileUtilities/Private/ZipArchiveReader.cpp, строка 276 · function

```
zip_int64_t FZipArchiveReader::FImpl::ZipSourceFunctionReaderStatic(void * InUserData,void * OutData,zip_uint64_t DataLen,zip_source_cmd_t Command)
```

Границы Ctags · строки 276–281

```
279 Возвращает reinterpret_cast<FZipArchiveReader::FImpl*>(InUserData)->ZipSourceFunctionReader( OutData, DataLen, Command)
```

<a id="sym-946361"></a>

## FZipArchiveReader::FImpl::ZipSourceFunctionReader

Source/Developer/FileUtilities/Private/ZipArchiveReader.cpp, строка 283 · function

```
zip_int64_t FZipArchiveReader::FImpl::ZipSourceFunctionReader(void * OutData,zip_uint64_t DataLen,zip_source_cmd_t Command)
```

Границы Ctags · строки 283–348

```
286 Выбор ветви — switch (Command)
288   Ветка ZIP_SOURCE_OPEN
289     Возвращает 0
290   Ветка ZIP_SOURCE_READ
291     Если (FilePos == FileSize)
293       Возвращает 0
295     Записывает в DataLen значение FMath::Min(static_cast<zip_uint64_t>(FileSize - FilePos), DataLen)
296     Если (!FileHandle->Read(reinterpret_cast<uint8*>(OutData), DataLen))
298       Возвращает 0
300     Обновляет FilePos операцией += с DataLen
301     Возвращает DataLen
302   Ветка ZIP_SOURCE_CLOSE
303     Возвращает 0
304   Ветка ZIP_SOURCE_STAT
306     Объявляет — zip_stat_t* OutStat = reinterpret_cast<zip_stat_t*>(OutData);
307     Вызывает zip_stat_init(OutStat)
308     Записывает в OutStat->size значение FileSize
309     Записывает в OutStat->comp_size значение FileSize
310     Записывает в OutStat->comp_method значение ZIP_CM_STORE
311     Записывает в OutStat->encryption_method значение ZIP_EM_NONE
312     Записывает в OutStat->valid значение ZIP_STAT_SIZE | ZIP_STAT_COMP_SIZE | ZIP_STAT_COMP_METHOD | ZIP_STAT_ENCRYPTION_METHOD
313     Возвращает sizeof(*OutStat)
315   Ветка ZIP_SOURCE_ERROR
317     Объявляет — zip_uint32_t* OutLibZipError = reinterpret_cast<zip_uint32_t*>(OutData);
318     Объявляет — zip_uint32_t* OutSystemError = OutLibZipError + 1;
319     Записывает в *OutLibZipError значение ZIP_ER_INTERNAL
320     Записывает в *OutSystemError значение 0
321     Возвращает 2 * sizeof(*OutLibZipError)
323   Ветка ZIP_SOURCE_FREE
324     Возвращает 0
325   Ветка ZIP_SOURCE_SEEK
327     Объявляет — zip_int64_t NewOffset = zip_source_seek_compute_offset(FilePos, FileSize, OutData, DataLen, nullptr);
328     Если (NewOffset < 0 || FileSize < static_cast<uint64>(NewOffset))
330       Возвращает -1
333     Если (!FileHandle->Seek(NewOffset))
335       Возвращает -1
337     Записывает в FilePos значение NewOffset
338     Возвращает 0
340   Ветка ZIP_SOURCE_TELL
341     Возвращает static_cast<zip_int64_t>(FilePos)
342   Ветка ZIP_SOURCE_SUPPORTS
343     Возвращает zip_source_make_command_bitmap(ZIP_SOURCE_OPEN, ZIP_SOURCE_READ, ZIP_SOURCE_CLOSE, ZIP_SOURCE_STAT, ZIP_SOURCE_ERROR, ZIP_SOURCE_FREE, ZIP_SOURCE_SEEK, ZIP_SOURCE_TELL, ZIP_SOURCE_SUPPORTS, -1)
345   Ветка default
346     Возвращает 0
```

<a id="sym-946362"></a>

## DEFINE_LOG_CATEGORY

Source/Developer/FileUtilities/Private/ZipArchiveWriter.cpp, строка 14 · prototype

```
DEFINE_LOG_CATEGORY(LogZipArchive)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-946363"></a>

## FZipArchiveWriter::FZipArchiveWriter

Source/Developer/FileUtilities/Private/ZipArchiveWriter.cpp, строка 131 · function

```
FZipArchiveWriter::FZipArchiveWriter(IFileHandle * InFile,EZipArchiveOptions InZipOptions)
```

AST · строки 131–135

```
132 Инициализирует — : File(InFile), ZipOptions(InZipOptions)
134 Пустое тело функции.
```

<a id="sym-946364"></a>

## FZipArchiveWriter::~FZipArchiveWriter

Source/Developer/FileUtilities/Private/ZipArchiveWriter.cpp, строка 137 · function

```
FZipArchiveWriter::~FZipArchiveWriter()
```

AST · строки 137–212

```
139 Вызывает UE_LOGF(LogZipArchive, Display, "Closing zip file with %d entries.", Files.Num())
142 Объявляет — uint64 DirStartOffset = Tell();
144 Перебор — for (FFileEntry& Entry : Files)
146   Объявляет — FUtf8String UTF8Filename = *Entry.Filename;
150   Объявляет — FZipCDHeader ZipCDHeader;
151   Записывает в ZipCDHeader.GenPurposeBit значение (uint16)EZipGenPurposeFlags::LanguageEncodingFlag
152   Записывает в ZipCDHeader.CompMode значение Entry.bIsCompress ? ZIP_CM_DEFLATE : ZIP_CM_STORE
153   Записывает в ZipCDHeader.TimeDate значение Entry.Time
154   Записывает в ZipCDHeader.Crc значение Entry.Crc32
155   Записывает в ZipCDHeader.UnCompressedSize значение 0xFFFFFFFF
156   Записывает в ZipCDHeader.CompressedSize значение 0xFFFFFFFF
157   Записывает в ZipCDHeader.FilenameLength значение UTF8Filename.Len()
158   Записывает в ZipCDHeader.ExtraFieldLength значение sizeof(FZipCDHeaderExtraFields)
159   Записывает в ZipCDHeader.RelativeLocHeaderOffset значение 0xFFFFFFFF
160   Вызывает Write((void*)&ZipCDHeader, sizeof(FZipCDHeader))
163   Вызывает Write((void*)GetData(UTF8Filename), UTF8Filename.Len())
168   Объявляет — FZipCDHeaderExtraFields Zip64ExtraField;
169   Записывает в Zip64ExtraField.Length значение sizeof(Zip64ExtraField) - sizeof(Zip64ExtraField.Id) - sizeof(Zip64ExtraField.Length)
170   Записывает в Zip64ExtraField.UnCompressedSize значение Entry.UnCompressedSize
171   Записывает в Zip64ExtraField.CompressedSize значение Entry.CompressedSize
172   Записывает в Zip64ExtraField.Offset значение Entry.Offset
173   Вызывает Write((void*)&Zip64ExtraField, sizeof(FZipCDHeaderExtraFields))
174   Вызывает Flush()
177 Объявляет — uint64_t EndOffsetCD = Tell();
178 Объявляет — uint64_t DirectorySizeInBytes = EndOffsetCD - DirStartOffset;
184 Объявляет — FZip64EndOfCDRecord Zip64EndOfCDRecord;
185 Записывает в Zip64EndOfCDRecord.CDRecords значение Files.Num()
186 Записывает в Zip64EndOfCDRecord.CDTotalRecords значение Files.Num()
187 Записывает в Zip64EndOfCDRecord.CDSize значение DirectorySizeInBytes
188 Записывает в Zip64EndOfCDRecord.CDStartOffset значение DirStartOffset
189 Вызывает Write((void*)&Zip64EndOfCDRecord, sizeof(FZip64EndOfCDRecord))
194 Объявляет — FZip64EndOfCDLocator Zip64EndOfCDLocator;
195 Записывает в Zip64EndOfCDLocator.EndOffsetCD значение EndOffsetCD
196 Вызывает Write((void*)&Zip64EndOfCDLocator, sizeof(FZip64EndOfCDLocator))
201 Объявляет — FZipEndOfCDRecord ZipEndOfCDRecord;
202 Вызывает Write((void*)&ZipEndOfCDRecord, sizeof(FZipEndOfCDRecord))
204 Вызывает Flush()
206 Если (File)
209   Операция — delete File
210   Записывает в File значение nullptr
```

<a id="sym-946365"></a>

## FZipArchiveWriter::AddFile

Source/Developer/FileUtilities/Private/ZipArchiveWriter.cpp, строка 214 · function

```
void FZipArchiveWriter::AddFile(const FString & Filename,TConstArrayView<uint8> Data,const FDateTime & Timestamp)
```

AST · строки 214–310

```
216 Если (!ensureMsgf(!Filename.IsEmpty(), TEXT("Failed to write data to zip file; filename is empty.")))
218   Завершает вызов без значения
221 Если (EnumHasAnyFlags(ZipOptions, EZipArchiveOptions::RemoveDuplicate))
223   Если (Files.IndexOfByPredicate([&SearchName = Filename](const FFileEntry& Entry) { return Entry.Filename == SearchName; }) != INDEX_NONE)
225     Завершает вызов без значения
229 Объявляет — uint32 Crc = FCrc::MemCrc32(Data.GetData(), Data.Num());
232 Объявляет — uint32 ZipTime = (Timestamp.GetSecond() / 2) | (Timestamp.GetMinute() << 5) | (Timestamp.GetHour() << 11) | (Timestamp.GetDay() << 16) | (Timestamp.GetMonth() << 21) | ((Timestamp.GetYear() - 1980) << 25);
240 Объявляет — uint64 FileOffset = Tell();
242 Объявляет — TArray<uint8> TempCompressedData;
243 Объявляет — int32 OriginalSize = Data.Num();
244 Объявляет — int32 FinalDataSize = Data.Num();
245 Объявляет — void* WriteData = (void*)Data.GetData();
246 Объявляет — bool bCompressionIsValid = false;
249 Если (EnumHasAnyFlags(ZipOptions, EZipArchiveOptions::Deflate))
252   Объявляет — int32 CompressedSize = FCompression::CompressMemoryBound(NAME_Zlib, OriginalSize, COMPRESS_NoFlags);
253   Вызывает TempCompressedData.AddUninitialized(CompressedSize)
254   Объявляет — bool bSuccess = FCompression::CompressMemory( NAME_Zlib, TempCompressedData.GetData(), CompressedSize, WriteData, OriginalSize, COMPRESS_NoFlags, // Flags passed into zlib's defalteInit2 function. // From zlib.net/manual.html: // windowBits can also be –8..–15 for raw deflate. In this case, -windowBits determines the window size. // deflate() will then generate raw deflate data with no zlib header or trailer, and will not compute a check value. -DEFAULT_ZLIB_BIT_WINDOW);
267   Если (bSuccess)
269     Записывает в WriteData значение (void*)TempCompressedData.GetData()
270     Записывает в bCompressionIsValid значение true
271     Записывает в FinalDataSize значение CompressedSize
275 Объявляет — FFileEntry* Entry = new (Files) FFileEntry(Filename, Crc, FileOffset, ZipTime);
276 Записывает в Entry->CompressedSize значение FinalDataSize
277 Записывает в Entry->UnCompressedSize значение OriginalSize
278 Записывает в Entry->bIsCompress значение bCompressionIsValid
283 Объявляет — FUtf8String UTF8Filename = *Entry->Filename;
284 Объявляет — FZipLocalHeader ZipLocalHeader;
285 Записывает в ZipLocalHeader.GenPurposeBit значение (uint16)EZipGenPurposeFlags::LanguageEncodingFlag
286 Записывает в ZipLocalHeader.CompMode значение bCompressionIsValid ? ZIP_CM_DEFLATE : ZIP_CM_STORE
287 Записывает в ZipLocalHeader.TimeDate значение ZipTime
288 Записывает в ZipLocalHeader.Crc значение Crc
289 Записывает в ZipLocalHeader.CompressedSize значение 0xFFFFFFFF
290 Записывает в ZipLocalHeader.UnCompressedSize значение 0xFFFFFFFF
291 Записывает в ZipLocalHeader.FileNameLength значение UTF8Filename.Len()
292 Записывает в ZipLocalHeader.ExtraFieldLength значение sizeof(FZip64ExtraFieldHeader)
293 Вызывает Write((void*)&ZipLocalHeader, sizeof(FZipLocalHeader))
295 Вызывает Write((void*)GetData(UTF8Filename), UTF8Filename.Len())
300 Объявляет — FZip64ExtraFieldHeader Zip64ExtraFieldHeader;
301 Записывает в Zip64ExtraFieldHeader.UnCompressedSize значение OriginalSize
302 Записывает в Zip64ExtraFieldHeader.CompressedSize значение FinalDataSize
303 Вызывает Write((void*)&Zip64ExtraFieldHeader, sizeof(FZip64ExtraFieldHeader))
308 Вызывает Write((void*)WriteData, FinalDataSize)
309 Вызывает Flush()
```

<a id="sym-946366"></a>

## FZipArchiveWriter::AddFile::__anon11a5f3d20102

Source/Developer/FileUtilities/Private/ZipArchiveWriter.cpp, строка 223 · function

```
FZipArchiveWriter::AddFile::__anon11a5f3d20102(const FFileEntry& Entry)
```

Лямбда AST · строки 223–223

```
223 Захват лямбды — [&SearchName = Filename]
223 Возвращает Entry.Filename == SearchName
```

<a id="sym-946367"></a>

## FZipArchiveWriter::AddFile

Source/Developer/FileUtilities/Private/ZipArchiveWriter.cpp, строка 312 · function

```
void FZipArchiveWriter::AddFile(const FString & Filename,const TArray<uint8> & Data,const FDateTime & Timestamp)
```

AST · строки 312–315

```
314 Вызывает AddFile(Filename, TConstArrayView<uint8>(Data), Timestamp)
```

<a id="sym-946368"></a>

## FZipArchiveWriter::Flush

Source/Developer/FileUtilities/Private/ZipArchiveWriter.cpp, строка 317 · function

```
void FZipArchiveWriter::Flush()
```

AST · строки 317–330

```
319 Если (Buffer.Num())
321   Если (File && !File->Write(Buffer.GetData(), Buffer.Num()))
323     Вызывает UE_LOGF(LogZipArchive, Error, "Failed to write to zip file. Zip file writing aborted.")
324     Операция — delete File
325     Записывает в File значение nullptr
328   Вызывает Buffer.Reset(Buffer.Num())
```

<a id="sym-946369"></a>

## FZipArchiveReader::FZipArchiveReader

Source/Developer/FileUtilities/Public/FileUtilities/ZipArchiveReader.h, строка 31 · prototype

```
FZipArchiveReader::FZipArchiveReader(IFileHandle * InFileHandle,FOutputDevice * ErrorHandler=nullptr)
```

[Разбор связанной реализации](symbols-0947.md#sym-946349)

Комментарий исходника

```
Constructs the ZipArchive to read from a FileHandle. Takes ownership of the FileHandle
(even if it is corrupt); it will be closed by the destructor.
```

<a id="sym-946370"></a>

## FZipArchiveReader::~FZipArchiveReader

Source/Developer/FileUtilities/Public/FileUtilities/ZipArchiveReader.h, строка 32 · prototype

```
FZipArchiveReader::~FZipArchiveReader()
```

[Разбор связанной реализации](symbols-0947.md#sym-946350)

<a id="sym-946371"></a>

## FZipArchiveReader::IsValid

Source/Developer/FileUtilities/Public/FileUtilities/ZipArchiveReader.h, строка 34 · prototype

```
bool FZipArchiveReader::IsValid() const
```

[Разбор связанной реализации](symbols-0947.md#sym-946351)

<a id="sym-946372"></a>

## FZipArchiveReader::GetFileNames

Source/Developer/FileUtilities/Public/FileUtilities/ZipArchiveReader.h, строка 36 · prototype

```
TArray<FString> FZipArchiveReader::GetFileNames() const
```

[Разбор связанной реализации](symbols-0947.md#sym-946352)

<a id="sym-946373"></a>

## FZipArchiveReader::TryReadFile

Source/Developer/FileUtilities/Public/FileUtilities/ZipArchiveReader.h, строка 37 · prototype

```
bool FZipArchiveReader::TryReadFile(FStringView FileName,TArray<uint8> & OutData,FOutputDevice * ErrorHandler=nullptr,UE::FileUtilities::FZipFileMetaData * OutMetadata=nullptr) const
```

[Разбор связанной реализации](symbols-0947.md#sym-946353)

<a id="sym-946374"></a>

## ENUM_CLASS_FLAGS

Source/Developer/FileUtilities/Public/FileUtilities/ZipArchiveWriter.h, строка 27 · prototype

```
ENUM_CLASS_FLAGS(EZipArchiveOptions)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-946375"></a>

## FZipArchiveWriter::FFileEntry::FFileEntry

Source/Developer/FileUtilities/Public/FileUtilities/ZipArchiveWriter.h, строка 42 · function

```
FZipArchiveWriter::FFileEntry::FFileEntry(const FString & InFilename,uint32 InCrc32,uint64 InOffset,uint32 InTime)
```

AST · строки 42–51

```
43 Инициализирует — : Filename(InFilename) , Crc32(InCrc32) , Offset(InOffset) , Time(InTime) , CompressedSize(0) , UnCompressedSize(0) , bIsCompress(false)
50 Пустое тело функции.
```

<a id="sym-946376"></a>

## FZipArchiveWriter::Write

Source/Developer/FileUtilities/Public/FileUtilities/ZipArchiveWriter.h, строка 60 · function

```
void FZipArchiveWriter::Write(uint16 V)
```

AST · строки 60–60

```
60 Вызывает Write((void*)&V, sizeof(V))
```

<a id="sym-946377"></a>

## FZipArchiveWriter::Write

Source/Developer/FileUtilities/Public/FileUtilities/ZipArchiveWriter.h, строка 61 · function

```
void FZipArchiveWriter::Write(uint32 V)
```

AST · строки 61–61

```
61 Вызывает Write((void*)&V, sizeof(V))
```

<a id="sym-946378"></a>

## FZipArchiveWriter::Write

Source/Developer/FileUtilities/Public/FileUtilities/ZipArchiveWriter.h, строка 62 · function

```
void FZipArchiveWriter::Write(uint64 V)
```

AST · строки 62–62

```
62 Вызывает Write((void*)&V, sizeof(V))
```

<a id="sym-946379"></a>

## FZipArchiveWriter::Write

Source/Developer/FileUtilities/Public/FileUtilities/ZipArchiveWriter.h, строка 63 · function

```
void FZipArchiveWriter::Write(void * Src,uint64 Size)
```

AST · строки 63–70

```
65 Если (Size)
67   Объявляет — void* Dst = &Buffer[Buffer.AddUninitialized(IntCastChecked<int32>(Size))];
68   Вызывает FMemory::Memcpy(Dst, Src, Size)
```

<a id="sym-946380"></a>

## FZipArchiveWriter::Tell

Source/Developer/FileUtilities/Public/FileUtilities/ZipArchiveWriter.h, строка 71 · function

```
uint64 FZipArchiveWriter::Tell()
```

AST · строки 71–71

```
71 Возвращает (File ? File->Tell() : 0) + Buffer.Num()
```

<a id="sym-946381"></a>

## FZipArchiveWriter::Flush

Source/Developer/FileUtilities/Public/FileUtilities/ZipArchiveWriter.h, строка 72 · prototype

```
void FZipArchiveWriter::Flush()
```

[Разбор связанной реализации](symbols-0947.md#sym-946368)

<a id="sym-946382"></a>

## FZipArchiveWriter::FZipArchiveWriter

Source/Developer/FileUtilities/Public/FileUtilities/ZipArchiveWriter.h, строка 75 · prototype

```
UE_API FZipArchiveWriter::FZipArchiveWriter(IFileHandle * InFile,EZipArchiveOptions InZipOptions=EZipArchiveOptions::None)
```

[Разбор связанной реализации](symbols-0947.md#sym-946363)

<a id="sym-946383"></a>

## FZipArchiveWriter::~FZipArchiveWriter

Source/Developer/FileUtilities/Public/FileUtilities/ZipArchiveWriter.h, строка 76 · prototype

```
UE_API FZipArchiveWriter::~FZipArchiveWriter()
```

[Разбор связанной реализации](symbols-0947.md#sym-946364)

<a id="sym-946384"></a>

## FZipArchiveWriter::AddFile

Source/Developer/FileUtilities/Public/FileUtilities/ZipArchiveWriter.h, строка 78 · prototype

```
UE_API void FZipArchiveWriter::AddFile(const FString & Filename,TConstArrayView<uint8> Data,const FDateTime & Timestamp)
```

[Разбор связанной реализации](symbols-0947.md#sym-946365)

<a id="sym-946385"></a>

## FZipArchiveWriter::AddFile

Source/Developer/FileUtilities/Public/FileUtilities/ZipArchiveWriter.h, строка 79 · prototype

```
UE_API void FZipArchiveWriter::AddFile(const FString & Filename,const TArray<uint8> & Data,const FDateTime & Timestamp)
```

[Разбор связанной реализации](symbols-0947.md#sym-946367)

<a id="sym-946386"></a>

## UFuncTestRenderingComponent::CreateSceneProxy

Source/Developer/FunctionalTesting/Classes/FuncTestRenderingComponent.h, строка 18 · prototype

```
FPrimitiveSceneProxy * UFuncTestRenderingComponent::CreateSceneProxy()
```

[Разбор связанной реализации](symbols-0947.md#sym-946756)

Комментарий исходника

```
~ Begin UPrimitiveComponent Interface
```

<a id="sym-946387"></a>

## UFuncTestRenderingComponent::ShouldRecreateProxyOnUpdateTransform

Source/Developer/FunctionalTesting/Classes/FuncTestRenderingComponent.h, строка 19 · function

```
bool UFuncTestRenderingComponent::ShouldRecreateProxyOnUpdateTransform() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 19–19

```
19 Возвращает true
```

<a id="sym-946388"></a>

## UFuncTestRenderingComponent::CalcBounds

Source/Developer/FunctionalTesting/Classes/FuncTestRenderingComponent.h, строка 23 · prototype

```
FBoxSphereBounds UFuncTestRenderingComponent::CalcBounds(const FTransform & LocalToWorld) const
```

[Разбор связанной реализации](symbols-0947.md#sym-946757)

Комментарий исходника

```
~ Begin USceneComponent Interface
```

<a id="sym-946389"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams

Source/Developer/FunctionalTesting/Classes/FunctionalAITest.h, строка 20 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FFunctionalTestAISpawned,AAIController *,Controller,APawn *,Pawn)
```

Явное объявление · строки 20–20

```
Объявляет многоадресный делегат. Аргументы объявления — (FFunctionalTestAISpawned,AAIController *,Controller,APawn *,Pawn). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:62  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-946390"></a>

## FAITestSpawnInfoBase::GENERATED_USTRUCT_BODY

Source/Developer/FunctionalTesting/Classes/FunctionalAITest.h, строка 30 · prototype

```
FAITestSpawnInfoBase::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-946391"></a>

## FAITestSpawnInfoBase::FAITestSpawnInfoBase

Source/Developer/FunctionalTesting/Classes/FunctionalAITest.h, строка 50 · function

```
FAITestSpawnInfoBase::FAITestSpawnInfoBase()
```

AST · строки 50–55

```
51 Инициализирует — : SpawnLocation(nullptr) , NumberToSpawn(1) , SpawnDelay(0.0f) , PreSpawnDelay(0.0f)
55 Пустое тело функции.
```

<a id="sym-946392"></a>

## FAITestSpawnInfoBase::~FAITestSpawnInfoBase

Source/Developer/FunctionalTesting/Classes/FunctionalAITest.h, строка 57 · prototype

```
FAITestSpawnInfoBase::~FAITestSpawnInfoBase()
```

Явное объявление · строки 57–57

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-946393"></a>

## FAITestSpawnInfoBase::IsValid

Source/Developer/FunctionalTesting/Classes/FunctionalAITest.h, строка 59 · function

```
bool FAITestSpawnInfoBase::IsValid() const
```

Результат определяет оператор != для левого операнда SpawnLocation и правого операнда NULL.

AST · строки 59–59

```
59 Возвращает SpawnLocation != NULL
```

<a id="sym-946394"></a>

## FAITestSpawnInfoBase::Spawn

Source/Developer/FunctionalTesting/Classes/FunctionalAITest.h, строка 61 · prototype

```
bool FAITestSpawnInfoBase::Spawn(AFunctionalAITestBase * AITest) const
```

Явное объявление · строки 61–61

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-946395"></a>

## FAITestSpawnInfo::FAITestSpawnInfo

Source/Developer/FunctionalTesting/Classes/FunctionalAITest.h, строка 98 · function

```
FAITestSpawnInfo::FAITestSpawnInfo()
```

AST · строки 98–100

```
99 Инициализирует — : BehaviorTree(nullptr)
100 Пустое тело функции.
```

<a id="sym-946396"></a>

## FAITestSpawnInfo::IsValid

Source/Developer/FunctionalTesting/Classes/FunctionalAITest.h, строка 102 · function

```
bool FAITestSpawnInfo::IsValid() const
```

AST · строки 102–102

```
102 Возвращает PawnClass != NULL && FAITestSpawnInfoBase::IsValid()
```

<a id="sym-946397"></a>

## FAITestSpawnInfo::Spawn

Source/Developer/FunctionalTesting/Classes/FunctionalAITest.h, строка 104 · prototype

```
UE_API bool FAITestSpawnInfo::Spawn(AFunctionalAITestBase * AITest) const
```

[Разбор связанной реализации](symbols-0947.md#sym-946788)

<a id="sym-946398"></a>

## FPendingDelayedSpawn::FPendingDelayedSpawn

Source/Developer/FunctionalTesting/Classes/FunctionalAITest.h, строка 128 · function

```
FPendingDelayedSpawn::FPendingDelayedSpawn()
```

AST · строки 128–134

```
129 Инициализирует — : NumberToSpawnLeft(uint32(-1)) , TimeToNextSpawn(FLT_MAX) , bFinished(true) , SpawnSetIndex(uint32(-1)) , SpawnInfoIndex(uint32(-1))
134 Пустое тело функции.
```

<a id="sym-946399"></a>

## FPendingDelayedSpawn::FPendingDelayedSpawn

Source/Developer/FunctionalTesting/Classes/FunctionalAITest.h, строка 136 · function

```
FPendingDelayedSpawn::FPendingDelayedSpawn(const uint32 InSpawnSetIndex,const uint32 InSpawnInfoIndex,const int32 InNumberToSpawnLeft,const float InTimeToNextSpawn)
```

AST · строки 136–143

```
137 Инициализирует — : NumberToSpawnLeft(InNumberToSpawnLeft) , TimeToNextSpawn(InTimeToNextSpawn) , bFinished(false) , SpawnSetIndex(InSpawnSetIndex) , SpawnInfoIndex(InSpawnInfoIndex)
142 Пустое тело функции.
```

<a id="sym-946400"></a>

## FPendingDelayedSpawn::Tick

Source/Developer/FunctionalTesting/Classes/FunctionalAITest.h, строка 145 · prototype

```
void FPendingDelayedSpawn::Tick(float TimeDelta,AFunctionalAITestBase * AITest)
```

[Разбор связанной реализации](symbols-0947.md#sym-946789)

<a id="sym-946401"></a>

## FAITestSpawnSetBase::FAITestSpawnSetBase

Source/Developer/FunctionalTesting/Classes/FunctionalAITest.h, строка 169 · function

```
FAITestSpawnSetBase::FAITestSpawnSetBase()
```

AST · строки 169–172

```
170 Инициализирует — : bEnabled(true) , FallbackSpawnLocation(nullptr)
172 Пустое тело функции.
```

<a id="sym-946402"></a>

## FAITestSpawnSetBase::~FAITestSpawnSetBase

Source/Developer/FunctionalTesting/Classes/FunctionalAITest.h, строка 174 · prototype

```
FAITestSpawnSetBase::~FAITestSpawnSetBase()
```

Явное объявление · строки 174–174

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-946403"></a>

## FAITestSpawnSetBase::GetSpawnInfo

Source/Developer/FunctionalTesting/Classes/FunctionalAITest.h, строка 177 · prototype

```
const FAITestSpawnInfoBase * FAITestSpawnSetBase::GetSpawnInfo(const int32 SpawnInfoIndex) const
```

Явное объявление · строки 177–177

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-946404"></a>

## FAITestSpawnSetBase::GetSpawnInfo

Source/Developer/FunctionalTesting/Classes/FunctionalAITest.h, строка 180 · prototype

```
FAITestSpawnInfoBase * FAITestSpawnSetBase::GetSpawnInfo(const int32 SpawnInfoIndex)
```

Явное объявление · строки 180–180

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-946405"></a>

## FAITestSpawnSetBase::IsValidSpawnInfoIndex

Source/Developer/FunctionalTesting/Classes/FunctionalAITest.h, строка 183 · prototype

```
bool FAITestSpawnSetBase::IsValidSpawnInfoIndex(const int32 Index) const
```

Явное объявление · строки 183–183

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-946406"></a>

## FAITestSpawnSetBase::ForEachSpawnInfo

Source/Developer/FunctionalTesting/Classes/FunctionalAITest.h, строка 186 · prototype

```
void FAITestSpawnSetBase::ForEachSpawnInfo(TFunctionRef<void (const FAITestSpawnInfoBase &)> Predicate) const
```

Явное объявление · строки 186–186

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-946407"></a>

## FAITestSpawnSetBase::ForEachSpawnInfo

Source/Developer/FunctionalTesting/Classes/FunctionalAITest.h, строка 189 · prototype

```
void FAITestSpawnSetBase::ForEachSpawnInfo(TFunctionRef<void (FAITestSpawnInfoBase &)> Predicate)
```

Явное объявление · строки 189–189

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-946408"></a>

## FAITestSpawnSet::FAITestSpawnSet

Source/Developer/FunctionalTesting/Classes/FunctionalAITest.h, строка 210 · function

```
FAITestSpawnSet::FAITestSpawnSet()
```

AST · строки 210–210

```
210 Пустое тело функции.
```

<a id="sym-946409"></a>

## FAITestSpawnSet::ForEachSpawnInfo

Source/Developer/FunctionalTesting/Classes/FunctionalAITest.h, строка 213 · prototype

```
void FAITestSpawnSet::ForEachSpawnInfo(TFunctionRef<void (const FAITestSpawnInfoBase &)> Predicate) const
```

[Разбор связанной реализации](symbols-0947.md#sym-946794)

Комментарий исходника

```
To iterate through the spawn info container and execute Predicate on each in a const-correct way.
```

<a id="sym-946410"></a>

## FAITestSpawnSet::ForEachSpawnInfo

Source/Developer/FunctionalTesting/Classes/FunctionalAITest.h, строка 216 · prototype

```
void FAITestSpawnSet::ForEachSpawnInfo(TFunctionRef<void (FAITestSpawnInfoBase &)> Predicate)
```

[Разбор связанной реализации](symbols-0947.md#sym-946793)

Комментарий исходника

```
To iterate through the spawn info container and execute Predicate on each.
```

<a id="sym-946411"></a>

## FAITestSpawnSet::GetSpawnInfo

Source/Developer/FunctionalTesting/Classes/FunctionalAITest.h, строка 219 · prototype

```
const FAITestSpawnInfoBase * FAITestSpawnSet::GetSpawnInfo(const int32 SpawnInfoIndex) const
```

[Разбор связанной реализации](symbols-0947.md#sym-946790)

Комментарий исходника

```
Return the FAITestSpawnInfoBase at this index of the SpawnInfoContainer array. Const-correct version.
```

<a id="sym-946412"></a>

## FAITestSpawnSet::GetSpawnInfo

Source/Developer/FunctionalTesting/Classes/FunctionalAITest.h, строка 222 · prototype

```
FAITestSpawnInfoBase * FAITestSpawnSet::GetSpawnInfo(const int32 SpawnInfoIndex)
```

[Разбор связанной реализации](symbols-0947.md#sym-946791)

Комментарий исходника

```
Return the FAITestSpawnInfoBase at this index of the SpawnInfoContainer array.
```

<a id="sym-946413"></a>

## FAITestSpawnSet::IsValidSpawnInfoIndex

Source/Developer/FunctionalTesting/Classes/FunctionalAITest.h, строка 225 · prototype

```
bool FAITestSpawnSet::IsValidSpawnInfoIndex(const int32 Index) const
```

[Разбор связанной реализации](symbols-0947.md#sym-946792)

Комментарий исходника

```
Return whether the index is valid in the SpawnInfoContainer array.
```

<a id="sym-946414"></a>

## AFunctionalAITestBase::AFunctionalAITestBase

Source/Developer/FunctionalTesting/Classes/FunctionalAITest.h, строка 245 · prototype

```
UE_API AFunctionalAITestBase::AFunctionalAITestBase(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-0947.md#sym-946758)

<a id="sym-946415"></a>

## AFunctionalAITestBase::ForEachSpawnSet

Source/Developer/FunctionalTesting/Classes/FunctionalAITest.h, строка 248 · prototype

```
void AFunctionalAITestBase::ForEachSpawnSet(TFunctionRef<void (const FAITestSpawnSetBase &)> Predicate) const
```

Явное объявление · строки 248–248

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-946416"></a>

## AFunctionalAITestBase::ForEachSpawnSet

Source/Developer/FunctionalTesting/Classes/FunctionalAITest.h, строка 251 · prototype

```
void AFunctionalAITestBase::ForEachSpawnSet(TFunctionRef<void (FAITestSpawnSetBase &)> Predicate)
```

Явное объявление · строки 251–251

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-946417"></a>

## AFunctionalAITestBase::RemoveSpawnSetIfPredicate

Source/Developer/FunctionalTesting/Classes/FunctionalAITest.h, строка 254 · prototype

```
void AFunctionalAITestBase::RemoveSpawnSetIfPredicate(TFunctionRef<bool (FAITestSpawnSetBase &)> Predicate)
```

Явное объявление · строки 254–254

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-946418"></a>

## AFunctionalAITestBase::GetSpawnSet

Source/Developer/FunctionalTesting/Classes/FunctionalAITest.h, строка 257 · prototype

```
const FAITestSpawnSetBase * AFunctionalAITestBase::GetSpawnSet(const int32 SpawnSetIndex) const
```

Явное объявление · строки 257–257

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-946419"></a>

## AFunctionalAITestBase::GetSpawnSet

Source/Developer/FunctionalTesting/Classes/FunctionalAITest.h, строка 260 · prototype

```
FAITestSpawnSetBase * AFunctionalAITestBase::GetSpawnSet(const int32 SpawnSetIndex)
```

Явное объявление · строки 260–260

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-946420"></a>

## AFunctionalAITestBase::GetSpawnInfo

Source/Developer/FunctionalTesting/Classes/FunctionalAITest.h, строка 263 · prototype

```
UE_API const FAITestSpawnInfoBase * AFunctionalAITestBase::GetSpawnInfo(const int32 SpawnSetIndex,const int32 SpawnInfoIndex) const
```

[Разбор связанной реализации](symbols-0947.md#sym-946785)

Комментарий исходника

```
Return the SpawnInfo at SpawnInfoIndexof the SpawnSet at SpawnSetIndex. Const-correct version.
```

<a id="sym-946421"></a>

## AFunctionalAITestBase::GetSpawnInfo

Source/Developer/FunctionalTesting/Classes/FunctionalAITest.h, строка 266 · prototype

```
UE_API FAITestSpawnInfoBase * AFunctionalAITestBase::GetSpawnInfo(const int32 SpawnSetIndex,const int32 SpawnInfoIndex)
```

[Разбор связанной реализации](symbols-0947.md#sym-946786)

Комментарий исходника

```
Return the SpawnInfo at SpawnInfoIndexof the SpawnSet at SpawnSetIndex.
```

<a id="sym-946422"></a>

## AFunctionalAITestBase::IsValidSpawnSetIndex

Source/Developer/FunctionalTesting/Classes/FunctionalAITest.h, строка 269 · prototype

```
bool AFunctionalAITestBase::IsValidSpawnSetIndex(const int32 Index) const
```

Явное объявление · строки 269–269

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-946423"></a>

## AFunctionalAITestBase::Spawn

Source/Developer/FunctionalTesting/Classes/FunctionalAITest.h, строка 279 · prototype

```
UE_API bool AFunctionalAITestBase::Spawn(const int32 SpawnSetIndex,const int32 SpawnInfoIndex)
```

[Разбор связанной реализации](symbols-0947.md#sym-946787)

Комментарий исходника

```
Spawn this AI at this SpawnInfoIndex of the SpawnSetIndex spawn set. 

@param SpawnSetIndex	The index of the spawn set in the SpawnSets array
@param SpawnInfoIndex	The index of the spawn info in the spawn set

@return True if spawn was successful.
```

<a id="sym-946424"></a>

## AFunctionalAITestBase::IsOneOfSpawnedPawns

Source/Developer/FunctionalTesting/Classes/FunctionalAITest.h, строка 324 · prototype

```
UE_API bool AFunctionalAITestBase::IsOneOfSpawnedPawns(AActor * Actor)
```

[Разбор связанной реализации](symbols-0947.md#sym-946759)

<a id="sym-946425"></a>

## AFunctionalAITestBase::BeginPlay

Source/Developer/FunctionalTesting/Classes/FunctionalAITest.h, строка 328 · prototype

```
UE_API void AFunctionalAITestBase::BeginPlay()
```

[Разбор связанной реализации](symbols-0947.md#sym-946760)

<a id="sym-946426"></a>

## AFunctionalAITestBase::Tick

Source/Developer/FunctionalTesting/Classes/FunctionalAITest.h, строка 331 · prototype

```
UE_API void AFunctionalAITestBase::Tick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0947.md#sym-946781)

<a id="sym-946427"></a>

## AFunctionalAITestBase::RunTest

Source/Developer/FunctionalTesting/Classes/FunctionalAITest.h, строка 334 · prototype

```
UE_API bool AFunctionalAITestBase::RunTest(const TArray<FString> & Params=TArray<FString> ())
```

[Разбор связанной реализации](symbols-0947.md#sym-946764)

<a id="sym-946428"></a>

## AFunctionalAITestBase::StartTest

Source/Developer/FunctionalTesting/Classes/FunctionalAITest.h, строка 335 · prototype

```
UE_API void AFunctionalAITestBase::StartTest()
```

[Разбор связанной реализации](symbols-0947.md#sym-946765)

<a id="sym-946429"></a>

## AFunctionalAITestBase::OnTimeout

Source/Developer/FunctionalTesting/Classes/FunctionalAITest.h, строка 336 · prototype

```
UE_API void AFunctionalAITestBase::OnTimeout()
```

[Разбор связанной реализации](symbols-0947.md#sym-946767)

<a id="sym-946430"></a>

## AFunctionalAITestBase::IsReady_Implementation

Source/Developer/FunctionalTesting/Classes/FunctionalAITest.h, строка 337 · prototype

```
UE_API bool AFunctionalAITestBase::IsReady_Implementation()
```

[Разбор связанной реализации](symbols-0947.md#sym-946766)

<a id="sym-946431"></a>

## AFunctionalAITestBase::WantsToRunAgain

Source/Developer/FunctionalTesting/Classes/FunctionalAITest.h, строка 338 · prototype

```
UE_API bool AFunctionalAITestBase::WantsToRunAgain() const
```

[Разбор связанной реализации](symbols-0947.md#sym-946772)

<a id="sym-946432"></a>

## AFunctionalAITestBase::GatherRelevantActors

Source/Developer/FunctionalTesting/Classes/FunctionalAITest.h, строка 339 · prototype

```
UE_API void AFunctionalAITestBase::GatherRelevantActors(TArray<AActor * > & OutActors) const
```

[Разбор связанной реализации](symbols-0947.md#sym-946773)

<a id="sym-946433"></a>

## AFunctionalAITestBase::CleanUp

Source/Developer/FunctionalTesting/Classes/FunctionalAITest.h, строка 340 · prototype

```
UE_API void AFunctionalAITestBase::CleanUp()
```

[Разбор связанной реализации](symbols-0947.md#sym-946776)

<a id="sym-946434"></a>

## AFunctionalAITestBase::GetAdditionalTestFinishedMessage

Source/Developer/FunctionalTesting/Classes/FunctionalAITest.h, строка 341 · prototype

```
UE_API FString AFunctionalAITestBase::GetAdditionalTestFinishedMessage(EFunctionalTestResult TestResult) const
```

[Разбор связанной реализации](symbols-0947.md#sym-946777)

<a id="sym-946435"></a>

## AFunctionalAITestBase::GetReproString

Source/Developer/FunctionalTesting/Classes/FunctionalAITest.h, строка 342 · prototype

```
UE_API FString AFunctionalAITestBase::GetReproString() const
```

[Разбор связанной реализации](symbols-0947.md#sym-946778)

<a id="sym-946436"></a>

## AFunctionalAITestBase::AddSpawnedPawn

Source/Developer/FunctionalTesting/Classes/FunctionalAITest.h, строка 344 · prototype

```
UE_API void AFunctionalAITestBase::AddSpawnedPawn(APawn & SpawnedPawn)
```

[Разбор связанной реализации](symbols-0947.md#sym-946782)

<a id="sym-946437"></a>

## AFunctionalAITestBase::GetRandomizedLocation

Source/Developer/FunctionalTesting/Classes/FunctionalAITest.h, строка 346 · prototype

```
UE_API FVector AFunctionalAITestBase::GetRandomizedLocation(const FVector & Location) const
```

[Разбор связанной реализации](symbols-0947.md#sym-946783)

<a id="sym-946438"></a>

## AFunctionalAITestBase::KillOffSpawnedPawns

Source/Developer/FunctionalTesting/Classes/FunctionalAITest.h, строка 350 · prototype

```
UE_API void AFunctionalAITestBase::KillOffSpawnedPawns()
```

[Разбор связанной реализации](symbols-0947.md#sym-946779)

<a id="sym-946439"></a>

## AFunctionalAITestBase::ClearPendingDelayedSpawns

Source/Developer/FunctionalTesting/Classes/FunctionalAITest.h, строка 351 · prototype

```
UE_API void AFunctionalAITestBase::ClearPendingDelayedSpawns()
```

[Разбор связанной реализации](symbols-0947.md#sym-946780)

<a id="sym-946440"></a>

## AFunctionalAITestBase::StartSpawning

Source/Developer/FunctionalTesting/Classes/FunctionalAITest.h, строка 352 · prototype

```
UE_API void AFunctionalAITestBase::StartSpawning()
```

[Разбор связанной реализации](symbols-0947.md#sym-946769)

<a id="sym-946441"></a>

## AFunctionalAITestBase::OnSpawningFailure

Source/Developer/FunctionalTesting/Classes/FunctionalAITest.h, строка 353 · prototype

```
UE_API void AFunctionalAITestBase::OnSpawningFailure()
```

[Разбор связанной реализации](symbols-0947.md#sym-946771)

<a id="sym-946442"></a>

## AFunctionalAITestBase::IsNavMeshReady

Source/Developer/FunctionalTesting/Classes/FunctionalAITest.h, строка 354 · prototype

```
UE_API bool AFunctionalAITestBase::IsNavMeshReady() const
```

[Разбор связанной реализации](symbols-0947.md#sym-946784)

<a id="sym-946443"></a>

## AFunctionalAITest::ForEachSpawnSet

Source/Developer/FunctionalTesting/Classes/FunctionalAITest.h, строка 371 · prototype

```
UE_API void AFunctionalAITest::ForEachSpawnSet(TFunctionRef<void (const FAITestSpawnSetBase &)> Predicate) const
```

[Разбор связанной реализации](symbols-0947.md#sym-946795)

Комментарий исходника

```
Iterate through the list of spawn sets and execute Predicate on each in a const-correct way.
```

<a id="sym-946444"></a>

## AFunctionalAITest::ForEachSpawnSet

Source/Developer/FunctionalTesting/Classes/FunctionalAITest.h, строка 374 · prototype

```
UE_API void AFunctionalAITest::ForEachSpawnSet(TFunctionRef<void (FAITestSpawnSetBase &)> Predicate)
```

[Разбор связанной реализации](symbols-0947.md#sym-946796)

Комментарий исходника

```
Iterate through the list of spawn sets and execute Predicate on each.
```

<a id="sym-946445"></a>

## AFunctionalAITest::RemoveSpawnSetIfPredicate

Source/Developer/FunctionalTesting/Classes/FunctionalAITest.h, строка 377 · prototype

```
UE_API void AFunctionalAITest::RemoveSpawnSetIfPredicate(TFunctionRef<bool (FAITestSpawnSetBase &)> Predicate)
```

[Разбор связанной реализации](symbols-0947.md#sym-946797)

Комментарий исходника

```
Iterate through the list of spawn sets and remove the spawn set if Predicate returns true.
```

<a id="sym-946446"></a>

## AFunctionalAITest::GetSpawnSet

Source/Developer/FunctionalTesting/Classes/FunctionalAITest.h, строка 380 · prototype

```
UE_API const FAITestSpawnSetBase * AFunctionalAITest::GetSpawnSet(const int32 SpawnSetIndex) const
```

[Разбор связанной реализации](symbols-0947.md#sym-946798)

Комментарий исходника

```
Return the SpawnSet at this index of the SpawnSets array. Const-correct version.
```

<a id="sym-946447"></a>

## AFunctionalAITest::GetSpawnSet

Source/Developer/FunctionalTesting/Classes/FunctionalAITest.h, строка 383 · prototype

```
UE_API FAITestSpawnSetBase * AFunctionalAITest::GetSpawnSet(const int32 SpawnSetIndex)
```

[Разбор связанной реализации](symbols-0947.md#sym-946799)

Комментарий исходника

```
Return the SpawnSet at this index of the SpawnSets array.
```

<a id="sym-946448"></a>

## AFunctionalAITest::IsValidSpawnSetIndex

Source/Developer/FunctionalTesting/Classes/FunctionalAITest.h, строка 386 · prototype

```
UE_API bool AFunctionalAITest::IsValidSpawnSetIndex(const int32 Index) const
```

[Разбор связанной реализации](symbols-0947.md#sym-946800)

Комментарий исходника

```
Return whether the index is valid in the SpawnSets array.
```

<a id="sym-946449"></a>

## FFunctionalTestExternalProfiler::StartProfiler

Source/Developer/FunctionalTesting/Classes/FunctionalTest.h, строка 31 · function

```
void FFunctionalTestExternalProfiler::StartProfiler(const bool bWantPause)
```

Передаёт управление StartScopedTimer с аргументами bWantPause. Сам вызов записан как отдельная инструкция.

AST · строки 31–31

```
31 Вызывает StartScopedTimer(bWantPause)
```

<a id="sym-946450"></a>

## FFunctionalTestExternalProfiler::StopProfiler

Source/Developer/FunctionalTesting/Classes/FunctionalTest.h, строка 32 · function

```
void FFunctionalTestExternalProfiler::StopProfiler()
```

Передаёт управление StopScopedTimer без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 32–32

```
32 Вызывает StopScopedTimer()
```

<a id="sym-946451"></a>

## FStatsData::FStatsData

Source/Developer/FunctionalTesting/Classes/FunctionalTest.h, строка 38 · function

```
FStatsData::FStatsData()
```

AST · строки 38–38

```
38 Инициализирует — :NumFrames(0), SumTimeSeconds(0.0f)
38 Пустое тело функции.
```

<a id="sym-946452"></a>

## FPerfStatsRecord::FPerfStatsRecord

Source/Developer/FunctionalTesting/Classes/FunctionalTest.h, строка 51 · prototype

```
UE_API FPerfStatsRecord::FPerfStatsRecord(FString InName)
```

[Разбор связанной реализации](symbols-0947.md#sym-946884)

<a id="sym-946453"></a>

## FPerfStatsRecord::SetBudgets

Source/Developer/FunctionalTesting/Classes/FunctionalTest.h, строка 64 · prototype

```
UE_API void FPerfStatsRecord::SetBudgets(float InGPUBudget,float InRenderThreadBudget,float InGameThreadBudget)
```

[Разбор связанной реализации](symbols-0947.md#sym-946885)

<a id="sym-946454"></a>

## FPerfStatsRecord::Sample

Source/Developer/FunctionalTesting/Classes/FunctionalTest.h, строка 65 · prototype

```
UE_API void FPerfStatsRecord::Sample(UWorld * Owner,float DeltaSeconds,bool bBaseline)
```

[Разбор связанной реализации](symbols-0947.md#sym-946896)

<a id="sym-946455"></a>

## FPerfStatsRecord::GetReportString

Source/Developer/FunctionalTesting/Classes/FunctionalTest.h, строка 67 · prototype

```
UE_API FString FPerfStatsRecord::GetReportString() const
```

[Разбор связанной реализации](symbols-0947.md#sym-946886)

<a id="sym-946456"></a>

## FPerfStatsRecord::GetBaselineString

Source/Developer/FunctionalTesting/Classes/FunctionalTest.h, строка 68 · prototype

```
UE_API FString FPerfStatsRecord::GetBaselineString() const
```

[Разбор связанной реализации](symbols-0947.md#sym-946887)

<a id="sym-946457"></a>

## FPerfStatsRecord::GetRecordString

Source/Developer/FunctionalTesting/Classes/FunctionalTest.h, строка 69 · prototype

```
UE_API FString FPerfStatsRecord::GetRecordString() const
```

[Разбор связанной реализации](symbols-0947.md#sym-946888)

<a id="sym-946458"></a>

## FPerfStatsRecord::GetOverBudgetString

Source/Developer/FunctionalTesting/Classes/FunctionalTest.h, строка 70 · prototype

```
UE_API FString FPerfStatsRecord::GetOverBudgetString() const
```

[Разбор связанной реализации](symbols-0947.md#sym-946889)

<a id="sym-946459"></a>

## FPerfStatsRecord::GetGPUTimes

Source/Developer/FunctionalTesting/Classes/FunctionalTest.h, строка 72 · prototype

```
UE_API void FPerfStatsRecord::GetGPUTimes(double & OutMin,double & OutMax,double & OutAvg) const
```

[Разбор связанной реализации](symbols-0947.md#sym-946893)

<a id="sym-946460"></a>

## FPerfStatsRecord::GetGameThreadTimes

Source/Developer/FunctionalTesting/Classes/FunctionalTest.h, строка 73 · prototype

```
UE_API void FPerfStatsRecord::GetGameThreadTimes(double & OutMin,double & OutMax,double & OutAvg) const
```

[Разбор связанной реализации](symbols-0947.md#sym-946894)

<a id="sym-946461"></a>

## FPerfStatsRecord::GetRenderThreadTimes

Source/Developer/FunctionalTesting/Classes/FunctionalTest.h, строка 74 · prototype

```
UE_API void FPerfStatsRecord::GetRenderThreadTimes(double & OutMin,double & OutMax,double & OutAvg) const
```

[Разбор связанной реализации](symbols-0947.md#sym-946895)

<a id="sym-946462"></a>

## FPerfStatsRecord::IsWithinGPUBudget

Source/Developer/FunctionalTesting/Classes/FunctionalTest.h, строка 76 · prototype

```
UE_API bool FPerfStatsRecord::IsWithinGPUBudget() const
```

[Разбор связанной реализации](symbols-0947.md#sym-946890)

<a id="sym-946463"></a>

## FPerfStatsRecord::IsWithinGameThreadBudget

Source/Developer/FunctionalTesting/Classes/FunctionalTest.h, строка 77 · prototype

```
UE_API bool FPerfStatsRecord::IsWithinGameThreadBudget() const
```

[Разбор связанной реализации](symbols-0947.md#sym-946891)

<a id="sym-946464"></a>

## FPerfStatsRecord::IsWithinRenderThreadBudget

Source/Developer/FunctionalTesting/Classes/FunctionalTest.h, строка 78 · prototype

```
UE_API bool FPerfStatsRecord::IsWithinRenderThreadBudget() const
```

[Разбор связанной реализации](symbols-0947.md#sym-946892)

<a id="sym-946465"></a>

## UAutomationPerformaceHelper::UAutomationPerformaceHelper

Source/Developer/FunctionalTesting/Classes/FunctionalTest.h, строка 115 · prototype

```
UE_API UAutomationPerformaceHelper::UAutomationPerformaceHelper()
```

[Разбор связанной реализации](symbols-0947.md#sym-946897)

<a id="sym-946466"></a>

## UAutomationPerformaceHelper::GetWorld

Source/Developer/FunctionalTesting/Classes/FunctionalTest.h, строка 118 · prototype

```
UE_API UWorld * UAutomationPerformaceHelper::GetWorld() const
```

[Разбор связанной реализации](symbols-0947.md#sym-946898)

Комментарий исходника

```
UObject interface
```

<a id="sym-946467"></a>

## UAutomationPerformaceHelper::Tick

Source/Developer/FunctionalTesting/Classes/FunctionalTest.h, строка 124 · prototype

```
UE_API void UAutomationPerformaceHelper::Tick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0947.md#sym-946903)

<a id="sym-946468"></a>

## UAutomationPerformaceHelper::Sample

Source/Developer/FunctionalTesting/Classes/FunctionalTest.h, строка 128 · prototype

```
UE_API void UAutomationPerformaceHelper::Sample(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0947.md#sym-946904)

Комментарий исходника

```
Adds a sample to the stats counters for the current performance stats record.
```

<a id="sym-946469"></a>

## UAutomationPerformaceHelper::BeginRecordingBaseline

Source/Developer/FunctionalTesting/Classes/FunctionalTest.h, строка 131 · prototype

```
UE_API void UAutomationPerformaceHelper::BeginRecordingBaseline(FString RecordName)
```

[Разбор связанной реализации](symbols-0947.md#sym-946899)

Комментарий исходника

```
Begins recording a new named performance stats record. We start by recording the baseline
```

<a id="sym-946470"></a>

## UAutomationPerformaceHelper::EndRecordingBaseline

Source/Developer/FunctionalTesting/Classes/FunctionalTest.h, строка 134 · prototype

```
UE_API void UAutomationPerformaceHelper::EndRecordingBaseline()
```

[Разбор связанной реализации](symbols-0947.md#sym-946900)

Комментарий исходника

```
Stops recording the baseline and moves to the main record.
```

<a id="sym-946471"></a>

## UAutomationPerformaceHelper::BeginRecording

Source/Developer/FunctionalTesting/Classes/FunctionalTest.h, строка 137 · prototype

```
UE_API void UAutomationPerformaceHelper::BeginRecording(FString RecordName,float InGPUBudget,float InRenderThreadBudget,float InGameThreadBudget)
```

[Разбор связанной реализации](symbols-0947.md#sym-946901)

Комментарий исходника

```
Begins recording a new named performance stats record. We start by recording the baseline.
```

<a id="sym-946472"></a>

## UAutomationPerformaceHelper::EndRecording

Source/Developer/FunctionalTesting/Classes/FunctionalTest.h, строка 140 · prototype

```
UE_API void UAutomationPerformaceHelper::EndRecording()
```

[Разбор связанной реализации](symbols-0947.md#sym-946902)

Комментарий исходника

```
Stops recording performance stats.
```

<a id="sym-946473"></a>

## UAutomationPerformaceHelper::WriteLogFile

Source/Developer/FunctionalTesting/Classes/FunctionalTest.h, строка 143 · prototype

```
UE_API void UAutomationPerformaceHelper::WriteLogFile(const FString & CaptureDir,const FString & CaptureExtension)
```

[Разбор связанной реализации](symbols-0947.md#sym-946905)

Комментарий исходника

```
Writes the current set of performance stats records to a csv file in the profiling directory. An additional directory and an extension override can also be used.
```

<a id="sym-946474"></a>

## UAutomationPerformaceHelper::IsRecording

Source/Developer/FunctionalTesting/Classes/FunctionalTest.h, строка 146 · prototype

```
UE_API bool UAutomationPerformaceHelper::IsRecording() const
```

[Разбор связанной реализации](symbols-0947.md#sym-946906)

Комментарий исходника

```
Returns true if this stats tracker is currently recording performance stats.
```

<a id="sym-946475"></a>

## UAutomationPerformaceHelper::OnBeginTests

Source/Developer/FunctionalTesting/Classes/FunctionalTest.h, строка 150 · prototype

```
UE_API void UAutomationPerformaceHelper::OnBeginTests()
```

[Разбор связанной реализации](symbols-0947.md#sym-946907)

Комментарий исходника

```
Does any init work across all tests..
```

<a id="sym-946476"></a>

## UAutomationPerformaceHelper::OnAllTestsComplete

Source/Developer/FunctionalTesting/Classes/FunctionalTest.h, строка 153 · prototype

```
UE_API void UAutomationPerformaceHelper::OnAllTestsComplete()
```

[Разбор связанной реализации](symbols-0947.md#sym-946908)

Комментарий исходника

```
Does any final work needed as all tests are complete.
```

<a id="sym-946477"></a>

## UAutomationPerformaceHelper::GetCurrentRecord

Source/Developer/FunctionalTesting/Classes/FunctionalTest.h, строка 155 · prototype

```
UE_API const FPerfStatsRecord * UAutomationPerformaceHelper::GetCurrentRecord() const
```

[Разбор связанной реализации](symbols-0947.md#sym-946912)

<a id="sym-946478"></a>

## UAutomationPerformaceHelper::GetCurrentRecord

Source/Developer/FunctionalTesting/Classes/FunctionalTest.h, строка 156 · prototype

```
UE_API FPerfStatsRecord * UAutomationPerformaceHelper::GetCurrentRecord()
```

[Разбор связанной реализации](symbols-0947.md#sym-946913)

<a id="sym-946479"></a>

## UAutomationPerformaceHelper::IsCurrentRecordWithinGPUBudget

Source/Developer/FunctionalTesting/Classes/FunctionalTest.h, строка 159 · prototype

```
UE_API bool UAutomationPerformaceHelper::IsCurrentRecordWithinGPUBudget() const
```

[Разбор связанной реализации](symbols-0947.md#sym-946909)

<a id="sym-946480"></a>

## UAutomationPerformaceHelper::IsCurrentRecordWithinGameThreadBudget

Source/Developer/FunctionalTesting/Classes/FunctionalTest.h, строка 161 · prototype

```
UE_API bool UAutomationPerformaceHelper::IsCurrentRecordWithinGameThreadBudget() const
```

[Разбор связанной реализации](symbols-0947.md#sym-946910)

<a id="sym-946481"></a>

## UAutomationPerformaceHelper::IsCurrentRecordWithinRenderThreadBudget

Source/Developer/FunctionalTesting/Classes/FunctionalTest.h, строка 163 · prototype

```
UE_API bool UAutomationPerformaceHelper::IsCurrentRecordWithinRenderThreadBudget() const
```

[Разбор связанной реализации](symbols-0947.md#sym-946911)

<a id="sym-946482"></a>

## UAutomationPerformaceHelper::StartCPUProfiling

Source/Developer/FunctionalTesting/Classes/FunctionalTest.h, строка 170 · prototype

```
UE_API void UAutomationPerformaceHelper::StartCPUProfiling()
```

[Разбор связанной реализации](symbols-0947.md#sym-946914)

Комментарий исходника

```
Communicates with external profiler to being a CPU capture.
```

<a id="sym-946483"></a>

## UAutomationPerformaceHelper::StopCPUProfiling

Source/Developer/FunctionalTesting/Classes/FunctionalTest.h, строка 173 · prototype

```
UE_API void UAutomationPerformaceHelper::StopCPUProfiling()
```

[Разбор связанной реализации](symbols-0947.md#sym-946915)

Комментарий исходника

```
Communicates with external profiler to end a CPU capture.
```

<a id="sym-946484"></a>

## UAutomationPerformaceHelper::TriggerGPUTraceIfRecordFallsBelowBudget

Source/Developer/FunctionalTesting/Classes/FunctionalTest.h, строка 176 · prototype

```
UE_API void UAutomationPerformaceHelper::TriggerGPUTraceIfRecordFallsBelowBudget()
```

[Разбор связанной реализации](symbols-0947.md#sym-946916)

Комментарий исходника

```
Will trigger a GPU trace next time the current test falls below GPU budget.
```

<a id="sym-946485"></a>

## UAutomationPerformaceHelper::BeginStatsFile

Source/Developer/FunctionalTesting/Classes/FunctionalTest.h, строка 179 · prototype

```
UE_API void UAutomationPerformaceHelper::BeginStatsFile(const FString & RecordName)
```

[Разбор связанной реализации](symbols-0947.md#sym-946917)

Комментарий исходника

```
Begins recording stats to a file.
```

<a id="sym-946486"></a>

## UAutomationPerformaceHelper::EndStatsFile

Source/Developer/FunctionalTesting/Classes/FunctionalTest.h, строка 182 · prototype

```
UE_API void UAutomationPerformaceHelper::EndStatsFile()
```

[Разбор связанной реализации](symbols-0947.md#sym-946918)

Комментарий исходника

```
Ends recording stats to a file.
```

<a id="sym-946487"></a>

## LexToString

Source/Developer/FunctionalTesting/Classes/FunctionalTest.h, строка 211 · prototype

```
FString LexToString(const EFunctionalTestResult TestResult)
```

[Разбор связанной реализации](symbols-0947.md#sym-946805)

Комментарий исходника

```
Return a readable string of the provided EFunctionalTestResult enum
```

<a id="sym-946488"></a>

## MapPackageToAutomationPath

Source/Developer/FunctionalTesting/Classes/FunctionalTest.h, строка 214 · prototype

```
FString MapPackageToAutomationPath(const FString & MapPackageName)
```

[Разбор связанной реализации](symbols-0947.md#sym-946806)

Комментарий исходника

```
Return a dot-separated path prefix string representing the map that contains a test
```

<a id="sym-946489"></a>

## MapPackageToAutomationPath

Source/Developer/FunctionalTesting/Classes/FunctionalTest.h, строка 220 · prototype

```
FString MapPackageToAutomationPath(const FAssetData & MapAsset)
```

[Разбор связанной реализации](symbols-0947.md#sym-946807)

Комментарий исходника

```
Return a dot-separated path prefix string representing the map that contains a test.
If the map defines a "TestPathOverride" AR tag, it'll take its value instead of building the default prefix.
```

<a id="sym-946490"></a>

## FFunctionalTestInfo::FFunctionalTestInfo

Source/Developer/FunctionalTesting/Classes/FunctionalTest.h, строка 225 · function

```
FFunctionalTestInfo::FFunctionalTestInfo(FString BeautifiedName,FString TestCommand,FString TestTags)
```

AST · строки 225–226

```
226 Инициализирует — : BeautifiedName(BeautifiedName), TestCommand(TestCommand), TestTags(TestTags)
226 Пустое тело функции.
```

<a id="sym-946491"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE

Source/Developer/FunctionalTesting/Classes/FunctionalTest.h, строка 245 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE(FFunctionalTestEventSignature)
```

Явное объявление · строки 245–245

```
Объявляет многоадресный делегат. Аргументы объявления — (FFunctionalTestEventSignature). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-946492"></a>

## DECLARE_DELEGATE_OneParam

Source/Developer/FunctionalTesting/Classes/FunctionalTest.h, строка 246 · prototype

```
DECLARE_DELEGATE_OneParam(FFunctionalTestDoneSignature,class AFunctionalTest *)
```

Явное объявление · строки 246–246

```
Объявляет одноадресный делегат. Аргументы объявления — (FFunctionalTestDoneSignature,class AFunctionalTest *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-946493"></a>

## AFunctionalTest::AFunctionalTest

Source/Developer/FunctionalTesting/Classes/FunctionalTest.h, строка 254 · prototype

```
UE_API AFunctionalTest::AFunctionalTest(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-0947.md#sym-946808)

<a id="sym-946494"></a>

## AFunctionalTest::EditTags

Source/Developer/FunctionalTesting/Classes/FunctionalTest.h, строка 286 · prototype

```
UE_API void AFunctionalTest::EditTags()
```

[Разбор связанной реализации](symbols-0947.md#sym-946810)

Комментарий исходника

```
Edit tags button that will open the Automation tab in the Session Frontend window then show the tag editor for this test.
```

<a id="sym-946495"></a>

## AFunctionalTest::GetBeautifiedName

Source/Developer/FunctionalTesting/Classes/FunctionalTest.h, строка 290 · prototype

```
FString AFunctionalTest::GetBeautifiedName()
```

[Разбор связанной реализации](symbols-0947.md#sym-946836)

Комментарий исходника

```
Return functional test beautified name
```

<a id="sym-946496"></a>

## AFunctionalTest::AssertTrue

Source/Developer/FunctionalTesting/Classes/FunctionalTest.h, строка 415 · prototype

```
UE_API bool AFunctionalTest::AssertTrue(bool Condition,const FString & Message,const UObject * ContextObject=nullptr)
```

[Разбор связанной реализации](symbols-0947.md#sym-946841)

Комментарий исходника

```
Assert that a boolean value is true.
@param Message	The message to display if the assert fails ("Assertion Failed: 'Message' for context ''")
```

<a id="sym-946497"></a>

## AFunctionalTest::AssertFalse

Source/Developer/FunctionalTesting/Classes/FunctionalTest.h, строка 422 · prototype

```
UE_API bool AFunctionalTest::AssertFalse(bool Condition,const FString & Message,const UObject * ContextObject=nullptr)
```

[Разбор связанной реализации](symbols-0947.md#sym-946842)

Комментарий исходника

```
Assert that a boolean value is false.
@param Message	The message to display if the assert fails ("Assertion Failed: 'Message' for context ''")
```

<a id="sym-946498"></a>

## AFunctionalTest::AssertIsValid

Source/Developer/FunctionalTesting/Classes/FunctionalTest.h, строка 429 · prototype

```
UE_API bool AFunctionalTest::AssertIsValid(UObject * Object,const FString & Message,const UObject * ContextObject=nullptr)
```

[Разбор связанной реализации](symbols-0947.md#sym-946843)

Комментарий исходника

```
Assert that a UObject is valid
@param Message	The message to display if the object is invalid ("Invalid object: 'Message' for context ''")
```

<a id="sym-946499"></a>

## AFunctionalTest::AssertValue_Int

Source/Developer/FunctionalTesting/Classes/FunctionalTest.h, строка 436 · prototype

```
UE_API bool AFunctionalTest::AssertValue_Int(int32 Actual,EComparisonMethod ShouldBe,int32 Expected,const FString & What,const UObject * ContextObject=nullptr)
```

[Разбор связанной реализации](symbols-0947.md#sym-946844)

Комментарий исходника

```
Assert on a relationship between two integers.
@param What	A name to use in the message if the assert fails (What: expected {Actual} to be <ShouldBe> {Expected} for context '')
```

<a id="sym-946500"></a>

## AFunctionalTest::AssertValue_Float

Source/Developer/FunctionalTesting/Classes/FunctionalTest.h, строка 443 · prototype

```
UE_API bool AFunctionalTest::AssertValue_Float(float Actual,EComparisonMethod ShouldBe,float Expected,const FString & What,const UObject * ContextObject=nullptr)
```

[Разбор связанной реализации](symbols-0947.md#sym-946845)

Комментарий исходника

```
Assert on a relationship between two floats.
@param What	A name to use in the message if the assert fails (What: expected {Actual} to be <ShouldBe> {Expected} for context '')
```

<a id="sym-946501"></a>

## AFunctionalTest::AssertValue_Double

Source/Developer/FunctionalTesting/Classes/FunctionalTest.h, строка 450 · prototype

```
UE_API bool AFunctionalTest::AssertValue_Double(double Actual,EComparisonMethod ShouldBe,double Expected,const FString & What,const UObject * ContextObject=nullptr)
```

[Разбор связанной реализации](symbols-0947.md#sym-946846)

Комментарий исходника

```
Assert on a relationship between two doubles.
@param What	A name to use in the message if the assert fails (What: expected {Actual} to be <ShouldBe> {Expected} for context '')
```

<a id="sym-946502"></a>

## AFunctionalTest::AssertValue_DateTime

Source/Developer/FunctionalTesting/Classes/FunctionalTest.h, строка 457 · prototype

```
UE_API bool AFunctionalTest::AssertValue_DateTime(FDateTime Actual,EComparisonMethod ShouldBe,FDateTime Expected,const FString & What,const UObject * ContextObject=nullptr)
```

[Разбор связанной реализации](symbols-0947.md#sym-946847)

Комментарий исходника

```
Assert on a relationship between two DateTimes.
@param What	A name to use in the message if the assert fails (What: expected {Actual} to be <ShouldBe> {Expected} for context '')
```

<a id="sym-946503"></a>

## AFunctionalTest::AssertEqual_Transform

Source/Developer/FunctionalTesting/Classes/FunctionalTest.h, строка 464 · prototype

```
UE_API bool AFunctionalTest::AssertEqual_Transform(const FTransform & Actual,const FTransform & Expected,const FString & What,float Tolerance=1.e-4f,const UObject * ContextObject=nullptr)
```

[Разбор связанной реализации](symbols-0947.md#sym-946854)

Комментарий исходника

```
Assert that two transforms are (components memberwise - translation, rotation, scale) equal within a small tolerance.
@param What	A name to use in the message if the assert fails ("Expected 'What' to be {Expected} but it was {Actual} for context ''")
```

<a id="sym-946504"></a>

## AFunctionalTest::AssertEqual_Float

Source/Developer/FunctionalTesting/Classes/FunctionalTest.h, строка 471 · prototype

```
UE_API bool AFunctionalTest::AssertEqual_Float(float Actual,float Expected,const FString & What,float Tolerance=1.e-4f,const UObject * ContextObject=nullptr)
```

[Разбор связанной реализации](symbols-0947.md#sym-946848)

Комментарий исходника

```
Assert that two floats are equal within tolerance between two floats.
@param What	A name to use in the message if the assert fails (What: expected {Actual} to be Equal To {Expected} within Tolerance for context '')
```

<a id="sym-946505"></a>

## AFunctionalTest::AssertEqual_Double

Source/Developer/FunctionalTesting/Classes/FunctionalTest.h, строка 478 · prototype

```
UE_API bool AFunctionalTest::AssertEqual_Double(double Actual,double Expected,const FString & What,double Tolerance=1.e-4,const UObject * ContextObject=nullptr)
```

[Разбор связанной реализации](symbols-0947.md#sym-946849)

Комментарий исходника

```
Assert that two double are equal within tolerance between two doubles.
@param What	A name to use in the message if the assert fails (What: expected {Actual} to be Equal To {Expected} within Tolerance for context '')
```

<a id="sym-946506"></a>

## AFunctionalTest::AssertEqual_Bool

Source/Developer/FunctionalTesting/Classes/FunctionalTest.h, строка 485 · prototype

```
UE_API bool AFunctionalTest::AssertEqual_Bool(bool Actual,bool Expected,const FString & What,const UObject * ContextObject=nullptr)
```

[Разбор связанной реализации](symbols-0947.md#sym-946850)

Комментарий исходника

```
Assert that two bools are equal
@param What	A name to use in the message if the assert fails (What: expected {Actual} to be Equal To {Expected} for context '')
```

<a id="sym-946507"></a>

## AFunctionalTest::AssertEqual_Int

Source/Developer/FunctionalTesting/Classes/FunctionalTest.h, строка 492 · prototype

```
UE_API bool AFunctionalTest::AssertEqual_Int(int Actual,int Expected,const FString & What,const UObject * ContextObject=nullptr)
```

Комментарий исходника

```
Assert that two ints are equal
@param What	A name to use in the message if the assert fails (What: expected {Actual} to be Equal To {Expected} for context '')
```

<a id="sym-946508"></a>

## AFunctionalTest::AssertEqual_Name

Source/Developer/FunctionalTesting/Classes/FunctionalTest.h, строка 499 · prototype

```
UE_API bool AFunctionalTest::AssertEqual_Name(FName Actual,FName Expected,const FString & What,const UObject * ContextObject=nullptr)
```

[Разбор связанной реализации](symbols-0947.md#sym-946852)

Комментарий исходника

```
Assert that two FNames are equal
@param What	A name to use in the message if the assert fails (What: expected {Actual} to be Equal To {Expected} for context '')
```

<a id="sym-946509"></a>

## AFunctionalTest::AssertEqual_Object

Source/Developer/FunctionalTesting/Classes/FunctionalTest.h, строка 506 · prototype

```
UE_API bool AFunctionalTest::AssertEqual_Object(UObject * Actual,UObject * Expected,const FString & What,const UObject * ContextObject=nullptr)
```

[Разбор связанной реализации](symbols-0947.md#sym-946853)

Комментарий исходника

```
Assert that two Objects are equal
@param What	A name to use in the message if the assert fails (What: expected {Actual} to be Equal To {Expected} for context '')
```

<a id="sym-946510"></a>

## AFunctionalTest::AssertNotEqual_Transform

Source/Developer/FunctionalTesting/Classes/FunctionalTest.h, строка 513 · prototype

```
UE_API bool AFunctionalTest::AssertNotEqual_Transform(const FTransform & Actual,const FTransform & NotExpected,const FString & What,const UObject * ContextObject=nullptr)
```

[Разбор связанной реализации](symbols-0947.md#sym-946855)

Комментарий исходника

```
Assert that two transforms are (components memberwise - translation, rotation, scale) not equal within a small tolerance.
@param What	A name to use in the message if the assert fails ("Expected 'What' not to be {Expected} but it was {Actual} for context ''")
```

<a id="sym-946511"></a>

## AFunctionalTest::AssertEqual_Rotator

Source/Developer/FunctionalTesting/Classes/FunctionalTest.h, строка 520 · prototype

```
UE_API bool AFunctionalTest::AssertEqual_Rotator(FRotator Actual,FRotator Expected,const FString & What,float Tolerance=1.e-4f,const UObject * ContextObject=nullptr)
```

[Разбор связанной реализации](symbols-0947.md#sym-946856)

Комментарий исходника

```
Assert that the component angles of two rotators are all equal within a small tolerance.
@param What	A name to use in the message if the assert fails ("Expected 'What' to be {Expected} but it was {Actual} for context ''")
```

<a id="sym-946512"></a>

## AFunctionalTest::AssertEqual_RotatorOrientation

Source/Developer/FunctionalTesting/Classes/FunctionalTest.h, строка 527 · prototype

```
UE_API bool AFunctionalTest::AssertEqual_RotatorOrientation(FRotator Actual,FRotator Expected,const FString & What,float Tolerance=1.e-4f,const UObject * ContextObject=nullptr)
```

[Разбор связанной реализации](symbols-0947.md#sym-946857)

Комментарий исходника

```
Assert that the orientation of two rotators is the same within a small tolerance. Robust to quaternion singularities where angles can differ despite having an identical orientation. 
@param What	A name to use in the message if the assert fails ("Expected 'What' to be {Expected} but it was {Actual} for context ''")
```

<a id="sym-946513"></a>

## AFunctionalTest::AssertNotEqual_Rotator

Source/Developer/FunctionalTesting/Classes/FunctionalTest.h, строка 534 · prototype

```
UE_API bool AFunctionalTest::AssertNotEqual_Rotator(FRotator Actual,FRotator NotExpected,const FString & What,const UObject * ContextObject=nullptr)
```

[Разбор связанной реализации](symbols-0947.md#sym-946858)

Комментарий исходника

```
Assert that the component angles of two rotators are all not equal within a small tolerance.
@param What	A name to use in the message if the assert fails ("Expected 'What' not to be {Expected} but it was {Actual} for context ''")
```

<a id="sym-946514"></a>

## AFunctionalTest::AssertEqual_Vector

Source/Developer/FunctionalTesting/Classes/FunctionalTest.h, строка 541 · prototype

```
UE_API bool AFunctionalTest::AssertEqual_Vector(FVector Actual,FVector Expected,const FString & What,float Tolerance=1.e-4f,const UObject * ContextObject=nullptr)
```

[Разбор связанной реализации](symbols-0947.md#sym-946859)

Комментарий исходника

```
Assert that two vectors are (memberwise) equal within a small tolerance.
@param What	A name to use in the message if the assert fails ("Expected 'What' to be {Expected} but it was {Actual} for context ''")
```

<a id="sym-946515"></a>

## AFunctionalTest::AssertNotEqual_Vector

Source/Developer/FunctionalTesting/Classes/FunctionalTest.h, строка 548 · prototype

```
UE_API bool AFunctionalTest::AssertNotEqual_Vector(FVector Actual,FVector NotExpected,const FString & What,const UObject * ContextObject=nullptr)
```

[Разбор связанной реализации](symbols-0947.md#sym-946860)

Комментарий исходника

```
Assert that two vectors are (memberwise) not equal within a small tolerance.
@param What	A name to use in the message if the assert fails ("Expected 'What' not to be {Expected} but it was {Actual} for context ''")
```

<a id="sym-946516"></a>

## AFunctionalTest::AssertEqual_Vector2D

Source/Developer/FunctionalTesting/Classes/FunctionalTest.h, строка 555 · prototype

```
UE_API bool AFunctionalTest::AssertEqual_Vector2D(FVector2D Actual,FVector2D Expected,const FString & What,float Tolerance=1.e-4f,const UObject * ContextObject=nullptr)
```

[Разбор связанной реализации](symbols-0947.md#sym-946861)

Комментарий исходника

```
Assert that two two-component vectors are (memberwise) equal within a small tolerance.
@param What	A name to use in the message if the assert fails ("Expected 'What' to be {Expected} but it was {Actual} for context ''")
```

<a id="sym-946517"></a>

## AFunctionalTest::AssertNotEqual_Vector2D

Source/Developer/FunctionalTesting/Classes/FunctionalTest.h, строка 562 · prototype

```
UE_API bool AFunctionalTest::AssertNotEqual_Vector2D(FVector2D Actual,FVector2D NotExpected,const FString & What,const UObject * ContextObject=nullptr)
```

[Разбор связанной реализации](symbols-0947.md#sym-946862)

Комментарий исходника

```
Assert that two two-component vectors are (memberwise) not equal within a small tolerance.
@param What	A name to use in the message if the assert fails ("Expected 'What' not to be {Expected} but it was {Actual} for context ''")
```

<a id="sym-946518"></a>

## AFunctionalTest::AssertEqual_Box2D

Source/Developer/FunctionalTesting/Classes/FunctionalTest.h, строка 569 · prototype

```
UE_API bool AFunctionalTest::AssertEqual_Box2D(FBox2D Actual,FBox2D Expected,const FString & What,float Tolerance=1.e-4f,const UObject * ContextObject=nullptr)
```

[Разбор связанной реализации](symbols-0947.md#sym-946863)

Комментарий исходника

```
Assert that two two-component boxes are (memberwise) equal within a small tolerance.
@param What	A name to use in the message if the assert fails ("Expected 'What' to be {Expected} but it was {Actual} for context ''")
```

<a id="sym-946519"></a>

## AFunctionalTest::AssertNotEqual_Box2D

Source/Developer/FunctionalTesting/Classes/FunctionalTest.h, строка 576 · prototype

```
UE_API bool AFunctionalTest::AssertNotEqual_Box2D(FBox2D Actual,FBox2D NotExpected,const FString & What,const UObject * ContextObject=nullptr)
```

[Разбор связанной реализации](symbols-0947.md#sym-946864)

Комментарий исходника

```
Assert that two two-component boxes are (memberwise) not equal within a small tolerance.
@param What	A name to use in the message if the assert fails ("Expected 'What' not to be {Expected} but it was {Actual} for context ''")
```

<a id="sym-946520"></a>

## AFunctionalTest::AssertEqual_Vector4

Source/Developer/FunctionalTesting/Classes/FunctionalTest.h, строка 583 · prototype

```
UE_API bool AFunctionalTest::AssertEqual_Vector4(FVector4 Actual,FVector4 Expected,const FString & What,float Tolerance=1.e-4f,const UObject * ContextObject=nullptr)
```

[Разбор связанной реализации](symbols-0947.md#sym-946865)

Комментарий исходника

```
Assert that two four-component vectors are (memberwise) equal within a small tolerance.
@param What	A name to use in the message if the assert fails ("Expected 'What' to be {Expected} but it was {Actual} for context ''")
```

<a id="sym-946521"></a>

## AFunctionalTest::AssertNotEqual_Vector4

Source/Developer/FunctionalTesting/Classes/FunctionalTest.h, строка 590 · prototype

```
UE_API bool AFunctionalTest::AssertNotEqual_Vector4(FVector4 Actual,FVector4 NotExpected,const FString & What,const UObject * ContextObject=nullptr)
```

[Разбор связанной реализации](symbols-0947.md#sym-946866)

Комментарий исходника

```
Assert that two four-component vectors are (memberwise) not equal within a small tolerance.
@param What	A name to use in the message if the assert fails ("Expected 'What' not to be {Expected} but it was {Actual} for context ''")
```

<a id="sym-946522"></a>

## AFunctionalTest::AssertEqual_Plane

Source/Developer/FunctionalTesting/Classes/FunctionalTest.h, строка 597 · prototype

```
UE_API bool AFunctionalTest::AssertEqual_Plane(FPlane Actual,FPlane Expected,const FString & What,float Tolerance=1.e-4f,const UObject * ContextObject=nullptr)
```

[Разбор связанной реализации](symbols-0947.md#sym-946867)

Комментарий исходника

```
Assert that two planes are (memberwise) equal within a small tolerance.
@param What	A name to use in the message if the assert fails ("Expected 'What' to be {Expected} but it was {Actual} for context ''")
```

<a id="sym-946523"></a>

## AFunctionalTest::AssertNotEqual_Plane

Source/Developer/FunctionalTesting/Classes/FunctionalTest.h, строка 604 · prototype

```
UE_API bool AFunctionalTest::AssertNotEqual_Plane(FPlane Actual,FPlane NotExpected,const FString & What,const UObject * ContextObject=nullptr)
```

[Разбор связанной реализации](symbols-0947.md#sym-946868)

Комментарий исходника

```
Assert that two planes are (memberwise) not equal within a small tolerance.
@param What	A name to use in the message if the assert fails ("Expected 'What' not to be {Expected} but it was {Actual} for context ''")
```

<a id="sym-946524"></a>

## AFunctionalTest::AssertEqual_Quat

Source/Developer/FunctionalTesting/Classes/FunctionalTest.h, строка 611 · prototype

```
UE_API bool AFunctionalTest::AssertEqual_Quat(FQuat Actual,FQuat Expected,const FString & What,float Tolerance=1.e-4f,const UObject * ContextObject=nullptr)
```

[Разбор связанной реализации](symbols-0947.md#sym-946869)

Комментарий исходника

```
Assert that two quats are (memberwise) equal within a small tolerance.
@param What	A name to use in the message if the assert fails ("Expected 'What' to be {Expected} but it was {Actual} for context ''")
```

<a id="sym-946525"></a>

## AFunctionalTest::AssertNotEqual_Quat

Source/Developer/FunctionalTesting/Classes/FunctionalTest.h, строка 618 · prototype

```
UE_API bool AFunctionalTest::AssertNotEqual_Quat(FQuat Actual,FQuat NotExpected,const FString & What,const UObject * ContextObject=nullptr)
```

[Разбор связанной реализации](symbols-0947.md#sym-946870)

Комментарий исходника

```
Assert that two quats are (memberwise) not equal within a small tolerance.
@param What	A name to use in the message if the assert fails ("Expected 'What' not to be {Expected} but it was {Actual} for context ''")
```

<a id="sym-946526"></a>

## AFunctionalTest::AssertEqual_Matrix

Source/Developer/FunctionalTesting/Classes/FunctionalTest.h, строка 625 · prototype

```
UE_API bool AFunctionalTest::AssertEqual_Matrix(FMatrix Actual,FMatrix Expected,const FString & What,float Tolerance=1.e-4f,const UObject * ContextObject=nullptr)
```

[Разбор связанной реализации](symbols-0947.md#sym-946871)

Комментарий исходника

```
Assert that two 4x4 matrices are (memberwise) equal within a small tolerance.
@param What	A name to use in the message if the assert fails ("Expected 'What' to be {Expected} but it was {Actual} for context ''")
```

<a id="sym-946527"></a>

## AFunctionalTest::AssertNotEqual_Matrix

Source/Developer/FunctionalTesting/Classes/FunctionalTest.h, строка 632 · prototype

```
UE_API bool AFunctionalTest::AssertNotEqual_Matrix(FMatrix Actual,FMatrix NotExpected,const FString & What,const UObject * ContextObject=nullptr)
```

[Разбор связанной реализации](symbols-0947.md#sym-946872)

Комментарий исходника

```
Assert that two 4x4 matrices are (memberwise) not equal within a small tolerance.
@param What	A name to use in the message if the assert fails ("Expected 'What' not to be {Expected} but it was {Actual} for context ''")
```

<a id="sym-946528"></a>

## AFunctionalTest::AssertEqual_String

Source/Developer/FunctionalTesting/Classes/FunctionalTest.h, строка 639 · prototype

```
UE_API bool AFunctionalTest::AssertEqual_String(FString Actual,FString Expected,const FString & What,const UObject * ContextObject=nullptr)
```

[Разбор связанной реализации](symbols-0947.md#sym-946873)

Комментарий исходника

```
Assert that two Strings are equal.
@param What	A name to use in the message if the assert fails ("Expected 'What' to be {Expected} but it was {Actual} for context ''")
```

<a id="sym-946529"></a>

## AFunctionalTest::AssertNotEqual_String

Source/Developer/FunctionalTesting/Classes/FunctionalTest.h, строка 646 · prototype

```
UE_API bool AFunctionalTest::AssertNotEqual_String(FString Actual,FString NotExpected,const FString & What,const UObject * ContextObject=nullptr)
```

[Разбор связанной реализации](symbols-0947.md#sym-946874)

Комментарий исходника

```
Assert that two Strings are not equal.
@param What	A name to use in the message if the assert fails ("Expected 'What' not to be {Expected} but it was {Actual} for context ''")
```

<a id="sym-946530"></a>

## AFunctionalTest::AssertEqual_TraceQueryResults

Source/Developer/FunctionalTesting/Classes/FunctionalTest.h, строка 653 · prototype

```
UE_API bool AFunctionalTest::AssertEqual_TraceQueryResults(const UTraceQueryTestResults * Actual,const UTraceQueryTestResults * Expected,const FString & What,const UObject * ContextObject=nullptr)
```

[Разбор связанной реализации](symbols-0947.md#sym-946875)

Комментарий исходника

```
Assert that two TraceQueryResults are equal.
@param What	A name to use in the message if the assert fails ("Expected 'What' not to be {Expected} but it was {Actual} for context ''")
```

<a id="sym-946531"></a>

## AFunctionalTest::AddWarning

Source/Developer/FunctionalTesting/Classes/FunctionalTest.h, строка 656 · prototype

```
UE_API void AFunctionalTest::AddWarning(const FString & Message)
```

[Разбор связанной реализации](symbols-0947.md#sym-946876)

<a id="sym-946532"></a>

## AFunctionalTest::AddError

Source/Developer/FunctionalTesting/Classes/FunctionalTest.h, строка 659 · prototype

```
UE_API void AFunctionalTest::AddError(const FString & Message)
```

[Разбор связанной реализации](symbols-0947.md#sym-946877)

<a id="sym-946533"></a>

## AFunctionalTest::AddInfo

Source/Developer/FunctionalTesting/Classes/FunctionalTest.h, строка 662 · prototype

```
UE_API void AFunctionalTest::AddInfo(const FString & Message)
```

[Разбор связанной реализации](symbols-0947.md#sym-946878)

<a id="sym-946534"></a>

## AFunctionalTest::LogStep

Source/Developer/FunctionalTesting/Classes/FunctionalTest.h, строка 666 · prototype

```
UE_API void AFunctionalTest::LogStep(ELogVerbosity::Type Verbosity,const FString & Message)
```

[Разбор связанной реализации](symbols-0947.md#sym-946879)

Комментарий исходника

```
TODO: break this out into a library
```

<a id="sym-946535"></a>

## AFunctionalTest::RunTest

Source/Developer/FunctionalTesting/Classes/FunctionalTest.h, строка 669 · prototype

```
UE_API bool AFunctionalTest::RunTest(const TArray<FString> & Params=TArray<FString> ())
```

[Разбор связанной реализации](symbols-0947.md#sym-946812)

<a id="sym-946536"></a>

## AFunctionalTest::GetCurrentStepName

Source/Developer/FunctionalTesting/Classes/FunctionalTest.h, строка 672 · prototype

```
UE_API FString AFunctionalTest::GetCurrentStepName() const
```

[Разбор связанной реализации](symbols-0947.md#sym-946880)

<a id="sym-946537"></a>

## AFunctionalTest::StartStep

Source/Developer/FunctionalTesting/Classes/FunctionalTest.h, строка 673 · prototype

```
UE_API void AFunctionalTest::StartStep(const FString & StepName)
```

[Разбор связанной реализации](symbols-0947.md#sym-946881)

<a id="sym-946538"></a>

## AFunctionalTest::FinishStep

Source/Developer/FunctionalTesting/Classes/FunctionalTest.h, строка 674 · prototype

```
UE_API void AFunctionalTest::FinishStep()
```

[Разбор связанной реализации](symbols-0947.md#sym-946882)

<a id="sym-946539"></a>

## AFunctionalTest::IsInStep

Source/Developer/FunctionalTesting/Classes/FunctionalTest.h, строка 675 · prototype

```
UE_API bool AFunctionalTest::IsInStep() const
```

[Разбор связанной реализации](symbols-0947.md#sym-946883)

<a id="sym-946540"></a>

## AFunctionalTest::FinishTest

Source/Developer/FunctionalTesting/Classes/FunctionalTest.h, строка 678 · prototype

```
UE_API void AFunctionalTest::FinishTest(EFunctionalTestResult TestResult,const FString & Message)
```

[Разбор связанной реализации](symbols-0947.md#sym-946818)

<a id="sym-946541"></a>

## AFunctionalTest::LogMessage

Source/Developer/FunctionalTesting/Classes/FunctionalTest.h, строка 681 · prototype

```
UE_API void AFunctionalTest::LogMessage(const FString & Message)
```

[Разбор связанной реализации](symbols-0947.md#sym-946824)

<a id="sym-946542"></a>

## AFunctionalTest::SetTimeLimit

Source/Developer/FunctionalTesting/Classes/FunctionalTest.h, строка 684 · prototype

```
UE_API void AFunctionalTest::SetTimeLimit(float NewTimeLimit,EFunctionalTestResult ResultWhenTimeRunsOut)
```

[Разбор связанной реализации](symbols-0947.md#sym-946825)

<a id="sym-946543"></a>

## AFunctionalTest::DebugGatherRelevantActors

Source/Developer/FunctionalTesting/Classes/FunctionalTest.h, строка 690 · prototype

```
UE_API TArray<AActor * > AFunctionalTest::DebugGatherRelevantActors() const
```

Явное объявление · строки 690–690

```
690 Объявляет событие AFunctionalTest::DebugGatherRelevantActors для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-946544"></a>

## AFunctionalTest::GatherRelevantActors

Source/Developer/FunctionalTesting/Classes/FunctionalTest.h, строка 692 · prototype

```
UE_API void AFunctionalTest::GatherRelevantActors(TArray<AActor * > & OutActors) const
```

[Разбор связанной реализации](symbols-0947.md#sym-946826)

<a id="sym-946545"></a>

## AFunctionalTest::OnWantsReRunCheck

Source/Developer/FunctionalTesting/Classes/FunctionalTest.h, строка 696 · prototype

```
UE_API bool AFunctionalTest::OnWantsReRunCheck() const
```

Явное объявление · строки 696–696

```
696 Объявляет событие AFunctionalTest::OnWantsReRunCheck для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-946546"></a>

## AFunctionalTest::WantsToRunAgain

Source/Developer/FunctionalTesting/Classes/FunctionalTest.h, строка 698 · function

```
bool AFunctionalTest::WantsToRunAgain() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 698–698

```
698 Возвращает false
```

<a id="sym-946547"></a>

## AFunctionalTest::AddRerun

Source/Developer/FunctionalTesting/Classes/FunctionalTest.h, строка 702 · prototype

```
UE_API void AFunctionalTest::AddRerun(FName Reason)
```

[Разбор связанной реализации](symbols-0947.md#sym-946827)

Комментарий исходника

```
Causes the test to be rerun for a specific named reason.
```

<a id="sym-946548"></a>

## AFunctionalTest::GetCurrentRerunReason

Source/Developer/FunctionalTesting/Classes/FunctionalTest.h, строка 706 · prototype

```
UE_API FName AFunctionalTest::GetCurrentRerunReason() const
```

[Разбор связанной реализации](symbols-0947.md#sym-946828)

Комментарий исходника

```
Returns the current re-run reason if we're in a named re-run.
```

<a id="sym-946549"></a>

## AFunctionalTest::SetConsoleVariable

Source/Developer/FunctionalTesting/Classes/FunctionalTest.h, строка 710 · prototype

```
UE_API void AFunctionalTest::SetConsoleVariable(const FString & Name,const FString & InValue)
```

[Разбор связанной реализации](symbols-0947.md#sym-946829)

Комментарий исходника

```
Sets the CVar from the given input. Variable gets reset after the test.
```

<a id="sym-946550"></a>

## AFunctionalTest::SetConsoleVariableFromInteger

Source/Developer/FunctionalTesting/Classes/FunctionalTest.h, строка 714 · prototype

```
UE_API void AFunctionalTest::SetConsoleVariableFromInteger(const FString & Name,const int32 InValue)
```

[Разбор связанной реализации](symbols-0947.md#sym-946830)

Комментарий исходника

```
Sets the CVar from the given input. Variable gets reset after the test.
```

<a id="sym-946551"></a>

## AFunctionalTest::SetConsoleVariableFromFloat

Source/Developer/FunctionalTesting/Classes/FunctionalTest.h, строка 718 · prototype

```
UE_API void AFunctionalTest::SetConsoleVariableFromFloat(const FString & Name,const float InValue)
```

[Разбор связанной реализации](symbols-0947.md#sym-946831)

Комментарий исходника

```
Sets the CVar from the given input. Variable gets reset after the test.
```

<a id="sym-946552"></a>

## AFunctionalTest::SetConsoleVariableFromBoolean

Source/Developer/FunctionalTesting/Classes/FunctionalTest.h, строка 722 · prototype

```
UE_API void AFunctionalTest::SetConsoleVariableFromBoolean(const FString & Name,const bool InValue)
```

[Разбор связанной реализации](symbols-0947.md#sym-946832)

Комментарий исходника

```
Sets the CVar from the given input. Variable gets reset after the test.
```

<a id="sym-946553"></a>

## AFunctionalTest::OnAdditionalTestFinishedMessageRequest

Source/Developer/FunctionalTesting/Classes/FunctionalTest.h, строка 725 · prototype

```
UE_API FString AFunctionalTest::OnAdditionalTestFinishedMessageRequest(EFunctionalTestResult TestResult) const
```

Явное объявление · строки 725–725

```
725 Объявляет событие AFunctionalTest::OnAdditionalTestFinishedMessageRequest для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-946554"></a>

## AFunctionalTest::GetAdditionalTestFinishedMessage

Source/Developer/FunctionalTesting/Classes/FunctionalTest.h, строка 727 · function

```
FString AFunctionalTest::GetAdditionalTestFinishedMessage(EFunctionalTestResult TestResult) const
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 727–727

```
727 Возвращает FString()
```

<a id="sym-946555"></a>

## AFunctionalTest::RegisterAutoDestroyActor

Source/Developer/FunctionalTesting/Classes/FunctionalTest.h, строка 734 · prototype

```
UE_API void AFunctionalTest::RegisterAutoDestroyActor(AActor * ActorToAutoDestroy)
```

[Разбор связанной реализации](symbols-0947.md#sym-946833)

Комментарий исходника

```
Actors registered this way will be automatically destroyed (by limiting their lifespan)
on test finish
```

<a id="sym-946556"></a>

## AFunctionalTest::CleanUp

Source/Developer/FunctionalTesting/Classes/FunctionalTest.h, строка 739 · prototype

```
UE_API void AFunctionalTest::CleanUp()
```

[Разбор связанной реализации](symbols-0947.md#sym-946820)

Комментарий исходника

```
Called to clean up when tests is removed from the list of active tests after finishing execution. 
Note that FinishTest gets called after every "cycle" of a test (where further cycles are enabled by  
WantsToRunAgain calls). CleanUp gets called when all cycles are done.
```

<a id="sym-946557"></a>

## AFunctionalTest::GetReproString

Source/Developer/FunctionalTesting/Classes/FunctionalTest.h, строка 741 · function

```
FString AFunctionalTest::GetReproString() const
```

AST · строки 741–741

```
741 Возвращает GetFName().ToString()
```

<a id="sym-946558"></a>

## AFunctionalTest::PostLoad

Source/Developer/FunctionalTesting/Classes/FunctionalTest.h, строка 744 · prototype

```
UE_API void AFunctionalTest::PostLoad()
```

[Разбор связанной реализации](symbols-0947.md#sym-946834)

<a id="sym-946559"></a>

## AFunctionalTest::PostEditChangeProperty

Source/Developer/FunctionalTesting/Classes/FunctionalTest.h, строка 745 · prototype

```
UE_API void AFunctionalTest::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0947.md#sym-946835)

<a id="sym-946560"></a>

## AFunctionalTest::GetAssetRegistryTags

Source/Developer/FunctionalTesting/Classes/FunctionalTest.h, строка 746 · prototype

```
UE_API void AFunctionalTest::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

[Разбор связанной реализации](symbols-0947.md#sym-946837)

<a id="sym-946561"></a>

## AFunctionalTest::OnSelectObject

Source/Developer/FunctionalTesting/Classes/FunctionalTest.h, строка 748 · prototype

```
UE_API void AFunctionalTest::OnSelectObject(UObject * NewSelection)
```

[Разбор связанной реализации](symbols-0947.md#sym-946838)

<a id="sym-946562"></a>

## AFunctionalTest::OnConstruction

Source/Developer/FunctionalTesting/Classes/FunctionalTest.h, строка 752 · prototype

```
UE_API void AFunctionalTest::OnConstruction(const FTransform & Transform)
```

[Разбор связанной реализации](symbols-0947.md#sym-946811)

Комментарий исходника

```
AActor interface begin
```

<a id="sym-946563"></a>

## AFunctionalTest::Tick

Source/Developer/FunctionalTesting/Classes/FunctionalTest.h, строка 753 · prototype

```
UE_API void AFunctionalTest::Tick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0947.md#sym-946816)

<a id="sym-946564"></a>

## AFunctionalTest::EndPlay

Source/Developer/FunctionalTesting/Classes/FunctionalTest.h, строка 754 · prototype

```
UE_API void AFunctionalTest::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

[Разбор связанной реализации](symbols-0947.md#sym-946819)

<a id="sym-946565"></a>

## AFunctionalTest::CanChangeIsSpatiallyLoadedFlag

Source/Developer/FunctionalTesting/Classes/FunctionalTest.h, строка 756 · function

```
bool AFunctionalTest::CanChangeIsSpatiallyLoadedFlag() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 756–756

```
756 Возвращает false
```

<a id="sym-946566"></a>

## AFunctionalTest::ActorTypeSupportsDataLayer

Source/Developer/FunctionalTesting/Classes/FunctionalTest.h, строка 757 · function

```
bool AFunctionalTest::ActorTypeSupportsDataLayer() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 757–757

```
757 Возвращает false
```

<a id="sym-946567"></a>

## AFunctionalTest::ActorTypeSupportsExternalDataLayer

Source/Developer/FunctionalTesting/Classes/FunctionalTest.h, строка 758 · function

```
bool AFunctionalTest::ActorTypeSupportsExternalDataLayer() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 758–758

```
758 Возвращает false
```

<a id="sym-946568"></a>

## AFunctionalTest::IsRunning

Source/Developer/FunctionalTesting/Classes/FunctionalTest.h, строка 763 · prototype

```
UE_API bool AFunctionalTest::IsRunning() const
```

[Разбор связанной реализации](symbols-0947.md#sym-946821)

<a id="sym-946569"></a>

## AFunctionalTest::IsEnabled

Source/Developer/FunctionalTesting/Classes/FunctionalTest.h, строка 766 · prototype

```
UE_API bool AFunctionalTest::IsEnabled() const
```

[Разбор связанной реализации](symbols-0947.md#sym-946822)

<a id="sym-946570"></a>

## AFunctionalTest::IsEnabledInWorld

Source/Developer/FunctionalTesting/Classes/FunctionalTest.h, строка 769 · prototype

```
UE_API bool AFunctionalTest::IsEnabledInWorld(const UWorld * World) const
```

[Разбор связанной реализации](symbols-0947.md#sym-946823)

<a id="sym-946571"></a>

## AFunctionalTest::PrepareTest

Source/Developer/FunctionalTesting/Classes/FunctionalTest.h, строка 777 · prototype

```
UE_API void AFunctionalTest::PrepareTest()
```

[Разбор связанной реализации](symbols-0947.md#sym-946813)

Комментарий исходника

```
Prepare Test is fired once the test starts up, before the test IsReady() and thus before Start Test is called.
So if there's some initial conditions or setup that you might need for your IsReady() check, you might want
to do that here.
```

<a id="sym-946572"></a>

## AFunctionalTest::ReceivePrepareTest

Source/Developer/FunctionalTesting/Classes/FunctionalTest.h, строка 785 · prototype

```
UE_API void AFunctionalTest::ReceivePrepareTest()
```

Явное объявление · строки 785–785

```
785 Объявляет событие AFunctionalTest::ReceivePrepareTest для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-946573"></a>

## AFunctionalTest::StartTest

Source/Developer/FunctionalTesting/Classes/FunctionalTest.h, строка 791 · prototype

```
UE_API void AFunctionalTest::StartTest()
```

[Разбор связанной реализации](symbols-0947.md#sym-946814)

Комментарий исходника

```
Called once the IsReady() check for the test returns true.  After that happens the test has Officially started,
and it will begin receiving Ticks in the blueprint.
```

<a id="sym-946574"></a>

## AFunctionalTest::ReceiveStartTest

Source/Developer/FunctionalTesting/Classes/FunctionalTest.h, строка 798 · prototype

```
UE_API void AFunctionalTest::ReceiveStartTest()
```

Явное объявление · строки 798–798

```
798 Объявляет событие AFunctionalTest::ReceiveStartTest для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-946575"></a>

## AFunctionalTest::ReceiveTestFinished

Source/Developer/FunctionalTesting/Classes/FunctionalTest.h, строка 805 · prototype

```
UE_API void AFunctionalTest::ReceiveTestFinished()
```

Явное объявление · строки 805–805

```
805 Объявляет событие AFunctionalTest::ReceiveTestFinished для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-946576"></a>

## AFunctionalTest::IsReady

Source/Developer/FunctionalTesting/Classes/FunctionalTest.h, строка 812 · prototype

```
UE_API bool AFunctionalTest::IsReady()
```

Явное объявление · строки 812–812

```
812 Событие AFunctionalTest::IsReady допускает переопределение в Blueprint. Нативная точка реализации — IsReady_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0947.md#sym-946817)

<a id="sym-946577"></a>

## AFunctionalTest::IsReady_Implementation

Source/Developer/FunctionalTesting/Classes/FunctionalTest.h, строка 814 · prototype

```
UE_API bool AFunctionalTest::IsReady_Implementation()
```

[Разбор связанной реализации](symbols-0947.md#sym-946817)

<a id="sym-946578"></a>

## AFunctionalTest::OnTimeout

Source/Developer/FunctionalTesting/Classes/FunctionalTest.h, строка 816 · prototype

```
UE_API void AFunctionalTest::OnTimeout()
```

[Разбор связанной реализации](symbols-0947.md#sym-946815)

<a id="sym-946579"></a>

## AFunctionalTest::GoToObservationPoint

Source/Developer/FunctionalTesting/Classes/FunctionalTest.h, строка 821 · prototype

```
UE_API void AFunctionalTest::GoToObservationPoint()
```

[Разбор связанной реализации](symbols-0947.md#sym-946839)

Комментарий исходника

```
Goto an observation location.
```

<a id="sym-946580"></a>

## AFunctionalTest::GetSpriteComponent

Source/Developer/FunctionalTesting/Classes/FunctionalTest.h, строка 847 · prototype

```
UE_API UBillboardComponent * AFunctionalTest::GetSpriteComponent()
```

[Разбор связанной реализации](symbols-0947.md#sym-946840)

Комментарий исходника

```
Returns SpriteComponent subobject *
```

<a id="sym-946581"></a>

## FFunctionalTestBase::FFunctionalTestBase

Source/Developer/FunctionalTesting/Classes/FunctionalTestBase.h, строка 14 · prototype

```
FFunctionalTestBase::FFunctionalTestBase(const FString & InName,const bool bInComplexTask)
```

[Разбор связанной реализации](symbols-0947.md#sym-946919)

<a id="sym-946582"></a>

## FFunctionalTestBase::SuppressLogs

Source/Developer/FunctionalTesting/Classes/FunctionalTestBase.h, строка 21 · prototype

```
bool FFunctionalTestBase::SuppressLogs()
```

[Разбор связанной реализации](symbols-0947.md#sym-946920)

Комментарий исходника

```
If true logs will not be included in test events

@return true to suppress logs
```

<a id="sym-946583"></a>

## FFunctionalTestBase::ShouldCaptureLogCategory

Source/Developer/FunctionalTesting/Classes/FunctionalTestBase.h, строка 28 · prototype

```
bool FFunctionalTestBase::ShouldCaptureLogCategory(const class FName & Category) const
```

[Разбор связанной реализации](symbols-0947.md#sym-946921)

Комментарий исходника

```
Should the log category be captured and surfaced as part of the test.

@return true to allow a log category through.
```

<a id="sym-946584"></a>

## FFunctionalTestBase::SetLogErrorAndWarningHandling

Source/Developer/FunctionalTesting/Classes/FunctionalTestBase.h, строка 35 · function

```
void FFunctionalTestBase::SetLogErrorAndWarningHandling(TOptional<bool> InSuppressErrors,TOptional<bool> InSuppressWarnings,TOptional<bool> InWarningsAreErrors)
```

AST · строки 35–53

```
37 Вызывает SetLogErrorAndWarningHandlingToDefault()
39 Если (InSuppressErrors.IsSet())
41   Записывает в bSuppressLogErrors значение InSuppressErrors.GetValue()
44 Если (InSuppressWarnings.IsSet())
46   Записывает в bSuppressLogWarnings значение InSuppressWarnings.GetValue()
49 Если (InWarningsAreErrors.IsSet())
51   Записывает в bElevateLogWarningsToErrors значение InWarningsAreErrors.GetValue()
```

<a id="sym-946585"></a>

## FFunctionalTestBase::SuppressLogErrors

Source/Developer/FunctionalTesting/Classes/FunctionalTestBase.h, строка 58 · function

```
bool FFunctionalTestBase::SuppressLogErrors()
```

AST · строки 58–61

```
60 Возвращает bSuppressLogErrors
```

<a id="sym-946586"></a>

## FFunctionalTestBase::SuppressLogWarnings

Source/Developer/FunctionalTesting/Classes/FunctionalTestBase.h, строка 66 · function

```
bool FFunctionalTestBase::SuppressLogWarnings()
```

AST · строки 66–69

```
68 Возвращает bSuppressLogWarnings
```

<a id="sym-946587"></a>

## FFunctionalTestBase::ElevateLogWarningsToErrors

Source/Developer/FunctionalTesting/Classes/FunctionalTestBase.h, строка 74 · function

```
bool FFunctionalTestBase::ElevateLogWarningsToErrors()
```

AST · строки 74–77

```
76 Возвращает bElevateLogWarningsToErrors
```

<a id="sym-946588"></a>

## FFunctionalTestBase::SetFunctionalTestRunning

Source/Developer/FunctionalTesting/Classes/FunctionalTestBase.h, строка 82 · prototype

```
void FFunctionalTestBase::SetFunctionalTestRunning(const FString & InName)
```

[Разбор связанной реализации](symbols-0947.md#sym-946923)

Комментарий исходника

```
Marks us as actively running a functional test
```

<a id="sym-946589"></a>

## FFunctionalTestBase::SetFunctionalTestComplete

Source/Developer/FunctionalTesting/Classes/FunctionalTestBase.h, строка 87 · prototype

```
void FFunctionalTestBase::SetFunctionalTestComplete(const FString & InName)
```

[Разбор связанной реализации](symbols-0947.md#sym-946924)

Комментарий исходника

```
Marks us as no longer running a test
```

<a id="sym-946590"></a>

## FFunctionalTestBase::GetRunningTestName

Source/Developer/FunctionalTesting/Classes/FunctionalTestBase.h, строка 92 · function

```
FString FFunctionalTestBase::GetRunningTestName()
```

AST · строки 92–92

```
92 Возвращает ActiveTestName
```

<a id="sym-946591"></a>

## FFunctionalTestBase::IsFunctionalTestRunning

Source/Developer/FunctionalTesting/Classes/FunctionalTestBase.h, строка 97 · function

```
bool FFunctionalTestBase::IsFunctionalTestRunning()
```

AST · строки 97–97

```
97 Возвращает bIsFunctionalTestRunning
```

<a id="sym-946592"></a>

## FFunctionalTestBase::SetLogErrorAndWarningHandlingToDefault

Source/Developer/FunctionalTesting/Classes/FunctionalTestBase.h, строка 101 · prototype

```
void FFunctionalTestBase::SetLogErrorAndWarningHandlingToDefault()
```

[Разбор связанной реализации](symbols-0947.md#sym-946922)

<a id="sym-946593"></a>

## UFunctionalTestUtilityLibrary::TraceChannelTestUtil

Source/Developer/FunctionalTesting/Classes/FunctionalTestUtilityLibrary.h, строка 25 · prototype

```
UE_API UTraceQueryTestResults * UFunctionalTestUtilityLibrary::TraceChannelTestUtil(UObject * WorldContextObject,const FTraceChannelTestBatchOptions & BatchOptions,const FVector Start,const FVector End,float SphereCapsuleRadius,float CapsuleHalfHeight,FVector BoxHalfSize,const FRotator Orientation,ETraceTypeQuery TraceChannel,TArray<TEnumAsByte<EObjectTypeQuery>> ObjectTypes,FName ProfileName,bool bTraceComplex,const TArray<AActor * > & ActorsToIgnore,bool bIgnoreSelf,EDrawDebugTrace::Type DrawDebugType,FLinearColor TraceColor=FLinearColor::Red,FLinearColor TraceHitColor=FLinearColor::Green,float DrawTime=5.0f)
```

[Разбор связанной реализации](symbols-0947.md#sym-946927)

Комментарий исходника

```
Helper function to trace and permute many options at once
```

<a id="sym-946594"></a>

## UFunctionalTestingManager::RunAllFunctionalTests

Source/Developer/FunctionalTesting/Classes/FunctionalTestingManager.h, строка 53 · prototype

```
bool UFunctionalTestingManager::RunAllFunctionalTests(UObject * WorldContextObject,bool bNewLog=true,bool bRunLooped=false,FString FailedTestsReproString=TEXT (""))
```

[Разбор связанной реализации](symbols-0947.md#sym-946941)

Комментарий исходника

```
Triggers in sequence all functional tests found on the level.
@return true if any tests have been triggered
```

<a id="sym-946595"></a>

## UFunctionalTestingManager::IsRunning

Source/Developer/FunctionalTesting/Classes/FunctionalTestingManager.h, строка 55 · function

```
bool UFunctionalTestingManager::IsRunning() const
```

AST · строки 55–55

```
55 Возвращает bIsRunning
```

<a id="sym-946596"></a>

## UFunctionalTestingManager::IsFinished

Source/Developer/FunctionalTesting/Classes/FunctionalTestingManager.h, строка 56 · function

```
bool UFunctionalTestingManager::IsFinished() const
```

AST · строки 56–56

```
56 Возвращает bFinished
```

<a id="sym-946597"></a>

## UFunctionalTestingManager::IsLooped

Source/Developer/FunctionalTesting/Classes/FunctionalTestingManager.h, строка 57 · function

```
bool UFunctionalTestingManager::IsLooped() const
```

AST · строки 57–57

```
57 Возвращает bLooped
```

<a id="sym-946598"></a>

## UFunctionalTestingManager::SetLooped

Source/Developer/FunctionalTesting/Classes/FunctionalTestingManager.h, строка 58 · function

```
void UFunctionalTestingManager::SetLooped(const bool bNewLooped)
```

Выполняет присваивание bLooped из bNewLooped. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 58–58

```
58 Записывает в bLooped значение bNewLooped
```

<a id="sym-946599"></a>

## UFunctionalTestingManager::GetManager

Source/Developer/FunctionalTesting/Classes/FunctionalTestingManager.h, строка 61 · prototype

```
UFunctionalTestingManager * UFunctionalTestingManager::GetManager(UObject * WorldContext)
```

[Разбор связанной реализации](symbols-0947.md#sym-946943)

<a id="sym-946600"></a>

## UFunctionalTestingManager::TriggerFirstValidTest

Source/Developer/FunctionalTesting/Classes/FunctionalTestingManager.h, строка 63 · prototype

```
void UFunctionalTestingManager::TriggerFirstValidTest()
```

[Разбор связанной реализации](symbols-0947.md#sym-946942)

<a id="sym-946601"></a>

## UFunctionalTestingManager::SetUpTests

Source/Developer/FunctionalTesting/Classes/FunctionalTestingManager.h, строка 64 · prototype

```
void UFunctionalTestingManager::SetUpTests()
```

[Разбор связанной реализации](symbols-0947.md#sym-946939)

<a id="sym-946602"></a>

## UFunctionalTestingManager::OnTestDone

Source/Developer/FunctionalTesting/Classes/FunctionalTestingManager.h, строка 66 · prototype

```
void UFunctionalTestingManager::OnTestDone(class AFunctionalTest * FTest)
```

[Разбор связанной реализации](symbols-0947.md#sym-946946)

<a id="sym-946603"></a>

## UFunctionalTestingManager::RunFirstValidTest

Source/Developer/FunctionalTesting/Classes/FunctionalTestingManager.h, строка 68 · prototype

```
bool UFunctionalTestingManager::RunFirstValidTest()
```

[Разбор связанной реализации](symbols-0947.md#sym-946949)

<a id="sym-946604"></a>

## UFunctionalTestingManager::NotifyTestDone

Source/Developer/FunctionalTesting/Classes/FunctionalTestingManager.h, строка 70 · prototype

```
void UFunctionalTestingManager::NotifyTestDone(class AFunctionalTest * FTest)
```

[Разбор связанной реализации](symbols-0947.md#sym-946947)

<a id="sym-946605"></a>

## UFunctionalTestingManager::SetReproString

Source/Developer/FunctionalTesting/Classes/FunctionalTestingManager.h, строка 72 · prototype

```
void UFunctionalTestingManager::SetReproString(FString ReproString)
```

[Разбор связанной реализации](symbols-0947.md#sym-946950)

<a id="sym-946606"></a>

## UFunctionalTestingManager::AllTestsDone

Source/Developer/FunctionalTesting/Classes/FunctionalTestingManager.h, строка 73 · prototype

```
void UFunctionalTestingManager::AllTestsDone()
```

[Разбор связанной реализации](symbols-0947.md#sym-946948)

<a id="sym-946607"></a>

## UFunctionalTestingManager::OnWorldCleanedUp

Source/Developer/FunctionalTesting/Classes/FunctionalTestingManager.h, строка 75 · prototype

```
void UFunctionalTestingManager::OnWorldCleanedUp(UWorld * World,bool bSessionEnded,bool bCleanupResources)
```

[Разбор связанной реализации](symbols-0947.md#sym-946945)

<a id="sym-946608"></a>

## UFunctionalTestingManager::GetWorld

Source/Developer/FunctionalTesting/Classes/FunctionalTestingManager.h, строка 76 · prototype

```
UWorld * UFunctionalTestingManager::GetWorld() const
```

[Разбор связанной реализации](symbols-0947.md#sym-946944)

<a id="sym-946609"></a>

## APhasedAutomationActorBase::OnFunctionalTestingComplete

Source/Developer/FunctionalTesting/Classes/FunctionalTestingManager.h, строка 108 · prototype

```
void APhasedAutomationActorBase::OnFunctionalTestingComplete()
```

Явное объявление · строки 108–108

```
108 Объявляет событие APhasedAutomationActorBase::OnFunctionalTestingComplete для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-946610"></a>

## APhasedAutomationActorBase::OnFunctionalTestingBegin

Source/Developer/FunctionalTesting/Classes/FunctionalTestingManager.h, строка 111 · prototype

```
void APhasedAutomationActorBase::OnFunctionalTestingBegin()
```

Явное объявление · строки 111–111

```
111 Объявляет событие APhasedAutomationActorBase::OnFunctionalTestingBegin для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-946611"></a>

## AFunctionalUIScreenshotTest::AFunctionalUIScreenshotTest

Source/Developer/FunctionalTesting/Classes/FunctionalUIScreenshotTest.h, строка 32 · prototype

```
AFunctionalUIScreenshotTest::AFunctionalUIScreenshotTest(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0947.md#sym-946986)

<a id="sym-946612"></a>

## AFunctionalUIScreenshotTest::EndPlay

Source/Developer/FunctionalTesting/Classes/FunctionalUIScreenshotTest.h, строка 35 · prototype

```
void AFunctionalUIScreenshotTest::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

[Разбор связанной реализации](symbols-0947.md#sym-946991)

<a id="sym-946613"></a>

## AFunctionalUIScreenshotTest::PrepareTest

Source/Developer/FunctionalTesting/Classes/FunctionalUIScreenshotTest.h, строка 38 · prototype

```
void AFunctionalUIScreenshotTest::PrepareTest()
```

[Разбор связанной реализации](symbols-0947.md#sym-946989)

<a id="sym-946614"></a>

## AFunctionalUIScreenshotTest::OnScreenshotTakenAndCompared

Source/Developer/FunctionalTesting/Classes/FunctionalUIScreenshotTest.h, строка 40 · prototype

```
void AFunctionalUIScreenshotTest::OnScreenshotTakenAndCompared()
```

[Разбор связанной реализации](symbols-0947.md#sym-946990)

<a id="sym-946615"></a>

## AFunctionalUIScreenshotTest::RequestScreenshot

Source/Developer/FunctionalTesting/Classes/FunctionalUIScreenshotTest.h, строка 42 · prototype

```
void AFunctionalUIScreenshotTest::RequestScreenshot()
```

[Разбор связанной реализации](symbols-0947.md#sym-946995)

<a id="sym-946616"></a>

## AFunctionalUIScreenshotTest::IsReady_Implementation

Source/Developer/FunctionalTesting/Classes/FunctionalUIScreenshotTest.h, строка 44 · prototype

```
bool AFunctionalUIScreenshotTest::IsReady_Implementation()
```

[Разбор связанной реализации](symbols-0947.md#sym-946992)

<a id="sym-946617"></a>

## AFunctionalUIScreenshotTest::Tick

Source/Developer/FunctionalTesting/Classes/FunctionalUIScreenshotTest.h, строка 46 · prototype

```
void AFunctionalUIScreenshotTest::Tick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0947.md#sym-946993)

<a id="sym-946618"></a>

## AFunctionalUIScreenshotTest::ReadBackBufferData

Source/Developer/FunctionalTesting/Classes/FunctionalUIScreenshotTest.h, строка 80 · prototype

```
void AFunctionalUIScreenshotTest::ReadBackBufferData(TPromise<FScreenshotData> & Promise,FRHITexture * Texture)
```

[Разбор связанной реализации](symbols-0947.md#sym-946994)

<a id="sym-946619"></a>

## AScreenshotFunctionalTest::AScreenshotFunctionalTest

Source/Developer/FunctionalTesting/Classes/ScreenshotFunctionalTest.h, строка 25 · prototype

```
UE_API AScreenshotFunctionalTest::AScreenshotFunctionalTest(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0948.md#sym-947004)

<a id="sym-946620"></a>

## AScreenshotFunctionalTest::Serialize

Source/Developer/FunctionalTesting/Classes/ScreenshotFunctionalTest.h, строка 27 · prototype

```
UE_API void AScreenshotFunctionalTest::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0948.md#sym-947005)

<a id="sym-946621"></a>

## AScreenshotFunctionalTest::RunTest

Source/Developer/FunctionalTesting/Classes/ScreenshotFunctionalTest.h, строка 35 · prototype

```
UE_API bool AScreenshotFunctionalTest::RunTest(const TArray<FString> & Params=TArray<FString> ())
```

[Разбор связанной реализации](symbols-0948.md#sym-947006)

<a id="sym-946622"></a>

## AScreenshotFunctionalTest::PrepareTest

Source/Developer/FunctionalTesting/Classes/ScreenshotFunctionalTest.h, строка 36 · prototype

```
UE_API void AScreenshotFunctionalTest::PrepareTest()
```

[Разбор связанной реализации](symbols-0948.md#sym-947007)

<a id="sym-946623"></a>

## AScreenshotFunctionalTest::IsReady_Implementation

Source/Developer/FunctionalTesting/Classes/ScreenshotFunctionalTest.h, строка 37 · prototype

```
UE_API bool AScreenshotFunctionalTest::IsReady_Implementation()
```

[Разбор связанной реализации](symbols-0948.md#sym-947014)

<a id="sym-946624"></a>

## AScreenshotFunctionalTest::Tick

Source/Developer/FunctionalTesting/Classes/ScreenshotFunctionalTest.h, строка 38 · prototype

```
UE_API void AScreenshotFunctionalTest::Tick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0948.md#sym-947015)

<a id="sym-946625"></a>

## AScreenshotFunctionalTest::RequestScreenshot

Source/Developer/FunctionalTesting/Classes/ScreenshotFunctionalTest.h, строка 40 · prototype

```
UE_API void AScreenshotFunctionalTest::RequestScreenshot()
```

[Разбор связанной реализации](symbols-0948.md#sym-947008)

<a id="sym-946626"></a>

## AScreenshotFunctionalTest::OnScreenShotCaptured

Source/Developer/FunctionalTesting/Classes/ScreenshotFunctionalTest.h, строка 41 · prototype

```
UE_API void AScreenshotFunctionalTest::OnScreenShotCaptured(int32 InSizeX,int32 InSizeY,const TArray<FColor> & InImageData)
```

[Разбор связанной реализации](symbols-0948.md#sym-947009)

<a id="sym-946627"></a>

## AScreenshotFunctionalTest::OnScreenshotTakenAndCompared

Source/Developer/FunctionalTesting/Classes/ScreenshotFunctionalTest.h, строка 42 · prototype

```
UE_API void AScreenshotFunctionalTest::OnScreenshotTakenAndCompared()
```

[Разбор связанной реализации](symbols-0948.md#sym-947010)

<a id="sym-946628"></a>

## AScreenshotFunctionalTest::SetupNextVariant

Source/Developer/FunctionalTesting/Classes/ScreenshotFunctionalTest.h, строка 61 · prototype

```
bool AScreenshotFunctionalTest::SetupNextVariant()
```

[Разбор связанной реализации](symbols-0948.md#sym-947011)

<a id="sym-946629"></a>

## AScreenshotFunctionalTest::SetupVariant

Source/Developer/FunctionalTesting/Classes/ScreenshotFunctionalTest.h, строка 62 · prototype

```
void AScreenshotFunctionalTest::SetupVariant(EVariantType VariantType)
```

[Разбор связанной реализации](symbols-0948.md#sym-947012)

<a id="sym-946630"></a>

## AScreenshotFunctionalTest::ReprepareTest

Source/Developer/FunctionalTesting/Classes/ScreenshotFunctionalTest.h, строка 69 · prototype

```
void AScreenshotFunctionalTest::ReprepareTest()
```

[Разбор связанной реализации](symbols-0948.md#sym-947013)

Комментарий исходника

```
Used for subsequent variants after the first is done
```

<a id="sym-946631"></a>

## AScreenshotFunctionalTestBase::AScreenshotFunctionalTestBase

Source/Developer/FunctionalTesting/Classes/ScreenshotFunctionalTestBase.h, строка 28 · prototype

```
UE_API AScreenshotFunctionalTestBase::AScreenshotFunctionalTestBase(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0948.md#sym-947016)

<a id="sym-946632"></a>

## AScreenshotFunctionalTestBase::CanEditChange

Source/Developer/FunctionalTesting/Classes/ScreenshotFunctionalTestBase.h, строка 31 · prototype

```
UE_API bool AScreenshotFunctionalTestBase::CanEditChange(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-0948.md#sym-947028)

<a id="sym-946633"></a>

## AScreenshotFunctionalTestBase::PostEditChangeProperty

Source/Developer/FunctionalTesting/Classes/ScreenshotFunctionalTestBase.h, строка 32 · prototype

```
UE_API void AScreenshotFunctionalTestBase::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0948.md#sym-947029)

<a id="sym-946634"></a>

## AScreenshotFunctionalTestBase::Serialize

Source/Developer/FunctionalTesting/Classes/ScreenshotFunctionalTestBase.h, строка 35 · prototype

```
UE_API void AScreenshotFunctionalTestBase::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0948.md#sym-947030)

<a id="sym-946635"></a>

## AScreenshotFunctionalTestBase::FinishTest

Source/Developer/FunctionalTesting/Classes/ScreenshotFunctionalTestBase.h, строка 37 · prototype

```
UE_API void AScreenshotFunctionalTestBase::FinishTest(EFunctionalTestResult TestResult,const FString & Message)
```

[Разбор связанной реализации](symbols-0948.md#sym-947021)

<a id="sym-946636"></a>

## AScreenshotFunctionalTestBase::PrepareTest

Source/Developer/FunctionalTesting/Classes/ScreenshotFunctionalTestBase.h, строка 41 · prototype

```
UE_API void AScreenshotFunctionalTestBase::PrepareTest()
```

[Разбор связанной реализации](symbols-0948.md#sym-947017)

Комментарий исходника

```
Set player view target to screenshot camera and call PrepareForScreenshot
```

<a id="sym-946637"></a>

## AScreenshotFunctionalTestBase::IsReady_Implementation

Source/Developer/FunctionalTesting/Classes/ScreenshotFunctionalTestBase.h, строка 44 · prototype

```
UE_API bool AScreenshotFunctionalTestBase::IsReady_Implementation()
```

[Разбор связанной реализации](symbols-0948.md#sym-947018)

Комментарий исходника

```
Handle screenshot delay
```

<a id="sym-946638"></a>

## AScreenshotFunctionalTestBase::StartTest

Source/Developer/FunctionalTesting/Classes/ScreenshotFunctionalTestBase.h, строка 47 · prototype

```
UE_API void AScreenshotFunctionalTestBase::StartTest()
```

[Разбор связанной реализации](symbols-0948.md#sym-947019)

Комментарий исходника

```
Register OnScreenshotTakenAndCompared and call RequestScreenshot
```

<a id="sym-946639"></a>

## AScreenshotFunctionalTestBase::OnScreenshotTakenAndCompared

Source/Developer/FunctionalTesting/Classes/ScreenshotFunctionalTestBase.h, строка 50 · prototype

```
UE_API void AScreenshotFunctionalTestBase::OnScreenshotTakenAndCompared()
```

[Разбор связанной реализации](symbols-0948.md#sym-947020)

Комментарий исходника

```
Call RestoreViewport and finish this test
```

<a id="sym-946640"></a>

## AScreenshotFunctionalTestBase::PrepareForScreenshot

Source/Developer/FunctionalTesting/Classes/ScreenshotFunctionalTestBase.h, строка 53 · prototype

```
UE_API void AScreenshotFunctionalTestBase::PrepareForScreenshot()
```

[Разбор связанной реализации](symbols-0948.md#sym-947022)

Комментарий исходника

```
Resize viewport to screenshot size (if possible) and set up screenshot environment (disable AA, etc.)
```

<a id="sym-946641"></a>

## AScreenshotFunctionalTestBase::RequestScreenshot

Source/Developer/FunctionalTesting/Classes/ScreenshotFunctionalTestBase.h, строка 56 · prototype

```
UE_API void AScreenshotFunctionalTestBase::RequestScreenshot()
```

[Разбор связанной реализации](symbols-0948.md#sym-947024)

Комментарий исходника

```
Doesn't actually request in base class. It simply register OnScreenshotCaptured
```

<a id="sym-946642"></a>

## AScreenshotFunctionalTestBase::OnScreenShotCaptured

Source/Developer/FunctionalTesting/Classes/ScreenshotFunctionalTestBase.h, строка 61 · prototype

```
UE_API void AScreenshotFunctionalTestBase::OnScreenShotCaptured(int32 InSizeX,int32 InSizeY,const TArray<FColor> & InImageData)
```

[Разбор связанной реализации](symbols-0948.md#sym-947023)

Комментарий исходника

```
Pass screenshot pixels and meta data to FAutomationTestFramework. Register
OnComparisonComplete which will be called the automation test system when
screenshot comparison is complete
```

<a id="sym-946643"></a>

## AScreenshotFunctionalTestBase::OnComparisonComplete

Source/Developer/FunctionalTesting/Classes/ScreenshotFunctionalTestBase.h, строка 64 · prototype

```
UE_API void AScreenshotFunctionalTestBase::OnComparisonComplete(const FAutomationScreenshotCompareResults & CompareResults)
```

[Разбор связанной реализации](symbols-0948.md#sym-947025)

Комментарий исходника

```
Do some logging and trigger OnScreenshotTakenAndCompared
```

<a id="sym-946644"></a>

## AScreenshotFunctionalTestBase::RestoreViewSettings

Source/Developer/FunctionalTesting/Classes/ScreenshotFunctionalTestBase.h, строка 67 · prototype

```
UE_API void AScreenshotFunctionalTestBase::RestoreViewSettings()
```

[Разбор связанной реализации](symbols-0948.md#sym-947026)

Комментарий исходника

```
Restore viewport size and original environment settings
```

<a id="sym-946645"></a>

## AScreenshotFunctionalTestBase::OnTimeout

Source/Developer/FunctionalTesting/Classes/ScreenshotFunctionalTestBase.h, строка 69 · prototype

```
UE_API void AScreenshotFunctionalTestBase::OnTimeout()
```

[Разбор связанной реализации](symbols-0948.md#sym-947027)

<a id="sym-946646"></a>

## UTestPhaseComponent::UTestPhaseComponent

Source/Developer/FunctionalTesting/Classes/TestPhaseComponent.h, строка 17 · prototype

```
UTestPhaseComponent::UTestPhaseComponent(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-0948.md#sym-947041)

<a id="sym-946647"></a>

## FTraceChannelTestBatchOptions::FTraceChannelTestBatchOptions

Source/Developer/FunctionalTesting/Classes/TraceQueryTestResults.h, строка 20 · function

```
FTraceChannelTestBatchOptions::FTraceChannelTestBatchOptions()
```

AST · строки 20–30

```
22 Записывает в bLineTrace значение true
23 Записывает в bSphereTrace значение false
24 Записывает в bCapsuleTrace значение false
25 Записывает в bBoxTrace значение false
27 Записывает в bChannelTrace значение true
28 Записывает в bObjectsTrace значение false
29 Записывает в bProfileTrace значение false
```

<a id="sym-946648"></a>

## FTraceChannelTestBatchOptions::operator ==

Source/Developer/FunctionalTesting/Classes/TraceQueryTestResults.h, строка 32 · function

```
bool FTraceChannelTestBatchOptions::operator ==(const FTraceChannelTestBatchOptions & Other) const
```

AST · строки 32–36

```
34 Возвращает bLineTrace == Other.bLineTrace && bSphereTrace == Other.bSphereTrace && bCapsuleTrace == Other.bCapsuleTrace && bBoxTrace == Other.bBoxTrace && bChannelTrace == Other.bChannelTrace && bObjectsTrace == Other.bObjectsTrace && bProfileTrace == Other.bProfileTrace
```

<a id="sym-946649"></a>

## FTraceChannelTestBatchOptions::operator !=

Source/Developer/FunctionalTesting/Classes/TraceQueryTestResults.h, строка 38 · function

```
bool FTraceChannelTestBatchOptions::operator !=(const FTraceChannelTestBatchOptions & Other) const
```

AST · строки 38–41

```
40 Возвращает !(*this == Other)
```

<a id="sym-946650"></a>

## FTraceChannelTestBatchOptions::ToString

Source/Developer/FunctionalTesting/Classes/TraceQueryTestResults.h, строка 71 · prototype

```
UE_API FString FTraceChannelTestBatchOptions::ToString() const
```

[Разбор связанной реализации](symbols-0948.md#sym-947064)

<a id="sym-946651"></a>

## FTraceQueryTestNames::ToString

Source/Developer/FunctionalTesting/Classes/TraceQueryTestResults.h, строка 88 · prototype

```
UE_API FString FTraceQueryTestNames::ToString() const
```

[Разбор связанной реализации](symbols-0948.md#sym-947056)

<a id="sym-946652"></a>

## FTraceQueryTestResultsInnerMost::ToString

Source/Developer/FunctionalTesting/Classes/TraceQueryTestResults.h, строка 120 · prototype

```
UE_API FString FTraceQueryTestResultsInnerMost::ToString() const
```

[Разбор связанной реализации](symbols-0948.md#sym-947057)

<a id="sym-946653"></a>

## FTraceQueryTestResultsInnerMost::CaptureNames

Source/Developer/FunctionalTesting/Classes/TraceQueryTestResults.h, строка 122 · prototype

```
UE_API void FTraceQueryTestResultsInnerMost::CaptureNames()
```

[Разбор связанной реализации](symbols-0948.md#sym-947061)

<a id="sym-946654"></a>

## FTraceQueryTestResultsInnerMost::AssertEqual

Source/Developer/FunctionalTesting/Classes/TraceQueryTestResults.h, строка 124 · prototype

```
UE_API bool FTraceQueryTestResultsInnerMost::AssertEqual(const FTraceQueryTestResultsInnerMost & Expected,const FString & What,const UObject * ContextObject,AFunctionalTest & FunctionalTest) const
```

[Разбор связанной реализации](symbols-0948.md#sym-947067)

<a id="sym-946655"></a>

## FTraceQueryTestResultsInner::ToString

Source/Developer/FunctionalTesting/Classes/TraceQueryTestResults.h, строка 148 · prototype

```
UE_API FString FTraceQueryTestResultsInner::ToString(const FTraceChannelTestBatchOptions & BatchOptions) const
```

[Разбор связанной реализации](symbols-0948.md#sym-947058)

<a id="sym-946656"></a>

## FTraceQueryTestResultsInner::CaptureNames

Source/Developer/FunctionalTesting/Classes/TraceQueryTestResults.h, строка 150 · prototype

```
UE_API void FTraceQueryTestResultsInner::CaptureNames()
```

[Разбор связанной реализации](symbols-0948.md#sym-947062)

<a id="sym-946657"></a>

## FTraceQueryTestResultsInner::AssertEqual

Source/Developer/FunctionalTesting/Classes/TraceQueryTestResults.h, строка 152 · prototype

```
UE_API bool FTraceQueryTestResultsInner::AssertEqual(const FTraceQueryTestResultsInner & Expected,const FString & What,const UObject * ContextObject,AFunctionalTest & FunctionalTest) const
```

[Разбор связанной реализации](symbols-0948.md#sym-947068)

<a id="sym-946658"></a>

## UTraceQueryTestResults::ToString

Source/Developer/FunctionalTesting/Classes/TraceQueryTestResults.h, строка 177 · prototype

```
UE_API FString UTraceQueryTestResults::ToString()
```

[Разбор связанной реализации](symbols-0948.md#sym-947059)

Комментарий исходника

```
Output string value
```

<a id="sym-946659"></a>

## UTraceQueryTestResults::AssertEqual

Source/Developer/FunctionalTesting/Classes/TraceQueryTestResults.h, строка 179 · prototype

```
UE_API bool UTraceQueryTestResults::AssertEqual(const UTraceQueryTestResults * Expected,const FString & What,const UObject * ContextObject,AFunctionalTest & FunctionalTest) const
```

[Разбор связанной реализации](symbols-0948.md#sym-947069)

<a id="sym-946660"></a>

## UTraceQueryTestResults::CaptureNames

Source/Developer/FunctionalTesting/Classes/TraceQueryTestResults.h, строка 181 · prototype

```
UE_API void UTraceQueryTestResults::CaptureNames()
```

[Разбор связанной реализации](symbols-0948.md#sym-947063)

<a id="sym-946661"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Developer/FunctionalTesting/Private/AutomationBlueprintFunctionLibrary.cpp, строка 66 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(BlueprintAssertion,Error,Error)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-946662"></a>

## UAutomationEditorTask::IsValidTask

Source/Developer/FunctionalTesting/Private/AutomationBlueprintFunctionLibrary.cpp, строка 82 · function

```
bool UAutomationEditorTask::IsValidTask() const
```

Возвращает результат Task.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–85

```
84 Возвращает Task.IsValid()
```

<a id="sym-946663"></a>

## UAutomationEditorTask::BindTask

Source/Developer/FunctionalTesting/Private/AutomationBlueprintFunctionLibrary.cpp, строка 87 · function

```
void UAutomationEditorTask::BindTask(TUniquePtr<FAutomationTaskStatusBase> inTask)
```

AST · строки 87–90

```
89 Записывает в Task значение MoveTemp(inTask)
```

<a id="sym-946664"></a>

## UAutomationEditorTask::IsTaskDone

Source/Developer/FunctionalTesting/Private/AutomationBlueprintFunctionLibrary.cpp, строка 92 · function

```
bool UAutomationEditorTask::IsTaskDone() const
```

AST · строки 92–95

```
94 Возвращает IsValidTask() && Task->IsDone()
```

<a id="sym-946665"></a>

## FConsoleVariableSwapperTempl::FConsoleVariableSwapperTempl

Source/Developer/FunctionalTesting/Private/AutomationBlueprintFunctionLibrary.cpp, строка 100 · function

```
FConsoleVariableSwapperTempl::FConsoleVariableSwapperTempl(FString InConsoleVariableName)
```

AST · строки 100–104

```
101 Инициализирует — : bModified(false) , ConsoleVariableName(InConsoleVariableName)
103 Пустое тело функции.
```

<a id="sym-946666"></a>

## FConsoleVariableSwapperTempl::Set

Source/Developer/FunctionalTesting/Private/AutomationBlueprintFunctionLibrary.cpp, строка 107 · function

```
void FConsoleVariableSwapperTempl::Set(T Value)
```

AST · строки 107–120

```
109 Объявляет — IConsoleVariable* ConsoleVariable = IConsoleManager::Get().FindConsoleVariable(*ConsoleVariableName);
110 Если (ensure(ConsoleVariable))
112   Если (bModified == false)
114     Записывает в bModified значение true
115     Записывает в OriginalValue значение ConsoleVariable->GetInt()
118   Вызывает ConsoleVariable->AsVariable()->SetWithCurrentPriority(Value)
```

<a id="sym-946667"></a>

## FConsoleVariableSwapperTempl::Set

Source/Developer/FunctionalTesting/Private/AutomationBlueprintFunctionLibrary.cpp, строка 123 · function

```
void FConsoleVariableSwapperTempl::Set(float Value)
```

AST · строки 123–137

```
125 Объявляет — IConsoleVariable* ConsoleVariable = IConsoleManager::Get().FindConsoleVariable(*ConsoleVariableName);
126 Если (ensure(ConsoleVariable))
128   Если (bModified == false)
130     Записывает в bModified значение true
131     Записывает в OriginalValue значение ConsoleVariable->GetFloat()
135   Вызывает ConsoleVariable->AsVariable()->SetWithCurrentPriority(Value)
```

<a id="sym-946668"></a>

## FConsoleVariableSwapperTempl::Restore

Source/Developer/FunctionalTesting/Private/AutomationBlueprintFunctionLibrary.cpp, строка 140 · function

```
void FConsoleVariableSwapperTempl::Restore()
```

AST · строки 140–154

```
142 Если (bModified)
144   Объявляет — IConsoleVariable* ConsoleVariable = IConsoleManager::Get().FindConsoleVariable(*ConsoleVariableName);
145   Если (ensure(ConsoleVariable))
149     Вызывает ConsoleVariable->AsVariable()->SetWithCurrentPriority(OriginalValue)
152   Записывает в bModified значение false
```

<a id="sym-946669"></a>

## FAutomationViewExtension::FAutomationViewExtension

Source/Developer/FunctionalTesting/Private/AutomationBlueprintFunctionLibrary.cpp, строка 159 · function

```
FAutomationViewExtension::FAutomationViewExtension(const FAutoRegister & AutoRegister,UWorld * InWorld,FAutomationScreenshotOptions & InOptions,float InCurrentTimeToSimulate)
```

AST · строки 159–163

```
160 Инициализирует — : FWorldSceneViewExtension(AutoRegister, InWorld) , Options(InOptions)
162 Пустое тело функции.
```

<a id="sym-946670"></a>

## FAutomationViewExtension::SetupView

Source/Developer/FunctionalTesting/Private/AutomationBlueprintFunctionLibrary.cpp, строка 166 · function

```
void FAutomationViewExtension::SetupView(FSceneViewFamily & InViewFamily,FSceneView & InView)
```

AST · строки 166–179

```
167 Пустое тело функции.
```

<a id="sym-946671"></a>

## FAutomationViewExtension::SetupViewFamily

Source/Developer/FunctionalTesting/Private/AutomationBlueprintFunctionLibrary.cpp, строка 181 · function

```
void FAutomationViewExtension::SetupViewFamily(FSceneViewFamily & InViewFamily)
```

AST · строки 181–228

```
183 Если (UAutomationViewSettings* ViewSettings = Options.ViewSettings)
186   Объявляет — FEngineShowFlags& ShowFlags = InViewFamily.EngineShowFlags;
187   Вызывает ShowFlags.SetAntiAliasing(ViewSettings->AntiAliasing)
188   Вызывает ShowFlags.SetMotionBlur(ViewSettings->MotionBlur)
189   Вызывает ShowFlags.SetTemporalAA(ViewSettings->TemporalAA)
190   Вызывает ShowFlags.SetScreenSpaceReflections(ViewSettings->ScreenSpaceReflections)
191   Вызывает ShowFlags.SetScreenSpaceAO(ViewSettings->ScreenSpaceAO)
192   Вызывает ShowFlags.SetDistanceFieldAO(ViewSettings->DistanceFieldAO)
193   Вызывает ShowFlags.SetContactShadows(ViewSettings->ContactShadows)
194   Вызывает ShowFlags.SetEyeAdaptation(ViewSettings->EyeAdaptation)
195   Вызывает ShowFlags.SetBloom(ViewSettings->Bloom)
198 Если (Options.bOverride_OverrideTimeTo)
201   Записывает в InViewFamily.Time значение FGameTime::CreateUndilated(Options.OverrideTimeTo, 0.0f)
204 Если (Options.bDisableNoisyRenderingFeatures)
223 Если (Options.bDisableTonemapping)
```

<a id="sym-946672"></a>

## FAutomationViewExtension::GetPriority

Source/Developer/FunctionalTesting/Private/AutomationBlueprintFunctionLibrary.cpp, строка 231 · function

```
int32 FAutomationViewExtension::GetPriority() const
```

AST · строки 231–231

```
231 Возвращает MIN_int32
```

<a id="sym-946673"></a>

## FAutomationTestScreenshotEnvSetup::FAutomationTestScreenshotEnvSetup

Source/Developer/FunctionalTesting/Private/AutomationBlueprintFunctionLibrary.cpp, строка 237 · function

```
FAutomationTestScreenshotEnvSetup::FAutomationTestScreenshotEnvSetup()
```

AST · строки 237–252

```
238 Инициализирует — : DefaultFeature_AntiAliasing(TEXT("r.AntiAliasingMethod")) , DefaultFeature_AutoExposure(TEXT("r.DefaultFeature.AutoExposure")) , DefaultFeature_MotionBlur(TEXT("r.DefaultFeature.MotionBlur")) , MotionBlurQuality(TEXT("r.MotionBlurQuality")) , ScreenSpaceReflectionQuality(TEXT("r.SSR.Quality")) , EyeAdaptationQuality(TEXT("r.EyeAdaptationQuality")) , ContactShadows(TEXT("r.ContactShadows")) , TonemapperGamma(TEXT("r.TonemapperGamma")) , TonemapperSharpen(TEXT("r.Tonemapper.Sharpen")) , ScreenPercentage(TEXT("r.ScreenPercentage")) , DynamicResTestScreenPercentage(TEXT("r.DynamicRes.TestScreenPercentage")) , DynamicResOperationMode(TEXT("r.DynamicRes.OperationMode")) , SecondaryScreenPercentage(TEXT("r.SecondaryScreenPercentage.GameViewport"))
251 Пустое тело функции.
```

<a id="sym-946674"></a>

## FAutomationTestScreenshotEnvSetup::~FAutomationTestScreenshotEnvSetup

Source/Developer/FunctionalTesting/Private/AutomationBlueprintFunctionLibrary.cpp, строка 254 · function

```
FAutomationTestScreenshotEnvSetup::~FAutomationTestScreenshotEnvSetup()
```

AST · строки 254–256

```
255 Пустое тело функции.
```

<a id="sym-946675"></a>

## FAutomationTestScreenshotEnvSetup::Setup

Source/Developer/FunctionalTesting/Private/AutomationBlueprintFunctionLibrary.cpp, строка 258 · function

```
void FAutomationTestScreenshotEnvSetup::Setup(UWorld * InWorld,FAutomationScreenshotOptions & InOutOptions)
```

AST · строки 258–317

```
260 Вызывает check(IsInGameThread())
262 Записывает в WorldPtr значение InWorld
264 Если (InOutOptions.bDisableNoisyRenderingFeatures)
266   Вызывает DefaultFeature_AntiAliasing.Set(0)
267   Вызывает DefaultFeature_AutoExposure.Set(0)
268   Вызывает DefaultFeature_MotionBlur.Set(0)
269   Вызывает MotionBlurQuality.Set(0)
270   Вызывает ScreenSpaceReflectionQuality.Set(0)
271   Вызывает ContactShadows.Set(0)
272   Вызывает EyeAdaptationQuality.Set(0)
273   Вызывает TonemapperGamma.Set(2.2f)
275 Иначе
275   Если (InOutOptions.bDisableTonemapping)
277     Вызывает EyeAdaptationQuality.Set(0)
278     Вызывает TonemapperGamma.Set(2.2f)
285 Вызывает DynamicResTestScreenPercentage.Set(0)
286 Вызывает DynamicResOperationMode.Set(0)
289 Вызывает GEngine->EmitDynamicResolutionEvent(EDynamicResolutionStateEvent::EndFrame)
290 Вызывает GEngine->EmitDynamicResolutionEvent(EDynamicResolutionStateEvent::BeginFrame)
292 Вызывает ScreenPercentage.Set(100.f)
296 Вызывает SecondaryScreenPercentage.Set(100.f)
298 Вызывает InOutOptions.SetToleranceAmounts(InOutOptions.Tolerance)
300 Объявляет — const float InCurrentTimeToSimulate = 0.0f;
301 Записывает в AutomationViewExtension значение FSceneViewExtensions::NewExtension<FAutomationViewExtension>(InWorld, InOutOptions, InCurrentTimeToSimulate)
304 Если (UGameViewportClient* ViewportClient = AutomationCommon::GetAnyGameViewportClient())
306   Объявляет — static IConsoleVariable* ICVar = IConsoleManager::Get().FindConsoleVariable(FBufferVisualizationData::GetVisualizationTargetConsoleCommandName());
307   Если (ICVar)
309     Если (ViewportClient->GetEngineShowFlags())
311       Вызывает ViewportClient->GetEngineShowFlags()->SetVisualizeBuffer(InOutOptions.VisualizeBuffer == NAME_None ? false : true)
312       Вызывает ViewportClient->GetEngineShowFlags()->SetTonemapper(InOutOptions.VisualizeBuffer == NAME_None ? true : false)
313       Вызывает ICVar->Set(*InOutOptions.VisualizeBuffer.ToString())
```

<a id="sym-946676"></a>

## FAutomationTestScreenshotEnvSetup::Restore

Source/Developer/FunctionalTesting/Private/AutomationBlueprintFunctionLibrary.cpp, строка 319 · function

```
void FAutomationTestScreenshotEnvSetup::Restore()
```

AST · строки 319–352

```
321 Вызывает check(IsInGameThread())
323 Вызывает DefaultFeature_AntiAliasing.Restore()
324 Вызывает DefaultFeature_AutoExposure.Restore()
325 Вызывает DefaultFeature_MotionBlur.Restore()
326 Вызывает MotionBlurQuality.Restore()
327 Вызывает ScreenSpaceReflectionQuality.Restore()
328 Вызывает EyeAdaptationQuality.Restore()
329 Вызывает ContactShadows.Restore()
330 Вызывает TonemapperGamma.Restore()
332 Вызывает ScreenPercentage.Restore()
333 Вызывает DynamicResOperationMode.Restore()
334 Вызывает DynamicResTestScreenPercentage.Restore()
335 Вызывает SecondaryScreenPercentage.Restore()
337 Вызывает AutomationViewExtension.Reset()
339 Если (UGameViewportClient* ViewportClient = AutomationCommon::GetAnyGameViewportClient())
341   Объявляет — static IConsoleVariable* ICVar = IConsoleManager::Get().FindConsoleVariable(FBufferVisualizationData::GetVisualizationTargetConsoleCommandName());
342   Если (ICVar)
344     Если (ViewportClient->GetEngineShowFlags())
346       Вызывает ViewportClient->GetEngineShowFlags()->SetVisualizeBuffer(false)
347       Вызывает ViewportClient->GetEngineShowFlags()->SetTonemapper(true)
348       Вызывает ICVar->Set(TEXT(""))
```

<a id="sym-946677"></a>

## FAutomationScreenshotTaker::FAutomationScreenshotTaker

Source/Developer/FunctionalTesting/Private/AutomationBlueprintFunctionLibrary.cpp, строка 357 · function

```
FAutomationScreenshotTaker::FAutomationScreenshotTaker(UWorld * InWorld,const FString & InScreenShotName,const FString & InNotes,FAutomationScreenshotOptions InOptions)
```

AST с фрагментами · строки 357–396

```
358 Инициализирует — : World(InWorld) , ScreenShotName(InScreenShotName) , Notes(InNotes) , Options(InOptions) , bNeedsViewportSizeRestore(false) , bDeleteQueued(false)
365 Вызывает EnvSetup.Setup(InWorld, Options)
367 Объявляет — UGameViewportClient* GameViewportClient = AutomationCommon::GetAnyGameViewportClient();
368 Если (!FPlatformProperties::HasFixedResolution())
370   Объявляет — FSceneViewport* GameViewport = GameViewportClient ? GameViewportClient->GetGameViewport() : nullptr;
371   Если (GameViewport)
373     Ветка препроцессора — #if WITH_EDITOR
375       Объявляет — UEditorEngine* EditorEngine = Cast<UEditorEngine>(GEngine);
377       Объявляет — const bool bIsPIEViewport = GameViewport->IsPlayInEditorViewport();
378       Объявляет — const bool bIsNewViewport = GameViewportClient->GetWorld() && EditorEngine && EditorEngine->WorldIsPIEInNewViewport(GameViewportClient->GetWorld());
380       Если (!bIsPIEViewport || bIsNewViewport)
380         Операция — 
383     Записывает в ViewportRestoreSize значение GameViewport->GetSize()
384     Объявляет — FIntPoint ScreenshotViewportSize = UAutomationBlueprintFunctionLibrary::GetAutomationScreenshotSize(InOptions);
385     Вызывает GameViewport->SetViewportSize(ScreenshotViewportSize.X, ScreenshotViewportSize.Y)
386     Записывает в bNeedsViewportSizeRestore значение true
391 Вызывает FlushRenderingCommands()
393 Вызывает GameViewportClient->OnScreenshotCaptured().AddRaw(this, &FAutomationScreenshotTaker::GrabScreenShot)
394 Вызывает FWorldDelegates::LevelRemovedFromWorld.AddRaw(this, &FAutomationScreenshotTaker::WorldDestroyed)
395 Вызывает FScreenshotRequest::OnScreenshotRequestProcessed().AddRaw(this, &FAutomationScreenshotTaker::OnScreenshotProcessed)
```

<a id="sym-946678"></a>

## FAutomationScreenshotTaker::~FAutomationScreenshotTaker

Source/Developer/FunctionalTesting/Private/AutomationBlueprintFunctionLibrary.cpp, строка 398 · function

```
FAutomationScreenshotTaker::~FAutomationScreenshotTaker()
```

AST · строки 398–424

```
400 Вызывает FAutomationTestFramework::Get().OnScreenshotCompared.RemoveAll(this)
401 Вызывает FScreenshotRequest::OnScreenshotRequestProcessed().RemoveAll(this)
403 Объявляет — UGameViewportClient* GameViewportClient = AutomationCommon::GetAnyGameViewportClient();
404 Если (GameViewportClient)
407   Вызывает GameViewportClient->OnScreenshotCaptured().RemoveAll(this)
410 Вызывает FWorldDelegates::LevelRemovedFromWorld.RemoveAll(this)
412 Если (!FPlatformProperties::HasFixedResolution() && bNeedsViewportSizeRestore)
414   Если (GameViewportClient)
416     Объявляет — FSceneViewport* GameViewport = GameViewportClient->GetGameViewport();
417     Вызывает GameViewport->SetViewportSize(ViewportRestoreSize.X, ViewportRestoreSize.Y)
421 Вызывает EnvSetup.Restore()
423 Вызывает FAutomationTestFramework::Get().NotifyScreenshotTakenAndCompared()
```

<a id="sym-946679"></a>

## FAutomationScreenshotTaker::DeleteSelfNextFrame

Source/Developer/FunctionalTesting/Private/AutomationBlueprintFunctionLibrary.cpp, строка 426 · function

```
void FAutomationScreenshotTaker::DeleteSelfNextFrame()
```

AST · строки 426–436

```
428 Если (!bDeleteQueued)
430   Вызывает FTSTicker::GetCoreTicker().AddTicker(TEXT("ScreenshotCleanup"), 0.1f, [this](float) { delete this; return false; })
434   Записывает в bDeleteQueued значение true
```

<a id="sym-946680"></a>

## FAutomationScreenshotTaker::DeleteSelfNextFrame::__anon07d6a4060102

Source/Developer/FunctionalTesting/Private/AutomationBlueprintFunctionLibrary.cpp, строка 430 · function

```
FAutomationScreenshotTaker::DeleteSelfNextFrame::__anon07d6a4060102(float)
```

Лямбда AST · строки 430–433

```
430 Захват лямбды — [this]
431 Операция — delete this
432 Возвращает false
```

<a id="sym-946681"></a>

## FAutomationScreenshotTaker::GrabScreenShot

Source/Developer/FunctionalTesting/Private/AutomationBlueprintFunctionLibrary.cpp, строка 438 · function

```
void FAutomationScreenshotTaker::GrabScreenShot(int32 InSizeX,int32 InSizeY,const TArray<FColor> & InImageData)
```

AST · строки 438–475

```
440 Вызывает check(IsInGameThread())
442 Если (World.IsValid())
444   Объявляет — FAutomationScreenshotData Data = UAutomationBlueprintFunctionLibrary::BuildScreenshotData(World.Get(), ScreenShotName, InSizeX, InSizeY);
447   Записывает в Data.bHasComparisonRules значение true
448   Записывает в Data.ToleranceRed значение Options.ToleranceAmount.Red
449   Записывает в Data.ToleranceGreen значение Options.ToleranceAmount.Green
450   Записывает в Data.ToleranceBlue значение Options.ToleranceAmount.Blue
451   Записывает в Data.ToleranceAlpha значение Options.ToleranceAmount.Alpha
452   Записывает в Data.ToleranceMinBrightness значение Options.ToleranceAmount.MinBrightness
453   Записывает в Data.ToleranceMaxBrightness значение Options.ToleranceAmount.MaxBrightness
454   Записывает в Data.bIgnoreAntiAliasing значение Options.bIgnoreAntiAliasing
455   Записывает в Data.bIgnoreColors значение Options.bIgnoreColors
456   Записывает в Data.MaximumLocalError значение Options.MaximumLocalError
457   Записывает в Data.MaximumGlobalError значение Options.MaximumGlobalError
460   Записывает в Data.Notes значение Notes
462   Объявляет — bool bAttemptToCompareShot = FAutomationTestFramework::Get().OnScreenshotCaptured().ExecuteIfBound(InImageData, Data);
464   Вызывает UE_LOGF(AutomationFunctionLibrary, Log, "Screenshot captured as %ls", *Data.ScreenshotPath)
466   Если (GIsAutomationTesting)
468     Вызывает FAutomationTestFramework::Get().OnScreenshotCompared.AddRaw(this, &FAutomationScreenshotTaker::OnComparisonComplete)
469     Вызывает FScreenshotRequest::OnScreenshotRequestProcessed().RemoveAll(this)
470     Завершает вызов без значения
474 Вызывает DeleteSelfNextFrame()
```

<a id="sym-946682"></a>

## FAutomationScreenshotTaker::OnScreenshotProcessed

Source/Developer/FunctionalTesting/Private/AutomationBlueprintFunctionLibrary.cpp, строка 477 · function

```
void FAutomationScreenshotTaker::OnScreenshotProcessed()
```

AST · строки 477–482

```
479 Вызывает UE_LOGF(AutomationFunctionLibrary, Log, "Screenshot processed, but not compared.")
481 Вызывает DeleteSelfNextFrame()
```

<a id="sym-946683"></a>

## FAutomationScreenshotTaker::OnComparisonComplete

Source/Developer/FunctionalTesting/Private/AutomationBlueprintFunctionLibrary.cpp, строка 484 · function

```
void FAutomationScreenshotTaker::OnComparisonComplete(const FAutomationScreenshotCompareResults & CompareResults)
```

AST · строки 484–494

```
486 Вызывает FAutomationTestFramework::Get().OnScreenshotCompared.RemoveAll(this)
488 Если (FAutomationTestBase* CurrentTest = FAutomationTestFramework::Get().GetCurrentTest())
490   Вызывает CurrentTest->AddEvent(CompareResults.ToAutomationEvent())
493 Вызывает DeleteSelfNextFrame()
```

<a id="sym-946684"></a>

## FAutomationScreenshotTaker::WorldDestroyed

Source/Developer/FunctionalTesting/Private/AutomationBlueprintFunctionLibrary.cpp, строка 496 · function

```
void FAutomationScreenshotTaker::WorldDestroyed(ULevel * InLevel,UWorld * InWorld)
```

AST · строки 496–508

```
501 Если (InLevel == nullptr && InWorld == World.Get())
505   Вызывает World.Reset()
506   Вызывает DeleteSelfNextFrame()
```

<a id="sym-946685"></a>

## FAutomationHighResScreenshotGrabber::FAutomationHighResScreenshotGrabber

Source/Developer/FunctionalTesting/Private/AutomationBlueprintFunctionLibrary.cpp, строка 528 · function

```
FAutomationHighResScreenshotGrabber::FAutomationHighResScreenshotGrabber(const FString & InContext,const FString & InScreenShotName,const FString & InNotes,FAutomationScreenshotOptions InOptions)
```

AST · строки 528–536

```
529 Инициализирует — : Context(InContext) , ScreenShotName(InScreenShotName) , Notes(InNotes) , Options(InOptions)
534 Вызывает FScreenshotRequest::OnScreenshotCaptured().AddRaw(this, &FAutomationHighResScreenshotGrabber::GrabScreenShot)
535 Вызывает FWorldDelegates::LevelRemovedFromWorld.AddRaw(this, &FAutomationHighResScreenshotGrabber::WorldDestroyed)
```

<a id="sym-946686"></a>

## FAutomationHighResScreenshotGrabber::~FAutomationHighResScreenshotGrabber

Source/Developer/FunctionalTesting/Private/AutomationBlueprintFunctionLibrary.cpp, строка 538 · function

```
FAutomationHighResScreenshotGrabber::~FAutomationHighResScreenshotGrabber()
```

AST · строки 538–546

```
540 Вызывает FAutomationTestFramework::Get().OnScreenshotCompared.RemoveAll(this)
541 Вызывает FScreenshotRequest::OnScreenshotCaptured().RemoveAll(this)
543 Вызывает FWorldDelegates::LevelRemovedFromWorld.RemoveAll(this)
545 Вызывает FAutomationTestFramework::Get().NotifyScreenshotTakenAndCompared()
```

<a id="sym-946687"></a>

## FAutomationHighResScreenshotGrabber::GrabScreenShot

Source/Developer/FunctionalTesting/Private/AutomationBlueprintFunctionLibrary.cpp, строка 548 · function

```
void FAutomationHighResScreenshotGrabber::GrabScreenShot(int32 InSizeX,int32 InSizeY,const TArray<FColor> & InImageData)
```

AST · строки 548–575

```
550 Вызывает FScreenshotRequest::OnScreenshotCaptured().RemoveAll(this)
552 Объявляет — FAutomationScreenshotData Data = UAutomationBlueprintFunctionLibrary::BuildScreenshotData(Context, ScreenShotName, InSizeX, InSizeY);
555 Записывает в Data.bHasComparisonRules значение true
556 Записывает в Data.ToleranceRed значение Options.ToleranceAmount.Red
557 Записывает в Data.ToleranceGreen значение Options.ToleranceAmount.Green
558 Записывает в Data.ToleranceBlue значение Options.ToleranceAmount.Blue
559 Записывает в Data.ToleranceAlpha значение Options.ToleranceAmount.Alpha
560 Записывает в Data.ToleranceMinBrightness значение Options.ToleranceAmount.MinBrightness
561 Записывает в Data.ToleranceMaxBrightness значение Options.ToleranceAmount.MaxBrightness
562 Записывает в Data.bIgnoreAntiAliasing значение Options.bIgnoreAntiAliasing
563 Записывает в Data.bIgnoreColors значение Options.bIgnoreColors
564 Записывает в Data.MaximumLocalError значение Options.MaximumLocalError
565 Записывает в Data.MaximumGlobalError значение Options.MaximumGlobalError
568 Записывает в Data.Notes значение Notes
570 Объявляет — bool bAttemptToCompareShot = FAutomationTestFramework::Get().OnScreenshotCaptured().ExecuteIfBound(InImageData, Data);
572 Вызывает UE_LOGF(AutomationFunctionLibrary, Log, "Screenshot captured as %ls", *Data.ScreenshotPath)
574 Вызывает FAutomationTestFramework::Get().OnScreenshotCompared.AddRaw(this, &FAutomationHighResScreenshotGrabber::OnComparisonComplete)
```

<a id="sym-946688"></a>

## FAutomationHighResScreenshotGrabber::OnComparisonComplete

Source/Developer/FunctionalTesting/Private/AutomationBlueprintFunctionLibrary.cpp, строка 577 · function

```
void FAutomationHighResScreenshotGrabber::OnComparisonComplete(const FAutomationScreenshotCompareResults & CompareResults)
```

AST · строки 577–587

```
579 Вызывает FAutomationTestFramework::Get().OnScreenshotCompared.RemoveAll(this)
581 Если (FAutomationTestBase* CurrentTest = FAutomationTestFramework::Get().GetCurrentTest())
583   Вызывает CurrentTest->AddEvent(CompareResults.ToAutomationEvent())
586 Операция — delete this
```

<a id="sym-946689"></a>

## FAutomationHighResScreenshotGrabber::WorldDestroyed

Source/Developer/FunctionalTesting/Private/AutomationBlueprintFunctionLibrary.cpp, строка 589 · function

```
void FAutomationHighResScreenshotGrabber::WorldDestroyed(ULevel * InLevel,UWorld * InWorld)
```

AST · строки 589–598

```
594 Если (InLevel == nullptr)
596   Операция — delete this
```

<a id="sym-946690"></a>

## FScreenshotTakenState::FScreenshotTakenState

Source/Developer/FunctionalTesting/Private/AutomationBlueprintFunctionLibrary.cpp, строка 612 · function

```
FScreenshotTakenState::FScreenshotTakenState(bool InNeedGameViewToggle=true,bool InNeedCameraChange=true)
```

AST · строки 612–627

```
613 Инициализирует — : NeedGameViewToggle(InNeedGameViewToggle) , NeedCameraChange(InNeedCameraChange)
616 Если (GIsAutomationTesting)
621   Вызывает FAutomationTestFramework::Get().OnScreenshotCompared.AddRaw(this, &FScreenshotTakenState::OnComparisonComplete)
623 Иначе
625   Вызывает FScreenshotRequest::OnScreenshotRequestProcessed().AddRaw(this, &FScreenshotTakenState::SetDone)
```

<a id="sym-946691"></a>

## FScreenshotTakenState::~FScreenshotTakenState

Source/Developer/FunctionalTesting/Private/AutomationBlueprintFunctionLibrary.cpp, строка 629 · function

```
FScreenshotTakenState::~FScreenshotTakenState()
```

AST · строки 629–639

```
631 Ветка препроцессора — #if WITH_AUTOMATION_TESTS
632   Вызывает FAutomationTestFramework::Get().OnScreenshotCompared.RemoveAll(this)
634 Если (!Done)
636   Вызывает FScreenshotRequest::OnScreenshotRequestProcessed().RemoveAll(this)
637   Вызывает UnlockViewport()
```

<a id="sym-946692"></a>

## FScreenshotTakenState::SetDone

Source/Developer/FunctionalTesting/Private/AutomationBlueprintFunctionLibrary.cpp, строка 641 · function

```
void FScreenshotTakenState::SetDone()
```

AST · строки 641–648

```
643 Вызывает FScreenshotRequest::OnScreenshotRequestProcessed().RemoveAll(this)
645 Вызывает UnlockViewport()
647 Записывает в Done значение true
```

<a id="sym-946693"></a>

## FScreenshotTakenState::OnComparisonComplete

Source/Developer/FunctionalTesting/Private/AutomationBlueprintFunctionLibrary.cpp, строка 650 · function

```
void FScreenshotTakenState::OnComparisonComplete(const FAutomationScreenshotCompareResults & CompareResults)
```

AST · строки 650–654

```
652 Вызывает FAutomationTestFramework::Get().OnScreenshotCompared.RemoveAll(this)
653 Вызывает SetDone()
```

<a id="sym-946694"></a>

## FScreenshotTakenState::UnlockViewport

Source/Developer/FunctionalTesting/Private/AutomationBlueprintFunctionLibrary.cpp, строка 656 · function

```
void FScreenshotTakenState::UnlockViewport()
```

AST · строки 656–689

```
658 Ветка препроцессора — #if WITH_EDITOR
659   Если (FModuleManager::Get().IsModuleLoaded("LevelEditor"))
661     Объявляет — FLevelEditorModule& LevelEditor = FModuleManager::GetModuleChecked<FLevelEditorModule>("LevelEditor");
662     Объявляет — SLevelViewport* LevelViewport = LevelEditor.GetFirstActiveLevelViewport().Get();
663     Если (LevelViewport)
665       Если (NeedGameViewToggle)
667         Если (LevelViewport->IsInGameView())
669           Вызывает LevelViewport->ToggleGameView()
671         Иначе
673           Вызывает UE_LOGF(AutomationFunctionLibrary, Verbose, "Expected to be able to toggle off the Game View mode after the screenshot was taken, but the Viewport was already no longer in that mode or it is not a Perspective.")
676       Если (NeedCameraChange)
678         Объявляет — FLevelEditorViewportClient& LevelViewportClient = LevelViewport->GetLevelViewportClient();
679         Если (LevelViewportClient.IsAnyActorLocked())
681           Вызывает LevelViewportClient.SetActorLock(nullptr)
682           Записывает в LevelViewportClient.bDisableInput значение false
683           Записывает в LevelViewportClient.bEnableFading значение true
```

<a id="sym-946695"></a>

## UAutomationBlueprintFunctionLibrary::UAutomationBlueprintFunctionLibrary

Source/Developer/FunctionalTesting/Private/AutomationBlueprintFunctionLibrary.cpp, строка 697 · function

```
UAutomationBlueprintFunctionLibrary::UAutomationBlueprintFunctionLibrary(const class FObjectInitializer & Initializer)
```

AST · строки 697–700

```
698 Инициализирует — : Super(Initializer)
699 Пустое тело функции.
```

<a id="sym-946696"></a>

## UAutomationBlueprintFunctionLibrary::FinishLoadingBeforeScreenshot

Source/Developer/FunctionalTesting/Private/AutomationBlueprintFunctionLibrary.cpp, строка 702 · function

```
void UAutomationBlueprintFunctionLibrary::FinishLoadingBeforeScreenshot()
```

AST · строки 702–733

```
704 Вызывает FlushAsyncLoading()
706 Объявляет — UWorld* CurrentWorld{ nullptr };
708 Если (UGameEngine* GameEngine = Cast<UGameEngine>(GEngine))
710   Если (UWorld* GameWorld = GameEngine->GetGameWorld())
712     Записывает в CurrentWorld значение GameWorld
713     Вызывает GameWorld->FlushLevelStreaming(EFlushLevelStreamingType::Full)
718 Если (!FPlatformProperties::RequiresCookedData())
720   Вызывает UMaterialInterface::SubmitRemainingJobsForWorld(CurrentWorld)
721   Вызывает FAssetCompilingManager::Get().FinishAllCompilation()
722   Объявляет — IAutomationControllerModule* AutomationControllerModule = FModuleManager::GetModulePtr<IAutomationControllerModule>("AutomationController");
723   Если (AutomationControllerModule != nullptr)
725     Вызывает AutomationControllerModule->GetAutomationController()->ResetAutomationTestTimeout(TEXT("shader compilation"))
730 Вызывает UTexture::ForceUpdateTextureStreaming()
732 Вызывает IStreamingManager::Get().StreamAllResources(0.0f)
```

<a id="sym-946697"></a>

## UAutomationBlueprintFunctionLibrary::GetAutomationScreenshotSize

Source/Developer/FunctionalTesting/Private/AutomationBlueprintFunctionLibrary.cpp, строка 735 · function

```
FIntPoint UAutomationBlueprintFunctionLibrary::GetAutomationScreenshotSize(const FAutomationScreenshotOptions & Options)
```

AST · строки 735–774

```
738 Объявляет — uint32 ResolutionX = 1280;
739 Объявляет — uint32 ResolutionY = 720;
742 Объявляет — UAutomationTestSettings const* AutomationTestSettings = GetDefault<UAutomationTestSettings>();
743 Если (AutomationTestSettings->DefaultScreenshotResolution.GetMin() > 0)
745   Записывает в ResolutionX значение (uint32)AutomationTestSettings->DefaultScreenshotResolution.X
746   Записывает в ResolutionY значение (uint32)AutomationTestSettings->DefaultScreenshotResolution.Y
750 Если (Options.Resolution.GetMin() > 0)
752   Записывает в ResolutionX значение (uint32)Options.Resolution.X
753   Записывает в ResolutionY значение (uint32)Options.Resolution.Y
755 Иначе
759   Объявляет — int32 OverrideWidth = CVarAutomationScreenshotResolutionWidth.GetValueOnGameThread();
760   Объявляет — int32 OverrideHeight = CVarAutomationScreenshotResolutionHeight.GetValueOnGameThread();
762   Если (OverrideWidth > 0)
764     Записывает в ResolutionX значение (uint32)OverrideWidth
767   Если (OverrideHeight > 0)
769     Записывает в ResolutionY значение (uint32)OverrideHeight
773 Возвращает FIntPoint(ResolutionX, ResolutionY)
```

<a id="sym-946698"></a>

## UAutomationBlueprintFunctionLibrary::BuildScreenshotData

Source/Developer/FunctionalTesting/Private/AutomationBlueprintFunctionLibrary.cpp, строка 776 · function

```
FAutomationScreenshotData UAutomationBlueprintFunctionLibrary::BuildScreenshotData(const FString & MapOrContext,const FString & ScreenShotName,int32 Width,int32 Height)
```

AST · строки 776–790

```
778 Объявляет — FString TestName = TEXT("");
779 Если (FAutomationTestFramework::Get().GetCurrentTest())
781   Записывает в TestName значение FAutomationTestFramework::Get().GetCurrentTest()->GetTestFullName()
784 Ветка препроцессора — #if WITH_AUTOMATION_TESTS
785   Объявляет — FAutomationScreenshotData Data = AutomationCommon::BuildScreenshotData(MapOrContext, TestName, ScreenShotName, Width, Height);
786   Возвращает Data
787   Ветка препроцессора — #else
788     Возвращает FAutomationScreenshotData()
```

<a id="sym-946699"></a>

## UAutomationBlueprintFunctionLibrary::BuildScreenshotData

Source/Developer/FunctionalTesting/Private/AutomationBlueprintFunctionLibrary.cpp, строка 792 · function

```
FAutomationScreenshotData UAutomationBlueprintFunctionLibrary::BuildScreenshotData(UWorld * InWorld,const FString & ScreenShotName,int32 Width,int32 Height)
```

AST · строки 792–795

```
794 Возвращает BuildScreenshotData(AutomationCommon::GetWorldContext(InWorld), ScreenShotName, Width, Height)
```

<a id="sym-946700"></a>

## UAutomationBlueprintFunctionLibrary::TakeAutomationScreenshotInternal

Source/Developer/FunctionalTesting/Private/AutomationBlueprintFunctionLibrary.cpp, строка 797 · function

```
bool UAutomationBlueprintFunctionLibrary::TakeAutomationScreenshotInternal(UObject * WorldContextObject,const FString & ScreenShotName,const FString & Notes,FAutomationScreenshotOptions Options)
```

AST · строки 797–807

```
799 Вызывает UAutomationBlueprintFunctionLibrary::FinishLoadingBeforeScreenshot()
801 Ветка препроцессора — #if WITH_AUTOMATION_TESTS
802   Объявляет — FAutomationScreenshotTaker* TempObject = new FAutomationScreenshotTaker(WorldContextObject ? WorldContextObject->GetWorld() : nullptr, ScreenShotName, Notes, Options);
805 Вызывает FScreenshotRequest::RequestScreenshot(false)
806 Возвращает true
```

<a id="sym-946701"></a>

## UAutomationBlueprintFunctionLibrary::TakeAutomationScreenshot

Source/Developer/FunctionalTesting/Private/AutomationBlueprintFunctionLibrary.cpp, строка 809 · function

```
void UAutomationBlueprintFunctionLibrary::TakeAutomationScreenshot(UObject * WorldContextObject,FLatentActionInfo LatentInfo,const FString & InScreenShotName,const FString & Notes,const FAutomationScreenshotOptions & Options)
```

AST · строки 809–832

```
811 Если ( GIsAutomationTesting )
813   Объявляет — FString ScreenShotName = InScreenShotName;
814   Если ( ScreenShotName.IsEmpty() )
816     Записывает в ScreenShotName значение TEXT("Undefined")
817     Вызывает UE_LOGF(AutomationFunctionLibrary, Warning, "Screenshot name is empty. Default name will be used.")
819   Если ( UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull) )
821     Объявляет — FLatentActionManager& LatentActionManager = World->GetLatentActionManager();
822     Если ( LatentActionManager.FindExistingAction<FTakeScreenshotAfterTimeLatentAction>(LatentInfo.CallbackTarget, LatentInfo.UUID) == nullptr )
824       Вызывает LatentActionManager.AddNewAction(LatentInfo.CallbackTarget, LatentInfo.UUID, new FTakeScreenshotAfterTimeLatentAction(LatentInfo, ScreenShotName, Notes, Options))
828 Иначе
830   Вызывает UE_LOGF(AutomationFunctionLibrary, Log, "Screenshot not captured - screenshots are only taken during automation tests")
```

<a id="sym-946702"></a>

## UAutomationBlueprintFunctionLibrary::TakeAutomationScreenshotAtCamera

Source/Developer/FunctionalTesting/Private/AutomationBlueprintFunctionLibrary.cpp, строка 834 · function

```
void UAutomationBlueprintFunctionLibrary::TakeAutomationScreenshotAtCamera(UObject * WorldContextObject,FLatentActionInfo LatentInfo,ACameraActor * Camera,const FString & NameOverride,const FString & Notes,const FAutomationScreenshotOptions & Options)
```

AST · строки 834–877

```
836 Если ( Camera == nullptr )
838   Вызывает FMessageLog("PIE").Error(LOCTEXT("CameraRequired", "A camera is required to TakeAutomationScreenshotAtCamera"))
839   Завершает вызов без значения
842 Объявляет — UGameViewportClient* GameViewportClient = AutomationCommon::GetAnyGameViewportClient();
843 Если (GameViewportClient == nullptr)
845   Вызывает FMessageLog("PIE").Error(LOCTEXT("GameViewportRequired", "No game viewport found in World to TakeAutomationScreenshotAtCamera. Use a delay or change Net mode to Standalone."))
846   Завершает вызов без значения
849 Объявляет — APlayerController* PlayerController = UGameplayStatics::GetPlayerController(GameViewportClient->GetWorld(), 0);
850 Если ( PlayerController == nullptr )
852   Вызывает FMessageLog("PIE").Error(LOCTEXT("PlayerRequired", "A player controller is required to TakeAutomationScreenshotAtCamera"))
853   Завершает вызов без значения
858 Записывает в PlayerController->bAutoManageActiveCameraTarget значение false
859 Вызывает PlayerController->SetViewTarget(Camera, FViewTargetTransitionParams())
860 Объявляет — FString ScreenshotName = Camera->GetName();
862 Если ( !NameOverride.IsEmpty() )
864   Записывает в ScreenshotName значение NameOverride
867 Если ( UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull) )
869   Записывает в ScreenshotName значение FString::Printf(TEXT("%s_%s"), *World->GetName(), *ScreenshotName)
871   Объявляет — FLatentActionManager& LatentActionManager = World->GetLatentActionManager();
872   Если ( LatentActionManager.FindExistingAction<FTakeScreenshotAfterTimeLatentAction>(LatentInfo.CallbackTarget, LatentInfo.UUID) == nullptr )
874     Вызывает LatentActionManager.AddNewAction(LatentInfo.CallbackTarget, LatentInfo.UUID, new FTakeScreenshotAfterTimeLatentAction(LatentInfo, ScreenshotName, Notes, Options))
```

<a id="sym-946703"></a>

## UAutomationBlueprintFunctionLibrary::TakeAutomationScreenshotOfUI_Immediate

Source/Developer/FunctionalTesting/Private/AutomationBlueprintFunctionLibrary.cpp, строка 879 · function

```
bool UAutomationBlueprintFunctionLibrary::TakeAutomationScreenshotOfUI_Immediate(UObject * WorldContextObject,const FString & ScreenShotName,const FAutomationScreenshotOptions & Options)
```

AST · строки 879–935

```
881 Вызывает UAutomationBlueprintFunctionLibrary::FinishLoadingBeforeScreenshot()
883 Если (UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull))
885   Если (UGameViewportClient* GameViewport = WorldContextObject->GetWorld()->GetGameViewport())
887     Объявляет — TSharedPtr<SViewport> Viewport = GameViewport->GetGameViewportWidget();
888     Если (Viewport.IsValid())
890       Объявляет — TArray<FColor> OutColorData;
891       Объявляет — FIntVector OutSize;
892       Если (FSlateApplication::Get().TakeScreenshot(Viewport.ToSharedRef(), OutColorData, OutSize))
894         Ветка препроцессора — #if WITH_AUTOMATION_TESTS
899           Цикл — for (int32 Idx = 0; Idx < OutColorData.Num(); ++Idx)
901             Записывает в OutColorData[Idx].A значение 0xff
905           Объявляет — FAutomationScreenshotTaker* TempObject = new FAutomationScreenshotTaker(World, ScreenShotName, TEXT(""), Options);
907           Объявляет — FAutomationScreenshotData Data = BuildScreenshotData(World->GetName(), ScreenShotName, OutSize.X, OutSize.Y);
910           Записывает в Data.bHasComparisonRules значение true
911           Записывает в Data.ToleranceRed значение Options.ToleranceAmount.Red
912           Записывает в Data.ToleranceGreen значение Options.ToleranceAmount.Green
913           Записывает в Data.ToleranceBlue значение Options.ToleranceAmount.Blue
914           Записывает в Data.ToleranceAlpha значение Options.ToleranceAmount.Alpha
915           Записывает в Data.ToleranceMinBrightness значение Options.ToleranceAmount.MinBrightness
916           Записывает в Data.ToleranceMaxBrightness значение Options.ToleranceAmount.MaxBrightness
917           Записывает в Data.bIgnoreAntiAliasing значение Options.bIgnoreAntiAliasing
918           Записывает в Data.bIgnoreColors значение Options.bIgnoreColors
919           Записывает в Data.MaximumLocalError значение Options.MaximumLocalError
920           Записывает в Data.MaximumGlobalError значение Options.MaximumGlobalError
922           Если (UGameViewportClient* GameViewportClient = AutomationCommon::GetAnyGameViewportClient())
924             Вызывает GameViewportClient->OnScreenshotCaptured().Broadcast(OutSize.X, OutSize.Y, OutColorData)
928         Возвращает true
934 Возвращает false
```

<a id="sym-946704"></a>

## UAutomationBlueprintFunctionLibrary::TakeAutomationScreenshotOfUI

Source/Developer/FunctionalTesting/Private/AutomationBlueprintFunctionLibrary.cpp, строка 937 · function

```
void UAutomationBlueprintFunctionLibrary::TakeAutomationScreenshotOfUI(UObject * WorldContextObject,FLatentActionInfo LatentInfo,const FString & Name,const FAutomationScreenshotOptions & Options)
```

AST · строки 937–947

```
939 Если (TakeAutomationScreenshotOfUI_Immediate(WorldContextObject, Name, Options))
941   Объявляет — FLatentActionManager& LatentActionManager = WorldContextObject->GetWorld()->GetLatentActionManager();
942   Если ( LatentActionManager.FindExistingAction<FTakeScreenshotAfterTimeLatentAction>(LatentInfo.CallbackTarget, LatentInfo.UUID) == nullptr )
944     Вызывает LatentActionManager.AddNewAction(LatentInfo.CallbackTarget, LatentInfo.UUID, new FWaitForScreenshotComparisonLatentAction(LatentInfo))
```

<a id="sym-946705"></a>

## UAutomationBlueprintFunctionLibrary::EnableStatGroup

Source/Developer/FunctionalTesting/Private/AutomationBlueprintFunctionLibrary.cpp, строка 949 · function

```
void UAutomationBlueprintFunctionLibrary::EnableStatGroup(UObject * WorldContextObject,FName GroupName)
```

AST · строки 949–967

```
951 Ветка препроцессора — #if STATS
952   Если (FGameThreadStatsData* StatsData = FLatestGameThreadStatsData::Get().Latest)
954     Объявляет — const FString GroupNameString = FString(TEXT("STATGROUP_")) + GroupName.ToString();
955     Объявляет — const FName GroupNameFull = FName(*GroupNameString, EFindName::FNAME_Find);
956     Если (StatsData->GroupNames.Contains(GroupNameFull))
958       Завершает вызов без значения
962   Если (APlayerController* TargetPC = UGameplayStatics::GetPlayerController(WorldContextObject, 0))
964     Вызывает TargetPC->ConsoleCommand( FString(TEXT("stat ")) + GroupName.ToString() + FString(TEXT(" -nodisplay")), /*bWriteToLog=*/false)
```

<a id="sym-946706"></a>

## UAutomationBlueprintFunctionLibrary::DisableStatGroup

Source/Developer/FunctionalTesting/Private/AutomationBlueprintFunctionLibrary.cpp, строка 969 · function

```
void UAutomationBlueprintFunctionLibrary::DisableStatGroup(UObject * WorldContextObject,FName GroupName)
```

AST · строки 969–988

```
971 Ветка препроцессора — #if STATS
972   Если (FGameThreadStatsData* StatsData = FLatestGameThreadStatsData::Get().Latest)
974     Объявляет — const FString GroupNameString = FString(TEXT("STATGROUP_")) + GroupName.ToString();
975     Объявляет — const FName GroupNameFull = FName(*GroupNameString, EFindName::FNAME_Find);
977     Если (!StatsData->GroupNames.Contains(GroupNameFull))
979       Завершает вызов без значения
983   Если (APlayerController* TargetPC = UGameplayStatics::GetPlayerController(WorldContextObject, 0))
985     Вызывает TargetPC->ConsoleCommand(FString(TEXT("stat ")) + GroupName.ToString() + FString(TEXT(" -nodisplay")), /*bWriteToLog=*/false)
```

<a id="sym-946707"></a>

## HelperGetStat

Source/Developer/FunctionalTesting/Private/AutomationBlueprintFunctionLibrary.cpp, строка 992 · function

```
float HelperGetStat(FName StatName)
```

AST · строки 992–1016

```
994 Если (FGameThreadStatsData* StatsData = FLatestGameThreadStatsData::Get().Latest)
996   Если (const FComplexStatMessage* StatMessage = StatsData->GetStatData(StatName))
998     Если (bCallCount)
1000       Возвращает (float)StatMessage->GetValue_CallCount(ValueType)
1002     Иначе
1004       Возвращает (float)FPlatformTime::ToMilliseconds64(StatMessage->GetValue_Duration(ValueType))
1009 Ветка препроцессора — #if WITH_EDITOR
1010   Объявляет — FText WarningOut = FText::Format(LOCTEXT("StatNotFound", "Could not find stat data for {0}, did you call ToggleStatGroup with enough time to capture data?"), FText::FromName(StatName));
1011   Вызывает FMessageLog("PIE").Warning(WarningOut)
1012   Вызывает UE_LOGF(AutomationFunctionLibrary, Warning, "%ls", *WarningOut.ToString())
1015 Возвращает 0.f
```

<a id="sym-946708"></a>

## UAutomationBlueprintFunctionLibrary::GetStatIncAverage

Source/Developer/FunctionalTesting/Private/AutomationBlueprintFunctionLibrary.cpp, строка 1019 · function

```
float UAutomationBlueprintFunctionLibrary::GetStatIncAverage(FName StatName)
```

AST · строки 1019–1026

```
1021 Ветка препроцессора — #if STATS
1022   Возвращает HelperGetStat<EComplexStatField::IncAve>(StatName)
1023   Ветка препроцессора — #else
1024     Возвращает 0.0f
```

<a id="sym-946709"></a>

## UAutomationBlueprintFunctionLibrary::GetStatIncMax

Source/Developer/FunctionalTesting/Private/AutomationBlueprintFunctionLibrary.cpp, строка 1028 · function

```
float UAutomationBlueprintFunctionLibrary::GetStatIncMax(FName StatName)
```

AST · строки 1028–1035

```
1030 Ветка препроцессора — #if STATS
1031   Возвращает HelperGetStat<EComplexStatField::IncMax>(StatName)
1032   Ветка препроцессора — #else
1033     Возвращает 0.0f
```

<a id="sym-946710"></a>

## UAutomationBlueprintFunctionLibrary::GetStatExcAverage

Source/Developer/FunctionalTesting/Private/AutomationBlueprintFunctionLibrary.cpp, строка 1037 · function

```
float UAutomationBlueprintFunctionLibrary::GetStatExcAverage(FName StatName)
```

AST · строки 1037–1044

```
1039 Ветка препроцессора — #if STATS
1040   Возвращает HelperGetStat<EComplexStatField::ExcAve>(StatName)
1041   Ветка препроцессора — #else
1042     Возвращает 0.0f
```

<a id="sym-946711"></a>

## UAutomationBlueprintFunctionLibrary::GetStatExcMax

Source/Developer/FunctionalTesting/Private/AutomationBlueprintFunctionLibrary.cpp, строка 1046 · function

```
float UAutomationBlueprintFunctionLibrary::GetStatExcMax(FName StatName)
```

AST · строки 1046–1053

```
1048 Ветка препроцессора — #if STATS
1049   Возвращает HelperGetStat<EComplexStatField::ExcMax>(StatName)
1050   Ветка препроцессора — #else
1051     Возвращает 0.0f
```

<a id="sym-946712"></a>

## UAutomationBlueprintFunctionLibrary::GetStatCallCount

Source/Developer/FunctionalTesting/Private/AutomationBlueprintFunctionLibrary.cpp, строка 1055 · function

```
float UAutomationBlueprintFunctionLibrary::GetStatCallCount(FName StatName)
```

AST · строки 1055–1062

```
1057 Ветка препроцессора — #if STATS
1058   Возвращает HelperGetStat<EComplexStatField::IncAve, /*bCallCount=*/true>(StatName)
1059   Ветка препроцессора — #else
1060     Возвращает 0.0f
```

<a id="sym-946713"></a>

## UAutomationBlueprintFunctionLibrary::AreAutomatedTestsRunning

Source/Developer/FunctionalTesting/Private/AutomationBlueprintFunctionLibrary.cpp, строка 1064 · function

```
bool UAutomationBlueprintFunctionLibrary::AreAutomatedTestsRunning()
```

AST · строки 1064–1067

```
1066 Возвращает GIsAutomationTesting
```

<a id="sym-946714"></a>

## FWaitForLoadingToFinish::FWaitForLoadingToFinish

Source/Developer/FunctionalTesting/Private/AutomationBlueprintFunctionLibrary.cpp, строка 1072 · function

```
FWaitForLoadingToFinish::FWaitForLoadingToFinish(const FLatentActionInfo & LatentInfo,UObject * InWorldContextObject,const FAutomationWaitForLoadingOptions & InOptions)
```

AST · строки 1072–1092

```
1073 Инициализирует — : ExecutionFunction(LatentInfo.ExecutionFunction) , OutputLink(LatentInfo.Linkage) , CallbackTarget(LatentInfo.CallbackTarget) , WorldPtr(InWorldContextObject ? InWorldContextObject->GetWorld() : nullptr) , Options(InOptions)
1079 Вызывает UAutomationBlueprintFunctionLibrary::FinishLoadingBeforeScreenshot()
1081 Записывает в WaitingFrames значение 0
1082 Записывает в LastLoadTime значение FPlatformTime::Seconds()
1084 Если (Options.WaitForReplicationToSettle)
1086   Если (UWorld* MyWorld = GetWorld())
1088     Объявляет — FOnActorSpawned::FDelegate ActorSpawnedDelegate = FOnActorSpawned::FDelegate::CreateRaw(this, &FWaitForLoadingToFinish::OnActorSpawned);
1089     Записывает в ActorSpawnedDelegateHandle значение MyWorld->AddOnActorSpawnedHandler(ActorSpawnedDelegate)
```

<a id="sym-946715"></a>

## FWaitForLoadingToFinish::~FWaitForLoadingToFinish

Source/Developer/FunctionalTesting/Private/AutomationBlueprintFunctionLibrary.cpp, строка 1094 · function

```
FWaitForLoadingToFinish::~FWaitForLoadingToFinish()
```

AST · строки 1094–1100

```
1096 Если (UWorld* MyWorld = GetWorld())
1098   Вызывает MyWorld->RemoveOnActorSpawnedHandler(ActorSpawnedDelegateHandle)
```

<a id="sym-946716"></a>

## FWaitForLoadingToFinish::GetWorld

Source/Developer/FunctionalTesting/Private/AutomationBlueprintFunctionLibrary.cpp, строка 1102 · function

```
UWorld * FWaitForLoadingToFinish::GetWorld()
```

AST · строки 1102–1117

```
1104 Если (UWorld* World = WorldPtr.Get())
1106   Возвращает World
1108 Иначе
1110   Если (UGameEngine* GameEngine = Cast<UGameEngine>(GEngine))
1112     Возвращает GameEngine->GetGameWorld()
1116 Возвращает nullptr
```

<a id="sym-946717"></a>

## FWaitForLoadingToFinish::OnActorSpawned

Source/Developer/FunctionalTesting/Private/AutomationBlueprintFunctionLibrary.cpp, строка 1119 · function

```
void FWaitForLoadingToFinish::OnActorSpawned(AActor * SpawnedActor)
```

AST · строки 1119–1125

```
1121 Если (SpawnedActor->GetLocalRole() != ROLE_Authority)
1123   Записывает в bActorReplicationDetected значение true
```

<a id="sym-946718"></a>

## FWaitForLoadingToFinish::AnyLevelStreaming

Source/Developer/FunctionalTesting/Private/AutomationBlueprintFunctionLibrary.cpp, строка 1127 · function

```
bool FWaitForLoadingToFinish::AnyLevelStreaming()
```

AST · строки 1127–1146

```
1130 Если (UWorld* World = GetWorld())
1132   Перебор — for (ULevelStreaming* LevelStreaming : World->GetStreamingLevels())
1135     Если (LevelStreaming)
1137       Если (LevelStreaming->HasLoadRequestPending())
1139         Возвращает true
1145 Возвращает false
```

<a id="sym-946719"></a>

## FWaitForLoadingToFinish::UpdateOperation

Source/Developer/FunctionalTesting/Private/AutomationBlueprintFunctionLibrary.cpp, строка 1148 · function

```
void FWaitForLoadingToFinish::UpdateOperation(FLatentResponse & Response)
```

AST · строки 1148–1183

```
1150 Объявляет — bool bResetWaiting = false;
1152 Если (IsAsyncLoading())
1154   Записывает в bResetWaiting значение true
1156 Иначе
1156   Если (AnyLevelStreaming())
1158     Записывает в bResetWaiting значение true
1160   Иначе
1160     Если (bActorReplicationDetected)
1162       Записывает в bResetWaiting значение true
1163       Записывает в bActorReplicationDetected значение false
1166 Если (bResetWaiting)
1168   Записывает в WaitingFrames значение 0
1169   Записывает в LastLoadTime значение FPlatformTime::Seconds()
1171 Иначе
1173   Операция — WaitingFrames++
1176 Объявляет — const double WaitingTime = (FPlatformTime::Seconds() - LastLoadTime);
1179 Если (WaitingFrames > 60 && WaitingTime > 5)
1181   Вызывает Response.FinishAndTriggerIf(true, ExecutionFunction, OutputLink, CallbackTarget)
```

<a id="sym-946720"></a>

## FWaitForLoadingToFinish::GetDescription

Source/Developer/FunctionalTesting/Private/AutomationBlueprintFunctionLibrary.cpp, строка 1187 · function

```
FString FWaitForLoadingToFinish::GetDescription() const
```

Возвращает результат TEXT с аргументами "Waiting For Loading". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1187–1190

```
1189 Возвращает TEXT("Waiting For Loading")
```

<a id="sym-946721"></a>

## UAutomationBlueprintFunctionLibrary::AutomationWaitForLoading

Source/Developer/FunctionalTesting/Private/AutomationBlueprintFunctionLibrary.cpp, строка 1211 · function

```
void UAutomationBlueprintFunctionLibrary::AutomationWaitForLoading(UObject * WorldContextObject,FLatentActionInfo LatentInfo,FAutomationWaitForLoadingOptions Options)
```

AST · строки 1211–1221

```
1213 Если (UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull))
1215   Объявляет — FLatentActionManager& LatentActionManager = World->GetLatentActionManager();
1216   Если (LatentActionManager.FindExistingAction<FWaitForLoadingToFinish>(LatentInfo.CallbackTarget, LatentInfo.UUID) == nullptr)
1218     Вызывает LatentActionManager.AddNewAction(LatentInfo.CallbackTarget, LatentInfo.UUID, new FWaitForLoadingToFinish(LatentInfo, WorldContextObject, Options))
```

<a id="sym-946722"></a>

## UAutomationBlueprintFunctionLibrary::TakeHighResScreenshot

Source/Developer/FunctionalTesting/Private/AutomationBlueprintFunctionLibrary.cpp, строка 1223 · function

```
UAutomationEditorTask * UAutomationBlueprintFunctionLibrary::TakeHighResScreenshot(int32 ResX,int32 ResY,FString Filename,ACameraActor * Camera,bool bMaskEnabled,bool bCaptureHDR,EComparisonTolerance ComparisonTolerance,FString ComparisonNotes,float Delay,bool bForceGameView)
```

AST · строки 1223–1290

```
1225 Объявляет — UAutomationEditorTask* Task = NewObject<UAutomationEditorTask>();
1226 Объявляет — FGCObjectScopeGuard TaskGuard(Task);
1228 Ветка препроцессора — #if WITH_EDITOR
1229   Если (FModuleManager::Get().IsModuleLoaded("LevelEditor"))
1231     Если (uint32(ResX) <= GetMax2DTextureDimension() && uint32(ResY) <= GetMax2DTextureDimension())
1233       Объявляет — FLevelEditorModule& LevelEditor = FModuleManager::GetModuleChecked<FLevelEditorModule>("LevelEditor");
1234       Объявляет — SLevelViewport* LevelViewport = LevelEditor.GetFirstActiveLevelViewport().Get();
1235       Объявляет — bool bNeedGameViewToggle = bForceGameView && !LevelViewport->IsInGameView();
1236       Если (bNeedGameViewToggle)
1238         Вызывает LevelViewport->ToggleGameView()
1242       Объявляет — bool bNeedCameraChange = Camera != nullptr;
1243       Если (bNeedCameraChange)
1245         Объявляет — FLevelEditorViewportClient& LevelViewportClient = LevelViewport->GetLevelViewportClient();
1248         Вызывает LevelViewportClient.SetActorLock(Camera)
1249         Вызывает LevelViewportClient.UpdateViewForLockedActor()
1250         Записывает в LevelViewportClient.bDisableInput значение true
1251         Записывает в LevelViewportClient.bEnableFading значение false
1254       Вызывает FinishLoadingBeforeScreenshot()
1256       Вызывает Task->BindTask(MakeUnique<FScreenshotTakenState>(bNeedGameViewToggle, bNeedCameraChange))
1259       Вызывает FTSTicker::GetCoreTicker().AddTicker(TEXT("ScreenshotDelay"), Delay, [LevelViewport, ComparisonTolerance, ComparisonNotes, Filename, ResX, ResY, bMaskEnabled, bCaptureHDR](float) { FHighResScreenshotConfig& HighResScreenshotConfig = GetHighResScreenshotConfig(); HighResScreenshotConfig.SetResolution(ResX, ResY); HighResScreenshotConfig.SetFilename(Filename); HighResScreenshotConfig.SetMaskEnabled(bMaskEnabled); HighResScreenshotConfig.SetHDRCapture(bCaptureHDR); LevelViewport->GetActiveViewport()->TakeHighResScreenShot(); #if WITH_AUTOMATION_TESTS if (GIsAutomationTesting) { if (FAutomationTestBase* CurrentTest = FAutomationTestFramework::Get().GetCurrentTest()) { FString Context = CurrentTest->GetTestContext(); if (Context.IsEmpty()) { Context = CurrentTest->GetTestName(); } FAutomationScreenshotOptions ComparisonOptions = FAutomationScreenshotOptions(ComparisonTolerance); FAutomationHighResScreenshotGrabber* TempObject = new FAutomationHighResScreenshotGrabber(Context, Filename, ComparisonNotes, ComparisonOptions); } //-V773 } #endif return false; } )
1283       Возвращает Task
1286     Вызывает UE_LOGF(AutomationFunctionLibrary, Error, "Screenshot size exceeds the maximum allowed texture size (%d x %d)", GetMax2DTextureDimension(), GetMax2DTextureDimension())
1289 Возвращает Task
```

<a id="sym-946723"></a>

## UAutomationBlueprintFunctionLibrary::TakeHighResScreenshot::__anon07d6a4060202

Source/Developer/FunctionalTesting/Private/AutomationBlueprintFunctionLibrary.cpp, строка 1259 · function

```
UAutomationBlueprintFunctionLibrary::TakeHighResScreenshot::__anon07d6a4060202(float)
```

Лямбда AST · строки 1259–1280

```
1259 Захват лямбды — [LevelViewport, ComparisonTolerance, ComparisonNotes, Filename, ResX, ResY, bMaskEnabled, bCaptureHDR]
1260 Объявляет — FHighResScreenshotConfig& HighResScreenshotConfig = GetHighResScreenshotConfig();
1261 Вызывает HighResScreenshotConfig.SetResolution(ResX, ResY)
1262 Вызывает HighResScreenshotConfig.SetFilename(Filename)
1263 Вызывает HighResScreenshotConfig.SetMaskEnabled(bMaskEnabled)
1264 Вызывает HighResScreenshotConfig.SetHDRCapture(bCaptureHDR)
1266 Вызывает LevelViewport->GetActiveViewport()->TakeHighResScreenShot()
1267 Ветка препроцессора — #if WITH_AUTOMATION_TESTS
1268   Если (GIsAutomationTesting)
1270     Если (FAutomationTestBase* CurrentTest = FAutomationTestFramework::Get().GetCurrentTest())
1272       Объявляет — FString Context = CurrentTest->GetTestContext();
1273       Если (Context.IsEmpty())
1273         Записывает в Context значение CurrentTest->GetTestName()
1274       Объявляет — FAutomationScreenshotOptions ComparisonOptions = FAutomationScreenshotOptions(ComparisonTolerance);
1275       Объявляет — FAutomationHighResScreenshotGrabber* TempObject = new FAutomationHighResScreenshotGrabber(Context, Filename, ComparisonNotes, ComparisonOptions);
1279 Возвращает false
```

<a id="sym-946724"></a>

## UAutomationBlueprintFunctionLibrary::CompareImageAgainstReference

Source/Developer/FunctionalTesting/Private/AutomationBlueprintFunctionLibrary.cpp, строка 1292 · function

```
bool UAutomationBlueprintFunctionLibrary::CompareImageAgainstReference(FString InImagePath,FString ComparisonName,EComparisonTolerance InTolerance,FString InNotes,UObject * WorldContextObject)
```

AST · строки 1292–1362

```
1294 Ветка препроцессора — #if WITH_AUTOMATION_TESTS
1295   Если (GIsAutomationTesting)
1297     Объявляет — const FString ImageExtension = FPaths::GetExtension(InImagePath);
1298     Объявляет — const EImageFormat ImageFormat = ImageWrapperHelper::GetImageFormat(ImageExtension);
1300     Объявляет — IImageWrapperModule& ImageWrapperModule = FModuleManager::GetModuleChecked<IImageWrapperModule>(FName("ImageWrapper"));
1301     Объявляет — TSharedPtr<IImageWrapper> ImageReader = ImageWrapperModule.CreateImageWrapper(ImageFormat);
1302     Если (!ImageReader.IsValid())
1304       Вызывает UE_LOGF(AutomationFunctionLibrary, Error, "Unable to locate image processor for %ls file format", *ImageExtension)
1305       Возвращает false
1308     Объявляет — TArray64<uint8> ImageData;
1309     Объявляет — const bool OpenSuccess = FFileHelper::LoadFileToArray(ImageData, *InImagePath);
1311     Если (!OpenSuccess)
1313       Вызывает UE_LOGF(AutomationFunctionLibrary, Error, "Unable to read image %ls", *InImagePath)
1314       Возвращает false
1317     Если (!ImageReader->SetCompressed(ImageData.GetData(), ImageData.Num()))
1319       Вызывает UE_LOGF(AutomationFunctionLibrary, Error, "Unable to parse image %ls", *InImagePath)
1320       Возвращает false
1323     Если (ImageReader->GetBitDepth() != 8)
1325       Вызывает UE_LOGF(AutomationFunctionLibrary, Error, "Automation can only compare 8bit depth channel. %ls has %dbit per channel.", *InImagePath, ImageReader->GetBitDepth())
1326       Возвращает false
1329     Объявляет — const int32 Width = ImageReader->GetWidth();
1330     Объявляет — const int32 Height = ImageReader->GetHeight();
1331     Объявляет — TArray<FColor> ImageDataDecompressed;
1332     Вызывает ImageDataDecompressed.SetNum(Width * Height)
1334     Если (!ImageReader->GetRaw(ERGBFormat::BGRA, 8, TArrayView64<uint8>((uint8*)ImageDataDecompressed.GetData(), ImageDataDecompressed.Num() * 4)))
1336       Вызывает UE_LOGF(AutomationFunctionLibrary, Error, "Unable to decompress image %ls", *InImagePath)
1337       Возвращает false
1340     Если (ComparisonName.IsEmpty())
1342       Записывает в ComparisonName значение FPaths::GetBaseFilename(InImagePath)
1345     Объявляет — FString Context = TEXT("");
1346     Если (FFunctionalTestBase::IsFunctionalTestRunning() && WorldContextObject != nullptr)
1350       Объявляет — UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
1351       Записывает в Context значение World != nullptr ? World->GetName() : TEXT("UnknownMap")
1352       Обновляет Context операцией += с TEXT(".") + FFunctionalTestBase::GetRunningTestName()
1355     Вызывает RequestImageComparison(ComparisonName, Width, Height, ImageDataDecompressed, (EAutomationComparisonToleranceLevel)InTolerance, Context, InNotes)
1357     Возвращает true
1360 Вызывает UE_LOGF(AutomationFunctionLibrary, Warning, "Can compare image only during test automation.")
1361 Возвращает false
```

<a id="sym-946725"></a>

## UAutomationBlueprintFunctionLibrary::AddTestTelemetryData

Source/Developer/FunctionalTesting/Private/AutomationBlueprintFunctionLibrary.cpp, строка 1364 · function

```
void UAutomationBlueprintFunctionLibrary::AddTestTelemetryData(FString DataPoint,float Measurement,FString Context)
```

AST · строки 1364–1373

```
1366 Если (GIsAutomationTesting)
1368   Если (FAutomationTestBase* CurrentTest = FAutomationTestFramework::Get().GetCurrentTest())
1370     Вызывает CurrentTest->AddTelemetryData(DataPoint, Measurement, Context)
```

<a id="sym-946726"></a>

## UAutomationBlueprintFunctionLibrary::SetTestTelemetryStorage

Source/Developer/FunctionalTesting/Private/AutomationBlueprintFunctionLibrary.cpp, строка 1375 · function

```
void UAutomationBlueprintFunctionLibrary::SetTestTelemetryStorage(FString StorageName)
```

AST · строки 1375–1384

```
1377 Если (GIsAutomationTesting)
1379   Если (FAutomationTestBase* CurrentTest = FAutomationTestFramework::Get().GetCurrentTest())
1381     Вызывает CurrentTest->SetTelemetryStorage(StorageName)
```

<a id="sym-946727"></a>

## UAutomationBlueprintFunctionLibrary::GetDefaultScreenshotOptionsForGameplay

Source/Developer/FunctionalTesting/Private/AutomationBlueprintFunctionLibrary.cpp, строка 1386 · function

```
FAutomationScreenshotOptions UAutomationBlueprintFunctionLibrary::GetDefaultScreenshotOptionsForGameplay(EComparisonTolerance Tolerance,float Delay)
```

AST · строки 1386–1396

```
1388 Объявляет — FAutomationScreenshotOptions Options;
1389 Записывает в Options.Delay значение Delay
1390 Записывает в Options.Tolerance значение Tolerance
1391 Записывает в Options.bDisableNoisyRenderingFeatures значение true
1392 Записывает в Options.bIgnoreAntiAliasing значение true
1393 Вызывает Options.SetToleranceAmounts(Tolerance)
1395 Возвращает Options
```

<a id="sym-946728"></a>

## UAutomationBlueprintFunctionLibrary::GetDefaultScreenshotOptionsForRendering

Source/Developer/FunctionalTesting/Private/AutomationBlueprintFunctionLibrary.cpp, строка 1398 · function

```
FAutomationScreenshotOptions UAutomationBlueprintFunctionLibrary::GetDefaultScreenshotOptionsForRendering(EComparisonTolerance Tolerance,float Delay)
```

AST · строки 1398–1408

```
1400 Объявляет — FAutomationScreenshotOptions Options;
1401 Записывает в Options.Delay значение Delay
1402 Записывает в Options.Tolerance значение Tolerance
1403 Записывает в Options.bDisableNoisyRenderingFeatures значение true
1404 Записывает в Options.bIgnoreAntiAliasing значение true
1405 Вызывает Options.SetToleranceAmounts(Tolerance)
1407 Возвращает Options
```

<a id="sym-946729"></a>

## UAutomationBlueprintFunctionLibrary::AddExpectedLogError

Source/Developer/FunctionalTesting/Private/AutomationBlueprintFunctionLibrary.cpp, строка 1410 · function

```
void UAutomationBlueprintFunctionLibrary::AddExpectedLogError(FString ExpectedPatternString,int32 Occurrences,bool ExactMatch,bool IsRegex)
```

AST · строки 1410–1416

```
1412 Если (FAutomationTestBase* CurrentTest = FAutomationTestFramework::Get().GetCurrentTest())
1414   Вызывает CurrentTest->AddExpectedError(ExpectedPatternString, ExactMatch? EAutomationExpectedErrorFlags::Exact:EAutomationExpectedErrorFlags::Contains, Occurrences, IsRegex)
```

<a id="sym-946730"></a>

## UAutomationBlueprintFunctionLibrary::AddExpectedPlainLogError

Source/Developer/FunctionalTesting/Private/AutomationBlueprintFunctionLibrary.cpp, строка 1418 · function

```
void UAutomationBlueprintFunctionLibrary::AddExpectedPlainLogError(FString ExpectedString,int32 Occurrences,bool ExactMatch)
```

AST · строки 1418–1424

```
1420 Если (FAutomationTestBase* CurrentTest = FAutomationTestFramework::Get().GetCurrentTest())
1422   Вызывает CurrentTest->AddExpectedErrorPlain(ExpectedString, ExactMatch ? EAutomationExpectedErrorFlags::Exact : EAutomationExpectedErrorFlags::Contains, Occurrences)
```

<a id="sym-946731"></a>

## UAutomationBlueprintFunctionLibrary::AddExpectedLogMessage

Source/Developer/FunctionalTesting/Private/AutomationBlueprintFunctionLibrary.cpp, строка 1426 · function

```
void UAutomationBlueprintFunctionLibrary::AddExpectedLogMessage(FString ExpectedPatternString,int32 Occurrences,bool ExactMatch,bool IsRegex)
```

AST · строки 1426–1432

```
1428 Если (FAutomationTestBase* CurrentTest = FAutomationTestFramework::Get().GetCurrentTest())
1430   Вызывает CurrentTest->AddExpectedMessage(ExpectedPatternString, ExactMatch ? EAutomationExpectedErrorFlags::Exact : EAutomationExpectedErrorFlags::Contains, Occurrences, IsRegex)
```

<a id="sym-946732"></a>

## UAutomationBlueprintFunctionLibrary::AddExpectedPlainLogMessage

Source/Developer/FunctionalTesting/Private/AutomationBlueprintFunctionLibrary.cpp, строка 1434 · function

```
void UAutomationBlueprintFunctionLibrary::AddExpectedPlainLogMessage(FString ExpectedString,int32 Occurrences,bool ExactMatch)
```

AST · строки 1434–1440

```
1436 Если (FAutomationTestBase* CurrentTest = FAutomationTestFramework::Get().GetCurrentTest())
1438   Вызывает CurrentTest->AddExpectedMessagePlain(ExpectedString, ExactMatch ? EAutomationExpectedErrorFlags::Exact : EAutomationExpectedErrorFlags::Contains, Occurrences)
```

<a id="sym-946733"></a>

## UAutomationBlueprintFunctionLibrary::SetScalabilityQualityLevelRelativeToMax

Source/Developer/FunctionalTesting/Private/AutomationBlueprintFunctionLibrary.cpp, строка 1442 · function

```
void UAutomationBlueprintFunctionLibrary::SetScalabilityQualityLevelRelativeToMax(UObject * WorldContextObject,int32 Value)
```

AST · строки 1442–1447

```
1444 Объявляет — Scalability::FQualityLevels Quality;
1445 Вызывает Quality.SetFromSingleQualityLevelRelativeToMax(Value)
1446 Вызывает Scalability::SetQualityLevels(Quality, true)
```

<a id="sym-946734"></a>

## UAutomationBlueprintFunctionLibrary::SetScalabilityQualityToEpic

Source/Developer/FunctionalTesting/Private/AutomationBlueprintFunctionLibrary.cpp, строка 1449 · function

```
void UAutomationBlueprintFunctionLibrary::SetScalabilityQualityToEpic(UObject * WorldContextObject)
```

AST · строки 1449–1454

```
1451 Объявляет — Scalability::FQualityLevels Quality;
1452 Вызывает Quality.SetFromSingleQualityLevelRelativeToMax(0)
1453 Вызывает Scalability::SetQualityLevels(Quality, true)
```

<a id="sym-946735"></a>

## UAutomationBlueprintFunctionLibrary::SetScalabilityQualityToLow

Source/Developer/FunctionalTesting/Private/AutomationBlueprintFunctionLibrary.cpp, строка 1456 · function

```
void UAutomationBlueprintFunctionLibrary::SetScalabilityQualityToLow(UObject * WorldContextObject)
```

AST · строки 1456–1461

```
1458 Объявляет — Scalability::FQualityLevels Quality;
1459 Вызывает Quality.SetFromSingleQualityLevel(0)
1460 Вызывает Scalability::SetQualityLevels(Quality, true)
```

<a id="sym-946736"></a>

## UAutomationBlueprintFunctionLibrary::SetEditorViewportViewMode

Source/Developer/FunctionalTesting/Private/AutomationBlueprintFunctionLibrary.cpp, строка 1463 · function

```
void UAutomationBlueprintFunctionLibrary::SetEditorViewportViewMode(EViewModeIndex Index)
```

AST · строки 1463–1482

```
1465 Ветка препроцессора — #if WITH_EDITOR
1466   Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>("LevelEditor");
1468   Если (TSharedPtr<ILevelEditor> LevelEditor = LevelEditorModule.GetFirstLevelEditor())
1470     Перебор — for (TSharedPtr<SLevelViewport> LevelViewport : LevelEditor->GetViewports())
1472       Если (LevelViewport.IsValid())
1474         Если (TSharedPtr<FEditorViewportClient> Viewport = LevelViewport->GetViewportClient())
1476           Вызывает Viewport->SetViewMode(Index)
```

<a id="sym-946737"></a>

## UAutomationBlueprintFunctionLibrary::SetEditorActiveViewportViewMode

Source/Developer/FunctionalTesting/Private/AutomationBlueprintFunctionLibrary.cpp, строка 1484 · function

```
void UAutomationBlueprintFunctionLibrary::SetEditorActiveViewportViewMode(EViewModeIndex Index)
```

AST · строки 1484–1496

```
1486 Ветка препроцессора — #if WITH_EDITOR
1487   Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>("LevelEditor");
1488   Если (SLevelViewport* LevelViewport = LevelEditorModule.GetFirstActiveLevelViewport().Get())
1490     Если (TSharedPtr<FEditorViewportClient> Viewport = LevelViewport->GetViewportClient())
1492       Вызывает Viewport->SetViewMode(Index)
```

<a id="sym-946738"></a>

## UAutomationBlueprintFunctionLibrary::GetEditorActiveViewportViewMode

Source/Developer/FunctionalTesting/Private/AutomationBlueprintFunctionLibrary.cpp, строка 1498 · function

```
EViewModeIndex UAutomationBlueprintFunctionLibrary::GetEditorActiveViewportViewMode()
```

AST · строки 1498–1511

```
1500 Ветка препроцессора — #if WITH_EDITOR
1501   Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>("LevelEditor");
1502   Если (SLevelViewport* LevelViewport = LevelEditorModule.GetFirstActiveLevelViewport().Get())
1504     Если (TSharedPtr<FEditorViewportClient> Viewport = LevelViewport->GetViewportClient())
1506       Возвращает Viewport->GetViewMode()
1510 Возвращает EViewModeIndex::VMI_Unknown
```

<a id="sym-946739"></a>

## UAutomationBlueprintFunctionLibrary::SetEditorActiveViewportWireframeOpacity

Source/Developer/FunctionalTesting/Private/AutomationBlueprintFunctionLibrary.cpp, строка 1513 · function

```
void UAutomationBlueprintFunctionLibrary::SetEditorActiveViewportWireframeOpacity(float Opacity)
```

AST · строки 1513–1525

```
1515 Ветка препроцессора — #if WITH_EDITOR
1516   Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>("LevelEditor");
1517   Если (SLevelViewport* LevelViewport = LevelEditorModule.GetFirstActiveLevelViewport().Get())
1519     Если (TSharedPtr<FEditorViewportClient> Viewport = LevelViewport->GetViewportClient())
1521       Записывает в Viewport->WireframeOpacity значение Opacity
```

<a id="sym-946740"></a>

## UAutomationBlueprintFunctionLibrary::GetEditorActiveViewportWireframeOpacity

Source/Developer/FunctionalTesting/Private/AutomationBlueprintFunctionLibrary.cpp, строка 1527 · function

```
float UAutomationBlueprintFunctionLibrary::GetEditorActiveViewportWireframeOpacity()
```

AST · строки 1527–1540

```
1529 Ветка препроцессора — #if WITH_EDITOR
1530   Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>("LevelEditor");
1531   Если (SLevelViewport* LevelViewport = LevelEditorModule.GetFirstActiveLevelViewport().Get())
1533     Если (TSharedPtr<FEditorViewportClient> Viewport = LevelViewport->GetViewportClient())
1535       Возвращает Viewport->WireframeOpacity
1539 Возвращает 0.0f
```

<a id="sym-946741"></a>

## UAutomationBlueprintFunctionLibrary::SetEditorViewportVisualizeBuffer

Source/Developer/FunctionalTesting/Private/AutomationBlueprintFunctionLibrary.cpp, строка 1542 · function

```
void UAutomationBlueprintFunctionLibrary::SetEditorViewportVisualizeBuffer(FName BufferName)
```

AST · строки 1542–1561

```
1544 Ветка препроцессора — #if WITH_EDITOR
1545   Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>("LevelEditor");
1547   Если (TSharedPtr<ILevelEditor> LevelEditor = LevelEditorModule.GetFirstLevelEditor())
1549     Перебор — for (TSharedPtr<SLevelViewport> LevelViewport : LevelEditor->GetViewports())
1551       Если (LevelViewport.IsValid())
1553         Если (TSharedPtr<FEditorViewportClient> Viewport = LevelViewport->GetViewportClient())
1555           Вызывает Viewport->ChangeBufferVisualizationMode(BufferName)
```

<a id="sym-946742"></a>

## UAutomationBlueprintFunctionLibrary::AddTestInfo

Source/Developer/FunctionalTesting/Private/AutomationBlueprintFunctionLibrary.cpp, строка 1563 · function

```
void UAutomationBlueprintFunctionLibrary::AddTestInfo(const FString & InLogItem)
```

AST · строки 1563–1569

```
1565 Если (FAutomationTestBase* CurrentTest = FAutomationTestFramework::Get().GetCurrentTest())
1567   Вызывает CurrentTest->AddInfo(InLogItem)
```

<a id="sym-946743"></a>

## UAutomationBlueprintFunctionLibrary::AddTestWarning

Source/Developer/FunctionalTesting/Private/AutomationBlueprintFunctionLibrary.cpp, строка 1571 · function

```
void UAutomationBlueprintFunctionLibrary::AddTestWarning(const FString & InLogItem)
```

AST · строки 1571–1577

```
1573 Если (FAutomationTestBase* CurrentTest = FAutomationTestFramework::Get().GetCurrentTest())
1575   Вызывает CurrentTest->AddWarning(InLogItem)
```

<a id="sym-946744"></a>

## UAutomationBlueprintFunctionLibrary::AddTestError

Source/Developer/FunctionalTesting/Private/AutomationBlueprintFunctionLibrary.cpp, строка 1579 · function

```
void UAutomationBlueprintFunctionLibrary::AddTestError(const FString & InLogItem)
```

AST · строки 1579–1585

```
1581 Если (FAutomationTestBase* CurrentTest = FAutomationTestFramework::Get().GetCurrentTest())
1583   Вызывает CurrentTest->AddError(InLogItem)
```

<a id="sym-946745"></a>

## FDelayForFramesLatentAction::FDelayForFramesLatentAction

Source/Developer/FunctionalTesting/Private/DelayForFramesLatentAction.cpp, строка 5 · function

```
FDelayForFramesLatentAction::FDelayForFramesLatentAction(const FLatentActionInfo & LatentInfo,int32 NumFrames)
```

AST · строки 5–11

```
6 Инициализирует — : ExecutionFunction(LatentInfo.ExecutionFunction) , OutputLink(LatentInfo.Linkage) , CallbackTarget(LatentInfo.CallbackTarget) , FramesRemaining(NumFrames)
10 Пустое тело функции.
```

<a id="sym-946746"></a>

## FDelayForFramesLatentAction::~FDelayForFramesLatentAction

Source/Developer/FunctionalTesting/Private/DelayForFramesLatentAction.cpp, строка 13 · function

```
FDelayForFramesLatentAction::~FDelayForFramesLatentAction()
```

AST · строки 13–15

```
14 Пустое тело функции.
```

<a id="sym-946747"></a>

## FDelayForFramesLatentAction::UpdateOperation

Source/Developer/FunctionalTesting/Private/DelayForFramesLatentAction.cpp, строка 17 · function

```
void FDelayForFramesLatentAction::UpdateOperation(FLatentResponse & Response)
```

AST · строки 17–21

```
19 Операция — --FramesRemaining
20 Вызывает Response.FinishAndTriggerIf(FramesRemaining <= 0, ExecutionFunction, OutputLink, CallbackTarget)
```

<a id="sym-946748"></a>

## FDelayForFramesLatentAction::GetDescription

Source/Developer/FunctionalTesting/Private/DelayForFramesLatentAction.cpp, строка 24 · function

```
FString FDelayForFramesLatentAction::GetDescription() const
```

AST · строки 24–27

```
26 Возвращает FString::Printf(TEXT("Delay (%d frames remaining)"), FramesRemaining)
```

<a id="sym-946749"></a>

## FFTestRenderingSceneProxy::GetTypeHash

Source/Developer/FunctionalTesting/Private/FuncTestRenderingComponent.cpp, строка 19 · function

```
SIZE_T FFTestRenderingSceneProxy::GetTypeHash() const
```

AST · строки 19–23

```
21 Объявляет — static size_t UniquePointer;
22 Возвращает reinterpret_cast<size_t>(&UniquePointer)
```

<a id="sym-946750"></a>

## FFTestRenderingSceneProxy::FFTestRenderingSceneProxy

Source/Developer/FunctionalTesting/Private/FuncTestRenderingComponent.cpp, строка 26 · function

```
FFTestRenderingSceneProxy::FFTestRenderingSceneProxy(const UFuncTestRenderingComponent & InComponent)
```

AST · строки 26–44

```
27 Инициализирует — : FPrimitiveSceneProxy(&InComponent)
29 Записывает в OwningTest значение Cast<AFunctionalTest>(InComponent.GetOwner())
30 Если (OwningTest)
32   Объявляет — TArray<AActor*> RelevantActors;
33   Вызывает OwningTest->GatherRelevantActors(RelevantActors)
35   Записывает в TestActorLocation значение OwningTest->GetActorLocation()
36   Перебор — for (auto Actor : RelevantActors)
38     Если (Actor)
40       Вызывает Locations.Add(Actor->GetActorLocation())
```

<a id="sym-946751"></a>

## FFTestRenderingSceneProxy::GetViewRelevance

Source/Developer/FunctionalTesting/Private/FuncTestRenderingComponent.cpp, строка 46 · function

```
FPrimitiveViewRelevance FFTestRenderingSceneProxy::GetViewRelevance(const FSceneView * View) const
```

AST · строки 46–54

```
48 Объявляет — FPrimitiveViewRelevance Result;
49 Записывает в Result.bDrawRelevance значение IsShown(View) && IsSelected()
50 Записывает в Result.bDynamicRelevance значение true
52 Записывает в Result.bSeparateTranslucency значение Result.bNormalTranslucency = IsShown(View)
53 Возвращает Result
```

<a id="sym-946752"></a>

## FFTestRenderingSceneProxy::GetDynamicMeshElements

Source/Developer/FunctionalTesting/Private/FuncTestRenderingComponent.cpp, строка 56 · function

```
void FFTestRenderingSceneProxy::GetDynamicMeshElements(const TArray<const FSceneView * > & Views,const FSceneViewFamily & ViewFamily,uint32 VisibilityMap,FMeshElementCollector & Collector) const
```

AST · строки 56–72

```
58 Объявляет — static const FLinearColor RadiusColor = FLinearColor(FColorList::Orange);
59 Цикл — for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++)
61   Если (VisibilityMap & (1 << ViewIndex))
63     Объявляет — FPrimitiveDrawInterface* PDI = Collector.GetPDI(ViewIndex);
65     Перебор — for (auto Location : Locations)
67       Вызывает PDI->DrawLine(TestActorLocation, Location, RadiusColor, SDPG_World, 3.f)
68       Вызывает DrawArrowHead(PDI, Location, TestActorLocation, 30.f, RadiusColor, SDPG_World, 3.f)
```

<a id="sym-946753"></a>

## FFTestRenderingSceneProxy::GetMemoryFootprint

Source/Developer/FunctionalTesting/Private/FuncTestRenderingComponent.cpp, строка 74 · function

```
uint32 FFTestRenderingSceneProxy::GetMemoryFootprint(void) const
```

AST · строки 74–74

```
74 Возвращает ( sizeof( *this ) + GetAllocatedSize() )
```

<a id="sym-946754"></a>

## FFTestRenderingSceneProxy::GetAllocatedSize

Source/Developer/FunctionalTesting/Private/FuncTestRenderingComponent.cpp, строка 75 · function

```
SIZE_T FFTestRenderingSceneProxy::GetAllocatedSize(void) const
```

AST · строки 75–75

```
75 Возвращает FPrimitiveSceneProxy::GetAllocatedSize() + Locations.GetAllocatedSize()
```

<a id="sym-946755"></a>

## UFuncTestRenderingComponent::UFuncTestRenderingComponent

Source/Developer/FunctionalTesting/Private/FuncTestRenderingComponent.cpp, строка 85 · function

```
UFuncTestRenderingComponent::UFuncTestRenderingComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 85–96

```
86 Инициализирует — : Super(ObjectInitializer)
89 Записывает в Mobility значение EComponentMobility::Stationary
91 Вызывает BodyInstance.SetCollisionProfileName(UCollisionProfile::NoCollision_ProfileName)
93 Записывает в bIsEditorOnly значение true
95 Вызывает SetGenerateOverlapEvents(false)
```

<a id="sym-946756"></a>

## UFuncTestRenderingComponent::CreateSceneProxy

Source/Developer/FunctionalTesting/Private/FuncTestRenderingComponent.cpp, строка 98 · function

```
FPrimitiveSceneProxy * UFuncTestRenderingComponent::CreateSceneProxy()
```

AST · строки 98–101

```
100 Возвращает new FFTestRenderingSceneProxy(*this)
```

<a id="sym-946757"></a>

## UFuncTestRenderingComponent::CalcBounds

Source/Developer/FunctionalTesting/Private/FuncTestRenderingComponent.cpp, строка 103 · function

```
FBoxSphereBounds UFuncTestRenderingComponent::CalcBounds(const FTransform & LocalToWorld) const
```

AST · строки 103–126

```
105 Объявляет — const AFunctionalTest* Owner = Cast<AFunctionalTest>(GetOwner());
106 Если (Owner)
108   Объявляет — FBox BoundingBox(ForceInitToZero);
110   Объявляет — TArray<AActor*> RelevantActors;
111   Вызывает Owner->GatherRelevantActors(RelevantActors)
113   Обновляет BoundingBox операцией += с Owner->GetActorLocation()
114   Перебор — for (auto Actor : RelevantActors)
116     Если (Actor)
118       Обновляет BoundingBox операцией += с Actor->GetActorLocation()
122   Возвращает FBoxSphereBounds(BoundingBox)
125 Возвращает FBoxSphereBounds(ForceInitToZero)
```

<a id="sym-946758"></a>

## AFunctionalAITestBase::AFunctionalAITestBase

Source/Developer/FunctionalTesting/Private/FunctionalAITest.cpp, строка 18 · function

```
AFunctionalAITestBase::AFunctionalAITestBase(const FObjectInitializer & ObjectInitializer)
```

AST · строки 18–26

```
19 Инициализирует — : Super(ObjectInitializer) , CurrentSpawnSetIndex(INDEX_NONE) , bSingleSetRun(false)
23 Записывает в SpawnLocationRandomizationRange значение 0.f
24 Записывает в bWaitForNavMesh значение true
25 Записывает в bDebugNavMeshOnTimeout значение false
```

<a id="sym-946759"></a>

## AFunctionalAITestBase::IsOneOfSpawnedPawns

Source/Developer/FunctionalTesting/Private/FunctionalAITest.cpp, строка 28 · function

```
bool AFunctionalAITestBase::IsOneOfSpawnedPawns(AActor * Actor)
```

AST · строки 28–32

```
30 Объявляет — APawn* Pawn = Cast<APawn>(Actor);
31 Возвращает Pawn != NULL && SpawnedPawns.Contains(Pawn)
```

<a id="sym-946760"></a>

## AFunctionalAITestBase::BeginPlay

Source/Developer/FunctionalTesting/Private/FunctionalAITest.cpp, строка 34 · function

```
void AFunctionalAITestBase::BeginPlay()
```

AST · строки 34–58

```
37 Вызывает RemoveSpawnSetIfPredicate([&](FAITestSpawnSetBase& SpawnSet) { if (SpawnSet.bEnabled == false) { UE_LOGF(LogFunctionalTest, Log, "Removing disabled spawn set \'%ls\'.", *SpawnSet.Name.ToString()); return true; } return false; })
47 Вызывает ForEachSpawnSet([&](FAITestSpawnSetBase& SpawnSet) { SpawnSet.ForEachSpawnInfo([&](FAITestSpawnInfoBase& SpawnInfo) { SpawnInfo.SpawnSetName = SpawnSet.Name; if (SpawnInfo.SpawnLocation == NULL) { SpawnInfo.SpawnLocation = SpawnSet.FallbackSpawnLocation ? SpawnSet.FallbackSpawnLocation : this; } }); })
57 Вызывает Super::BeginPlay()
```

<a id="sym-946761"></a>

## AFunctionalAITestBase::BeginPlay::__anone95867b20102

Source/Developer/FunctionalTesting/Private/FunctionalAITest.cpp, строка 37 · function

```
AFunctionalAITestBase::BeginPlay::__anone95867b20102(FAITestSpawnSetBase& SpawnSet)
```

Лямбда AST · строки 37–44

```
37 Захват лямбды — [&]
38 Если (SpawnSet.bEnabled == false)
40   Вызывает UE_LOGF(LogFunctionalTest, Log, "Removing disabled spawn set \'%ls\'.", *SpawnSet.Name.ToString())
41   Возвращает true
43 Возвращает false
```

<a id="sym-946762"></a>

## AFunctionalAITestBase::BeginPlay::__anone95867b20202

Source/Developer/FunctionalTesting/Private/FunctionalAITest.cpp, строка 47 · function

```
AFunctionalAITestBase::BeginPlay::__anone95867b20202(FAITestSpawnSetBase& SpawnSet)
```

Лямбда AST · строки 47–55

```
47 Захват лямбды — [&]
48 Вызывает SpawnSet.ForEachSpawnInfo([&](FAITestSpawnInfoBase& SpawnInfo) { SpawnInfo.SpawnSetName = SpawnSet.Name; if (SpawnInfo.SpawnLocation == NULL) { SpawnInfo.SpawnLocation = SpawnSet.FallbackSpawnLocation ? SpawnSet.FallbackSpawnLocation : this; } })
```

<a id="sym-946763"></a>

## AFunctionalAITestBase::BeginPlay::__anone95867b20202::__anone95867b20302

Source/Developer/FunctionalTesting/Private/FunctionalAITest.cpp, строка 48 · function

```
AFunctionalAITestBase::BeginPlay::__anone95867b20202::__anone95867b20302(FAITestSpawnInfoBase& SpawnInfo)
```

Лямбда AST · строки 48–54

```
48 Захват лямбды — [&]
49 Записывает в SpawnInfo.SpawnSetName значение SpawnSet.Name
50 Если (SpawnInfo.SpawnLocation == NULL)
52   Записывает в SpawnInfo.SpawnLocation значение SpawnSet.FallbackSpawnLocation ? SpawnSet.FallbackSpawnLocation : this
```

<a id="sym-946764"></a>

## AFunctionalAITestBase::RunTest

Source/Developer/FunctionalTesting/Private/FunctionalAITest.cpp, строка 60 · function

```
bool AFunctionalAITestBase::RunTest(const TArray<FString> & Params)
```

AST · строки 60–83

```
62 Вызывает KillOffSpawnedPawns()
63 Вызывает ClearPendingDelayedSpawns()
65 Вызывает RandomNumbersStream.Reset()
67 Записывает в bSingleSetRun значение Params.Num() > 0
68 Если (bSingleSetRun)
70   Вызывает TTypeFromString<int32>::FromString(CurrentSpawnSetIndex, *Params[0])
72 Иначе
74   Операция — ++CurrentSpawnSetIndex
77 Если (!IsValidSpawnSetIndex(CurrentSpawnSetIndex))
79   Возвращает false
82 Возвращает Super::RunTest(Params)
```

<a id="sym-946765"></a>

## AFunctionalAITestBase::StartTest

Source/Developer/FunctionalTesting/Private/FunctionalAITest.cpp, строка 85 · function

```
void AFunctionalAITestBase::StartTest()
```

AST · строки 85–89

```
87 Вызывает Super::StartTest()
88 Вызывает StartSpawning()
```

<a id="sym-946766"></a>

## AFunctionalAITestBase::IsReady_Implementation

Source/Developer/FunctionalTesting/Private/FunctionalAITest.cpp, строка 91 · function

```
bool AFunctionalAITestBase::IsReady_Implementation()
```

AST · строки 91–94

```
93 Возвращает Super::IsReady_Implementation() && (bWaitForNavMesh == false || IsNavMeshReady())
```

<a id="sym-946767"></a>

## AFunctionalAITestBase::OnTimeout

Source/Developer/FunctionalTesting/Private/FunctionalAITest.cpp, строка 96 · function

```
void AFunctionalAITestBase::OnTimeout()
```

AST · строки 96–141

```
102 Объявляет — UNavigationSystemV1* NavSys = bDebugNavMeshOnTimeout ? FNavigationSystem::GetCurrent<UNavigationSystemV1>(GetWorld()) : nullptr;
103 Если (NavSys)
105   Объявляет — const ARecastNavMesh* Navmesh = NavSys ? Cast<ARecastNavMesh>(NavSys->GetDefaultNavDataInstance()) : nullptr;
107   Вызывает UE_LOGF(LogFunctionalTest, Log, "Test timed out, log details for: %ls", *GetNameSafe(Navmesh))
108   Вызывает UE_LOGF(LogFunctionalTest, Log, "> dirty areas? %ls", NavSys->HasDirtyAreasQueued() ? TEXT("YES") : TEXT("no"))
110   Объявляет — const FNavigationOctree* NavigationOctree = NavSys->GetNavOctree();
112   Объявляет — FNavigationOctreeFilter AreaFilter;
113   Записывает в AreaFilter.bIncludeAreas значение true
114   Записывает в AreaFilter.bIncludeGeometry значение false
115   Записывает в AreaFilter.bIncludeMetaAreas значение true
116   Записывает в AreaFilter.bIncludeOffmeshLinks значение false
118   Объявляет — const FVector TransformedOrigin = GetTransform().TransformPosition(NavMeshDebugOrigin);
119   Объявляет — const FBox DebugBounds = FBox::BuildAABB(TransformedOrigin, NavMeshDebugExtent);
121   Вызывает NavigationOctree->FindElementsWithBoundsTest(DebugBounds, [&AreaFilter, &Navmesh](const FNavigationOctreeElement& Element) { if (Element.IsMatchingFilter(AreaFilter)) { const FCompositeNavModifier NavModifier = Element.GetModifierForAgent(&Navmesh->GetConfig()); const TArray<FAreaNavModifier> AreaMods = NavModifier.GetAreas(); FString DebugAreaNames; for (int32 Idx = 0; Idx < AreaMods.Num(); Idx++) { DebugAreaNames += GetNameSafe(AreaMods[Idx].GetAreaClass().Get()); DebugAreaNames += TEXT(','); } UE_LOGF(LogFunctionalTest, Log, "> modifier, owner:%ls areas:%ls", *Element.GetSourceElement()->GetName(), *DebugAreaNames); } })
140 Вызывает Super::OnTimeout()
```

<a id="sym-946768"></a>

## AFunctionalAITestBase::OnTimeout::__anone95867b20402

Source/Developer/FunctionalTesting/Private/FunctionalAITest.cpp, строка 122 · function

```
AFunctionalAITestBase::OnTimeout::__anone95867b20402(const FNavigationOctreeElement& Element)
```

Лямбда AST · строки 122–137

```
121 Захват лямбды — [&AreaFilter, &Navmesh]
123 Если (Element.IsMatchingFilter(AreaFilter))
125   Объявляет — const FCompositeNavModifier NavModifier = Element.GetModifierForAgent(&Navmesh->GetConfig());
126   Объявляет — const TArray<FAreaNavModifier> AreaMods = NavModifier.GetAreas();
128   Объявляет — FString DebugAreaNames;
129   Цикл — for (int32 Idx = 0; Idx < AreaMods.Num(); Idx++)
131     Обновляет DebugAreaNames операцией += с GetNameSafe(AreaMods[Idx].GetAreaClass().Get())
132     Обновляет DebugAreaNames операцией += с TEXT(',')
135   Вызывает UE_LOGF(LogFunctionalTest, Log, "> modifier, owner:%ls areas:%ls", *Element.GetSourceElement()->GetName(), *DebugAreaNames)
```

<a id="sym-946769"></a>

## AFunctionalAITestBase::StartSpawning

Source/Developer/FunctionalTesting/Private/FunctionalAITest.cpp, строка 143 · function

```
void AFunctionalAITestBase::StartSpawning()
```

AST · строки 143–218

```
145 Если (bWaitForNavMesh && !IsNavMeshReady())
147   Вызывает GetWorldTimerManager().SetTimer(NavmeshDelayTimer, this, &AFunctionalAITestBase::StartSpawning, 0.5f, false)
148   Завершает вызов без значения
151 Объявляет — FAITestSpawnSetBase* SpawnSet = GetSpawnSet(CurrentSpawnSetIndex);
152 Если (!SpawnSet)
154   Вызывает FinishTest(EFunctionalTestResult::Failed, FString::Printf(TEXT("Unable to use spawn set: %d"), CurrentSpawnSetIndex))
155   Завершает вызов без значения
158 Объявляет — UWorld* World = GetWorld();
159 Вызывает check(World)
160 Объявляет — bool bSuccessfullySpawnedAll = true;
164 Записывает в CurrentSpawnSetName значение SpawnSet->Name.ToString()
166 Объявляет — int32 SpawnInfoIndex = 0;
167 Вызывает SpawnSet->ForEachSpawnInfo([&](FAITestSpawnInfoBase& SpawnInfo) { if (SpawnInfo.IsValid()) { if (SpawnInfo.PreSpawnDelay > 0) { PendingDelayedSpawns.Add(FPendingDelayedSpawn(CurrentSpawnSetIndex, SpawnInfoIndex, SpawnInfo.NumberToSpawn, SpawnInfo.PreSpawnDelay)); } else if (SpawnInfo.SpawnDelay == 0.0) { for (int32 SpawnedCount = 0; SpawnedCount < SpawnInfo.NumberToSpawn; ++SpawnedCount) { bSuccessfullySpawnedAll &= SpawnInfo.Spawn(this); } } else { bSuccessfullySpawnedAll &= SpawnInfo.Spawn(this); if (SpawnInfo.NumberToSpawn > 1) { PendingDelayedSpawns.Add(FPendingDelayedSpawn(CurrentSpawnSetIndex, SpawnInfoIndex, SpawnInfo.NumberToSpawn - 1, SpawnInfo.SpawnDelay)); } } } else { const FString SpawnFailureMessage = FString::Printf(TEXT("Spawn set \'%s\' contains invalid entry at index %d") , *SpawnSet->Name.ToString() , SpawnInfoIndex); UE_LOGF(LogFunctionalTest, Warning, "%ls", *SpawnFailureMessage); bSuccessfullySpawnedAll = false; } ++SpawnInfoIndex; })
203 Если (bSuccessfullySpawnedAll == false)
205   Вызывает KillOffSpawnedPawns()
208   Объявляет — FTimerHandle DummyHandle;
209   Вызывает World->GetTimerManager().SetTimer(DummyHandle, this, &AFunctionalAITestBase::OnSpawningFailure, 0.1f, false)
211 Иначе
213   Если (PendingDelayedSpawns.Num() > 0)
215     Вызывает SetActorTickEnabled(true)
```

<a id="sym-946770"></a>

## AFunctionalAITestBase::StartSpawning::__anone95867b20502

Source/Developer/FunctionalTesting/Private/FunctionalAITest.cpp, строка 167 · function

```
AFunctionalAITestBase::StartSpawning::__anone95867b20502(FAITestSpawnInfoBase& SpawnInfo)
```

Лямбда AST · строки 167–201

```
167 Захват лямбды — [&]
168 Если (SpawnInfo.IsValid())
170   Если (SpawnInfo.PreSpawnDelay > 0)
172     Вызывает PendingDelayedSpawns.Add(FPendingDelayedSpawn(CurrentSpawnSetIndex, SpawnInfoIndex, SpawnInfo.NumberToSpawn, SpawnInfo.PreSpawnDelay))
174   Иначе
174     Если (SpawnInfo.SpawnDelay == 0.0)
176       Цикл — for (int32 SpawnedCount = 0; SpawnedCount < SpawnInfo.NumberToSpawn; ++SpawnedCount)
178         Обновляет bSuccessfullySpawnedAll операцией &= с SpawnInfo.Spawn(this)
181     Иначе
183       Обновляет bSuccessfullySpawnedAll операцией &= с SpawnInfo.Spawn(this)
184       Если (SpawnInfo.NumberToSpawn > 1)
186         Вызывает PendingDelayedSpawns.Add(FPendingDelayedSpawn(CurrentSpawnSetIndex, SpawnInfoIndex, SpawnInfo.NumberToSpawn - 1, SpawnInfo.SpawnDelay))
190 Иначе
192   Объявляет — const FString SpawnFailureMessage = FString::Printf(TEXT("Spawn set \'%s\' contains invalid entry at index %d") , *SpawnSet->Name.ToString() , SpawnInfoIndex);
196   Вызывает UE_LOGF(LogFunctionalTest, Warning, "%ls", *SpawnFailureMessage)
198   Записывает в bSuccessfullySpawnedAll значение false
200 Операция — ++SpawnInfoIndex
```

<a id="sym-946771"></a>

## AFunctionalAITestBase::OnSpawningFailure

Source/Developer/FunctionalTesting/Private/FunctionalAITest.cpp, строка 220 · function

```
void AFunctionalAITestBase::OnSpawningFailure()
```

AST · строки 220–223

```
222 Вызывает FinishTest(EFunctionalTestResult::Failed, TEXT("Unable to spawn AI"))
```

<a id="sym-946772"></a>

## AFunctionalAITestBase::WantsToRunAgain

Source/Developer/FunctionalTesting/Private/FunctionalAITest.cpp, строка 225 · function

```
bool AFunctionalAITestBase::WantsToRunAgain() const
```

AST · строки 225–228

```
227 Возвращает bSingleSetRun == false && IsValidSpawnSetIndex(CurrentSpawnSetIndex + 1)
```

<a id="sym-946773"></a>

## AFunctionalAITestBase::GatherRelevantActors

Source/Developer/FunctionalTesting/Private/FunctionalAITest.cpp, строка 230 · function

```
void AFunctionalAITestBase::GatherRelevantActors(TArray<AActor * > & OutActors) const
```

AST · строки 230–255

```
232 Вызывает Super::GatherRelevantActors(OutActors)
234 Вызывает ForEachSpawnSet([&OutActors](const FAITestSpawnSetBase& SpawnSet) { if (SpawnSet.FallbackSpawnLocation) { OutActors.AddUnique(SpawnSet.FallbackSpawnLocation); } SpawnSet.ForEachSpawnInfo([&OutActors](const FAITestSpawnInfoBase& SpawnInfo) { if (SpawnInfo.SpawnLocation) { OutActors.AddUnique(SpawnInfo.SpawnLocation); } }); })
248 Перебор — for (auto Pawn : SpawnedPawns)
250   Если (Pawn)
252     Вызывает OutActors.Add(Pawn)
```

<a id="sym-946774"></a>

## AFunctionalAITestBase::GatherRelevantActors::__anone95867b20602

Source/Developer/FunctionalTesting/Private/FunctionalAITest.cpp, строка 234 · function

```
AFunctionalAITestBase::GatherRelevantActors::__anone95867b20602(const FAITestSpawnSetBase& SpawnSet)
```

Лямбда AST · строки 234–246

```
234 Захват лямбды — [&OutActors]
235 Если (SpawnSet.FallbackSpawnLocation)
237   Вызывает OutActors.AddUnique(SpawnSet.FallbackSpawnLocation)
240 Вызывает SpawnSet.ForEachSpawnInfo([&OutActors](const FAITestSpawnInfoBase& SpawnInfo) { if (SpawnInfo.SpawnLocation) { OutActors.AddUnique(SpawnInfo.SpawnLocation); } })
```

<a id="sym-946775"></a>

## AFunctionalAITestBase::GatherRelevantActors::__anone95867b20602::__anone95867b20702

Source/Developer/FunctionalTesting/Private/FunctionalAITest.cpp, строка 240 · function

```
AFunctionalAITestBase::GatherRelevantActors::__anone95867b20602::__anone95867b20702(const FAITestSpawnInfoBase& SpawnInfo)
```

Лямбда AST · строки 240–245

```
240 Захват лямбды — [&OutActors]
241 Если (SpawnInfo.SpawnLocation)
243   Вызывает OutActors.AddUnique(SpawnInfo.SpawnLocation)
```

<a id="sym-946776"></a>

## AFunctionalAITestBase::CleanUp

Source/Developer/FunctionalTesting/Private/FunctionalAITest.cpp, строка 257 · function

```
void AFunctionalAITestBase::CleanUp()
```

AST · строки 257–264

```
259 Вызывает Super::CleanUp()
260 Записывает в CurrentSpawnSetIndex значение INDEX_NONE
262 Вызывает KillOffSpawnedPawns()
263 Вызывает ClearPendingDelayedSpawns()
```

<a id="sym-946777"></a>

## AFunctionalAITestBase::GetAdditionalTestFinishedMessage

Source/Developer/FunctionalTesting/Private/FunctionalAITest.cpp, строка 266 · function

```
FString AFunctionalAITestBase::GetAdditionalTestFinishedMessage(EFunctionalTestResult TestResult) const
```

AST · строки 266–289

```
268 Объявляет — FString ResultStr;
270 Если (SpawnedPawns.Num() > 0)
272   Если (CurrentSpawnSetName.Len() > 0 && CurrentSpawnSetName != TEXT("None"))
274     Записывает в ResultStr значение FString::Printf(TEXT("spawn set \'%s\', pawns: "), *CurrentSpawnSetName)
276   Иначе
278     Записывает в ResultStr значение TEXT("pawns: ")
282   Цикл — for (int32 PawnIndex = 0; PawnIndex < SpawnedPawns.Num(); ++PawnIndex)
284     Обновляет ResultStr операцией += с FString::Printf(TEXT("%s, "), *GetNameSafe(SpawnedPawns[PawnIndex]))
288 Возвращает ResultStr
```

<a id="sym-946778"></a>

## AFunctionalAITestBase::GetReproString

Source/Developer/FunctionalTesting/Private/FunctionalAITest.cpp, строка 291 · function

```
FString AFunctionalAITestBase::GetReproString() const
```

AST · строки 291–296

```
293 Возвращает FString::Printf(TEXT("%s%s%d"), *(GetFName().ToString()) , FFunctionalTesting::ReproStringParamsSeparator , CurrentSpawnSetIndex)
```

<a id="sym-946779"></a>

## AFunctionalAITestBase::KillOffSpawnedPawns

Source/Developer/FunctionalTesting/Private/FunctionalAITest.cpp, строка 298 · function

```
void AFunctionalAITestBase::KillOffSpawnedPawns()
```

AST · строки 298–309

```
300 Цикл — for (int32 PawnIndex = 0; PawnIndex < SpawnedPawns.Num(); ++PawnIndex)
302   Если (SpawnedPawns[PawnIndex])
304     Вызывает SpawnedPawns[PawnIndex]->Destroy()
308 Вызывает SpawnedPawns.Reset()
```

<a id="sym-946780"></a>

## AFunctionalAITestBase::ClearPendingDelayedSpawns

Source/Developer/FunctionalTesting/Private/FunctionalAITest.cpp, строка 311 · function

```
void AFunctionalAITestBase::ClearPendingDelayedSpawns()
```

AST · строки 311–315

```
313 Вызывает SetActorTickEnabled(false)
314 Вызывает PendingDelayedSpawns.Reset()
```

<a id="sym-946781"></a>

## AFunctionalAITestBase::Tick

Source/Developer/FunctionalTesting/Private/FunctionalAITest.cpp, строка 317 · function

```
void AFunctionalAITestBase::Tick(float DeltaSeconds)
```

AST · строки 317–325

```
319 Вызывает Super::Tick(DeltaSeconds)
321 Перебор — for (auto& DelayedSpawn : PendingDelayedSpawns)
323   Вызывает DelayedSpawn.Tick(DeltaSeconds, this)
```

<a id="sym-946782"></a>

## AFunctionalAITestBase::AddSpawnedPawn

Source/Developer/FunctionalTesting/Private/FunctionalAITest.cpp, строка 327 · function

```
void AFunctionalAITestBase::AddSpawnedPawn(APawn & SpawnedPawn)
```

AST · строки 327–331

```
329 Вызывает SpawnedPawns.Add(&SpawnedPawn)
330 Вызывает OnAISpawned.Broadcast(Cast<AAIController>(SpawnedPawn.GetController()), &SpawnedPawn)
```

<a id="sym-946783"></a>

## AFunctionalAITestBase::GetRandomizedLocation

Source/Developer/FunctionalTesting/Private/FunctionalAITest.cpp, строка 333 · function

```
FVector AFunctionalAITestBase::GetRandomizedLocation(const FVector & Location) const
```

AST · строки 333–336

```
335 Возвращает Location + FVector(RandomNumbersStream.FRandRange(-SpawnLocationRandomizationRange, SpawnLocationRandomizationRange), RandomNumbersStream.FRandRange(-SpawnLocationRandomizationRange, SpawnLocationRandomizationRange), 0)
```

<a id="sym-946784"></a>

## AFunctionalAITestBase::IsNavMeshReady

Source/Developer/FunctionalTesting/Private/FunctionalAITest.cpp, строка 338 · function

```
bool AFunctionalAITestBase::IsNavMeshReady() const
```

AST · строки 338–347

```
340 Объявляет — UNavigationSystemV1* NavSys = FNavigationSystem::GetCurrent<UNavigationSystemV1>(GetWorld());
341 Если (NavSys && NavSys->NavDataSet.Num() > 0 && !NavSys->IsNavigationBuildInProgress())
343   Возвращает true
346 Возвращает false
```

<a id="sym-946785"></a>

## AFunctionalAITestBase::GetSpawnInfo

Source/Developer/FunctionalTesting/Private/FunctionalAITest.cpp, строка 349 · function

```
const FAITestSpawnInfoBase * AFunctionalAITestBase::GetSpawnInfo(const int32 SpawnSetIndex,const int32 SpawnInfoIndex) const
```

AST · строки 349–353

```
351 Объявляет — const FAITestSpawnSetBase* SpawnSet = GetSpawnSet(SpawnSetIndex);
352 Возвращает SpawnSet ? SpawnSet->GetSpawnInfo(SpawnInfoIndex) : nullptr
```

<a id="sym-946786"></a>

## AFunctionalAITestBase::GetSpawnInfo

Source/Developer/FunctionalTesting/Private/FunctionalAITest.cpp, строка 355 · function

```
FAITestSpawnInfoBase * AFunctionalAITestBase::GetSpawnInfo(const int32 SpawnSetIndex,const int32 SpawnInfoIndex)
```

AST · строки 355–359

```
357 Объявляет — FAITestSpawnSetBase* SpawnSet = GetSpawnSet(SpawnSetIndex);
358 Возвращает SpawnSet ? SpawnSet->GetSpawnInfo(SpawnInfoIndex) : nullptr
```

<a id="sym-946787"></a>

## AFunctionalAITestBase::Spawn

Source/Developer/FunctionalTesting/Private/FunctionalAITest.cpp, строка 361 · function

```
bool AFunctionalAITestBase::Spawn(const int32 SpawnSetIndex,const int32 SpawnInfoIndex)
```

AST · строки 361–365

```
363 Объявляет — const FAITestSpawnInfoBase* SpawnInfo = GetSpawnInfo(SpawnSetIndex, SpawnInfoIndex);
364 Возвращает SpawnInfo ? SpawnInfo->Spawn(this) : false
```

<a id="sym-946788"></a>

## FAITestSpawnInfo::Spawn

Source/Developer/FunctionalTesting/Private/FunctionalAITest.cpp, строка 369 · function

```
bool FAITestSpawnInfo::Spawn(AFunctionalAITestBase * AITest) const
```

AST · строки 369–414

```
371 Вызывает check(AITest)
373 Объявляет — bool bSuccessfullySpawned = false;
375 Объявляет — APawn* SpawnedPawn = UAIBlueprintHelperLibrary::SpawnAIFromClass(AITest->GetWorld(), PawnClass, BehaviorTree , AITest->GetRandomizedLocation(SpawnLocation->GetActorLocation()) , SpawnLocation->GetActorRotation() , /*bNoCollisionFail=*/true);
380 Если (SpawnedPawn == NULL)
382   Объявляет — FString FailureMessage = FString::Printf(TEXT("Failed to spawn \'%s\' pawn (\'%s\' set) ") , *GetNameSafe(PawnClass) , *SpawnSetName.ToString());
386   Вызывает UE_LOGF(LogFunctionalTest, Warning, "%ls", *FailureMessage)
388 Иначе
388   Если (SpawnedPawn->GetController() == NULL)
390     Объявляет — FString FailureMessage = FString::Printf(TEXT("Spawned Pawn %s (\'%s\' set) has no controller ") , *GetNameSafe(SpawnedPawn) , *SpawnSetName.ToString());
394     Вызывает UE_LOGF(LogFunctionalTest, Warning, "%ls", *FailureMessage)
396   Иначе
398     Объявляет — IGenericTeamAgentInterface* TeamAgent = Cast<IGenericTeamAgentInterface>(SpawnedPawn);
399     Если (TeamAgent == nullptr)
401       Записывает в TeamAgent значение Cast<IGenericTeamAgentInterface>(SpawnedPawn->GetController())
404     Если (TeamAgent != nullptr)
406       Вызывает TeamAgent->SetGenericTeamId(TeamID)
409     Вызывает AITest->AddSpawnedPawn(*SpawnedPawn)
410     Записывает в bSuccessfullySpawned значение true
413 Возвращает bSuccessfullySpawned
```

<a id="sym-946789"></a>

## FPendingDelayedSpawn::Tick

Source/Developer/FunctionalTesting/Private/FunctionalAITest.cpp, строка 419 · function

```
void FPendingDelayedSpawn::Tick(float TimeDelta,AFunctionalAITestBase * AITest)
```

AST · строки 419–441

```
421 Если (bFinished || !AITest)
423   Завершает вызов без значения
426 Обновляет TimeToNextSpawn операцией -= с TimeDelta
428 Если (TimeToNextSpawn <= 0)
430   Вызывает AITest->Spawn(SpawnSetIndex, SpawnInfoIndex)
432   Если (--NumberToSpawnLeft <= 0)
434     Записывает в bFinished значение true
436   Иначе
436     Если (const FAITestSpawnInfoBase* SpawnInfo = AITest->GetSpawnInfo(SpawnSetIndex, SpawnInfoIndex))
438       Записывает в TimeToNextSpawn значение SpawnInfo->SpawnDelay
```

<a id="sym-946790"></a>

## FAITestSpawnSet::GetSpawnInfo

Source/Developer/FunctionalTesting/Private/FunctionalAITest.cpp, строка 443 · function

```
const FAITestSpawnInfoBase * FAITestSpawnSet::GetSpawnInfo(const int32 SpawnInfoIndex) const
```

AST · строки 443–450

```
445 Если (SpawnInfoContainer.IsValidIndex(SpawnInfoIndex))
447   Возвращает &SpawnInfoContainer[SpawnInfoIndex]
449 Возвращает nullptr
```

<a id="sym-946791"></a>

## FAITestSpawnSet::GetSpawnInfo

Source/Developer/FunctionalTesting/Private/FunctionalAITest.cpp, строка 452 · function

```
FAITestSpawnInfoBase * FAITestSpawnSet::GetSpawnInfo(const int32 SpawnInfoIndex)
```

AST · строки 452–459

```
454 Если (SpawnInfoContainer.IsValidIndex(SpawnInfoIndex))
456   Возвращает &SpawnInfoContainer[SpawnInfoIndex]
458 Возвращает nullptr
```

<a id="sym-946792"></a>

## FAITestSpawnSet::IsValidSpawnInfoIndex

Source/Developer/FunctionalTesting/Private/FunctionalAITest.cpp, строка 461 · function

```
bool FAITestSpawnSet::IsValidSpawnInfoIndex(const int32 Index) const
```

Возвращает результат SpawnInfoContainer.IsValidIndex с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 461–464

```
463 Возвращает SpawnInfoContainer.IsValidIndex(Index)
```

<a id="sym-946793"></a>

## FAITestSpawnSet::ForEachSpawnInfo

Source/Developer/FunctionalTesting/Private/FunctionalAITest.cpp, строка 466 · function

```
void FAITestSpawnSet::ForEachSpawnInfo(TFunctionRef<void (FAITestSpawnInfoBase &)> Predicate)
```

AST · строки 466–472

```
468 Перебор — for (FAITestSpawnInfo& SpawnInfo : SpawnInfoContainer)
470   Вызывает Predicate(SpawnInfo)
```

<a id="sym-946794"></a>

## FAITestSpawnSet::ForEachSpawnInfo

Source/Developer/FunctionalTesting/Private/FunctionalAITest.cpp, строка 474 · function

```
void FAITestSpawnSet::ForEachSpawnInfo(TFunctionRef<void (const FAITestSpawnInfoBase &)> Predicate) const
```

AST · строки 474–480

```
476 Перебор — for (const FAITestSpawnInfo& SpawnInfo : SpawnInfoContainer)
478   Вызывает Predicate(SpawnInfo)
```

<a id="sym-946795"></a>

## AFunctionalAITest::ForEachSpawnSet

Source/Developer/FunctionalTesting/Private/FunctionalAITest.cpp, строка 482 · function

```
void AFunctionalAITest::ForEachSpawnSet(TFunctionRef<void (const FAITestSpawnSetBase &)> Predicate) const
```

AST · строки 482–488

```
484 Цикл — for (int32 Index = 0; Index < SpawnSets.Num(); ++Index)
486   Вызывает Predicate(SpawnSets[Index])
```

<a id="sym-946796"></a>

## AFunctionalAITest::ForEachSpawnSet

Source/Developer/FunctionalTesting/Private/FunctionalAITest.cpp, строка 490 · function

```
void AFunctionalAITest::ForEachSpawnSet(TFunctionRef<void (FAITestSpawnSetBase &)> Predicate)
```

AST · строки 490–496

```
492 Цикл — for (int32 Index = 0; Index < SpawnSets.Num(); ++Index)
494   Вызывает Predicate(SpawnSets[Index])
```

<a id="sym-946797"></a>

## AFunctionalAITest::RemoveSpawnSetIfPredicate

Source/Developer/FunctionalTesting/Private/FunctionalAITest.cpp, строка 498 · function

```
void AFunctionalAITest::RemoveSpawnSetIfPredicate(TFunctionRef<bool (FAITestSpawnSetBase &)> Predicate)
```

AST · строки 498–514

```
500 Объявляет — bool bRemovedEntry = false;
501 Цикл — for (int32 Index = SpawnSets.Num() - 1; Index >= 0; --Index)
503   Если (Predicate(SpawnSets[Index]))
505     Вызывает SpawnSets.RemoveAt(Index, EAllowShrinking::No)
506     Записывает в bRemovedEntry значение true
510 Если (bRemovedEntry)
512   Вызывает SpawnSets.Shrink()
```

<a id="sym-946798"></a>

## AFunctionalAITest::GetSpawnSet

Source/Developer/FunctionalTesting/Private/FunctionalAITest.cpp, строка 516 · function

```
const FAITestSpawnSetBase * AFunctionalAITest::GetSpawnSet(const int32 SpawnSetIndex) const
```

AST · строки 516–523

```
518 Если (SpawnSets.IsValidIndex(SpawnSetIndex))
520   Возвращает &SpawnSets[SpawnSetIndex]
522 Возвращает nullptr
```

<a id="sym-946799"></a>

## AFunctionalAITest::GetSpawnSet

Source/Developer/FunctionalTesting/Private/FunctionalAITest.cpp, строка 525 · function

```
FAITestSpawnSetBase * AFunctionalAITest::GetSpawnSet(const int32 SpawnSetIndex)
```

AST · строки 525–532

```
527 Если (SpawnSets.IsValidIndex(SpawnSetIndex))
529   Возвращает &SpawnSets[SpawnSetIndex]
531 Возвращает nullptr
```

<a id="sym-946800"></a>

## AFunctionalAITest::IsValidSpawnSetIndex

Source/Developer/FunctionalTesting/Private/FunctionalAITest.cpp, строка 534 · function

```
bool AFunctionalAITest::IsValidSpawnSetIndex(const int32 Index) const
```

Возвращает результат SpawnSets.IsValidIndex с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 534–537

```
536 Возвращает SpawnSets.IsValidIndex(Index)
```

<a id="sym-946801"></a>

## __anonace2b3480111::PerformComparison

Source/Developer/FunctionalTesting/Private/FunctionalTest.cpp, строка 54 · function

```
bool __anonace2b3480111::PerformComparison(const T & lhs,const T & rhs,EComparisonMethod comparison)
```

AST · строки 54–79

```
56 Выбор ветви — switch (comparison)
58   Ветка EComparisonMethod::Equal_To
59     Возвращает lhs == rhs
61   Ветка EComparisonMethod::Not_Equal_To
62     Возвращает lhs != rhs
64   Ветка EComparisonMethod::Greater_Than_Or_Equal_To
65     Возвращает lhs >= rhs
67   Ветка EComparisonMethod::Less_Than_Or_Equal_To
68     Возвращает lhs <= rhs
70   Ветка EComparisonMethod::Greater_Than
71     Возвращает lhs > rhs
73   Ветка EComparisonMethod::Less_Than
74     Возвращает lhs < rhs
77 Вызывает UE_LOGF(LogFunctionalTest, Error, "Invalid comparison method")
78 Возвращает false
```

<a id="sym-946802"></a>

## __anonace2b3480111::GetComparisonAsString

Source/Developer/FunctionalTesting/Private/FunctionalTest.cpp, строка 81 · function

```
FString __anonace2b3480111::GetComparisonAsString(EComparisonMethod comparison)
```

AST · строки 81–85

```
83 Объявляет — UEnum* Enum = StaticEnum<EComparisonMethod>();
84 Возвращает Enum->GetNameStringByValue((uint8)comparison).ToLower().Replace(TEXT("_"), TEXT(" "), ESearchCase::CaseSensitive)
```

<a id="sym-946803"></a>

## __anonace2b3480111::TransformToString

Source/Developer/FunctionalTesting/Private/FunctionalTest.cpp, строка 87 · function

```
FString __anonace2b3480111::TransformToString(const FTransform & transform)
```

AST · строки 87–94

```
89 Объявляет — const FRotator R(transform.Rotator());
90 Объявляет — FVector T(transform.GetTranslation());
91 Объявляет — FVector S(transform.GetScale3D());
93 Возвращает FString::Printf(TEXT("Translation: %f, %f, %f | Rotation: %f, %f, %f | Scale: %f, %f, %f"), T.X, T.Y, T.Z, R.Pitch, R.Yaw, R.Roll, S.X, S.Y, S.Z)
```

<a id="sym-946804"></a>

## __anonace2b3480111::DelayForFramesCommon

Source/Developer/FunctionalTesting/Private/FunctionalTest.cpp, строка 96 · function

```
void __anonace2b3480111::DelayForFramesCommon(UObject * WorldContextObject,FLatentActionInfo LatentInfo,int32 NumFrames)
```

AST · строки 96–106

```
98 Если (UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull))
100   Объявляет — FLatentActionManager& LatentActionManager = World->GetLatentActionManager();
101   Если (LatentActionManager.FindExistingAction<FDelayForFramesLatentAction>(LatentInfo.CallbackTarget, LatentInfo.UUID) == nullptr)
103     Вызывает LatentActionManager.AddNewAction(LatentInfo.CallbackTarget, LatentInfo.UUID, new FDelayForFramesLatentAction(LatentInfo, NumFrames))
```

<a id="sym-946805"></a>

## LexToString

Source/Developer/FunctionalTesting/Private/FunctionalTest.cpp, строка 110 · function

```
FString LexToString(const EFunctionalTestResult TestResult)
```

AST · строки 110–128

```
112 Выбор ветви — switch (TestResult)
114   Ветка EFunctionalTestResult::Default
115     Возвращает FString("Default")
116   Ветка EFunctionalTestResult::Invalid
117     Возвращает FString("Invalid")
118   Ветка EFunctionalTestResult::Error
119     Возвращает FString("Error")
120   Ветка EFunctionalTestResult::Running
121     Возвращает FString("Running")
122   Ветка EFunctionalTestResult::Failed
123     Возвращает FString("Failed")
124   Ветка EFunctionalTestResult::Succeeded
125     Возвращает FString("Succeeded")
127 Возвращает FString("Unhandled EFunctionalTestResult Enum!")
```

<a id="sym-946806"></a>

## MapPackageToAutomationPath

Source/Developer/FunctionalTesting/Private/FunctionalTest.cpp, строка 131 · function

```
FString MapPackageToAutomationPath(const FString & MapPackageName)
```

AST · строки 131–143

```
133 Объявляет — FString PartialSuiteName;
134 Если (MapPackageName.StartsWith(TEXT("/Game/")))
136   Записывает в PartialSuiteName значение MapPackageName.RightChop(6)
138 Иначе
140   Записывает в PartialSuiteName значение MapPackageName.RightChop(1)
142 Возвращает PartialSuiteName.Replace(TEXT("/"), TEXT("."))
```

<a id="sym-946807"></a>

## MapPackageToAutomationPath

Source/Developer/FunctionalTesting/Private/FunctionalTest.cpp, строка 146 · function

```
FString MapPackageToAutomationPath(const FAssetData & MapAsset)
```

AST · строки 146–157

```
148 Объявляет — static const FName TestPathOverrideName = "TestPathOverride";
150 Объявляет — FString StoredPathName;
151 Если (MapAsset.GetTagValue(TestPathOverrideName, StoredPathName))
153   Возвращает StoredPathName
156 Возвращает MapPackageToAutomationPath(MapAsset.PackageName.ToString())
```

<a id="sym-946808"></a>

## AFunctionalTest::AFunctionalTest

Source/Developer/FunctionalTesting/Private/FunctionalTest.cpp, строка 160 · function

```
AFunctionalTest::AFunctionalTest(const FObjectInitializer & ObjectInitializer)
```

AST · строки 160–248

```
161 Инициализирует — : Super(ObjectInitializer) , TestLabel(GetName()) , bIsEnabled(true) , bIsInSublevel(false) , PersistentLevelName() , LogErrorHandling(EFunctionalTestLogHandling::ProjectDefault) , LogWarningHandling(EFunctionalTestLogHandling::ProjectDefault) , bShouldDelayGarbageCollection(true) , Result(EFunctionalTestResult::Invalid) , PreparationTimeLimit(15.0f) , TimeLimit(60.0f) , TimesUpMessage( NSLOCTEXT("FunctionalTest", "DefaultTimesUpMessage", "Time's Up.") ) , TimesUpResult(EFunctionalTestResult::Failed) , bIsRunning(false) , TotalTime(0.f) , RunFrame(0) , RunTime(0.0f) , StartFrame(0) , StartTime(0.0f) , bIsReady(false)
182 Записывает в PrimaryActorTick.bCanEverTick значение true
183 Записывает в PrimaryActorTick.bStartWithTickEnabled значение false
184 Записывает в PrimaryActorTick.bTickEvenWhenPaused значение true
186 Вызывает SetCanBeDamaged(false)
187 Записывает в bEnableAutoLODGeneration значение false
189 Записывает в SpriteComponent значение CreateDefaultSubobject<UBillboardComponent>(TEXT("Sprite"))
190 Если (SpriteComponent)
192   Записывает в SpriteComponent->bHiddenInGame значение true
193   Ветка препроцессора — #if WITH_EDITORONLY_DATA
195     Если (!IsRunningCommandlet())
197       Операция — struct FConstructorStatics { ConstructorHelpers::FObjectFinderOptional<UTexture2D> Texture; FName ID_FTests; FText NAME_FTests; FConstructorStatics() : Texture(TEXT("/Engine/EditorResources/S_FTest")) , ID_FTests(TEXT("FTests")) , NAME_FTests(NSLOCTEXT( "SpriteCategory", "FTests", "FTests" )) { } }
210       Объявляет — static FConstructorStatics ConstructorStatics;
212       Записывает в SpriteComponent->Sprite значение ConstructorStatics.Texture.Get()
213       Записывает в SpriteComponent->SpriteInfo.Category значение ConstructorStatics.ID_FTests
214       Записывает в SpriteComponent->SpriteInfo.DisplayName значение ConstructorStatics.NAME_FTests
218   Записывает в RootComponent значение SpriteComponent
221 Ветка препроцессора — #if WITH_EDITORONLY_DATA
222   Записывает в RenderComp значение CreateDefaultSubobject<UFuncTestRenderingComponent>(TEXT("RenderComp"))
223   Вызывает RenderComp->SetupAttachment(RootComponent)
226 Ветка препроцессора — #if WITH_EDITOR
227   Объявляет — static bool bSelectionHandlerSetUp = false;
228   Если (HasAnyFlags(RF_ClassDefaultObject) && !HasAnyFlags(RF_TagGarbageTemp) && bSelectionHandlerSetUp == false)
230     Вызывает USelection::SelectObjectEvent.AddStatic(&AFunctionalTest::OnSelectObject)
231     Записывает в bSelectionHandlerSetUp значение true
235 Ветка препроцессора — #if WITH_EDITORONLY_DATA
236   Записывает в TestName значение CreateEditorOnlyDefaultSubobject<UTextRenderComponent>(TEXT("TestName"))
237   Если ( TestName )
239     Записывает в TestName->bHiddenInGame значение true
240     Вызывает TestName->SetHorizontalAlignment(EHTA_Center)
241     Вызывает TestName->SetRelativeLocation(FVector(0, 0, 80))
242     Вызывает TestName->SetRelativeRotation(FRotator(0, 0, 0))
243     Вызывает TestName->SetupAttachment(RootComponent)
246   Записывает в bIsSpatiallyLoaded значение false
```

<a id="sym-946809"></a>

## AFunctionalTest::AFunctionalTest::FConstructorStatics::FConstructorStatics

Source/Developer/FunctionalTesting/Private/FunctionalTest.cpp, строка 203 · function

```
AFunctionalTest::AFunctionalTest::FConstructorStatics::FConstructorStatics()
```

AST · строки 203–208

```
204 Инициализирует — : Texture(TEXT("/Engine/EditorResources/S_FTest")) , ID_FTests(TEXT("FTests")) , NAME_FTests(NSLOCTEXT( "SpriteCategory", "FTests", "FTests" ))
207 Пустое тело функции.
```

<a id="sym-946810"></a>

## AFunctionalTest::EditTags

Source/Developer/FunctionalTesting/Private/FunctionalTest.cpp, строка 251 · function

```
void AFunctionalTest::EditTags()
```

AST · строки 251–263

```
253 Объявляет — UAutomationControllerSettings* Settings = UAutomationControllerSettings::StaticClass()->GetDefaultObject<UAutomationControllerSettings>();
254 Если (Settings)
256   Вызывает Settings->InitialSelectedTestsNames.Empty()
257   Вызывает Settings->InitialSelectedTestsNames.Add(GetBeautifiedName())
258   Записывает в Settings->bOpenTagEditorWhenInitialSelectedTestsNames значение true
261 Объявляет — ISessionFrontendModule& SessionFrontend = FModuleManager::LoadModuleChecked<ISessionFrontendModule>("SessionFrontend");
262 Вызывает SessionFrontend.InvokeSessionFrontend(FName("AutomationPanel"))
```

<a id="sym-946811"></a>

## AFunctionalTest::OnConstruction

Source/Developer/FunctionalTesting/Private/FunctionalTest.cpp, строка 266 · function

```
void AFunctionalTest::OnConstruction(const FTransform & Transform)
```

AST · строки 266–289

```
268 Вызывает Super::OnConstruction(Transform)
270 Ветка препроцессора — #if WITH_EDITOR
271   Записывает в TestLabel значение GetActorLabel()
273   Если ( TestName )
275     Если ( bIsEnabled )
277       Вызывает TestName->SetTextRenderColor(FColor(45, 255, 0))
278       Вызывает TestName->SetText(FText::FromString(GetActorLabel()))
280     Иначе
282       Вызывает TestName->SetTextRenderColor(FColor(55, 55, 55))
283       Вызывает TestName->SetText(FText::FromString(GetActorLabel() + TEXT("\n") + TEXT("# Disabled #")))
```

<a id="sym-946812"></a>

## AFunctionalTest::RunTest

Source/Developer/FunctionalTesting/Private/FunctionalTest.cpp, строка 291 · function

```
bool AFunctionalTest::RunTest(const TArray<FString> & Params)
```

AST · строки 291–365

```
293 Вызывает SCOPE_CYCLE_COUNTER(STAT_FunctionalTest_RunTest)
294 Объявляет — UWorld* World = GetWorld();
295 Ветка препроцессора — #if WITH_EDITOR
296   Объявляет — const bool bIsEditorOnlyObject = IsEditorOnlyObject(this);
297   Объявляет — const bool bIsEditorOnlyLoadedInPIE = IsEditorOnlyLoadedInPIE();
299   Вызывает ensure(World->HasBegunPlay() || (World->WorldType == EWorldType::Editor && bIsEditorOnlyObject && !bIsEditorOnlyLoadedInPIE))
301   Если (bIsEditorOnlyObject && !bIsEditorOnlyLoadedInPIE)
303     Если (GetLinkerCustomVersion(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::FunctionalTestCanRunInEditorWorld)
305       Вызывает AddWarning(FString::Printf(TEXT("%s changed behavior, return true in IsEditorOnlyLoadedInPIE to run in PIE world, otherwise resave the asset to acknowledge behavior change"), *GetName()))
308   Ветка препроцессора — #else
309     Вызывает ensure(World->HasBegunPlay())
312 Объявляет — FFunctionalTestBase* FunctionalTest = static_cast<FFunctionalTestBase*>(FAutomationTestFramework::Get().GetCurrentTest());
316 Объявляет — TOptional<bool> bSuppressErrors, bSuppressWarnings, bWarningsAreErrors;
318 Если (LogErrorHandling != EFunctionalTestLogHandling::ProjectDefault)
320   Записывает в bSuppressErrors значение LogErrorHandling == EFunctionalTestLogHandling::OutputIgnored ? true : false
323 Если (LogWarningHandling != EFunctionalTestLogHandling::ProjectDefault)
326   Записывает в bSuppressWarnings значение LogWarningHandling == EFunctionalTestLogHandling::OutputIgnored ? true : false
327   Записывает в bWarningsAreErrors значение LogWarningHandling == EFunctionalTestLogHandling::OutputIsError
330 Если (FunctionalTest)
332   Вызывает FunctionalTest->SetLogErrorAndWarningHandling(bSuppressErrors, bSuppressWarnings, bWarningsAreErrors)
333   Вызывает FunctionalTest->SetFunctionalTestRunning(TestLabel)
334   Если (FAutomationTestFramework::NeedLogBPTestMetadata() && GIsAutomationTesting)
336     Вызывает AddInfo(FString::Printf(TEXT("[Owner] %s"), *Author))
337     Вызывает AddInfo(FString::Printf(TEXT("[Description] %s"), *Description))
338     Вызывает AddInfo(FString::Printf(TEXT("[TestTags] %s"), *TestTags))
342 Записывает в FailureMessage значение TEXT("")
347 Записывает в RunFrame значение GFrameNumber
348 Записывает в RunTime значение (float)World->GetTimeSeconds()
350 Записывает в TotalTime значение 0.f
351 Если (TimeLimit >= 0)
353   Вызывает SetActorTickEnabled(true)
356 Записывает в bIsReady значение false
357 Записывает в bIsRunning значение true
359 Вызывает GoToObservationPoint()
361 Вызывает PrepareTest()
362 Вызывает OnTestPrepare.Broadcast()
364 Возвращает true
```

<a id="sym-946813"></a>

## AFunctionalTest::PrepareTest

Source/Developer/FunctionalTesting/Private/FunctionalTest.cpp, строка 367 · function

```
void AFunctionalTest::PrepareTest()
```

AST · строки 367–371

```
369 Вызывает SCOPE_CYCLE_COUNTER(STAT_FunctionalTest_PrepareTest)
370 Вызывает ReceivePrepareTest()
```

<a id="sym-946814"></a>

## AFunctionalTest::StartTest

Source/Developer/FunctionalTesting/Private/FunctionalTest.cpp, строка 373 · function

```
void AFunctionalTest::StartTest()
```

AST · строки 373–382

```
375 Вызывает SCOPE_CYCLE_COUNTER(STAT_FunctionalTest_StartTest)
376 Записывает в TotalTime значение 0.f
377 Записывает в StartFrame значение GFrameNumber
378 Записывает в StartTime значение (float)GetWorld()->GetTimeSeconds()
380 Вызывает ReceiveStartTest()
381 Вызывает OnTestStart.Broadcast()
```

<a id="sym-946815"></a>

## AFunctionalTest::OnTimeout

Source/Developer/FunctionalTesting/Private/FunctionalTest.cpp, строка 384 · function

```
void AFunctionalTest::OnTimeout()
```

AST · строки 384–400

```
386 Объявляет — FText FailureReason;
388 Если (bIsReady)
390   Записывает в FailureReason значение FText::Format(NSLOCTEXT("FunctionalTest", "TimeOutInTest", "{0}. Test timed out in {1} seconds"), TimesUpMessage, FText::AsNumber(TotalTime))
393 Иначе
395   Записывает в FailureReason значение FText::Format(NSLOCTEXT("FunctionalTest", "TimeOutInTestPrep", "{0}. Test preparation timed out in {1} seconds"), TimesUpMessage, FText::AsNumber(TotalTime))
399 Вызывает FinishTest(TimesUpResult, FailureReason.ToString())
```

<a id="sym-946816"></a>

## AFunctionalTest::Tick

Source/Developer/FunctionalTesting/Private/FunctionalTest.cpp, строка 402 · function

```
void AFunctionalTest::Tick(float DeltaSeconds)
```

AST · строки 402–446

```
405 Если ( bIsRunning == false )
407   Завершает вызов без значения
409 Вызывает SCOPE_CYCLE_COUNTER(STAT_FunctionalTest_TickTest)
412 Если (bShouldDelayGarbageCollection)
415   Вызывает GEngine->DelayGarbageCollection()
418 Обновляет TotalTime операцией += с DeltaSeconds
420 Если ( !bIsReady )
422   Записывает в bIsReady значение IsReady()
425   Если ( bIsReady )
427     Вызывает StartTest()
429   Иначе
431     Если (PreparationTimeLimit > 0.f && TotalTime > PreparationTimeLimit)
433       Вызывает OnTimeout()
437 Иначе
439   Если (TimeLimit > 0.f && TotalTime > TimeLimit)
441     Вызывает OnTimeout()
445 Вызывает Super::Tick(DeltaSeconds)
```

<a id="sym-946817"></a>

## AFunctionalTest::IsReady_Implementation

Source/Developer/FunctionalTesting/Private/FunctionalTest.cpp, строка 448 · function

```
bool AFunctionalTest::IsReady_Implementation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 448–451

```
450 Возвращает true
```

<a id="sym-946818"></a>

## AFunctionalTest::FinishTest

Source/Developer/FunctionalTesting/Private/FunctionalTest.cpp, строка 453 · function

```
void AFunctionalTest::FinishTest(EFunctionalTestResult TestResult,const FString & Message)
```

AST · строки 453–522

```
455 Если (bIsRunning == false)
458   Завершает вызов без значения
460 Вызывает SCOPE_CYCLE_COUNTER(STAT_FunctionalTest_FinishTest)
464 Записывает в Result значение TestResult
466 Выбор ветви — switch (TestResult)
468   Ветка EFunctionalTestResult::Invalid
469   Ветка EFunctionalTestResult::Error
470   Ветка EFunctionalTestResult::Failed
471     Вызывает AddError(FString::Printf(TEXT("FinishTest TestResult=%s. %s"), *LexToString(TestResult), *Message))
472     Выходит из ближайшего цикла или switch — break;
474   Ветка EFunctionalTestResult::Running
475     Вызывает AddWarning(FString::Printf(TEXT("FinishTest TestResult=%s. %s"), *LexToString(TestResult), *Message))
476     Выходит из ближайшего цикла или switch — break;
478   Ветка default
479     Если (!Message.IsEmpty())
481       Вызывает LogStep(ELogVerbosity::Log, *Message)
483     Выходит из ближайшего цикла или switch — break;
486 Если (FFunctionalTestBase* FunctionalTest = static_cast<FFunctionalTestBase*>(FAutomationTestFramework::Get().GetCurrentTest()))
488   Вызывает FunctionalTest->SetFunctionalTestComplete(TestLabel)
491 Записывает в bIsRunning значение false
492 Вызывает SetActorTickEnabled(false)
494 Вызывает ReceiveTestFinished()
495 Вызывает OnTestFinished.Broadcast()
497 Объявляет — TObjectPtr<AActor>* ActorToDestroy = AutoDestroyActors.GetData();
499 Цикл — for (int32 ActorIndex = 0; ActorIndex < AutoDestroyActors.Num(); ++ActorIndex, ++ActorToDestroy)
501   Если (*ActorToDestroy != NULL)
504     Вызывает (*ActorToDestroy)->SetLifeSpan( 0.01f )
508 Вызывает AutoDestroyActors.Reset()
511 Вызывает GEngine->ForceGarbageCollection()
519 Вызывает TestFinishedObserver.ExecuteIfBound(this)
521 Записывает в EnvSetup значение nullptr
```

<a id="sym-946819"></a>

## AFunctionalTest::EndPlay

Source/Developer/FunctionalTesting/Private/FunctionalTest.cpp, строка 524 · function

```
void AFunctionalTest::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

AST · строки 524–536

```
527 Если (bIsRunning)
530   Вызывает FinishTest(EFunctionalTestResult::Invalid, TEXT("Test was aborted"))
533 Вызывает TestFinishedObserver.Unbind()
535 Вызывает Super::EndPlay(EndPlayReason)
```

<a id="sym-946820"></a>

## AFunctionalTest::CleanUp

Source/Developer/FunctionalTesting/Private/FunctionalTest.cpp, строка 538 · function

```
void AFunctionalTest::CleanUp()
```

AST · строки 538–541

```
540 Записывает в FailureMessage значение TEXT("")
```

<a id="sym-946821"></a>

## AFunctionalTest::IsRunning

Source/Developer/FunctionalTesting/Private/FunctionalTest.cpp, строка 543 · function

```
bool AFunctionalTest::IsRunning() const
```

AST · строки 543–546

```
545 Возвращает bIsRunning
```

<a id="sym-946822"></a>

## AFunctionalTest::IsEnabled

Source/Developer/FunctionalTesting/Private/FunctionalTest.cpp, строка 548 · function

```
bool AFunctionalTest::IsEnabled() const
```

AST · строки 548–551

```
550 Возвращает bIsEnabled
```

<a id="sym-946823"></a>

## AFunctionalTest::IsEnabledInWorld

Source/Developer/FunctionalTesting/Private/FunctionalTest.cpp, строка 553 · function

```
bool AFunctionalTest::IsEnabledInWorld(const UWorld * World) const
```

AST · строки 553–563

```
555 Если (bIsInSublevel)
557   Возвращает World != nullptr && World->GetFName() == PersistentLevelName ? bIsEnabled : false
562 Возвращает bIsEnabled
```

<a id="sym-946824"></a>

## AFunctionalTest::LogMessage

Source/Developer/FunctionalTesting/Private/FunctionalTest.cpp, строка 566 · function

```
void AFunctionalTest::LogMessage(const FString & Message)
```

AST · строки 566–572

```
568 Вызывает UE_LOGF(LogFunctionalTest, Log, "%ls", *Message)
569 Вызывает UE_VLOG(this, LogFunctionalTest, Log , TEXT("%s> %s") , *TestLabel, *Message)
```

<a id="sym-946825"></a>

## AFunctionalTest::SetTimeLimit

Source/Developer/FunctionalTesting/Private/FunctionalTest.cpp, строка 574 · function

```
void AFunctionalTest::SetTimeLimit(float InTimeLimit,EFunctionalTestResult InResult)
```

AST · строки 574–595

```
576 Если (InTimeLimit < 0.f)
578   Вызывает UE_VLOG(this, LogFunctionalTest, Warning , TEXT("%s> Trying to set TimeLimit to less than 0. Falling back to 0 (infinite).") , *TestLabel)
582   Записывает в InTimeLimit значение 0.f
584 Записывает в TimeLimit значение InTimeLimit
586 Если (InResult == EFunctionalTestResult::Invalid)
588   Вызывает UE_VLOG(this, LogFunctionalTest, Warning , TEXT("%s> Trying to set test Result to \'Invalid\'. Falling back to \'Failed\'") , *TestLabel)
592   Записывает в InResult значение EFunctionalTestResult::Failed
594 Записывает в TimesUpResult значение InResult
```

<a id="sym-946826"></a>

## AFunctionalTest::GatherRelevantActors

Source/Developer/FunctionalTesting/Private/FunctionalTest.cpp, строка 597 · function

```
void AFunctionalTest::GatherRelevantActors(TArray<AActor * > & OutActors) const
```

AST · строки 597–613

```
599 Если (ObservationPoint)
601   Вызывает OutActors.AddUnique(ObservationPoint)
604 Перебор — for (auto Actor : AutoDestroyActors)
606   Если (Actor)
608     Вызывает OutActors.AddUnique(Actor)
612 Вызывает OutActors.Append(DebugGatherRelevantActors())
```

<a id="sym-946827"></a>

## AFunctionalTest::AddRerun

Source/Developer/FunctionalTesting/Private/FunctionalTest.cpp, строка 615 · function

```
void AFunctionalTest::AddRerun(FName Reason)
```

Передаёт управление RerunCauses.Add с аргументами Reason. Сам вызов записан как отдельная инструкция.

AST · строки 615–618

```
617 Вызывает RerunCauses.Add(Reason)
```

<a id="sym-946828"></a>

## AFunctionalTest::GetCurrentRerunReason

Source/Developer/FunctionalTesting/Private/FunctionalTest.cpp, строка 620 · function

```
FName AFunctionalTest::GetCurrentRerunReason() const
```

AST · строки 620–623

```
622 Возвращает CurrentRerunCause
```

<a id="sym-946829"></a>

## AFunctionalTest::SetConsoleVariable

Source/Developer/FunctionalTesting/Private/FunctionalTest.cpp, строка 625 · function

```
void AFunctionalTest::SetConsoleVariable(const FString & Name,const FString & InValue)
```

AST · строки 625–633

```
628 Если (!EnvSetup.IsValid())
630   Записывает в EnvSetup значение FScopedTestEnvironment::Get()
632 Вызывает EnvSetup->SetConsoleVariableValue(Name, InValue)
```

<a id="sym-946830"></a>

## AFunctionalTest::SetConsoleVariableFromInteger

Source/Developer/FunctionalTesting/Private/FunctionalTest.cpp, строка 635 · function

```
void AFunctionalTest::SetConsoleVariableFromInteger(const FString & Name,const int32 InValue)
```

AST · строки 635–638

```
637 Вызывает SetConsoleVariable(Name, FString::FromInt(InValue))
```

<a id="sym-946831"></a>

## AFunctionalTest::SetConsoleVariableFromFloat

Source/Developer/FunctionalTesting/Private/FunctionalTest.cpp, строка 640 · function

```
void AFunctionalTest::SetConsoleVariableFromFloat(const FString & Name,const float InValue)
```

AST · строки 640–643

```
642 Вызывает SetConsoleVariable(Name, FString::SanitizeFloat(InValue))
```

<a id="sym-946832"></a>

## AFunctionalTest::SetConsoleVariableFromBoolean

Source/Developer/FunctionalTesting/Private/FunctionalTest.cpp, строка 645 · function

```
void AFunctionalTest::SetConsoleVariableFromBoolean(const FString & Name,const bool InValue)
```

AST · строки 645–648

```
647 Вызывает SetConsoleVariable(Name, FString::FromInt(InValue))
```

<a id="sym-946833"></a>

## AFunctionalTest::RegisterAutoDestroyActor

Source/Developer/FunctionalTesting/Private/FunctionalTest.cpp, строка 650 · function

```
void AFunctionalTest::RegisterAutoDestroyActor(AActor * ActorToAutoDestroy)
```

Передаёт управление AutoDestroyActors.AddUnique с аргументами ActorToAutoDestroy. Сам вызов записан как отдельная инструкция.

AST · строки 650–653

```
652 Вызывает AutoDestroyActors.AddUnique(ActorToAutoDestroy)
```

<a id="sym-946834"></a>

## AFunctionalTest::PostLoad

Source/Developer/FunctionalTesting/Private/FunctionalTest.cpp, строка 657 · function

```
void AFunctionalTest::PostLoad()
```

AST · строки 657–664

```
659 Вызывает Super::PostLoad()
661 Вызывает SetFlags(RF_Transactional)
663 Записывает в PreviousTestTags значение TestTags
```

<a id="sym-946835"></a>

## AFunctionalTest::PostEditChangeProperty

Source/Developer/FunctionalTesting/Private/FunctionalTest.cpp, строка 666 · function

```
void AFunctionalTest::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 666–721

```
668 Объявляет — static const FName NAME_FunctionalTesting = FName(TEXT("Functional Testing"));
669 Объявляет — static const FName NAME_TimeLimit = FName(TEXT("TimeLimit"));
670 Объявляет — static const FName NAME_TimesUpResult = FName(TEXT("TimesUpResult"));
671 Объявляет — static const FName NAME_TestTags = FName(TEXT("TestTags"));
673 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
675 Если (PropertyChangedEvent.Property != NULL)
677   Если (FObjectEditorUtils::GetCategoryFName(PropertyChangedEvent.Property) == NAME_FunctionalTesting)
680     Если (PropertyChangedEvent.Property->GetFName() == NAME_TimeLimit)
682       Если (TimeLimit < 0.f)
684         Записывает в TimeLimit значение 0.f
687     Иначе
687       Если (PropertyChangedEvent.Property->GetFName() == NAME_TimesUpResult)
689         Если (TimesUpResult == EFunctionalTestResult::Invalid)
691           Записывает в TimesUpResult значение EFunctionalTestResult::Failed
694       Иначе
694         Если (PropertyChangedEvent.Property->GetFName() == NAME_TestTags && !TestTags.IsEmpty())
696           Объявляет — bool bContinueEdit = true;
698           Если (EAppReturnType::Yes == FMessageDialog::Open(EAppMsgType::YesNo, FText::FromString(TEXT("Editing asset tags are being deprecated and \"Edit Test Tags\" should be used instead. Continue?"))))
700             Записывает в PreviousTestTags значение TestTags
702           Иначе
704             Записывает в bContinueEdit значение false
705             Записывает в TestTags значение PreviousTestTags
708           Если (bContinueEdit)
710             Объявляет — const FString FullTestName = GetBeautifiedName();
711             Если (!FullTestName.IsEmpty())
713               Объявляет — FAutomationTestFramework& TestFramework = FAutomationTestFramework::Get();
714               Вызывает TestFramework.UnregisterAutomationTestTags(FullTestName)
715               Вызывает TestFramework.RegisterAutomationTestTags(FullTestName, TestTags)
```

<a id="sym-946836"></a>

## AFunctionalTest::GetBeautifiedName

Source/Developer/FunctionalTesting/Private/FunctionalTest.cpp, строка 723 · function

```
FString AFunctionalTest::GetBeautifiedName()
```

AST · строки 723–740

```
725 Если (const ULevel* Level = GetLevel())
727   Если (const UPackage* Package = Level->GetPackage())
729     Объявляет — FSoftObjectPath CurrentMapPath = FSoftObjectPath(this->GetLevel()->GetPackage());
730     Объявляет — FAssetData MapAsset = IAssetRegistry::Get()->GetAssetByObjectPath(CurrentMapPath);
731     Объявляет — const FString PartialSuiteName = MapPackageToAutomationPath(MapAsset);
732     Объявляет — const FString FullBeautifiedName(PartialSuiteName + TEXT(".") + *GetActorLabel());
733     Объявляет — const FString FullTestName(TEXT("Project.Functional Tests." + FullBeautifiedName));
735     Возвращает FullTestName
739 Возвращает TEXT("")
```

<a id="sym-946837"></a>

## AFunctionalTest::GetAssetRegistryTags

Source/Developer/FunctionalTesting/Private/FunctionalTest.cpp, строка 742 · function

```
void AFunctionalTest::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

AST · строки 742–752

```
744 Вызывает Super::GetAssetRegistryTags(Context)
746 Если (IsPackageExternal() && IsEnabled())
748   Объявляет — const FString TestActor = GetActorLabel() + TEXT("|") + GetName() + TEXT("|") + TestTags;
749   Объявляет — const TCHAR* TestCategory = IsEditorOnlyObject(this) ? TEXT("TestNameEditor") : TEXT("TestName");
750   Вызывает Context.AddTag(UObject::FAssetRegistryTag(TestCategory, TestActor, UObject::FAssetRegistryTag::TT_Hidden))
```

<a id="sym-946838"></a>

## AFunctionalTest::OnSelectObject

Source/Developer/FunctionalTesting/Private/FunctionalTest.cpp, строка 754 · function

```
void AFunctionalTest::OnSelectObject(UObject * NewSelection)
```

AST · строки 754–761

```
756 Объявляет — AFunctionalTest* AsFTest = Cast<AFunctionalTest>(NewSelection);
757 Если (AsFTest)
759   Вызывает AsFTest->MarkComponentsRenderStateDirty()
```

<a id="sym-946839"></a>

## AFunctionalTest::GoToObservationPoint

Source/Developer/FunctionalTesting/Private/FunctionalTest.cpp, строка 765 · function

```
void AFunctionalTest::GoToObservationPoint()
```

AST · строки 765–802

```
767 Если (ObservationPoint == nullptr)
769   Завершает вызов без значения
772 Объявляет — UWorld* World = GetWorld();
773 Если (World && World->GetGameInstance())
775   Объявляет — APlayerController* TargetPC = nullptr;
776   Цикл — for (FConstPlayerControllerIterator PCIterator = World->GetPlayerControllerIterator(); PCIterator; ++PCIterator)
778     Объявляет — APlayerController* PC = PCIterator->Get();
782     Если (PC && !PC->IsA(ADebugCameraController::StaticClass()))
784       Записывает в TargetPC значение PC
785       Выходит из ближайшего цикла или switch — break;
789   Если (TargetPC)
791     Если (TargetPC->GetPawn())
793       Вызывает TargetPC->GetPawn()->TeleportTo(ObservationPoint->GetActorLocation(), ObservationPoint->GetActorRotation(), /*bIsATest=*/false, /*bNoCheck=*/true)
794       Вызывает TargetPC->SetControlRotation(ObservationPoint->GetActorRotation())
796     Иначе
798       Вызывает TargetPC->SetViewTarget(ObservationPoint)
```

<a id="sym-946840"></a>

## AFunctionalTest::GetSpriteComponent

Source/Developer/FunctionalTesting/Private/FunctionalTest.cpp, строка 805 · function

```
UBillboardComponent * AFunctionalTest::GetSpriteComponent()
```

AST · строки 805–808

```
807 Возвращает SpriteComponent
```

<a id="sym-946841"></a>

## AFunctionalTest::AssertTrue

Source/Developer/FunctionalTesting/Private/FunctionalTest.cpp, строка 812 · function

```
bool AFunctionalTest::AssertTrue(bool Condition,const FString & Message,const UObject * ContextObject)
```

AST · строки 812–824

```
814 Если ( !Condition )
816   Вызывает LogStep(ELogVerbosity::Error, FString::Printf(TEXT("Assertion in Blueprint failed: '%s' for context '%s'"), *Message, ContextObject ? *ContextObject->GetName() : TEXT("")))
817   Возвращает false
819 Иначе
821   Вызывает LogStep(ELogVerbosity::Log, FString::Printf(TEXT("Assertion passed (%s)"), *Message))
822   Возвращает true
```

<a id="sym-946842"></a>

## AFunctionalTest::AssertFalse

Source/Developer/FunctionalTesting/Private/FunctionalTest.cpp, строка 826 · function

```
bool AFunctionalTest::AssertFalse(bool Condition,const FString & Message,const UObject * ContextObject)
```

Возвращает результат AssertTrue с аргументами !Condition, Message, ContextObject. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 826–829

```
828 Возвращает AssertTrue(!Condition, Message, ContextObject)
```

<a id="sym-946843"></a>

## AFunctionalTest::AssertIsValid

Source/Developer/FunctionalTesting/Private/FunctionalTest.cpp, строка 831 · function

```
bool AFunctionalTest::AssertIsValid(UObject * Object,const FString & Message,const UObject * ContextObject)
```

AST · строки 831–843

```
833 Если ( !IsValid(Object) )
835   Вызывает LogStep(ELogVerbosity::Error, FString::Printf(TEXT("Invalid object: '%s' for context '%s'"), *Message, ContextObject ? *ContextObject->GetName() : TEXT("")))
836   Возвращает false
838 Иначе
840   Вызывает LogStep(ELogVerbosity::Log, FString::Printf(TEXT("Valid object: (%s)"), *Message))
841   Возвращает true
```

<a id="sym-946844"></a>

## AFunctionalTest::AssertValue_Int

Source/Developer/FunctionalTesting/Private/FunctionalTest.cpp, строка 845 · function

```
bool AFunctionalTest::AssertValue_Int(int32 Actual,EComparisonMethod ShouldBe,int32 Expected,const FString & What,const UObject * ContextObject)
```

AST · строки 845–857

```
847 Если ( !PerformComparison(Actual, Expected, ShouldBe) )
849   Вызывает LogStep(ELogVerbosity::Error, FString::Printf(TEXT("%s: expected {%d} to be %s {%d} for context '%s'"), *What, Actual, *GetComparisonAsString(ShouldBe), Expected, ContextObject ? *ContextObject->GetName() : TEXT("")))
850   Возвращает false
852 Иначе
854   Вызывает LogStep(ELogVerbosity::Log, FString::Printf(TEXT("%s: expected {%d} to be %s {%d} for context '%s'"), *What, Actual, *GetComparisonAsString(ShouldBe), Expected, ContextObject ? *ContextObject->GetName() : TEXT("")))
855   Возвращает true
```

<a id="sym-946845"></a>

## AFunctionalTest::AssertValue_Float

Source/Developer/FunctionalTesting/Private/FunctionalTest.cpp, строка 859 · function

```
bool AFunctionalTest::AssertValue_Float(float Actual,EComparisonMethod ShouldBe,float Expected,const FString & What,const UObject * ContextObject)
```

AST · строки 859–871

```
861 Если ( !PerformComparison(Actual, Expected, ShouldBe) )
863   Вызывает LogStep(ELogVerbosity::Error, FString::Printf(TEXT("%s: expected {%f} to be %s {%f} for context '%s'"), *What, Actual, *GetComparisonAsString(ShouldBe), Expected, ContextObject ? *ContextObject->GetName() : TEXT("")))
864   Возвращает false
866 Иначе
868   Вызывает LogStep(ELogVerbosity::Log, FString::Printf(TEXT("%s: expected {%f} to be %s {%f} for context '%s'"), *What, Actual, *GetComparisonAsString(ShouldBe), Expected, ContextObject ? *ContextObject->GetName() : TEXT("")))
869   Возвращает true
```

<a id="sym-946846"></a>

## AFunctionalTest::AssertValue_Double

Source/Developer/FunctionalTesting/Private/FunctionalTest.cpp, строка 873 · function

```
bool AFunctionalTest::AssertValue_Double(double Actual,EComparisonMethod ShouldBe,double Expected,const FString & What,const UObject * ContextObject)
```

AST · строки 873–885

```
875 Если ( !PerformComparison(Actual, Expected, ShouldBe) )
877   Вызывает LogStep(ELogVerbosity::Error, FString::Printf(TEXT("%s: expected {%lf} to be %s {%lf} for context '%s'"), *What, Actual, *GetComparisonAsString(ShouldBe), Expected, ContextObject ? *ContextObject->GetName() : TEXT("")))
878   Возвращает false
880 Иначе
882   Вызывает LogStep(ELogVerbosity::Log, FString::Printf(TEXT("%s: expected {%lf} to be %s {%lf} for context '%s'"), *What, Actual, *GetComparisonAsString(ShouldBe), Expected, ContextObject ? *ContextObject->GetName() : TEXT("")))
883   Возвращает true
```

<a id="sym-946847"></a>

## AFunctionalTest::AssertValue_DateTime

Source/Developer/FunctionalTesting/Private/FunctionalTest.cpp, строка 887 · function

```
bool AFunctionalTest::AssertValue_DateTime(FDateTime Actual,EComparisonMethod ShouldBe,FDateTime Expected,const FString & What,const UObject * ContextObject)
```

AST · строки 887–899

```
889 Если ( !PerformComparison(Actual, Expected, ShouldBe) )
891   Вызывает LogStep(ELogVerbosity::Error, FString::Printf(TEXT("%s: expected {%s} to be %s {%s} for context '%s'"), *What, *Actual.ToString(), *GetComparisonAsString(ShouldBe), *Expected.ToString(), ContextObject ? *ContextObject->GetName() : TEXT("")))
892   Возвращает false
894 Иначе
896   Вызывает LogStep(ELogVerbosity::Log, FString::Printf(TEXT("DateTime assertion passed (%s)"), *What))
897   Возвращает true
```

<a id="sym-946848"></a>

## AFunctionalTest::AssertEqual_Float

Source/Developer/FunctionalTesting/Private/FunctionalTest.cpp, строка 901 · function

```
bool AFunctionalTest::AssertEqual_Float(const float Actual,const float Expected,const FString & What,const float Tolerance,const UObject * ContextObject)
```

AST · строки 901–913

```
903 Если ( !FMath::IsNearlyEqual(Actual, Expected, Tolerance) )
905   Вызывает LogStep(ELogVerbosity::Error, FString::Printf(TEXT("Expected '%s' to be {%f}, but it was {%f} within tolerance {%f} for context '%s'"), *What, Expected, Actual, Tolerance, ContextObject ? *ContextObject->GetName() : TEXT("")))
906   Возвращает false
908 Иначе
910   Вызывает LogStep(ELogVerbosity::Log, FString::Printf(TEXT("Float assertion passed (%s)"), *What))
911   Возвращает true
```

<a id="sym-946849"></a>

## AFunctionalTest::AssertEqual_Double

Source/Developer/FunctionalTesting/Private/FunctionalTest.cpp, строка 915 · function

```
bool AFunctionalTest::AssertEqual_Double(const double Actual,const double Expected,const FString & What,const double Tolerance,const UObject * ContextObject)
```

AST · строки 915–927

```
917 Если ( !FMath::IsNearlyEqual(Actual, Expected, Tolerance) )
919   Вызывает LogStep(ELogVerbosity::Error, FString::Printf(TEXT("Expected '%s' to be {%lf}, but it was {%lf} within tolerance {%lf} for context '%s'"), *What, Expected, Actual, Tolerance, ContextObject ? *ContextObject->GetName() : TEXT("")))
920   Возвращает false
922 Иначе
924   Вызывает LogStep(ELogVerbosity::Log, FString::Printf(TEXT("Double assertion passed (%s)"), *What))
925   Возвращает true
```

<a id="sym-946850"></a>

## AFunctionalTest::AssertEqual_Bool

Source/Developer/FunctionalTesting/Private/FunctionalTest.cpp, строка 929 · function

```
bool AFunctionalTest::AssertEqual_Bool(const bool Actual,const bool Expected,const FString & What,const UObject * ContextObject)
```

AST · строки 929–941

```
931 Если (Actual != Expected)
933   Вызывает LogStep(ELogVerbosity::Error, FString::Printf(TEXT("Expected '%s' to be {%d}, but it was {%d} for context '%s'"), *What, Expected, Actual, ContextObject ? *ContextObject->GetName() : TEXT("")))
934   Возвращает false
936 Иначе
938   Вызывает LogStep(ELogVerbosity::Log, FString::Printf(TEXT("Bool assertion passed (%s)"), *What))
939   Возвращает true
```

<a id="sym-946851"></a>

## AFunctionalTest::AssertEqual_Int

Source/Developer/FunctionalTesting/Private/FunctionalTest.cpp, строка 943 · function

```
bool AFunctionalTest::AssertEqual_Int(const int32 Actual,const int32 Expected,const FString & What,const UObject * ContextObject)
```

AST · строки 943–955

```
945 Если (Actual != Expected)
947   Вызывает LogStep(ELogVerbosity::Error, FString::Printf(TEXT("Expected '%s' to be {%d}, but it was {%d} for context '%s'"), *What, Expected, Actual, ContextObject ? *ContextObject->GetName() : TEXT("")))
948   Возвращает false
950 Иначе
952   Вызывает LogStep(ELogVerbosity::Log, FString::Printf(TEXT("Bool assertion passed (%s)"), *What))
953   Возвращает true
```

<a id="sym-946852"></a>

## AFunctionalTest::AssertEqual_Name

Source/Developer/FunctionalTesting/Private/FunctionalTest.cpp, строка 957 · function

```
bool AFunctionalTest::AssertEqual_Name(const FName Actual,const FName Expected,const FString & What,const UObject * ContextObject)
```

AST · строки 957–969

```
959 Если (Actual != Expected)
961   Вызывает LogStep(ELogVerbosity::Error, FString::Printf(TEXT("Expected '%s' to be {%s}, but it was {%s} for context '%s'"), *What, *Expected.ToString(), *Actual.ToString(), ContextObject ? *ContextObject->GetName() : TEXT("")))
962   Возвращает false
964 Иначе
966   Вызывает LogStep(ELogVerbosity::Log, FString::Printf(TEXT("FName assertion passed (%s)"), *What))
967   Возвращает true
```

<a id="sym-946853"></a>

## AFunctionalTest::AssertEqual_Object

Source/Developer/FunctionalTesting/Private/FunctionalTest.cpp, строка 971 · function

```
bool AFunctionalTest::AssertEqual_Object(UObject * Actual,UObject * Expected,const FString & What,const UObject * ContextObject)
```

AST · строки 971–983

```
973 Если (Actual != Expected)
975   Вызывает LogStep(ELogVerbosity::Error, FString::Printf(TEXT("Expected '%s' to be {%s}, but it was {%s} for context '%s'"), *What, *GetNameSafe(Expected), *GetNameSafe(Actual), ContextObject ? *ContextObject->GetName() : TEXT("")))
976   Возвращает false
978 Иначе
980   Вызывает LogStep(ELogVerbosity::Log, FString::Printf(TEXT("Object assertion passed (%s)"), *What))
981   Возвращает true
```

<a id="sym-946854"></a>

## AFunctionalTest::AssertEqual_Transform

Source/Developer/FunctionalTesting/Private/FunctionalTest.cpp, строка 985 · function

```
bool AFunctionalTest::AssertEqual_Transform(const FTransform & Actual,const FTransform & Expected,const FString & What,const float Tolerance,const UObject * ContextObject)
```

AST · строки 985–997

```
987 Если ( !Expected.Equals(Actual, Tolerance) )
989   Вызывает LogStep(ELogVerbosity::Error, FString::Printf(TEXT("Expected '%s' to be {%s}, but it was {%s} within tolerance {%f} for context '%s'"), *What, *TransformToString(Expected), *TransformToString(Actual), Tolerance, ContextObject ? *ContextObject->GetName() : TEXT("")))
990   Возвращает false
992 Иначе
994   Вызывает LogStep(ELogVerbosity::Log, FString::Printf(TEXT("Transform assertion passed (%s)"), *What))
995   Возвращает true
```

<a id="sym-946855"></a>

## AFunctionalTest::AssertNotEqual_Transform

Source/Developer/FunctionalTesting/Private/FunctionalTest.cpp, строка 999 · function

```
bool AFunctionalTest::AssertNotEqual_Transform(const FTransform & Actual,const FTransform & NotExpected,const FString & What,const UObject * ContextObject)
```

AST · строки 999–1011

```
1001 Если ( NotExpected.Equals(Actual) )
1003   Вызывает LogStep(ELogVerbosity::Error, FString::Printf(TEXT("Expected '%s' not to be {%s} for context '%s'"), *What, *TransformToString(NotExpected), ContextObject ? *ContextObject->GetName() : TEXT("")))
1004   Возвращает false
1006 Иначе
1008   Вызывает LogStep(ELogVerbosity::Log, FString::Printf(TEXT("Transform assertion passed (%s)"), *What))
1009   Возвращает true
```

<a id="sym-946856"></a>

## AFunctionalTest::AssertEqual_Rotator

Source/Developer/FunctionalTesting/Private/FunctionalTest.cpp, строка 1013 · function

```
bool AFunctionalTest::AssertEqual_Rotator(FRotator Actual,FRotator Expected,const FString & What,const float Tolerance,const UObject * ContextObject)
```

AST · строки 1013–1025

```
1015 Если ( !Expected.Equals(Actual, Tolerance) )
1017   Вызывает LogStep(ELogVerbosity::Error, FString::Printf(TEXT("Expected '%s' to be {%s} but it was {%s} within tolerance {%f} for context '%s'"), *What, *Expected.ToString(), *Actual.ToString(), Tolerance, ContextObject ? *ContextObject->GetName() : TEXT("")))
1018   Возвращает false
1020 Иначе
1022   Вызывает LogStep(ELogVerbosity::Log, FString::Printf(TEXT("Rotator assertion passed (%s)"), *What))
1023   Возвращает true
```

<a id="sym-946857"></a>

## AFunctionalTest::AssertEqual_RotatorOrientation

Source/Developer/FunctionalTesting/Private/FunctionalTest.cpp, строка 1027 · function

```
bool AFunctionalTest::AssertEqual_RotatorOrientation(FRotator Actual,FRotator Expected,const FString & What,float Tolerance,const UObject * ContextObject)
```

AST · строки 1027–1039

```
1029 Если ( !Expected.EqualsOrientation(Actual, Tolerance) )
1031   Вызывает LogStep(ELogVerbosity::Error, FString::Printf(TEXT("Expected '%s' to be {%s} but it was {%s} within tolerance {%f} for context '%s'"), *What, *Expected.ToString(), *Actual.ToString(), Tolerance, ContextObject ? *ContextObject->GetName() : TEXT("")))
1032   Возвращает false
1034 Иначе
1036   Вызывает LogStep(ELogVerbosity::Log, FString::Printf(TEXT("Rotator assertion passed (%s)"), *What))
1037   Возвращает true
```

<a id="sym-946858"></a>

## AFunctionalTest::AssertNotEqual_Rotator

Source/Developer/FunctionalTesting/Private/FunctionalTest.cpp, строка 1041 · function

```
bool AFunctionalTest::AssertNotEqual_Rotator(FRotator Actual,FRotator NotExpected,const FString & What,const UObject * ContextObject)
```

AST · строки 1041–1053

```
1043 Если ( NotExpected.Equals(Actual) )
1045   Вызывает LogStep(ELogVerbosity::Error, FString::Printf(TEXT("Expected '%s' not to be {%s} for context '%s'"), *What, *NotExpected.ToString(), ContextObject ? *ContextObject->GetName() : TEXT("")))
1046   Возвращает false
1048 Иначе
1050   Вызывает LogStep(ELogVerbosity::Log, FString::Printf(TEXT("Rotator assertion passed (%s)"), *What))
1051   Возвращает true
```

<a id="sym-946859"></a>

## AFunctionalTest::AssertEqual_Vector

Source/Developer/FunctionalTesting/Private/FunctionalTest.cpp, строка 1055 · function

```
bool AFunctionalTest::AssertEqual_Vector(FVector Actual,FVector Expected,const FString & What,const float Tolerance,const UObject * ContextObject)
```

AST · строки 1055–1067

```
1057 Если ( !Expected.Equals(Actual, Tolerance) )
1059   Вызывает LogStep(ELogVerbosity::Error, FString::Printf(TEXT("Expected '%s' to be {%s} but it was {%s} within tolerance {%f} for context '%s'"), *What, *Expected.ToString(), *Actual.ToString(), Tolerance, ContextObject ? *ContextObject->GetName() : TEXT("")))
1060   Возвращает false
1062 Иначе
1064   Вызывает LogStep(ELogVerbosity::Log, FString::Printf(TEXT("Vector assertion passed (%s)"), *What))
1065   Возвращает true
```

<a id="sym-946860"></a>

## AFunctionalTest::AssertNotEqual_Vector

Source/Developer/FunctionalTesting/Private/FunctionalTest.cpp, строка 1069 · function

```
bool AFunctionalTest::AssertNotEqual_Vector(FVector Actual,FVector NotExpected,const FString & What,const UObject * ContextObject)
```

AST · строки 1069–1081

```
1071 Если ( NotExpected.Equals(Actual) )
1073   Вызывает LogStep(ELogVerbosity::Error, FString::Printf(TEXT("Expected '%s' not to be {%s} for context '%s'"), *What, *NotExpected.ToString(), ContextObject ? *ContextObject->GetName() : TEXT("")))
1074   Возвращает false
1076 Иначе
1078   Вызывает LogStep(ELogVerbosity::Log, FString::Printf(TEXT("Vector assertion passed (%s)"), *What))
1079   Возвращает true
```

<a id="sym-946861"></a>

## AFunctionalTest::AssertEqual_Vector2D

Source/Developer/FunctionalTesting/Private/FunctionalTest.cpp, строка 1083 · function

```
bool AFunctionalTest::AssertEqual_Vector2D(FVector2D Actual,FVector2D Expected,const FString & What,const float Tolerance,const UObject * ContextObject)
```

AST · строки 1083–1095

```
1085 Если (!Expected.Equals(Actual, Tolerance))
1087   Вызывает LogStep(ELogVerbosity::Error, FString::Printf(TEXT("Expected '%s' to be {%s} but it was {%s} within tolerance {%f} for context '%s'"), *What, *Expected.ToString(), *Actual.ToString(), Tolerance, ContextObject ? *ContextObject->GetName() : TEXT("")))
1088   Возвращает false
1090 Иначе
1092   Вызывает LogStep(ELogVerbosity::Log, FString::Printf(TEXT("Vector2D assertion passed (%s)"), *What))
1093   Возвращает true
```

<a id="sym-946862"></a>

## AFunctionalTest::AssertNotEqual_Vector2D

Source/Developer/FunctionalTesting/Private/FunctionalTest.cpp, строка 1097 · function

```
bool AFunctionalTest::AssertNotEqual_Vector2D(FVector2D Actual,FVector2D NotExpected,const FString & What,const UObject * ContextObject)
```

AST · строки 1097–1109

```
1099 Если (NotExpected.Equals(Actual))
1101   Вызывает LogStep(ELogVerbosity::Error, FString::Printf(TEXT("Expected '%s' not to be {%s} for context '%s'"), *What, *NotExpected.ToString(), ContextObject ? *ContextObject->GetName() : TEXT("")))
1102   Возвращает false
1104 Иначе
1106   Вызывает LogStep(ELogVerbosity::Log, FString::Printf(TEXT("Vector2D assertion passed (%s)"), *What))
1107   Возвращает true
```

<a id="sym-946863"></a>

## AFunctionalTest::AssertEqual_Box2D

Source/Developer/FunctionalTesting/Private/FunctionalTest.cpp, строка 1111 · function

```
bool AFunctionalTest::AssertEqual_Box2D(FBox2D Actual,FBox2D Expected,const FString & What,const float Tolerance,const UObject * ContextObject)
```

AST · строки 1111–1123

```
1113 Если (!Expected.Equals(Actual, Tolerance))
1115   Вызывает LogStep(ELogVerbosity::Error, FString::Printf(TEXT("Expected '%s' to be {%s} but it was {%s} within tolerance {%f} for context '%s'"), *What, *Expected.ToString(), *Actual.ToString(), Tolerance, ContextObject ? *ContextObject->GetName() : TEXT("")))
1116   Возвращает false
1118 Иначе
1120   Вызывает LogStep(ELogVerbosity::Log, FString::Printf(TEXT("Vector2D assertion passed (%s)"), *What))
1121   Возвращает true
```

<a id="sym-946864"></a>

## AFunctionalTest::AssertNotEqual_Box2D

Source/Developer/FunctionalTesting/Private/FunctionalTest.cpp, строка 1125 · function

```
bool AFunctionalTest::AssertNotEqual_Box2D(FBox2D Actual,FBox2D NotExpected,const FString & What,const UObject * ContextObject)
```

AST · строки 1125–1137

```
1127 Если (NotExpected.Equals(Actual))
1129   Вызывает LogStep(ELogVerbosity::Error, FString::Printf(TEXT("Expected '%s' not to be {%s} for context '%s'"), *What, *NotExpected.ToString(), ContextObject ? *ContextObject->GetName() : TEXT("")))
1130   Возвращает false
1132 Иначе
1134   Вызывает LogStep(ELogVerbosity::Log, FString::Printf(TEXT("Vector2D assertion passed (%s)"), *What))
1135   Возвращает true
```

<a id="sym-946865"></a>

## AFunctionalTest::AssertEqual_Vector4

Source/Developer/FunctionalTesting/Private/FunctionalTest.cpp, строка 1139 · function

```
bool AFunctionalTest::AssertEqual_Vector4(FVector4 Actual,FVector4 Expected,const FString & What,const float Tolerance,const UObject * ContextObject)
```

AST · строки 1139–1151

```
1141 Если (!Expected.Equals(Actual, Tolerance))
1143   Вызывает LogStep(ELogVerbosity::Error, FString::Printf(TEXT("Expected '%s' to be {%s} but it was {%s} within tolerance {%f} for context '%s'"), *What, *Expected.ToString(), *Actual.ToString(), Tolerance, ContextObject ? *ContextObject->GetName() : TEXT("")))
1144   Возвращает false
1146 Иначе
1148   Вызывает LogStep(ELogVerbosity::Log, FString::Printf(TEXT("Vector4 assertion passed (%s)"), *What))
1149   Возвращает true
```

<a id="sym-946866"></a>

## AFunctionalTest::AssertNotEqual_Vector4

Source/Developer/FunctionalTesting/Private/FunctionalTest.cpp, строка 1153 · function

```
bool AFunctionalTest::AssertNotEqual_Vector4(FVector4 Actual,FVector4 NotExpected,const FString & What,const UObject * ContextObject)
```

AST · строки 1153–1165

```
1155 Если (NotExpected.Equals(Actual))
1157   Вызывает LogStep(ELogVerbosity::Error, FString::Printf(TEXT("Expected '%s' not to be {%s} for context '%s'"), *What, *NotExpected.ToString(), ContextObject ? *ContextObject->GetName() : TEXT("")))
1158   Возвращает false
1160 Иначе
1162   Вызывает LogStep(ELogVerbosity::Log, FString::Printf(TEXT("Vector4 assertion passed (%s)"), *What))
1163   Возвращает true
```

<a id="sym-946867"></a>

## AFunctionalTest::AssertEqual_Plane

Source/Developer/FunctionalTesting/Private/FunctionalTest.cpp, строка 1168 · function

```
bool AFunctionalTest::AssertEqual_Plane(FPlane Actual,FPlane Expected,const FString & What,const float Tolerance,const UObject * ContextObject)
```

AST · строки 1168–1180

```
1170 Если (!Expected.Equals(Actual, Tolerance))
1172   Вызывает LogStep(ELogVerbosity::Error, FString::Printf(TEXT("Expected '%s' to be {%s} but it was {%s} within tolerance {%f} for context '%s'"), *What, *Expected.ToString(), *Actual.ToString(), Tolerance, ContextObject ? *ContextObject->GetName() : TEXT("")))
1173   Возвращает false
1175 Иначе
1177   Вызывает LogStep(ELogVerbosity::Log, FString::Printf(TEXT("Plane assertion passed (%s)"), *What))
1178   Возвращает true
```

<a id="sym-946868"></a>

## AFunctionalTest::AssertNotEqual_Plane

Source/Developer/FunctionalTesting/Private/FunctionalTest.cpp, строка 1182 · function

```
bool AFunctionalTest::AssertNotEqual_Plane(FPlane Actual,FPlane NotExpected,const FString & What,const UObject * ContextObject)
```

AST · строки 1182–1194

```
1184 Если (NotExpected.Equals(Actual))
1186   Вызывает LogStep(ELogVerbosity::Error, FString::Printf(TEXT("Expected '%s' not to be {%s} for context '%s'"), *What, *NotExpected.ToString(), ContextObject ? *ContextObject->GetName() : TEXT("")))
1187   Возвращает false
1189 Иначе
1191   Вызывает LogStep(ELogVerbosity::Log, FString::Printf(TEXT("Plane assertion passed (%s)"), *What))
1192   Возвращает true
```

<a id="sym-946869"></a>

## AFunctionalTest::AssertEqual_Quat

Source/Developer/FunctionalTesting/Private/FunctionalTest.cpp, строка 1196 · function

```
bool AFunctionalTest::AssertEqual_Quat(FQuat Actual,FQuat Expected,const FString & What,const float Tolerance,const UObject * ContextObject)
```

AST · строки 1196–1208

```
1198 Если (!Expected.Equals(Actual, Tolerance))
1200   Вызывает LogStep(ELogVerbosity::Error, FString::Printf(TEXT("Expected '%s' to be {%s} but it was {%s} within tolerance {%f} for context '%s'"), *What, *Expected.ToString(), *Actual.ToString(), Tolerance, ContextObject ? *ContextObject->GetName() : TEXT("")))
1201   Возвращает false
1203 Иначе
1205   Вызывает LogStep(ELogVerbosity::Log, FString::Printf(TEXT("Quat assertion passed (%s)"), *What))
1206   Возвращает true
```

<a id="sym-946870"></a>

## AFunctionalTest::AssertNotEqual_Quat

Source/Developer/FunctionalTesting/Private/FunctionalTest.cpp, строка 1210 · function

```
bool AFunctionalTest::AssertNotEqual_Quat(FQuat Actual,FQuat NotExpected,const FString & What,const UObject * ContextObject)
```

AST · строки 1210–1222

```
1212 Если (NotExpected.Equals(Actual))
1214   Вызывает LogStep(ELogVerbosity::Error, FString::Printf(TEXT("Expected '%s' not to be {%s} for context '%s'"), *What, *NotExpected.ToString(), ContextObject ? *ContextObject->GetName() : TEXT("")))
1215   Возвращает false
1217 Иначе
1219   Вызывает LogStep(ELogVerbosity::Log, FString::Printf(TEXT("Quat assertion passed (%s)"), *What))
1220   Возвращает true
```

<a id="sym-946871"></a>

## AFunctionalTest::AssertEqual_Matrix

Source/Developer/FunctionalTesting/Private/FunctionalTest.cpp, строка 1224 · function

```
bool AFunctionalTest::AssertEqual_Matrix(FMatrix Actual,FMatrix Expected,const FString & What,const float Tolerance,const UObject * ContextObject)
```

AST · строки 1224–1236

```
1226 Если (!Expected.Equals(Actual, Tolerance))
1228   Вызывает LogStep(ELogVerbosity::Error, FString::Printf(TEXT("Expected '%s' to be {%s} but it was {%s} within tolerance {%f} for context '%s'"), *What, *Expected.ToString(), *Actual.ToString(), Tolerance, ContextObject ? *ContextObject->GetName() : TEXT("")))
1229   Возвращает false
1231 Иначе
1233   Вызывает LogStep(ELogVerbosity::Log, FString::Printf(TEXT("Matrix assertion passed (%s)"), *What))
1234   Возвращает true
```

<a id="sym-946872"></a>

## AFunctionalTest::AssertNotEqual_Matrix

Source/Developer/FunctionalTesting/Private/FunctionalTest.cpp, строка 1238 · function

```
bool AFunctionalTest::AssertNotEqual_Matrix(FMatrix Actual,FMatrix NotExpected,const FString & What,const UObject * ContextObject)
```

AST · строки 1238–1250

```
1240 Если (NotExpected.Equals(Actual))
1242   Вызывает LogStep(ELogVerbosity::Error, FString::Printf(TEXT("Expected '%s' not to be {%s} for context '%s'"), *What, *NotExpected.ToString(), ContextObject ? *ContextObject->GetName() : TEXT("")))
1243   Возвращает false
1245 Иначе
1247   Вызывает LogStep(ELogVerbosity::Log, FString::Printf(TEXT("Matrix assertion passed (%s)"), *What))
1248   Возвращает true
```

<a id="sym-946873"></a>

## AFunctionalTest::AssertEqual_String

Source/Developer/FunctionalTesting/Private/FunctionalTest.cpp, строка 1252 · function

```
bool AFunctionalTest::AssertEqual_String(FString Actual,FString Expected,const FString & What,const UObject * ContextObject)
```

AST · строки 1252–1264

```
1254 Если ( !Expected.Equals(Actual) )
1256   Вызывает LogStep(ELogVerbosity::Error, FString::Printf(TEXT("Expected '%s' to be {%s} but it was {%s} for context '%s'"), *What, *Expected, *Actual, ContextObject ? *ContextObject->GetName() : TEXT("")))
1257   Возвращает false
1259 Иначе
1261   Вызывает LogStep(ELogVerbosity::Log, FString::Printf(TEXT("String assertion passed (%s)"), *What))
1262   Возвращает true
```

<a id="sym-946874"></a>

## AFunctionalTest::AssertNotEqual_String

Source/Developer/FunctionalTesting/Private/FunctionalTest.cpp, строка 1266 · function

```
bool AFunctionalTest::AssertNotEqual_String(FString Actual,FString NotExpected,const FString & What,const UObject * ContextObject)
```

AST · строки 1266–1278

```
1268 Если ( NotExpected.Equals(Actual) )
1270   Вызывает LogStep(ELogVerbosity::Error, FString::Printf(TEXT("Expected '%s' not to be {%s} for context '%s'"), *What, *NotExpected, ContextObject ? *ContextObject->GetName() : TEXT("")))
1271   Возвращает false
1273 Иначе
1275   Вызывает LogStep(ELogVerbosity::Log, FString::Printf(TEXT("String assertion passed (%s)"), *What))
1276   Возвращает true
```

<a id="sym-946875"></a>

## AFunctionalTest::AssertEqual_TraceQueryResults

Source/Developer/FunctionalTesting/Private/FunctionalTest.cpp, строка 1280 · function

```
bool AFunctionalTest::AssertEqual_TraceQueryResults(const UTraceQueryTestResults * Actual,const UTraceQueryTestResults * Expected,const FString & What,const UObject * ContextObject)
```

Возвращает результат Actual->AssertEqual с аргументами Expected, What, ContextObject, *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1280–1283

```
1282 Возвращает Actual->AssertEqual(Expected, What, ContextObject, *this)
```

<a id="sym-946876"></a>

## AFunctionalTest::AddWarning

Source/Developer/FunctionalTesting/Private/FunctionalTest.cpp, строка 1285 · function

```
void AFunctionalTest::AddWarning(const FString & Message)
```

Передаёт управление LogStep с аргументами ELogVerbosity::Warning, Message. Сам вызов записан как отдельная инструкция.

AST · строки 1285–1288

```
1287 Вызывает LogStep(ELogVerbosity::Warning, Message)
```

<a id="sym-946877"></a>

## AFunctionalTest::AddError

Source/Developer/FunctionalTesting/Private/FunctionalTest.cpp, строка 1290 · function

```
void AFunctionalTest::AddError(const FString & Message)
```

Передаёт управление LogStep с аргументами ELogVerbosity::Error, Message. Сам вызов записан как отдельная инструкция.

AST · строки 1290–1293

```
1292 Вызывает LogStep(ELogVerbosity::Error, Message)
```

<a id="sym-946878"></a>

## AFunctionalTest::AddInfo

Source/Developer/FunctionalTesting/Private/FunctionalTest.cpp, строка 1295 · function

```
void AFunctionalTest::AddInfo(const FString & Message)
```

Передаёт управление LogStep с аргументами ELogVerbosity::Log, Message. Сам вызов записан как отдельная инструкция.

AST · строки 1295–1298

```
1297 Вызывает LogStep(ELogVerbosity::Log, Message)
```

<a id="sym-946879"></a>

## AFunctionalTest::LogStep

Source/Developer/FunctionalTesting/Private/FunctionalTest.cpp, строка 1300 · function

```
void AFunctionalTest::LogStep(ELogVerbosity::Type Verbosity,const FString & Message)
```

AST · строки 1300–1384

```
1302 Объявляет — TStringBuilder<256> FullMessage;
1304 Вызывает FullMessage.Append(TestLabel)
1305 Вызывает FullMessage.Append(TEXT(": "))
1306 Вызывает FullMessage.Append(Message)
1308 Если ( IsInStep() )
1310   Вызывает FullMessage.Append(TEXT(" in step: "))
1311   Объявляет — FString StepName = GetCurrentStepName();
1312   Если ( StepName.IsEmpty() )
1314     Записывает в StepName значение TEXT("<UN-NAMED STEP>")
1316   Вызывает FullMessage.Append(StepName)
1319 Объявляет — const int32 STACK_OFFSET = 2;
1320 Объявляет — FFunctionalTestBase* CurrentFunctionalTest = static_cast<FFunctionalTestBase*>(FAutomationTestFramework::Get().GetCurrentTest());
1323 Если (!CurrentFunctionalTest)
1325   Вызывает UE_LOGF(LogFunctionalTest, Warning, "FunctionalTest '%ls' ran test '%ls' when no functional test was active. This result will not be tracked.", *TestLabel, *Message)
1334 Выбор ветви — switch (Verbosity)
1336   Ветка ELogVerbosity::Log
1337     Если (CurrentFunctionalTest)
1339       Вызывает CurrentFunctionalTest->AddInfo(*FullMessage, STACK_OFFSET)
1341     Иначе
1343       Вызывает UE_VLOG(this, LogFunctionalTest, Log, TEXT("%s"), *FullMessage)
1344       Вызывает UE_LOGF(LogFunctionalTest, Log, "%ls", *FullMessage)
1346     Выходит из ближайшего цикла или switch — break;
1348   Ветка ELogVerbosity::Display
1349     Если (CurrentFunctionalTest)
1351       Вызывает CurrentFunctionalTest->AddInfo(*FullMessage, STACK_OFFSET)
1353     Иначе
1355       Вызывает UE_VLOG(this, LogFunctionalTest, Display, TEXT("%s"), *FullMessage)
1356       Вызывает UE_LOGF(LogFunctionalTest, Display, "%ls", *FullMessage)
1358     Выходит из ближайшего цикла или switch — break;
1360   Ветка ELogVerbosity::Warning
1361     Если (CurrentFunctionalTest)
1363       Вызывает CurrentFunctionalTest->AddWarning(*FullMessage, STACK_OFFSET)
1365     Иначе
1367       Вызывает UE_VLOG(this, LogFunctionalTest, Warning, TEXT("%s"), *FullMessage)
1368       Вызывает UE_LOGF(LogFunctionalTest, Warning, "%ls", *FullMessage)
1370     Выходит из ближайшего цикла или switch — break;
1372   Ветка ELogVerbosity::Error
1373     Если (CurrentFunctionalTest)
1375       Вызывает CurrentFunctionalTest->AddError(*FullMessage, STACK_OFFSET)
1377     Иначе
1379       Вызывает UE_VLOG(this, LogFunctionalTest, Error, TEXT("%s"), *FullMessage)
1380       Вызывает UE_LOGF(LogFunctionalTest, Error, "%ls", *FullMessage)
1382     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-946880"></a>

## AFunctionalTest::GetCurrentStepName

Source/Developer/FunctionalTesting/Private/FunctionalTest.cpp, строка 1386 · function

```
FString AFunctionalTest::GetCurrentStepName() const
```

AST · строки 1386–1389

```
1388 Возвращает IsInStep() ? Steps.Top() : FString()
```

<a id="sym-946881"></a>

## AFunctionalTest::StartStep

Source/Developer/FunctionalTesting/Private/FunctionalTest.cpp, строка 1391 · function

```
void AFunctionalTest::StartStep(const FString & StepName)
```

Передаёт управление Steps.Push с аргументами StepName. Сам вызов записан как отдельная инструкция.

AST · строки 1391–1394

```
1393 Вызывает Steps.Push(StepName)
```

<a id="sym-946882"></a>

## AFunctionalTest::FinishStep

Source/Developer/FunctionalTesting/Private/FunctionalTest.cpp, строка 1396 · function

```
void AFunctionalTest::FinishStep()
```

AST · строки 1396–1406

```
1398 Если ( Steps.Num() > 0 )
1400   Вызывает Steps.Pop()
1402 Иначе
1404   Вызывает AddWarning(TEXT("FinishStep was called when no steps were currently in progress."))
```

<a id="sym-946883"></a>

## AFunctionalTest::IsInStep

Source/Developer/FunctionalTesting/Private/FunctionalTest.cpp, строка 1408 · function

```
bool AFunctionalTest::IsInStep() const
```

AST · строки 1408–1411

```
1410 Возвращает Steps.Num() > 0
```

<a id="sym-946884"></a>

## FPerfStatsRecord::FPerfStatsRecord

Source/Developer/FunctionalTesting/Private/FunctionalTest.cpp, строка 1415 · function

```
FPerfStatsRecord::FPerfStatsRecord(FString InName)
```

AST · строки 1415–1421

```
1416 Инициализирует — : Name(InName) , GPUBudget(0.0f) , RenderThreadBudget(0.0f) , GameThreadBudget(0.0f)
1420 Пустое тело функции.
```

<a id="sym-946885"></a>

## FPerfStatsRecord::SetBudgets

Source/Developer/FunctionalTesting/Private/FunctionalTest.cpp, строка 1423 · function

```
void FPerfStatsRecord::SetBudgets(float InGPUBudget,float InRenderThreadBudget,float InGameThreadBudget)
```

AST · строки 1423–1428

```
1425 Записывает в GPUBudget значение InGPUBudget
1426 Записывает в RenderThreadBudget значение InRenderThreadBudget
1427 Записывает в GameThreadBudget значение InGameThreadBudget
```

<a id="sym-946886"></a>

## FPerfStatsRecord::GetReportString

Source/Developer/FunctionalTesting/Private/FunctionalTest.cpp, строка 1430 · function

```
FString FPerfStatsRecord::GetReportString() const
```

AST · строки 1430–1446

```
1432 Возвращает FString::Printf(TEXT("%s,%.2f,%.2f,%.2f,%.2f,%.2f,%.2f,%.2f,%.2f,%.2f,%.2f,%.2f,%.2f"), *Name, Record.FrameTimeTracker.GetMinValue() - Baseline.FrameTimeTracker.GetMinValue(), Record.FrameTimeTracker.GetAvgValue() - Baseline.FrameTimeTracker.GetAvgValue(), Record.FrameTimeTracker.GetMaxValue() - Baseline.FrameTimeTracker.GetMaxValue(), Record.RenderThreadTimeTracker.GetMinValue() - Baseline.RenderThreadTimeTracker.GetMinValue(), Record.RenderThreadTimeTracker.GetAvgValue() - Baseline.RenderThreadTimeTracker.GetAvgValue(), Record.RenderThreadTimeTracker.GetMaxValue() - Baseline.RenderThreadTimeTracker.GetMaxValue(), Record.GameThreadTimeTracker.GetMinValue() - Baseline.GameThreadTimeTracker.GetMinValue(), Record.GameThreadTimeTracker.GetAvgValue() - Baseline.GameThreadTimeTracker.GetAvgValue(), Record.GameThreadTimeTracker.GetMaxValue() - Baseline.GameThreadTimeTracker.GetMaxValue(), Record.GPUTimeTracker.GetMinValue() - Baseline.GPUTimeTracker.GetMinValue(), Record.GPUTimeTracker.GetAvgValue() - Baseline.GPUTimeTracker.GetAvgValue(), Record.GPUTimeTracker.GetMaxValue() - Baseline.GPUTimeTracker.GetMaxValue())
```

<a id="sym-946887"></a>

## FPerfStatsRecord::GetBaselineString

Source/Developer/FunctionalTesting/Private/FunctionalTest.cpp, строка 1448 · function

```
FString FPerfStatsRecord::GetBaselineString() const
```

AST · строки 1448–1464

```
1450 Возвращает FString::Printf(TEXT("%s,%.2f,%.2f,%.2f,%.2f,%.2f,%.2f,%.2f,%.2f,%.2f,%.2f,%.2f,%.2f"), *Name, Baseline.FrameTimeTracker.GetMinValue(), Baseline.FrameTimeTracker.GetAvgValue(), Baseline.FrameTimeTracker.GetMaxValue(), Baseline.RenderThreadTimeTracker.GetMinValue(), Baseline.RenderThreadTimeTracker.GetAvgValue(), Baseline.RenderThreadTimeTracker.GetMaxValue(), Baseline.GameThreadTimeTracker.GetMinValue(), Baseline.GameThreadTimeTracker.GetAvgValue(), Baseline.GameThreadTimeTracker.GetMaxValue(), Baseline.GPUTimeTracker.GetMinValue(), Baseline.GPUTimeTracker.GetAvgValue(), Baseline.GPUTimeTracker.GetMaxValue())
```

<a id="sym-946888"></a>

## FPerfStatsRecord::GetRecordString

Source/Developer/FunctionalTesting/Private/FunctionalTest.cpp, строка 1466 · function

```
FString FPerfStatsRecord::GetRecordString() const
```

AST · строки 1466–1482

```
1468 Возвращает FString::Printf(TEXT("%s,%.2f,%.2f,%.2f,%.2f,%.2f,%.2f,%.2f,%.2f,%.2f,%.2f,%.2f,%.2f"), *Name, Record.FrameTimeTracker.GetMinValue(), Record.FrameTimeTracker.GetAvgValue(), Record.FrameTimeTracker.GetMaxValue(), Record.RenderThreadTimeTracker.GetMinValue(), Record.RenderThreadTimeTracker.GetAvgValue(), Record.RenderThreadTimeTracker.GetMaxValue(), Record.GameThreadTimeTracker.GetMinValue(), Record.GameThreadTimeTracker.GetAvgValue(), Record.GameThreadTimeTracker.GetMaxValue(), Record.GPUTimeTracker.GetMinValue(), Record.GPUTimeTracker.GetAvgValue(), Record.GPUTimeTracker.GetMaxValue())
```

<a id="sym-946889"></a>

## FPerfStatsRecord::GetOverBudgetString

Source/Developer/FunctionalTesting/Private/FunctionalTest.cpp, строка 1484 · function

```
FString FPerfStatsRecord::GetOverBudgetString() const
```

AST · строки 1484–1509

```
1486 Объявляет — double Min, Max, Avg;
1487 Вызывает GetRenderThreadTimes(Min, Max, Avg)
1488 Объявляет — float RTMax = (float)Max;
1489 Объявляет — float RTBudgetFrac = (float)(Max / RenderThreadBudget);
1490 Вызывает GetGameThreadTimes(Min, Max, Avg)
1491 Объявляет — float GTMax = (float)Max;
1492 Объявляет — float GTBudgetFrac = (float)(Max / GameThreadBudget);
1493 Вызывает GetGPUTimes(Min, Max, Avg)
1494 Объявляет — float GPUMax = (float)Max;
1495 Объявляет — float GPUBudgetFrac = (float)(Max / GPUBudget);
1497 Возвращает FString::Printf(TEXT("%s,%.2f,%.2f,%.2f,%.2f,%.2f,%.2f,%.2f,%.2f,%.2f"), *Name, RTMax, RenderThreadBudget, RTBudgetFrac, GTMax, GameThreadBudget, GTBudgetFrac, GPUMax, GPUBudget, GPUBudgetFrac )
```

<a id="sym-946890"></a>

## FPerfStatsRecord::IsWithinGPUBudget

Source/Developer/FunctionalTesting/Private/FunctionalTest.cpp, строка 1511 · function

```
bool FPerfStatsRecord::IsWithinGPUBudget() const
```

AST · строки 1511–1516

```
1513 Объявляет — double Min, Max, Avg;
1514 Вызывает GetGPUTimes(Min, Max, Avg)
1515 Возвращает Max <= GPUBudget
```

<a id="sym-946891"></a>

## FPerfStatsRecord::IsWithinGameThreadBudget

Source/Developer/FunctionalTesting/Private/FunctionalTest.cpp, строка 1518 · function

```
bool FPerfStatsRecord::IsWithinGameThreadBudget() const
```

AST · строки 1518–1523

```
1520 Объявляет — double Min, Max, Avg;
1521 Вызывает GetGameThreadTimes(Min, Max, Avg)
1522 Возвращает Max <= GameThreadBudget
```

<a id="sym-946892"></a>

## FPerfStatsRecord::IsWithinRenderThreadBudget

Source/Developer/FunctionalTesting/Private/FunctionalTest.cpp, строка 1525 · function

```
bool FPerfStatsRecord::IsWithinRenderThreadBudget() const
```

AST · строки 1525–1530

```
1527 Объявляет — double Min, Max, Avg;
1528 Вызывает GetRenderThreadTimes(Min, Max, Avg)
1529 Возвращает Max <= RenderThreadBudget
```

<a id="sym-946893"></a>

## FPerfStatsRecord::GetGPUTimes

Source/Developer/FunctionalTesting/Private/FunctionalTest.cpp, строка 1532 · function

```
void FPerfStatsRecord::GetGPUTimes(double & OutMin,double & OutMax,double & OutAvg) const
```

AST · строки 1532–1537

```
1534 Записывает в OutMin значение Record.GPUTimeTracker.GetMinValue() - Baseline.GPUTimeTracker.GetMinValue()
1535 Записывает в OutMax значение Record.GPUTimeTracker.GetMaxValue() - Baseline.GPUTimeTracker.GetMaxValue()
1536 Записывает в OutAvg значение Record.GPUTimeTracker.GetAvgValue() - Baseline.GPUTimeTracker.GetAvgValue()
```

<a id="sym-946894"></a>

## FPerfStatsRecord::GetGameThreadTimes

Source/Developer/FunctionalTesting/Private/FunctionalTest.cpp, строка 1539 · function

```
void FPerfStatsRecord::GetGameThreadTimes(double & OutMin,double & OutMax,double & OutAvg) const
```

AST · строки 1539–1544

```
1541 Записывает в OutMin значение Record.GameThreadTimeTracker.GetMinValue() - Baseline.GameThreadTimeTracker.GetMinValue()
1542 Записывает в OutMax значение Record.GameThreadTimeTracker.GetMaxValue() - Baseline.GameThreadTimeTracker.GetMaxValue()
1543 Записывает в OutAvg значение Record.GameThreadTimeTracker.GetAvgValue() - Baseline.GameThreadTimeTracker.GetAvgValue()
```

<a id="sym-946895"></a>

## FPerfStatsRecord::GetRenderThreadTimes

Source/Developer/FunctionalTesting/Private/FunctionalTest.cpp, строка 1546 · function

```
void FPerfStatsRecord::GetRenderThreadTimes(double & OutMin,double & OutMax,double & OutAvg) const
```

AST · строки 1546–1551

```
1548 Записывает в OutMin значение Record.RenderThreadTimeTracker.GetMinValue() - Baseline.RenderThreadTimeTracker.GetMinValue()
1549 Записывает в OutMax значение Record.RenderThreadTimeTracker.GetMaxValue() - Baseline.RenderThreadTimeTracker.GetMaxValue()
1550 Записывает в OutAvg значение Record.RenderThreadTimeTracker.GetAvgValue() - Baseline.RenderThreadTimeTracker.GetAvgValue()
```

<a id="sym-946896"></a>

## FPerfStatsRecord::Sample

Source/Developer/FunctionalTesting/Private/FunctionalTest.cpp, строка 1553 · function

```
void FPerfStatsRecord::Sample(UWorld * World,float DeltaSeconds,bool bBaseline)
```

AST · строки 1553–1578

```
1555 Вызывает check(World)
1557 Объявляет — const FStatUnitData* StatUnitData = World->GetGameViewport()->GetStatUnitData();
1558 Вызывает check(StatUnitData)
1560 Если (bBaseline)
1562   Вызывает Baseline.FrameTimeTracker.AddSample(StatUnitData->RawFrameTime)
1563   Вызывает Baseline.GameThreadTimeTracker.AddSample(FPlatformTime::ToMilliseconds(GGameThreadTime))
1564   Вызывает Baseline.RenderThreadTimeTracker.AddSample(FPlatformTime::ToMilliseconds(GRenderThreadTime))
1565   Вызывает Baseline.GPUTimeTracker.AddSample(FPlatformTime::ToMilliseconds(RHIGetGPUFrameCycles()))
1566   Операция — Baseline.NumFrames++
1567   Обновляет Baseline.SumTimeSeconds операцией += с DeltaSeconds
1569 Иначе
1571   Вызывает Record.FrameTimeTracker.AddSample(StatUnitData->RawFrameTime)
1572   Вызывает Record.GameThreadTimeTracker.AddSample(FPlatformTime::ToMilliseconds(GGameThreadTime))
1573   Вызывает Record.RenderThreadTimeTracker.AddSample(FPlatformTime::ToMilliseconds(GRenderThreadTime))
1574   Вызывает Record.GPUTimeTracker.AddSample(FPlatformTime::ToMilliseconds(RHIGetGPUFrameCycles()))
1575   Операция — Record.NumFrames++
1576   Обновляет Record.SumTimeSeconds операцией += с DeltaSeconds
```

<a id="sym-946897"></a>

## UAutomationPerformaceHelper::UAutomationPerformaceHelper

Source/Developer/FunctionalTesting/Private/FunctionalTest.cpp, строка 1580 · function

```
UAutomationPerformaceHelper::UAutomationPerformaceHelper()
```

AST · строки 1580–1587

```
1581 Инициализирует — : bRecordingBasicStats(false) , bRecordingBaselineBasicStats(false) , bRecordingCPUCapture(false) , bRecordingStatsFile(false) , bGPUTraceIfBelowBudget(false)
1586 Пустое тело функции.
```

<a id="sym-946898"></a>

## UAutomationPerformaceHelper::GetWorld

Source/Developer/FunctionalTesting/Private/FunctionalTest.cpp, строка 1589 · function

```
UWorld * UAutomationPerformaceHelper::GetWorld() const
```

AST · строки 1589–1594

```
1591 Объявляет — UWorld* OuterWorld = GetOuter()->GetWorld();
1592 Вызывает ensureAsRuntimeWarning(OuterWorld != nullptr)
1593 Возвращает OuterWorld
```

<a id="sym-946899"></a>

## UAutomationPerformaceHelper::BeginRecordingBaseline

Source/Developer/FunctionalTesting/Private/FunctionalTest.cpp, строка 1596 · function

```
void UAutomationPerformaceHelper::BeginRecordingBaseline(FString RecordName)
```

AST · строки 1596–1606

```
1598 Если (UWorld* World = GetWorld())
1600   Записывает в bRecordingBasicStats значение true
1601   Записывает в bRecordingBaselineBasicStats значение true
1602   Записывает в bGPUTraceIfBelowBudget значение false
1603   Вызывает Records.Add(FPerfStatsRecord(RecordName))
1604   Вызывает GEngine->SetEngineStat(World, World->GetGameViewport(), TEXT("Unit"), true)
```

<a id="sym-946900"></a>

## UAutomationPerformaceHelper::EndRecordingBaseline

Source/Developer/FunctionalTesting/Private/FunctionalTest.cpp, строка 1608 · function

```
void UAutomationPerformaceHelper::EndRecordingBaseline()
```

AST · строки 1608–1612

```
1610 Записывает в bRecordingBaselineBasicStats значение false
1611 Записывает в bRecordingBasicStats значение false
```

<a id="sym-946901"></a>

## UAutomationPerformaceHelper::BeginRecording

Source/Developer/FunctionalTesting/Private/FunctionalTest.cpp, строка 1614 · function

```
void UAutomationPerformaceHelper::BeginRecording(FString RecordName,float InGPUBudget,float InRenderThreadBudget,float InGameThreadBudget)
```

AST · строки 1614–1634

```
1616 Если (UWorld* World = GetWorld())
1619   Вызывает GEngine->SetEngineStat(World, World->GetGameViewport(), TEXT("Unit"), true)
1620   Записывает в bRecordingBasicStats значение true
1621   Записывает в bRecordingBaselineBasicStats значение false
1622   Записывает в bGPUTraceIfBelowBudget значение false
1624   Объявляет — FPerfStatsRecord* CurrRecord = GetCurrentRecord();
1625   Если (!CurrRecord || CurrRecord->Name != RecordName)
1627     Вызывает Records.Add(FPerfStatsRecord(RecordName))
1628     Записывает в CurrRecord значение GetCurrentRecord()
1631   Вызывает check(CurrRecord)
1632   Вызывает CurrRecord->SetBudgets(InGPUBudget, InRenderThreadBudget, InGameThreadBudget)
```

<a id="sym-946902"></a>

## UAutomationPerformaceHelper::EndRecording

Source/Developer/FunctionalTesting/Private/FunctionalTest.cpp, строка 1636 · function

```
void UAutomationPerformaceHelper::EndRecording()
```

AST · строки 1636–1643

```
1638 Если (const FPerfStatsRecord* Record = GetCurrentRecord())
1640   Вызывает UE_LOGF(LogFunctionalTest, Log, "Finished Perf Stats Record:\n%ls", *Record->GetReportString())
1642 Записывает в bRecordingBasicStats значение false
```

<a id="sym-946903"></a>

## UAutomationPerformaceHelper::Tick

Source/Developer/FunctionalTesting/Private/FunctionalTest.cpp, строка 1645 · function

```
void UAutomationPerformaceHelper::Tick(float DeltaSeconds)
```

AST · строки 1645–1668

```
1647 Если (bRecordingBasicStats)
1649   Вызывает Sample(DeltaSeconds)
1652 Если (bGPUTraceIfBelowBudget)
1654   Если (!IsCurrentRecordWithinGPUBudget())
1656     Объявляет — FString PathName = FPaths::ProfilingDir();
1657     Записывает в GGPUTraceFileName значение PathName / CreateProfileFilename(GetCurrentRecord()->Name, TEXT(".rtt"), true)
1658     Вызывает UE_LOGF(LogFunctionalTest, Log, "Functional Test has fallen below GPU budget. Performing GPU trace.")
1660     Вызывает GEngine->AddOnScreenDebugMessage(-1, 5.f, FColor::Red, TEXT("Performed GPU Thred Trace!"))
1663     Записывает в bGPUTraceIfBelowBudget значение false
```

<a id="sym-946904"></a>

## UAutomationPerformaceHelper::Sample

Source/Developer/FunctionalTesting/Private/FunctionalTest.cpp, строка 1670 · function

```
void UAutomationPerformaceHelper::Sample(float DeltaSeconds)
```

AST · строки 1670–1680

```
1672 Если (UWorld* World = GetWorld())
1674   Объявляет — int32 Index = Records.Num() - 1;
1675   Если (Index >= 0 && bRecordingBasicStats)
1677     Вызывает Records[Index].Sample(World, DeltaSeconds, bRecordingBaselineBasicStats)
```

<a id="sym-946905"></a>

## UAutomationPerformaceHelper::WriteLogFile

Source/Developer/FunctionalTesting/Private/FunctionalTest.cpp, строка 1682 · function

```
void UAutomationPerformaceHelper::WriteLogFile(const FString & CaptureDir,const FString & CaptureExtension)
```

AST · строки 1682–1728

```
1684 Объявляет — FString PathName = FPaths::ProfilingDir();
1685 Если (!CaptureDir.IsEmpty())
1687   Записывает в PathName значение PathName + (CaptureDir + TEXT("/"))
1688   Вызывает IFileManager::Get().MakeDirectory(*PathName)
1691 Объявляет — FString Extension = CaptureExtension;
1692 Если (Extension.IsEmpty())
1694   Записывает в Extension значение TEXT("perf.csv")
1697 Объявляет — const FString Filename = CreateProfileFilename(CaptureExtension, true);
1698 Объявляет — const FString FilenameFull = PathName + Filename;
1700 Объявляет — const FString OverBudgetTableHeader = TEXT("TestName, MaxRT, RT Budget, RT Frac, MaxGT, GT Budget, GT Frac, MaxGPU, GPU Budget, GPU Frac\n");
1701 Объявляет — FString OverbudgetTable;
1702 Объявляет — const FString DataTableHeader = TEXT("TestName,MinFrameTime,AvgFrameTime,MaxFrameTime,MinRT,AvgRT,MaxRT,MinGT,AvgGT,MaxGT,MinGPU,AvgGPU,MaxGPU\n");
1703 Объявляет — FString AdjustedTable;
1704 Объявляет — FString RecordTable;
1705 Объявляет — FString BaselineTable;
1706 Перебор — for (FPerfStatsRecord& Record : Records)
1708   Обновляет AdjustedTable операцией += с Record.GetReportString() + FString(TEXT("\n"))
1709   Обновляет RecordTable операцией += с Record.GetRecordString() + FString(TEXT("\n"))
1710   Обновляет BaselineTable операцией += с Record.GetBaselineString() + FString(TEXT("\n"))
1712   Если (!Record.IsWithinGPUBudget() || !Record.IsWithinRenderThreadBudget() || !Record.IsWithinGameThreadBudget())
1714     Обновляет OverbudgetTable операцией += с Record.GetOverBudgetString() + FString(TEXT("\n"))
1718 Объявляет — FString FileContents = FString::Printf(TEXT("Over Budget Tests\n%s%s\nAdjusted Results\n%s%s\nRaw Results\n%s%s\nBaseline Results\n%s%s\n"), *OverBudgetTableHeader, *OverbudgetTable, *DataTableHeader, *AdjustedTable, *DataTableHeader, *RecordTable, *DataTableHeader, *BaselineTable);
1721 Вызывает FFileHelper::SaveStringToFile(FileContents, *FilenameFull)
1723 Вызывает UE_LOGF(LogTemp, Display, "Finished test, wrote file to %ls", *FilenameFull)
1725 Вызывает Records.Empty()
1726 Записывает в bRecordingBasicStats значение false
1727 Записывает в bRecordingBaselineBasicStats значение false
```

<a id="sym-946906"></a>

## UAutomationPerformaceHelper::IsRecording

Source/Developer/FunctionalTesting/Private/FunctionalTest.cpp, строка 1730 · function

```
bool UAutomationPerformaceHelper::IsRecording() const
```

AST · строки 1730–1733

```
1732 Возвращает bRecordingBasicStats
```

<a id="sym-946907"></a>

## UAutomationPerformaceHelper::OnBeginTests

Source/Developer/FunctionalTesting/Private/FunctionalTest.cpp, строка 1735 · function

```
void UAutomationPerformaceHelper::OnBeginTests()
```

AST · строки 1735–1739

```
1737 Записывает в OutputFileBase значение CreateProfileFilename(TEXT(""), true)
1738 Записывает в StartOfTestingTime значение FDateTime::Now().ToString()
```

<a id="sym-946908"></a>

## UAutomationPerformaceHelper::OnAllTestsComplete

Source/Developer/FunctionalTesting/Private/FunctionalTest.cpp, строка 1741 · function

```
void UAutomationPerformaceHelper::OnAllTestsComplete()
```

AST · строки 1741–1769

```
1743 Если (bRecordingBaselineBasicStats)
1745   Вызывает EndRecordingBaseline()
1748 Если (bRecordingBasicStats)
1750   Вызывает EndRecording()
1753 Если (bRecordingCPUCapture)
1755   Вызывает StopCPUProfiling()
1758 Если (bRecordingStatsFile)
1760   Вызывает EndStatsFile()
1763 Записывает в bGPUTraceIfBelowBudget значение false
1765 Если (Records.Num() > 0)
1767   Вызывает WriteLogFile(TEXT(""), TEXT("perf.csv"))
```

<a id="sym-946909"></a>

## UAutomationPerformaceHelper::IsCurrentRecordWithinGPUBudget

Source/Developer/FunctionalTesting/Private/FunctionalTest.cpp, строка 1771 · function

```
bool UAutomationPerformaceHelper::IsCurrentRecordWithinGPUBudget() const
```

AST · строки 1771–1778

```
1773 Если (const FPerfStatsRecord* Curr = GetCurrentRecord())
1775   Возвращает Curr->IsWithinGPUBudget()
1777 Возвращает true
```

<a id="sym-946910"></a>

## UAutomationPerformaceHelper::IsCurrentRecordWithinGameThreadBudget

Source/Developer/FunctionalTesting/Private/FunctionalTest.cpp, строка 1780 · function

```
bool UAutomationPerformaceHelper::IsCurrentRecordWithinGameThreadBudget() const
```

AST · строки 1780–1787

```
1782 Если (const FPerfStatsRecord* Curr = GetCurrentRecord())
1784   Возвращает Curr->IsWithinGameThreadBudget()
1786 Возвращает true
```

<a id="sym-946911"></a>

## UAutomationPerformaceHelper::IsCurrentRecordWithinRenderThreadBudget

Source/Developer/FunctionalTesting/Private/FunctionalTest.cpp, строка 1789 · function

```
bool UAutomationPerformaceHelper::IsCurrentRecordWithinRenderThreadBudget() const
```

AST · строки 1789–1796

```
1791 Если (const FPerfStatsRecord* Curr = GetCurrentRecord())
1793   Возвращает Curr->IsWithinRenderThreadBudget()
1795 Возвращает true
```

<a id="sym-946912"></a>

## UAutomationPerformaceHelper::GetCurrentRecord

Source/Developer/FunctionalTesting/Private/FunctionalTest.cpp, строка 1798 · function

```
const FPerfStatsRecord * UAutomationPerformaceHelper::GetCurrentRecord() const
```

AST · строки 1798–1806

```
1800 Объявляет — int32 Index = Records.Num() - 1;
1801 Если (Index >= 0)
1803   Возвращает &Records[Index]
1805 Возвращает nullptr
```

<a id="sym-946913"></a>

## UAutomationPerformaceHelper::GetCurrentRecord

Source/Developer/FunctionalTesting/Private/FunctionalTest.cpp, строка 1807 · function

```
FPerfStatsRecord * UAutomationPerformaceHelper::GetCurrentRecord()
```

AST · строки 1807–1815

```
1809 Объявляет — int32 Index = Records.Num() - 1;
1810 Если (Index >= 0)
1812   Возвращает &Records[Index]
1814 Возвращает nullptr
```

<a id="sym-946914"></a>

## UAutomationPerformaceHelper::StartCPUProfiling

Source/Developer/FunctionalTesting/Private/FunctionalTest.cpp, строка 1817 · function

```
void UAutomationPerformaceHelper::StartCPUProfiling()
```

AST · строки 1817–1823

```
1819 Ветка препроцессора — #if UE_EXTERNAL_PROFILING_ENABLED
1820   Вызывает UE_LOGF(LogFunctionalTest, Log, "START PROFILING...")
1821   Вызывает ExternalProfiler.StartProfiler(false)
```

<a id="sym-946915"></a>

## UAutomationPerformaceHelper::StopCPUProfiling

Source/Developer/FunctionalTesting/Private/FunctionalTest.cpp, строка 1825 · function

```
void UAutomationPerformaceHelper::StopCPUProfiling()
```

AST · строки 1825–1831

```
1827 Ветка препроцессора — #if UE_EXTERNAL_PROFILING_ENABLED
1828   Вызывает UE_LOGF(LogFunctionalTest, Log, "STOP PROFILING...")
1829   Вызывает ExternalProfiler.StopProfiler()
```

<a id="sym-946916"></a>

## UAutomationPerformaceHelper::TriggerGPUTraceIfRecordFallsBelowBudget

Source/Developer/FunctionalTesting/Private/FunctionalTest.cpp, строка 1833 · function

```
void UAutomationPerformaceHelper::TriggerGPUTraceIfRecordFallsBelowBudget()
```

Выполняет присваивание bGPUTraceIfBelowBudget из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1833–1836

```
1835 Записывает в bGPUTraceIfBelowBudget значение true
```

<a id="sym-946917"></a>

## UAutomationPerformaceHelper::BeginStatsFile

Source/Developer/FunctionalTesting/Private/FunctionalTest.cpp, строка 1838 · function

```
void UAutomationPerformaceHelper::BeginStatsFile(const FString & RecordName)
```

AST · строки 1838–1846

```
1840 Если (UWorld* World = GetWorld())
1842   Объявляет — FString MapName = World->GetMapName();
1843   Объявляет — FString Cmd = FString::Printf(TEXT("Stat StartFile %s-%s/%s.uestats"), *MapName, *StartOfTestingTime, *RecordName);
1844   Вызывает GEngine->Exec(World, *Cmd)
```

<a id="sym-946918"></a>

## UAutomationPerformaceHelper::EndStatsFile

Source/Developer/FunctionalTesting/Private/FunctionalTest.cpp, строка 1848 · function

```
void UAutomationPerformaceHelper::EndStatsFile()
```

AST · строки 1848–1854

```
1850 Если (UWorld* World = GetWorld())
1852   Вызывает GEngine->Exec(World, TEXT("Stat StopFile"))
```

<a id="sym-946919"></a>

## FFunctionalTestBase::FFunctionalTestBase

Source/Developer/FunctionalTesting/Private/FunctionalTestBase.cpp, строка 16 · function

```
FFunctionalTestBase::FFunctionalTestBase(const FString & InName,const bool bInComplexTask)
```

AST · строки 16–25

```
17 Инициализирует — : FAutomationTestBase(InName, bInComplexTask)
19 Записывает в bSuppressLogs значение false
20 Записывает в bIsFunctionalTestRunning значение false
22 Записывает в bSuppressLogErrors значение false
23 Записывает в bSuppressLogWarnings значение false
24 Записывает в bElevateLogWarningsToErrors значение true
```

<a id="sym-946920"></a>

## FFunctionalTestBase::SuppressLogs

Source/Developer/FunctionalTesting/Private/FunctionalTestBase.cpp, строка 27 · function

```
bool FFunctionalTestBase::SuppressLogs()
```

AST · строки 27–37

```
29 Ветка препроцессора — #if ENABLE_RHI_VALIDATION
30   Если (GRHIValidationEnabled && !bSuppressLogs)
33     Возвращает false
36 Возвращает bSuppressLogs || !IsFunctionalTestRunning()
```

<a id="sym-946921"></a>

## FFunctionalTestBase::ShouldCaptureLogCategory

Source/Developer/FunctionalTesting/Private/FunctionalTestBase.cpp, строка 39 · function

```
bool FFunctionalTestBase::ShouldCaptureLogCategory(const class FName & Category) const
```

AST · строки 39–49

```
41 Ветка препроцессора — #if ENABLE_RHI_VALIDATION
42   Если (GRHIValidationEnabled && !IsFunctionalTestRunning())
45     Возвращает Category == FName(TEXT("LogRHI"))
48 Возвращает true
```

<a id="sym-946922"></a>

## FFunctionalTestBase::SetLogErrorAndWarningHandlingToDefault

Source/Developer/FunctionalTesting/Private/FunctionalTestBase.cpp, строка 51 · function

```
void FFunctionalTestBase::SetLogErrorAndWarningHandlingToDefault()
```

AST · строки 51–58

```
54 Объявляет — UAutomationControllerSettings* Settings = UAutomationControllerSettings::StaticClass()->GetDefaultObject<UAutomationControllerSettings>();
55 Записывает в bSuppressLogErrors значение Settings->bSuppressLogErrors
56 Записывает в bSuppressLogWarnings значение Settings->bSuppressLogWarnings
57 Записывает в bElevateLogWarningsToErrors значение Settings->bElevateLogWarningsToErrors
```

<a id="sym-946923"></a>

## FFunctionalTestBase::SetFunctionalTestRunning

Source/Developer/FunctionalTesting/Private/FunctionalTestBase.cpp, строка 63 · function

```
void FFunctionalTestBase::SetFunctionalTestRunning(const FString & InName)
```

AST · строки 63–77

```
65 Если (bIsFunctionalTestRunning)
67   Вызывает UE_LOGF(LogFunctionalTest, Error, "A Functional test is already running!")
70 Если (InName.Len() == 0)
72   Вызывает UE_LOGF(LogFunctionalTest, Error, "No test name supplied!")
75 Записывает в bIsFunctionalTestRunning значение true
76 Записывает в ActiveTestName значение InName
```

<a id="sym-946924"></a>

## FFunctionalTestBase::SetFunctionalTestComplete

Source/Developer/FunctionalTesting/Private/FunctionalTestBase.cpp, строка 82 · function

```
void FFunctionalTestBase::SetFunctionalTestComplete(const FString & InName)
```

AST · строки 82–96

```
84 Если (!bIsFunctionalTestRunning)
86   Вызывает UE_LOGF(LogFunctionalTest, Error, "SetFunctionalComplete() called with no active test")
89 Если (InName != ActiveTestName)
91   Вызывает UE_LOGF(LogFunctionalTest, Error, "SetFunctionalComplete: Complete name %ls did not match active name %ls", *InName, *ActiveTestName)
94 Записывает в bIsFunctionalTestRunning значение false
95 Записывает в ActiveTestName значение TEXT("")
```

<a id="sym-946925"></a>

## AFunctionalTestGameMode::AFunctionalTestGameMode

Source/Developer/FunctionalTesting/Private/FunctionalTestGameMode.cpp, строка 8 · function

```
AFunctionalTestGameMode::AFunctionalTestGameMode(const FObjectInitializer & ObjectInitializer)
```

AST · строки 8–12

```
9 Инициализирует — : Super(ObjectInitializer)
11 Записывает в DefaultPawnClass значение ASpectatorPawn::StaticClass()
```

<a id="sym-946926"></a>

## AFunctionalTestLevelScript::AFunctionalTestLevelScript

Source/Developer/FunctionalTesting/Private/FunctionalTestLevelScript.cpp, строка 7 · function

```
AFunctionalTestLevelScript::AFunctionalTestLevelScript(const FObjectInitializer & ObjectInitializer)
```

AST · строки 7–10

```
8 Инициализирует — : Super(ObjectInitializer)
9 Пустое тело функции.
```

<a id="sym-946927"></a>

## UFunctionalTestUtilityLibrary::TraceChannelTestUtil

Source/Developer/FunctionalTesting/Private/FunctionalTestUtilityLibrary.cpp, строка 8 · function

```
UTraceQueryTestResults * UFunctionalTestUtilityLibrary::TraceChannelTestUtil(UObject * WorldContextObject,const FTraceChannelTestBatchOptions & BatchOptions,const FVector Start,const FVector End,float SphereCapsuleRadius,float CapsuleHalfHeight,FVector BoxHalfSize,const FRotator Orientation,ETraceTypeQuery TraceChannel,TArray<TEnumAsByte<EObjectTypeQuery>> ObjectTypes,FName ProfileName,bool bTraceComplex,const TArray<AActor * > & ActorsToIgnore,bool bIgnoreSelf,EDrawDebugTrace::Type DrawDebugType,FLinearColor TraceColor,FLinearColor TraceHitColor,float DrawTime)
```

AST · строки 8–107

```
10 Объявляет — UTraceQueryTestResults* Results = NewObject<UTraceQueryTestResults>();
11 Если (Results)
14   Записывает в Results->BatchOptions значение BatchOptions
15   Если (BatchOptions.bLineTrace)
17     Если (BatchOptions.bChannelTrace)
19       Записывает в Results->ChannelResults.LineResults.bSingleResult значение UKismetSystemLibrary::LineTraceSingle(WorldContextObject, Start, End, TraceChannel, bTraceComplex, ActorsToIgnore, DrawDebugType, Results->ChannelResults.LineResults.SingleHit, bIgnoreSelf, TraceColor, TraceHitColor, DrawTime)
20       Записывает в Results->ChannelResults.LineResults.bMultiResult значение UKismetSystemLibrary::LineTraceMulti(WorldContextObject, Start, End, TraceChannel, bTraceComplex, ActorsToIgnore, DrawDebugType, Results->ChannelResults.LineResults.MultiHits, bIgnoreSelf, TraceColor, TraceHitColor, DrawTime)
23     Если (BatchOptions.bObjectsTrace)
25       Записывает в Results->ObjectResults.LineResults.bSingleResult значение UKismetSystemLibrary::LineTraceSingleForObjects(WorldContextObject, Start, End, ObjectTypes, bTraceComplex, ActorsToIgnore, DrawDebugType, Results->ObjectResults.LineResults.SingleHit, bIgnoreSelf, TraceColor, TraceHitColor, DrawTime)
26       Записывает в Results->ObjectResults.LineResults.bMultiResult значение UKismetSystemLibrary::LineTraceMultiForObjects(WorldContextObject, Start, End, ObjectTypes, bTraceComplex, ActorsToIgnore, DrawDebugType, Results->ObjectResults.LineResults.MultiHits, bIgnoreSelf, TraceColor, TraceHitColor, DrawTime)
29     Если (BatchOptions.bProfileTrace)
31       Записывает в Results->ProfileResults.LineResults.bSingleResult значение UKismetSystemLibrary::LineTraceSingleByProfile(WorldContextObject, Start, End, ProfileName, bTraceComplex, ActorsToIgnore, DrawDebugType, Results->ProfileResults.LineResults.SingleHit, bIgnoreSelf, TraceColor, TraceHitColor, DrawTime)
32       Записывает в Results->ProfileResults.LineResults.bMultiResult значение UKismetSystemLibrary::LineTraceMultiByProfile(WorldContextObject, Start, End, ProfileName, bTraceComplex, ActorsToIgnore, DrawDebugType, Results->ProfileResults.LineResults.MultiHits, bIgnoreSelf, TraceColor, TraceHitColor, DrawTime)
38   Если (BatchOptions.bSphereTrace)
40     Если (BatchOptions.bChannelTrace)
42       Записывает в Results->ChannelResults.SphereResults.bSingleResult значение UKismetSystemLibrary::SphereTraceSingle(WorldContextObject, Start, End, SphereCapsuleRadius, TraceChannel, bTraceComplex, ActorsToIgnore, DrawDebugType, Results->ChannelResults.SphereResults.SingleHit, bIgnoreSelf, TraceColor, TraceHitColor, DrawTime)
43       Записывает в Results->ChannelResults.SphereResults.bMultiResult значение UKismetSystemLibrary::SphereTraceMulti(WorldContextObject, Start, End, SphereCapsuleRadius, TraceChannel, bTraceComplex, ActorsToIgnore, DrawDebugType, Results->ChannelResults.SphereResults.MultiHits, bIgnoreSelf, TraceColor, TraceHitColor, DrawTime)
46     Если (BatchOptions.bObjectsTrace)
48       Записывает в Results->ObjectResults.SphereResults.bSingleResult значение UKismetSystemLibrary::SphereTraceSingleForObjects(WorldContextObject, Start, End, SphereCapsuleRadius, ObjectTypes, bTraceComplex, ActorsToIgnore, DrawDebugType, Results->ObjectResults.SphereResults.SingleHit, bIgnoreSelf, TraceColor, TraceHitColor, DrawTime)
49       Записывает в Results->ObjectResults.SphereResults.bMultiResult значение UKismetSystemLibrary::SphereTraceMultiForObjects(WorldContextObject, Start, End, SphereCapsuleRadius, ObjectTypes, bTraceComplex, ActorsToIgnore, DrawDebugType, Results->ObjectResults.SphereResults.MultiHits, bIgnoreSelf, TraceColor, TraceHitColor, DrawTime)
52     Если (BatchOptions.bProfileTrace)
54       Записывает в Results->ProfileResults.SphereResults.bSingleResult значение UKismetSystemLibrary::SphereTraceSingleByProfile(WorldContextObject, Start, End, SphereCapsuleRadius, ProfileName, bTraceComplex, ActorsToIgnore, DrawDebugType, Results->ProfileResults.SphereResults.SingleHit, bIgnoreSelf, TraceColor, TraceHitColor, DrawTime)
55       Записывает в Results->ProfileResults.SphereResults.bMultiResult значение UKismetSystemLibrary::SphereTraceMultiByProfile(WorldContextObject, Start, End, SphereCapsuleRadius, ProfileName, bTraceComplex, ActorsToIgnore, DrawDebugType, Results->ProfileResults.SphereResults.MultiHits, bIgnoreSelf, TraceColor, TraceHitColor, DrawTime)
60   Если (BatchOptions.bCapsuleTrace)
62     Если (BatchOptions.bChannelTrace)
64       Записывает в Results->ChannelResults.CapsuleResults.bSingleResult значение UKismetSystemLibrary::CapsuleTraceSingle(WorldContextObject, Start, End, SphereCapsuleRadius, CapsuleHalfHeight, TraceChannel, bTraceComplex, ActorsToIgnore, DrawDebugType, Results->ChannelResults.CapsuleResults.SingleHit, bIgnoreSelf, TraceColor, TraceHitColor, DrawTime)
65       Записывает в Results->ChannelResults.CapsuleResults.bMultiResult значение UKismetSystemLibrary::CapsuleTraceMulti(WorldContextObject, Start, End, SphereCapsuleRadius, CapsuleHalfHeight, TraceChannel, bTraceComplex, ActorsToIgnore, DrawDebugType, Results->ChannelResults.CapsuleResults.MultiHits, bIgnoreSelf, TraceColor, TraceHitColor, DrawTime)
68     Если (BatchOptions.bObjectsTrace)
70       Записывает в Results->ObjectResults.CapsuleResults.bSingleResult значение UKismetSystemLibrary::CapsuleTraceSingleForObjects(WorldContextObject, Start, End, SphereCapsuleRadius, CapsuleHalfHeight, ObjectTypes, bTraceComplex, ActorsToIgnore, DrawDebugType, Results->ObjectResults.CapsuleResults.SingleHit, bIgnoreSelf, TraceColor, TraceHitColor, DrawTime)
71       Записывает в Results->ObjectResults.CapsuleResults.bMultiResult значение UKismetSystemLibrary::CapsuleTraceMultiForObjects(WorldContextObject, Start, End, SphereCapsuleRadius, CapsuleHalfHeight, ObjectTypes, bTraceComplex, ActorsToIgnore, DrawDebugType, Results->ObjectResults.CapsuleResults.MultiHits, bIgnoreSelf, TraceColor, TraceHitColor, DrawTime)
74     Если (BatchOptions.bProfileTrace)
76       Записывает в Results->ProfileResults.CapsuleResults.bSingleResult значение UKismetSystemLibrary::CapsuleTraceSingleByProfile(WorldContextObject, Start, End, SphereCapsuleRadius, CapsuleHalfHeight, ProfileName, bTraceComplex, ActorsToIgnore, DrawDebugType, Results->ProfileResults.CapsuleResults.SingleHit, bIgnoreSelf, TraceColor, TraceHitColor, DrawTime)
77       Записывает в Results->ProfileResults.CapsuleResults.bMultiResult значение UKismetSystemLibrary::CapsuleTraceMultiByProfile(WorldContextObject, Start, End, SphereCapsuleRadius, CapsuleHalfHeight, ProfileName, bTraceComplex, ActorsToIgnore, DrawDebugType, Results->ProfileResults.CapsuleResults.MultiHits, bIgnoreSelf, TraceColor, TraceHitColor, DrawTime)
82   Если (BatchOptions.bBoxTrace)
84     Если (BatchOptions.bChannelTrace)
86       Записывает в Results->ChannelResults.BoxResults.bSingleResult значение UKismetSystemLibrary::BoxTraceSingle(WorldContextObject, Start, End, BoxHalfSize, Orientation, TraceChannel, bTraceComplex, ActorsToIgnore, DrawDebugType, Results->ChannelResults.BoxResults.SingleHit, bIgnoreSelf, TraceColor, TraceHitColor, DrawTime)
87       Записывает в Results->ChannelResults.BoxResults.bMultiResult значение UKismetSystemLibrary::BoxTraceMulti(WorldContextObject, Start, End, BoxHalfSize, Orientation, TraceChannel, bTraceComplex, ActorsToIgnore, DrawDebugType, Results->ChannelResults.BoxResults.MultiHits, bIgnoreSelf, TraceColor, TraceHitColor, DrawTime)
90     Если (BatchOptions.bObjectsTrace)
92       Записывает в Results->ObjectResults.BoxResults.bSingleResult значение UKismetSystemLibrary::BoxTraceSingleForObjects(WorldContextObject, Start, End, BoxHalfSize, Orientation, ObjectTypes, bTraceComplex, ActorsToIgnore, DrawDebugType, Results->ObjectResults.BoxResults.SingleHit, bIgnoreSelf, TraceColor, TraceHitColor, DrawTime)
93       Записывает в Results->ObjectResults.BoxResults.bMultiResult значение UKismetSystemLibrary::BoxTraceMultiForObjects(WorldContextObject, Start, End, BoxHalfSize, Orientation, ObjectTypes, bTraceComplex, ActorsToIgnore, DrawDebugType, Results->ObjectResults.BoxResults.MultiHits, bIgnoreSelf, TraceColor, TraceHitColor, DrawTime)
96     Если (BatchOptions.bProfileTrace)
98       Записывает в Results->ProfileResults.BoxResults.bSingleResult значение UKismetSystemLibrary::BoxTraceSingleByProfile(WorldContextObject, Start, End, BoxHalfSize, Orientation, ProfileName, bTraceComplex, ActorsToIgnore, DrawDebugType, Results->ProfileResults.BoxResults.SingleHit, bIgnoreSelf, TraceColor, TraceHitColor, DrawTime)
99       Записывает в Results->ProfileResults.BoxResults.bMultiResult значение UKismetSystemLibrary::BoxTraceMultiByProfile(WorldContextObject, Start, End, BoxHalfSize, Orientation, ProfileName, bTraceComplex, ActorsToIgnore, DrawDebugType, Results->ProfileResults.BoxResults.MultiHits, bIgnoreSelf, TraceColor, TraceHitColor, DrawTime)
103   Вызывает Results->CaptureNames()
106 Возвращает Results
```

<a id="sym-946928"></a>

## FWaitForFTestsToFinish::Update

Source/Developer/FunctionalTesting/Private/FunctionalTestingHelper.cpp, строка 6 · function

```
bool FWaitForFTestsToFinish::Update()
```

AST · строки 6–9

```
8 Возвращает IFunctionalTestingModule::Get().IsRunning() == false
```

<a id="sym-946929"></a>

## FTriggerFTests::Update

Source/Developer/FunctionalTesting/Private/FunctionalTestingHelper.cpp, строка 11 · function

```
bool FTriggerFTests::Update()
```

AST · строки 11–28

```
13 Объявляет — IFunctionalTestingModule& Module = IFunctionalTestingModule::Get();
14 Если (Module.IsFinished())
17   Если (Module.IsRunning())
19     Вызывает Module.SetLooping(false)
21   Иначе
23     Вызывает Module.RunAllTestsOnMap(false, false)
27 Возвращает true
```

<a id="sym-946930"></a>

## FTriggerFTest::Update

Source/Developer/FunctionalTesting/Private/FunctionalTestingHelper.cpp, строка 30 · function

```
bool FTriggerFTest::Update()
```

AST · строки 30–47

```
32 Объявляет — IFunctionalTestingModule& Module = IFunctionalTestingModule::Get();
33 Если (Module.IsFinished())
36   Если (Module.IsRunning())
38     Вызывает IFunctionalTestingModule::Get().SetLooping(false)
40   Иначе
42     Вызывает IFunctionalTestingModule::Get().RunTestOnMap(TestName, false, false)
46 Возвращает true
```

<a id="sym-946931"></a>

## FStartFTestsOnMap::Update

Source/Developer/FunctionalTesting/Private/FunctionalTestingHelper.cpp, строка 49 · function

```
bool FStartFTestsOnMap::Update()
```

AST · строки 49–59

```
55 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FTriggerFTests)
56 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FWaitForFTestsToFinish)
58 Возвращает true
```

<a id="sym-946932"></a>

## FStartFTestOnMap::Update

Source/Developer/FunctionalTesting/Private/FunctionalTestingHelper.cpp, строка 61 · function

```
bool FStartFTestOnMap::Update()
```

AST · строки 61–67

```
63 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FTriggerFTest(TestName))
64 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FWaitForFTestsToFinish)
66 Возвращает true
```

<a id="sym-946933"></a>

## UE::Private::FTickEditorTest::FTickEditorTest

Source/Developer/FunctionalTesting/Private/FunctionalTestingManager.cpp, строка 32 · function

```
UE::Private::FTickEditorTest::FTickEditorTest(TObjectPtr<AFunctionalTest> InActor)
```

AST · строки 32–36

```
33 Инициализирует — : FTickableEditorObject() , Actor(InActor)
35 Пустое тело функции.
```

<a id="sym-946934"></a>

## UE::Private::FTickEditorTest::Tick

Source/Developer/FunctionalTesting/Private/FunctionalTestingManager.cpp, строка 39 · prototype

```
void UE::Private::FTickEditorTest::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0947.md#sym-946937)

<a id="sym-946935"></a>

## UE::Private::FTickEditorTest::GetTickableTickType

Source/Developer/FunctionalTesting/Private/FunctionalTestingManager.cpp, строка 40 · function

```
ETickableTickType UE::Private::FTickEditorTest::GetTickableTickType() const
```

AST · строки 40–43

```
42 Возвращает ETickableTickType::Always
```

<a id="sym-946936"></a>

## UE::Private::FTickEditorTest::GetStatId

Source/Developer/FunctionalTesting/Private/FunctionalTestingManager.cpp, строка 44 · function

```
TStatId UE::Private::FTickEditorTest::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FTickEditorTest, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 44–47

```
46 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FTickEditorTest, STATGROUP_Tickables)
```

<a id="sym-946937"></a>

## UE::Private::FTickEditorTest::Tick

Source/Developer/FunctionalTesting/Private/FunctionalTestingManager.cpp, строка 52 · function

```
void UE::Private::FTickEditorTest::Tick(float DeltaTime)
```

AST · строки 52–59

```
54 Объявляет — const TGuardValue ScriptExecutionGuard(GAllowActorScriptExecutionInEditor, true);
55 Если (Actor)
57   Вызывает Actor->Tick(DeltaTime)
```

<a id="sym-946938"></a>

## UFunctionalTestingManager::UFunctionalTestingManager

Source/Developer/FunctionalTesting/Private/FunctionalTestingManager.cpp, строка 64 · function

```
UFunctionalTestingManager::UFunctionalTestingManager(const FObjectInitializer & ObjectInitializer)
```

AST · строки 64–77

```
65 Инициализирует — : Super(ObjectInitializer) , bIsRunning(false) , bFinished(false) , bLooped(false) , bInitialDelayApplied(false) , bIsTearingDown(false) , CurrentIteration(INDEX_NONE)
73 Если (HasAnyFlags(RF_ClassDefaultObject) == false)
75   Записывает в TestFinishedObserver значение FFunctionalTestDoneSignature::CreateUObject(this, &UFunctionalTestingManager::OnTestDone)
```

<a id="sym-946939"></a>

## UFunctionalTestingManager::SetUpTests

Source/Developer/FunctionalTesting/Private/FunctionalTestingManager.cpp, строка 79 · function

```
void UFunctionalTestingManager::SetUpTests()
```

Передаёт управление OnSetupTests.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 79–82

```
81 Вызывает OnSetupTests.Broadcast()
```

<a id="sym-946940"></a>

## FSortTestActorsByName::operator ()

Source/Developer/FunctionalTesting/Private/FunctionalTestingManager.cpp, строка 86 · function

```
bool FSortTestActorsByName::operator ()(const AFunctionalTest & A,const AFunctionalTest & B) const
```

AST · строки 86–89

```
88 Возвращает A.GetName() > B.GetName()
```

<a id="sym-946941"></a>

## UFunctionalTestingManager::RunAllFunctionalTests

Source/Developer/FunctionalTesting/Private/FunctionalTestingManager.cpp, строка 92 · function

```
bool UFunctionalTestingManager::RunAllFunctionalTests(UObject * WorldContextObject,bool bNewLog,bool bRunLooped,FString ReproString)
```

AST · строки 92–160

```
94 Объявляет — UFunctionalTestingManager* Manager = GetManager(WorldContextObject);
95 Если (!ensureAsRuntimeWarning(Manager != nullptr))
97   Возвращает false
100 Если (Manager->bIsRunning)
102   Вызывает UE_LOGF(LogFunctionalTest, Log, "Functional tests are already running.")
103   Возвращает true
106 Объявляет — UWorld* World = GEngine->GetWorldFromContextObjectChecked(WorldContextObject);
107 Вызывает GEngine->ForceGarbageCollection(true)
109 Записывает в Manager->bFinished значение false
110 Записывает в Manager->bLooped значение bRunLooped
111 Записывает в Manager->CurrentIteration значение 0
112 Вызывает Manager->TestsLeft.Reset()
113 Вызывает Manager->AllTests.Reset()
114 Вызывает Manager->SetReproString(ReproString)
116 Вызывает Manager->SetUpTests()
118 Если (Manager->TestReproStrings.Num() > 0)
120   Вызывает UE_LOGF(LogFunctionalTest, Log, "Running tests indicated by Repro String: %ls", *ReproString)
121   Вызывает Manager->TriggerFirstValidTest()
123 Иначе
125   Цикл — for (TActorIterator<APhasedAutomationActorBase> It(World); It; ++It)
127     Объявляет — APhasedAutomationActorBase* PAA = (*It);
128     Вызывает Manager->OnTestsComplete.AddDynamic(PAA, &APhasedAutomationActorBase::OnFunctionalTestingComplete)
129     Вызывает Manager->OnTestsBegin.AddDynamic(PAA, &APhasedAutomationActorBase::OnFunctionalTestingBegin)
132   Цикл — for (TActorIterator<AFunctionalTest> It(World); It; ++It)
134     Объявляет — AFunctionalTest* Test = (*It);
135     Если (Test != nullptr && Test->IsEnabled() == true)
137       Вызывает Manager->AllTests.Add(Test)
141   Вызывает Manager->AllTests.Sort(FSortTestActorsByName())
143   Если (Manager->AllTests.Num() > 0)
145     Записывает в Manager->TestsLeft значение Manager->AllTests
147     Вызывает Manager->OnTestsBegin.Broadcast()
149     Вызывает Manager->TriggerFirstValidTest()
153 Если (Manager->bIsRunning == false)
155   Вызывает UE_LOGF(LogFunctionalTest, Warning, "No tests defined on map or . DONE.")
156   Возвращает false
159 Возвращает true
```

<a id="sym-946942"></a>

## UFunctionalTestingManager::TriggerFirstValidTest

Source/Developer/FunctionalTesting/Private/FunctionalTestingManager.cpp, строка 162 · function

```
void UFunctionalTestingManager::TriggerFirstValidTest()
```

AST · строки 162–200

```
164 Объявляет — UWorld* World = GetWorld();
165 Вызывает check(World)
166 Записывает в bIsRunning значение true
168 Объявляет — bool bIsWorldInitialized = (World->AreActorsInitialized() && (!World->GetWorldSettings()->IsNavigationSystemEnabled() || !UNavigationSystemV1::IsNavigationBeingBuilt(World)) && (World->GetNumPlayerControllers() != 0) && World->GetFirstPlayerController()->GetPawnOrSpectator() != nullptr);
172 Ветка препроцессора — #if WITH_EDITOR
173   Объявляет — const bool bInEditorWorld = (World->WorldType == EWorldType::Editor);
175   Обновляет bIsWorldInitialized операцией |= с bInEditorWorld
176   Обновляет bInitialDelayApplied операцией |= с bInEditorWorld
180   Если (bInEditorWorld)
182     Вызывает UE_LOGF(LogTemp, Log, "Running %ls in Editor World", TestReproStrings.Num() > 0 ? *TestReproStrings[0] : TEXT("unknown test"))
186 Если (bInitialDelayApplied == true && bIsWorldInitialized)
188   Записывает в bIsRunning значение RunFirstValidTest()
189   Если (bIsRunning == false)
191     Вызывает AllTestsDone()
194 Иначе
196   Записывает в bInitialDelayApplied значение true
197   Объявляет — static const float WaitingTime = 0.25f;
198   Вызывает World->GetTimerManager().SetTimer(TriggerFirstValidTestTimerHandle, this, &UFunctionalTestingManager::TriggerFirstValidTest, WaitingTime)
```

<a id="sym-946943"></a>

## UFunctionalTestingManager::GetManager

Source/Developer/FunctionalTesting/Private/FunctionalTestingManager.cpp, строка 202 · function

```
UFunctionalTestingManager * UFunctionalTestingManager::GetManager(UObject * WorldContext)
```

AST с фрагментами · строки 202–231

```
204 Объявляет — UFunctionalTestingManager* Manager = IFunctionalTestingModule::Get().GetCurrentManager();
206 Если (Manager == nullptr)
208   Если (UWorld* World = GEngine->GetWorldFromContextObject(WorldContext, EGetWorldErrorMode::LogAndReturnNull))
210     Если (World->WorldType == EWorldType::PIE || World->WorldType == EWorldType::Game #if WITH_EDITOR || World->WorldType == EWorldType::Editor #endif )
216       Записывает в Manager значение NewObject<UFunctionalTestingManager>(World)
217       Вызывает IFunctionalTestingModule::Get().SetManager(Manager)
220       Вызывает Manager->AddToRoot()
221       Вызывает FWorldDelegates::OnWorldCleanup.AddUObject(Manager, &UFunctionalTestingManager::OnWorldCleanedUp)
224   Иначе
226     Вызывает ensureMsgf(false, TEXT("Tried to add a functional test manager to a non-game world."))
230 Возвращает Manager
```

<a id="sym-946944"></a>

## UFunctionalTestingManager::GetWorld

Source/Developer/FunctionalTesting/Private/FunctionalTestingManager.cpp, строка 233 · function

```
UWorld * UFunctionalTestingManager::GetWorld() const
```

AST · строки 233–236

```
235 Возвращает GEngine->GetWorldFromContextObjectChecked(GetOuter())
```

<a id="sym-946945"></a>

## UFunctionalTestingManager::OnWorldCleanedUp

Source/Developer/FunctionalTesting/Private/FunctionalTestingManager.cpp, строка 238 · function

```
void UFunctionalTestingManager::OnWorldCleanedUp(UWorld * World,bool bSessionEnded,bool bCleanupResources)
```

AST · строки 238–250

```
240 Объявляет — UWorld* MyWorld = GetWorld();
241 Если (MyWorld == World)
243   Вызывает RemoveFromRoot()
246   Вызывает IFunctionalTestingModule::Get().SetManager(nullptr)
248   Записывает в bIsTearingDown значение true
```

<a id="sym-946946"></a>

## UFunctionalTestingManager::OnTestDone

Source/Developer/FunctionalTesting/Private/FunctionalTestingManager.cpp, строка 252 · function

```
void UFunctionalTestingManager::OnTestDone(AFunctionalTest * FTest)
```

AST · строки 252–262

```
255 Вызывает DECLARE_CYCLE_STAT(TEXT("FSimpleDelegateGraphTask.Requesting to build next tile if necessary"), STAT_FSimpleDelegateGraphTask_RequestingToBuildNextTileIfNecessary, STATGROUP_TaskGraphTasks)
259 Вызывает FSimpleDelegateGraphTask::CreateAndDispatchWhenReady( FSimpleDelegateGraphTask::FDelegate::CreateUObject(this, &UFunctionalTestingManager::NotifyTestDone, FTest), GET_STATID(STAT_FSimpleDelegateGraphTask_RequestingToBuildNextTileIfNecessary), NULL, ENamedThreads::GameThread)
```

<a id="sym-946947"></a>

## UFunctionalTestingManager::NotifyTestDone

Source/Developer/FunctionalTesting/Private/FunctionalTestingManager.cpp, строка 264 · function

```
void UFunctionalTestingManager::NotifyTestDone(AFunctionalTest * FTest)
```

AST · строки 264–298

```
266 Ветка препроцессора — #if WITH_EDITOR
267   Вызывает EditorTick.Reset()
270 Если (FTest->OnWantsReRunCheck() == false && FTest->WantsToRunAgain() == false)
274   Если (FTest->RerunCauses.Num() > 0)
276     Записывает в FTest->CurrentRerunCause значение FTest->RerunCauses.Pop()
278   Иначе
280     Вызывает TestsLeft.RemoveSingle(FTest)
281     Вызывает FTest->CleanUp()
285 Если ((TestsLeft.Num() > 0 || TestReproStrings.Num() > 0) && !bIsTearingDown)
287   Записывает в bIsRunning значение RunFirstValidTest()
289 Иначе
291   Записывает в bIsRunning значение false
294 Если (bIsRunning == false)
296   Вызывает AllTestsDone()
```

<a id="sym-946948"></a>

## UFunctionalTestingManager::AllTestsDone

Source/Developer/FunctionalTesting/Private/FunctionalTestingManager.cpp, строка 300 · function

```
void UFunctionalTestingManager::AllTestsDone()
```

AST · строки 300–328

```
302 Если (bLooped == true)
304   Операция — ++CurrentIteration
307   Вызывает ensure(TestReproStrings.Num() == 0)
308   Вызывает SetReproString(StartingReproString)
309   Записывает в TestsLeft значение AllTests
311   Вызывает UE_LOGF(LogFunctionalTest, Log, "----- Starting iteration %d -----", CurrentIteration)
312   Записывает в bIsRunning значение RunFirstValidTest()
313   Если (bIsRunning == false)
315     Вызывает UE_LOGF(LogFunctionalTest, Warning, "Failed to start another iteration.")
318 Иначе
320   Вызывает OnTestsComplete.Broadcast()
321   Записывает в bFinished значение true
322   Ветка препроцессора — #if WITH_EDITOR
323     Вызывает EditorTick.Reset()
325   Вызывает IFunctionalTestingModule::Get().SetManager(nullptr)
326   Вызывает RemoveFromRoot()
```

<a id="sym-946949"></a>

## UFunctionalTestingManager::RunFirstValidTest

Source/Developer/FunctionalTesting/Private/FunctionalTestingManager.cpp, строка 330 · function

```
bool UFunctionalTestingManager::RunFirstValidTest()
```

AST · строки 330–448

```
332 Объявляет — bool bTestSuccessfullyTriggered = false;
334 Если (TestReproStrings.Num() > 0)
336   Объявляет — UWorld* World = GetWorld();
338   Если (World == nullptr)
340     Вызывает UE_LOGF(LogFunctionalTest, Warning, "Unable to find testing world!")
341     Возвращает bTestSuccessfullyTriggered
344   Цикл с условием — while (TestReproStrings.Num() > 0)
346     Объявляет — TArray<FString> TestParams;
347     Объявляет — const FString SingleTestReproString = TestReproStrings[0];
348     Вызывает TestReproStrings.RemoveAt(0)
350     Вызывает SingleTestReproString.ParseIntoArray(TestParams, TEXT("#"), /*InCullEmpty=*/true)
352     Если (TestParams.Num() == 0)
354       Вызывает UE_LOGF(LogFunctionalTest, Warning, "Unable to parse \'%ls\'", *SingleTestReproString)
355       Переходит к следующей итерации — continue;
359     Объявляет — const FString TestName = TestParams[0];
360     Вызывает TestParams.RemoveAt(0, EAllowShrinking::No)
362     Объявляет — AFunctionalTest* TestToRun = nullptr;
363     Цикл — for (TActorIterator<AFunctionalTest> It(World); It; ++It)
365       Если (It->GetName() == TestName)
367         Записывает в TestToRun значение *It
371     Если (TestToRun)
375       Вызывает TestsLeft.Add(TestToRun)
377       Записывает в TestToRun->TestFinishedObserver значение TestFinishedObserver
378       Если (TestToRun->RunTest(TestParams))
380         Ветка препроцессора — #if WITH_EDITOR
381           Если (!World->HasBegunPlay() && World->WorldType == EWorldType::Editor)
383             Записывает в EditorTick значение MakeUnique<UE::Private::FTickEditorTest>(TestToRun)
385           Иначе
387             Вызывает EditorTick.Reset()
390         Записывает в bTestSuccessfullyTriggered значение true
391         Выходит из ближайшего цикла или switch — break;
393       Иначе
395         Вызывает UE_LOGF(LogFunctionalTest, Warning, "Test \'%ls\' failed to start", *TestToRun->GetName())
398     Иначе
400       Вызывает UE_LOGF(LogFunctionalTest, Warning, "Unable to find test \'%ls\' in world %ls, the available tests are...", *TestName, *World->GetFullName())
403       Цикл — for (TActorIterator<AFunctionalTest> It(World); It; ++It)
405         Вызывает UE_LOGF(LogFunctionalTest, Warning, "\'%ls\'.", *It->GetName())
411 Если (bTestSuccessfullyTriggered == false)
413   Цикл — for (int32 Index = TestsLeft.Num()-1; Index >= 0; --Index)
415     Объявляет — bool bRemove = TestsLeft[Index] == NULL;
416     Если (TestsLeft[Index] != NULL)
418       Вызывает ensure(TestsLeft[Index]->IsEnabled())
419       Записывает в TestsLeft[Index]->TestFinishedObserver значение TestFinishedObserver
420       Если (TestsLeft[Index]->RunTest())
422         Если (TestsLeft[Index]->IsRunning() == true)
424           Записывает в bTestSuccessfullyTriggered значение true
425           Выходит из ближайшего цикла или switch — break;
427         Иначе
430           Записывает в bRemove значение true
433       Иначе
435         Вызывает UE_LOGF(LogFunctionalTest, Warning, "Test: %ls failed to start", *TestsLeft[Index]->GetName())
436         Записывает в bRemove значение true
440     Если (bRemove)
442       Вызывает TestsLeft.RemoveAtSwap(Index, EAllowShrinking::No)
447 Возвращает bTestSuccessfullyTriggered
```

<a id="sym-946950"></a>

## UFunctionalTestingManager::SetReproString

Source/Developer/FunctionalTesting/Private/FunctionalTestingManager.cpp, строка 450 · function

```
void UFunctionalTestingManager::SetReproString(FString ReproString)
```

AST · строки 450–458

```
452 Вызывает TestReproStrings.Reset()
453 Записывает в StartingReproString значение ReproString
454 Если (ReproString.IsEmpty() == false)
456   Вызывает ReproString.ParseIntoArray(TestReproStrings, FFunctionalTesting::ReproStringTestSeparator, /*InCullEmpty=*/true)
```

<a id="sym-946951"></a>

## DEFINE_LOG_CATEGORY

Source/Developer/FunctionalTesting/Private/FunctionalTestingModule.cpp, строка 21 · prototype

```
DEFINE_LOG_CATEGORY(LogFunctionalTest)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-946952"></a>

## FFunctionalTestingModule::StartupModule

Source/Developer/FunctionalTesting/Private/FunctionalTestingModule.cpp, строка 26 · prototype

```
void FFunctionalTestingModule::StartupModule()
```

[Разбор связанной реализации](symbols-0947.md#sym-946967)

<a id="sym-946953"></a>

## FFunctionalTestingModule::ShutdownModule

Source/Developer/FunctionalTesting/Private/FunctionalTestingModule.cpp, строка 27 · prototype

```
void FFunctionalTestingModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0947.md#sym-946968)

<a id="sym-946954"></a>

## FFunctionalTestingModule::RunAllTestsOnMap

Source/Developer/FunctionalTesting/Private/FunctionalTestingModule.cpp, строка 29 · prototype

```
void FFunctionalTestingModule::RunAllTestsOnMap(bool bClearLog,bool bRunLooped)
```

[Разбор связанной реализации](symbols-0947.md#sym-946981)

<a id="sym-946955"></a>

## FFunctionalTestingModule::RunTestOnMap

Source/Developer/FunctionalTesting/Private/FunctionalTestingModule.cpp, строка 30 · prototype

```
void FFunctionalTestingModule::RunTestOnMap(const FString & TestName,bool bClearLog,bool bRunLooped)
```

[Разбор связанной реализации](symbols-0947.md#sym-946982)

<a id="sym-946956"></a>

## FFunctionalTestingModule::MarkPendingActivation

Source/Developer/FunctionalTesting/Private/FunctionalTestingModule.cpp, строка 31 · prototype

```
void FFunctionalTestingModule::MarkPendingActivation()
```

[Разбор связанной реализации](symbols-0947.md#sym-946977)

<a id="sym-946957"></a>

## FFunctionalTestingModule::IsActivationPending

Source/Developer/FunctionalTesting/Private/FunctionalTestingModule.cpp, строка 32 · prototype

```
bool FFunctionalTestingModule::IsActivationPending() const
```

[Разбор связанной реализации](symbols-0947.md#sym-946978)

<a id="sym-946958"></a>

## FFunctionalTestingModule::IsRunning

Source/Developer/FunctionalTesting/Private/FunctionalTestingModule.cpp, строка 33 · prototype

```
bool FFunctionalTestingModule::IsRunning() const
```

[Разбор связанной реализации](symbols-0947.md#sym-946975)

<a id="sym-946959"></a>

## FFunctionalTestingModule::IsFinished

Source/Developer/FunctionalTesting/Private/FunctionalTestingModule.cpp, строка 34 · prototype

```
bool FFunctionalTestingModule::IsFinished() const
```

[Разбор связанной реализации](symbols-0947.md#sym-946976)

<a id="sym-946960"></a>

## FFunctionalTestingModule::SetManager

Source/Developer/FunctionalTesting/Private/FunctionalTestingModule.cpp, строка 35 · prototype

```
void FFunctionalTestingModule::SetManager(class UFunctionalTestingManager * NewManager)
```

[Разбор связанной реализации](symbols-0947.md#sym-946973)

<a id="sym-946961"></a>

## FFunctionalTestingModule::GetCurrentManager

Source/Developer/FunctionalTesting/Private/FunctionalTestingModule.cpp, строка 36 · prototype

```
class:UFunctionalTestingManager * FFunctionalTestingModule::GetCurrentManager()
```

[Разбор связанной реализации](symbols-0947.md#sym-946974)

<a id="sym-946962"></a>

## FFunctionalTestingModule::SetLooping

Source/Developer/FunctionalTesting/Private/FunctionalTestingModule.cpp, строка 37 · prototype

```
void FFunctionalTestingModule::SetLooping(const bool bLoop)
```

[Разбор связанной реализации](symbols-0947.md#sym-946979)

<a id="sym-946963"></a>

## FFunctionalTestingModule::GetMapTests

Source/Developer/FunctionalTesting/Private/FunctionalTestingModule.cpp, строка 38 · prototype

```
void FFunctionalTestingModule::GetMapTests(bool bEditorOnlyTests,TArray<FString> & OutBeautifiedNames,TArray<FString> & OutTestCommands,TArray<FString> & OutTestMapAssets) const
```

[Разбор связанной реализации](symbols-0947.md#sym-946971)

<a id="sym-946964"></a>

## FFunctionalTestingModule::GetMapTests

Source/Developer/FunctionalTesting/Private/FunctionalTestingModule.cpp, строка 39 · prototype

```
void FFunctionalTestingModule::GetMapTests(bool bEditorOnlyTests,TArray<FFunctionalTestInfo> & OutTestInfo,TArray<FString> & OutTestMapAssets) const
```

[Разбор связанной реализации](symbols-0947.md#sym-946972)

<a id="sym-946965"></a>

## FFunctionalTestingModule::GetTestWorld

Source/Developer/FunctionalTesting/Private/FunctionalTestingModule.cpp, строка 42 · prototype

```
UWorld * FFunctionalTestingModule::GetTestWorld()
```

[Разбор связанной реализации](symbols-0947.md#sym-946980)

<a id="sym-946966"></a>

## FFunctionalTestingModule::OnGetAssetTagsForWorld

Source/Developer/FunctionalTesting/Private/FunctionalTestingModule.cpp, строка 43 · prototype

```
void FFunctionalTestingModule::OnGetAssetTagsForWorld(const UWorld * World,FAssetRegistryTagsContext Context)
```

[Разбор связанной реализации](symbols-0947.md#sym-946969)

<a id="sym-946967"></a>

## FFunctionalTestingModule::StartupModule

Source/Developer/FunctionalTesting/Private/FunctionalTestingModule.cpp, строка 50 · function

```
void FFunctionalTestingModule::StartupModule()
```

AST · строки 50–56

```
52 Записывает в bPendingActivation значение false
53 Ветка препроцессора — #if WITH_EDITOR
54   Вызывает FWorldDelegates::GetAssetTagsWithContext.AddRaw(this, &FFunctionalTestingModule::OnGetAssetTagsForWorld)
```

<a id="sym-946968"></a>

## FFunctionalTestingModule::ShutdownModule

Source/Developer/FunctionalTesting/Private/FunctionalTestingModule.cpp, строка 58 · function

```
void FFunctionalTestingModule::ShutdownModule()
```

AST · строки 58–63

```
60 Ветка препроцессора — #if WITH_EDITOR
61   Вызывает FWorldDelegates::GetAssetTagsWithContext.RemoveAll(this)
```

<a id="sym-946969"></a>

## FFunctionalTestingModule::OnGetAssetTagsForWorld

Source/Developer/FunctionalTesting/Private/FunctionalTestingModule.cpp, строка 65 · function

```
void FFunctionalTestingModule::OnGetAssetTagsForWorld(const UWorld * World,FAssetRegistryTagsContext Context)
```

AST · строки 65–102

```
67 Ветка препроцессора — #if WITH_EDITOR
68   Если (!World || World->HasAllFlags(RF_ClassDefaultObject))
70     Завершает вызов без значения
73   Объявляет — TArray<FString> TestNamesRuntime;
74   Объявляет — TArray<FString> TestNamesEditor;
75   Цикл — for (TActorIterator<AFunctionalTest> ActorItr(const_cast<UWorld*>(World), AFunctionalTest::StaticClass(), EActorIteratorFlags::AllActors); ActorItr; ++ActorItr)
77     Объявляет — AFunctionalTest* FunctionalTest = *ActorItr;
79     Если (!FunctionalTest->IsPackageExternal())
82       Если (FunctionalTest->IsEnabledInWorld(World))
84         Объявляет — TArray<FString>& TestNames = IsEditorOnlyObject(FunctionalTest) ? TestNamesEditor : TestNamesRuntime;
85         Вызывает TestNames.Add(FString::Printf(TEXT("%s|%s|%s;"), *FunctionalTest->GetActorLabel(), *FunctionalTest->GetName(), *FunctionalTest->TestTags))
90   Объявляет — auto AddTestNames = [&Context](const TCHAR* TagName, TArray<FString>& TestNames) { if (!TestNames.IsEmpty()) { TestNames.Sort(); FString TestNamesStr = FString::Join(TestNames, TEXT("")); Context.AddTag(UObject::FAssetRegistryTag(TagName, MoveTemp(TestNamesStr), UObject::FAssetRegistryTag::TT_Hidden)); } };
99   Вызывает AddTestNames(TEXT("TestNames"), TestNamesRuntime)
100   Вызывает AddTestNames(TEXT("TestNamesEditor"), TestNamesEditor)
```

<a id="sym-946970"></a>

## FFunctionalTestingModule::OnGetAssetTagsForWorld::__anonf672892c0102

Source/Developer/FunctionalTesting/Private/FunctionalTestingModule.cpp, строка 91 · function

```
FFunctionalTestingModule::OnGetAssetTagsForWorld::__anonf672892c0102(const TCHAR* TagName, TArray<FString>& TestNames)
```

Лямбда AST · строки 91–98

```
90 Захват лямбды — [&Context]
92 Если (!TestNames.IsEmpty())
94   Вызывает TestNames.Sort()
95   Объявляет — FString TestNamesStr = FString::Join(TestNames, TEXT(""));
96   Вызывает Context.AddTag(UObject::FAssetRegistryTag(TagName, MoveTemp(TestNamesStr), UObject::FAssetRegistryTag::TT_Hidden))
```

<a id="sym-946971"></a>

## FFunctionalTestingModule::GetMapTests

Source/Developer/FunctionalTesting/Private/FunctionalTestingModule.cpp, строка 104 · function

```
void FFunctionalTestingModule::GetMapTests(bool bEditorOnlyTests,TArray<FString> & OutBeautifiedNames,TArray<FString> & OutTestCommands,TArray<FString> & OutTestMapAssets) const
```

AST · строки 104–113

```
106 Объявляет — TArray<FFunctionalTestInfo> TestInfo;
107 Вызывает GetMapTests(bEditorOnlyTests, TestInfo, OutTestMapAssets)
108 Перебор — for (FFunctionalTestInfo Info : TestInfo)
110   Вызывает OutBeautifiedNames.Add(Info.BeautifiedName)
111   Вызывает OutTestCommands.Add(Info.TestCommand)
```

<a id="sym-946972"></a>

## FFunctionalTestingModule::GetMapTests

Source/Developer/FunctionalTesting/Private/FunctionalTestingModule.cpp, строка 115 · function

```
void FFunctionalTestingModule::GetMapTests(bool bEditorOnlyTests,TArray<FFunctionalTestInfo> & OutTestInfo,TArray<FString> & OutTestMapAssets) const
```

AST · строки 115–221

```
117 Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::Get().LoadModuleChecked<FAssetRegistryModule>("AssetRegistry").Get();
119 Если (!AssetRegistry.IsLoadingAssets())
121   Ветка препроцессора — #if WITH_EDITOR
122     Объявляет — static bool bDidScan = false;
124     Если (!GIsEditor && !bDidScan)
127       Вызывает AssetRegistry.SearchAllAssets(true)
128       Записывает в bDidScan значение true
132   Объявляет — TArray<FAssetData> MapList;
133   Объявляет — FARFilter Filter;
134   Вызывает Filter.ClassPaths.Add(UWorld::StaticClass()->GetClassPathName())
135   Записывает в Filter.bRecursiveClasses значение true
136   Записывает в Filter.bIncludeOnlyOnDiskAssets значение true
137   Если (AssetRegistry.GetAssets(Filter, /*out*/ MapList))
139     Объявляет — IAutomationControllerModule& AutomationControllerModule = FModuleManager::LoadModuleChecked<IAutomationControllerModule>(TEXT("AutomationController"));
140     Объявляет — IAutomationControllerManagerPtr AutomationController = AutomationControllerModule.GetAutomationController();
141     Объявляет — bool IsDeveloperDirectoryIncluded = AutomationController->IsDeveloperDirectoryIncluded();
143     Перебор — for (const FAssetData& MapAsset : MapList)
145       Объявляет — FString MapAssetPath = MapAsset.GetObjectPathString();
146       Объявляет — FString MapPackageName = MapAsset.PackageName.ToString();
147       Если (!IsDeveloperDirectoryIncluded && MapPackageName.Find(TEXT("/Game/Developers")) == 0)
147         Переходит к следующей итерации — continue;
148       Объявляет — FString PartialSuiteName = MapPackageToAutomationPath(MapAsset);
150       Объявляет — TArray<FString> MapTests;
151       Объявляет — FAssetDataTagMapSharedView::FFindTagResult MapAssetNamesResult = MapAsset.TagsAndValues.FindTag(bEditorOnlyTests ? TEXT("TestNamesEditor") : TEXT("TestNames"));
153       Если (MapAssetNamesResult.IsSet())
155         Вызывает MapAssetNamesResult.GetValue().ParseIntoArray(MapTests, TEXT(";"), true)
158       Ветка препроцессора — #if WITH_EDITOR
160         Если (ULevel::GetIsLevelUsingExternalActorsFromAsset(MapAsset))
162           Объявляет — const FString LevelExternalActorsPath = ULevel::GetExternalActorsPath(MapPackageName);
165           Вызывает AssetRegistry.ScanPathsSynchronous({ LevelExternalActorsPath }, /*bForceRescan*/false, /*bIgnoreDenyListScanFilters*/false)
167           Объявляет — FARFilter ActorsFilter;
168           Записывает в ActorsFilter.bRecursivePaths значение true
169           Записывает в ActorsFilter.bIncludeOnlyOnDiskAssets значение true
170           Вызывает ActorsFilter.PackagePaths.Add(*LevelExternalActorsPath)
172           Объявляет — TArray<FAssetData> ActorList;
173           Вызывает AssetRegistry.GetAssets(ActorsFilter, ActorList)
175           Перебор — for (const FAssetData& ActorAsset : ActorList)
177             Объявляет — FAssetDataTagMapSharedView::FFindTagResult ActorTestName = ActorAsset.TagsAndValues.FindTag(bEditorOnlyTests ? TEXT("TestNameEditor") : TEXT("TestName"));
179             Если (ActorTestName.IsSet())
181               Вызывает MapTests.Add(ActorTestName.GetValue())
186       Если (!MapTests.IsEmpty())
188         Перебор — for (const FString& MapTest : MapTests)
190           Объявляет — FString Remainder;
191           Объявляет — FString BeautifulTestName;
192           Объявляет — FString RealTestName;
193           Объявляет — FString TestTags;
195           Если (MapTest.Split(TEXT("|"), &BeautifulTestName, &Remainder))
197             Если (!Remainder.Split(TEXT("|"), &RealTestName, &TestTags))
200               Записывает в RealTestName значение Remainder
203             Объявляет — FString FullBeautifiedName(PartialSuiteName + TEXT(".") + *BeautifulTestName);
204             Объявляет — FString TestCommand(MapAssetPath + TEXT(";") + MapPackageName + TEXT(";") + *RealTestName);
205             Вызывает OutTestInfo.Add(FFunctionalTestInfo(FullBeautifiedName, TestCommand, TestTags))
206             Вызывает OutTestMapAssets.AddUnique(MapAssetPath)
210       Иначе
210         Если (!bEditorOnlyTests && MapAsset.AssetName.ToString().StartsWith(TEXT("FTEST_")))
213           Объявляет — FString FullBeautifiedName(MapAsset.AssetName.ToString());
214           Объявляет — FString TestCommand(MapAssetPath + TEXT(";") + MapPackageName);
215           Вызывает OutTestInfo.Add(FFunctionalTestInfo(FullBeautifiedName, TestCommand, ""))
216           Вызывает OutTestMapAssets.AddUnique(MapAssetPath)
```

<a id="sym-946973"></a>

## FFunctionalTestingModule::SetManager

Source/Developer/FunctionalTesting/Private/FunctionalTestingModule.cpp, строка 223 · function

```
void FFunctionalTestingModule::SetManager(class UFunctionalTestingManager * NewManager)
```

Выполняет присваивание TestManager из NewManager. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 223–226

```
225 Записывает в TestManager значение NewManager
```

<a id="sym-946974"></a>

## FFunctionalTestingModule::GetCurrentManager

Source/Developer/FunctionalTesting/Private/FunctionalTestingModule.cpp, строка 228 · function

```
UFunctionalTestingManager * FFunctionalTestingModule::GetCurrentManager()
```

Возвращает результат TestManager.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 228–231

```
230 Возвращает TestManager.Get()
```

<a id="sym-946975"></a>

## FFunctionalTestingModule::IsRunning

Source/Developer/FunctionalTesting/Private/FunctionalTestingModule.cpp, строка 233 · function

```
bool FFunctionalTestingModule::IsRunning() const
```

AST · строки 233–236

```
235 Возвращает TestManager.IsValid() && TestManager->IsRunning()
```

<a id="sym-946976"></a>

## FFunctionalTestingModule::IsFinished

Source/Developer/FunctionalTesting/Private/FunctionalTestingModule.cpp, строка 238 · function

```
bool FFunctionalTestingModule::IsFinished() const
```

AST · строки 238–241

```
240 Возвращает (!TestManager.IsValid() || TestManager->IsFinished())
```

<a id="sym-946977"></a>

## FFunctionalTestingModule::MarkPendingActivation

Source/Developer/FunctionalTesting/Private/FunctionalTestingModule.cpp, строка 243 · function

```
void FFunctionalTestingModule::MarkPendingActivation()
```

Выполняет присваивание bPendingActivation из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 243–246

```
245 Записывает в bPendingActivation значение true
```

<a id="sym-946978"></a>

## FFunctionalTestingModule::IsActivationPending

Source/Developer/FunctionalTesting/Private/FunctionalTestingModule.cpp, строка 248 · function

```
bool FFunctionalTestingModule::IsActivationPending() const
```

AST · строки 248–251

```
250 Возвращает bPendingActivation
```

<a id="sym-946979"></a>

## FFunctionalTestingModule::SetLooping

Source/Developer/FunctionalTesting/Private/FunctionalTestingModule.cpp, строка 253 · function

```
void FFunctionalTestingModule::SetLooping(const bool bLoop)
```

AST · строки 253–259

```
255 Если (TestManager.IsValid())
257   Вызывает TestManager->SetLooped(bLoop)
```

<a id="sym-946980"></a>

## FFunctionalTestingModule::GetTestWorld

Source/Developer/FunctionalTesting/Private/FunctionalTestingModule.cpp, строка 261 · function

```
UWorld * FFunctionalTestingModule::GetTestWorld()
```

AST · строки 261–283

```
263 Ветка препроцессора — #if WITH_EDITOR
264   Объявляет — const TIndirectArray<FWorldContext>& WorldContexts = GEngine->GetWorldContexts();
265   Перебор — for (const FWorldContext& Context : WorldContexts)
267     Если (Context.World() != nullptr)
269       Если (Context.WorldType == EWorldType::PIE /*&& Context.PIEInstance == 0*/)
271         Возвращает Context.World()
274       Если (Context.WorldType == EWorldType::Game)
276         Возвращает Context.World()
282 Возвращает GWorld
```

<a id="sym-946981"></a>

## FFunctionalTestingModule::RunAllTestsOnMap

Source/Developer/FunctionalTesting/Private/FunctionalTestingModule.cpp, строка 285 · function

```
void FFunctionalTestingModule::RunAllTestsOnMap(bool bClearLog,bool bRunLooped)
```

AST · строки 285–295

```
287 Если (UWorld* TestWorld = GetTestWorld())
289   Записывает в bPendingActivation значение false
290   Если (UFunctionalTestingManager::RunAllFunctionalTests(TestWorld, bClearLog, bRunLooped) == false)
292     Вызывает UE_LOGF(LogFunctionalTest, Error, "No functional testing script on map.")
```

<a id="sym-946982"></a>

## FFunctionalTestingModule::RunTestOnMap

Source/Developer/FunctionalTesting/Private/FunctionalTestingModule.cpp, строка 297 · function

```
void FFunctionalTestingModule::RunTestOnMap(const FString & TestName,bool bClearLog,bool bRunLooped)
```

AST · строки 297–307

```
299 Если (UWorld* TestWorld = GetTestWorld())
301   Записывает в bPendingActivation значение false
302   Если (UFunctionalTestingManager::RunAllFunctionalTests(TestWorld, bClearLog, bRunLooped, TestName) == false)
304     Вызывает UE_LOGF(LogFunctionalTest, Error, "No functional testing script on map.")
```

<a id="sym-946983"></a>

## FuncTestExec

Source/Developer/FunctionalTesting/Private/FunctionalTestingModule.cpp, строка 314 · function

```
bool FuncTestExec(UWorld * InWorld,const TCHAR * Command,FOutputDevice & Ar)
```

AST · строки 314–333

```
316 Если (FParse::Command(&Command, TEXT("ftest")))
318   Если (FParse::Command(&Command, TEXT("start")))
320     Объявляет — const bool bLooped = FParse::Command(&Command, TEXT("loop"));
324     Объявляет — IFunctionalTestingModule& Module = IFunctionalTestingModule::Get();
325     Если (!Module.IsRunning() && !Module.IsActivationPending())
327       Вызывает Module.RunAllTestsOnMap(/*bClearLog=*/true, bLooped)
330   Возвращает true
332 Возвращает false
```

<a id="sym-946984"></a>

## FuncTestExecRegistration

Source/Developer/FunctionalTesting/Private/FunctionalTestingModule.cpp, строка 335 · prototype

```
FStaticSelfRegisteringExec FuncTestExecRegistration(FuncTestExec)
```

Реализация для этой записи пока не установлена.

<a id="sym-946985"></a>

## IMPLEMENT_MODULE

Source/Developer/FunctionalTesting/Private/FunctionalTestingModule.cpp, строка 338 · prototype

```
IMPLEMENT_MODULE(FFunctionalTestingModule,FunctionalTesting)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-946986"></a>

## AFunctionalUIScreenshotTest::AFunctionalUIScreenshotTest

Source/Developer/FunctionalTesting/Private/FunctionalUIScreenshotTest.cpp, строка 24 · function

```
AFunctionalUIScreenshotTest::AFunctionalUIScreenshotTest(const FObjectInitializer & ObjectInitializer)
```

AST · строки 24–29

```
25 Инициализирует — : AScreenshotFunctionalTestBase(ObjectInitializer)
27 Записывает в WidgetLocation значение EWidgetTestAppearLocation::Viewport
28 Записывает в bHideDebugCanvas значение true
```

<a id="sym-946987"></a>

## GetBackbufferInfo

Source/Developer/FunctionalTesting/Private/FunctionalUIScreenshotTest.cpp, строка 38 · function

```
void GetBackbufferInfo(const FViewport * InViewport,EPixelFormat * OutPixelFormat,bool * OutIsSRGB)
```

AST · строки 38–49

```
40 Вызывает ENQUEUE_RENDER_COMMAND(GetBackbufferFormatCmd)( [InViewport, OutPixelFormat, OutIsSRGB](FRHICommandListImmediate& RHICmdList) { FTextureRHIRef BackbufferTexture = InViewport->GetRenderTargetTexture(); check(BackbufferTexture.IsValid()); *OutPixelFormat = BackbufferTexture->GetFormat(); *OutIsSRGB = (BackbufferTexture->GetFlags() & TexCreate_SRGB) == TexCreate_SRGB; })
48 Вызывает FlushRenderingCommands()
```

<a id="sym-946988"></a>

## GetBackbufferInfo::__anonce4dc7a40102

Source/Developer/FunctionalTesting/Private/FunctionalUIScreenshotTest.cpp, строка 42 · function

```
GetBackbufferInfo::__anonce4dc7a40102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 42–47

```
41 Захват лямбды — [InViewport, OutPixelFormat, OutIsSRGB]
43 Объявляет — FTextureRHIRef BackbufferTexture = InViewport->GetRenderTargetTexture();
44 Вызывает check(BackbufferTexture.IsValid())
45 Записывает в *OutPixelFormat значение BackbufferTexture->GetFormat()
46 Записывает в *OutIsSRGB значение (BackbufferTexture->GetFlags() & TexCreate_SRGB) == TexCreate_SRGB
```

<a id="sym-946989"></a>

## AFunctionalUIScreenshotTest::PrepareTest

Source/Developer/FunctionalTesting/Private/FunctionalUIScreenshotTest.cpp, строка 51 · function

```
void AFunctionalUIScreenshotTest::PrepareTest()
```

AST · строки 51–117

```
54 Вызывает Super::PrepareTest()
57 Если (bHideDebugCanvas)
59   Если (IConsoleVariable* CVarDebugCanvasVisible = IConsoleManager::Get().FindConsoleVariable(TEXT("Slate.GameLayer.DebugCanvasVisible")))
61     Записывает в PreviousDebugCanvasVisible значение CVarDebugCanvasVisible->GetBool()
62     Вызывает CVarDebugCanvasVisible->Set(false)
66 Объявляет — TSharedPtr<SViewport> GameViewportWidget = GEngine->GameViewport->GetGameViewportWidget();
67 Вызывает check(GameViewportWidget.IsValid())
70 Если (!GameViewportWidget->ShouldRenderDirectly())
74   Объявляет — const FSceneViewport* GameViewport = GEngine->GameViewport->GetGameViewport();
75   Объявляет — FIntPoint ScreenshotSize = GameViewport->GetSizeXY();
76   Объявляет — EPixelFormat PixelFormat = PF_A2B10G10R10;
77   Объявляет — bool bIsSRGB = false;
78   Вызывает GetBackbufferInfo(GameViewport, &PixelFormat, &bIsSRGB)
80   Если (!ScreenshotRT)
82     Записывает в ScreenshotRT значение NewObject<UTextureRenderTarget2D>(this)
84   Записывает в ScreenshotRT->ClearColor значение FLinearColor::Transparent
85   Вызывает ScreenshotRT->InitCustomFormat(ScreenshotSize.X, ScreenshotSize.Y, PixelFormat, !bIsSRGB)
89 Объявляет — APlayerController* PlayerController = UGameplayStatics::GetPlayerController(GetWorld(), 0);
90 Записывает в SpawnedWidget значение CreateWidget<UUserWidget>(PlayerController, WidgetClass)
92 Если (SpawnedWidget)
94   Если (WidgetLocation == EWidgetTestAppearLocation::Viewport)
96     Вызывает SpawnedWidget->AddToViewport()
98   Иначе
102     Вызывает SpawnedWidget->AddToPlayerScreen()
105   Вызывает SpawnedWidget->SetVisibility(ESlateVisibility::HitTestInvisible)
107 Записывает в NumTickPassed значение 0
108 Если (IConsoleVariable* CVarFixedDeltaTime = IConsoleManager::Get().FindConsoleVariable(TEXT("Slate.UseFixedDeltaTime")))
110   Записывает в bWasPreviouslyUsingFixedDeltaTime значение CVarFixedDeltaTime->GetBool()
111   Записывает в PreviousFixedDeltaTime значение FSlateApplication::GetFixedDeltaTime()
112   Вызывает FSlateApplication::SetFixedDeltaTime(TestFixedDeltaTime)
113   Вызывает CVarFixedDeltaTime->SetWithCurrentPriority(true)
116 Вызывает UAutomationBlueprintFunctionLibrary::FinishLoadingBeforeScreenshot()
```

<a id="sym-946990"></a>

## AFunctionalUIScreenshotTest::OnScreenshotTakenAndCompared

Source/Developer/FunctionalTesting/Private/FunctionalUIScreenshotTest.cpp, строка 119 · function

```
void AFunctionalUIScreenshotTest::OnScreenshotTakenAndCompared()
```

AST · строки 119–138

```
121 Если (SpawnedWidget)
123   Вызывает SpawnedWidget->RemoveFromParent()
127 Вызывает Super::OnScreenshotTakenAndCompared()
130 Если (PreviousDebugCanvasVisible.IsSet())
132   Если (IConsoleVariable* CVarDebugCanvasVisible = IConsoleManager::Get().FindConsoleVariable(TEXT("Slate.GameLayer.DebugCanvasVisible")))
134     Вызывает CVarDebugCanvasVisible->Set(PreviousDebugCanvasVisible.GetValue())
135     Вызывает PreviousDebugCanvasVisible.Reset()
```

<a id="sym-946991"></a>

## AFunctionalUIScreenshotTest::EndPlay

Source/Developer/FunctionalTesting/Private/FunctionalUIScreenshotTest.cpp, строка 140 · function

```
void AFunctionalUIScreenshotTest::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

AST · строки 140–160

```
142 Вызывает Super::EndPlay(EndPlayReason)
145 Если (PreviousDebugCanvasVisible.IsSet())
147   Если (IConsoleVariable* CVarDebugCanvasVisible = IConsoleManager::Get().FindConsoleVariable(TEXT("Slate.GameLayer.DebugCanvasVisible")))
149     Вызывает CVarDebugCanvasVisible->Set(PreviousDebugCanvasVisible.GetValue())
150     Вызывает PreviousDebugCanvasVisible.Reset()
154 Если (IConsoleVariable* CVarFixedDeltaTime = IConsoleManager::Get().FindConsoleVariable(TEXT("Slate.UseFixedDeltaTime")))
156   Вызывает CVarFixedDeltaTime->SetWithCurrentPriority(bWasPreviouslyUsingFixedDeltaTime)
157   Вызывает FSlateApplication::SetFixedDeltaTime(PreviousFixedDeltaTime)
159 Записывает в NumTickPassed значение 0
```

<a id="sym-946992"></a>

## AFunctionalUIScreenshotTest::IsReady_Implementation

Source/Developer/FunctionalTesting/Private/FunctionalUIScreenshotTest.cpp, строка 162 · function

```
bool AFunctionalUIScreenshotTest::IsReady_Implementation()
```

AST · строки 162–169

```
164 Если (NumTickPassed * FSlateApplication::GetFixedDeltaTime() >= ScreenshotOptions.Delay)
166   Возвращает NumTickPassed > ScreenshotOptions.FrameDelay
168 Возвращает false
```

<a id="sym-946993"></a>

## AFunctionalUIScreenshotTest::Tick

Source/Developer/FunctionalTesting/Private/FunctionalUIScreenshotTest.cpp, строка 171 · function

```
void AFunctionalUIScreenshotTest::Tick(float DeltaSeconds)
```

AST · строки 171–189

```
173 Обновляет NumTickPassed операцией += с 1
175 Если (Future.IsValid() && Future.IsReady())
177   Объявляет — const FScreenshotData& Data = Future.Get();
178   Вызывает GEngine->GameViewport->OnScreenshotCaptured().Broadcast(Data.Size.X, Data.Size.Y, Data.ColorData)
179   Записывает в Future значение {}
181   Если (Handle.IsValid())
183     Вызывает FSlateApplication::Get().GetRenderer()->OnBackBufferReadyToPresent().Remove(Handle)
184     Записывает в Handle значение {}
188 Вызывает Super::Tick(DeltaSeconds)
```

<a id="sym-946994"></a>

## AFunctionalUIScreenshotTest::ReadBackBufferData

Source/Developer/FunctionalTesting/Private/FunctionalUIScreenshotTest.cpp, строка 191 · function

```
void AFunctionalUIScreenshotTest::ReadBackBufferData(TPromise<FScreenshotData> & Promise,FRHITexture * Texture)
```

AST · строки 191–209

```
193 Объявляет — FScreenshotData Data;
194 Записывает в Data.Size значение Texture->GetSizeXY()
196 Вызывает FRHICommandListImmediate::Get().ReadSurfaceData( Texture, FIntRect(FIntPoint(0, 0), Data.Size), Data.ColorData, FReadSurfaceDataFlags())
203 Цикл — for (int32 Idx = 0; Idx < Data.ColorData.Num(); ++Idx)
205   Записывает в Data.ColorData[Idx].A значение 0xff
208 Вызывает Promise.SetValue(Data)
```

<a id="sym-946995"></a>

## AFunctionalUIScreenshotTest::RequestScreenshot

Source/Developer/FunctionalTesting/Private/FunctionalUIScreenshotTest.cpp, строка 211 · function

```
void AFunctionalUIScreenshotTest::RequestScreenshot()
```

AST · строки 211–266

```
214 Вызывает Super::RequestScreenshot()
216 Объявляет — UGameViewportClient* GameViewportClient = GEngine->GameViewport;
217 Объявляет — TSharedPtr<SViewport> ViewportWidget = GameViewportClient->GetGameViewportWidget();
219 Если (ViewportWidget.IsValid())
221   Объявляет — TPromise<FScreenshotData> Promise;
222   Записывает в Future значение Promise.GetFuture()
224   Если (ViewportWidget->ShouldRenderDirectly())
227     Вызывает FlushRenderingCommands()
231     Записывает в Handle значение FSlateApplication::Get().GetRenderer()->OnBackBufferReadyToPresent().AddLambda( [ Viewport = ViewportWidget->GetViewportInterface().Pin(), Promise = MakeShared<TPromise<FScreenshotData>>(MoveTemp(Promise)).ToSharedPtr() ](SWindow& Window, ISlateViewportProvider& ViewportProvider) mutable { if (!Promise || Window.GetViewport() != Viewport) { return; } ReadBackBufferData(*Promise, ViewportProvider.GetBackBufferResource()); // Release the promise to make sure this lambda only runs once. Promise = nullptr; })
248   Иначе
250     Объявляет — FIntPoint ScreenshotSize = GameViewportClient->GetGameViewport()->GetSizeXY();
254     Объявляет — FWidgetRenderer* WidgetRenderer = new FWidgetRenderer(true, false);
255     Вызывает WidgetRenderer->DrawWidget(ScreenshotRT, ViewportWidget.ToSharedRef(), ViewportWidget->GetCachedGeometry().Scale, ScreenshotSize, 0.f)
257     Вызывает ENQUEUE_RENDER_COMMAND(ReadScreenshotRTCmd)( [Promise = MoveTemp(Promise), Texture = ScreenshotRT](FRHICommandListImmediate& RHICmdList) mutable { ReadBackBufferData(Promise, static_cast<FTextureRenderTarget2DResource*>(Texture->GetRenderTargetResource())->GetTextureRHI()); })
263     Вызывает BeginCleanup(WidgetRenderer)
```

<a id="sym-946996"></a>

## AFunctionalUIScreenshotTest::RequestScreenshot::__anonce4dc7a40202

Source/Developer/FunctionalTesting/Private/FunctionalUIScreenshotTest.cpp, строка 236 · function

```
AFunctionalUIScreenshotTest::RequestScreenshot::__anonce4dc7a40202(SWindow& Window, ISlateViewportProvider& ViewportProvider)
```

Лямбда AST · строки 236–246

```
232 Захват лямбды — [ Viewport = ViewportWidget->GetViewportInterface().Pin(), Promise = MakeShared<TPromise<FScreenshotData>>(MoveTemp(Promise)).ToSharedPtr() ]
237 Если (!Promise || Window.GetViewport() != Viewport)
239   Завершает вызов без значения
242 Вызывает ReadBackBufferData(*Promise, ViewportProvider.GetBackBufferResource())
245 Записывает в Promise значение nullptr
```

<a id="sym-946997"></a>

## AFunctionalUIScreenshotTest::RequestScreenshot::__anonce4dc7a40302

Source/Developer/FunctionalTesting/Private/FunctionalUIScreenshotTest.cpp, строка 259 · function

```
AFunctionalUIScreenshotTest::RequestScreenshot::__anonce4dc7a40302(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 259–261

```
258 Захват лямбды — [Promise = MoveTemp(Promise), Texture = ScreenshotRT]
260 Вызывает ReadBackBufferData(Promise, static_cast<FTextureRenderTarget2DResource*>(Texture->GetRenderTargetResource())->GetTextureRHI())
```

<a id="sym-946998"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Developer/FunctionalTesting/Private/GroundTruthData.cpp, строка 20 · function

```
DEFINE_LOG_CATEGORY_STATIC(GroundTruthLog,Log,Log)
```

Границы Ctags · строки 20–25

```
24 Пустое тело функции.
```

<a id="sym-946999"></a>

## UGroundTruthData::CanModify

Source/Developer/FunctionalTesting/Private/GroundTruthData.cpp, строка 27 · function

```
bool UGroundTruthData::CanModify() const
```

Результат определяет оператор == для левого операнда ObjectData и правого операнда nullptr.

AST · строки 27–30

```
29 Возвращает ObjectData == nullptr
```

<a id="sym-947000"></a>

## UGroundTruthData::LoadObject

Source/Developer/FunctionalTesting/Private/GroundTruthData.cpp, строка 32 · function

```
UObject * UGroundTruthData::LoadObject()
```

AST · строки 32–37

```
34 Вызывает UE_LOGF(GroundTruthLog, Log, "Loaded Ground Truth, '%ls'.", *GetPathName())
36 Возвращает ObjectData
```

