# Записи 1103001–1104000

[По модулям](README.md) · [Предыдущий том](symbols-1103.md) · [Следующий том](symbols-1105.md)

<a id="sym-1103001"></a>

## FSourceControlWindowsModule::CanShowConflictResolutionTab

Source/Editor/SourceControlWindows/Private/SourceControlWindowsModule.cpp, строка 46 · prototype

```
bool FSourceControlWindowsModule::CanShowConflictResolutionTab() const
```

[Разбор связанной реализации](symbols-1104.md#sym-1103020)

<a id="sym-1103002"></a>

## FSourceControlWindowsModule::ShowBranchExplorerTab

Source/Editor/SourceControlWindows/Private/SourceControlWindowsModule.cpp, строка 48 · prototype

```
void FSourceControlWindowsModule::ShowBranchExplorerTab()
```

[Разбор связанной реализации](symbols-1104.md#sym-1103021)

<a id="sym-1103003"></a>

## FSourceControlWindowsModule::CanShowBranchExplorerTab

Source/Editor/SourceControlWindows/Private/SourceControlWindowsModule.cpp, строка 49 · prototype

```
bool FSourceControlWindowsModule::CanShowBranchExplorerTab() const
```

[Разбор связанной реализации](symbols-1104.md#sym-1103022)

<a id="sym-1103004"></a>

## FSourceControlWindowsModule::IsVisibleBranchExplorerTab

Source/Editor/SourceControlWindows/Private/SourceControlWindowsModule.cpp, строка 50 · prototype

```
bool FSourceControlWindowsModule::IsVisibleBranchExplorerTab() const
```

[Разбор связанной реализации](symbols-1104.md#sym-1103023)

<a id="sym-1103005"></a>

## FSourceControlWindowsModule::SelectFiles

Source/Editor/SourceControlWindows/Private/SourceControlWindowsModule.cpp, строка 52 · prototype

```
void FSourceControlWindowsModule::SelectFiles(const TArray<FString> & Filenames)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103024)

<a id="sym-1103006"></a>

## FSourceControlWindowsModule::DECLARE_DERIVED_EVENT

Source/Editor/SourceControlWindows/Private/SourceControlWindowsModule.cpp, строка 54 · prototype

```
FSourceControlWindowsModule::DECLARE_DERIVED_EVENT(FSourceControlWindowsModule,ISourceControlWindowsModule::FChangelistFileDoubleClickedEvent,FChangelistFileDoubleClickedEvent)
```

[Одноимённые определения макроса](macros.md#macro-266)

<a id="sym-1103007"></a>

## FSourceControlWindowsModule::OnChangelistFileDoubleClicked

Source/Editor/SourceControlWindows/Private/SourceControlWindowsModule.cpp, строка 55 · function

```
FChangelistFileDoubleClickedEvent & FSourceControlWindowsModule::OnChangelistFileDoubleClicked()
```

Границы Ctags · строки 55–55

```
55 Возвращает ChangelistFileDoubleClickedEvent
```

<a id="sym-1103008"></a>

## FSourceControlWindowsModule::CreateChangelistsTab

Source/Editor/SourceControlWindows/Private/SourceControlWindowsModule.cpp, строка 58 · prototype

```
TSharedRef<SDockTab> FSourceControlWindowsModule::CreateChangelistsTab(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103013)

<a id="sym-1103009"></a>

## FSourceControlWindowsModule::CreateChangelistsUI

Source/Editor/SourceControlWindows/Private/SourceControlWindowsModule.cpp, строка 59 · prototype

```
TSharedPtr<SWidget> FSourceControlWindowsModule::CreateChangelistsUI()
```

[Разбор связанной реализации](symbols-1104.md#sym-1103014)

<a id="sym-1103010"></a>

## IMPLEMENT_MODULE

Source/Editor/SourceControlWindows/Private/SourceControlWindowsModule.cpp, строка 68 · prototype

```
IMPLEMENT_MODULE(FSourceControlWindowsModule,SourceControlWindows)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1103011"></a>

## FSourceControlWindowsModule::StartupModule

Source/Editor/SourceControlWindows/Private/SourceControlWindowsModule.cpp, строка 72 · function

```
void FSourceControlWindowsModule::StartupModule()
```

AST · строки 72–93

```
74 Вызывает ISourceControlWindowsModule::StartupModule()
77 Объявляет — const FSlateIcon SourceControlIcon(FAppStyle::GetAppStyleSetName(), "SourceControl.ChangelistsTab");
80 Вызывает FGlobalTabmanager::Get()->RegisterNomadTabSpawner(SourceControlChangelistsTabName, FOnSpawnTab::CreateRaw(this, &FSourceControlWindowsModule::CreateChangelistsTab)) .SetDisplayName(LOCTEXT("ChangelistsTabTitle", "View Changes")) .SetTooltipText(LOCTEXT("ChangelistsTabTooltip", "Opens a dialog displaying current changes.")) .SetIcon(SourceControlIcon) .SetMenuType(ETabSpawnerMenuType::Hidden)
86 Ветка препроцессора — #if WITH_RELOAD
88   Если (IsReloadActive() && FSlateApplication::IsInitialized())
90     Вызывает ShowChangelistsTab()
```

<a id="sym-1103012"></a>

## FSourceControlWindowsModule::ShutdownModule

Source/Editor/SourceControlWindows/Private/SourceControlWindowsModule.cpp, строка 95 · function

```
void FSourceControlWindowsModule::ShutdownModule()
```

AST · строки 95–106

```
97 Если (FSlateApplication::IsInitialized())
99   Вызывает FGlobalTabmanager::Get()->UnregisterNomadTabSpawner(SourceControlChangelistsTabName)
101   Если (ChangelistsTab.IsValid())
103     Вызывает ChangelistsTab.Pin()->RequestCloseTab()
```

<a id="sym-1103013"></a>

## FSourceControlWindowsModule::CreateChangelistsTab

Source/Editor/SourceControlWindows/Private/SourceControlWindowsModule.cpp, строка 108 · function

```
TSharedRef<SDockTab> FSourceControlWindowsModule::CreateChangelistsTab(const FSpawnTabArgs & Args)
```

AST · строки 108–115

```
110 Возвращает SAssignNew(ChangelistsTab, SDockTab) .TabRole(ETabRole::NomadTab) [ CreateChangelistsUI().ToSharedRef() ]
```

<a id="sym-1103014"></a>

## FSourceControlWindowsModule::CreateChangelistsUI

Source/Editor/SourceControlWindows/Private/SourceControlWindowsModule.cpp, строка 117 · function

```
TSharedPtr<SWidget> FSourceControlWindowsModule::CreateChangelistsUI()
```

AST · строки 117–127

```
119 Объявляет — TSharedPtr<SWidget> ReturnWidget;
120 Если (IsInGameThread())
122   Объявляет — TSharedPtr<SSourceControlChangelistsWidget> SharedPtr = SNew(SSourceControlChangelistsWidget);
123   Записывает в ReturnWidget значение SharedPtr
124   Записывает в ChangelistsWidget значение SharedPtr
126 Возвращает ReturnWidget
```

<a id="sym-1103015"></a>

## FSourceControlWindowsModule::ShowChangelistsTab

Source/Editor/SourceControlWindows/Private/SourceControlWindowsModule.cpp, строка 129 · function

```
void FSourceControlWindowsModule::ShowChangelistsTab()
```

AST · строки 129–132

```
131 Вызывает FGlobalTabmanager::Get()->TryInvokeTab(FTabId(SourceControlChangelistsTabName))
```

<a id="sym-1103016"></a>

## FSourceControlWindowsModule::CanShowChangelistsTab

Source/Editor/SourceControlWindows/Private/SourceControlWindowsModule.cpp, строка 134 · function

```
bool FSourceControlWindowsModule::CanShowChangelistsTab() const
```

AST · строки 134–139

```
136 Объявляет — ISourceControlModule& SourceControlModule = ISourceControlModule::Get();
138 Возвращает (SourceControlModule.IsEnabled() && SourceControlModule.GetProvider().IsAvailable() && SourceControlModule.GetProvider().UsesChangelists()) || (FUncontrolledChangelistsModule::Get().IsEnabled() && ISourceControlModule::Get().GetProvider().UsesUncontrolledChangelists())
```

<a id="sym-1103017"></a>

## FSourceControlWindowsModule::ShowSnapshotHistoryTab

Source/Editor/SourceControlWindows/Private/SourceControlWindowsModule.cpp, строка 141 · function

```
void FSourceControlWindowsModule::ShowSnapshotHistoryTab()
```

AST · строки 141–147

```
143 Если (IConsoleObject* CObj = IConsoleManager::Get().FindConsoleObject(TEXT("UnrealRevisionControl.FocusSnapshotHistory")))
145   Вызывает CObj->AsCommand()->Execute(/*Args=*/TArray<FString>(), /*InWorld=*/nullptr, *GLog)
```

<a id="sym-1103018"></a>

## FSourceControlWindowsModule::CanShowSnapshotHistoryTab

Source/Editor/SourceControlWindows/Private/SourceControlWindowsModule.cpp, строка 149 · function

```
bool FSourceControlWindowsModule::CanShowSnapshotHistoryTab() const
```

AST · строки 149–154

```
151 Объявляет — ISourceControlModule& SourceControlModule = ISourceControlModule::Get();
153 Возвращает (SourceControlModule.IsEnabled() && SourceControlModule.GetProvider().IsAvailable() && SourceControlModule.GetProvider().GetName() == SourceControlProviders::GetUrcProviderName())
```

<a id="sym-1103019"></a>

## FSourceControlWindowsModule::ShowConflictResolutionTab

Source/Editor/SourceControlWindows/Private/SourceControlWindowsModule.cpp, строка 156 · function

```
void FSourceControlWindowsModule::ShowConflictResolutionTab()
```

AST · строки 156–162

```
158 Если (IConsoleObject* CObj = IConsoleManager::Get().FindConsoleObject(TEXT("UnrealRevisionControl.FocusConflictResolution")))
160   Вызывает CObj->AsCommand()->Execute(/*Args=*/TArray<FString>(), /*InWorld=*/nullptr, *GLog)
```

<a id="sym-1103020"></a>

## FSourceControlWindowsModule::CanShowConflictResolutionTab

Source/Editor/SourceControlWindows/Private/SourceControlWindowsModule.cpp, строка 164 · function

```
bool FSourceControlWindowsModule::CanShowConflictResolutionTab() const
```

AST · строки 164–169

```
166 Объявляет — ISourceControlModule& SourceControlModule = ISourceControlModule::Get();
168 Возвращает (SourceControlModule.IsEnabled() && SourceControlModule.GetProvider().IsAvailable() && SourceControlModule.GetProvider().GetName() == SourceControlProviders::GetUrcProviderName())
```

<a id="sym-1103021"></a>

## FSourceControlWindowsModule::ShowBranchExplorerTab

Source/Editor/SourceControlWindows/Private/SourceControlWindowsModule.cpp, строка 171 · function

```
void FSourceControlWindowsModule::ShowBranchExplorerTab()
```

AST · строки 171–177

```
173 Если (IConsoleObject* CObj = IConsoleManager::Get().FindConsoleObject(TEXT("UnrealRevisionControl.FocusBranchExplorer")))
175   Вызывает CObj->AsCommand()->Execute(/*Args=*/TArray<FString>(), /*InWorld=*/nullptr, *GLog)
```

<a id="sym-1103022"></a>

## FSourceControlWindowsModule::CanShowBranchExplorerTab

Source/Editor/SourceControlWindows/Private/SourceControlWindowsModule.cpp, строка 179 · function

```
bool FSourceControlWindowsModule::CanShowBranchExplorerTab() const
```

AST · строки 179–184

```
181 Объявляет — ISourceControlModule& SourceControlModule = ISourceControlModule::Get();
183 Возвращает (SourceControlModule.IsEnabled() && SourceControlModule.GetProvider().IsAvailable() && SourceControlModule.GetProvider().GetName() == SourceControlProviders::GetUrcProviderName())
```

<a id="sym-1103023"></a>

## FSourceControlWindowsModule::IsVisibleBranchExplorerTab

Source/Editor/SourceControlWindows/Private/SourceControlWindowsModule.cpp, строка 186 · function

```
bool FSourceControlWindowsModule::IsVisibleBranchExplorerTab() const
```

AST · строки 186–196

```
188 Если (IConsoleManager::Get().FindConsoleObject(TEXT("UnrealRevisionControl.FocusBranchExplorer")) == nullptr)
190   Возвращает false
193 Объявляет — ISourceControlModule& SourceControlModule = ISourceControlModule::Get();
195 Возвращает (SourceControlModule.IsEnabled() && SourceControlModule.GetProvider().IsAvailable() && SourceControlModule.GetProvider().GetName() == SourceControlProviders::GetUrcProviderName())
```

<a id="sym-1103024"></a>

## FSourceControlWindowsModule::SelectFiles

Source/Editor/SourceControlWindows/Private/SourceControlWindowsModule.cpp, строка 198 · function

```
void FSourceControlWindowsModule::SelectFiles(const TArray<FString> & Filenames)
```

AST · строки 198–208

```
200 Если (Filenames.Num() > 0 && CanShowChangelistsTab())
202   Вызывает ShowChangelistsTab()
203   Если (TSharedPtr<SSourceControlChangelistsWidget> ChangelistsWidgetPtr = ChangelistsWidget.Pin())
205     Вызывает ChangelistsWidgetPtr->SetSelectedFiles(Filenames)
```

<a id="sym-1103025"></a>

## DECLARE_DELEGATE_RetVal_TwoParams

Source/Editor/SourceControlWindows/Public/ISourceControlWindowsModule.h, строка 34 · prototype

```
DECLARE_DELEGATE_RetVal_TwoParams(FSubmitOverrideReply,FCanSubmitOverrideDelegate,const SSubmitOverrideParameters &,FText *)
```

Явное объявление · строки 34–34

```
Объявляет одноадресный делегат. Аргументы объявления — (FSubmitOverrideReply,FCanSubmitOverrideDelegate,const SSubmitOverrideParameters &,FText *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-1103026"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/SourceControlWindows/Public/ISourceControlWindowsModule.h, строка 35 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(FSubmitOverrideReply,FSubmitOverrideDelegate,const SSubmitOverrideParameters &)
```

Явное объявление · строки 35–35

```
Объявляет одноадресный делегат. Аргументы объявления — (FSubmitOverrideReply,FSubmitOverrideDelegate,const SSubmitOverrideParameters &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1103027"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/SourceControlWindows/Public/ISourceControlWindowsModule.h, строка 36 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(FText,FSubmitTitleOverrideDelegate,const FSubmitTitleOverrideParameters &)
```

Явное объявление · строки 36–36

```
Объявляет одноадресный делегат. Аргументы объявления — (FText,FSubmitTitleOverrideDelegate,const FSubmitTitleOverrideParameters &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1103028"></a>

## ISourceControlWindowsModule::Get

Source/Editor/SourceControlWindows/Public/ISourceControlWindowsModule.h, строка 44 · function

```
ISourceControlWindowsModule & ISourceControlWindowsModule::Get()
```

Границы Ctags · строки 44–47

```
46 Возвращает FModuleManager::LoadModuleChecked<ISourceControlWindowsModule>("SourceControlWindows")
```

<a id="sym-1103029"></a>

## ISourceControlWindowsModule::TryGet

Source/Editor/SourceControlWindows/Public/ISourceControlWindowsModule.h, строка 49 · function

```
ISourceControlWindowsModule * ISourceControlWindowsModule::TryGet()
```

AST · строки 49–52

```
51 Возвращает FModuleManager::GetModulePtr<ISourceControlWindowsModule>("SourceControlWindows")
```

<a id="sym-1103030"></a>

## ISourceControlWindowsModule::ShowChangelistsTab

Source/Editor/SourceControlWindows/Public/ISourceControlWindowsModule.h, строка 54 · prototype

```
void ISourceControlWindowsModule::ShowChangelistsTab()
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1103031"></a>

## ISourceControlWindowsModule::CanShowChangelistsTab

Source/Editor/SourceControlWindows/Public/ISourceControlWindowsModule.h, строка 55 · prototype

```
bool ISourceControlWindowsModule::CanShowChangelistsTab() const
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1103032"></a>

## ISourceControlWindowsModule::ShowSnapshotHistoryTab

Source/Editor/SourceControlWindows/Public/ISourceControlWindowsModule.h, строка 57 · prototype

```
void ISourceControlWindowsModule::ShowSnapshotHistoryTab()
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1103033"></a>

## ISourceControlWindowsModule::CanShowSnapshotHistoryTab

Source/Editor/SourceControlWindows/Public/ISourceControlWindowsModule.h, строка 58 · prototype

```
bool ISourceControlWindowsModule::CanShowSnapshotHistoryTab() const
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1103034"></a>

## ISourceControlWindowsModule::ShowConflictResolutionTab

Source/Editor/SourceControlWindows/Public/ISourceControlWindowsModule.h, строка 60 · prototype

```
void ISourceControlWindowsModule::ShowConflictResolutionTab()
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1103035"></a>

## ISourceControlWindowsModule::CanShowConflictResolutionTab

Source/Editor/SourceControlWindows/Public/ISourceControlWindowsModule.h, строка 61 · prototype

```
bool ISourceControlWindowsModule::CanShowConflictResolutionTab() const
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1103036"></a>

## ISourceControlWindowsModule::ShowBranchExplorerTab

Source/Editor/SourceControlWindows/Public/ISourceControlWindowsModule.h, строка 63 · prototype

```
void ISourceControlWindowsModule::ShowBranchExplorerTab()
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1103037"></a>

## ISourceControlWindowsModule::CanShowBranchExplorerTab

Source/Editor/SourceControlWindows/Public/ISourceControlWindowsModule.h, строка 64 · prototype

```
bool ISourceControlWindowsModule::CanShowBranchExplorerTab() const
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1103038"></a>

## ISourceControlWindowsModule::IsVisibleBranchExplorerTab

Source/Editor/SourceControlWindows/Public/ISourceControlWindowsModule.h, строка 65 · prototype

```
bool ISourceControlWindowsModule::IsVisibleBranchExplorerTab() const
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1103039"></a>

## ISourceControlWindowsModule::SelectFiles

Source/Editor/SourceControlWindows/Public/ISourceControlWindowsModule.h, строка 67 · prototype

```
void ISourceControlWindowsModule::SelectFiles(const TArray<FString> & Filenames)
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1103040"></a>

## ISourceControlWindowsModule::DECLARE_EVENT_OneParam

Source/Editor/SourceControlWindows/Public/ISourceControlWindowsModule.h, строка 69 · prototype

```
ISourceControlWindowsModule::DECLARE_EVENT_OneParam(ISourceControlWindowsModule,FChangelistFileDoubleClickedEvent,const FString &)
```

Явное объявление · строки 69–69

```
Объявляет событие. Аргументы объявления — (ISourceControlWindowsModule,FChangelistFileDoubleClickedEvent,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1103041"></a>

## ISourceControlWindowsModule::OnChangelistFileDoubleClicked

Source/Editor/SourceControlWindows/Public/ISourceControlWindowsModule.h, строка 70 · prototype

```
FChangelistFileDoubleClickedEvent & ISourceControlWindowsModule::OnChangelistFileDoubleClicked()
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1103042"></a>

## USourceControlMenuContext::USourceControlMenuContext

Source/Editor/SourceControlWindows/Public/SourceControlMenuContext.h, строка 20 · function

```
USourceControlMenuContext::USourceControlMenuContext(const FObjectInitializer & ObjectInitializer)
```

AST · строки 20–24

```
21 Инициализирует — : Super(ObjectInitializer)
22 Пустое тело функции.
```

<a id="sym-1103043"></a>

## USourceControlHistoryWidgetContext::GetSelectedItems

Source/Editor/SourceControlWindows/Public/SourceControlWindows.h, строка 32 · function

```
TArray<SelectedItem> & USourceControlHistoryWidgetContext::GetSelectedItems()
```

Границы Ctags · строки 32–35

```
34 Возвращает SelectedItems
```

<a id="sym-1103044"></a>

## USourceControlSubmitWidgetContext::GetSelectedItems

Source/Editor/SourceControlWindows/Public/SourceControlWindows.h, строка 55 · function

```
TArray<SelectedItem> & USourceControlSubmitWidgetContext::GetSelectedItems()
```

Границы Ctags · строки 55–58

```
57 Возвращает SelectedItems
```

<a id="sym-1103045"></a>

## FCheckinResultInfo::FCheckinResultInfo

Source/Editor/SourceControlWindows/Public/SourceControlWindows.h, строка 68 · prototype

```
UE_API FCheckinResultInfo::FCheckinResultInfo()
```

[Разбор связанной реализации](symbols-1103.md#sym-1102976)

Комментарий исходника

```
Default Constructor
```

<a id="sym-1103046"></a>

## DECLARE_DELEGATE_OneParam

Source/Editor/SourceControlWindows/Public/SourceControlWindows.h, строка 87 · prototype

```
DECLARE_DELEGATE_OneParam(FSourceControlWindowsOnCheckInComplete,const FCheckinResultInfo &)
```

Явное объявление · строки 87–87

```
Объявляет одноадресный делегат. Аргументы объявления — (FSourceControlWindowsOnCheckInComplete,const FCheckinResultInfo &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1103047"></a>

## FSourceControlWindows::ChoosePackagesToCheckIn

Source/Editor/SourceControlWindows/Public/SourceControlWindows.h, строка 98 · prototype

```
UE_API bool FSourceControlWindows::ChoosePackagesToCheckIn(const FSourceControlWindowsOnCheckInComplete & OnCompleteDelegate=FSourceControlWindowsOnCheckInComplete ())
```

[Разбор связанной реализации](symbols-1103.md#sym-1102980)

Комментарий исходника

```
Opens a user dialog to choose packages to submit.

@param	OnCompleteDelegate	Delegate to call when this user-based operation is complete. Also see FCheckinResultInfo.
@return	true - if command successfully in progress and OnCompleteDelegate will be called when complete, false - if immediately unable to comply (such as source control not enabled)
```

<a id="sym-1103048"></a>

## FSourceControlWindows::CanChoosePackagesToCheckIn

Source/Editor/SourceControlWindows/Public/SourceControlWindows.h, строка 101 · prototype

```
UE_API bool FSourceControlWindows::CanChoosePackagesToCheckIn()
```

[Разбор связанной реализации](symbols-1103.md#sym-1102981)

Комментарий исходника

```
Determines whether we can choose packages to check in (we can't if an operation is already in progress)
```

<a id="sym-1103049"></a>

## FSourceControlWindows::ShouldChoosePackagesToCheckBeVisible

Source/Editor/SourceControlWindows/Public/SourceControlWindows.h, строка 105 · function

```
bool FSourceControlWindows::ShouldChoosePackagesToCheckBeVisible()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 105–105

```
105 Возвращает false
```

<a id="sym-1103050"></a>

## FSourceControlWindows::SyncLatest

Source/Editor/SourceControlWindows/Public/SourceControlWindows.h, строка 112 · prototype

```
UE_API bool FSourceControlWindows::SyncLatest()
```

[Разбор связанной реализации](symbols-1103.md#sym-1102982)

Комментарий исходника

```
Saves all unsaved levels and assets and then - conditionally - performs an FSync operation to get latest and reloads the world

@return	true - if command completed successfully.
```

<a id="sym-1103051"></a>

## FSourceControlWindows::SyncRevision

Source/Editor/SourceControlWindows/Public/SourceControlWindows.h, строка 119 · prototype

```
UE_API bool FSourceControlWindows::SyncRevision(const FString & InRevision)
```

[Разбор связанной реализации](symbols-1103.md#sym-1102983)

Комментарий исходника

```
Saves all unsaved levels and assets and then - conditionally - performs an FSync operation to get the specified revision, and reloads the world

@return	true - if command completed successfully.
```

<a id="sym-1103052"></a>

## FSourceControlWindows::CanSyncLatest

Source/Editor/SourceControlWindows/Public/SourceControlWindows.h, строка 122 · prototype

```
UE_API bool FSourceControlWindows::CanSyncLatest()
```

[Разбор связанной реализации](symbols-1103.md#sym-1102984)

Комментарий исходника

```
Determines whether we can sync to latest
```

<a id="sym-1103053"></a>

## FSourceControlWindows::PromptForCheckin

Source/Editor/SourceControlWindows/Public/SourceControlWindows.h, строка 135 · prototype

```
UE_API bool FSourceControlWindows::PromptForCheckin(FCheckinResultInfo & OutResultInfo,const TArray<FString> & InPackageNames,const TArray<FString> & InPendingDeletePaths=TArray<FString> (),const TArray<FString> & InConfigFiles=TArray<FString> (),bool bUseSourceControlStateCache=false)
```

[Разбор связанной реализации](symbols-1103.md#sym-1102985)

Комментарий исходника

```
Display check in dialog for the specified packages and get additional result information

@param	OutResultInfo					Optional FCheckinResultInfo to store information about checked in files and whether the check in was successful
@param	InPackageNames					Names of packages to check in
@param	InPendingDeletePaths			Directories to check for files marked 'pending delete'
@param	InConfigFiles					Config filenames to check in
@param	bUseSourceControlStateCache		Whether to use the cached source control status, or force the status to be updated

@return	true - if completed successfully in progress and OnCompleteDelegate will be called when complete, false - if immediately unable to comply (such as source control not enabled)
```

<a id="sym-1103054"></a>

## FSourceControlWindows::PromptForCheckin

Source/Editor/SourceControlWindows/Public/SourceControlWindows.h, строка 147 · prototype

```
UE_API bool FSourceControlWindows::PromptForCheckin(bool bUseSourceControlStateCache,const TArray<FString> & InPackageNames,const TArray<FString> & InPendingDeletePaths=TArray<FString> (),const TArray<FString> & InConfigFiles=TArray<FString> ())
```

[Разбор связанной реализации](symbols-1103.md#sym-1102989)

Комментарий исходника

```
Display check in dialog for the specified packages

@param	bUseSourceControlStateCache		Whether to use the cached source control status, or force the status to be updated
@param	InPackageNames					Names of packages to check in
@param	InPendingDeletePaths			Directories to check for files marked 'pending delete'
@param	InConfigFiles					Config filenames to check in

@return	true - if completed successfully in progress and OnCompleteDelegate will be called when complete, false - if immediately unable to comply (such as source control not enabled)
```

<a id="sym-1103055"></a>

## FSourceControlWindows::PromptForCheckedOut

Source/Editor/SourceControlWindows/Public/SourceControlWindows.h, строка 169 · prototype

```
UE_API bool FSourceControlWindows::PromptForCheckedOut(bool bUseSourceControlStateCache,const TArray<FString> & InFileNames,const FCheckedOutSetupInfo & InSetupInfo)
```

[Разбор связанной реализации](symbols-1103.md#sym-1102990)

<a id="sym-1103056"></a>

## FSourceControlWindows::DisplayRevisionHistory

Source/Editor/SourceControlWindows/Public/SourceControlWindows.h, строка 176 · prototype

```
UE_API void FSourceControlWindows::DisplayRevisionHistory(const TArray<FString> & InPackagesNames)
```

[Разбор связанной реализации](symbols-1103.md#sym-1102861)

Комментарий исходника

```
Display file revision history for the provided packages

@param	InPackageNames	Names of packages to display file revision history for
```

<a id="sym-1103057"></a>

## FSourceControlWindows::PromptForRevert

Source/Editor/SourceControlWindows/Public/SourceControlWindows.h, строка 186 · prototype

```
UE_API bool FSourceControlWindows::PromptForRevert(const TArray<FString> & InPackageNames,bool bInReloadWorld=false)
```

[Разбор связанной реализации](symbols-1103.md#sym-1102889)

Комментарий исходника

```
Prompt the user with a revert files dialog, allowing them to specify which packages, if any, should be reverted.

@param	InPackageNames	Names of the packages to consider for reverting
@param	bInReloadWorld	Reload the world as part of the revert operation

@return	true if the files were reverted; false if the user canceled out of the dialog
```

<a id="sym-1103058"></a>

## FSourceControlWindows::RevertAllChangesAndReloadWorld

Source/Editor/SourceControlWindows/Public/SourceControlWindows.h, строка 191 · prototype

```
UE_API bool FSourceControlWindows::RevertAllChangesAndReloadWorld()
```

[Разбор связанной реализации](symbols-1103.md#sym-1102890)

Комментарий исходника

```
Revert all locally modified files, and reload the world
```

<a id="sym-1103059"></a>

## FSourceControlWindows::DiffAgainstWorkspace

Source/Editor/SourceControlWindows/Public/SourceControlWindows.h, строка 200 · prototype

```
UE_API bool FSourceControlWindows::DiffAgainstWorkspace(const FString & InFileName)
```

[Разбор связанной реализации](symbols-1103.md#sym-1102862)

Комментарий исходника

```
Displays file diff against workspace version

@param InFileName Name of the file to diff

@return true if the diff could be performed
```

<a id="sym-1103060"></a>

## FSourceControlWindows::DiffAgainstShelvedFile

Source/Editor/SourceControlWindows/Public/SourceControlWindows.h, строка 209 · prototype

```
UE_API bool FSourceControlWindows::DiffAgainstShelvedFile(const FSourceControlStateRef & InFileState)
```

[Разбор связанной реализации](symbols-1103.md#sym-1102863)

Комментарий исходника

```
Displays file diff against shelved file

@param InFileState SCC file state of the file to diff

@return true if the diff could be performed
```

<a id="sym-1103061"></a>

## FSourceControlWindows::ChoosePackagesToCheckInCallback

Source/Editor/SourceControlWindows/Public/SourceControlWindows.h, строка 213 · prototype

```
UE_API void FSourceControlWindows::ChoosePackagesToCheckInCallback(const FSourceControlOperationRef & InOperation,ECommandResult::Type InResult,FSourceControlWindowsOnCheckInComplete OnCompleteDelegate)
```

[Разбор связанной реализации](symbols-1103.md#sym-1102993)

Комментарий исходника

```
Callback for ChoosePackagesToCheckIn(), continues to bring up UI once source control operations are complete
```

<a id="sym-1103062"></a>

## FSourceControlWindows::ChoosePackagesToCheckInCompleted

Source/Editor/SourceControlWindows/Public/SourceControlWindows.h, строка 216 · prototype

```
UE_API void FSourceControlWindows::ChoosePackagesToCheckInCompleted(const TArray<UPackage * > & LoadedPackages,const TArray<FString> & PackageNames,const TArray<FString> & ConfigFiles,FCheckinResultInfo & OutResultInfo)
```

[Разбор связанной реализации](symbols-1103.md#sym-1102991)

Комментарий исходника

```
Called when the user selection process has completed and we have packages to check in.
```

<a id="sym-1103063"></a>

## FSourceControlWindows::ChoosePackagesToCheckInCancelled

Source/Editor/SourceControlWindows/Public/SourceControlWindows.h, строка 219 · prototype

```
UE_API void FSourceControlWindows::ChoosePackagesToCheckInCancelled(FSourceControlOperationRef InOperation)
```

[Разбор связанной реализации](symbols-1103.md#sym-1102992)

Комментарий исходника

```
Delegate called when the user has decided to cancel the check in process
```

<a id="sym-1103064"></a>

## GetOpenVDBValueNumComponents

Source/Editor/SparseVolumeTexture/Private/OpenVDBGridAdapter.h, строка 14 · function

```
uint32 GetOpenVDBValueNumComponents()
```

AST · строки 14–17

```
16 Возвращает (uint32)ValueType::size
```

<a id="sym-1103065"></a>

## GetOpenVDBValueNumComponents

Source/Editor/SparseVolumeTexture/Private/OpenVDBGridAdapter.h, строка 20 · function

```
uint32 GetOpenVDBValueNumComponents()
```

AST · строки 20–23

```
22 Возвращает 1
```

<a id="sym-1103066"></a>

## GetOpenVDBValueNumComponents

Source/Editor/SparseVolumeTexture/Private/OpenVDBGridAdapter.h, строка 26 · function

```
uint32 GetOpenVDBValueNumComponents()
```

AST · строки 26–29

```
28 Возвращает 1
```

<a id="sym-1103067"></a>

## GetOpenVDBValueNumComponents

Source/Editor/SparseVolumeTexture/Private/OpenVDBGridAdapter.h, строка 32 · function

```
uint32 GetOpenVDBValueNumComponents()
```

AST · строки 32–35

```
34 Возвращает 1
```

<a id="sym-1103068"></a>

## GetOpenVDBValueComponent

Source/Editor/SparseVolumeTexture/Private/OpenVDBGridAdapter.h, строка 38 · function

```
float GetOpenVDBValueComponent(const ValueType & Value,uint32 ComponentIndex)
```

AST · строки 38–41

```
40 Возвращает (float)Value[FMath::Min(ComponentIndex, (uint32)ValueType::size)]
```

<a id="sym-1103069"></a>

## GetOpenVDBValueComponent

Source/Editor/SparseVolumeTexture/Private/OpenVDBGridAdapter.h, строка 44 · function

```
float GetOpenVDBValueComponent(const FOpenVDBHalf & Value,uint32 ComponentIndex)
```

AST · строки 44–47

```
46 Возвращает (float)Value
```

<a id="sym-1103070"></a>

## GetOpenVDBValueComponent

Source/Editor/SparseVolumeTexture/Private/OpenVDBGridAdapter.h, строка 50 · function

```
float GetOpenVDBValueComponent(const float & Value,uint32 ComponentIndex)
```

AST · строки 50–53

```
52 Возвращает Value
```

<a id="sym-1103071"></a>

## GetOpenVDBValueComponent

Source/Editor/SparseVolumeTexture/Private/OpenVDBGridAdapter.h, строка 56 · function

```
float GetOpenVDBValueComponent(const double & Value,uint32 ComponentIndex)
```

AST · строки 56–59

```
58 Возвращает (float)Value
```

<a id="sym-1103072"></a>

## GetOpenVDBMaxComponent

Source/Editor/SparseVolumeTexture/Private/OpenVDBGridAdapter.h, строка 62 · function

```
ValueType GetOpenVDBMaxComponent(const ValueType & ValueA,const ValueType & ValueB)
```

Возвращает результат openvdb::math::maxComponent с аргументами ValueA, ValueB. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–65

```
64 Возвращает openvdb::math::maxComponent(ValueA, ValueB)
```

<a id="sym-1103073"></a>

## GetOpenVDBMaxComponent

Source/Editor/SparseVolumeTexture/Private/OpenVDBGridAdapter.h, строка 68 · function

```
FOpenVDBHalf GetOpenVDBMaxComponent(const FOpenVDBHalf & ValueA,const FOpenVDBHalf & ValueB)
```

AST · строки 68–71

```
70 Возвращает FOpenVDBHalf(FMath::Max((float)ValueA, (float)ValueB))
```

<a id="sym-1103074"></a>

## GetOpenVDBMaxComponent

Source/Editor/SparseVolumeTexture/Private/OpenVDBGridAdapter.h, строка 74 · function

```
float GetOpenVDBMaxComponent(const float & ValueA,const float & ValueB)
```

Возвращает результат FMath::Max с аргументами ValueA, ValueB. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–77

```
76 Возвращает FMath::Max(ValueA, ValueB)
```

<a id="sym-1103075"></a>

## GetOpenVDBMaxComponent

Source/Editor/SparseVolumeTexture/Private/OpenVDBGridAdapter.h, строка 80 · function

```
double GetOpenVDBMaxComponent(const double & ValueA,const double & ValueB)
```

Возвращает результат FMath::Max с аргументами ValueA, ValueB. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–83

```
82 Возвращает FMath::Max(ValueA, ValueB)
```

<a id="sym-1103076"></a>

## GetOpenVDBMinComponent

Source/Editor/SparseVolumeTexture/Private/OpenVDBGridAdapter.h, строка 86 · function

```
ValueType GetOpenVDBMinComponent(const ValueType & ValueA,const ValueType & ValueB)
```

Возвращает результат openvdb::math::minComponent с аргументами ValueA, ValueB. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–89

```
88 Возвращает openvdb::math::minComponent(ValueA, ValueB)
```

<a id="sym-1103077"></a>

## GetOpenVDBMinComponent

Source/Editor/SparseVolumeTexture/Private/OpenVDBGridAdapter.h, строка 92 · function

```
FOpenVDBHalf GetOpenVDBMinComponent(const FOpenVDBHalf & ValueA,const FOpenVDBHalf & ValueB)
```

AST · строки 92–95

```
94 Возвращает FOpenVDBHalf(FMath::Min((float)ValueA, (float)ValueB))
```

<a id="sym-1103078"></a>

## GetOpenVDBMinComponent

Source/Editor/SparseVolumeTexture/Private/OpenVDBGridAdapter.h, строка 98 · function

```
float GetOpenVDBMinComponent(const float & ValueA,const float & ValueB)
```

Возвращает результат FMath::Min с аргументами ValueA, ValueB. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–101

```
100 Возвращает FMath::Min(ValueA, ValueB)
```

<a id="sym-1103079"></a>

## GetOpenVDBMinComponent

Source/Editor/SparseVolumeTexture/Private/OpenVDBGridAdapter.h, строка 104 · function

```
double GetOpenVDBMinComponent(const double & ValueA,const double & ValueB)
```

Возвращает результат FMath::Min с аргументами ValueA, ValueB. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 104–107

```
106 Возвращает FMath::Min(ValueA, ValueB)
```

<a id="sym-1103080"></a>

## IOpenVDBGridAdapterBase::IteratePhysical

Source/Editor/SparseVolumeTexture/Private/OpenVDBGridAdapter.h, строка 113 · prototype

```
void IOpenVDBGridAdapterBase::IteratePhysical(TFunctionRef<void (const FIntVector3 & Coord,uint32 NumComponents,float * VoxelValues)> OnVisit) const
```

Явное объявление · строки 113–113

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1103081"></a>

## IOpenVDBGridAdapterBase::Sample

Source/Editor/SparseVolumeTexture/Private/OpenVDBGridAdapter.h, строка 114 · prototype

```
float IOpenVDBGridAdapterBase::Sample(const FIntVector3 & VoxelCoord,uint32 ComponentIndex) const
```

Явное объявление · строки 114–114

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1103082"></a>

## IOpenVDBGridAdapterBase::GetMinMaxValue

Source/Editor/SparseVolumeTexture/Private/OpenVDBGridAdapter.h, строка 115 · prototype

```
void IOpenVDBGridAdapterBase::GetMinMaxValue(uint32 ComponentIndex,float * OutMinVal,float * OutMaxVal) const
```

Явное объявление · строки 115–115

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1103083"></a>

## IOpenVDBGridAdapterBase::GetBackgroundValue

Source/Editor/SparseVolumeTexture/Private/OpenVDBGridAdapter.h, строка 116 · prototype

```
float IOpenVDBGridAdapterBase::GetBackgroundValue(uint32 ComponentIndex) const
```

Явное объявление · строки 116–116

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1103084"></a>

## IOpenVDBGridAdapterBase::~IOpenVDBGridAdapterBase

Source/Editor/SparseVolumeTexture/Private/OpenVDBGridAdapter.h, строка 117 · prototype

```
IOpenVDBGridAdapterBase::~IOpenVDBGridAdapterBase()
```

Явное объявление · строки 117–117

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1103085"></a>

## TOpenVDBGridAdapter::TOpenVDBGridAdapter

Source/Editor/SparseVolumeTexture/Private/OpenVDBGridAdapter.h, строка 125 · function

```
TOpenVDBGridAdapter::TOpenVDBGridAdapter(openvdb::SharedPtr<GridType> Grid)
```

AST · строки 125–128

```
126 Инициализирует — : Grid(Grid), Accessor(Grid->getConstAccessor())
127 Пустое тело функции.
```

<a id="sym-1103086"></a>

## TOpenVDBGridAdapter::IteratePhysical

Source/Editor/SparseVolumeTexture/Private/OpenVDBGridAdapter.h, строка 130 · function

```
void TOpenVDBGridAdapter::IteratePhysical(TFunctionRef<void (const FIntVector3 & Coord,uint32 NumComponents,float * VoxelValues)> OnVisit) const
```

AST · строки 130–176

```
132 Объявляет — constexpr uint32 NumComponents = GetOpenVDBValueNumComponents<ValueType>();
133 Операция — static_assert(NumComponents <= 4);
136 Цикл — for (auto ValueIt = Grid->cbeginValueOn(); ValueIt; ++ValueIt)
138   Объявляет — const ValueType VoxelValue = ValueIt.getValue();
139   Объявляет — const openvdb::Coord CoordVDB = ValueIt.getCoord();
141   Объявляет — float VoxelValueComponents[4]{};
142   Цикл — for (uint32 ComponentIdx = 0; ComponentIdx < NumComponents; ++ComponentIdx)
144     Записывает в VoxelValueComponents[ComponentIdx] значение GetOpenVDBValueComponent(VoxelValue, ComponentIdx)
146   Объявляет — const FIntVector3 Coord(CoordVDB[0], CoordVDB[1], CoordVDB[2]);
148   Если (ValueIt.isVoxelValue())
151     Вызывает OnVisit(Coord, NumComponents, VoxelValueComponents)
153   Иначе
156     Объявляет — openvdb::CoordBBox TileAABB;
157     Вызывает ValueIt.getBoundingBox(TileAABB)
158     Вызывает check(TileAABB.min().x() == Coord.X && TileAABB.min().y() == Coord.Y && TileAABB.min().z() == Coord.Z)
159     Объявляет — const openvdb::Coord AABBDimVDB = TileAABB.dim();
160     Объявляет — const FIntVector3 AABBDim = FIntVector3(AABBDimVDB.x(), AABBDimVDB.y(), AABBDimVDB.z());
163     Цикл — for (int32 Z = 0; Z < AABBDim.Z; ++Z)
165       Цикл — for (int32 Y = 0; Y < AABBDim.Y; ++Y)
167         Цикл — for (int32 X = 0; X < AABBDim.X; ++X)
169           Объявляет — const FIntVector3 TileLocalCoord(Coord.X + X, Coord.Y + Y, Coord.Z + Z);
170           Вызывает OnVisit(TileLocalCoord, NumComponents, VoxelValueComponents)
```

<a id="sym-1103087"></a>

## TOpenVDBGridAdapter::Sample

Source/Editor/SparseVolumeTexture/Private/OpenVDBGridAdapter.h, строка 178 · function

```
float TOpenVDBGridAdapter::Sample(const FIntVector3 & VoxelCoord,uint32 ComponentIndex) const
```

AST · строки 178–182

```
180 Объявляет — ValueType VoxelValue = Accessor.getValue(openvdb::Coord(VoxelCoord.X, VoxelCoord.Y, VoxelCoord.Z));
181 Возвращает GetOpenVDBValueComponent(VoxelValue, ComponentIndex)
```

<a id="sym-1103088"></a>

## TOpenVDBGridAdapter::GetMinMaxValue

Source/Editor/SparseVolumeTexture/Private/OpenVDBGridAdapter.h, строка 184 · function

```
void TOpenVDBGridAdapter::GetMinMaxValue(uint32 ComponentIndex,float * OutMinVal,float * OutMaxVal) const
```

AST · строки 184–203

```
186 Записывает в *OutMinVal значение FLT_MAX
187 Записывает в *OutMaxVal значение -FLT_MAX
188 Если (auto Iter = Grid->tree().cbeginValueOn())
190   Объявляет — ValueType MinVal = *Iter;
191   Объявляет — ValueType MaxVal = MinVal;
193   Цикл — for (++Iter; Iter; ++Iter)
195     Объявляет — ValueType Value = *Iter;
196     Записывает в MinVal значение GetOpenVDBMinComponent(MinVal, Value)
197     Записывает в MaxVal значение GetOpenVDBMaxComponent(MaxVal, Value)
200   Записывает в *OutMinVal значение GetOpenVDBValueComponent(MinVal, ComponentIndex)
201   Записывает в *OutMaxVal значение GetOpenVDBValueComponent(MaxVal, ComponentIndex)
```

<a id="sym-1103089"></a>

## TOpenVDBGridAdapter::GetBackgroundValue

Source/Editor/SparseVolumeTexture/Private/OpenVDBGridAdapter.h, строка 205 · function

```
float TOpenVDBGridAdapter::GetBackgroundValue(uint32 ComponentIndex) const
```

AST · строки 205–208

```
207 Возвращает GetOpenVDBValueComponent(Grid->background(), ComponentIndex)
```

<a id="sym-1103090"></a>

## CreateOpenVDBGridAdapterInternal

Source/Editor/SparseVolumeTexture/Private/OpenVDBGridAdapter.h, строка 217 · function

```
TSharedPtr<IOpenVDBGridAdapterBase> CreateOpenVDBGridAdapterInternal(openvdb::GridBase::Ptr Grid)
```

AST · строки 217–220

```
219 Возвращает MakeShared<TOpenVDBGridAdapter<GridType>>(TOpenVDBGridAdapter<GridType>(openvdb::gridPtrCast<GridType>(Grid)))
```

<a id="sym-1103091"></a>

## CreateOpenVDBGridAdapter

Source/Editor/SparseVolumeTexture/Private/OpenVDBGridAdapter.h, строка 223 · function

```
TSharedPtr<IOpenVDBGridAdapterBase> CreateOpenVDBGridAdapter(openvdb::GridBase::Ptr Grid)
```

AST · строки 223–274

```
225 Если (Grid->isType<FOpenVDBHalf1Grid>())
227   Возвращает CreateOpenVDBGridAdapterInternal<FOpenVDBHalf1Grid>(Grid)
229 Иначе
229   Если (Grid->isType<FOpenVDBHalf2Grid>())
231     Возвращает CreateOpenVDBGridAdapterInternal<FOpenVDBHalf2Grid>(Grid)
233   Иначе
233     Если (Grid->isType<FOpenVDBHalf3Grid>())
235       Возвращает CreateOpenVDBGridAdapterInternal<FOpenVDBHalf3Grid>(Grid)
237     Иначе
237       Если (Grid->isType<FOpenVDBHalf4Grid>())
239         Возвращает CreateOpenVDBGridAdapterInternal<FOpenVDBHalf4Grid>(Grid)
241       Иначе
241         Если (Grid->isType<FOpenVDBFloat1Grid>())
243           Возвращает CreateOpenVDBGridAdapterInternal<FOpenVDBFloat1Grid>(Grid)
245         Иначе
245           Если (Grid->isType<FOpenVDBFloat2Grid>())
247             Возвращает CreateOpenVDBGridAdapterInternal<FOpenVDBFloat2Grid>(Grid)
249           Иначе
249             Если (Grid->isType<FOpenVDBFloat3Grid>())
251               Возвращает CreateOpenVDBGridAdapterInternal<FOpenVDBFloat3Grid>(Grid)
253             Иначе
253               Если (Grid->isType<FOpenVDBFloat4Grid>())
255                 Возвращает CreateOpenVDBGridAdapterInternal<FOpenVDBFloat4Grid>(Grid)
257               Иначе
257                 Если (Grid->isType<FOpenVDBDouble1Grid>())
259                   Возвращает CreateOpenVDBGridAdapterInternal<FOpenVDBDouble1Grid>(Grid)
261                 Иначе
261                   Если (Grid->isType<FOpenVDBDouble2Grid>())
263                     Возвращает CreateOpenVDBGridAdapterInternal<FOpenVDBDouble2Grid>(Grid)
265                   Иначе
265                     Если (Grid->isType<FOpenVDBDouble3Grid>())
267                       Возвращает CreateOpenVDBGridAdapterInternal<FOpenVDBDouble3Grid>(Grid)
269                     Иначе
269                       Если (Grid->isType<FOpenVDBDouble4Grid>())
271                         Возвращает CreateOpenVDBGridAdapterInternal<FOpenVDBDouble4Grid>(Grid)
273 Возвращает nullptr
```

<a id="sym-1103092"></a>

## GetGridComboBoxItemText

Source/Editor/SparseVolumeTexture/Private/OpenVDBImportWindow.cpp, строка 26 · function

```
FText GetGridComboBoxItemText(TSharedPtr<FOpenVDBGridComponentInfo> InItem)
```

AST · строки 26–29

```
28 Возвращает InItem ? FText::FromString(InItem->DisplayString) : LOCTEXT("NoneGrid", "<None>")
```

<a id="sym-1103093"></a>

## GetFormatComboBoxItemText

Source/Editor/SparseVolumeTexture/Private/OpenVDBImportWindow.cpp, строка 31 · function

```
FText GetFormatComboBoxItemText(TSharedPtr<ESparseVolumeAttributesFormat> InItem)
```

AST · строки 31–44

```
33 Объявляет — const TCHAR* FormatStr = TEXT("<None>");
34 Если (InItem)
36   Выбор ветви — switch (*InItem)
38     Ветка ESparseVolumeAttributesFormat::Unorm8
38       Записывает в FormatStr значение TEXT("8bit unorm")
38       Выходит из ближайшего цикла или switch — break;
39     Ветка ESparseVolumeAttributesFormat::Float16
39       Записывает в FormatStr значение TEXT("16bit float")
39       Выходит из ближайшего цикла или switch — break;
40     Ветка ESparseVolumeAttributesFormat::Float32
40       Записывает в FormatStr значение TEXT("32bit float")
40       Выходит из ближайшего цикла или switch — break;
43 Возвращает FText::FromString(FormatStr)
```

<a id="sym-1103094"></a>

## SOpenVDBImportWindow::Construct

Source/Editor/SparseVolumeTexture/Private/OpenVDBImportWindow.cpp, строка 46 · function

```
void SOpenVDBImportWindow::Construct(const FArguments & InArgs)
```

AST · строки 46–256

```
48 Записывает в ImportOptions значение InArgs._ImportOptions
49 Записывает в DefaultImportOptions значение InArgs._DefaultImportOptions
50 Записывает в bIsSequence значение InArgs._NumFoundFiles > 1
51 Записывает в OpenVDBGridInfo значение InArgs._OpenVDBGridInfo
52 Записывает в OpenVDBGridComponentInfo значение InArgs._OpenVDBGridComponentInfo
53 Записывает в OpenVDBSupportedTargetFormats значение InArgs._OpenVDBSupportedTargetFormats
54 Записывает в WidgetWindow значение InArgs._WidgetWindow
56 Объявляет — TSharedPtr<SBox> ImportTypeDisplay;
57 Объявляет — TSharedPtr<SHorizontalBox> OpenVDBHeaderButtons;
58 Объявляет — TSharedPtr<SBox> InspectorBox;
59 Операция — this->ChildSlot [ SNew(SBox) .MaxDesiredHeight(InArgs._MaxWindowHeight) .MaxDesiredWidth(InArgs._MaxWindowWidth) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(2) [ SAssignNew(ImportTypeDisplay, SBox) ] + SVerticalBox::Slot() .AutoHeight() .Padding(2) [ SNew(SBorder) .Padding(FMargin(3)) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Text(LOCTEXT("Import_CurrentFileTitle", "Current Asset: ")) ] + SHorizontalBox::Slot() .Padding(5, 0, 0, 0) .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(InArgs._FullPath) .ToolTipText(InArgs._FullPath) ] ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(2) [ SAssignNew(InspectorBox, SBox) .MaxDesiredHeight(650.0f) .WidthOverride(400.0f) ] + SVerticalBox::Slot() .AutoHeight() .Padding(2) [ SNew(SUniformGridPanel) .SlotPadding(2) + SUniformGridPanel::Slot(1, 0) [ SAssignNew(ImportButton, SPrimaryButton) .Text(LOCTEXT("OpenVDBImportWindow_Import", "Import")) .IsEnabled(this, &SOpenVDBImportWindow::CanImport) .OnClicked(this, &SOpenVDBImportWindow::OnImport) ] + SUniformGridPanel::Slot(2, 0) [ SNew(SButton) .HAlign(HAlign_Center) .Text(LOCTEXT("OpenVDBImportWindow_Cancel", "Cancel")) .ToolTipText(LOCTEXT("OpenVDBImportWindow_Cancel_ToolTip", "Cancels importing this OpenVDB file")) .OnClicked(this, &SOpenVDBImportWindow::OnCancel) ] ] ] ]
131 Вызывает InspectorBox->SetContent( SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(2) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Right) .AutoWidth() .Padding(2.0f) [ SNew(STextBlock) .Text(LOCTEXT("ImportAsSequenceCheckBoxLabel", "Import Sequence")) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Right) .AutoWidth() .Padding(2.0f) [ SAssignNew(ImportAsSequenceCheckBox, SCheckBox) .ToolTipText(LOCTEXT("ImportAsSequenceCheckBoxTooltip", "Import multiple sequentially labeled .vdb files as a single animated SparseVirtualTexture sequence.")) .IsChecked(bIsSequence) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Right) .AutoWidth() .Padding(2.0f) [ SNew(STextBlock) .Text(FText::FromString(FString::Format(TEXT("Found {0} File(s)"), { InArgs._NumFoundFiles }))) ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(2) [ SAssignNew(AttributesAConfigurator, SOpenVDBAttributesConfigurator) .AttributesDesc(&ImportOptions->Attributes[0]) .OpenVDBGridComponentInfo(OpenVDBGridComponentInfo) .OpenVDBSupportedTargetFormats(OpenVDBSupportedTargetFormats) .AttributesName(LOCTEXT("OpenVDBImportWindow_AttributesA", "Attributes A")) ] + SVerticalBox::Slot() .AutoHeight() .Padding(2) [ SAssignNew(AttributesBConfigurator, SOpenVDBAttributesConfigurator) .AttributesDesc(&ImportOptions->Attributes[1]) .OpenVDBGridComponentInfo(OpenVDBGridComponentInfo) .OpenVDBSupportedTargetFormats(OpenVDBSupportedTargetFormats) .AttributesName(LOCTEXT("OpenVDBImportWindow_AttributesB", "Attributes B")) ] + SVerticalBox::Slot() .AutoHeight() .Padding(2) [ SNew(STextBlock) .Text(LOCTEXT("OpenVDBImportWindow_FileInfo", "Source File Grid Info")) ] + SVerticalBox::Slot() .AutoHeight() .Padding(2) [ SNew(SBorder) .Padding(FMargin(3)) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SListView<TSharedPtr<FOpenVDBGridInfo>>) .ScrollbarVisibility(EVisibility::Visible) .ListItemsSource(OpenVDBGridInfo) .OnGenerateRow(this, &SOpenVDBImportWindow::GenerateGridInfoItemRow) .HeaderRow ( SNew(SHeaderRow) + SHeaderRow::Column(VDB_GRID_ROW_NAME_GRID_INDEX).DefaultLabel(LOCTEXT("GridIndex", "Index")).FillWidth(0.05f) + SHeaderRow::Column(VDB_GRID_ROW_NAME_GRID_NAME).DefaultLabel(LOCTEXT("GridName", "Name")).FillWidth(0.15f) + SHeaderRow::Column(VDB_GRID_ROW_NAME_GRID_TYPE).DefaultLabel(LOCTEXT("GridType", "Type")).FillWidth(0.1f) + SHeaderRow::Column(VDB_GRID_ROW_NAME_GRID_DIMS).DefaultLabel(LOCTEXT("GridDims", "Dimensions")).FillWidth(0.25f) ) ] ] )
218 Вызывает SetDefaultGridAssignment()
220 Вызывает ImportTypeDisplay->SetContent( SNew(SBorder) .Padding(FMargin(3)) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(this, &SOpenVDBImportWindow::GetImportTypeDisplayText) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ IDocumentation::Get()->CreateAnchor(FString("sparse-volume-textures-in-unreal-engine")) ] + SHorizontalBox::Slot() .HAlign(HAlign_Right) [ SAssignNew(OpenVDBHeaderButtons, SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(2.0f, 0.0f)) [ SNew(SButton) .Text(LOCTEXT("OpenVDBImportWindow_ResetOptions", "Reset to Default")) .OnClicked(this, &SOpenVDBImportWindow::OnResetToDefaultClick) ] ] ] )
255 Вызывает RegisterActiveTimer(0.f, FWidgetActiveTimerDelegate::CreateSP(this, &SOpenVDBImportWindow::SetFocusPostConstruct))
```

<a id="sym-1103095"></a>

## SOpenVDBImportWindow::OnImport

Source/Editor/SparseVolumeTexture/Private/OpenVDBImportWindow.cpp, строка 258 · function

```
FReply SOpenVDBImportWindow::OnImport()
```

AST · строки 258–266

```
260 Записывает в bShouldImport значение true
261 Если (WidgetWindow.IsValid())
263   Вызывает WidgetWindow.Pin()->RequestDestroyWindow()
265 Возвращает FReply::Handled()
```

<a id="sym-1103096"></a>

## SOpenVDBImportWindow::OnCancel

Source/Editor/SparseVolumeTexture/Private/OpenVDBImportWindow.cpp, строка 268 · function

```
FReply SOpenVDBImportWindow::OnCancel()
```

AST · строки 268–276

```
270 Записывает в bShouldImport значение false
271 Если (WidgetWindow.IsValid())
273   Вызывает WidgetWindow.Pin()->RequestDestroyWindow()
275 Возвращает FReply::Handled()
```

<a id="sym-1103097"></a>

## SOpenVDBImportWindow::ShouldImport

Source/Editor/SparseVolumeTexture/Private/OpenVDBImportWindow.cpp, строка 278 · function

```
bool SOpenVDBImportWindow::ShouldImport() const
```

AST · строки 278–281

```
280 Возвращает bShouldImport
```

<a id="sym-1103098"></a>

## SOpenVDBImportWindow::ShouldImportAsSequence

Source/Editor/SparseVolumeTexture/Private/OpenVDBImportWindow.cpp, строка 283 · function

```
bool SOpenVDBImportWindow::ShouldImportAsSequence() const
```

Возвращает результат ImportAsSequenceCheckBox->IsChecked без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 283–286

```
285 Возвращает ImportAsSequenceCheckBox->IsChecked()
```

<a id="sym-1103099"></a>

## SOpenVDBImportWindow::SetFocusPostConstruct

Source/Editor/SparseVolumeTexture/Private/OpenVDBImportWindow.cpp, строка 288 · function

```
EActiveTimerReturnType SOpenVDBImportWindow::SetFocusPostConstruct(double InCurrentTime,float InDeltaTime)
```

AST · строки 288–296

```
290 Если (ImportButton.IsValid())
292   Вызывает FSlateApplication::Get().SetKeyboardFocus(ImportButton, EFocusCause::SetDirectly)
295 Возвращает EActiveTimerReturnType::Stop
```

<a id="sym-1103100"></a>

## SOpenVDBImportWindow::GenerateGridInfoItemRow

Source/Editor/SparseVolumeTexture/Private/OpenVDBImportWindow.cpp, строка 298 · function

```
TSharedRef<ITableRow> SOpenVDBImportWindow::GenerateGridInfoItemRow(TSharedPtr<FOpenVDBGridInfo> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 298–301

```
300 Возвращает SNew(SOpenVDBGridInfoTableRow, OwnerTable).OpenVDBGridInfo(Item)
```

<a id="sym-1103101"></a>

## SOpenVDBImportWindow::CanImport

Source/Editor/SparseVolumeTexture/Private/OpenVDBImportWindow.cpp, строка 303 · function

```
bool SOpenVDBImportWindow::CanImport() const
```

AST · строки 303–316

```
305 Перебор — for (const FOpenVDBSparseVolumeAttributesDesc& AttributesDesc : ImportOptions->Attributes)
307   Перебор — for (const FOpenVDBSparseVolumeComponentMapping& Mapping : AttributesDesc.Mappings)
309     Если (Mapping.SourceGridIndex != INDEX_NONE && Mapping.SourceComponentIndex != INDEX_NONE)
311       Возвращает true
315 Возвращает false
```

<a id="sym-1103102"></a>

## SOpenVDBImportWindow::OnResetToDefaultClick

Source/Editor/SparseVolumeTexture/Private/OpenVDBImportWindow.cpp, строка 318 · function

```
FReply SOpenVDBImportWindow::OnResetToDefaultClick()
```

AST · строки 318–322

```
320 Вызывает SetDefaultGridAssignment()
321 Возвращает FReply::Handled()
```

<a id="sym-1103103"></a>

## SOpenVDBImportWindow::GetImportTypeDisplayText

Source/Editor/SparseVolumeTexture/Private/OpenVDBImportWindow.cpp, строка 324 · function

```
FText SOpenVDBImportWindow::GetImportTypeDisplayText() const
```

AST · строки 324–327

```
326 Возвращает ShouldImportAsSequence() ? LOCTEXT("OpenVDBImportWindow_ImportTypeAnimated", "Import OpenVDB animation") : LOCTEXT("OpenVDBImportWindow_ImportTypeStatic", "Import static OpenVDB")
```

<a id="sym-1103104"></a>

## SOpenVDBImportWindow::SetDefaultGridAssignment

Source/Editor/SparseVolumeTexture/Private/OpenVDBImportWindow.cpp, строка 329 · function

```
void SOpenVDBImportWindow::SetDefaultGridAssignment()
```

AST · строки 329–338

```
331 Вызывает check(OpenVDBGridComponentInfo)
333 Записывает в *ImportOptions значение *DefaultImportOptions
335 Вызывает ImportAsSequenceCheckBox->SetIsChecked(bIsSequence ? ECheckBoxState::Checked : ECheckBoxState::Unchecked)
336 Вызывает AttributesAConfigurator->RefreshUIFromData()
337 Вызывает AttributesBConfigurator->RefreshUIFromData()
```

<a id="sym-1103105"></a>

## SOpenVDBComponentPicker::Construct

Source/Editor/SparseVolumeTexture/Private/OpenVDBImportWindow.cpp, строка 340 · function

```
void SOpenVDBComponentPicker::Construct(const FArguments & InArgs)
```

AST · строки 340–392

```
342 Записывает в AttributesDesc значение InArgs._AttributesDesc
343 Записывает в ComponentIndex значение InArgs._ComponentIndex
344 Записывает в OpenVDBGridComponentInfo значение InArgs._OpenVDBGridComponentInfo
346 Вызывает check(ComponentIndex < 4)
347 Объявляет — const TCHAR* ComponentLabels[] = { TEXT("R"), TEXT("G"), TEXT("B"), TEXT("A") };
349 Операция — this->ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .FillWidth(1.0f) .Padding(2.0f) [ SNew(STextBlock) .Text(FText::FromString(ComponentLabels[ComponentIndex])) ] + SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) .Padding(2.0f) [ SNew(SBox) .WidthOverride(300.0f) [ SAssignNew(GridComboBox, SComboBox<TSharedPtr<FOpenVDBGridComponentInfo>>) .OptionsSource(OpenVDBGridComponentInfo) .OnGenerateWidget_Lambda([](TSharedPtr<FOpenVDBGridComponentInfo> InItem) { return SNew(STextBlock) .Text(GetGridComboBoxItemText(InItem)); }) .OnSelectionChanged_Lambda([this](TSharedPtr<FOpenVDBGridComponentInfo> InItem, ESelectInfo::Type) { AttributesDesc->Mappings[ComponentIndex].SourceGridIndex = InItem ? InItem->Index : INDEX_NONE; AttributesDesc->Mappings[ComponentIndex].SourceComponentIndex = InItem ? InItem->ComponentIndex : INDEX_NONE; }) [ SNew(STextBlock) .Text_Lambda([this]() { return GetGridComboBoxItemText(GridComboBox->GetSelectedItem()); }) ] ] ] ]
```

<a id="sym-1103106"></a>

## SOpenVDBComponentPicker::Construct::__anon4c87bafd0102

Source/Editor/SparseVolumeTexture/Private/OpenVDBImportWindow.cpp, строка 373 · function

```
SOpenVDBComponentPicker::Construct::__anon4c87bafd0102(TSharedPtr<FOpenVDBGridComponentInfo> InItem)
```

Лямбда AST · строки 373–376

```
372 Захват лямбды — []
374 Возвращает SNew(STextBlock) .Text(GetGridComboBoxItemText(InItem))
```

<a id="sym-1103107"></a>

## SOpenVDBComponentPicker::Construct::__anon4c87bafd0202

Source/Editor/SparseVolumeTexture/Private/OpenVDBImportWindow.cpp, строка 378 · function

```
SOpenVDBComponentPicker::Construct::__anon4c87bafd0202(TSharedPtr<FOpenVDBGridComponentInfo> InItem, ESelectInfo::Type)
```

Лямбда AST · строки 378–381

```
377 Захват лямбды — [this]
379 Записывает в AttributesDesc->Mappings[ComponentIndex].SourceGridIndex значение InItem ? InItem->Index : INDEX_NONE
380 Записывает в AttributesDesc->Mappings[ComponentIndex].SourceComponentIndex значение InItem ? InItem->ComponentIndex : INDEX_NONE
```

<a id="sym-1103108"></a>

## SOpenVDBComponentPicker::Construct::__anon4c87bafd0302

Source/Editor/SparseVolumeTexture/Private/OpenVDBImportWindow.cpp, строка 385 · function

```
SOpenVDBComponentPicker::Construct::__anon4c87bafd0302()
```

Лямбда AST · строки 385–387

```
384 Захват лямбды — [this]
386 Возвращает GetGridComboBoxItemText(GridComboBox->GetSelectedItem())
```

<a id="sym-1103109"></a>

## SOpenVDBComponentPicker::RefreshUIFromData

Source/Editor/SparseVolumeTexture/Private/OpenVDBImportWindow.cpp, строка 394 · function

```
void SOpenVDBComponentPicker::RefreshUIFromData()
```

AST · строки 394–404

```
396 Перебор — for (const TSharedPtr<FOpenVDBGridComponentInfo>& Grid : *OpenVDBGridComponentInfo)
398   Если (Grid->Index == AttributesDesc->Mappings[ComponentIndex].SourceGridIndex && Grid->ComponentIndex == AttributesDesc->Mappings[ComponentIndex].SourceComponentIndex)
400     Вызывает GridComboBox->SetSelectedItem(Grid)
401     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1103110"></a>

## SOpenVDBAttributesConfigurator::Construct

Source/Editor/SparseVolumeTexture/Private/OpenVDBImportWindow.cpp, строка 406 · function

```
void SOpenVDBAttributesConfigurator::Construct(const FArguments & InArgs)
```

AST · строки 406–505

```
408 Записывает в AttributesDesc значение InArgs._AttributesDesc
409 Записывает в OpenVDBSupportedTargetFormats значение InArgs._OpenVDBSupportedTargetFormats
411 Цикл — for (uint32 ComponentIndex = 0; ComponentIndex < 4; ++ComponentIndex)
413   Записывает в ComponentPickers[ComponentIndex] значение SNew(SOpenVDBComponentPicker) .AttributesDesc(AttributesDesc) .ComponentIndex(ComponentIndex) .OpenVDBGridComponentInfo(InArgs._OpenVDBGridComponentInfo)
420 Операция — this->ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(2) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .FillWidth(1.0f) .Padding(2.0f) [ SNew(STextBlock) .Text(InArgs._AttributesName) ] + SHorizontalBox::Slot() .FillWidth(0.5f) .VAlign(VAlign_Center) .Padding(2.0f) [ SNew(SBox) .WidthOverride(50.0f) [ SAssignNew(FormatComboBox, SComboBox<TSharedPtr<ESparseVolumeAttributesFormat>>) .OptionsSource(OpenVDBSupportedTargetFormats) .OnGenerateWidget_Lambda([](TSharedPtr<ESparseVolumeAttributesFormat> InItem) { return SNew(STextBlock) .Text(GetFormatComboBoxItemText(InItem)); }) .OnSelectionChanged_Lambda([this](TSharedPtr<ESparseVolumeAttributesFormat> InItem, ESelectInfo::Type) { AttributesDesc->Format = InItem ? *InItem : ESparseVolumeAttributesFormat::Float32; }) [ SNew(STextBlock) .Text_Lambda([this]() { return GetFormatComboBoxItemText(FormatComboBox->GetSelectedItem()); }) ] ] ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(2) [ SNew(SBorder) .Padding(FMargin(3)) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(2) [ ComponentPickers[0]->AsShared() ] + SVerticalBox::Slot() .AutoHeight() .Padding(2) [ ComponentPickers[1]->AsShared() ] + SVerticalBox::Slot() .AutoHeight() .Padding(2) [ ComponentPickers[2]->AsShared() ] + SVerticalBox::Slot() .AutoHeight() .Padding(2) [ ComponentPickers[3]->AsShared() ] ] ] ]
```

<a id="sym-1103111"></a>

## SOpenVDBAttributesConfigurator::Construct::__anon4c87bafd0402

Source/Editor/SparseVolumeTexture/Private/OpenVDBImportWindow.cpp, строка 450 · function

```
SOpenVDBAttributesConfigurator::Construct::__anon4c87bafd0402(TSharedPtr<ESparseVolumeAttributesFormat> InItem)
```

Лямбда AST · строки 450–453

```
449 Захват лямбды — []
451 Возвращает SNew(STextBlock) .Text(GetFormatComboBoxItemText(InItem))
```

<a id="sym-1103112"></a>

## SOpenVDBAttributesConfigurator::Construct::__anon4c87bafd0502

Source/Editor/SparseVolumeTexture/Private/OpenVDBImportWindow.cpp, строка 455 · function

```
SOpenVDBAttributesConfigurator::Construct::__anon4c87bafd0502(TSharedPtr<ESparseVolumeAttributesFormat> InItem, ESelectInfo::Type)
```

Лямбда AST · строки 455–457

```
454 Захват лямбды — [this]
456 Записывает в AttributesDesc->Format значение InItem ? *InItem : ESparseVolumeAttributesFormat::Float32
```

<a id="sym-1103113"></a>

## SOpenVDBAttributesConfigurator::Construct::__anon4c87bafd0602

Source/Editor/SparseVolumeTexture/Private/OpenVDBImportWindow.cpp, строка 461 · function

```
SOpenVDBAttributesConfigurator::Construct::__anon4c87bafd0602()
```

Лямбда AST · строки 461–463

```
460 Захват лямбды — [this]
462 Возвращает GetFormatComboBoxItemText(FormatComboBox->GetSelectedItem())
```

<a id="sym-1103114"></a>

## SOpenVDBAttributesConfigurator::RefreshUIFromData

Source/Editor/SparseVolumeTexture/Private/OpenVDBImportWindow.cpp, строка 507 · function

```
void SOpenVDBAttributesConfigurator::RefreshUIFromData()
```

AST · строки 507–521

```
509 Перебор — for (auto& Format : *OpenVDBSupportedTargetFormats)
511   Если (*Format == AttributesDesc->Format)
513     Вызывает FormatComboBox->SetSelectedItem(Format)
514     Выходит из ближайшего цикла или switch — break;
517 Цикл — for (uint32 i = 0; i < 4; ++i)
519   Вызывает ComponentPickers[i]->RefreshUIFromData()
```

<a id="sym-1103115"></a>

## SOpenVDBGridInfoTableRow::Construct

Source/Editor/SparseVolumeTexture/Private/OpenVDBImportWindow.cpp, строка 523 · function

```
void SOpenVDBGridInfoTableRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & OwnerTableView)
```

AST · строки 523–527

```
525 Записывает в OpenVDBGridInfo значение InArgs._OpenVDBGridInfo
526 Вызывает SMultiColumnTableRow<TSharedPtr<FOpenVDBGridInfo>>::Construct(FSuperRowType::FArguments(), OwnerTableView)
```

<a id="sym-1103116"></a>

## SOpenVDBGridInfoTableRow::GenerateWidgetForColumn

Source/Editor/SparseVolumeTexture/Private/OpenVDBImportWindow.cpp, строка 529 · function

```
TSharedRef<SWidget> SOpenVDBGridInfoTableRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 529–560

```
531 Если (ColumnName == VDB_GRID_ROW_NAME_GRID_INDEX)
533   Возвращает SNew(SBox).Padding(2).VAlign(VAlign_Center) [ SNew(STextBlock).Text(FText::FromString(FString::Format(TEXT("{0}."), { OpenVDBGridInfo->Index }))) ]
538 Иначе
538   Если (ColumnName == VDB_GRID_ROW_NAME_GRID_TYPE)
540     Возвращает SNew(SBox).Padding(2).VAlign(VAlign_Center) [ SNew(STextBlock).Text(FText::FromString(OpenVDBGridTypeToString(OpenVDBGridInfo->Type))) ]
545   Иначе
545     Если (ColumnName == VDB_GRID_ROW_NAME_GRID_NAME)
547       Возвращает SNew(SBox).Padding(2).VAlign(VAlign_Center) [ SNew(STextBlock).Text(FText::FromString(OpenVDBGridInfo->Name)) ]
552     Иначе
552       Если (ColumnName == VDB_GRID_ROW_NAME_GRID_DIMS)
554         Возвращает SNew(SBox).Padding(2).VAlign(VAlign_Center) [ SNew(STextBlock).Text(FText::FromString(OpenVDBGridInfo->VolumeActiveDim.ToString())) ]
559 Возвращает SNullWidget::NullWidget
```

<a id="sym-1103117"></a>

## SOpenVDBGridInfoTableRow::SLATE_BEGIN_ARGS

Source/Editor/SparseVolumeTexture/Private/OpenVDBImportWindow.h, строка 21 · function

```
SOpenVDBGridInfoTableRow::SLATE_BEGIN_ARGS(SOpenVDBGridInfoTableRow)
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-1103118"></a>

## SOpenVDBGridInfoTableRow::Construct

Source/Editor/SparseVolumeTexture/Private/OpenVDBImportWindow.h, строка 26 · prototype

```
void SOpenVDBGridInfoTableRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & OwnerTableView)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103115)

<a id="sym-1103119"></a>

## SOpenVDBGridInfoTableRow::GenerateWidgetForColumn

Source/Editor/SparseVolumeTexture/Private/OpenVDBImportWindow.h, строка 27 · prototype

```
TSharedRef<SWidget> SOpenVDBGridInfoTableRow::GenerateWidgetForColumn(const FName & ColumnName)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103116)

<a id="sym-1103120"></a>

## SOpenVDBComponentPicker::SLATE_BEGIN_ARGS

Source/Editor/SparseVolumeTexture/Private/OpenVDBImportWindow.h, строка 36 · function

```
SOpenVDBComponentPicker::SLATE_BEGIN_ARGS(SOpenVDBComponentPicker)
```

AST · строки 36–36

```
36 Пустое тело функции.
```

<a id="sym-1103121"></a>

## SOpenVDBComponentPicker::Construct

Source/Editor/SparseVolumeTexture/Private/OpenVDBImportWindow.h, строка 43 · prototype

```
void SOpenVDBComponentPicker::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103105)

<a id="sym-1103122"></a>

## SOpenVDBComponentPicker::RefreshUIFromData

Source/Editor/SparseVolumeTexture/Private/OpenVDBImportWindow.h, строка 44 · prototype

```
void SOpenVDBComponentPicker::RefreshUIFromData()
```

[Разбор связанной реализации](symbols-1104.md#sym-1103109)

<a id="sym-1103123"></a>

## SOpenVDBAttributesConfigurator::SLATE_BEGIN_ARGS

Source/Editor/SparseVolumeTexture/Private/OpenVDBImportWindow.h, строка 56 · function

```
SOpenVDBAttributesConfigurator::SLATE_BEGIN_ARGS(SOpenVDBAttributesConfigurator)
```

AST · строки 56–56

```
56 Пустое тело функции.
```

<a id="sym-1103124"></a>

## SOpenVDBAttributesConfigurator::Construct

Source/Editor/SparseVolumeTexture/Private/OpenVDBImportWindow.h, строка 64 · prototype

```
void SOpenVDBAttributesConfigurator::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103110)

<a id="sym-1103125"></a>

## SOpenVDBAttributesConfigurator::RefreshUIFromData

Source/Editor/SparseVolumeTexture/Private/OpenVDBImportWindow.h, строка 65 · prototype

```
void SOpenVDBAttributesConfigurator::RefreshUIFromData()
```

[Разбор связанной реализации](symbols-1104.md#sym-1103114)

<a id="sym-1103126"></a>

## SOpenVDBImportWindow::SLATE_BEGIN_ARGS

Source/Editor/SparseVolumeTexture/Private/OpenVDBImportWindow.h, строка 77 · function

```
SOpenVDBImportWindow::SLATE_BEGIN_ARGS(SOpenVDBImportWindow)
```

AST · строки 77–77

```
77 Пустое тело функции.
```

<a id="sym-1103127"></a>

## SOpenVDBImportWindow::SupportsKeyboardFocus

Source/Editor/SparseVolumeTexture/Private/OpenVDBImportWindow.h, строка 91 · function

```
bool SOpenVDBImportWindow::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 91–91

```
91 Возвращает true
```

<a id="sym-1103128"></a>

## SOpenVDBImportWindow::Construct

Source/Editor/SparseVolumeTexture/Private/OpenVDBImportWindow.h, строка 92 · prototype

```
void SOpenVDBImportWindow::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103094)

<a id="sym-1103129"></a>

## SOpenVDBImportWindow::OnImport

Source/Editor/SparseVolumeTexture/Private/OpenVDBImportWindow.h, строка 93 · prototype

```
FReply SOpenVDBImportWindow::OnImport()
```

[Разбор связанной реализации](symbols-1104.md#sym-1103095)

<a id="sym-1103130"></a>

## SOpenVDBImportWindow::OnCancel

Source/Editor/SparseVolumeTexture/Private/OpenVDBImportWindow.h, строка 94 · prototype

```
FReply SOpenVDBImportWindow::OnCancel()
```

[Разбор связанной реализации](symbols-1104.md#sym-1103096)

<a id="sym-1103131"></a>

## SOpenVDBImportWindow::ShouldImport

Source/Editor/SparseVolumeTexture/Private/OpenVDBImportWindow.h, строка 95 · prototype

```
bool SOpenVDBImportWindow::ShouldImport() const
```

[Разбор связанной реализации](symbols-1104.md#sym-1103097)

<a id="sym-1103132"></a>

## SOpenVDBImportWindow::ShouldImportAsSequence

Source/Editor/SparseVolumeTexture/Private/OpenVDBImportWindow.h, строка 96 · prototype

```
bool SOpenVDBImportWindow::ShouldImportAsSequence() const
```

[Разбор связанной реализации](symbols-1104.md#sym-1103098)

<a id="sym-1103133"></a>

## SOpenVDBImportWindow::SetFocusPostConstruct

Source/Editor/SparseVolumeTexture/Private/OpenVDBImportWindow.h, строка 112 · prototype

```
EActiveTimerReturnType SOpenVDBImportWindow::SetFocusPostConstruct(double InCurrentTime,float InDeltaTime)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103099)

<a id="sym-1103134"></a>

## SOpenVDBImportWindow::GenerateGridInfoItemRow

Source/Editor/SparseVolumeTexture/Private/OpenVDBImportWindow.h, строка 113 · prototype

```
TSharedRef<ITableRow> SOpenVDBImportWindow::GenerateGridInfoItemRow(TSharedPtr<FOpenVDBGridInfo> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103100)

<a id="sym-1103135"></a>

## SOpenVDBImportWindow::CanImport

Source/Editor/SparseVolumeTexture/Private/OpenVDBImportWindow.h, строка 114 · prototype

```
bool SOpenVDBImportWindow::CanImport() const
```

[Разбор связанной реализации](symbols-1104.md#sym-1103101)

<a id="sym-1103136"></a>

## SOpenVDBImportWindow::OnResetToDefaultClick

Source/Editor/SparseVolumeTexture/Private/OpenVDBImportWindow.h, строка 115 · prototype

```
FReply SOpenVDBImportWindow::OnResetToDefaultClick()
```

[Разбор связанной реализации](symbols-1104.md#sym-1103102)

<a id="sym-1103137"></a>

## SOpenVDBImportWindow::GetImportTypeDisplayText

Source/Editor/SparseVolumeTexture/Private/OpenVDBImportWindow.h, строка 116 · prototype

```
FText SOpenVDBImportWindow::GetImportTypeDisplayText() const
```

[Разбор связанной реализации](symbols-1104.md#sym-1103103)

<a id="sym-1103138"></a>

## SOpenVDBImportWindow::SetDefaultGridAssignment

Source/Editor/SparseVolumeTexture/Private/OpenVDBImportWindow.h, строка 117 · prototype

```
void SOpenVDBImportWindow::SetDefaultGridAssignment()
```

[Разбор связанной реализации](symbols-1104.md#sym-1103104)

<a id="sym-1103139"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Editor/SparseVolumeTexture/Private/SparseVolumeTextureFactory.cpp, строка 38 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogSparseVolumeTextureFactory,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1103140"></a>

## ComputeDefaultOpenVDBGridAssignment

Source/Editor/SparseVolumeTexture/Private/SparseVolumeTextureFactory.cpp, строка 40 · function

```
void ComputeDefaultOpenVDBGridAssignment(const TArray<TSharedPtr<FOpenVDBGridComponentInfo>> & GridComponentInfo,int32 NumFiles,FOpenVDBImportOptions * ImportOptions)
```

AST · строки 40–109

```
42 Перебор — for (FOpenVDBSparseVolumeAttributesDesc& AttributesDesc : ImportOptions->Attributes)
44   Перебор — for (FOpenVDBSparseVolumeComponentMapping& Mapping : AttributesDesc.Mappings)
46     Записывает в Mapping.SourceGridIndex значение INDEX_NONE
47     Записывает в Mapping.SourceComponentIndex значение INDEX_NONE
49   Записывает в AttributesDesc.Format значение ESparseVolumeAttributesFormat::Float16
54 Объявляет — const TSharedPtr<FOpenVDBGridComponentInfo>* DensityComponentInfoPtr = GridComponentInfo.FindByPredicate([](const TSharedPtr<FOpenVDBGridComponentInfo>& GridComponent) { return GridComponent->Name == TEXT("density"); });
55 Объявляет — const TSharedPtr<FOpenVDBGridComponentInfo>* NoneComponentInfoPtr = GridComponentInfo.FindByPredicate([](const TSharedPtr<FOpenVDBGridComponentInfo>& GridComponent) { return GridComponent->Name == TEXT("<None>"); });
56 Объявляет — const int32 NumNonDensityComponentInfos = GridComponentInfo.Num() - (NoneComponentInfoPtr ? 1 : 0) - (DensityComponentInfoPtr ? 1 : 0);
60 Объявляет — const bool bOptimizedDensityAssignment = (NumNonDensityComponentInfos <= 4 && NumNonDensityComponentInfos != 3) && DensityComponentInfoPtr != nullptr;
62 Если (bOptimizedDensityAssignment)
65   Записывает в ImportOptions->Attributes[0].Mappings[0].SourceGridIndex значение (*DensityComponentInfoPtr)->Index
66   Записывает в ImportOptions->Attributes[0].Mappings[0].SourceComponentIndex значение (*DensityComponentInfoPtr)->ComponentIndex
67   Записывает в ImportOptions->Attributes[0].Format значение ESparseVolumeAttributesFormat::Unorm8
70   Объявляет — uint32 DstComponentIdx = 0;
71   Перебор — for (const TSharedPtr<FOpenVDBGridComponentInfo>& GridComponent : GridComponentInfo)
73     Если (GridComponent->Index == INDEX_NONE || &GridComponent == DensityComponentInfoPtr || !ensure(DstComponentIdx <= 3))
75       Переходит к следующей итерации — continue;
77     Записывает в ImportOptions->Attributes[1].Mappings[DstComponentIdx].SourceGridIndex значение GridComponent->Index
78     Записывает в ImportOptions->Attributes[1].Mappings[DstComponentIdx].SourceComponentIndex значение GridComponent->ComponentIndex
79     Операция — ++DstComponentIdx
81   Записывает в ImportOptions->Attributes[1].Format значение ESparseVolumeAttributesFormat::Float16
83 Иначе
85   Объявляет — uint32 DstAttributesIdx = 0;
86   Объявляет — uint32 DstComponentIdx = 0;
87   Перебор — for (const TSharedPtr<FOpenVDBGridComponentInfo>& GridComponent : GridComponentInfo)
89     Если (GridComponent->Index == INDEX_NONE)
91       Переходит к следующей итерации — continue;
93     Записывает в ImportOptions->Attributes[DstAttributesIdx].Mappings[DstComponentIdx].SourceGridIndex значение GridComponent->Index
94     Записывает в ImportOptions->Attributes[DstAttributesIdx].Mappings[DstComponentIdx].SourceComponentIndex значение GridComponent->ComponentIndex
95     Операция — ++DstComponentIdx
96     Если (DstComponentIdx == 4)
98       Записывает в DstComponentIdx значение 0
99       Операция — ++DstAttributesIdx
100       Если (DstAttributesIdx == 2)
102         Выходит из ближайшего цикла или switch — break;
108 Записывает в ImportOptions->bIsSequence значение NumFiles > 1
```

<a id="sym-1103141"></a>

## ComputeDefaultOpenVDBGridAssignment::__anonf049346b0102

Source/Editor/SparseVolumeTexture/Private/SparseVolumeTextureFactory.cpp, строка 54 · function

```
ComputeDefaultOpenVDBGridAssignment::__anonf049346b0102(const TSharedPtr<FOpenVDBGridComponentInfo>& GridComponent)
```

Лямбда AST · строки 54–54

```
54 Захват лямбды — []
54 Возвращает GridComponent->Name == TEXT("density")
```

<a id="sym-1103142"></a>

## ComputeDefaultOpenVDBGridAssignment::__anonf049346b0202

Source/Editor/SparseVolumeTexture/Private/SparseVolumeTextureFactory.cpp, строка 55 · function

```
ComputeDefaultOpenVDBGridAssignment::__anonf049346b0202(const TSharedPtr<FOpenVDBGridComponentInfo>& GridComponent)
```

Лямбда AST · строки 55–55

```
55 Захват лямбды — []
55 Возвращает GridComponent->Name == TEXT("<None>")
```

<a id="sym-1103143"></a>

## LoadOpenVDBPreviewData

Source/Editor/SparseVolumeTexture/Private/SparseVolumeTextureFactory.cpp, строка 111 · function

```
bool LoadOpenVDBPreviewData(const FString & Filename,FOpenVDBPreviewData * OutPreviewData)
```

AST · строки 111–191

```
113 Объявляет — FOpenVDBPreviewData& Result = *OutPreviewData;
114 Вызывает check(Result.LoadedFile.IsEmpty())
115 Вызывает check(Result.GridInfo.IsEmpty())
116 Вызывает check(Result.GridInfoPtrs.IsEmpty())
117 Вызывает check(Result.GridComponentInfoPtrs.IsEmpty())
118 Вызывает check(Result.SequenceFilenames.IsEmpty())
120 Если (!FFileHelper::LoadFileToArray(Result.LoadedFile, *Filename))
122   Вызывает UE_LOGF(LogSparseVolumeTextureFactory, Error, "OpenVDB file could not be loaded: %ls", *Filename)
123   Возвращает false
125 Если (!GetOpenVDBGridInfo(Result.LoadedFile, true /*bCreateStrings*/, &Result.GridInfo))
127   Вызывает UE_LOGF(LogSparseVolumeTextureFactory, Error, "Failed to read OpenVDB file: %ls", *Filename)
128   Возвращает false
130 Если (Result.GridInfo.IsEmpty())
132   Вызывает UE_LOGF(LogSparseVolumeTextureFactory, Error, "OpenVDB file contains no grids: %ls", *Filename)
133   Возвращает false
137 Объявляет — FOpenVDBGridComponentInfo NoneGridComponentInfo;
138 Записывает в NoneGridComponentInfo.Index значение INDEX_NONE
139 Записывает в NoneGridComponentInfo.ComponentIndex значение INDEX_NONE
140 Записывает в NoneGridComponentInfo.Name значение TEXT("<None>")
141 Записывает в NoneGridComponentInfo.DisplayString значение TEXT("<None>")
143 Вызывает Result.GridComponentInfoPtrs.Add(MakeShared<FOpenVDBGridComponentInfo>(NoneGridComponentInfo))
147 Объявляет — bool bFoundSupportedGridType = false;
148 Перебор — for (const FOpenVDBGridInfo& Grid : Result.GridInfo)
151   Вызывает Result.GridInfoPtrs.Add(MakeShared<FOpenVDBGridInfo>(Grid))
153   Если (Grid.Type == EOpenVDBGridType::Unknown || !IsOpenVDBGridValid(Grid, Filename))
155     Переходит к следующей итерации — continue;
158   Записывает в bFoundSupportedGridType значение true
161   Цикл — for (uint32 ComponentIdx = 0; ComponentIdx < Grid.NumComponents; ++ComponentIdx)
163     Объявляет — FOpenVDBGridComponentInfo ComponentInfo;
164     Записывает в ComponentInfo.Index значение Grid.Index
165     Записывает в ComponentInfo.ComponentIndex значение ComponentIdx
166     Записывает в ComponentInfo.Name значение Grid.Name
168     Объявляет — const TCHAR* ComponentNames[] = { TEXT(".X"), TEXT(".Y"),TEXT(".Z"),TEXT(".W") };
169     Объявляет — FStringFormatOrderedArguments FormatArgs;
170     Вызывает FormatArgs.Add(ComponentInfo.Index)
171     Вызывает FormatArgs.Add(ComponentInfo.Name)
172     Вызывает FormatArgs.Add(Grid.NumComponents == 1 ? TEXT("") : ComponentNames[ComponentIdx])
174     Записывает в ComponentInfo.DisplayString значение FString::Format(TEXT("{0}. {1}{2}"), FormatArgs)
176     Вызывает Result.GridComponentInfoPtrs.Add(MakeShared<FOpenVDBGridComponentInfo>(MoveTemp(ComponentInfo)))
180 Если (!bFoundSupportedGridType)
182   Вызывает UE_LOGF(LogSparseVolumeTextureFactory, Error, "OpenVDB file contains no grids of supported type: %ls", *Filename)
183   Возвращает false
186 Записывает в Result.SequenceFilenames значение FindOpenVDBSequenceFileNames(Filename)
188 Вызывает ComputeDefaultOpenVDBGridAssignment(Result.GridComponentInfoPtrs, Result.SequenceFilenames.Num(), &Result.DefaultImportOptions)
190 Возвращает true
```

<a id="sym-1103144"></a>

## ShowOpenVDBImportWindow

Source/Editor/SparseVolumeTexture/Private/SparseVolumeTextureFactory.cpp, строка 193 · function

```
bool ShowOpenVDBImportWindow(const FString & Filename,const FOpenVDBPreviewData & PreviewData,FOpenVDBImportOptions * OutImportOptions)
```

AST · строки 193–253

```
195 Объявляет — TSharedPtr<SWindow> ParentWindow;
197 Если (FModuleManager::Get().IsModuleLoaded("MainFrame"))
199   Объявляет — IMainFrameModule& MainFrame = FModuleManager::LoadModuleChecked<IMainFrameModule>("MainFrame");
200   Записывает в ParentWindow значение MainFrame.GetParentWindow()
204 Объявляет — const float ImportWindowWidth = 450.0f;
205 Объявляет — const float ImportWindowHeight = 750.0f;
206 Объявляет — FVector2D ImportWindowSize = FVector2D(ImportWindowWidth, ImportWindowHeight);
209 Объявляет — FSlateRect WorkAreaRect = FSlateApplicationBase::Get().GetPreferredWorkArea();
210 Объявляет — FVector2D DisplayTopLeft(WorkAreaRect.Left, WorkAreaRect.Top);
211 Объявляет — FVector2D DisplaySize(WorkAreaRect.Right - WorkAreaRect.Left, WorkAreaRect.Bottom - WorkAreaRect.Top);
213 Объявляет — float ScaleFactor = FPlatformApplicationMisc::GetDPIScaleFactorAtPoint(DisplayTopLeft.X, DisplayTopLeft.Y);
214 Обновляет ImportWindowSize операцией *= с ScaleFactor
216 Объявляет — FVector2D WindowPosition = (DisplayTopLeft + (DisplaySize - ImportWindowSize) / 2.0f) / ScaleFactor;
218 Объявляет — TSharedRef<SWindow> Window = SNew(SWindow) .Title(NSLOCTEXT("UnrealEd", "OpenVDBImportOptionsTitle", "OpenVDB Import Options")) .SizingRule(ESizingRule::Autosized) .AutoCenter(EAutoCenter::None) .ClientSize(ImportWindowSize) .ScreenPosition(WindowPosition);
225 Объявляет — TArray<TSharedPtr<ESparseVolumeAttributesFormat>> SupportedFormats = { MakeShared<ESparseVolumeAttributesFormat>(ESparseVolumeAttributesFormat::Float32), MakeShared<ESparseVolumeAttributesFormat>(ESparseVolumeAttributesFormat::Float16), MakeShared<ESparseVolumeAttributesFormat>(ESparseVolumeAttributesFormat::Unorm8) };
232 Объявляет — TSharedPtr<SOpenVDBImportWindow> OpenVDBOptionWindow;
233 Вызывает Window->SetContent ( SAssignNew(OpenVDBOptionWindow, SOpenVDBImportWindow) .ImportOptions(OutImportOptions) .DefaultImportOptions(&PreviewData.DefaultImportOptions) .NumFoundFiles(PreviewData.SequenceFilenames.Num()) .OpenVDBGridInfo(&PreviewData.GridInfoPtrs) .OpenVDBGridComponentInfo(&PreviewData.GridComponentInfoPtrs) .OpenVDBSupportedTargetFormats(&SupportedFormats) .WidgetWindow(Window) .FullPath(FText::FromString(Filename)) .MaxWindowHeight(ImportWindowHeight) .MaxWindowWidth(ImportWindowWidth) )
248 Вызывает FSlateApplication::Get().AddModalWindow(Window, ParentWindow, false)
250 Записывает в OutImportOptions->bIsSequence значение OpenVDBOptionWindow->ShouldImportAsSequence()
252 Возвращает OpenVDBOptionWindow->ShouldImport()
```

<a id="sym-1103145"></a>

## ValidateImportOptions

Source/Editor/SparseVolumeTexture/Private/SparseVolumeTextureFactory.cpp, строка 255 · function

```
bool ValidateImportOptions(const FOpenVDBImportOptions & ImportOptions,const TArray<FOpenVDBGridInfo> & GridInfo)
```

AST · строки 255–279

```
257 Объявляет — const int32 NumGrids = GridInfo.Num();
259 Перебор — for (const FOpenVDBSparseVolumeAttributesDesc& AttributesDesc : ImportOptions.Attributes)
261   Перебор — for (const FOpenVDBSparseVolumeComponentMapping& Mapping : AttributesDesc.Mappings)
263     Объявляет — const int32 SourceGridIndex = Mapping.SourceGridIndex;
264     Объявляет — const int32 SourceComponentIndex = Mapping.SourceComponentIndex;
265     Если (Mapping.SourceGridIndex != INDEX_NONE)
267       Если (SourceGridIndex >= NumGrids)
269         Возвращает false
271       Если (SourceComponentIndex == INDEX_NONE || SourceComponentIndex >= (int32)GridInfo[SourceGridIndex].NumComponents)
273         Возвращает false
278 Возвращает true
```

<a id="sym-1103146"></a>

## USparseVolumeTextureFactory::USparseVolumeTextureFactory

Source/Editor/SparseVolumeTexture/Private/SparseVolumeTextureFactory.cpp, строка 281 · function

```
USparseVolumeTextureFactory::USparseVolumeTextureFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 281–290

```
282 Инициализирует — : Super(ObjectInitializer)
284 Записывает в bCreateNew значение true
285 Записывает в bEditAfterNew значение true
286 Записывает в bEditorImport значение true
287 Записывает в SupportedClass значение nullptr
289 Вызывает Formats.Add(TEXT("vdb;OpenVDB Format"))
```

<a id="sym-1103147"></a>

## USparseVolumeTextureFactory::GetDisplayName

Source/Editor/SparseVolumeTexture/Private/SparseVolumeTextureFactory.cpp, строка 292 · function

```
FText USparseVolumeTextureFactory::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "SparseVolumeTextureFactoryDescription", "Sparse Volume Texture". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 292–295

```
294 Возвращает LOCTEXT("SparseVolumeTextureFactoryDescription", "Sparse Volume Texture")
```

<a id="sym-1103148"></a>

## USparseVolumeTextureFactory::ConfigureProperties

Source/Editor/SparseVolumeTexture/Private/SparseVolumeTextureFactory.cpp, строка 297 · function

```
bool USparseVolumeTextureFactory::ConfigureProperties()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 297–300

```
299 Возвращает true
```

<a id="sym-1103149"></a>

## USparseVolumeTextureFactory::ShouldShowInNewMenu

Source/Editor/SparseVolumeTexture/Private/SparseVolumeTextureFactory.cpp, строка 302 · function

```
bool USparseVolumeTextureFactory::ShouldShowInNewMenu() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 302–305

```
304 Возвращает false
```

<a id="sym-1103150"></a>

## USparseVolumeTextureFactory::CanCreateNew

Source/Editor/SparseVolumeTexture/Private/SparseVolumeTextureFactory.cpp, строка 312 · function

```
bool USparseVolumeTextureFactory::CanCreateNew() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 312–315

```
314 Возвращает false
```

<a id="sym-1103151"></a>

## USparseVolumeTextureFactory::FactoryCreateNew

Source/Editor/SparseVolumeTexture/Private/SparseVolumeTextureFactory.cpp, строка 317 · function

```
UObject * USparseVolumeTextureFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 317–324

```
319 Объявляет — USparseVolumeTexture* Object = NewObject<USparseVolumeTexture>(InParent, InClass, InName, Flags);
323 Возвращает Object
```

<a id="sym-1103152"></a>

## USparseVolumeTextureFactory::DoesSupportClass

Source/Editor/SparseVolumeTexture/Private/SparseVolumeTextureFactory.cpp, строка 331 · function

```
bool USparseVolumeTextureFactory::DoesSupportClass(UClass * Class)
```

AST · строки 331–334

```
333 Возвращает Class == USparseVolumeTexture::StaticClass() || Class == UStaticSparseVolumeTexture::StaticClass() || Class == UAnimatedSparseVolumeTexture::StaticClass()
```

<a id="sym-1103153"></a>

## USparseVolumeTextureFactory::ResolveSupportedClass

Source/Editor/SparseVolumeTexture/Private/SparseVolumeTextureFactory.cpp, строка 336 · function

```
UClass * USparseVolumeTextureFactory::ResolveSupportedClass()
```

Возвращает результат USparseVolumeTexture::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 336–340

```
339 Возвращает USparseVolumeTexture::StaticClass()
```

<a id="sym-1103154"></a>

## USparseVolumeTextureFactory::FactoryCanImport

Source/Editor/SparseVolumeTexture/Private/SparseVolumeTextureFactory.cpp, строка 342 · function

```
bool USparseVolumeTextureFactory::FactoryCanImport(const FString & Filename)
```

AST · строки 342–350

```
344 Объявляет — const FString Extension = FPaths::GetExtension(Filename);
345 Если (Extension == TEXT("vdb"))
347   Возвращает true
349 Возвращает false
```

<a id="sym-1103155"></a>

## USparseVolumeTextureFactory::CleanUp

Source/Editor/SparseVolumeTexture/Private/SparseVolumeTextureFactory.cpp, строка 352 · function

```
void USparseVolumeTextureFactory::CleanUp()
```

Передаёт управление Super::CleanUp без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 352–355

```
354 Вызывает Super::CleanUp()
```

<a id="sym-1103156"></a>

## USparseVolumeTextureFactory::FactoryCreateFile

Source/Editor/SparseVolumeTexture/Private/SparseVolumeTextureFactory.cpp, строка 357 · function

```
UObject * USparseVolumeTextureFactory::FactoryCreateFile(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,const FString & Filename,const TCHAR * Parms,FFeedbackContext * Warn,bool & bOutOperationCanceled)
```

Возвращает результат ImportInternal с аргументами InClass, InParent, InName, Flags, Filename, Parms, bOutOperationCanceled, false /*bIsReimport*/. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 357–361

```
360 Возвращает ImportInternal(InClass, InParent, InName, Flags, Filename, Parms, bOutOperationCanceled, false /*bIsReimport*/)
```

<a id="sym-1103157"></a>

## USparseVolumeTextureFactory::CanReimport

Source/Editor/SparseVolumeTexture/Private/SparseVolumeTextureFactory.cpp, строка 363 · function

```
bool USparseVolumeTextureFactory::CanReimport(UObject * Obj,TArray<FString> & OutFilenames)
```

AST · строки 363–374

```
365 Ветка препроцессора — #if OPENVDB_AVAILABLE
366   Объявляет — UStreamableSparseVolumeTexture* StreamableSVT = Cast<UStreamableSparseVolumeTexture>(Obj);
367   Если (StreamableSVT && StreamableSVT->AssetImportData)
369     Вызывает StreamableSVT->AssetImportData->ExtractFilenames(OutFilenames)
370     Возвращает true
373 Возвращает false
```

<a id="sym-1103158"></a>

## USparseVolumeTextureFactory::SetReimportPaths

Source/Editor/SparseVolumeTexture/Private/SparseVolumeTextureFactory.cpp, строка 376 · function

```
void USparseVolumeTextureFactory::SetReimportPaths(UObject * Obj,const TArray<FString> & NewReimportPaths)
```

AST · строки 376–385

```
378 Ветка препроцессора — #if OPENVDB_AVAILABLE
379   Объявляет — UStreamableSparseVolumeTexture* StreamableSVT = Cast<UStreamableSparseVolumeTexture>(Obj);
380   Если (StreamableSVT && ensure(NewReimportPaths.Num() == 1))
382     Вызывает StreamableSVT->AssetImportData->UpdateFilenameOnly(NewReimportPaths[0])
```

<a id="sym-1103159"></a>

## USparseVolumeTextureFactory::Reimport

Source/Editor/SparseVolumeTexture/Private/SparseVolumeTextureFactory.cpp, строка 387 · function

```
EReimportResult::Type USparseVolumeTextureFactory::Reimport(UObject * Obj)
```

AST · строки 387–420

```
389 Ветка препроцессора — #if OPENVDB_AVAILABLE
390   Объявляет — UStreamableSparseVolumeTexture* StreamableSVT = Cast<UStreamableSparseVolumeTexture>(Obj);
391   Если (!StreamableSVT)
393     Возвращает EReimportResult::Failed
397   Объявляет — const FString Filename = StreamableSVT->AssetImportData->GetFirstFilename();
398   Если (!Filename.Len() || IFileManager::Get().FileSize(*Filename) == INDEX_NONE || !FactoryCanImport(Filename))
400     Вызывает UE_LOGF(LogSparseVolumeTextureFactory, Error, "Reimport failed! Filename '%ls' is invalid or no such file exists.", *Filename)
401     Возвращает EReimportResult::Failed
404   Объявляет — bool OutCanceled = false;
405   Если (!ImportInternal(StreamableSVT->GetClass(), StreamableSVT->GetOuter(), *StreamableSVT->GetName(), RF_Public | RF_Standalone, Filename, nullptr, OutCanceled, true /*bIsReimport*/))
407     Если (OutCanceled)
409       Возвращает EReimportResult::Cancelled
412     Возвращает EReimportResult::Failed
415   Возвращает EReimportResult::Succeeded
416   Ветка препроцессора — #else
417     Вызывает UE_LOGF(LogSparseVolumeTextureFactory, Error, "Cannot import OpenVDB asset any platform other than Windows.")
418     Возвращает EReimportResult::Failed
```

<a id="sym-1103160"></a>

## USparseVolumeTextureFactory::ImportWithTransform

Source/Editor/SparseVolumeTexture/Private/SparseVolumeTextureFactory.cpp, строка 422 · function

```
UObject * USparseVolumeTextureFactory::ImportWithTransform(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,const FString & Filename,const TCHAR * Parms,bool & bOutOperationCanceled,const FTransform & AdditionalFrameTransform)
```

Возвращает результат ImportInternal с аргументами InClass, InParent, InName, Flags, Filename, Parms, bOutOperationCanceled, false /*bIsReimport*/, AdditionalFrameTransform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 422–425

```
424 Возвращает ImportInternal(InClass, InParent, InName, Flags, Filename, Parms, bOutOperationCanceled, false /*bIsReimport*/, AdditionalFrameTransform)
```

<a id="sym-1103161"></a>

## USparseVolumeTextureFactory::ImportInternal

Source/Editor/SparseVolumeTexture/Private/SparseVolumeTextureFactory.cpp, строка 427 · function

```
UObject * USparseVolumeTextureFactory::ImportInternal(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,const FString & Filename,const TCHAR * Parms,bool & bOutOperationCanceled,bool bIsReimport,const FTransform & AdditionalFrameTransform)
```

AST · строки 427–800

```
429 Ветка препроцессора — #if OPENVDB_AVAILABLE
431   Вызывает GEditor->GetEditorSubsystem<UImportSubsystem>()->BroadcastAssetPreImport(this, InClass, InParent, InName, Parms)
432   Объявляет — TArray<UObject*> ResultAssets;
434   Записывает в bOutOperationCanceled значение false
436   Объявляет — const bool bIsUnattended = (IsAutomatedImport() || FApp::IsUnattended() || IsRunningCommandlet() || GIsRunningUnattendedScript);
441   Объявляет — FOpenVDBPreviewData PreviewData;
444   Объявляет — bool bCollectedData = false;
445   Если (bIsUnattended && AssetImportTask)
447     Если (UOpenVDBImportOptionsObject* TaskOptions = Cast<UOpenVDBImportOptionsObject>(AssetImportTask->Options))
449       Записывает в PreviewData значение TaskOptions->PreviewData
450       Записывает в bCollectedData значение true
455   Если (!bCollectedData)
457     Если (!LoadOpenVDBPreviewData(Filename, &PreviewData))
459       Возвращает nullptr
463   Объявляет — FOpenVDBImportOptions ImportOptions = PreviewData.DefaultImportOptions;
465   Если (!bIsUnattended)
468     Если (!ShowOpenVDBImportWindow(Filename, PreviewData, &ImportOptions))
470       Записывает в bOutOperationCanceled значение true
471       Возвращает nullptr
475   Если (!ValidateImportOptions(ImportOptions, PreviewData.GridInfo))
477     Вызывает UE_LOGF(LogSparseVolumeTextureFactory, Error, "Import options are invalid! This is likely due to invalid/out-of-bounds grid or component indices.")
478     Возвращает nullptr
482   Объявляет — auto ExpandVolumeBounds = [](const FOpenVDBImportOptions& ImportOptions, const TArray<FOpenVDBGridInfo>& GridInfoArray, FIntVector3& VolumeBoundsMin, FIntVector3& VolumeBoundsMax) { for (const FOpenVDBSparseVolumeAttributesDesc& Attributes : ImportOptions.Attributes) { for (const FOpenVDBSparseVolumeComponentMapping& Mapping : Attributes.Mappings) { if (Mapping.SourceGridIndex != INDEX_NONE) { const FOpenVDBGridInfo& GridInfo = GridInfoArray[Mapping.SourceGridIndex]; VolumeBoundsMin.X = FMath::Min(VolumeBoundsMin.X, GridInfo.VolumeActiveAABBMin.X); VolumeBoundsMin.Y = FMath::Min(VolumeBoundsMin.Y, GridInfo.VolumeActiveAABBMin.Y); VolumeBoundsMin.Z = FMath::Min(VolumeBoundsMin.Z, GridInfo.VolumeActiveAABBMin.Z); VolumeBoundsMax.X = FMath::Max(VolumeBoundsMax.X, GridInfo.VolumeActiveAABBMax.X); VolumeBoundsMax.Y = FMath::Max(VolumeBoundsMax.Y, GridInfo.VolumeActiveAABBMax.Y); VolumeBoundsMax.Z = FMath::Max(VolumeBoundsMax.Z, GridInfo.VolumeActiveAABBMax.Z); } } } };
503   Объявляет — FIntVector3 VolumeBoundsMin = FIntVector3(INT32_MAX, INT32_MAX, INT32_MAX);
504   Объявляет — FIntVector3 VolumeBoundsMax = FIntVector3(INT32_MIN, INT32_MIN, INT32_MIN);
507   Если (!ImportOptions.bIsSequence)
511     Объявляет — FScopedSlowTask ImportTask(1.0f, LOCTEXT("ImportingVDBStatic", "Importing static OpenVDB"));
512     Вызывает ImportTask.MakeDialog(true)
514     Вызывает ExpandVolumeBounds(ImportOptions, PreviewData.GridInfo, VolumeBoundsMin, VolumeBoundsMax)
516     Объявляет — UE::SVT::FTextureData TextureData{};
517     Объявляет — FTransform FrameTransform = FTransform::Identity;
518     Объявляет — const bool bConversionSuccess = ConvertOpenVDBToSparseVolumeTexture(PreviewData.LoadedFile, ImportOptions, VolumeBoundsMin, TextureData, FrameTransform);
520     Если (!bConversionSuccess)
522       Вызывает UE_LOGF(LogSparseVolumeTextureFactory, Error, "Failed to convert OpenVDB file to SparseVolumeTexture: %ls", *Filename)
523       Возвращает nullptr
526     Записывает в FrameTransform значение FrameTransform * AdditionalFrameTransform
528     Объявляет — UStaticSparseVolumeTexture* StaticSVTexture = NewObject<UStaticSparseVolumeTexture>(InParent, UStaticSparseVolumeTexture::StaticClass(), InName, Flags);
529     Объявляет — const bool bInitSuccess = StaticSVTexture->Initialize(MakeArrayView(&TextureData, 1), MakeArrayView(&FrameTransform, 1));
530     Если (!bInitSuccess)
532       Вызывает UE_LOGF(LogSparseVolumeTextureFactory, Error, "Failed to initialize SparseVolumeTexture: %ls", *Filename)
533       Возвращает nullptr
536     Если (ImportTask.ShouldCancel())
538       Записывает в bOutOperationCanceled значение true
539       Возвращает nullptr
541     Вызывает ImportTask.EnterProgressFrame(1.0f, LOCTEXT("ConvertingVDBStatic", "Converting static OpenVDB"))
543     Вызывает ResultAssets.Add(StaticSVTexture)
545   Иначе
550     Вызывает PreviewData.LoadedFile.Empty()
552     Объявляет — const int32 NumFrames = PreviewData.SequenceFilenames.Num();
554     Объявляет — FScopedSlowTask ImportTask(NumFrames + 1, LOCTEXT("ImportingVDBAnim", "Importing OpenVDB animation"));
555     Вызывает ImportTask.MakeDialog(true)
558     Объявляет — TArray<UE::SVT::FTextureData> UncookedFramesData;
559     Объявляет — TArray<FTransform> FrameTransforms;
560     Вызывает UncookedFramesData.SetNum(NumFrames)
561     Вызывает FrameTransforms.SetNum(NumFrames)
563     Объявляет — std::atomic_bool bErrored = false;
564     Объявляет — std::atomic_bool bCanceled = false;
567     Объявляет — std::mutex VolumeBoundsMutex;
568     Вызывает ParallelFor(NumFrames, [&bErrored, &VolumeBoundsMutex, &VolumeBoundsMin, &VolumeBoundsMax, &ExpandVolumeBounds, &PreviewData, &ImportOptions](int32 FrameIdx) { if (bErrored.load()) { return; } // Load file and get info about each contained grid const FString& FrameFilename = PreviewData.SequenceFilenames[FrameIdx]; TArray64<uint8> LoadedFrameFile; if (!FFileHelper::LoadFileToArray(LoadedFrameFile, *FrameFilename)) { UE_LOGF(LogSparseVolumeTextureFactory, Error, "OpenVDB file could not be loaded: %ls", *FrameFilename); bErrored.store(true); return; } TArray<FOpenVDBGridInfo> FrameGridInfo; if (!GetOpenVDBGridInfo(LoadedFrameFile, true, &FrameGridInfo)) { UE_LOGF(LogSparseVolumeTextureFactory, Error, "Failed to read OpenVDB file: %ls", *FrameFilename); bErrored.store(true); return; } // Sanity check for compatibility for (const FOpenVDBSparseVolumeAttributesDesc& AttributesDesc : ImportOptions.Attributes) { for (const FOpenVDBSparseVolumeComponentMapping& Mapping : AttributesDesc.Mappings) { const uint32 SourceGridIndex = Mapping.SourceGridIndex; if (SourceGridIndex != INDEX_NONE) { if ((int32)SourceGridIndex >= FrameGridInfo.Num()) { UE_LOGF(LogSparseVolumeTextureFactory, Error, "OpenVDB file is incompatible with other frames in the sequence: %ls", *FrameFilename); bErrored.store(true); return; } const FOpenVDBGridInfo& OrigSourceGrid = PreviewData.GridInfo[SourceGridIndex]; const FOpenVDBGridInfo& FrameSourceGrid = FrameGridInfo[SourceGridIndex]; if (OrigSourceGrid.Type != FrameSourceGrid.Type || OrigSourceGrid.Name != FrameSourceGrid.Name) { UE_LOGF(LogSparseVolumeTextureFactory, Error, "OpenVDB file is incompatible with other frames in the sequence: %ls", *FrameFilename); bErrored.store(true); return; } } } } // Update sequence volume bounds and increment ProcessedFramesCounter { std::lock_guard<std::mutex> Lock(VolumeBoundsMutex); ExpandVolumeBounds(ImportOptions, FrameGridInfo, VolumeBoundsMin, VolumeBoundsMax); } })
626     Если (bErrored.load())
628       Возвращает nullptr
631     Вызывает ImportTask.EnterProgressFrame(1.0f, LOCTEXT("ConvertingVDBAnim", "Converting OpenVDB animation"))
633     Объявляет — FEvent* AllTasksFinishedEvent = FPlatformProcess::GetSynchEventFromPool();
634     Объявляет — std::atomic_int FinishedTasksCounter = 0;
635     Объявляет — std::atomic_int ProcessedFramesCounter = 0;
638     Цикл — for (int32 FrameIdx = 0; FrameIdx < NumFrames; ++FrameIdx)
641       Операция — struct FScopedIncrementer { std::atomic_int& Counter; int32 MaxValue; FEvent* Event; explicit FScopedIncrementer(std::atomic_int& InCounter, int32 InMaxValue, FEvent* InEvent) : Counter(InCounter), MaxValue(InMaxValue), Event(InEvent) {} ~FScopedIncrementer() { if ((Counter.fetch_add(1) + 1) == MaxValue) { Event->Trigger(); } } }
657       Вызывает AsyncTask(ENamedThreads::AnyNormalThreadNormalTask, [FrameIdx, NumFrames, &PreviewData, &ImportOptions, &UncookedFramesData, &FrameTransforms, AllTasksFinishedEvent, &bErrored, &bCanceled, &FinishedTasksCounter, &ProcessedFramesCounter, &VolumeBoundsMin, &AdditionalFrameTransform]() { // Ensure the FinishedTasksCounter will be incremented in all cases FScopedIncrementer Incremeter(FinishedTasksCounter, NumFrames, AllTasksFinishedEvent); if (bErrored.load() || bCanceled.load()) { return; } const FString& FrameFilename = PreviewData.SequenceFilenames[FrameIdx]; UE_LOGF(LogSparseVolumeTextureFactory, Display, "Loading OpenVDB sequence frame #%i %ls.", FrameIdx, *FrameFilename); // Load file TArray64<uint8> LoadedFrameFile; if (!FFileHelper::LoadFileToArray(LoadedFrameFile, *FrameFilename)) { UE_LOGF(LogSparseVolumeTextureFactory, Error, "OpenVDB file could not be loaded: %ls", *FrameFilename); bErrored.store(true); return; } UE::SVT::FTextureData TextureData{}; FTransform FrameTransform = FTransform::Identity; const bool bConversionSuccess = ConvertOpenVDBToSparseVolumeTexture(LoadedFrameFile, ImportOptions, VolumeBoundsMin, TextureData, FrameTransform); if (!bConversionSuccess) { UE_LOGF(LogSparseVolumeTextureFactory, Error, "Failed to convert OpenVDB file to SparseVolumeTexture: %ls", *FrameFilename); bErrored.store(true); return; } UncookedFramesData[FrameIdx] = MoveTemp(TextureData); FrameTransforms[FrameIdx] = FrameTransform * AdditionalFrameTransform; // Increment ProcessedFramesCounter ProcessedFramesCounter.fetch_add(1); })
703     Объявляет — int NumFinishedTasks = 0;
704     Объявляет — int NumProcessedFrames = 0;
706     Цикл с условием — while (NumFinishedTasks < NumFrames)
709       Объявляет — const uint32 WaitTimeMS = 2;
710       Вызывает AllTasksFinishedEvent->Wait(WaitTimeMS)
712       Если (!bCanceled.load() && !bErrored.load() && ImportTask.ShouldCancel())
714         Вызывает bCanceled.store(true)
717       Объявляет — const int NewNumFinishedTasks = FinishedTasksCounter.load();
718       Если (NewNumFinishedTasks > NumFinishedTasks)
720         Объявляет — const int NewNumProcessedFrames = ProcessedFramesCounter.load();
721         Если (NewNumProcessedFrames > NumProcessedFrames && !bErrored.load())
723           Объявляет — const float Progress = float(NewNumProcessedFrames - NumProcessedFrames);
724           Вызывает ImportTask.EnterProgressFrame(Progress, LOCTEXT("ConvertingVDBAnim", "Converting OpenVDB animation"))
727         Записывает в NumFinishedTasks значение NewNumFinishedTasks
728         Записывает в NumProcessedFrames значение NewNumProcessedFrames
732     Вызывает FPlatformProcess::ReturnSynchEventToPool(AllTasksFinishedEvent)
734     Если (bCanceled.load())
736       Записывает в bOutOperationCanceled значение true
737       Возвращает nullptr
739     Если (bErrored.load())
741       Возвращает nullptr
748     Объявляет — FName NewObjectName = InName;
749     Если (!bIsReimport)
751       Объявляет — FString NewFileName = GetVDBSequenceBaseFileName(Filename, false /*bDiscardNumbersOnly*/);
754       Записывает в NewFileName значение ObjectTools::SanitizeObjectName(NewFileName)
757       Если (!NewFileName.IsEmpty() && (InParent != GetTransientPackage() && InParent->IsA<UPackage>()))
759         Объявляет — const FString PackageName = InParent->GetName();
760         Объявляет — int32 LastSeparatorIndex = 0;
761         Объявляет — const bool bFoundSeparator = PackageName.FindLastChar(TEXT('/'), LastSeparatorIndex);
763         Объявляет — const FString PackagePath = bFoundSeparator ? PackageName.Left(LastSeparatorIndex) : FString();
764         Объявляет — const FString NewPackageName = PackagePath / NewFileName;
766         Объявляет — UPackage* ExistingPackage = FindPackage(InParent->GetOuter(), *NewPackageName);
767         Если (!ExistingPackage)
769           Вызывает InParent->Rename(*NewPackageName, nullptr, REN_DontCreateRedirectors | REN_AllowPackageLinkerMismatch)
770           Записывает в NewObjectName значение *NewFileName
775     Объявляет — UAnimatedSparseVolumeTexture* AnimatedSVTexture = NewObject<UAnimatedSparseVolumeTexture>(InParent, UAnimatedSparseVolumeTexture::StaticClass(), NewObjectName, Flags);
776     Объявляет — const bool bInitSuccess = AnimatedSVTexture->Initialize(UncookedFramesData, FrameTransforms);
777     Если (!bInitSuccess)
779       Вызывает UE_LOGF(LogSparseVolumeTextureFactory, Error, "Failed to initialize SparseVolumeTexture: %ls", *Filename)
780       Возвращает nullptr
783     Вызывает ResultAssets.Add(AnimatedSVTexture)
787   Вызывает check(ResultAssets.Num() == 1)
788   Вызывает CastChecked<UStreamableSparseVolumeTexture>(ResultAssets[0])->AssetImportData->Update(Filename)
789   Вызывает GEditor->GetEditorSubsystem<UImportSubsystem>()->BroadcastAssetPostImport(this, ResultAssets[0])
791   Возвращает ResultAssets[0]
793   Ветка препроцессора — #else // OPENVDB_AVAILABLE
796     Вызывает UE_LOGF(LogSparseVolumeTextureFactory, Error, "Cannot import OpenVDB asset any platform other than Windows.")
797     Возвращает nullptr
```

<a id="sym-1103162"></a>

## USparseVolumeTextureFactory::ImportInternal::__anonf049346b0302

Source/Editor/SparseVolumeTexture/Private/SparseVolumeTextureFactory.cpp, строка 483 · function

```
USparseVolumeTextureFactory::ImportInternal::__anonf049346b0302(const FOpenVDBImportOptions& ImportOptions, const TArray<FOpenVDBGridInfo>& GridInfoArray, FIntVector3& VolumeBoundsMin, FIntVector3& VolumeBoundsMax)
```

Лямбда AST · строки 483–501

```
482 Захват лямбды — []
484 Перебор — for (const FOpenVDBSparseVolumeAttributesDesc& Attributes : ImportOptions.Attributes)
486   Перебор — for (const FOpenVDBSparseVolumeComponentMapping& Mapping : Attributes.Mappings)
488     Если (Mapping.SourceGridIndex != INDEX_NONE)
490       Объявляет — const FOpenVDBGridInfo& GridInfo = GridInfoArray[Mapping.SourceGridIndex];
491       Записывает в VolumeBoundsMin.X значение FMath::Min(VolumeBoundsMin.X, GridInfo.VolumeActiveAABBMin.X)
492       Записывает в VolumeBoundsMin.Y значение FMath::Min(VolumeBoundsMin.Y, GridInfo.VolumeActiveAABBMin.Y)
493       Записывает в VolumeBoundsMin.Z значение FMath::Min(VolumeBoundsMin.Z, GridInfo.VolumeActiveAABBMin.Z)
495       Записывает в VolumeBoundsMax.X значение FMath::Max(VolumeBoundsMax.X, GridInfo.VolumeActiveAABBMax.X)
496       Записывает в VolumeBoundsMax.Y значение FMath::Max(VolumeBoundsMax.Y, GridInfo.VolumeActiveAABBMax.Y)
497       Записывает в VolumeBoundsMax.Z значение FMath::Max(VolumeBoundsMax.Z, GridInfo.VolumeActiveAABBMax.Z)
```

<a id="sym-1103163"></a>

## USparseVolumeTextureFactory::ImportInternal::__anonf049346b0402

Source/Editor/SparseVolumeTexture/Private/SparseVolumeTextureFactory.cpp, строка 569 · function

```
USparseVolumeTextureFactory::ImportInternal::__anonf049346b0402(int32 FrameIdx)
```

Лямбда AST · строки 569–624

```
568 Захват лямбды — [&bErrored, &VolumeBoundsMutex, &VolumeBoundsMin, &VolumeBoundsMax, &ExpandVolumeBounds, &PreviewData, &ImportOptions]
570 Если (bErrored.load())
572   Завершает вызов без значения
576 Объявляет — const FString& FrameFilename = PreviewData.SequenceFilenames[FrameIdx];
577 Объявляет — TArray64<uint8> LoadedFrameFile;
578 Если (!FFileHelper::LoadFileToArray(LoadedFrameFile, *FrameFilename))
580   Вызывает UE_LOGF(LogSparseVolumeTextureFactory, Error, "OpenVDB file could not be loaded: %ls", *FrameFilename)
581   Вызывает bErrored.store(true)
582   Завершает вызов без значения
585 Объявляет — TArray<FOpenVDBGridInfo> FrameGridInfo;
586 Если (!GetOpenVDBGridInfo(LoadedFrameFile, true, &FrameGridInfo))
588   Вызывает UE_LOGF(LogSparseVolumeTextureFactory, Error, "Failed to read OpenVDB file: %ls", *FrameFilename)
589   Вызывает bErrored.store(true)
590   Завершает вызов без значения
594 Перебор — for (const FOpenVDBSparseVolumeAttributesDesc& AttributesDesc : ImportOptions.Attributes)
596   Перебор — for (const FOpenVDBSparseVolumeComponentMapping& Mapping : AttributesDesc.Mappings)
598     Объявляет — const uint32 SourceGridIndex = Mapping.SourceGridIndex;
599     Если (SourceGridIndex != INDEX_NONE)
601       Если ((int32)SourceGridIndex >= FrameGridInfo.Num())
603         Вызывает UE_LOGF(LogSparseVolumeTextureFactory, Error, "OpenVDB file is incompatible with other frames in the sequence: %ls", *FrameFilename)
604         Вызывает bErrored.store(true)
605         Завершает вызов без значения
607       Объявляет — const FOpenVDBGridInfo& OrigSourceGrid = PreviewData.GridInfo[SourceGridIndex];
608       Объявляет — const FOpenVDBGridInfo& FrameSourceGrid = FrameGridInfo[SourceGridIndex];
609       Если (OrigSourceGrid.Type != FrameSourceGrid.Type || OrigSourceGrid.Name != FrameSourceGrid.Name)
611         Вызывает UE_LOGF(LogSparseVolumeTextureFactory, Error, "OpenVDB file is incompatible with other frames in the sequence: %ls", *FrameFilename)
612         Вызывает bErrored.store(true)
613         Завершает вызов без значения
621 Объявляет — std::lock_guard<std::mutex> Lock(VolumeBoundsMutex);
622 Вызывает ExpandVolumeBounds(ImportOptions, FrameGridInfo, VolumeBoundsMin, VolumeBoundsMax)
```

<a id="sym-1103164"></a>

## USparseVolumeTextureFactory::ImportInternal::FScopedIncrementer::FScopedIncrementer

Source/Editor/SparseVolumeTexture/Private/SparseVolumeTextureFactory.cpp, строка 646 · function

```
USparseVolumeTextureFactory::ImportInternal::FScopedIncrementer::FScopedIncrementer(std::atomic_int & InCounter,int32 InMaxValue,FEvent * InEvent)
```

AST · строки 646–647

```
647 Инициализирует — : Counter(InCounter), MaxValue(InMaxValue), Event(InEvent)
647 Пустое тело функции.
```

<a id="sym-1103165"></a>

## USparseVolumeTextureFactory::ImportInternal::FScopedIncrementer::~FScopedIncrementer

Source/Editor/SparseVolumeTexture/Private/SparseVolumeTextureFactory.cpp, строка 648 · function

```
USparseVolumeTextureFactory::ImportInternal::FScopedIncrementer::~FScopedIncrementer()
```

AST · строки 648–654

```
650 Если ((Counter.fetch_add(1) + 1) == MaxValue)
652   Вызывает Event->Trigger()
```

<a id="sym-1103166"></a>

## USparseVolumeTextureFactory::ImportInternal::__anonf049346b0502

Source/Editor/SparseVolumeTexture/Private/SparseVolumeTextureFactory.cpp, строка 660 · function

```
USparseVolumeTextureFactory::ImportInternal::__anonf049346b0502()
```

Лямбда AST · строки 660–698

```
658 Захват лямбды — [FrameIdx, NumFrames, &PreviewData, &ImportOptions, &UncookedFramesData, &FrameTransforms, AllTasksFinishedEvent, &bErrored, &bCanceled, &FinishedTasksCounter, &ProcessedFramesCounter, &VolumeBoundsMin, &AdditionalFrameTransform]
662 Объявляет — FScopedIncrementer Incremeter(FinishedTasksCounter, NumFrames, AllTasksFinishedEvent);
664 Если (bErrored.load() || bCanceled.load())
666   Завершает вызов без значения
669 Объявляет — const FString& FrameFilename = PreviewData.SequenceFilenames[FrameIdx];
671 Вызывает UE_LOGF(LogSparseVolumeTextureFactory, Display, "Loading OpenVDB sequence frame #%i %ls.", FrameIdx, *FrameFilename)
674 Объявляет — TArray64<uint8> LoadedFrameFile;
675 Если (!FFileHelper::LoadFileToArray(LoadedFrameFile, *FrameFilename))
677   Вызывает UE_LOGF(LogSparseVolumeTextureFactory, Error, "OpenVDB file could not be loaded: %ls", *FrameFilename)
678   Вызывает bErrored.store(true)
679   Завершает вызов без значения
682 Объявляет — UE::SVT::FTextureData TextureData{};
683 Объявляет — FTransform FrameTransform = FTransform::Identity;
684 Объявляет — const bool bConversionSuccess = ConvertOpenVDBToSparseVolumeTexture(LoadedFrameFile, ImportOptions, VolumeBoundsMin, TextureData, FrameTransform);
686 Если (!bConversionSuccess)
688   Вызывает UE_LOGF(LogSparseVolumeTextureFactory, Error, "Failed to convert OpenVDB file to SparseVolumeTexture: %ls", *FrameFilename)
689   Вызывает bErrored.store(true)
690   Завершает вызов без значения
693 Записывает в UncookedFramesData[FrameIdx] значение MoveTemp(TextureData)
694 Записывает в FrameTransforms[FrameIdx] значение FrameTransform * AdditionalFrameTransform
697 Вызывает ProcessedFramesCounter.fetch_add(1)
```

<a id="sym-1103167"></a>

## IMPLEMENT_MODULE

Source/Editor/SparseVolumeTexture/Private/SparseVolumeTextureModule.cpp, строка 9 · prototype

```
IMPLEMENT_MODULE(FSparseVolumeTextureModule,SparseVolumeTexture)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1103168"></a>

## RegisterOpenVDBGrid

Source/Editor/SparseVolumeTexture/Private/SparseVolumeTextureModule.cpp, строка 12 · function

```
void RegisterOpenVDBGrid()
```

AST · строки 12–18

```
14 Если (!T::isRegistered())
16   Вызывает T::registerGrid()
```

<a id="sym-1103169"></a>

## FSparseVolumeTextureModule::StartupModule

Source/Editor/SparseVolumeTexture/Private/SparseVolumeTextureModule.cpp, строка 20 · function

```
void FSparseVolumeTextureModule::StartupModule()
```

AST · строки 20–39

```
22 Ветка препроцессора — #if OPENVDB_AVAILABLE
24   Вызывает openvdb::initialize()
26   Вызывает RegisterOpenVDBGrid<FOpenVDBHalf1Grid>()
27   Вызывает RegisterOpenVDBGrid<FOpenVDBHalf2Grid>()
28   Вызывает RegisterOpenVDBGrid<FOpenVDBHalf3Grid>()
29   Вызывает RegisterOpenVDBGrid<FOpenVDBHalf4Grid>()
30   Вызывает RegisterOpenVDBGrid<FOpenVDBFloat1Grid>()
31   Вызывает RegisterOpenVDBGrid<FOpenVDBFloat2Grid>()
32   Вызывает RegisterOpenVDBGrid<FOpenVDBFloat3Grid>()
33   Вызывает RegisterOpenVDBGrid<FOpenVDBFloat4Grid>()
34   Вызывает RegisterOpenVDBGrid<FOpenVDBDouble1Grid>()
35   Вызывает RegisterOpenVDBGrid<FOpenVDBDouble2Grid>()
36   Вызывает RegisterOpenVDBGrid<FOpenVDBDouble3Grid>()
37   Вызывает RegisterOpenVDBGrid<FOpenVDBDouble4Grid>()
```

<a id="sym-1103170"></a>

## FSparseVolumeTextureModule::ShutdownModule

Source/Editor/SparseVolumeTexture/Private/SparseVolumeTextureModule.cpp, строка 41 · function

```
void FSparseVolumeTextureModule::ShutdownModule()
```

AST · строки 41–43

```
42 Пустое тело функции.
```

<a id="sym-1103171"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Editor/SparseVolumeTexture/Private/SparseVolumeTextureOpenVDBUtility.cpp, строка 15 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogSparseVolumeTextureOpenVDBUtility,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1103172"></a>

## __anoncfd81ed50111::FArrayUint8StreamBuf::FArrayUint8StreamBuf

Source/Editor/SparseVolumeTexture/Private/SparseVolumeTextureOpenVDBUtility.cpp, строка 27 · function

```
__anoncfd81ed50111::FArrayUint8StreamBuf::FArrayUint8StreamBuf(TArray64<uint8> & Array)
```

AST · строки 27–34

```
29 Объявляет — char* Data = (char*)Array.GetData();
30 Объявляет — size_t Num = Array.Num();
31 Записывает в FileBegin значение Data
32 Записывает в FileEnd значение Data + Num
33 Записывает в FileRead значение Data
```

<a id="sym-1103173"></a>

## __anoncfd81ed50111::FArrayUint8StreamBuf::UpdatePointers

Source/Editor/SparseVolumeTexture/Private/SparseVolumeTextureOpenVDBUtility.cpp, строка 38 · function

```
bool __anoncfd81ed50111::FArrayUint8StreamBuf::UpdatePointers()
```

AST · строки 38–47

```
40 Записывает в StreamBegin значение FileRead
41 Записывает в StreamEnd значение FMath::Min(FileEnd, StreamBegin + ChunkSize)
42 Записывает в StreamRead значение StreamBegin
43 Записывает в FileRead значение StreamRead
44 Вызывает setg(StreamBegin, StreamRead, StreamEnd)
45 Объявляет — const bool bHasBytesToRead = StreamBegin < StreamEnd;
46 Возвращает bHasBytesToRead
```

<a id="sym-1103174"></a>

## __anoncfd81ed50111::FArrayUint8StreamBuf::xsgetn

Source/Editor/SparseVolumeTexture/Private/SparseVolumeTextureOpenVDBUtility.cpp, строка 51 · function

```
std::streamsize __anoncfd81ed50111::FArrayUint8StreamBuf::xsgetn(char * s,std::streamsize n)
```

AST · строки 51–73

```
53 Цикл — for (std::streamsize ReadBytes = 0; ReadBytes < n;)
56   Если (gptr() == egptr() && !UpdatePointers())
58     Вызывает check(gptr() == FileEnd)
59     Возвращает ReadBytes
62   Объявляет — const std::streamsize Available = FMath::Min(n - ReadBytes, static_cast<std::streamsize>(egptr() - gptr()));
63   Вызывает memcpy(s, gptr(), Available)
65   Обновляет s операцией += с Available
66   Обновляет ReadBytes операцией += с Available
67   Записывает в StreamRead значение gptr() + Available
68   Записывает в FileRead значение StreamRead
70   Вызывает setg(StreamBegin, StreamRead, StreamEnd)
72 Возвращает n
```

<a id="sym-1103175"></a>

## __anoncfd81ed50111::FArrayUint8StreamBuf::underflow

Source/Editor/SparseVolumeTexture/Private/SparseVolumeTextureOpenVDBUtility.cpp, строка 77 · function

```
int_type __anoncfd81ed50111::FArrayUint8StreamBuf::underflow()
```

AST · строки 77–80

```
79 Возвращает (gptr() == egptr() && !UpdatePointers()) ? traits_type::eof() : *gptr()
```

<a id="sym-1103176"></a>

## GetOpenVDBGridInfo

Source/Editor/SparseVolumeTexture/Private/SparseVolumeTextureOpenVDBUtility.cpp, строка 93 · function

```
FOpenVDBGridInfo GetOpenVDBGridInfo(openvdb::GridBase::Ptr Grid,uint32 GridIndex,bool bCreateStrings)
```

AST · строки 93–195

```
95 Объявляет — openvdb::CoordBBox VolumeActiveAABB = Grid->evalActiveVoxelBoundingBox();
96 Объявляет — openvdb::Coord VolumeActiveDim = Grid->evalActiveVoxelDim();
97 Объявляет — openvdb::math::MapBase::ConstPtr MapBase = Grid->constTransform().baseMap();
98 Объявляет — openvdb::Vec3d VoxelSize = MapBase->voxelSize();
99 Объявляет — openvdb::Mat4d GridTransformVDB = MapBase->getAffineMap()->getConstMat4();
101 Объявляет — FOpenVDBGridInfo GridInfo;
102 Записывает в GridInfo.Index значение GridIndex
103 Записывает в GridInfo.NumComponents значение 0
104 Записывает в GridInfo.Type значение EOpenVDBGridType::Unknown
105 Записывает в GridInfo.VolumeActiveAABBMin значение FIntVector3(VolumeActiveAABB.min().x(), VolumeActiveAABB.min().y(), VolumeActiveAABB.min().z())
106 Записывает в GridInfo.VolumeActiveAABBMax значение FIntVector3(VolumeActiveAABB.max().x() + 1, VolumeActiveAABB.max().y() + 1, VolumeActiveAABB.max().z() + 1)
107 Записывает в GridInfo.VolumeActiveDim значение FIntVector3(VolumeActiveDim.x(), VolumeActiveDim.y(), VolumeActiveDim.z())
108 Записывает в GridInfo.bIsInWorldSpace значение Grid->isInWorldSpace()
110 Объявляет — FMatrix TransformMatrix;
111 Цикл — for (int i = 0; i < 4; ++i)
113   Цикл — for (int j = 0; j < 4; ++j)
115     Записывает в TransformMatrix.M[i][j] значение GridTransformVDB[i][j]
118 Записывает в GridInfo.Transform значение FTransform(TransformMatrix)
121 Если (Grid->isType<FOpenVDBHalf1Grid>())
123   Записывает в GridInfo.NumComponents значение 1
124   Записывает в GridInfo.Type значение EOpenVDBGridType::Half
126 Иначе
126   Если (Grid->isType<FOpenVDBHalf2Grid>())
128     Записывает в GridInfo.NumComponents значение 2
129     Записывает в GridInfo.Type значение EOpenVDBGridType::Half2
131   Иначе
131     Если (Grid->isType<FOpenVDBHalf3Grid>())
133       Записывает в GridInfo.NumComponents значение 3
134       Записывает в GridInfo.Type значение EOpenVDBGridType::Half3
136     Иначе
136       Если (Grid->isType<FOpenVDBHalf4Grid>())
138         Записывает в GridInfo.NumComponents значение 4
139         Записывает в GridInfo.Type значение EOpenVDBGridType::Half4
141       Иначе
141         Если (Grid->isType<FOpenVDBFloat1Grid>())
143           Записывает в GridInfo.NumComponents значение 1
144           Записывает в GridInfo.Type значение EOpenVDBGridType::Float
146         Иначе
146           Если (Grid->isType<FOpenVDBFloat2Grid>())
148             Записывает в GridInfo.NumComponents значение 2
149             Записывает в GridInfo.Type значение EOpenVDBGridType::Float2
151           Иначе
151             Если (Grid->isType<FOpenVDBFloat3Grid>())
153               Записывает в GridInfo.NumComponents значение 3
154               Записывает в GridInfo.Type значение EOpenVDBGridType::Float3
156             Иначе
156               Если (Grid->isType<FOpenVDBFloat4Grid>())
158                 Записывает в GridInfo.NumComponents значение 4
159                 Записывает в GridInfo.Type значение EOpenVDBGridType::Float4
161               Иначе
161                 Если (Grid->isType<FOpenVDBDouble1Grid>())
163                   Записывает в GridInfo.NumComponents значение 1
164                   Записывает в GridInfo.Type значение EOpenVDBGridType::Double
166                 Иначе
166                   Если (Grid->isType<FOpenVDBDouble2Grid>())
168                     Записывает в GridInfo.NumComponents значение 2
169                     Записывает в GridInfo.Type значение EOpenVDBGridType::Double2
171                   Иначе
171                     Если (Grid->isType<FOpenVDBDouble3Grid>())
173                       Записывает в GridInfo.NumComponents значение 3
174                       Записывает в GridInfo.Type значение EOpenVDBGridType::Double3
176                     Иначе
176                       Если (Grid->isType<FOpenVDBDouble4Grid>())
178                         Записывает в GridInfo.NumComponents значение 4
179                         Записывает в GridInfo.Type значение EOpenVDBGridType::Double4
182 Если (bCreateStrings)
184   Записывает в GridInfo.Name значение Grid->getName().c_str()
186   Объявляет — FStringFormatOrderedArguments FormatArgs;
187   Вызывает FormatArgs.Add(GridInfo.Index)
188   Вызывает FormatArgs.Add(OpenVDBGridTypeToString(GridInfo.Type))
189   Вызывает FormatArgs.Add(GridInfo.Name)
191   Записывает в GridInfo.DisplayString значение FString::Format(TEXT("{0}. Type: {1}, Name: \"{2}\""), FormatArgs)
194 Возвращает GridInfo
```

<a id="sym-1103177"></a>

## IsOpenVDBGridValid

Source/Editor/SparseVolumeTexture/Private/SparseVolumeTextureOpenVDBUtility.cpp, строка 199 · function

```
bool IsOpenVDBGridValid(const FOpenVDBGridInfo & GridInfo,const FString & Filename)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 199–202

```
201 Возвращает true
```

<a id="sym-1103178"></a>

## GetOpenVDBGridInfo

Source/Editor/SparseVolumeTexture/Private/SparseVolumeTextureOpenVDBUtility.cpp, строка 204 · function

```
bool GetOpenVDBGridInfo(TArray64<uint8> & SourceFile,bool bCreateStrings,TArray<FOpenVDBGridInfo> * OutGridInfo)
```

AST · строки 204–235

```
206 Ветка препроцессора — #if OPENVDB_AVAILABLE
207   Объявляет — FArrayUint8StreamBuf StreamBuf(SourceFile);
208   Объявляет — std::istream IStream(&StreamBuf);
209   Объявляет — openvdb::io::Stream Stream;
210   Защищённый блок — try
212     Записывает в Stream значение openvdb::io::Stream(IStream, false /*delayLoad*/)
214     Обработчик исключения — catch (const openvdb::Exception& Exception)
216       Вызывает UE_LOGF(LogSparseVolumeTextureOpenVDBUtility, Error, "Failed to read file due to exception: %ls", *FString(Exception.what()))
217       Возвращает false
220   Объявляет — openvdb::GridPtrVecPtr Grids = Stream.getGrids();
222   Вызывает OutGridInfo->Empty(Grids->size())
224   Объявляет — uint32 GridIndex = 0;
225   Перебор — for (openvdb::GridBase::Ptr& Grid : *Grids)
227     Вызывает OutGridInfo->Add(GetOpenVDBGridInfo(Grid, GridIndex, bCreateStrings))
228     Операция — ++GridIndex
231   Возвращает true
232   Ветка препроцессора — #else
233     Возвращает false
```

<a id="sym-1103179"></a>

## GetMultiComponentFormat

Source/Editor/SparseVolumeTexture/Private/SparseVolumeTextureOpenVDBUtility.cpp, строка 237 · function

```
EPixelFormat GetMultiComponentFormat(ESparseVolumeAttributesFormat Format,uint32 NumComponents)
```

AST · строки 237–276

```
239 Выбор ветви — switch (Format)
241   Ветка ESparseVolumeAttributesFormat::Unorm8
243     Выбор ветви — switch (NumComponents)
245       Ветка 1
245         Возвращает PF_R8
246       Ветка 2
246         Возвращает PF_R8G8
247       Ветка 3
248       Ветка 4
248         Возвращает PF_R8G8B8A8
250     Выходит из ближайшего цикла или switch — break;
252   Ветка ESparseVolumeAttributesFormat::Float16
254     Выбор ветви — switch (NumComponents)
256       Ветка 1
256         Возвращает PF_R16F
257       Ветка 2
257         Возвращает PF_G16R16F
258       Ветка 3
259       Ветка 4
259         Возвращает PF_FloatRGBA
261     Выходит из ближайшего цикла или switch — break;
263   Ветка ESparseVolumeAttributesFormat::Float32
265     Выбор ветви — switch (NumComponents)
267       Ветка 1
267         Возвращает PF_R32_FLOAT
268       Ветка 2
268         Возвращает PF_G32R32F
269       Ветка 3
270       Ветка 4
270         Возвращает PF_A32B32G32R32F
272     Выходит из ближайшего цикла или switch — break;
275 Возвращает PF_Unknown
```

<a id="sym-1103180"></a>

## FSparseVolumeTextureDataProviderOpenVDB::Initialize

Source/Editor/SparseVolumeTexture/Private/SparseVolumeTextureOpenVDBUtility.cpp, строка 285 · function

```
bool FSparseVolumeTextureDataProviderOpenVDB::Initialize(TArray64<uint8> & SourceFile,const FOpenVDBImportOptions & ImportOptions,const FIntVector3 & InVolumeBoundsMin)
```

AST · строки 285–432

```
287 Записывает в Attributes значение ImportOptions.Attributes
288 Записывает в VolumeBoundsMin значение InVolumeBoundsMin
291 Объявляет — EPixelFormat MultiCompFormat[NumAttributesDescs] = {};
292 Объявляет — bool bNormalizedFormat[NumAttributesDescs] = {};
293 Объявляет — bool bHasValidSourceGrids[NumAttributesDescs] = {};
294 Объявляет — bool bAnySourceGridIndicesValid = false;
296 Цикл — for (int32 AttributesIdx = 0; AttributesIdx < NumAttributesDescs; ++AttributesIdx)
298   Объявляет — int32 NumRequiredComponents = 0;
299   Цикл — for (int32 ComponentIdx = 0; ComponentIdx < 4; ++ComponentIdx)
301     Если (Attributes[AttributesIdx].Mappings[ComponentIdx].SourceGridIndex != INDEX_NONE)
303       Вызывает check(Attributes[AttributesIdx].Mappings[ComponentIdx].SourceComponentIndex != INDEX_NONE)
304       Записывает в NumRequiredComponents значение FMath::Max(ComponentIdx + 1, NumRequiredComponents)
305       Записывает в bHasValidSourceGrids[AttributesIdx] значение true
306       Записывает в bAnySourceGridIndicesValid значение true
310   Если (bHasValidSourceGrids[AttributesIdx])
312     Записывает в NumComponents[AttributesIdx] значение NumRequiredComponents == 3 ? 4 : NumRequiredComponents
313     Записывает в bNormalizedFormat[AttributesIdx] значение Attributes[AttributesIdx].Format == ESparseVolumeAttributesFormat::Unorm8
314     Записывает в MultiCompFormat[AttributesIdx] значение GetMultiComponentFormat(Attributes[AttributesIdx].Format, NumComponents[AttributesIdx])
316     Если (MultiCompFormat[AttributesIdx] == PF_Unknown)
318       Вызывает UE_LOGF(LogSparseVolumeTextureOpenVDBUtility, Warning, "SparseVolumeTexture is set to use an unsupported format: %i", (int32)Attributes[AttributesIdx].Format)
319       Возвращает false
325 Если (!bAnySourceGridIndicesValid)
327   Вызывает UE_LOGF(LogSparseVolumeTextureOpenVDBUtility, Warning, "SparseVolumeTexture has all components set to <None>, so there is nothing to import.")
328   Возвращает false
332 Объявляет — FArrayUint8StreamBuf StreamBuf(SourceFile);
333 Объявляет — std::istream IStream(&StreamBuf);
334 Объявляет — openvdb::io::Stream Stream;
335 Защищённый блок — try
337   Записывает в Stream значение openvdb::io::Stream(IStream, false /*delayLoad*/)
339   Обработчик исключения — catch (const openvdb::Exception& Exception)
341     Вызывает UE_LOGF(LogSparseVolumeTextureOpenVDBUtility, Error, "Failed to read file due to exception: %ls", *FString(Exception.what()))
342     Возвращает false
346 Объявляет — openvdb::GridPtrVecPtr Grids = Stream.getGrids();
347 Объявляет — const size_t NumSourceGrids = Grids ? Grids->size() : 0;
348 Перебор — for (const FOpenVDBSparseVolumeAttributesDesc& AttributesDesc : Attributes)
350   Перебор — for (const FOpenVDBSparseVolumeComponentMapping& Mapping : AttributesDesc.Mappings)
352     Объявляет — const int32 SourceGridIndex = Mapping.SourceGridIndex;
353     Если (SourceGridIndex != INDEX_NONE && SourceGridIndex >= (int32)NumSourceGrids)
355       Вызывает UE_LOGF(LogSparseVolumeTextureOpenVDBUtility, Warning, "SparseVolumeTexture has invalid index into the array of grids in the source file: %i", SourceGridIndex)
356       Возвращает false
361 Записывает в SVTCreateInfo.AttributesFormats[0] значение MultiCompFormat[0]
362 Записывает в SVTCreateInfo.AttributesFormats[1] значение MultiCompFormat[1]
364 Объявляет — FIntVector3 SmallestAABBMin = FIntVector3(INT32_MAX);
365 Объявляет — FIntVector3 LargestAABBMax = FIntVector3(INT32_MIN);
366 Объявляет — TOptional<FTransform> PreviousGridTransform;
369 Вызывает UniqueGridAdapters.SetNum((int32)NumSourceGrids)
370 Вызывает GridToComponentMappings.SetNum((int32)NumSourceGrids)
371 Цикл — for (int32 AttributesIdx = 0; AttributesIdx < NumAttributesDescs; ++AttributesIdx)
373   Цикл — for (int32 CompIdx = 0; CompIdx < 4; ++CompIdx)
375     Объявляет — const uint32 SourceGridIndex = Attributes[AttributesIdx].Mappings[CompIdx].SourceGridIndex;
376     Объявляет — const uint32 SourceComponentIndex = Attributes[AttributesIdx].Mappings[CompIdx].SourceComponentIndex;
377     Если (SourceGridIndex == INDEX_NONE)
379       Переходит к следующей итерации — continue;
382     Объявляет — openvdb::GridBase::Ptr GridBase = (*Grids)[SourceGridIndex];
386     Если (UniqueGridAdapters[SourceGridIndex] == nullptr)
388       Записывает в UniqueGridAdapters[SourceGridIndex] значение CreateOpenVDBGridAdapter(GridBase)
389       Если (!UniqueGridAdapters[SourceGridIndex])
391         Возвращает false
395     Объявляет — FOpenVDBGridInfo GridInfo = GetOpenVDBGridInfo(GridBase, 0, false);
396     Если (!IsOpenVDBGridValid(GridInfo, TEXT("")))
398       Возвращает false
401     Записывает в SmallestAABBMin.X значение FMath::Min(SmallestAABBMin.X, GridInfo.VolumeActiveAABBMin.X)
402     Записывает в SmallestAABBMin.Y значение FMath::Min(SmallestAABBMin.Y, GridInfo.VolumeActiveAABBMin.Y)
403     Записывает в SmallestAABBMin.Z значение FMath::Min(SmallestAABBMin.Z, GridInfo.VolumeActiveAABBMin.Z)
404     Записывает в LargestAABBMax.X значение FMath::Max(LargestAABBMax.X, GridInfo.VolumeActiveAABBMax.X)
405     Записывает в LargestAABBMax.Y значение FMath::Max(LargestAABBMax.Y, GridInfo.VolumeActiveAABBMax.Y)
406     Записывает в LargestAABBMax.Z значение FMath::Max(LargestAABBMax.Z, GridInfo.VolumeActiveAABBMax.Z)
408     Если (PreviousGridTransform && !PreviousGridTransform->Equals(GridInfo.Transform))
410       Вызывает UE_LOGF(LogSparseVolumeTextureOpenVDBUtility, Warning, "Frame has multiple grids with different transforms in the same frame! Data will likely not be imported/displayed correctly!")
412     Записывает в PreviousGridTransform значение GridInfo.Transform
414     Записывает в SVTCreateInfo.FallbackValues[AttributesIdx][CompIdx] значение UniqueGridAdapters[SourceGridIndex]->GetBackgroundValue(SourceComponentIndex)
416     Объявляет — FSingleGridToComponentMapping Mapping{};
417     Записывает в Mapping.AttributesIdx значение (int32)AttributesIdx
418     Записывает в Mapping.ComponentIdx значение (int32)CompIdx
419     Записывает в Mapping.GridComponentIdx значение (int32)SourceComponentIndex
420     Вызывает GridToComponentMappings[SourceGridIndex].Add(Mapping)
424 Объявляет — const bool bEmptyBounds = SmallestAABBMin.X >= LargestAABBMax.X || SmallestAABBMin.Y >= LargestAABBMax.Y || SmallestAABBMin.Z >= LargestAABBMax.Z;
425 Записывает в SVTCreateInfo.VirtualVolumeAABBMin значение bEmptyBounds ? FIntVector3(INT32_MAX) : (SmallestAABBMin - VolumeBoundsMin)
426 Записывает в SVTCreateInfo.VirtualVolumeAABBMax значение bEmptyBounds ? FIntVector3(INT32_MIN) : (LargestAABBMax - VolumeBoundsMin)
428 Записывает в FrameTransform значение PreviousGridTransform ? *PreviousGridTransform : FTransform::Identity
429 Вызывает FrameTransform.AddToTranslation(FVector(VolumeBoundsMin) * FrameTransform.GetScale3D())
431 Возвращает true
```

<a id="sym-1103181"></a>

## FSparseVolumeTextureDataProviderOpenVDB::GetCreateInfo

Source/Editor/SparseVolumeTexture/Private/SparseVolumeTextureOpenVDBUtility.cpp, строка 434 · function

```
UE::SVT::FTextureDataCreateInfo FSparseVolumeTextureDataProviderOpenVDB::GetCreateInfo() const
```

AST · строки 434–437

```
436 Возвращает SVTCreateInfo
```

<a id="sym-1103182"></a>

## FSparseVolumeTextureDataProviderOpenVDB::IteratePhysicalSource

Source/Editor/SparseVolumeTexture/Private/SparseVolumeTextureOpenVDBUtility.cpp, строка 439 · function

```
void FSparseVolumeTextureDataProviderOpenVDB::IteratePhysicalSource(TFunctionRef<void (const FIntVector3 & Coord,int32 AttributesIdx,int32 ComponentIdx,float VoxelValue)> OnVisit) const
```

AST · строки 439–458

```
441 Цикл — for (int32 GridIdx = 0; GridIdx < UniqueGridAdapters.Num(); ++GridIdx)
443   Если (!UniqueGridAdapters[GridIdx])
445     Переходит к следующей итерации — continue;
448   Вызывает UniqueGridAdapters[GridIdx]->IteratePhysical( [&](const FIntVector3& Coord, uint32 NumVoxelComponents, float* VoxelValues) { FIntVector3 RemappedCoord = Coord - VolumeBoundsMin; for (const FSingleGridToComponentMapping& Mapping : GridToComponentMappings[GridIdx]) { OnVisit(RemappedCoord, Mapping.AttributesIdx, Mapping.ComponentIdx, VoxelValues[Mapping.GridComponentIdx]); } })
```

<a id="sym-1103183"></a>

## FSparseVolumeTextureDataProviderOpenVDB::IteratePhysicalSource::__anoncfd81ed50202

Source/Editor/SparseVolumeTexture/Private/SparseVolumeTextureOpenVDBUtility.cpp, строка 450 · function

```
FSparseVolumeTextureDataProviderOpenVDB::IteratePhysicalSource::__anoncfd81ed50202(const FIntVector3& Coord, uint32 NumVoxelComponents, float* VoxelValues)
```

Лямбда AST · строки 450–456

```
449 Захват лямбды — [&]
451 Объявляет — FIntVector3 RemappedCoord = Coord - VolumeBoundsMin;
452 Перебор — for (const FSingleGridToComponentMapping& Mapping : GridToComponentMappings[GridIdx])
454   Вызывает OnVisit(RemappedCoord, Mapping.AttributesIdx, Mapping.ComponentIdx, VoxelValues[Mapping.GridComponentIdx])
```

<a id="sym-1103184"></a>

## FSparseVolumeTextureDataProviderOpenVDB::GetFrameTransform

Source/Editor/SparseVolumeTexture/Private/SparseVolumeTextureOpenVDBUtility.cpp, строка 460 · function

```
FTransform FSparseVolumeTextureDataProviderOpenVDB::GetFrameTransform() const
```

AST · строки 460–460

```
460 Возвращает FrameTransform
```

<a id="sym-1103185"></a>

## ConvertOpenVDBToSparseVolumeTexture

Source/Editor/SparseVolumeTexture/Private/SparseVolumeTextureOpenVDBUtility.cpp, строка 483 · function

```
bool ConvertOpenVDBToSparseVolumeTexture(TArray64<uint8> & SourceFile,const FOpenVDBImportOptions & ImportOptions,const FIntVector3 & VolumeBoundsMin,UE::SVT::FTextureData & OutResult,FTransform & OutFrameTransform)
```

AST · строки 483–500

```
485 Ветка препроцессора — #if OPENVDB_AVAILABLE
486   Объявляет — FSparseVolumeTextureDataProviderOpenVDB DataProvider;
487   Если (!DataProvider.Initialize(SourceFile, ImportOptions, VolumeBoundsMin))
489     Возвращает false
491   Если (!OutResult.Create(DataProvider))
493     Возвращает false
495   Записывает в OutFrameTransform значение DataProvider.GetFrameTransform()
496   Возвращает true
497   Ветка препроцессора — #else
498     Возвращает false
```

<a id="sym-1103186"></a>

## OpenVDBGridTypeToString

Source/Editor/SparseVolumeTexture/Private/SparseVolumeTextureOpenVDBUtility.cpp, строка 502 · function

```
const TCHAR * OpenVDBGridTypeToString(EOpenVDBGridType Type)
```

AST · строки 502–533

```
504 Выбор ветви — switch (Type)
506   Ветка EOpenVDBGridType::Half
507     Возвращает TEXT("Half")
508   Ветка EOpenVDBGridType::Half2
509     Возвращает TEXT("Half2")
510   Ветка EOpenVDBGridType::Half3
511     Возвращает TEXT("Half3")
512   Ветка EOpenVDBGridType::Half4
513     Возвращает TEXT("Half4")
514   Ветка EOpenVDBGridType::Float
515     Возвращает TEXT("Float")
516   Ветка EOpenVDBGridType::Float2
517     Возвращает TEXT("Float2")
518   Ветка EOpenVDBGridType::Float3
519     Возвращает TEXT("Float3")
520   Ветка EOpenVDBGridType::Float4
521     Возвращает TEXT("Float4")
522   Ветка EOpenVDBGridType::Double
523     Возвращает TEXT("Double")
524   Ветка EOpenVDBGridType::Double2
525     Возвращает TEXT("Double2")
526   Ветка EOpenVDBGridType::Double3
527     Возвращает TEXT("Double3")
528   Ветка EOpenVDBGridType::Double4
529     Возвращает TEXT("Double4")
530   Ветка default
531     Возвращает TEXT("Unknown")
```

<a id="sym-1103187"></a>

## GetVDBSequenceBaseFileName

Source/Editor/SparseVolumeTexture/Private/SparseVolumeTextureOpenVDBUtility.cpp, строка 535 · function

```
FString GetVDBSequenceBaseFileName(const FString & FileName,bool bDiscardNumbersOnly)
```

AST с фрагментами · строки 535–567

```
537 Объявляет — const FString CleanFileName = FPaths::GetCleanFilename(FileName);
538 Объявляет — int32 NumValidChars = CleanFileName.Len() - 4;
541 Записывает в NumValidChars значение CleanFileName.FindLastCharByPredicate([&](TCHAR Letter){ return !FChar::IsDigit(Letter); }, NumValidChars) + 1
544 Если (!bDiscardNumbersOnly)
546   Записывает в NumValidChars значение CleanFileName.FindLastCharByPredicate([&](TCHAR Letter) { // INVALID_OBJECTNAME_CHARACTERS is defined in NameTypes.h and is a string literal containing all the invalid chars. // The number at the end of a filename in a sequence is often separated by an underscore or other special character, // so when we want to get the base filename for deriving the new asset name, we also discard these characters. // Underscores are not part of the invalid chars string literal, so we append them here to also discard these chars. const TCHAR* InvalidChars = TEXT("_") INVALID_OBJECTNAME_CHARACTERS; while (*InvalidChars) { if (Letter == *InvalidChars) { return false; } ++InvalidChars; } return true; }, NumValidChars) + 1
565 Объявляет — const FString CleanFileNameWithoutSuffix = CleanFileName.Left(NumValidChars);
566 Возвращает CleanFileNameWithoutSuffix
```

<a id="sym-1103188"></a>

## GetVDBSequenceBaseFileName::__anoncfd81ed50302

Source/Editor/SparseVolumeTexture/Private/SparseVolumeTextureOpenVDBUtility.cpp, строка 541 · function

```
GetVDBSequenceBaseFileName::__anoncfd81ed50302(TCHAR Letter)
```

Лямбда AST · строки 541–541

```
541 Захват лямбды — [&]
541 Возвращает !FChar::IsDigit(Letter)
```

<a id="sym-1103189"></a>

## GetVDBSequenceBaseFileName::__anoncfd81ed50402

Source/Editor/SparseVolumeTexture/Private/SparseVolumeTextureOpenVDBUtility.cpp, строка 547 · function

```
GetVDBSequenceBaseFileName::__anoncfd81ed50402(TCHAR Letter)
```

Лямбда AST с фрагментами · строки 547–562

```
546 Захват лямбды — [&]
552 Объявляет — const TCHAR* InvalidChars = TEXT("_") INVALID_OBJECTNAME_CHARACTERS;
553 Цикл с условием — while (*InvalidChars)
555   Если (Letter == *InvalidChars)
557     Возвращает false
559   Операция — ++InvalidChars
561 Возвращает true
```

<a id="sym-1103190"></a>

## FindOpenVDBSequenceFileNames

Source/Editor/SparseVolumeTexture/Private/SparseVolumeTextureOpenVDBUtility.cpp, строка 569 · function

```
TArray<FString> FindOpenVDBSequenceFileNames(const FString & Filename)
```

AST · строки 569–660

```
571 Объявляет — TArray<FString> SequenceFilenames;
574 Объявляет — const bool bIsFilePotentiallyPartOfASequence = FChar::IsDigit(Filename[Filename.Len() - 5]);
576 Если (!bIsFilePotentiallyPartOfASequence)
578   Вызывает SequenceFilenames.Add(Filename)
580 Иначе
582   Объявляет — const FString Path = FPaths::GetPath(Filename);
583   Объявляет — const FString CleanFilename = FPaths::GetCleanFilename(Filename);
584   Объявляет — const FString CleanFilenameWithoutSuffix = GetVDBSequenceBaseFileName(Filename, true /*bDiscardNumbersOnly*/);
587   Объявляет — TArray<FString> PotentialSequenceFilenames;
588   Вызывает IFileManager::Get().FindFiles(PotentialSequenceFilenames, *Path, TEXT("*.vdb"))
589   Записывает в PotentialSequenceFilenames значение PotentialSequenceFilenames.FilterByPredicate([&CleanFilenameWithoutSuffix](const FString& Str) { if (!CleanFilenameWithoutSuffix.IsEmpty()) { // Check for the same base filename return Str.StartsWith(CleanFilenameWithoutSuffix); } else { // Removing the digits at the end of the input file resulted in an empty string, so we are looking for numeric filenames only (excluding the 4 chars file extension) return Str.LeftChop(4).IsNumeric(); } })
603   Объявляет — auto GetFilenameNumberSuffix = [](const FString& Filename) -> int32 { const FString FilenameWithoutExt = Filename.LeftChop(4); const int32 LastNonDigitIndex = FilenameWithoutExt.FindLastCharByPredicate([](TCHAR Letter) { return !FChar::IsDigit(Letter); }) + 1; const FString NumberSuffixStr = FilenameWithoutExt.RightChop(LastNonDigitIndex); int32 Number = INDEX_NONE; if (NumberSuffixStr.IsNumeric()) { TTypeFromString<int32>::FromString(Number, *NumberSuffixStr); } return Number; };
618   Объявляет — int32 LowestIndex = INT32_MAX;
619   Объявляет — int32 HighestIndex = INT32_MIN;
620   Перебор — for (FString& ItemFilename : PotentialSequenceFilenames)
622     Объявляет — const int32 Index = GetFilenameNumberSuffix(ItemFilename);
623     Если (Index == INDEX_NONE)
625       Вызывает ItemFilename.Empty()
626       Переходит к следующей итерации — continue;
628     Записывает в LowestIndex значение FMath::Min(LowestIndex, Index)
629     Записывает в HighestIndex значение FMath::Max(HighestIndex, Index)
632   Вызывает check(HighestIndex >= LowestIndex)
635   Вызывает SequenceFilenames.SetNum(HighestIndex - LowestIndex + 1)
636   Перебор — for (const FString& ItemFilename : PotentialSequenceFilenames)
638     Объявляет — const int32 Index = ItemFilename.IsEmpty() ? INDEX_NONE : GetFilenameNumberSuffix(ItemFilename);
639     Если (Index == INDEX_NONE)
641       Переходит к следующей итерации — continue;
643     Записывает в SequenceFilenames[Index - LowestIndex] значение Path / ItemFilename
647   Цикл — for (int32 i = 0; i < SequenceFilenames.Num(); ++i)
649     Если (SequenceFilenames[i].IsEmpty())
651       Вызывает SequenceFilenames.SetNum(i)
652       Выходит из ближайшего цикла или switch — break;
657 Вызывает check(!SequenceFilenames.IsEmpty())
659 Возвращает SequenceFilenames
```

<a id="sym-1103191"></a>

## FindOpenVDBSequenceFileNames::__anoncfd81ed50502

Source/Editor/SparseVolumeTexture/Private/SparseVolumeTextureOpenVDBUtility.cpp, строка 590 · function

```
FindOpenVDBSequenceFileNames::__anoncfd81ed50502(const FString& Str)
```

Лямбда AST · строки 590–601

```
589 Захват лямбды — [&CleanFilenameWithoutSuffix]
591 Если (!CleanFilenameWithoutSuffix.IsEmpty())
594   Возвращает Str.StartsWith(CleanFilenameWithoutSuffix)
596 Иначе
599   Возвращает Str.LeftChop(4).IsNumeric()
```

<a id="sym-1103192"></a>

## FindOpenVDBSequenceFileNames::__anoncfd81ed50602

Source/Editor/SparseVolumeTexture/Private/SparseVolumeTextureOpenVDBUtility.cpp, строка 604 · function

```
int32 FindOpenVDBSequenceFileNames::__anoncfd81ed50602(const FString& Filename)
```

Лямбда AST · строки 604–615

```
603 Захват лямбды — []
605 Объявляет — const FString FilenameWithoutExt = Filename.LeftChop(4);
606 Объявляет — const int32 LastNonDigitIndex = FilenameWithoutExt.FindLastCharByPredicate([](TCHAR Letter) { return !FChar::IsDigit(Letter); }) + 1;
607 Объявляет — const FString NumberSuffixStr = FilenameWithoutExt.RightChop(LastNonDigitIndex);
609 Объявляет — int32 Number = INDEX_NONE;
610 Если (NumberSuffixStr.IsNumeric())
612   Вызывает TTypeFromString<int32>::FromString(Number, *NumberSuffixStr)
614 Возвращает Number
```

<a id="sym-1103193"></a>

## FindOpenVDBSequenceFileNames::__anoncfd81ed50602::__anoncfd81ed50702

Source/Editor/SparseVolumeTexture/Private/SparseVolumeTextureOpenVDBUtility.cpp, строка 606 · function

```
FindOpenVDBSequenceFileNames::__anoncfd81ed50602::__anoncfd81ed50702(TCHAR Letter)
```

Лямбда AST · строки 606–606

```
606 Захват лямбды — []
606 Возвращает !FChar::IsDigit(Letter)
```

<a id="sym-1103194"></a>

## USparseVolumeTextureFactory::ShouldShowInNewMenu

Source/Editor/SparseVolumeTexture/Public/SparseVolumeTextureFactory.h, строка 25 · prototype

```
bool USparseVolumeTextureFactory::ShouldShowInNewMenu() const
```

[Разбор связанной реализации](symbols-1104.md#sym-1103149)

<a id="sym-1103195"></a>

## USparseVolumeTextureFactory::GetDisplayName

Source/Editor/SparseVolumeTexture/Public/SparseVolumeTextureFactory.h, строка 26 · prototype

```
FText USparseVolumeTextureFactory::GetDisplayName() const
```

[Разбор связанной реализации](symbols-1104.md#sym-1103147)

<a id="sym-1103196"></a>

## USparseVolumeTextureFactory::ConfigureProperties

Source/Editor/SparseVolumeTexture/Public/SparseVolumeTextureFactory.h, строка 27 · prototype

```
bool USparseVolumeTextureFactory::ConfigureProperties()
```

[Разбор связанной реализации](symbols-1104.md#sym-1103148)

<a id="sym-1103197"></a>

## USparseVolumeTextureFactory::FactoryCreateNew

Source/Editor/SparseVolumeTexture/Public/SparseVolumeTextureFactory.h, строка 32 · prototype

```
UObject * USparseVolumeTextureFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103151)

<a id="sym-1103198"></a>

## USparseVolumeTextureFactory::CanCreateNew

Source/Editor/SparseVolumeTexture/Public/SparseVolumeTextureFactory.h, строка 34 · prototype

```
bool USparseVolumeTextureFactory::CanCreateNew() const
```

[Разбор связанной реализации](symbols-1104.md#sym-1103150)

<a id="sym-1103199"></a>

## USparseVolumeTextureFactory::FactoryCreateFile

Source/Editor/SparseVolumeTexture/Public/SparseVolumeTextureFactory.h, строка 39 · prototype

```
UObject * USparseVolumeTextureFactory::FactoryCreateFile(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,const FString & Filename,const TCHAR * Parms,FFeedbackContext * Warn,bool & bOutOperationCanceled)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103156)

<a id="sym-1103200"></a>

## USparseVolumeTextureFactory::CleanUp

Source/Editor/SparseVolumeTexture/Public/SparseVolumeTextureFactory.h, строка 42 · prototype

```
void USparseVolumeTextureFactory::CleanUp()
```

[Разбор связанной реализации](symbols-1104.md#sym-1103155)

<a id="sym-1103201"></a>

## USparseVolumeTextureFactory::FactoryCanImport

Source/Editor/SparseVolumeTexture/Public/SparseVolumeTextureFactory.h, строка 43 · prototype

```
bool USparseVolumeTextureFactory::FactoryCanImport(const FString & Filename)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103154)

<a id="sym-1103202"></a>

## USparseVolumeTextureFactory::DoesSupportClass

Source/Editor/SparseVolumeTexture/Public/SparseVolumeTextureFactory.h, строка 44 · prototype

```
bool USparseVolumeTextureFactory::DoesSupportClass(UClass * Class)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103152)

<a id="sym-1103203"></a>

## USparseVolumeTextureFactory::ResolveSupportedClass

Source/Editor/SparseVolumeTexture/Public/SparseVolumeTextureFactory.h, строка 45 · prototype

```
UClass * USparseVolumeTextureFactory::ResolveSupportedClass()
```

[Разбор связанной реализации](symbols-1104.md#sym-1103153)

<a id="sym-1103204"></a>

## USparseVolumeTextureFactory::CanReimport

Source/Editor/SparseVolumeTexture/Public/SparseVolumeTextureFactory.h, строка 50 · prototype

```
bool USparseVolumeTextureFactory::CanReimport(UObject * Obj,TArray<FString> & OutFilenames)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103157)

Комментарий исходника

```
~ Begin FReimportHandler Interface
```

<a id="sym-1103205"></a>

## USparseVolumeTextureFactory::SetReimportPaths

Source/Editor/SparseVolumeTexture/Public/SparseVolumeTextureFactory.h, строка 51 · prototype

```
void USparseVolumeTextureFactory::SetReimportPaths(UObject * Obj,const TArray<FString> & NewReimportPaths)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103158)

<a id="sym-1103206"></a>

## USparseVolumeTextureFactory::Reimport

Source/Editor/SparseVolumeTexture/Public/SparseVolumeTextureFactory.h, строка 52 · prototype

```
EReimportResult::Type USparseVolumeTextureFactory::Reimport(UObject * Obj)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103159)

<a id="sym-1103207"></a>

## USparseVolumeTextureFactory::ImportWithTransform

Source/Editor/SparseVolumeTexture/Public/SparseVolumeTextureFactory.h, строка 55 · prototype

```
UObject * USparseVolumeTextureFactory::ImportWithTransform(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,const FString & Filename,const TCHAR * Parms,bool & bOutOperationCanceled,const FTransform & AdditionalFrameTransform)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103160)

<a id="sym-1103208"></a>

## USparseVolumeTextureFactory::ImportInternal

Source/Editor/SparseVolumeTexture/Public/SparseVolumeTextureFactory.h, строка 61 · prototype

```
UObject * USparseVolumeTextureFactory::ImportInternal(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,const FString & Filename,const TCHAR * Parms,bool & bOutOperationCanceled,bool bIsReimport,const FTransform & AdditionalFrameTransform=FTransform::Identity)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103161)

<a id="sym-1103209"></a>

## LoadOpenVDBPreviewData

Source/Editor/SparseVolumeTexture/Public/SparseVolumeTextureFactory.h, строка 64 · prototype

```
bool LoadOpenVDBPreviewData(const FString & Filename,FOpenVDBPreviewData * OutPreviewData)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103143)

<a id="sym-1103210"></a>

## FSparseVolumeTextureModule::GetSparseVolumeTextureModule

Source/Editor/SparseVolumeTexture/Public/SparseVolumeTextureModule.h, строка 17 · function

```
FSparseVolumeTextureModule & FSparseVolumeTextureModule::GetSparseVolumeTextureModule()
```

Границы Ctags · строки 17–22

```
19 Объявляет — static const FName ModuleName = TEXT("SparseVolumeTexture");
20 Объявляет — auto& ModuleInterface = FModuleManager::LoadModuleChecked<FSparseVolumeTextureModule>(ModuleName);
21 Возвращает ModuleInterface
```

<a id="sym-1103211"></a>

## FSparseVolumeTextureModule::StartupModule

Source/Editor/SparseVolumeTexture/Public/SparseVolumeTextureModule.h, строка 29 · prototype

```
void FSparseVolumeTextureModule::StartupModule()
```

[Разбор связанной реализации](symbols-1104.md#sym-1103169)

Комментарий исходника

```
Called right after the module DLL has been loaded and the module object has been created
```

<a id="sym-1103212"></a>

## FSparseVolumeTextureModule::ShutdownModule

Source/Editor/SparseVolumeTexture/Public/SparseVolumeTextureModule.h, строка 34 · prototype

```
void FSparseVolumeTextureModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-1104.md#sym-1103170)

Комментарий исходника

```
Called before the module is unloaded, right before the module object is destroyed.
```

<a id="sym-1103213"></a>

## IsOpenVDBGridValid

Source/Editor/SparseVolumeTexture/Public/SparseVolumeTextureOpenVDBUtility.h, строка 27 · prototype

```
bool IsOpenVDBGridValid(const FOpenVDBGridInfo & GridInfo,const FString & Filename)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103177)

<a id="sym-1103214"></a>

## GetOpenVDBGridInfo

Source/Editor/SparseVolumeTexture/Public/SparseVolumeTextureOpenVDBUtility.h, строка 29 · prototype

```
bool GetOpenVDBGridInfo(TArray64<uint8> & SourceFile,bool bCreateStrings,TArray<FOpenVDBGridInfo> * OutGridInfo)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103178)

<a id="sym-1103215"></a>

## ConvertOpenVDBToSparseVolumeTexture

Source/Editor/SparseVolumeTexture/Public/SparseVolumeTextureOpenVDBUtility.h, строка 31 · prototype

```
bool ConvertOpenVDBToSparseVolumeTexture(TArray64<uint8> & SourceFile,const struct FOpenVDBImportOptions & ImportOptions,const FIntVector3 & VolumeBoundsMin,UE::SVT::FTextureData & OutResult,FTransform & OutFrameTransform)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103185)

<a id="sym-1103216"></a>

## OpenVDBGridTypeToString

Source/Editor/SparseVolumeTexture/Public/SparseVolumeTextureOpenVDBUtility.h, строка 33 · prototype

```
const TCHAR * OpenVDBGridTypeToString(EOpenVDBGridType Type)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103186)

<a id="sym-1103217"></a>

## GetVDBSequenceBaseFileName

Source/Editor/SparseVolumeTexture/Public/SparseVolumeTextureOpenVDBUtility.h, строка 35 · prototype

```
FString GetVDBSequenceBaseFileName(const FString & FileName,bool bDiscardNumbersOnly)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103187)

<a id="sym-1103218"></a>

## FindOpenVDBSequenceFileNames

Source/Editor/SparseVolumeTexture/Public/SparseVolumeTextureOpenVDBUtility.h, строка 37 · prototype

```
TArray<FString> FindOpenVDBSequenceFileNames(const FString & Filename)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103190)

<a id="sym-1103219"></a>

## SStaticMeshEditorViewport::Construct

Source/Editor/StaticMeshEditor/Private/SStaticMeshEditorViewport.cpp, строка 55 · function

```
void SStaticMeshEditorViewport::Construct(const FArguments & InArgs)
```

AST · строки 55–101

```
59 Записывает в StaticMeshEditorPtr значение InArgs._StaticMeshEditor
61 Объявляет — TSharedPtr<IStaticMeshEditor> PinnedEditor = StaticMeshEditorPtr.Pin();
62 Записывает в StaticMesh значение PinnedEditor.IsValid() ? PinnedEditor->GetStaticMesh() : nullptr
64 Если (StaticMesh)
66   Вызывает PreviewScene->SetFloorOffset(static_cast<float>( -StaticMesh->GetExtendedBounds().Origin.Z + StaticMesh->GetExtendedBounds().BoxExtent.Z ))
70 Объявляет — UWorld* World = PreviewScene->GetWorld();
71 Если (World != nullptr && GWorld != nullptr && GWorld->Scene != nullptr)
73   Вызывает World->ShaderPlatformChanged(GWorld->Scene->GetShaderPlatform())
76 Объявляет — UEditorEngine* Editor = CastChecked<UEditorEngine>(GEngine);
77 Записывает в PreviewFeatureLevelChangedHandle значение Editor->OnPreviewShaderPlatformChanged().AddLambda([this](EShaderPlatform NewShaderPlatform) { PreviewScene->GetWorld()->ShaderPlatformChanged(NewShaderPlatform); })
82 Записывает в CurrentViewMode значение VMI_Lit
84 Вызывает FStaticMeshViewportLODCommands::Register()
86 Вызывает SEditorViewport::Construct( SEditorViewport::FArguments() )
88 Записывает в PreviewMeshComponent значение NewObject<UStaticMeshComponent>(GetTransientPackage(), NAME_None, RF_Transient )
89 Объявляет — ERHIFeatureLevel::Type FeatureLevel = GEditor->PreviewPlatform.GetEffectivePreviewFeatureLevel();
90 Если (FeatureLevel <= ERHIFeatureLevel::ES3_1)
92   Вызывает PreviewMeshComponent->SetMobility(EComponentMobility::Static)
94 Вызывает SetPreviewMesh(StaticMesh)
96 Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.AddRaw(this, &SStaticMeshEditorViewport::OnObjectPropertyChanged)
98 Вызывает UE::AdvancedPreviewScene::BindDefaultOnSettingsChangedHandler(PreviewScene, EditorViewportClient)
100 Вызывает SetAspectRatioState(EStaticMeshEditorAspectRatio::EPlatform)
```

<a id="sym-1103220"></a>

## SStaticMeshEditorViewport::Construct::__anoncf1fc6b00102

Source/Editor/StaticMeshEditor/Private/SStaticMeshEditorViewport.cpp, строка 78 · function

```
SStaticMeshEditorViewport::Construct::__anoncf1fc6b00102(EShaderPlatform NewShaderPlatform)
```

Лямбда AST · строки 78–80

```
77 Захват лямбды — [this]
79 Вызывает PreviewScene->GetWorld()->ShaderPlatformChanged(NewShaderPlatform)
```

<a id="sym-1103221"></a>

## SStaticMeshEditorViewport::PopulateViewportOverlays

Source/Editor/StaticMeshEditor/Private/SStaticMeshEditorViewport.cpp, строка 103 · function

```
void SStaticMeshEditorViewport::PopulateViewportOverlays(TSharedRef<SOverlay> Overlay)
```

AST · строки 103–140

```
105 Вызывает SEditorViewport::PopulateViewportOverlays(Overlay)
107 Операция — Overlay->AddSlot() .VAlign(VAlign_Top) .HAlign(HAlign_Left) .Padding(6.f) [ SNew(SBorder) .BorderImage( FAppStyle::Get().GetBrush( "FloatingBorder" ) ) .Padding(4.f) [ SAssignNew(OverlayText, SRichTextBlock) ] ]
121 Операция — Overlay->AddSlot() .VAlign(VAlign_Bottom) .HAlign(HAlign_Left) .Padding(5.0f) [ BuildShaderPlatformWidget() ]
129 Если (StaticMeshEditorViewportLocals::CVarEnableStaticMeshEditorLODVisualizer.GetValueOnGameThread())
131   Операция — Overlay->AddSlot() .VAlign(EVerticalAlignment::VAlign_Fill) .HAlign(HAlign_Right) .Padding(5.0f) [ SAssignNew(LODVisualizer, SStaticMeshLODVisualizerWidget) ]
```

<a id="sym-1103222"></a>

## SStaticMeshEditorViewport::SStaticMeshEditorViewport

Source/Editor/StaticMeshEditor/Private/SStaticMeshEditorViewport.cpp, строка 142 · function

```
SStaticMeshEditorViewport::SStaticMeshEditorViewport()
```

AST · строки 142–146

```
143 Инициализирует — : PreviewScene(MakeShareable(new FAdvancedPreviewScene(FPreviewScene::ConstructionValues())))
144 Пустое тело функции.
```

<a id="sym-1103223"></a>

## SStaticMeshEditorViewport::~SStaticMeshEditorViewport

Source/Editor/StaticMeshEditor/Private/SStaticMeshEditorViewport.cpp, строка 148 · function

```
SStaticMeshEditorViewport::~SStaticMeshEditorViewport()
```

AST · строки 148–153

```
150 Вызывает CastChecked<UEditorEngine>(GEngine)->OnPreviewShaderPlatformChanged().Remove(PreviewFeatureLevelChangedHandle)
152 Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.RemoveAll(this)
```

<a id="sym-1103224"></a>

## SStaticMeshEditorViewport::PopulateOverlayText

Source/Editor/StaticMeshEditor/Private/SStaticMeshEditorViewport.cpp, строка 155 · function

```
void SStaticMeshEditorViewport::PopulateOverlayText(const TArrayView<FOverlayTextItem> TextItems)
```

AST · строки 155–175

```
157 Объявляет — FTextBuilder FinalText;
159 Объявляет — static FText WarningTextStyle = FText::FromString(TEXT("<TextBlock.ShadowedTextWarning>{0}</>"));
160 Объявляет — static FText NormalTextStyle = FText::FromString(TEXT("<TextBlock.ShadowedText>{0}</>"));
162 Перебор — for (const auto& TextItem : TextItems)
164   Если (!TextItem.bIsCustomFormat)
166     Вызывает FinalText.AppendLineFormat(TextItem.bIsWarning ? WarningTextStyle : NormalTextStyle, TextItem.Text)
168   Иначе
170     Вызывает FinalText.AppendLine(TextItem.Text)
174 Вызывает OverlayText->SetText(FinalText.ToText())
```

<a id="sym-1103225"></a>

## SStaticMeshEditorViewport::GetViewportWidget

Source/Editor/StaticMeshEditor/Private/SStaticMeshEditorViewport.cpp, строка 177 · function

```
TSharedRef<SEditorViewport> SStaticMeshEditorViewport::GetViewportWidget()
```

Возвращает результат SharedThis с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 177–180

```
179 Возвращает SharedThis(this)
```

<a id="sym-1103226"></a>

## SStaticMeshEditorViewport::GetExtenders

Source/Editor/StaticMeshEditor/Private/SStaticMeshEditorViewport.cpp, строка 182 · function

```
TSharedPtr<FExtender> SStaticMeshEditorViewport::GetExtenders() const
```

AST · строки 182–186

```
184 Объявляет — TSharedPtr<FExtender> Result(MakeShareable(new FExtender));
185 Возвращает Result
```

<a id="sym-1103227"></a>

## SStaticMeshEditorViewport::OnFloatingButtonClicked

Source/Editor/StaticMeshEditor/Private/SStaticMeshEditorViewport.cpp, строка 188 · function

```
void SStaticMeshEditorViewport::OnFloatingButtonClicked()
```

AST · строки 188–190

```
189 Пустое тело функции.
```

<a id="sym-1103228"></a>

## SStaticMeshEditorViewport::AddReferencedObjects

Source/Editor/StaticMeshEditor/Private/SStaticMeshEditorViewport.cpp, строка 192 · function

```
void SStaticMeshEditorViewport::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 192–197

```
194 Вызывает Collector.AddReferencedObject( PreviewMeshComponent )
195 Вызывает Collector.AddReferencedObject( StaticMesh )
196 Вызывает Collector.AddReferencedObjects( SocketPreviewMeshComponents )
```

<a id="sym-1103229"></a>

## SStaticMeshEditorViewport::RefreshViewport

Source/Editor/StaticMeshEditor/Private/SStaticMeshEditorViewport.cpp, строка 199 · function

```
void SStaticMeshEditorViewport::RefreshViewport()
```

AST · строки 199–232

```
202 Вызывает SceneViewport->Invalidate()
204 Если (LODVisualizer)
206   Объявляет — int32 NumLODs = GetLODCount();
207   Объявляет — int32 CurrentLOD = GetCurrentLOD();
209   Ветка препроцессора — #if WITH_EDITORONLY_DATA && WITH_EDITOR
210     Объявляет — FName PlatformName;
213     Если (UObject::OnGetPreviewPlatform.IsBound() && UObject::OnGetPreviewPlatform.Execute(PlatformName))
215       Вызывает LODVisualizer->SetCurrentPlatform(PlatformName.ToString())
219   Вызывает LODVisualizer->SetNumLODs(NumLODs)
221   Вызывает LODVisualizer->SetActiveLOD(CurrentLOD)
222   Вызывает LODVisualizer->SetMinimumLOD(GetCurrentMinimumLOD())
224   Вызывает LODVisualizer->SetNaniteEnabled(IsShowNaniteFallbackVisible())
225   Вызывает LODVisualizer->SetNaniteActive(!IsShowNaniteFallbackChecked())
227   Цикл — for (int32 LODIndex = 0; LODIndex < NumLODs; ++LODIndex)
229     Вызывает LODVisualizer->SetLODPercentage(LODIndex, GetScreenPercentageForLOD(LODIndex))
```

<a id="sym-1103230"></a>

## SStaticMeshEditorViewport::OnObjectPropertyChanged

Source/Editor/StaticMeshEditor/Private/SStaticMeshEditorViewport.cpp, строка 234 · function

```
void SStaticMeshEditorViewport::OnObjectPropertyChanged(UObject * ObjectBeingModified,FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 234–263

```
236 Если ( !ensure(ObjectBeingModified) )
238   Завершает вызов без значения
241 Если ( PreviewMeshComponent )
243   Объявляет — bool bShouldUpdatePreviewSocketMeshes = (ObjectBeingModified == PreviewMeshComponent->GetStaticMesh());
244   Если ( !bShouldUpdatePreviewSocketMeshes && PreviewMeshComponent->GetStaticMesh())
246     Объявляет — const int32 SocketCount = PreviewMeshComponent->GetStaticMesh()->Sockets.Num();
247     Цикл — for( int32 i = 0; i < SocketCount; ++i )
249       Если ( ObjectBeingModified == PreviewMeshComponent->GetStaticMesh()->Sockets[i] )
251         Записывает в bShouldUpdatePreviewSocketMeshes значение true
252         Выходит из ближайшего цикла или switch — break;
257   Если ( bShouldUpdatePreviewSocketMeshes )
259     Вызывает UpdatePreviewSocketMeshes()
260     Вызывает RefreshViewport()
```

<a id="sym-1103231"></a>

## SStaticMeshEditorViewport::PreviewComponentSelectionOverride

Source/Editor/StaticMeshEditor/Private/SStaticMeshEditorViewport.cpp, строка 265 · function

```
bool SStaticMeshEditorViewport::PreviewComponentSelectionOverride(const UPrimitiveComponent * InComponent) const
```

AST · строки 265–274

```
267 Если (InComponent == PreviewMeshComponent)
269   Объявляет — const UStaticMeshComponent* Component = CastChecked<UStaticMeshComponent>(InComponent);
270   Возвращает (Component->SelectedEditorSection != INDEX_NONE || Component->SelectedEditorMaterial != INDEX_NONE)
273 Возвращает false
```

<a id="sym-1103232"></a>

## SStaticMeshEditorViewport::ToggleShowNaniteFallback

Source/Editor/StaticMeshEditor/Private/SStaticMeshEditorViewport.cpp, строка 276 · function

```
void SStaticMeshEditorViewport::ToggleShowNaniteFallback()
```

AST · строки 276–296

```
278 Если (PreviewMeshComponent)
280   Объявляет — FComponentReregisterContext ReregisterContext(PreviewMeshComponent);
281   Объявляет — const bool bToggleOn = !PreviewMeshComponent->bDisplayNaniteFallbackMesh;
282   Записывает в PreviewMeshComponent->bDisplayNaniteFallbackMesh значение bToggleOn
284   Если (bToggleOn && IsShowRayTracingFallbackChecked())
286     Вызывает ToggleShowRayTracingFallback()
290 Если (LODVisualizer)
292   Вызывает LODVisualizer->SetNaniteEnabled(IsShowNaniteFallbackVisible())
293   Вызывает LODVisualizer->SetNaniteActive(!IsShowNaniteFallbackChecked())
```

<a id="sym-1103233"></a>

## SStaticMeshEditorViewport::IsShowNaniteFallbackChecked

Source/Editor/StaticMeshEditor/Private/SStaticMeshEditorViewport.cpp, строка 298 · function

```
bool SStaticMeshEditorViewport::IsShowNaniteFallbackChecked() const
```

Выбирает возвращаемое выражение по условию PreviewMeshComponent. При истинном условии вычисляется PreviewMeshComponent->bDisplayNaniteFallbackMesh, при ложном — false.

AST · строки 298–301

```
300 Возвращает PreviewMeshComponent ? PreviewMeshComponent->bDisplayNaniteFallbackMesh : false
```

<a id="sym-1103234"></a>

## SStaticMeshEditorViewport::IsShowNaniteFallbackVisible

Source/Editor/StaticMeshEditor/Private/SStaticMeshEditorViewport.cpp, строка 303 · function

```
bool SStaticMeshEditorViewport::IsShowNaniteFallbackVisible() const
```

AST · строки 303–308

```
305 Объявляет — const UStaticMesh* PreviewStaticMesh = PreviewMeshComponent ? ToRawPtr(PreviewMeshComponent->GetStaticMesh()) : nullptr;
307 Возвращает PreviewStaticMesh && PreviewStaticMesh->IsNaniteEnabled() ? true : false
```

<a id="sym-1103235"></a>

## SStaticMeshEditorViewport::ToggleShowDistanceField

Source/Editor/StaticMeshEditor/Private/SStaticMeshEditorViewport.cpp, строка 310 · function

```
void SStaticMeshEditorViewport::ToggleShowDistanceField()
```

AST · строки 310–323

```
312 Если (EditorViewportClient)
314   Объявляет — const bool bToggleOn = !EditorViewportClient->EngineShowFlags.VisualizeMeshDistanceFields;
315   Вызывает EditorViewportClient->EngineShowFlags.SetVisualizeMeshDistanceFields(bToggleOn)
316   Вызывает SceneViewport->Invalidate()
318   Если (bToggleOn && IsShowRayTracingFallbackChecked())
320     Вызывает ToggleShowRayTracingFallback()
```

<a id="sym-1103236"></a>

## SStaticMeshEditorViewport::IsShowDistanceFieldChecked

Source/Editor/StaticMeshEditor/Private/SStaticMeshEditorViewport.cpp, строка 325 · function

```
bool SStaticMeshEditorViewport::IsShowDistanceFieldChecked() const
```

Выбирает возвращаемое выражение по условию EditorViewportClient. При истинном условии вычисляется EditorViewportClient->EngineShowFlags.VisualizeMeshDistanceFields, при ложном — false.

AST · строки 325–328

```
327 Возвращает EditorViewportClient ? EditorViewportClient->EngineShowFlags.VisualizeMeshDistanceFields : false
```

<a id="sym-1103237"></a>

## SStaticMeshEditorViewport::IsShowDistanceFieldVisible

Source/Editor/StaticMeshEditor/Private/SStaticMeshEditorViewport.cpp, строка 330 · function

```
bool SStaticMeshEditorViewport::IsShowDistanceFieldVisible() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 330–333

```
332 Возвращает true
```

<a id="sym-1103238"></a>

## SStaticMeshEditorViewport::ToggleShowRayTracingFallback

Source/Editor/StaticMeshEditor/Private/SStaticMeshEditorViewport.cpp, строка 335 · function

```
void SStaticMeshEditorViewport::ToggleShowRayTracingFallback()
```

AST · строки 335–363

```
337 Если (EditorViewportClient)
339   Если (EditorViewportClient->EngineShowFlags.RayTracingDebug)
341     Вызывает EditorViewportClient->EngineShowFlags.SetRayTracingDebug(false)
342     Записывает в EditorViewportClient->CurrentRayTracingDebugVisualizationMode значение NAME_None
343     Вызывает SetFloorAndEnvironmentVisibility(true)
345   Иначе
347     Вызывает EditorViewportClient->EngineShowFlags.SetRayTracingDebug(true)
348     Записывает в EditorViewportClient->CurrentRayTracingDebugVisualizationMode значение "Barycentrics"
349     Вызывает SetFloorAndEnvironmentVisibility(false)
351     Если (IsShowNaniteFallbackChecked())
353       Вызывает ToggleShowNaniteFallback()
356     Если (IsShowDistanceFieldChecked())
358       Вызывает ToggleShowDistanceField()
361   Вызывает SceneViewport->Invalidate()
```

<a id="sym-1103239"></a>

## SStaticMeshEditorViewport::IsShowRayTracingFallbackChecked

Source/Editor/StaticMeshEditor/Private/SStaticMeshEditorViewport.cpp, строка 365 · function

```
bool SStaticMeshEditorViewport::IsShowRayTracingFallbackChecked() const
```

Выбирает возвращаемое выражение по условию EditorViewportClient. При истинном условии вычисляется EditorViewportClient->EngineShowFlags.RayTracingDebug, при ложном — false.

AST · строки 365–368

```
367 Возвращает EditorViewportClient ? EditorViewportClient->EngineShowFlags.RayTracingDebug : false
```

<a id="sym-1103240"></a>

## SStaticMeshEditorViewport::IsShowRayTracingFallbackVisible

Source/Editor/StaticMeshEditor/Private/SStaticMeshEditorViewport.cpp, строка 370 · function

```
bool SStaticMeshEditorViewport::IsShowRayTracingFallbackVisible() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 370–373

```
372 Возвращает true
```

<a id="sym-1103241"></a>

## SStaticMeshEditorViewport::SetFloorAndEnvironmentVisibility

Source/Editor/StaticMeshEditor/Private/SStaticMeshEditorViewport.cpp, строка 375 · function

```
void SStaticMeshEditorViewport::SetFloorAndEnvironmentVisibility(bool bVisible)
```

AST · строки 375–386

```
377 Если (IsInViewModeVertexColorChecked() || IsShowRayTracingFallbackChecked())
379   Записывает в bVisible значение false
382 Если (EditorViewportClient)
384   Вызывает EditorViewportClient->SetFloorAndEnvironmentVisibility(bVisible)
```

<a id="sym-1103242"></a>

## SStaticMeshEditorViewport::SetAspectRatioState

Source/Editor/StaticMeshEditor/Private/SStaticMeshEditorViewport.cpp, строка 388 · function

```
void SStaticMeshEditorViewport::SetAspectRatioState(EStaticMeshEditorAspectRatio AspectRatioIn)
```

AST · строки 388–423

```
390 Если (CurrentAspectRatioMode != AspectRatioIn)
392   Записывает в CurrentAspectRatioMode значение AspectRatioIn
393   Выбор ветви — switch (CurrentAspectRatioMode)
395     Ветка EStaticMeshEditorAspectRatio::EFree
396       Вызывает UnsetAspectRatio()
397       Выходит из ближайшего цикла или switch — break;
398     Ветка EStaticMeshEditorAspectRatio::EPlatform
399       Вызывает SetUsePlatformAspectRatio()
400       Выходит из ближайшего цикла или switch — break;
401     Ветка EStaticMeshEditorAspectRatio::E6_13
402       Вызывает SetAspectRatio(6.0f / 13.0f)
403       Выходит из ближайшего цикла или switch — break;
404     Ветка EStaticMeshEditorAspectRatio::E13_6
405       Вызывает SetAspectRatio(13.0f / 6.0f)
406       Выходит из ближайшего цикла или switch — break;
407     Ветка EStaticMeshEditorAspectRatio::E1_1
408       Вызывает SetAspectRatio(1.0f)
409       Выходит из ближайшего цикла или switch — break;
410     Ветка EStaticMeshEditorAspectRatio::E4_3
411       Вызывает SetAspectRatio(4.0f / 3.0f)
412       Выходит из ближайшего цикла или switch — break;
413     Ветка EStaticMeshEditorAspectRatio::E16_10
414       Вызывает SetAspectRatio(16.0f / 10.0f)
415       Выходит из ближайшего цикла или switch — break;
416     Ветка EStaticMeshEditorAspectRatio::E16_9
417       Вызывает SetAspectRatio(16.0f / 9.0f)
418       Выходит из ближайшего цикла или switch — break;
419     Ветка default
420       Вызывает ensure(false)
```

<a id="sym-1103243"></a>

## SStaticMeshEditorViewport::IsAspectRatio

Source/Editor/StaticMeshEditor/Private/SStaticMeshEditorViewport.cpp, строка 425 · function

```
bool SStaticMeshEditorViewport::IsAspectRatio(EStaticMeshEditorAspectRatio TestAspectRatio) const
```

Результат определяет оператор == для левого операнда CurrentAspectRatioMode и правого операнда TestAspectRatio.

AST · строки 425–428

```
427 Возвращает CurrentAspectRatioMode == TestAspectRatio
```

<a id="sym-1103244"></a>

## SStaticMeshEditorViewport::UpdatePreviewSocketMeshes

Source/Editor/StaticMeshEditor/Private/SStaticMeshEditorViewport.cpp, строка 430 · function

```
void SStaticMeshEditorViewport::UpdatePreviewSocketMeshes()
```

AST · строки 430–480

```
432 Объявляет — UStaticMesh* const PreviewStaticMesh = PreviewMeshComponent ? ToRawPtr(PreviewMeshComponent->GetStaticMesh()) : nullptr;
434 Если ( PreviewStaticMesh )
436   Объявляет — const int32 SocketedComponentCount = SocketPreviewMeshComponents.Num();
437   Объявляет — const int32 SocketCount = PreviewStaticMesh->Sockets.Num();
439   Объявляет — const int32 IterationCount = FMath::Max(SocketedComponentCount, SocketCount);
440   Цикл — for(int32 i = 0; i < IterationCount; ++i)
442     Если (i >= SocketCount)
445       Объявляет — UStaticMeshComponent* SocketPreviewMeshComponent = SocketPreviewMeshComponents[i];
446       Вызывает PreviewScene->RemoveComponent(SocketPreviewMeshComponent)
447       Вызывает SocketPreviewMeshComponents.RemoveAt(i, SocketedComponentCount - i)
448       Выходит из ближайшего цикла или switch — break;
450     Иначе
450       Если (UStaticMeshSocket* Socket = PreviewStaticMesh->Sockets[i])
452         Объявляет — UStaticMeshComponent* SocketPreviewMeshComponent = NULL;
455         Если (i >= SocketedComponentCount)
457           Записывает в SocketPreviewMeshComponent значение NewObject<UStaticMeshComponent>()
458           Вызывает PreviewScene->AddComponent(SocketPreviewMeshComponent, FTransform::Identity)
459           Вызывает SocketPreviewMeshComponents.Add(SocketPreviewMeshComponent)
460           Вызывает SocketPreviewMeshComponent->AttachToComponent(PreviewMeshComponent, FAttachmentTransformRules::SnapToTargetIncludingScale, Socket->SocketName)
462         Иначе
464           Записывает в SocketPreviewMeshComponent значение SocketPreviewMeshComponents[i]
467           Если (!SocketPreviewMeshComponent->GetAttachSocketName().IsEqual(Socket->SocketName))
469             Вызывает SocketPreviewMeshComponent->AttachToComponent(PreviewMeshComponent, FAttachmentTransformRules::SnapToTargetIncludingScale, Socket->SocketName)
473           Вызывает SocketPreviewMeshComponent->UpdateComponentToWorld()
476         Вызывает SocketPreviewMeshComponent->SetStaticMesh(Socket->PreviewStaticMesh)
```

<a id="sym-1103245"></a>

## SStaticMeshEditorViewport::SetPreviewMesh

Source/Editor/StaticMeshEditor/Private/SStaticMeshEditorViewport.cpp, строка 482 · function

```
void SStaticMeshEditorViewport::SetPreviewMesh(UStaticMesh * InStaticMesh)
```

AST · строки 482–492

```
485 Объявляет — FComponentReregisterContext ReregisterContext( PreviewMeshComponent );
486 Вызывает PreviewMeshComponent->SetStaticMesh(InStaticMesh)
488 Объявляет — FTransform Transform = FTransform::Identity;
489 Вызывает PreviewScene->AddComponent( PreviewMeshComponent, Transform )
491 Вызывает EditorViewportClient->SetPreviewMesh(InStaticMesh, PreviewMeshComponent)
```

<a id="sym-1103246"></a>

## SStaticMeshEditorViewport::UpdatePreviewMesh

Source/Editor/StaticMeshEditor/Private/SStaticMeshEditorViewport.cpp, строка 494 · function

```
void SStaticMeshEditorViewport::UpdatePreviewMesh(UStaticMesh * InStaticMesh,bool bResetCamera)
```

AST · строки 494–557

```
497 Объявляет — const int32 SocketedComponentCount = SocketPreviewMeshComponents.Num();
498 Цикл — for(int32 i = 0; i < SocketedComponentCount; ++i)
500   Объявляет — UStaticMeshComponent* SocketPreviewMeshComponent = SocketPreviewMeshComponents[i];
501   Если ( SocketPreviewMeshComponent )
503     Вызывает PreviewScene->RemoveComponent(SocketPreviewMeshComponent)
506 Вызывает SocketPreviewMeshComponents.Empty()
509 Если (PreviewMeshComponent)
511   Вызывает PreviewScene->RemoveComponent(PreviewMeshComponent)
512   Записывает в PreviewMeshComponent значение NULL
515 Записывает в PreviewMeshComponent значение NewObject<UStaticMeshComponent>()
516 Объявляет — ERHIFeatureLevel::Type FeatureLevel = GEditor->PreviewPlatform.GetEffectivePreviewFeatureLevel();
517 Если ( FeatureLevel <= ERHIFeatureLevel::ES3_1)
519   Вызывает PreviewMeshComponent->SetMobility(EComponentMobility::Static)
521 Вызывает PreviewMeshComponent->SetStaticMesh(InStaticMesh)
523 Вызывает PreviewScene->AddComponent(PreviewMeshComponent,FTransform::Identity)
525 Объявляет — const int32 SocketCount = InStaticMesh->Sockets.Num();
526 Вызывает SocketPreviewMeshComponents.Reserve(SocketCount)
527 Цикл — for(int32 i = 0; i < SocketCount; ++i)
529   Объявляет — UStaticMeshSocket* Socket = InStaticMesh->Sockets[i];
531   Объявляет — UStaticMeshComponent* SocketPreviewMeshComponent = NULL;
532   Если ( Socket && Socket->PreviewStaticMesh )
534     Записывает в SocketPreviewMeshComponent значение NewObject<UStaticMeshComponent>()
535     Вызывает SocketPreviewMeshComponent->SetStaticMesh(Socket->PreviewStaticMesh)
536     Вызывает SocketPreviewMeshComponent->AttachToComponent(PreviewMeshComponent, FAttachmentTransformRules::SnapToTargetIncludingScale, Socket->SocketName)
537     Вызывает SocketPreviewMeshComponents.Add(SocketPreviewMeshComponent)
538     Вызывает PreviewScene->AddComponent(SocketPreviewMeshComponent, FTransform::Identity)
542 Вызывает EditorViewportClient->SetPreviewMesh(InStaticMesh, PreviewMeshComponent, bResetCamera)
544 Если (EditorViewportClient->EngineShowFlags.PhysicalMaterialMasks)
547   Вызывает SetViewModePhysicalMaterialMasksImplementation(true)
549 Иначе
549   Если (EditorViewportClient->EngineShowFlags.VertexColors)
552     Вызывает SetViewModeVertexColorImplementation(true)
555 Записывает в PreviewMeshComponent->SelectionOverrideDelegate значение UPrimitiveComponent::FSelectionOverride::CreateRaw(this, &SStaticMeshEditorViewport::PreviewComponentSelectionOverride)
556 Вызывает PreviewMeshComponent->PushSelectionToProxy()
```

<a id="sym-1103247"></a>

## SStaticMeshEditorViewport::IsVisible

Source/Editor/StaticMeshEditor/Private/SStaticMeshEditorViewport.cpp, строка 559 · function

```
bool SStaticMeshEditorViewport::IsVisible() const
```

AST · строки 559–562

```
561 Возвращает ViewportWidget.IsValid() && (!ParentTab.IsValid() || ParentTab.Pin()->IsForeground()) && SEditorViewport::IsVisible()
```

<a id="sym-1103248"></a>

## SStaticMeshEditorViewport::GetStaticMeshComponent

Source/Editor/StaticMeshEditor/Private/SStaticMeshEditorViewport.cpp, строка 564 · function

```
UStaticMeshComponent * SStaticMeshEditorViewport::GetStaticMeshComponent() const
```

AST · строки 564–567

```
566 Возвращает PreviewMeshComponent
```

<a id="sym-1103249"></a>

## SStaticMeshEditorViewport::SetViewModeWireframe

Source/Editor/StaticMeshEditor/Private/SStaticMeshEditorViewport.cpp, строка 569 · function

```
void SStaticMeshEditorViewport::SetViewModeWireframe()
```

AST · строки 569–586

```
571 Если (CurrentViewMode != VMI_Wireframe)
573   Записывает в CurrentViewMode значение VMI_Wireframe
575 Иначе
577   Записывает в CurrentViewMode значение VMI_Lit
579 Если (FEngineAnalytics::IsAvailable())
581   Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.StaticMesh.Toolbar"), TEXT("CurrentViewMode"), FString::Printf(TEXT("%d"), static_cast<int32>(CurrentViewMode)))
583 Вызывает EditorViewportClient->SetViewMode(CurrentViewMode)
584 Вызывает SceneViewport->Invalidate()
```

<a id="sym-1103250"></a>

## SStaticMeshEditorViewport::IsInViewModeWireframeChecked

Source/Editor/StaticMeshEditor/Private/SStaticMeshEditorViewport.cpp, строка 588 · function

```
bool SStaticMeshEditorViewport::IsInViewModeWireframeChecked() const
```

Результат определяет оператор == для левого операнда CurrentViewMode и правого операнда VMI_Wireframe.

AST · строки 588–591

```
590 Возвращает CurrentViewMode == VMI_Wireframe
```

<a id="sym-1103251"></a>

## SStaticMeshEditorViewport::SetViewModeVertexColor

Source/Editor/StaticMeshEditor/Private/SStaticMeshEditorViewport.cpp, строка 593 · function

```
void SStaticMeshEditorViewport::SetViewModeVertexColor()
```

AST · строки 593–601

```
595 Вызывает SetViewModeVertexColorImplementation(!EditorViewportClient->EngineShowFlags.VertexColors)
597 Если (FEngineAnalytics::IsAvailable())
599   Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.StaticMesh.Toolbar"), FAnalyticsEventAttribute(TEXT("VertexColors"), static_cast<int>(EditorViewportClient->EngineShowFlags.VertexColors)))
```

<a id="sym-1103252"></a>

## SStaticMeshEditorViewport::SetViewModeVertexColorImplementation

Source/Editor/StaticMeshEditor/Private/SStaticMeshEditorViewport.cpp, строка 603 · function

```
void SStaticMeshEditorViewport::SetViewModeVertexColorImplementation(bool bValue)
```

AST · строки 603–615

```
605 Вызывает SetViewModeVertexColorSubImplementation(bValue)
608 Если (bValue)
610   Вызывает SetViewModePhysicalMaterialMasksSubImplementation(false)
613 Вызывает PreviewMeshComponent->MarkRenderStateDirty()
614 Вызывает SceneViewport->Invalidate()
```

<a id="sym-1103253"></a>

## SStaticMeshEditorViewport::SetViewModeVertexColorSubImplementation

Source/Editor/StaticMeshEditor/Private/SStaticMeshEditorViewport.cpp, строка 617 · function

```
void SStaticMeshEditorViewport::SetViewModeVertexColorSubImplementation(bool bValue)
```

AST · строки 617–625

```
619 Вызывает EditorViewportClient->EngineShowFlags.SetVertexColors(bValue)
620 Вызывает EditorViewportClient->EngineShowFlags.SetLighting(!bValue)
621 Вызывает EditorViewportClient->EngineShowFlags.SetIndirectLightingCache(!bValue)
622 Вызывает EditorViewportClient->EngineShowFlags.SetPostProcessing(!bValue)
623 Вызывает SetFloorAndEnvironmentVisibility(!bValue)
624 Записывает в PreviewMeshComponent->bDisplayVertexColors значение bValue
```

<a id="sym-1103254"></a>

## SStaticMeshEditorViewport::IsInViewModeVertexColorChecked

Source/Editor/StaticMeshEditor/Private/SStaticMeshEditorViewport.cpp, строка 627 · function

```
bool SStaticMeshEditorViewport::IsInViewModeVertexColorChecked() const
```

AST · строки 627–630

```
629 Возвращает EditorViewportClient->EngineShowFlags.VertexColors
```

<a id="sym-1103255"></a>

## SStaticMeshEditorViewport::SetViewModePhysicalMaterialMasks

Source/Editor/StaticMeshEditor/Private/SStaticMeshEditorViewport.cpp, строка 632 · function

```
void SStaticMeshEditorViewport::SetViewModePhysicalMaterialMasks()
```

AST · строки 632–640

```
634 Вызывает SetViewModePhysicalMaterialMasksImplementation(!EditorViewportClient->EngineShowFlags.PhysicalMaterialMasks)
636 Если (FEngineAnalytics::IsAvailable())
638   Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.StaticMesh.Toolbar"), FAnalyticsEventAttribute(TEXT("PhysicalMaterialMasks"), static_cast<int>(EditorViewportClient->EngineShowFlags.PhysicalMaterialMasks)))
```

<a id="sym-1103256"></a>

## SStaticMeshEditorViewport::SetViewModePhysicalMaterialMasksImplementation

Source/Editor/StaticMeshEditor/Private/SStaticMeshEditorViewport.cpp, строка 642 · function

```
void SStaticMeshEditorViewport::SetViewModePhysicalMaterialMasksImplementation(bool bValue)
```

AST · строки 642–654

```
644 Вызывает SetViewModePhysicalMaterialMasksSubImplementation(bValue)
647 Если (bValue)
649   Вызывает SetViewModeVertexColorSubImplementation(false)
652 Вызывает PreviewMeshComponent->MarkRenderStateDirty()
653 Вызывает SceneViewport->Invalidate()
```

<a id="sym-1103257"></a>

## SStaticMeshEditorViewport::SetViewModePhysicalMaterialMasksSubImplementation

Source/Editor/StaticMeshEditor/Private/SStaticMeshEditorViewport.cpp, строка 656 · function

```
void SStaticMeshEditorViewport::SetViewModePhysicalMaterialMasksSubImplementation(bool bValue)
```

AST · строки 656–660

```
658 Вызывает EditorViewportClient->EngineShowFlags.SetPhysicalMaterialMasks(bValue)
659 Записывает в PreviewMeshComponent->bDisplayPhysicalMaterialMasks значение bValue
```

<a id="sym-1103258"></a>

## SStaticMeshEditorViewport::IsInViewModePhysicalMaterialMasksChecked

Source/Editor/StaticMeshEditor/Private/SStaticMeshEditorViewport.cpp, строка 662 · function

```
bool SStaticMeshEditorViewport::IsInViewModePhysicalMaterialMasksChecked() const
```

AST · строки 662–665

```
664 Возвращает EditorViewportClient->EngineShowFlags.PhysicalMaterialMasks
```

<a id="sym-1103259"></a>

## SStaticMeshEditorViewport::ForceLODLevel

Source/Editor/StaticMeshEditor/Private/SStaticMeshEditorViewport.cpp, строка 668 · function

```
void SStaticMeshEditorViewport::ForceLODLevel(int32 InForcedLOD)
```

AST · строки 668–699

```
670 Записывает в LODSelection значение InForcedLOD
672 Объявляет — FStaticMeshRayTracingProxy* RayTracingProxy = nullptr;
673 Если (PreviewMeshComponent->GetStaticMesh() && PreviewMeshComponent->GetStaticMesh()->GetRenderData())
675   Записывает в RayTracingProxy значение PreviewMeshComponent->GetStaticMesh()->GetRenderData()->RayTracingProxy
678 Если (IsShowRayTracingFallbackChecked())
680   Записывает в PreviewMeshComponent->ForcedLodModel значение 0
682   Если (RayTracingProxy)
684     Записывает в RayTracingProxy->PreviewLODLevel значение LODSelection - 1
687 Иначе
689   Записывает в PreviewMeshComponent->ForcedLodModel значение LODSelection
691   Если (RayTracingProxy)
693     Записывает в RayTracingProxy->PreviewLODLevel значение INDEX_NONE
697 Объявляет — FComponentReregisterContext ReregisterContext(PreviewMeshComponent);
698 Вызывает SceneViewport->Invalidate()
```

<a id="sym-1103260"></a>

## SStaticMeshEditorViewport::GetCurrentLOD

Source/Editor/StaticMeshEditor/Private/SStaticMeshEditorViewport.cpp, строка 701 · function

```
int32 SStaticMeshEditorViewport::GetCurrentLOD() const
```

AST · строки 701–720

```
703 Если (PreviewMeshComponent)
705   Если (IsShowRayTracingFallbackChecked())
707     Если (PreviewMeshComponent->GetStaticMesh() && PreviewMeshComponent->GetStaticMesh()->GetRenderData() && PreviewMeshComponent->GetStaticMesh()->GetRenderData()->RayTracingProxy)
711       Возвращает PreviewMeshComponent->GetStaticMesh()->GetRenderData()->RayTracingProxy->PreviewLODLevel
714   Иначе
716     Возвращает PreviewMeshComponent->ForcedLodModel - 1
719 Возвращает INDEX_NONE
```

<a id="sym-1103261"></a>

## SStaticMeshEditorViewport::IsLODSelected

Source/Editor/StaticMeshEditor/Private/SStaticMeshEditorViewport.cpp, строка 722 · function

```
bool SStaticMeshEditorViewport::IsLODSelected(int32 InLODSelection) const
```

AST · строки 722–741

```
724 Если (PreviewMeshComponent)
726   Если (IsShowRayTracingFallbackChecked())
728     Если (PreviewMeshComponent->GetStaticMesh() && PreviewMeshComponent->GetStaticMesh()->GetRenderData() && PreviewMeshComponent->GetStaticMesh()->GetRenderData()->RayTracingProxy)
732       Возвращает InLODSelection == PreviewMeshComponent->GetStaticMesh()->GetRenderData()->RayTracingProxy->PreviewLODLevel
735   Иначе
737     Возвращает PreviewMeshComponent->ForcedLodModel - 1 == InLODSelection
740 Возвращает false
```

<a id="sym-1103262"></a>

## SStaticMeshEditorViewport::SetLODLevel

Source/Editor/StaticMeshEditor/Private/SStaticMeshEditorViewport.cpp, строка 743 · function

```
void SStaticMeshEditorViewport::SetLODLevel(int32 InLODSelection)
```

AST · строки 743–782

```
745 Если (PreviewMeshComponent)
747   Записывает в LODSelection значение InLODSelection
749   Объявляет — FStaticMeshRayTracingProxy* RayTracingProxy = nullptr;
750   Если (PreviewMeshComponent->GetStaticMesh() && PreviewMeshComponent->GetStaticMesh()->GetRenderData())
752     Записывает в RayTracingProxy значение PreviewMeshComponent->GetStaticMesh()->GetRenderData()->RayTracingProxy
755   Если (IsShowRayTracingFallbackChecked())
757     Записывает в PreviewMeshComponent->bOverrideMinLOD значение false
758     Вызывает PreviewMeshComponent->SetForcedLodModel(0)
760     Если (RayTracingProxy)
762       Записывает в RayTracingProxy->PreviewLODLevel значение LODSelection
763       Вызывает PreviewMeshComponent->MarkRenderStateDirty()
766   Иначе
768     Записывает в PreviewMeshComponent->bOverrideMinLOD значение (LODSelection >= 0)
769     Вызывает PreviewMeshComponent->SetForcedLodModel(LODSelection + 1)
771     Если (RayTracingProxy)
773       Записывает в RayTracingProxy->PreviewLODLevel значение INDEX_NONE
774       Вызывает PreviewMeshComponent->MarkRenderStateDirty()
779   Вызывает StaticMeshEditorPtr.Pin()->BroadcastOnSelectedLODChanged()
780   Вызывает RefreshViewport()
```

<a id="sym-1103263"></a>

## SStaticMeshEditorViewport::FillLODCommands

Source/Editor/StaticMeshEditor/Private/SStaticMeshEditorViewport.cpp, строка 784 · function

```
void SStaticMeshEditorViewport::FillLODCommands(TArray<TSharedPtr<FUICommandInfo>> & Commands)
```

AST · строки 784–788

```
786 Вызывает Commands.Add(FStaticMeshViewportLODCommands::Get().LODAuto)
787 Вызывает Commands.Add(FStaticMeshViewportLODCommands::Get().LOD0)
```

<a id="sym-1103264"></a>

## SStaticMeshEditorViewport::OnLODModelChanged

Source/Editor/StaticMeshEditor/Private/SStaticMeshEditorViewport.cpp, строка 790 · function

```
void SStaticMeshEditorViewport::OnLODModelChanged()
```

AST · строки 790–796

```
792 Если (PreviewMeshComponent && LODSelection != PreviewMeshComponent->ForcedLodModel)
```

<a id="sym-1103265"></a>

## SStaticMeshEditorViewport::SetCurrentScreenPercentage

Source/Editor/StaticMeshEditor/Private/SStaticMeshEditorViewport.cpp, строка 798 · function

```
void SStaticMeshEditorViewport::SetCurrentScreenPercentage(float ScreenPercentage)
```

AST · строки 798–806

```
800 Записывает в CurrentScreenPercentage значение ScreenPercentage
802 Если (LODVisualizer)
804   Вызывает LODVisualizer->SetScreenPercentage(CurrentScreenPercentage)
```

<a id="sym-1103266"></a>

## SStaticMeshEditorViewport::GetScreenPercentageForLOD

Source/Editor/StaticMeshEditor/Private/SStaticMeshEditorViewport.cpp, строка 808 · function

```
float SStaticMeshEditorViewport::GetScreenPercentageForLOD(int LODIndex)
```

AST · строки 808–850

```
810 Объявляет — float ScreenSize = 0.0;
811 Объявляет — FName PlatformGroupName = NAME_None;
813 Если (LODIndex < 0)
815   Возвращает 1.0
818 Если (LODIndex >= MAX_STATIC_MESH_LODS)
820   Возвращает 0.0
823 Если (PreviewMeshComponent)
825   Объявляет — UStaticMesh* Mesh = PreviewMeshComponent->GetStaticMesh();
826   Если (Mesh)
828     Если (Mesh->GetAutoComputeLODScreenSize() && Mesh->GetRenderData())
830       Записывает в ScreenSize значение Mesh->GetRenderData()->ScreenSize[LODIndex].Default
831       Объявляет — const float* PlatformScreenSize = Mesh->GetRenderData()->ScreenSize[LODIndex].PerPlatform.Find(PlatformGroupName);
832       Если (PlatformScreenSize != nullptr)
834         Записывает в ScreenSize значение *PlatformScreenSize
838     Иначе
838       Если (Mesh->IsSourceModelValid(LODIndex))
840         Записывает в ScreenSize значение Mesh->GetSourceModel(LODIndex).ScreenSize.Default
841         Объявляет — const float* PlatformScreenSize = Mesh->GetSourceModel(LODIndex).ScreenSize.PerPlatform.Find(PlatformGroupName);
842         Если (PlatformScreenSize != nullptr)
844           Записывает в ScreenSize значение *PlatformScreenSize
849 Возвращает ScreenSize
```

<a id="sym-1103267"></a>

## SStaticMeshEditorViewport::GetCurrentMinimumLOD

Source/Editor/StaticMeshEditor/Private/SStaticMeshEditorViewport.cpp, строка 852 · function

```
int32 SStaticMeshEditorViewport::GetCurrentMinimumLOD() const
```

AST · строки 852–867

```
854 Если (PreviewMeshComponent)
856   Если (IsShowRayTracingFallbackChecked())
858     Возвращает 0
860   Иначе
860     Если (PreviewMeshComponent->GetStaticMesh())
862       Возвращает PreviewMeshComponent->GetStaticMesh()->GetMinLODIdx()
866 Возвращает 0
```

<a id="sym-1103268"></a>

## SStaticMeshEditorViewport::GetLODCount

Source/Editor/StaticMeshEditor/Private/SStaticMeshEditorViewport.cpp, строка 870 · function

```
int32 SStaticMeshEditorViewport::GetLODCount() const
```

AST · строки 870–887

```
872 Если (PreviewMeshComponent && PreviewMeshComponent->GetStaticMesh())
874   Если (IsShowRayTracingFallbackChecked())
876     Если (StaticMesh->GetRenderData() && StaticMesh->GetRenderData()->RayTracingProxy)
878       Возвращает StaticMesh->GetRenderData()->RayTracingProxy->LODs.Num()
881   Иначе
883     Возвращает StaticMesh->GetNumLODs()
886 Возвращает 0
```

<a id="sym-1103269"></a>

## SStaticMeshEditorViewport::GetSelectedEdges

Source/Editor/StaticMeshEditor/Private/SStaticMeshEditorViewport.cpp, строка 889 · function

```
TSet<int32> & SStaticMeshEditorViewport::GetSelectedEdges()
```

Возвращает результат EditorViewportClient->GetSelectedEdges без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 889–892

```
891 Возвращает EditorViewportClient->GetSelectedEdges()
```

<a id="sym-1103270"></a>

## SStaticMeshEditorViewport::GetViewportClient

Source/Editor/StaticMeshEditor/Private/SStaticMeshEditorViewport.cpp, строка 894 · function

```
FStaticMeshEditorViewportClient & SStaticMeshEditorViewport::GetViewportClient()
```

Границы Ctags · строки 894–897

```
896 Возвращает *EditorViewportClient
```

<a id="sym-1103271"></a>

## SStaticMeshEditorViewport::MakeEditorViewportClient

Source/Editor/StaticMeshEditor/Private/SStaticMeshEditorViewport.cpp, строка 900 · function

```
TSharedRef<FEditorViewportClient> SStaticMeshEditorViewport::MakeEditorViewportClient()
```

AST · строки 900–910

```
902 Записывает в EditorViewportClient значение MakeShareable( new FStaticMeshEditorViewportClient(StaticMeshEditorPtr, SharedThis(this), PreviewScene.ToSharedRef(), StaticMesh, NULL) )
904 Записывает в EditorViewportClient->bSetListenerPosition значение false
906 Вызывает EditorViewportClient->SetRealtime( true )
907 Вызывает EditorViewportClient->VisibilityDelegate.BindSP( this, &SStaticMeshEditorViewport::IsVisible )
909 Возвращает EditorViewportClient.ToSharedRef()
```

<a id="sym-1103272"></a>

## SStaticMeshEditorViewport::CreatePreviewProfileController

Source/Editor/StaticMeshEditor/Private/SStaticMeshEditorViewport.cpp, строка 912 · function

```
TSharedPtr<IPreviewProfileController> SStaticMeshEditorViewport::CreatePreviewProfileController()
```

AST · строки 912–915

```
914 Возвращает MakeShared<FPreviewProfileController>()
```

<a id="sym-1103273"></a>

## SStaticMeshEditorViewport::OnGetViewportContentVisibility

Source/Editor/StaticMeshEditor/Private/SStaticMeshEditorViewport.cpp, строка 917 · function

```
EVisibility SStaticMeshEditorViewport::OnGetViewportContentVisibility() const
```

AST · строки 917–920

```
919 Возвращает IsVisible() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1103274"></a>

## SStaticMeshEditorViewport::BindCommands

Source/Editor/StaticMeshEditor/Private/SStaticMeshEditorViewport.cpp, строка 922 · function

```
void SStaticMeshEditorViewport::BindCommands()
```

AST · строки 922–1112

```
924 Вызывает SAssetEditorViewport::BindCommands()
926 Объявляет — const FStaticMeshEditorCommands& Commands = FStaticMeshEditorCommands::Get();
928 Объявляет — TSharedRef<FStaticMeshEditorViewportClient> EditorViewportClientRef = EditorViewportClient.ToSharedRef();
930 Вызывает CommandList->MapAction( Commands.SetShowNaniteFallback, FExecuteAction::CreateSP(this, &SStaticMeshEditorViewport::ToggleShowNaniteFallback), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SStaticMeshEditorViewport::IsShowNaniteFallbackChecked), FIsActionButtonVisible::CreateSP(this, &SStaticMeshEditorViewport::IsShowNaniteFallbackVisible))
937 Вызывает CommandList->MapAction( Commands.SetShowDistanceField, FExecuteAction::CreateSP(this, &SStaticMeshEditorViewport::ToggleShowDistanceField), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SStaticMeshEditorViewport::IsShowDistanceFieldChecked), FIsActionButtonVisible::CreateSP(this, &SStaticMeshEditorViewport::IsShowDistanceFieldVisible))
944 Вызывает CommandList->MapAction( Commands.SetShowRayTracingFallback, FExecuteAction::CreateSP(this, &SStaticMeshEditorViewport::ToggleShowRayTracingFallback), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SStaticMeshEditorViewport::IsShowRayTracingFallbackChecked), FIsActionButtonVisible::CreateSP(this, &SStaticMeshEditorViewport::IsShowRayTracingFallbackVisible))
951 Вызывает CommandList->MapAction( Commands.SetShowWireframe, FExecuteAction::CreateSP( this, &SStaticMeshEditorViewport::SetViewModeWireframe ), FCanExecuteAction(), FIsActionChecked::CreateSP( this, &SStaticMeshEditorViewport::IsInViewModeWireframeChecked ) )
957 Вызывает CommandList->MapAction( Commands.SetShowVertexColor, FExecuteAction::CreateSP( this, &SStaticMeshEditorViewport::SetViewModeVertexColor ), FCanExecuteAction(), FIsActionChecked::CreateSP( this, &SStaticMeshEditorViewport::IsInViewModeVertexColorChecked ) )
963 Вызывает CommandList->MapAction( Commands.SetShowPhysicalMaterialMasks, FExecuteAction::CreateSP(this, &SStaticMeshEditorViewport::SetViewModePhysicalMaterialMasks), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SStaticMeshEditorViewport::IsInViewModePhysicalMaterialMasksChecked))
969 Вызывает CommandList->MapAction( Commands.SetDrawUVs, FExecuteAction::CreateSP( EditorViewportClientRef, &FStaticMeshEditorViewportClient::ToggleDrawUVOverlay ), FCanExecuteAction(), FIsActionChecked::CreateSP( EditorViewportClientRef, &FStaticMeshEditorViewportClient::IsDrawUVOverlayChecked ) )
975 Вызывает CommandList->MapAction( Commands.SetShowGrid, FExecuteAction::CreateSP( EditorViewportClientRef, &FStaticMeshEditorViewportClient::SetShowGrid ), FCanExecuteAction(), FIsActionChecked::CreateSP( EditorViewportClientRef, &FStaticMeshEditorViewportClient::IsSetShowGridChecked ) )
981 Вызывает CommandList->MapAction( Commands.SetShowBounds, FExecuteAction::CreateSP( EditorViewportClientRef, &FStaticMeshEditorViewportClient::ToggleShowBounds ), FCanExecuteAction(), FIsActionChecked::CreateSP( EditorViewportClientRef, &FStaticMeshEditorViewportClient::IsSetShowBoundsChecked ) )
987 Вызывает CommandList->MapAction( Commands.SetShowSimpleCollision, FExecuteAction::CreateSP( EditorViewportClientRef, &FStaticMeshEditorViewportClient::ToggleShowSimpleCollision ), FCanExecuteAction(), FIsActionChecked::CreateSP( EditorViewportClientRef, &FStaticMeshEditorViewportClient::IsShowSimpleCollisionChecked ) )
993 Вызывает CommandList->MapAction( Commands.SetShowComplexCollision, FExecuteAction::CreateSP(EditorViewportClientRef, &FStaticMeshEditorViewportClient::ToggleShowComplexCollision), FCanExecuteAction(), FIsActionChecked::CreateSP(EditorViewportClientRef, &FStaticMeshEditorViewportClient::IsShowComplexCollisionChecked))
999 Вызывает CommandList->MapAction( Commands.SetShowSockets, FExecuteAction::CreateSP( EditorViewportClientRef, &FStaticMeshEditorViewportClient::ToggleShowSockets ), FCanExecuteAction(), FIsActionChecked::CreateSP( EditorViewportClientRef, &FStaticMeshEditorViewportClient::IsShowSocketsChecked ) )
1006 Вызывает CommandList->MapAction( Commands.SetShowNormals, FExecuteAction::CreateSP( EditorViewportClientRef, &FStaticMeshEditorViewportClient::ToggleShowNormals ), FCanExecuteAction(), FIsActionChecked::CreateSP( EditorViewportClientRef, &FStaticMeshEditorViewportClient::IsShowNormalsChecked ) )
1012 Вызывает CommandList->MapAction( Commands.SetShowTangents, FExecuteAction::CreateSP( EditorViewportClientRef, &FStaticMeshEditorViewportClient::ToggleShowTangents ), FCanExecuteAction(), FIsActionChecked::CreateSP( EditorViewportClientRef, &FStaticMeshEditorViewportClient::IsShowTangentsChecked ) )
1018 Вызывает CommandList->MapAction( Commands.SetShowBinormals, FExecuteAction::CreateSP( EditorViewportClientRef, &FStaticMeshEditorViewportClient::ToggleShowBinormals ), FCanExecuteAction(), FIsActionChecked::CreateSP( EditorViewportClientRef, &FStaticMeshEditorViewportClient::IsShowBinormalsChecked ) )
1024 Вызывает CommandList->MapAction( Commands.SetShowPivot, FExecuteAction::CreateSP( EditorViewportClientRef, &FStaticMeshEditorViewportClient::ToggleShowPivot ), FCanExecuteAction(), FIsActionChecked::CreateSP( EditorViewportClientRef, &FStaticMeshEditorViewportClient::IsShowPivotChecked ) )
1030 Вызывает CommandList->MapAction( Commands.SetDrawAdditionalData, FExecuteAction::CreateSP( EditorViewportClientRef, &FStaticMeshEditorViewportClient::ToggleDrawAdditionalData ), FCanExecuteAction(), FIsActionChecked::CreateSP( EditorViewportClientRef, &FStaticMeshEditorViewportClient::IsDrawAdditionalDataChecked ) )
1036 Вызывает CommandList->MapAction( Commands.SetShowVertices, FExecuteAction::CreateSP(EditorViewportClientRef, &FStaticMeshEditorViewportClient::ToggleDrawVertices ), FCanExecuteAction(), FIsActionChecked::CreateSP(EditorViewportClientRef, &FStaticMeshEditorViewportClient::IsDrawVerticesChecked ) )
1043 Вызывает StaticMeshEditorPtr.Pin()->RegisterOnSelectedLODChanged(FOnSelectedLODChanged::CreateSP(this, &SStaticMeshEditorViewport::OnLODModelChanged), false)
1046 Объявляет — const FStaticMeshViewportLODCommands& ViewportLODMenuCommands = FStaticMeshViewportLODCommands::Get();
1049 Вызывает CommandList->MapAction( ViewportLODMenuCommands.LODAuto, FExecuteAction::CreateSP(this, &SStaticMeshEditorViewport::SetLODLevel, -1), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SStaticMeshEditorViewport::IsLODSelected, -1))
1056 Вызывает CommandList->MapAction( ViewportLODMenuCommands.LOD0, FExecuteAction::CreateSP(this, &SStaticMeshEditorViewport::SetLODLevel, 0), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SStaticMeshEditorViewport::IsLODSelected, 0))
1065 Вызывает CommandList->MapAction( Commands.SetAspectRatio_Free, FExecuteAction::CreateSP(this, &SStaticMeshEditorViewport::SetAspectRatioState, EStaticMeshEditorAspectRatio::EFree), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SStaticMeshEditorViewport::IsAspectRatio, EStaticMeshEditorAspectRatio::EFree))
1071 Вызывает CommandList->MapAction( Commands.SetAspectRatio_Platform, FExecuteAction::CreateSP(this, &SStaticMeshEditorViewport::SetAspectRatioState, EStaticMeshEditorAspectRatio::EPlatform), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SStaticMeshEditorViewport::IsAspectRatio, EStaticMeshEditorAspectRatio::EPlatform))
1077 Вызывает CommandList->MapAction( Commands.SetAspectRatio_6_13, FExecuteAction::CreateSP(this, &SStaticMeshEditorViewport::SetAspectRatioState, EStaticMeshEditorAspectRatio::E6_13), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SStaticMeshEditorViewport::IsAspectRatio, EStaticMeshEditorAspectRatio::E6_13))
1083 Вызывает CommandList->MapAction( Commands.SetAspectRatio_13_6, FExecuteAction::CreateSP(this, &SStaticMeshEditorViewport::SetAspectRatioState, EStaticMeshEditorAspectRatio::E13_6), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SStaticMeshEditorViewport::IsAspectRatio, EStaticMeshEditorAspectRatio::E13_6))
1089 Вызывает CommandList->MapAction( Commands.SetAspectRatio_1_1, FExecuteAction::CreateSP(this, &SStaticMeshEditorViewport::SetAspectRatioState, EStaticMeshEditorAspectRatio::E1_1), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SStaticMeshEditorViewport::IsAspectRatio, EStaticMeshEditorAspectRatio::E1_1))
1095 Вызывает CommandList->MapAction( Commands.SetAspectRatio_4_3, FExecuteAction::CreateSP(this, &SStaticMeshEditorViewport::SetAspectRatioState, EStaticMeshEditorAspectRatio::E4_3), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SStaticMeshEditorViewport::IsAspectRatio, EStaticMeshEditorAspectRatio::E4_3))
1101 Вызывает CommandList->MapAction( Commands.SetAspectRatio_16_10, FExecuteAction::CreateSP(this, &SStaticMeshEditorViewport::SetAspectRatioState, EStaticMeshEditorAspectRatio::E16_10), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SStaticMeshEditorViewport::IsAspectRatio, EStaticMeshEditorAspectRatio::E16_10))
1107 Вызывает CommandList->MapAction( Commands.SetAspectRatio_16_9, FExecuteAction::CreateSP(this, &SStaticMeshEditorViewport::SetAspectRatioState, EStaticMeshEditorAspectRatio::E16_9), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SStaticMeshEditorViewport::IsAspectRatio, EStaticMeshEditorAspectRatio::E16_9))
```

<a id="sym-1103275"></a>

## SStaticMeshEditorViewport::OnFocusViewportToSelection

Source/Editor/StaticMeshEditor/Private/SStaticMeshEditorViewport.cpp, строка 1114 · function

```
void SStaticMeshEditorViewport::OnFocusViewportToSelection()
```

AST · строки 1114–1163

```
1117 Объявляет — const TArray<UStaticMeshSocket*> SelectedSockets = StaticMeshEditorPtr.Pin()->GetSelectedSockets();
1119 Если (SelectedSockets.Num() && PreviewMeshComponent)
1121   Объявляет — FTransform SocketTransform;
1122   Вызывает SelectedSockets[0]->GetSocketTransform(SocketTransform, PreviewMeshComponent)
1124   Объявляет — const FVector Origin = SocketTransform.GetLocation();
1126   Объявляет — FBox Box(Origin, Origin);
1128   Перебор — for (const UStaticMeshSocket* Socket : SelectedSockets)
1130     Вызывает Socket->GetSocketTransform(SocketTransform, PreviewMeshComponent)
1132     Записывает в Box.Max.X значение FMath::Max(SocketTransform.GetLocation().X, Box.Max.X)
1133     Записывает в Box.Max.Y значение FMath::Max(SocketTransform.GetLocation().Y, Box.Max.Y)
1134     Записывает в Box.Max.Z значение FMath::Max(SocketTransform.GetLocation().Z, Box.Max.Z)
1136     Записывает в Box.Min.X значение FMath::Min(SocketTransform.GetLocation().X, Box.Min.X)
1137     Записывает в Box.Min.Y значение FMath::Min(SocketTransform.GetLocation().Y, Box.Min.Y)
1138     Записывает в Box.Min.Z значение FMath::Min(SocketTransform.GetLocation().Z, Box.Min.Z)
1141   Обновляет Box.Max операцией += с FVector(30.f)
1142   Обновляет Box.Min операцией -= с FVector(30.f)
1144   Вызывает EditorViewportClient->FocusViewportOnBox(Box)
1145   Завершает вызов без значения
1149 Объявляет — FBox Box(ForceInit);
1150 Объявляет — const bool bSelectedPrim = StaticMeshEditorPtr.Pin()->CalcSelectedPrimsAABB(Box);
1151 Если (bSelectedPrim)
1153   Вызывает EditorViewportClient->FocusViewportOnBox(Box)
1154   Завершает вызов без значения
1158 Если (PreviewMeshComponent)
1160   Вызывает EditorViewportClient->FocusViewportOnBox(PreviewMeshComponent->Bounds.GetBox())
1161   Завершает вызов без значения
```

<a id="sym-1103276"></a>

## SStaticMeshEditorViewport::BuildViewportToolbar

Source/Editor/StaticMeshEditor/Private/SStaticMeshEditorViewport.cpp, строка 1165 · function

```
TSharedPtr<SWidget> SStaticMeshEditorViewport::BuildViewportToolbar()
```

AST · строки 1165–1258

```
1168 Объявляет — const FName ViewportToolbarName = "StaticMeshEditor.ViewportToolbar";
1170 Если (!UToolMenus::Get()->IsMenuRegistered(ViewportToolbarName))
1172   Объявляет — UToolMenu* const ViewportToolbarMenu = UToolMenus::Get()->RegisterMenu( ViewportToolbarName, NAME_None /* parent */, EMultiBoxType::SlimHorizontalToolBar );
1176   Записывает в ViewportToolbarMenu->StyleName значение "ViewportToolbar"
1180   Объявляет — FToolMenuSection& LeftSection = ViewportToolbarMenu->AddSection("Left");
1181   Вызывает LeftSection.AddEntry(UE::UnrealEd::CreateTransformsSubmenu())
1182   Вызывает LeftSection.AddEntry(UE::UnrealEd::CreateSnappingSubmenu())
1187   Объявляет — FToolMenuSection& RightSection = ViewportToolbarMenu->AddSection("Right");
1188   Записывает в RightSection.Alignment значение EToolMenuSectionAlign::Last
1191   Вызывает RightSection.AddEntry(UE::UnrealEd::CreateCameraSubmenu(UE::UnrealEd::FViewportCameraMenuOptions().ShowAll()))
1195   Объявляет — const FName ViewModesMenuName = "StaticMeshEditor.ViewportToolbar.ViewModes";
1199   Объявляет — const FName ParentSubmenuName = "UnrealEd.ViewportToolbar.View";
1201   Если (!UToolMenus::Get()->IsMenuRegistered(ParentSubmenuName))
1203     Вызывает UToolMenus::Get()->RegisterMenu(ParentSubmenuName)
1207   Вызывает UToolMenus::Get()->RegisterMenu(ViewModesMenuName, ParentSubmenuName)
1210   Вызывает UE::StaticMeshEditor::ExtendViewModesSubmenu(ViewModesMenuName)
1212   Вызывает RightSection.AddEntry(UE::UnrealEd::CreateViewModesSubmenu())
1215   Вызывает RightSection.AddEntry(UE::StaticMeshEditor::CreateShowSubmenu())
1217   Вызывает RightSection.AddDynamicEntry("StaticMeshEditorAspectRatioControls", FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { if (StaticMeshEditorViewportLocals::CVarEnableStaticMeshEditorAspectRatioControl.GetValueOnGameThread()) { InSection.AddEntry(UE::StaticMeshEditor::CreateAspectRatioSubmenu()); } }))
1225   Вызывает RightSection.AddEntry(UE::StaticMeshEditor::CreateLODSubmenu())
1226   Вызывает RightSection.AddEntry(UE::UnrealEd::CreatePerformanceAndScalabilitySubmenu())
1230   Объявляет — const FName PreviewSceneMenuName = "StaticMeshEditor.ViewportToolbar.AssetViewerProfile";
1231   Вызывает RightSection.AddEntry(UE::UnrealEd::CreateAssetViewerProfileSubmenu())
1232   Вызывает UE::AdvancedPreviewScene::Menus::ExtendAdvancedPreviewSceneSettings(PreviewSceneMenuName)
1233   Вызывает UE::UnrealEd::ExtendPreviewSceneSettingsWithTabEntry(PreviewSceneMenuName)
1238 Объявляет — FToolMenuContext ViewportToolbarContext;
1240 Вызывает ViewportToolbarContext.AppendCommandList(PreviewScene->GetCommandList())
1241 Вызывает ViewportToolbarContext.AppendCommandList(GetCommandList())
1245 Объявляет — UUnrealEdViewportToolbarContext* const ContextObject = UE::UnrealEd::CreateViewportToolbarDefaultContext(SharedThis(this));
1248 Записывает в ContextObject->bShowCoordinateSystemControls значение false
1250 Записывает в ContextObject->AssetEditorToolkit значение StaticMeshEditorPtr
1251 Записывает в ContextObject->PreviewSettingsTabId значение FStaticMeshEditor::PreviewSceneSettingsTabId
1253 Вызывает ViewportToolbarContext.AddObject(ContextObject)
1257 Возвращает UToolMenus::Get()->GenerateWidget(ViewportToolbarName, ViewportToolbarContext)
```

<a id="sym-1103277"></a>

## SStaticMeshEditorViewport::BuildViewportToolbar::__anoncf1fc6b00202

Source/Editor/StaticMeshEditor/Private/SStaticMeshEditorViewport.cpp, строка 1218 · function

```
SStaticMeshEditorViewport::BuildViewportToolbar::__anoncf1fc6b00202(FToolMenuSection& InSection)
```

Лямбда AST · строки 1218–1223

```
1217 Захват лямбды — []
1219 Если (StaticMeshEditorViewportLocals::CVarEnableStaticMeshEditorAspectRatioControl.GetValueOnGameThread())
1221   Вызывает InSection.AddEntry(UE::StaticMeshEditor::CreateAspectRatioSubmenu())
```

<a id="sym-1103278"></a>

## SStaticMeshEditorViewport::SLATE_BEGIN_ARGS

Source/Editor/StaticMeshEditor/Private/SStaticMeshEditorViewport.h, строка 45 · function

```
SStaticMeshEditorViewport::SLATE_BEGIN_ARGS(SStaticMeshEditorViewport)
```

AST · строки 45–45

```
45 Пустое тело функции.
```

<a id="sym-1103279"></a>

## SStaticMeshEditorViewport::SLATE_ARGUMENT

Source/Editor/StaticMeshEditor/Private/SStaticMeshEditorViewport.h, строка 46 · prototype

```
SStaticMeshEditorViewport::SLATE_ARGUMENT(TWeakPtr<IStaticMeshEditor>,StaticMeshEditor)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1103280"></a>

## SStaticMeshEditorViewport::SStaticMeshEditorViewport

Source/Editor/StaticMeshEditor/Private/SStaticMeshEditorViewport.h, строка 50 · prototype

```
SStaticMeshEditorViewport::SStaticMeshEditorViewport()
```

[Разбор связанной реализации](symbols-1104.md#sym-1103222)

<a id="sym-1103281"></a>

## SStaticMeshEditorViewport::AddReferencedObjects

Source/Editor/StaticMeshEditor/Private/SStaticMeshEditorViewport.h, строка 54 · prototype

```
void SStaticMeshEditorViewport::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103228)

Комментарий исходника

```
FGCObject interface
```

<a id="sym-1103282"></a>

## SStaticMeshEditorViewport::GetReferencerName

Source/Editor/StaticMeshEditor/Private/SStaticMeshEditorViewport.h, строка 55 · function

```
FString SStaticMeshEditorViewport::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "SStaticMeshEditorViewport". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–58

```
57 Возвращает TEXT("SStaticMeshEditorViewport")
```

<a id="sym-1103283"></a>

## SStaticMeshEditorViewport::UpdatePreviewSocketMeshes

Source/Editor/StaticMeshEditor/Private/SStaticMeshEditorViewport.h, строка 62 · prototype

```
void SStaticMeshEditorViewport::UpdatePreviewSocketMeshes()
```

[Разбор связанной реализации](symbols-1104.md#sym-1103244)

Комментарий исходника

```
Constructs, destroys, and updates preview mesh components based on the preview static mesh's sockets.
```

<a id="sym-1103284"></a>

## SStaticMeshEditorViewport::RefreshViewport

Source/Editor/StaticMeshEditor/Private/SStaticMeshEditorViewport.h, строка 64 · prototype

```
void SStaticMeshEditorViewport::RefreshViewport()
```

[Разбор связанной реализации](symbols-1104.md#sym-1103229)

<a id="sym-1103285"></a>

## SStaticMeshEditorViewport::ForceLODLevel

Source/Editor/StaticMeshEditor/Private/SStaticMeshEditorViewport.h, строка 77 · prototype

```
void SStaticMeshEditorViewport::ForceLODLevel(int32 InForcedLOD)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103259)

Комментарий исходника

```
Forces a specific LOD level onto the static mesh component.

@param	InForcedLOD			The desired LOD to be forced to.
```

<a id="sym-1103286"></a>

## SStaticMeshEditorViewport::GetCurrentLOD

Source/Editor/StaticMeshEditor/Private/SStaticMeshEditorViewport.h, строка 86 · prototype

```
int32 SStaticMeshEditorViewport::GetCurrentLOD() const
```

[Разбор связанной реализации](symbols-1104.md#sym-1103260)

Комментарий исходника

```
Query LOD level of static mesh component
```

<a id="sym-1103287"></a>

## SStaticMeshEditorViewport::GetLODCount

Source/Editor/StaticMeshEditor/Private/SStaticMeshEditorViewport.h, строка 87 · prototype

```
int32 SStaticMeshEditorViewport::GetLODCount() const
```

[Разбор связанной реализации](symbols-1104.md#sym-1103268)

<a id="sym-1103288"></a>

## SStaticMeshEditorViewport::IsLODSelected

Source/Editor/StaticMeshEditor/Private/SStaticMeshEditorViewport.h, строка 88 · prototype

```
bool SStaticMeshEditorViewport::IsLODSelected(int32 LODIndex) const
```

[Разбор связанной реализации](symbols-1104.md#sym-1103261)

<a id="sym-1103289"></a>

## SStaticMeshEditorViewport::SetLODLevel

Source/Editor/StaticMeshEditor/Private/SStaticMeshEditorViewport.h, строка 89 · prototype

```
void SStaticMeshEditorViewport::SetLODLevel(int32 LODIndex)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103262)

<a id="sym-1103290"></a>

## SStaticMeshEditorViewport::FillLODCommands

Source/Editor/StaticMeshEditor/Private/SStaticMeshEditorViewport.h, строка 90 · prototype

```
void SStaticMeshEditorViewport::FillLODCommands(TArray<TSharedPtr<FUICommandInfo>> & Commands)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103263)

<a id="sym-1103291"></a>

## SStaticMeshEditorViewport::GetAutoLODStartingIndex

Source/Editor/StaticMeshEditor/Private/SStaticMeshEditorViewport.h, строка 91 · function

```
int32 SStaticMeshEditorViewport::GetAutoLODStartingIndex() const
```

AST · строки 91–91

```
91 Возвращает 1
```

<a id="sym-1103292"></a>

## SStaticMeshEditorViewport::OnLODModelChanged

Source/Editor/StaticMeshEditor/Private/SStaticMeshEditorViewport.h, строка 94 · prototype

```
void SStaticMeshEditorViewport::OnLODModelChanged()
```

[Разбор связанной реализации](symbols-1104.md#sym-1103264)

<a id="sym-1103293"></a>

## SStaticMeshEditorViewport::SetCurrentScreenPercentage

Source/Editor/StaticMeshEditor/Private/SStaticMeshEditorViewport.h, строка 96 · prototype

```
void SStaticMeshEditorViewport::SetCurrentScreenPercentage(float ScreenPercentage)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103265)

<a id="sym-1103294"></a>

## SStaticMeshEditorViewport::GetScreenPercentageForLOD

Source/Editor/StaticMeshEditor/Private/SStaticMeshEditorViewport.h, строка 97 · prototype

```
float SStaticMeshEditorViewport::GetScreenPercentageForLOD(int LODIndex)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103266)

<a id="sym-1103295"></a>

## SStaticMeshEditorViewport::GetCurrentMinimumLOD

Source/Editor/StaticMeshEditor/Private/SStaticMeshEditorViewport.h, строка 98 · prototype

```
int32 SStaticMeshEditorViewport::GetCurrentMinimumLOD() const
```

[Разбор связанной реализации](symbols-1104.md#sym-1103267)

<a id="sym-1103296"></a>

## SStaticMeshEditorViewport::GetStaticMeshComponent

Source/Editor/StaticMeshEditor/Private/SStaticMeshEditorViewport.h, строка 101 · prototype

```
UStaticMeshComponent * SStaticMeshEditorViewport::GetStaticMeshComponent() const
```

[Разбор связанной реализации](symbols-1104.md#sym-1103248)

Комментарий исходника

```
Retrieves the static mesh component.
```

<a id="sym-1103297"></a>

## SStaticMeshEditorViewport::SetPreviewMesh

Source/Editor/StaticMeshEditor/Private/SStaticMeshEditorViewport.h, строка 108 · prototype

```
void SStaticMeshEditorViewport::SetPreviewMesh(UStaticMesh * InStaticMesh)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103245)

Комментарий исходника

```
Sets up the static mesh that the Static Mesh editor is viewing.

@param	InStaticMesh		The static mesh being viewed in the editor.
```

<a id="sym-1103298"></a>

## SStaticMeshEditorViewport::UpdatePreviewMesh

Source/Editor/StaticMeshEditor/Private/SStaticMeshEditorViewport.h, строка 115 · prototype

```
void SStaticMeshEditorViewport::UpdatePreviewMesh(UStaticMesh * InStaticMesh,bool bResetCamera=true)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103246)

Комментарий исходника

```
Updates the preview mesh and other viewport specfic settings that go with it.

@param	InStaticMesh		The static mesh being viewed in the editor.
```

<a id="sym-1103299"></a>

## SStaticMeshEditorViewport::GetSelectedEdges

Source/Editor/StaticMeshEditor/Private/SStaticMeshEditorViewport.h, строка 118 · prototype

```
TSet<int32> & SStaticMeshEditorViewport::GetSelectedEdges()
```

[Разбор связанной реализации](symbols-1104.md#sym-1103269)

Комментарий исходника

```
Retrieves the selected edge set.
```

<a id="sym-1103300"></a>

## SStaticMeshEditorViewport::GetViewportClient

Source/Editor/StaticMeshEditor/Private/SStaticMeshEditorViewport.h, строка 121 · prototype

```
class:FStaticMeshEditorViewportClient & SStaticMeshEditorViewport::GetViewportClient()
```

[Разбор связанной реализации](symbols-1104.md#sym-1103270)

Комментарий исходника

```
@return The editor viewport client
```

<a id="sym-1103301"></a>

## SStaticMeshEditorViewport::SetParentTab

Source/Editor/StaticMeshEditor/Private/SStaticMeshEditorViewport.h, строка 124 · function

```
void SStaticMeshEditorViewport::SetParentTab(TSharedRef<SDockTab> InParentTab)
```

Выполняет присваивание ParentTab из InParentTab. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 124–124

```
124 Записывает в ParentTab значение InParentTab
```

<a id="sym-1103302"></a>

## SStaticMeshEditorViewport::FOverlayTextItem::FOverlayTextItem

Source/Editor/StaticMeshEditor/Private/SStaticMeshEditorViewport.h, строка 129 · function

```
SStaticMeshEditorViewport::FOverlayTextItem::FOverlayTextItem(const FText & InText,bool bInIsWarning=false,bool bInIsCustomFormat=false)
```

AST · строки 129–131

```
130 Инициализирует — : Text(InText), bIsWarning(bInIsWarning), bIsCustomFormat(bInIsCustomFormat)
131 Пустое тело функции.
```

<a id="sym-1103303"></a>

## SStaticMeshEditorViewport::PopulateOverlayText

Source/Editor/StaticMeshEditor/Private/SStaticMeshEditorViewport.h, строка 139 · prototype

```
void SStaticMeshEditorViewport::PopulateOverlayText(const TArrayView<FOverlayTextItem> TextItems)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103224)

Комментарий исходника

```
Specifies an array of text items which will be added to the viewport overlay
```

<a id="sym-1103304"></a>

## SStaticMeshEditorViewport::GetViewportWidget

Source/Editor/StaticMeshEditor/Private/SStaticMeshEditorViewport.h, строка 142 · prototype

```
TSharedRef<class SEditorViewport> SStaticMeshEditorViewport::GetViewportWidget()
```

[Разбор связанной реализации](symbols-1104.md#sym-1103225)

Комментарий исходника

```
ICommonEditorViewportToolbarInfoProvider interface
```

<a id="sym-1103305"></a>

## SStaticMeshEditorViewport::GetExtenders

Source/Editor/StaticMeshEditor/Private/SStaticMeshEditorViewport.h, строка 143 · prototype

```
TSharedPtr<FExtender> SStaticMeshEditorViewport::GetExtenders() const
```

[Разбор связанной реализации](symbols-1104.md#sym-1103226)

<a id="sym-1103306"></a>

## SStaticMeshEditorViewport::OnFloatingButtonClicked

Source/Editor/StaticMeshEditor/Private/SStaticMeshEditorViewport.h, строка 144 · prototype

```
void SStaticMeshEditorViewport::OnFloatingButtonClicked()
```

[Разбор связанной реализации](symbols-1104.md#sym-1103227)

<a id="sym-1103307"></a>

## SStaticMeshEditorViewport::GetPreviewScene

Source/Editor/StaticMeshEditor/Private/SStaticMeshEditorViewport.h, строка 148 · function

```
TSharedRef<FAdvancedPreviewScene> SStaticMeshEditorViewport::GetPreviewScene()
```

Возвращает результат PreviewScene.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 148–148

```
148 Возвращает PreviewScene.ToSharedRef()
```

<a id="sym-1103308"></a>

## SStaticMeshEditorViewport::GetViewportOverlay

Source/Editor/StaticMeshEditor/Private/SStaticMeshEditorViewport.h, строка 150 · function

```
TSharedPtr<SOverlay> SStaticMeshEditorViewport::GetViewportOverlay()
```

AST · строки 150–150

```
150 Возвращает ViewportOverlay
```

<a id="sym-1103309"></a>

## SStaticMeshEditorViewport::MakeEditorViewportClient

Source/Editor/StaticMeshEditor/Private/SStaticMeshEditorViewport.h, строка 154 · prototype

```
TSharedRef<FEditorViewportClient> SStaticMeshEditorViewport::MakeEditorViewportClient()
```

[Разбор связанной реализации](symbols-1104.md#sym-1103271)

Комментарий исходника

```
SEditorViewport interface
```

<a id="sym-1103310"></a>

## SStaticMeshEditorViewport::OnGetViewportContentVisibility

Source/Editor/StaticMeshEditor/Private/SStaticMeshEditorViewport.h, строка 155 · prototype

```
EVisibility SStaticMeshEditorViewport::OnGetViewportContentVisibility() const
```

[Разбор связанной реализации](symbols-1104.md#sym-1103273)

<a id="sym-1103311"></a>

## SStaticMeshEditorViewport::BindCommands

Source/Editor/StaticMeshEditor/Private/SStaticMeshEditorViewport.h, строка 156 · prototype

```
void SStaticMeshEditorViewport::BindCommands()
```

[Разбор связанной реализации](symbols-1104.md#sym-1103274)

<a id="sym-1103312"></a>

## SStaticMeshEditorViewport::OnFocusViewportToSelection

Source/Editor/StaticMeshEditor/Private/SStaticMeshEditorViewport.h, строка 157 · prototype

```
void SStaticMeshEditorViewport::OnFocusViewportToSelection()
```

[Разбор связанной реализации](symbols-1104.md#sym-1103275)

<a id="sym-1103313"></a>

## SStaticMeshEditorViewport::BuildViewportToolbar

Source/Editor/StaticMeshEditor/Private/SStaticMeshEditorViewport.h, строка 158 · prototype

```
TSharedPtr<SWidget> SStaticMeshEditorViewport::BuildViewportToolbar()
```

[Разбор связанной реализации](symbols-1104.md#sym-1103276)

<a id="sym-1103314"></a>

## SStaticMeshEditorViewport::CreatePreviewProfileController

Source/Editor/StaticMeshEditor/Private/SStaticMeshEditorViewport.h, строка 159 · prototype

```
TSharedPtr<IPreviewProfileController> SStaticMeshEditorViewport::CreatePreviewProfileController()
```

[Разбор связанной реализации](symbols-1104.md#sym-1103272)

<a id="sym-1103315"></a>

## SStaticMeshEditorViewport::PopulateViewportOverlays

Source/Editor/StaticMeshEditor/Private/SStaticMeshEditorViewport.h, строка 160 · prototype

```
void SStaticMeshEditorViewport::PopulateViewportOverlays(TSharedRef<SOverlay> Overlay)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103221)

<a id="sym-1103316"></a>

## SStaticMeshEditorViewport::SetViewModeVertexColor

Source/Editor/StaticMeshEditor/Private/SStaticMeshEditorViewport.h, строка 165 · prototype

```
void SStaticMeshEditorViewport::SetViewModeVertexColor()
```

[Разбор связанной реализации](symbols-1104.md#sym-1103251)

Комментарий исходника

```
Callback for toggling the vertex color show flag.
```

<a id="sym-1103317"></a>

## SStaticMeshEditorViewport::IsInViewModeVertexColorChecked

Source/Editor/StaticMeshEditor/Private/SStaticMeshEditorViewport.h, строка 168 · prototype

```
bool SStaticMeshEditorViewport::IsInViewModeVertexColorChecked() const
```

[Разбор связанной реализации](symbols-1104.md#sym-1103254)

Комментарий исходника

```
Callback for checking the vertex color show flag.
```

<a id="sym-1103318"></a>

## SStaticMeshEditorViewport::SetViewModeWireframe

Source/Editor/StaticMeshEditor/Private/SStaticMeshEditorViewport.h, строка 171 · prototype

```
void SStaticMeshEditorViewport::SetViewModeWireframe()
```

[Разбор связанной реализации](symbols-1104.md#sym-1103249)

Комментарий исходника

```
Callback for toggling the wireframe mode.
```

<a id="sym-1103319"></a>

## SStaticMeshEditorViewport::IsInViewModeWireframeChecked

Source/Editor/StaticMeshEditor/Private/SStaticMeshEditorViewport.h, строка 174 · prototype

```
bool SStaticMeshEditorViewport::IsInViewModeWireframeChecked() const
```

[Разбор связанной реализации](symbols-1104.md#sym-1103250)

Комментарий исходника

```
Callback for checking the wireframe flag.
```

<a id="sym-1103320"></a>

## SStaticMeshEditorViewport::IsVisible

Source/Editor/StaticMeshEditor/Private/SStaticMeshEditorViewport.h, строка 179 · prototype

```
bool SStaticMeshEditorViewport::IsVisible() const
```

[Разбор связанной реализации](symbols-1104.md#sym-1103247)

Комментарий исходника

```
Determines the visibility of the viewport.
```

<a id="sym-1103321"></a>

## SStaticMeshEditorViewport::SetViewModeVertexColorImplementation

Source/Editor/StaticMeshEditor/Private/SStaticMeshEditorViewport.h, строка 182 · prototype

```
void SStaticMeshEditorViewport::SetViewModeVertexColorImplementation(bool bValue)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103252)

Комментарий исходника

```
Implementation of the SetViewModeVertexColor, used to apply the vertex color show flag.
```

<a id="sym-1103322"></a>

## SStaticMeshEditorViewport::SetViewModeVertexColorSubImplementation

Source/Editor/StaticMeshEditor/Private/SStaticMeshEditorViewport.h, строка 185 · prototype

```
void SStaticMeshEditorViewport::SetViewModeVertexColorSubImplementation(bool bValue)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103253)

Комментарий исходника

```
Applies the vertex color show flag only.
```

<a id="sym-1103323"></a>

## SStaticMeshEditorViewport::SetViewModePhysicalMaterialMasks

Source/Editor/StaticMeshEditor/Private/SStaticMeshEditorViewport.h, строка 188 · prototype

```
void SStaticMeshEditorViewport::SetViewModePhysicalMaterialMasks()
```

[Разбор связанной реализации](symbols-1104.md#sym-1103255)

Комментарий исходника

```
Callback for toggling the physical material mask show flag.
```

<a id="sym-1103324"></a>

## SStaticMeshEditorViewport::SetViewModePhysicalMaterialMasksImplementation

Source/Editor/StaticMeshEditor/Private/SStaticMeshEditorViewport.h, строка 191 · prototype

```
void SStaticMeshEditorViewport::SetViewModePhysicalMaterialMasksImplementation(bool bValue)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103256)

Комментарий исходника

```
Implementation of the SetViewModeVertexColor, used to apply the physical material mask show flag.
```

<a id="sym-1103325"></a>

## SStaticMeshEditorViewport::SetViewModePhysicalMaterialMasksSubImplementation

Source/Editor/StaticMeshEditor/Private/SStaticMeshEditorViewport.h, строка 194 · prototype

```
void SStaticMeshEditorViewport::SetViewModePhysicalMaterialMasksSubImplementation(bool bValue)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103257)

Комментарий исходника

```
Applies the physical material mask show flag only.
```

<a id="sym-1103326"></a>

## SStaticMeshEditorViewport::IsInViewModePhysicalMaterialMasksChecked

Source/Editor/StaticMeshEditor/Private/SStaticMeshEditorViewport.h, строка 197 · prototype

```
bool SStaticMeshEditorViewport::IsInViewModePhysicalMaterialMasksChecked() const
```

[Разбор связанной реализации](symbols-1104.md#sym-1103258)

Комментарий исходника

```
Callback for checking the physical material mask show flag.
```

<a id="sym-1103327"></a>

## SStaticMeshEditorViewport::OnObjectPropertyChanged

Source/Editor/StaticMeshEditor/Private/SStaticMeshEditorViewport.h, строка 200 · prototype

```
void SStaticMeshEditorViewport::OnObjectPropertyChanged(UObject * ObjectBeingModified,FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103230)

Комментарий исходника

```
Callback for updating preview socket meshes if the static mesh or socket has been modified.
```

<a id="sym-1103328"></a>

## SStaticMeshEditorViewport::PreviewComponentSelectionOverride

Source/Editor/StaticMeshEditor/Private/SStaticMeshEditorViewport.h, строка 203 · prototype

```
bool SStaticMeshEditorViewport::PreviewComponentSelectionOverride(const UPrimitiveComponent * InComponent) const
```

[Разбор связанной реализации](symbols-1104.md#sym-1103231)

Комментарий исходника

```
Override for preview component selection to inform the editor we consider it selected.
```

<a id="sym-1103329"></a>

## SStaticMeshEditorViewport::ToggleShowNaniteFallback

Source/Editor/StaticMeshEditor/Private/SStaticMeshEditorViewport.h, строка 205 · prototype

```
void SStaticMeshEditorViewport::ToggleShowNaniteFallback()
```

[Разбор связанной реализации](symbols-1104.md#sym-1103232)

<a id="sym-1103330"></a>

## SStaticMeshEditorViewport::IsShowNaniteFallbackChecked

Source/Editor/StaticMeshEditor/Private/SStaticMeshEditorViewport.h, строка 207 · prototype

```
bool SStaticMeshEditorViewport::IsShowNaniteFallbackChecked() const
```

[Разбор связанной реализации](symbols-1104.md#sym-1103233)

<a id="sym-1103331"></a>

## SStaticMeshEditorViewport::IsShowNaniteFallbackVisible

Source/Editor/StaticMeshEditor/Private/SStaticMeshEditorViewport.h, строка 209 · prototype

```
bool SStaticMeshEditorViewport::IsShowNaniteFallbackVisible() const
```

[Разбор связанной реализации](symbols-1104.md#sym-1103234)

<a id="sym-1103332"></a>

## SStaticMeshEditorViewport::ToggleShowDistanceField

Source/Editor/StaticMeshEditor/Private/SStaticMeshEditorViewport.h, строка 211 · prototype

```
void SStaticMeshEditorViewport::ToggleShowDistanceField()
```

[Разбор связанной реализации](symbols-1104.md#sym-1103235)

<a id="sym-1103333"></a>

## SStaticMeshEditorViewport::IsShowDistanceFieldChecked

Source/Editor/StaticMeshEditor/Private/SStaticMeshEditorViewport.h, строка 213 · prototype

```
bool SStaticMeshEditorViewport::IsShowDistanceFieldChecked() const
```

[Разбор связанной реализации](symbols-1104.md#sym-1103236)

<a id="sym-1103334"></a>

## SStaticMeshEditorViewport::IsShowDistanceFieldVisible

Source/Editor/StaticMeshEditor/Private/SStaticMeshEditorViewport.h, строка 215 · prototype

```
bool SStaticMeshEditorViewport::IsShowDistanceFieldVisible() const
```

[Разбор связанной реализации](symbols-1104.md#sym-1103237)

<a id="sym-1103335"></a>

## SStaticMeshEditorViewport::ToggleShowRayTracingFallback

Source/Editor/StaticMeshEditor/Private/SStaticMeshEditorViewport.h, строка 217 · prototype

```
void SStaticMeshEditorViewport::ToggleShowRayTracingFallback()
```

[Разбор связанной реализации](symbols-1104.md#sym-1103238)

<a id="sym-1103336"></a>

## SStaticMeshEditorViewport::IsShowRayTracingFallbackChecked

Source/Editor/StaticMeshEditor/Private/SStaticMeshEditorViewport.h, строка 219 · prototype

```
bool SStaticMeshEditorViewport::IsShowRayTracingFallbackChecked() const
```

[Разбор связанной реализации](symbols-1104.md#sym-1103239)

<a id="sym-1103337"></a>

## SStaticMeshEditorViewport::IsShowRayTracingFallbackVisible

Source/Editor/StaticMeshEditor/Private/SStaticMeshEditorViewport.h, строка 221 · prototype

```
bool SStaticMeshEditorViewport::IsShowRayTracingFallbackVisible() const
```

[Разбор связанной реализации](symbols-1104.md#sym-1103240)

<a id="sym-1103338"></a>

## SStaticMeshEditorViewport::SetFloorAndEnvironmentVisibility

Source/Editor/StaticMeshEditor/Private/SStaticMeshEditorViewport.h, строка 223 · prototype

```
void SStaticMeshEditorViewport::SetFloorAndEnvironmentVisibility(bool bVisible)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103241)

<a id="sym-1103339"></a>

## SStaticMeshEditorViewport::SetAspectRatioState

Source/Editor/StaticMeshEditor/Private/SStaticMeshEditorViewport.h, строка 225 · prototype

```
void SStaticMeshEditorViewport::SetAspectRatioState(EStaticMeshEditorAspectRatio TestAspectRatio)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103242)

<a id="sym-1103340"></a>

## SStaticMeshEditorViewport::IsAspectRatio

Source/Editor/StaticMeshEditor/Private/SStaticMeshEditorViewport.h, строка 227 · prototype

```
bool SStaticMeshEditorViewport::IsAspectRatio(EStaticMeshEditorAspectRatio TestAspectRatio) const
```

[Разбор связанной реализации](symbols-1104.md#sym-1103243)

<a id="sym-1103341"></a>

## SStaticMeshLODVisualizerWidget::Construct

Source/Editor/StaticMeshEditor/Private/SStaticMeshLODVisualizerWidget.cpp, строка 38 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void SStaticMeshLODVisualizerWidget::Construct(const FArguments & InArgs)
```

AST · строки 38–306

```
40 Вызывает SliderValue.BindLambda([this]() { return ScreenPercentage; })
41 Вызывает PercentAbove.BindLambda([this]() { return 1-ScreenPercentage; })
42 Вызывает PercentBelow.BindLambda([this]() { return ScreenPercentage; })
44 Вызывает NaniteOverlayVisibility.BindLambda([this]() { return (IsNaniteOverlayActive()) ? EVisibility::Visible : EVisibility::Collapsed; })
46 Вызывает PerLODData.SetNum(8)
48 Цикл — for (int32 LODIndex = 0; LODIndex < 8; ++LODIndex)
50   Вызывает PerLODData[LODIndex].ActivationPercentage.BindLambda([this, LODIndex]() { return ComputeLODSectionFill(LODIndex); })
51   Вызывает PerLODData[LODIndex].Visibility.BindLambda([this, LODIndex]() { return NumLODs > LODIndex ? EVisibility::Visible : EVisibility::Collapsed; })
52   Вызывает PerLODData[LODIndex].Color.BindLambda([this, LODIndex]() { float ReductionFactor = ((ActiveLOD == LODIndex || ActiveLOD == -1) && !IsNaniteOverlayActive()) ? 1.0 : 0.5; return FSlateColor(ReductionFactor * LODVisualizerWidgetLocals::LODColors[LODIndex]); })
57   Вызывает PerLODData[LODIndex].MinimalLODVisibility.BindLambda([this, LODIndex]() { return (MinimumLOD > LODIndex) ? EVisibility::Visible : EVisibility::Hidden; })
58   Вызывает PerLODData[LODIndex].ToolTip.BindLambda([this, LODIndex]() { if (((ActiveLOD == LODIndex || ActiveLOD == -1) && !IsNaniteOverlayActive())) { if (MinimumLOD > LODIndex) { return LOCTEXT("MinimumLODTooltip", "Disabled on this Platform due to Minimum LOD restrictions"); } else { return FText::Format(LOCTEXT("NormalLODTooltip", "LOD {0} Visible At {1}"), LODIndex, PerLODData[LODIndex].ScreenPercentage); } } return FText(); })
75 Объявляет — FNumberFormattingOptions Options;
76 Записывает в Options.MaximumFractionalDigits значение 3
77 Записывает в Options.MinimumFractionalDigits значение 3
80 Операция — ChildSlot [ SNew(SExpandableArea) .MinWidth(80) .BodyBorderImage(FAppStyle::Get().GetBrush("FloatingBorder")) .HeaderContent() [ SNew(STextBlock) .Text( LOCTEXT( "WidgetLabel", "Show LOD Meter" )) ] .BodyContent() [ SNew(SBox) .HAlign(EHorizontalAlignment::HAlign_Fill) .VAlign(EVerticalAlignment::VAlign_Fill) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock) .Font(FCoreStyle::Get().GetFontStyle("Font.Bold")) .Text_Lambda([this]() { return FText::Format(LOCTEXT("PlatformLabel", "Platform: {0}"), FText::FromString(CurrentPlatform)); }) ] + SVerticalBox::Slot() .FillHeight(1.0) .HAlign(HAlign_Center) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0, 8) [ SNew(SVerticalBox) + SVerticalBox::Slot() .FillHeight(PercentAbove) [ SNew(SBorder) .BorderImage(FStaticMeshEditorStyle::Get().GetBrush("StaticMeshEditor.LODMeter.NoBrush")) ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Right) [ SNew(SBox) .WidthOverride(30) [ SNew(STextBlock) .ColorAndOpacity(FSlateColor(FColor::White)) .Text_Lambda([this, Options]() { return FText::Format(LOCTEXT("ScreenPercent_Label", "{0}"), FText::AsNumber(ScreenPercentage, &Options)); }) ] ] + SVerticalBox::Slot() .FillHeight(PercentBelow) [ SNew(SBorder) .BorderImage(FStaticMeshEditorStyle::Get().GetBrush("StaticMeshEditor.LODMeter.NoBrush")) ] ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SSlider) .Orientation(EOrientation::Orient_Vertical) .Locked(true) .Value(SliderValue) .Style(FStaticMeshEditorStyle::Get(), "StaticMeshEditor.LODMeter.SliderStyle") ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SBox) .WidthOverride(50) [ SNew(SOverlay) + SOverlay::Slot() .Padding(0, 15) [ SAssignNew(LODSlotDisplay, SVerticalBox) ] + SOverlay::Slot() .Padding(0, 15) [ SNew(SHorizontalBox) .Visibility(NaniteOverlayVisibility) .ToolTipText(LOCTEXT("NaniteLODTooltip", "Nanite replaces traditional LODs on this Platform.")) + SHorizontalBox::Slot() .FillWidth(1) [ SNew(SBorder) .Visibility(EVisibility::Hidden) .BorderImage(FCoreStyle::Get().GetBrush("WhiteBrush")) ] + SHorizontalBox::Slot() .FillWidth(5) [ SNew(SBox) .WidthOverride(150) [ SNew(SBorder) .BorderImage(FCoreStyle::Get().GetBrush("WhiteBrush")) .BorderBackgroundColor(FColor(200, 200, 200)) .ForegroundColor(FSlateColor(FColor::Black)) .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ SNew(STextBlock) .RenderTransform(FSlateRenderTransform(FQuat2f(FMath::DegreesToRadians(90)), FVector2f::Zero())) .RenderTransformPivot(FVector2d(.5,.5)) .Font(FCoreStyle::Get().GetFontStyle("Font.Large.Bold")) .Text(LOCTEXT("NaniteLabel", "Nanite LOD")) .Clipping(EWidgetClipping::Inherit) ] ] ] + SHorizontalBox::Slot() .FillWidth(1) [ SNew(SBorder) .Visibility(EVisibility::Hidden) .BorderImage(FCoreStyle::Get().GetBrush("WhiteBrush")) ] ] + SOverlay::Slot() .Padding(0, 15) [ SNew(SVerticalBox) .Visibility(EVisibility::HitTestInvisible) + SVerticalBox::Slot() .FillHeight(PercentAbove) [ SNew(SBorder) ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SBorder) .Padding(0.0, 0.5, 0.0, 0.5) .BorderImage(FCoreStyle::Get().GetBrush("WhiteBrush")) .BorderBackgroundColor(FSlateColor(FLinearColor(0,0,0))) ] + SVerticalBox::Slot() .FillHeight(PercentBelow) [ SNew(SBorder) ] ] ] ] ] ] ] ]
257 Цикл — for (int32 LODIndex = 0; LODIndex < 8; ++LODIndex)
259   Операция — LODSlotDisplay->AddSlot() .FillHeight(PerLODData[LODIndex].ActivationPercentage) [ SNew(SBorder) .Visibility(PerLODData[LODIndex].Visibility) .BorderImage(FCoreStyle::Get().GetBrush("WhiteBrush")) .BorderBackgroundColor(PerLODData[LODIndex].Color) .ForegroundColor(FSlateColor(FColor::Black)) .ToolTipText(PerLODData[LODIndex].ToolTip) .VAlign(VAlign_Fill) .HAlign(HAlign_Fill) .Padding(0) [ SNew(SOverlay) .ToolTipText(PerLODData[LODIndex].ToolTip) + SOverlay::Slot() .VAlign(VAlign_Fill) .HAlign(HAlign_Fill) [ SNew(SBorder) .Visibility(PerLODData[LODIndex].MinimalLODVisibility) .BorderImage(FStaticMeshEditorStyle::Get().GetBrush("StaticMeshEditor.LODMeter.DisabledBrush")) .BorderBackgroundColor(PerLODData[LODIndex].Color) .ToolTipText(PerLODData[LODIndex].ToolTip) .VAlign(VAlign_Center) .HAlign(HAlign_Center) ] + SOverlay::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ SNew(STextBlock) .Text( FText::Format( LOCTEXT("LOD_Label", "LOD {0}"), LODIndex )) .ToolTipText(PerLODData[LODIndex].ToolTip) ] + SOverlay::Slot() .VAlign(VAlign_Fill) .HAlign(HAlign_Fill) [ SNew(SBox) .ToolTipText(PerLODData[LODIndex].ToolTip) ] ] ]
```

<a id="sym-1103342"></a>

## SStaticMeshLODVisualizerWidget::Construct::__anon23421cba0102

Source/Editor/StaticMeshEditor/Private/SStaticMeshLODVisualizerWidget.cpp, строка 40 · function

```
SStaticMeshLODVisualizerWidget::Construct::__anon23421cba0102()
```

Лямбда AST · строки 40–40

```
40 Захват лямбды — [this]
40 Возвращает ScreenPercentage
```

<a id="sym-1103343"></a>

## SStaticMeshLODVisualizerWidget::Construct::__anon23421cba0202

Source/Editor/StaticMeshEditor/Private/SStaticMeshLODVisualizerWidget.cpp, строка 41 · function

```
SStaticMeshLODVisualizerWidget::Construct::__anon23421cba0202()
```

Лямбда AST · строки 41–41

```
41 Захват лямбды — [this]
41 Возвращает 1-ScreenPercentage
```

<a id="sym-1103344"></a>

## SStaticMeshLODVisualizerWidget::Construct::__anon23421cba0302

Source/Editor/StaticMeshEditor/Private/SStaticMeshLODVisualizerWidget.cpp, строка 42 · function

```
SStaticMeshLODVisualizerWidget::Construct::__anon23421cba0302()
```

Лямбда AST · строки 42–42

```
42 Захват лямбды — [this]
42 Возвращает ScreenPercentage
```

<a id="sym-1103345"></a>

## SStaticMeshLODVisualizerWidget::Construct::__anon23421cba0402

Source/Editor/StaticMeshEditor/Private/SStaticMeshLODVisualizerWidget.cpp, строка 44 · function

```
SStaticMeshLODVisualizerWidget::Construct::__anon23421cba0402()
```

Лямбда AST · строки 44–44

```
44 Захват лямбды — [this]
44 Возвращает (IsNaniteOverlayActive()) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1103346"></a>

## SStaticMeshLODVisualizerWidget::Construct::__anon23421cba0502

Source/Editor/StaticMeshEditor/Private/SStaticMeshLODVisualizerWidget.cpp, строка 50 · function

```
SStaticMeshLODVisualizerWidget::Construct::__anon23421cba0502()
```

Лямбда AST · строки 50–50

```
50 Захват лямбды — [this, LODIndex]
50 Возвращает ComputeLODSectionFill(LODIndex)
```

<a id="sym-1103347"></a>

## SStaticMeshLODVisualizerWidget::Construct::__anon23421cba0602

Source/Editor/StaticMeshEditor/Private/SStaticMeshLODVisualizerWidget.cpp, строка 51 · function

```
SStaticMeshLODVisualizerWidget::Construct::__anon23421cba0602()
```

Лямбда AST · строки 51–51

```
51 Захват лямбды — [this, LODIndex]
51 Возвращает NumLODs > LODIndex ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1103348"></a>

## SStaticMeshLODVisualizerWidget::Construct::__anon23421cba0702

Source/Editor/StaticMeshEditor/Private/SStaticMeshLODVisualizerWidget.cpp, строка 53 · function

```
SStaticMeshLODVisualizerWidget::Construct::__anon23421cba0702()
```

Лямбда AST · строки 53–56

```
52 Захват лямбды — [this, LODIndex]
54 Объявляет — float ReductionFactor = ((ActiveLOD == LODIndex || ActiveLOD == -1) && !IsNaniteOverlayActive()) ? 1.0 : 0.5;
55 Возвращает FSlateColor(ReductionFactor * LODVisualizerWidgetLocals::LODColors[LODIndex])
```

<a id="sym-1103349"></a>

## SStaticMeshLODVisualizerWidget::Construct::__anon23421cba0802

Source/Editor/StaticMeshEditor/Private/SStaticMeshLODVisualizerWidget.cpp, строка 57 · function

```
SStaticMeshLODVisualizerWidget::Construct::__anon23421cba0802()
```

Лямбда AST · строки 57–57

```
57 Захват лямбды — [this, LODIndex]
57 Возвращает (MinimumLOD > LODIndex) ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-1103350"></a>

## SStaticMeshLODVisualizerWidget::Construct::__anon23421cba0902

Source/Editor/StaticMeshEditor/Private/SStaticMeshLODVisualizerWidget.cpp, строка 58 · function

```
SStaticMeshLODVisualizerWidget::Construct::__anon23421cba0902()
```

Лямбда AST · строки 58–71

```
58 Захват лямбды — [this, LODIndex]
59 Если (((ActiveLOD == LODIndex || ActiveLOD == -1) && !IsNaniteOverlayActive()))
61   Если (MinimumLOD > LODIndex)
63     Возвращает LOCTEXT("MinimumLODTooltip", "Disabled on this Platform due to Minimum LOD restrictions")
65   Иначе
67     Возвращает FText::Format(LOCTEXT("NormalLODTooltip", "LOD {0} Visible At {1}"), LODIndex, PerLODData[LODIndex].ScreenPercentage)
70 Возвращает FText()
```

<a id="sym-1103351"></a>

## SStaticMeshLODVisualizerWidget::Construct::__anon23421cba0a02

Source/Editor/StaticMeshEditor/Private/SStaticMeshLODVisualizerWidget.cpp, строка 105 · function

```
SStaticMeshLODVisualizerWidget::Construct::__anon23421cba0a02()
```

Лямбда AST · строки 105–107

```
105 Захват лямбды — [this]
106 Возвращает FText::Format(LOCTEXT("PlatformLabel", "Platform: {0}"), FText::FromString(CurrentPlatform))
```

<a id="sym-1103352"></a>

## SStaticMeshLODVisualizerWidget::Construct::__anon23421cba0b02

Source/Editor/StaticMeshEditor/Private/SStaticMeshLODVisualizerWidget.cpp, строка 137 · function

```
SStaticMeshLODVisualizerWidget::Construct::__anon23421cba0b02()
```

Лямбда AST · строки 137–139

```
136 Захват лямбды — [this, Options]
138 Возвращает FText::Format(LOCTEXT("ScreenPercent_Label", "{0}"), FText::AsNumber(ScreenPercentage, &Options))
```

<a id="sym-1103353"></a>

## SStaticMeshLODVisualizerWidget::SetScreenPercentage

Source/Editor/StaticMeshEditor/Private/SStaticMeshLODVisualizerWidget.cpp, строка 309 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void SStaticMeshLODVisualizerWidget::SetScreenPercentage(float NewScreenPercentageIn)
```

AST · строки 309–312

```
311 Записывает в ScreenPercentage значение FMath::Clamp(NewScreenPercentageIn, 0.0, 1.0)
```

<a id="sym-1103354"></a>

## SStaticMeshLODVisualizerWidget::SetNumLODs

Source/Editor/StaticMeshEditor/Private/SStaticMeshLODVisualizerWidget.cpp, строка 314 · function

```
void SStaticMeshLODVisualizerWidget::SetNumLODs(int NumLodsIn)
```

AST · строки 314–317

```
316 Записывает в NumLODs значение FMath::Clamp(NumLodsIn, 1, 8)
```

<a id="sym-1103355"></a>

## SStaticMeshLODVisualizerWidget::SetLODPercentage

Source/Editor/StaticMeshEditor/Private/SStaticMeshLODVisualizerWidget.cpp, строка 319 · function

```
void SStaticMeshLODVisualizerWidget::SetLODPercentage(int32 LODIndex,float NewLODPercentageIn)
```

AST · строки 319–327

```
321 Если (LODIndex < 0 || LODIndex > 7)
323   Завершает вызов без значения
326 Записывает в PerLODData[LODIndex].ScreenPercentage значение NewLODPercentageIn
```

<a id="sym-1103356"></a>

## SStaticMeshLODVisualizerWidget::SetActiveLOD

Source/Editor/StaticMeshEditor/Private/SStaticMeshLODVisualizerWidget.cpp, строка 329 · function

```
void SStaticMeshLODVisualizerWidget::SetActiveLOD(int LODIndexIn)
```

Выполняет присваивание ActiveLOD из LODIndexIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 329–332

```
331 Записывает в ActiveLOD значение LODIndexIn
```

<a id="sym-1103357"></a>

## SStaticMeshLODVisualizerWidget::ComputeLODSectionFill

Source/Editor/StaticMeshEditor/Private/SStaticMeshLODVisualizerWidget.cpp, строка 334 · function

```
float SStaticMeshLODVisualizerWidget::ComputeLODSectionFill(int32 LODIndex)
```

AST · строки 334–350

```
336 Объявляет — float UpperValue = 1;
337 Объявляет — float LowerValue = 0;
339 Если (LODIndex > 0)
341   Записывает в UpperValue значение PerLODData[LODIndex].ScreenPercentage
344 Если (LODIndex < 7)
346   Записывает в LowerValue значение PerLODData[LODIndex + 1].ScreenPercentage
349 Возвращает UpperValue - LowerValue
```

<a id="sym-1103358"></a>

## SStaticMeshLODVisualizerWidget::SetNaniteEnabled

Source/Editor/StaticMeshEditor/Private/SStaticMeshLODVisualizerWidget.cpp, строка 352 · function

```
void SStaticMeshLODVisualizerWidget::SetNaniteEnabled(bool bNaniteEnabledIn)
```

Выполняет присваивание bNaniteEnabled из bNaniteEnabledIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 352–355

```
354 Записывает в bNaniteEnabled значение bNaniteEnabledIn
```

<a id="sym-1103359"></a>

## SStaticMeshLODVisualizerWidget::SetNaniteActive

Source/Editor/StaticMeshEditor/Private/SStaticMeshLODVisualizerWidget.cpp, строка 357 · function

```
void SStaticMeshLODVisualizerWidget::SetNaniteActive(bool bNaniteActiveIn)
```

Выполняет присваивание bNaniteActive из bNaniteActiveIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 357–360

```
359 Записывает в bNaniteActive значение bNaniteActiveIn
```

<a id="sym-1103360"></a>

## SStaticMeshLODVisualizerWidget::IsNaniteOverlayActive

Source/Editor/StaticMeshEditor/Private/SStaticMeshLODVisualizerWidget.cpp, строка 362 · function

```
bool SStaticMeshLODVisualizerWidget::IsNaniteOverlayActive() const
```

AST · строки 362–365

```
364 Возвращает bNaniteEnabled && bNaniteActive
```

<a id="sym-1103361"></a>

## SStaticMeshLODVisualizerWidget::SetMinimumLOD

Source/Editor/StaticMeshEditor/Private/SStaticMeshLODVisualizerWidget.cpp, строка 367 · function

```
void SStaticMeshLODVisualizerWidget::SetMinimumLOD(int LODIndexIn)
```

AST · строки 367–370

```
369 Записывает в MinimumLOD значение FMath::Clamp(LODIndexIn, 0, 7)
369 Операция — ;
```

<a id="sym-1103362"></a>

## SStaticMeshLODVisualizerWidget::SetCurrentPlatform

Source/Editor/StaticMeshEditor/Private/SStaticMeshLODVisualizerWidget.cpp, строка 372 · function

```
void SStaticMeshLODVisualizerWidget::SetCurrentPlatform(FString PlatformName)
```

Выполняет присваивание CurrentPlatform из PlatformName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 372–375

```
374 Записывает в CurrentPlatform значение PlatformName
```

<a id="sym-1103363"></a>

## SStaticMeshLODVisualizerWidget::SLATE_BEGIN_ARGS

Source/Editor/StaticMeshEditor/Private/SStaticMeshLODVisualizerWidget.h, строка 27 · function

```
SStaticMeshLODVisualizerWidget::SLATE_BEGIN_ARGS(SStaticMeshLODVisualizerWidget)
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-1103364"></a>

## SStaticMeshLODVisualizerWidget::SLATE_DEFAULT_SLOT

Source/Editor/StaticMeshEditor/Private/SStaticMeshLODVisualizerWidget.h, строка 28 · prototype

```
SStaticMeshLODVisualizerWidget::SLATE_DEFAULT_SLOT(FArguments,Content)
```

[Одноимённые определения макроса](macros.md#macro-1808)

<a id="sym-1103365"></a>

## SStaticMeshLODVisualizerWidget::SetScreenPercentage

Source/Editor/StaticMeshEditor/Private/SStaticMeshLODVisualizerWidget.h, строка 33 · prototype

```
void SStaticMeshLODVisualizerWidget::SetScreenPercentage(float NewScreenPercentageIn)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103353)

<a id="sym-1103366"></a>

## SStaticMeshLODVisualizerWidget::SetLODPercentage

Source/Editor/StaticMeshEditor/Private/SStaticMeshLODVisualizerWidget.h, строка 35 · prototype

```
void SStaticMeshLODVisualizerWidget::SetLODPercentage(int32 LODIndex,float NewLODPercentageIn)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103355)

<a id="sym-1103367"></a>

## SStaticMeshLODVisualizerWidget::SetNumLODs

Source/Editor/StaticMeshEditor/Private/SStaticMeshLODVisualizerWidget.h, строка 37 · prototype

```
void SStaticMeshLODVisualizerWidget::SetNumLODs(int NumLods)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103354)

<a id="sym-1103368"></a>

## SStaticMeshLODVisualizerWidget::SetActiveLOD

Source/Editor/StaticMeshEditor/Private/SStaticMeshLODVisualizerWidget.h, строка 39 · prototype

```
void SStaticMeshLODVisualizerWidget::SetActiveLOD(int LODIndexIn)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103356)

<a id="sym-1103369"></a>

## SStaticMeshLODVisualizerWidget::SetNaniteEnabled

Source/Editor/StaticMeshEditor/Private/SStaticMeshLODVisualizerWidget.h, строка 41 · prototype

```
void SStaticMeshLODVisualizerWidget::SetNaniteEnabled(bool bNaniteEnabledIn)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103358)

<a id="sym-1103370"></a>

## SStaticMeshLODVisualizerWidget::SetNaniteActive

Source/Editor/StaticMeshEditor/Private/SStaticMeshLODVisualizerWidget.h, строка 43 · prototype

```
void SStaticMeshLODVisualizerWidget::SetNaniteActive(bool bNaniteActiveIn)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103359)

<a id="sym-1103371"></a>

## SStaticMeshLODVisualizerWidget::SetMinimumLOD

Source/Editor/StaticMeshEditor/Private/SStaticMeshLODVisualizerWidget.h, строка 45 · prototype

```
void SStaticMeshLODVisualizerWidget::SetMinimumLOD(int LODIndexIn)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103361)

<a id="sym-1103372"></a>

## SStaticMeshLODVisualizerWidget::SetCurrentPlatform

Source/Editor/StaticMeshEditor/Private/SStaticMeshLODVisualizerWidget.h, строка 47 · prototype

```
void SStaticMeshLODVisualizerWidget::SetCurrentPlatform(FString PlatformName)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103362)

<a id="sym-1103373"></a>

## SStaticMeshLODVisualizerWidget::ComputeLODSectionFill

Source/Editor/StaticMeshEditor/Private/SStaticMeshLODVisualizerWidget.h, строка 70 · prototype

```
float SStaticMeshLODVisualizerWidget::ComputeLODSectionFill(int32 LODIndex)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103357)

<a id="sym-1103374"></a>

## SStaticMeshLODVisualizerWidget::IsNaniteOverlayActive

Source/Editor/StaticMeshEditor/Private/SStaticMeshLODVisualizerWidget.h, строка 72 · prototype

```
bool SStaticMeshLODVisualizerWidget::IsNaniteOverlayActive() const
```

[Разбор связанной реализации](symbols-1104.md#sym-1103360)

<a id="sym-1103375"></a>

## EditorViewButtonHelper::GetStaticMeshFlagName

Source/Editor/StaticMeshEditor/Private/StaticMeshAutomationTests.cpp, строка 51 · function

```
const TCHAR * EditorViewButtonHelper::GetStaticMeshFlagName(EStaticMeshFlag::Type InType)
```

AST · строки 51–80

```
53 Выбор ветви — switch(InType)
55   Ветка EStaticMeshFlag::Wireframe
56     Возвращает TEXT("Wireframe")
57   Ветка EStaticMeshFlag::Vert
58     Возвращает TEXT("Vertex")
59   Ветка EStaticMeshFlag::Grid
60     Возвращает TEXT("Grid")
61   Ветка EStaticMeshFlag::Bounds
62     Возвращает TEXT("Bounds")
63   Ветка EStaticMeshFlag::Collision
64     Возвращает TEXT("Collision")
65   Ветка EStaticMeshFlag::Pivot
66     Возвращает TEXT("Pivot")
67   Ветка EStaticMeshFlag::Normals
68     Возвращает TEXT("Normals")
69   Ветка EStaticMeshFlag::Tangents
70     Возвращает TEXT("Tangents")
71   Ветка EStaticMeshFlag::Binormals
72     Возвращает TEXT("Binormals")
73   Ветка EStaticMeshFlag::UV
74     Возвращает TEXT("UV")
75   Ветка default
76     Выходит из ближайшего цикла или switch — break;
79 Возвращает TEXT("Unknown")
```

<a id="sym-1103376"></a>

## EditorViewButtonHelper::DEFINE_LATENT_AUTOMATION_COMMAND_ONE_PARAMETER

Source/Editor/StaticMeshEditor/Private/StaticMeshAutomationTests.cpp, строка 85 · prototype

```
EditorViewButtonHelper::DEFINE_LATENT_AUTOMATION_COMMAND_ONE_PARAMETER(FPerformStaticMeshFlagToggle,PerformStaticMeshFlagParameters,AutomationParameters)
```

[Одноимённые определения макроса](macros.md#macro-418)

Комментарий исходника

```
Used for toggling a certain button on/off based on the passed in viewport client and button type.
```

<a id="sym-1103377"></a>

## EditorViewButtonHelper::EditorViewButtonHelper::FPerformStaticMeshFlagToggle::Update

Source/Editor/StaticMeshEditor/Private/StaticMeshAutomationTests.cpp, строка 87 · function

```
bool EditorViewButtonHelper::EditorViewButtonHelper::FPerformStaticMeshFlagToggle::Update()
```

Границы Ctags · строки 87–145

```
89 Выбор ветви — switch(AutomationParameters.CommandType)
91   Ветка EStaticMeshFlag::Wireframe
92     Если (AutomationParameters.ViewportClient->GetViewMode() != VMI_Wireframe)
94       Вызывает AutomationParameters.ViewportClient->SetViewMode(VMI_Wireframe)
96     Иначе
98       Вызывает AutomationParameters.ViewportClient->SetViewMode(VMI_Lit)
100     Выходит из ближайшего цикла или switch — break;
101   Ветка EStaticMeshFlag::Vert
102     Если (!AutomationParameters.ViewportClient->EngineShowFlags.VertexColors)
104       Вызывает AutomationParameters.ViewportClient->EngineShowFlags.SetVertexColors(true)
105       Вызывает AutomationParameters.ViewportClient->EngineShowFlags.SetPhysicalMaterialMasks(false)
106       Вызывает AutomationParameters.ViewportClient->EngineShowFlags.SetLighting(false)
107       Вызывает AutomationParameters.ViewportClient->EngineShowFlags.SetIndirectLightingCache(false)
109     Иначе
111       Вызывает AutomationParameters.ViewportClient->EngineShowFlags.SetVertexColors(false)
112       Вызывает AutomationParameters.ViewportClient->EngineShowFlags.SetLighting(true)
113       Вызывает AutomationParameters.ViewportClient->EngineShowFlags.SetIndirectLightingCache(true)
115     Выходит из ближайшего цикла или switch — break;
116   Ветка EStaticMeshFlag::Grid
117     Вызывает AutomationParameters.ViewportClient->SetShowGrid()
118     Выходит из ближайшего цикла или switch — break;
119   Ветка EStaticMeshFlag::Bounds
120     Вызывает AutomationParameters.ViewportClient->EngineShowFlags.SetBounds(!AutomationParameters.ViewportClient->EngineShowFlags.Bounds)
121     Выходит из ближайшего цикла или switch — break;
122   Ветка EStaticMeshFlag::Collision
123     Вызывает AutomationParameters.ViewportClient->SetShowCollision()
124     Выходит из ближайшего цикла или switch — break;
125   Ветка EStaticMeshFlag::Pivot
126     Вызывает AutomationParameters.ViewportClient->ToggleShowPivot()
127     Выходит из ближайшего цикла или switch — break;
128   Ветка EStaticMeshFlag::Normals
129     Вызывает AutomationParameters.ViewportClient->ToggleShowNormals()
130     Выходит из ближайшего цикла или switch — break;
131   Ветка EStaticMeshFlag::Tangents
132     Вызывает AutomationParameters.ViewportClient->ToggleShowTangents()
133     Выходит из ближайшего цикла или switch — break;
134   Ветка EStaticMeshFlag::Binormals
135     Вызывает AutomationParameters.ViewportClient->ToggleShowBinormals()
136     Выходит из ближайшего цикла или switch — break;
137   Ветка EStaticMeshFlag::UV
138     Вызывает AutomationParameters.ViewportClient->ToggleDrawUVOverlay()
139     Выходит из ближайшего цикла или switch — break;
140   Ветка default
142     Выходит из ближайшего цикла или switch — break;
144 Возвращает true
```

<a id="sym-1103378"></a>

## EditorViewButtonHelper::DEFINE_LATENT_AUTOMATION_COMMAND

Source/Editor/StaticMeshEditor/Private/StaticMeshAutomationTests.cpp, строка 150 · prototype

```
EditorViewButtonHelper::DEFINE_LATENT_AUTOMATION_COMMAND(FCloseAllAssetEditorsCommand)
```

[Одноимённые определения макроса](macros.md#macro-415)

Комментарий исходника

```
Close all asset editors
```

<a id="sym-1103379"></a>

## EditorViewButtonHelper::FCloseAllAssetEditorsCommand::Update

Source/Editor/StaticMeshEditor/Private/StaticMeshAutomationTests.cpp, строка 152 · function

```
bool EditorViewButtonHelper::FCloseAllAssetEditorsCommand::Update()
```

AST · строки 152–157

```
154 Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->CloseAllAssetEditors()
156 Возвращает true
```

<a id="sym-1103380"></a>

## FStaticMeshEditorTest::RunTest

Source/Editor/StaticMeshEditor/Private/StaticMeshAutomationTests.cpp, строка 168 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FStaticMeshEditorTest,"System.Editor.Content.Static Mesh Editor Test",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter|EAutomationTestFlags::NonNullRHI)bool FStaticMeshEditorTest::RunTest(const FString & Parameters)
```

AST · строки 168–233

```
170 Объявляет — TArray<FString> ButtonNamesToTestFor;
171 Объявляет — FString LoadedObjectType = TEXT("EditorCylinder");
172 Объявляет — FString MeshName;
173 Объявляет — EditorViewButtonHelper::PerformStaticMeshFlagParameters AutomationParameters;
174 Объявляет — WindowScreenshotParameters WindowParameters;
177 Вызывает GConfig->GetString( TEXT("AutomationTesting"), TEXT("EditorViewButtonsObject"), LoadedObjectType, GEngineIni)
180 Объявляет — UObject* EditorMesh = (UStaticMesh*)StaticLoadObject(UStaticMesh::StaticClass(), NULL, *FString::Printf(TEXT("/Engine/EditorMeshes/%s.%s"), *LoadedObjectType, *LoadedObjectType), NULL, LOAD_None, NULL);
186 Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(EditorMesh)
189 Объявляет — TArray<TSharedRef<SWindow>> AllWindows;
190 Вызывает FSlateApplication::Get().GetAllVisibleWindowsOrdered(AllWindows)
192 Объявляет — const FText ExpectedTitle = FText::FromString(LoadedObjectType);
193 Объявляет — TSharedRef<SWindow>* Window = AllWindows.FindByPredicate([&](const TSharedRef<SWindow>& In) { return In->GetTitle().EqualTo(ExpectedTitle); });
194 Если (Window)
196   Записывает в WindowParameters.CurrentWindow значение *Window
200 Если (!WindowParameters.CurrentWindow.IsValid())
202   Вызывает AddError(TEXT("Could not find static mesh editor window"))
203   Возвращает false
207 Записывает в AutomationParameters.ViewportClient значение static_cast<FStaticMeshEditorViewportClient*>(GEditor->GetAllViewportClients().Last())
208 Записывает в AutomationParameters.CommandType значение EditorViewButtonHelper::EStaticMeshFlag::Wireframe
210 Если (AutomationParameters.ViewportClient)
212   Объявляет — const FString BaseFileName = TEXT("StaticMeshEditorTest");
213   Объявляет — FString StaticMeshTestName = FString::Printf(TEXT("%s/Base"), *BaseFileName);
215   Цикл — for(auto CurrentCommandType = 0; CurrentCommandType < EditorViewButtonHelper::EStaticMeshFlag::Max; ++CurrentCommandType)
217     Записывает в StaticMeshTestName значение FString::Printf(TEXT("%s/%s"), *BaseFileName, EditorViewButtonHelper::GetStaticMeshFlagName(AutomationParameters.CommandType))
220     Вызывает ADD_LATENT_AUTOMATION_COMMAND(EditorViewButtonHelper::FPerformStaticMeshFlagToggle(AutomationParameters))
223     Вызывает ADD_LATENT_AUTOMATION_COMMAND(EditorViewButtonHelper::FPerformStaticMeshFlagToggle(AutomationParameters))
226     Записывает в AutomationParameters.CommandType значение (EditorViewButtonHelper::EStaticMeshFlag::Type)((int)AutomationParameters.CommandType + 1)
229   Вызывает ADD_LATENT_AUTOMATION_COMMAND(EditorViewButtonHelper::FCloseAllAssetEditorsCommand())
232 Возвращает true
```

<a id="sym-1103381"></a>

## FStaticMeshEditorTest::RunTest::__anonc829954a0102

Source/Editor/StaticMeshEditor/Private/StaticMeshAutomationTests.cpp, строка 193 · function

```
FStaticMeshEditorTest::RunTest::__anonc829954a0102(const TSharedRef<SWindow>& In)
```

Лямбда AST · строки 193–193

```
193 Захват лямбды — [&]
193 Возвращает In->GetTitle().EqualTo(ExpectedTitle)
```

<a id="sym-1103382"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 77 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogStaticMeshEditor,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1103383"></a>

## FStaticMeshStatusMessageContext::FStaticMeshStatusMessageContext

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 82 · function

```
FStaticMeshStatusMessageContext::FStaticMeshStatusMessageContext(const FText & InMessage)
```

AST · строки 82–87

```
83 Инициализирует — : FScopedSlowTask(0, InMessage)
85 Вызывает UE_LOGF(LogStaticMesh, Log, "%ls", *InMessage.ToString())
86 Вызывает MakeDialog()
```

<a id="sym-1103384"></a>

## StaticMeshEditor::PopulateCollisionMenu

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 92 · function

```
void StaticMeshEditor::PopulateCollisionMenu(UToolMenu * Menu)
```

AST · строки 92–141

```
95 Объявляет — FToolMenuSection& Section = Menu->AddSection("CollisionEditCollision", LOCTEXT("CollisionEditCollisionSection", "Edit Collision"));
96 Вызывает Section.AddMenuEntry(FStaticMeshEditorCommands::Get().CreateSphereCollision)
97 Вызывает Section.AddMenuEntry(FStaticMeshEditorCommands::Get().CreateSphylCollision)
98 Вызывает Section.AddMenuEntry(FStaticMeshEditorCommands::Get().CreateBoxCollision)
99 Вызывает Section.AddMenuEntry(FStaticMeshEditorCommands::Get().CreateDOP10X)
100 Вызывает Section.AddMenuEntry(FStaticMeshEditorCommands::Get().CreateDOP10Y)
101 Вызывает Section.AddMenuEntry(FStaticMeshEditorCommands::Get().CreateDOP10Z)
102 Вызывает Section.AddMenuEntry(FStaticMeshEditorCommands::Get().CreateDOP18)
103 Вызывает Section.AddMenuEntry(FStaticMeshEditorCommands::Get().CreateDOP26)
104 Вызывает Section.AddMenuEntry(FStaticMeshEditorCommands::Get().ConvertBoxesToConvex)
105 Вызывает Section.AddMenuEntry(FStaticMeshEditorCommands::Get().RemoveCollision)
107 Вызывает Section.AddMenuEntry("DeleteCollision", FGenericCommands::Get().Delete, LOCTEXT("DeleteCollision", "Delete Selected Collision"), LOCTEXT("DeleteCollisionToolTip", "Deletes the selected Collision from the mesh."))
108 Вызывает Section.AddMenuEntry("DuplicateCollision", FGenericCommands::Get().Duplicate, LOCTEXT("DuplicateCollision", "Duplicate Selected Collision"), LOCTEXT("DuplicateCollisionToolTip", "Duplicates the selected Collision."))
109 Вызывает Section.AddMenuEntry("CopyCollision", FGenericCommands::Get().Copy, LOCTEXT("CopyCollision", "Copy Selected Collision"), LOCTEXT("CopyCollisionToolTip", "Copy the selected Collision to the clipboard."))
110 Вызывает Section.AddMenuEntry("PasteCollision", FGenericCommands::Get().Paste, LOCTEXT("PasteCollision", "Paste Copied Collision"), LOCTEXT("PasteCollisionToolTip", "Paste coppied Collision from the clipboard."))
114 Объявляет — FToolMenuSection& Section = Menu->AddSection("CollisionAutoConvexCollision");
115 Вызывает Section.AddSeparator("MiscActionsSeparator")
116 Вызывает Section.AddMenuEntry(FStaticMeshEditorCommands::Get().CreateAutoConvexCollision)
120 Объявляет — FToolMenuSection& Section = Menu->AddSection("CollisionCopy");
121 Вызывает Section.AddMenuEntry(FStaticMeshEditorCommands::Get().CopyCollisionFromSelectedMesh)
125 Объявляет — FToolMenuSection& Section = Menu->AddSection("MeshFindSource");
126 Вызывает Section.AddMenuEntry(FStaticMeshEditorCommands::Get().FindSource)
130 Объявляет — FToolMenuSection& Section = Menu->AddSection("MeshChange");
132 Вызывает Section.AddDynamicEntry("SaveGeneratedLODs", FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { static auto* CVar = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.StaticMesh.EnableSaveGeneratedLODsInPackage")); if (CVar && CVar->GetValueOnGameThread() != 0) { InSection.AddMenuEntry(FStaticMeshEditorCommands::Get().SaveGeneratedLODs); } }))
```

<a id="sym-1103385"></a>

## StaticMeshEditor::PopulateCollisionMenu::__anoncd1f91dd0102

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 133 · function

```
StaticMeshEditor::PopulateCollisionMenu::__anoncd1f91dd0102(FToolMenuSection& InSection)
```

Лямбда AST · строки 133–139

```
132 Захват лямбды — []
134 Объявляет — static auto* CVar = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.StaticMesh.EnableSaveGeneratedLODsInPackage"));
135 Если (CVar && CVar->GetValueOnGameThread() != 0)
137   Вызывает InSection.AddMenuEntry(FStaticMeshEditorCommands::Get().SaveGeneratedLODs)
```

<a id="sym-1103386"></a>

## StaticMeshEditor::GetStaticMeshEditorFromMenuContext

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 143 · function

```
TSharedPtr<FStaticMeshEditor> StaticMeshEditor::GetStaticMeshEditorFromMenuContext(UAssetEditorToolkitMenuContext * InContext)
```

AST · строки 143–158

```
145 Если (InContext)
147   Если (TSharedPtr<FAssetEditorToolkit> Toolkit = InContext->Toolkit.Pin())
150     Если (Toolkit->GetToolkitFName() == TEXT("StaticMeshEditor"))
152       Возвращает StaticCastSharedPtr<FStaticMeshEditor>(Toolkit)
157 Возвращает nullptr
```

<a id="sym-1103387"></a>

## StaticMeshEditor::GetStaticMeshEditorFromMenuContext

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 160 · function

```
TSharedPtr<FStaticMeshEditor> StaticMeshEditor::GetStaticMeshEditorFromMenuContext(UToolMenu * InMenu)
```

AST · строки 160–163

```
162 Возвращает GetStaticMeshEditorFromMenuContext(InMenu->FindContext<UAssetEditorToolkitMenuContext>())
```

<a id="sym-1103388"></a>

## StaticMeshEditor::GetStaticMeshEditorFromMenuContext

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 165 · function

```
TSharedPtr<FStaticMeshEditor> StaticMeshEditor::GetStaticMeshEditorFromMenuContext(FToolMenuSection & InSection)
```

AST · строки 165–168

```
167 Возвращает GetStaticMeshEditorFromMenuContext(InSection.FindContext<UAssetEditorToolkitMenuContext>())
```

<a id="sym-1103389"></a>

## FStaticMeshEditor::RegisterTabSpawners

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 178 · function

```
void FStaticMeshEditor::RegisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 178–226

```
180 Записывает в WorkspaceMenuCategory значение InTabManager->AddLocalWorkspaceMenuCategory(LOCTEXT("WorkspaceMenu_StaticMeshEditor", "Static Mesh Editor"))
181 Объявляет — auto WorkspaceMenuCategoryRef = WorkspaceMenuCategory.ToSharedRef();
183 Вызывает FAssetEditorToolkit::RegisterTabSpawners(InTabManager)
185 Вызывает InTabManager->RegisterTabSpawner( ViewportTabId, FOnSpawnTab::CreateSP(this, &FStaticMeshEditor::SpawnTab_Viewport) ) .SetDisplayName( LOCTEXT("ViewportTab", "Viewport") ) .SetGroup(WorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Viewports")) .SetReadOnlyBehavior(ETabReadOnlyBehavior::Custom)
191 Вызывает InTabManager->RegisterTabSpawner( PropertiesTabId, FOnSpawnTab::CreateSP(this, &FStaticMeshEditor::SpawnTab_Properties) ) .SetDisplayName( LOCTEXT("PropertiesTab", "Details") ) .SetGroup(WorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Details")) .SetReadOnlyBehavior(ETabReadOnlyBehavior::Custom)
197 Вызывает InTabManager->RegisterTabSpawner( SocketManagerTabId, FOnSpawnTab::CreateSP(this, &FStaticMeshEditor::SpawnTab_SocketManager) ) .SetDisplayName( LOCTEXT("SocketManagerTab", "Socket Manager") ) .SetGroup(WorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "StaticMeshEditor.Tabs.SocketManager")) .SetReadOnlyBehavior(ETabReadOnlyBehavior::Custom)
203 Вызывает InTabManager->RegisterTabSpawner( CollisionTabId, FOnSpawnTab::CreateSP(this, &FStaticMeshEditor::SpawnTab_Collision) ) .SetDisplayName( LOCTEXT("CollisionTab", "Convex Decomposition") ) .SetGroup(WorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "StaticMeshEditor.Tabs.ConvexDecomposition")) .SetReadOnlyBehavior(ETabReadOnlyBehavior::Hidden)
209 Вызывает InTabManager->RegisterTabSpawner( PreviewSceneSettingsTabId, FOnSpawnTab::CreateSP(this, &FStaticMeshEditor::SpawnTab_PreviewSceneSettings) ) .SetDisplayName( LOCTEXT("PreviewSceneTab", "Preview Scene Settings") ) .SetGroup(WorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Details")) .SetReadOnlyBehavior(ETabReadOnlyBehavior::Custom)
215 Объявляет — FTabSpawnerEntry& MenuEntry = InTabManager->RegisterTabSpawner( SecondaryToolbarTabId, FOnSpawnTab::CreateSP(this, &FStaticMeshEditor::SpawnTab_SecondaryToolbar) ) .SetDisplayName( LOCTEXT("ToolbarTab", "Secondary Toolbar") ) .SetGroup(WorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "Toolbar.Icon")) .SetReadOnlyBehavior(ETabReadOnlyBehavior::Hidden);
222 Записывает в SecondaryToolbarEntry значение &MenuEntry
223 Вызывает SecondaryToolbarEntry->SetMenuType( ETabSpawnerMenuType::Hidden )
225 Вызывает OnRegisterTabSpawners().Broadcast(InTabManager)
```

<a id="sym-1103390"></a>

## FStaticMeshEditor::UnregisterTabSpawners

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 228 · function

```
void FStaticMeshEditor::UnregisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 228–240

```
230 Вызывает FAssetEditorToolkit::UnregisterTabSpawners(InTabManager)
232 Вызывает InTabManager->UnregisterTabSpawner( ViewportTabId )
233 Вызывает InTabManager->UnregisterTabSpawner( PropertiesTabId )
234 Вызывает InTabManager->UnregisterTabSpawner( SocketManagerTabId )
235 Вызывает InTabManager->UnregisterTabSpawner( CollisionTabId )
236 Вызывает InTabManager->UnregisterTabSpawner( PreviewSceneSettingsTabId )
237 Вызывает InTabManager->UnregisterTabSpawner( SecondaryToolbarTabId )
239 Вызывает OnUnregisterTabSpawners().Broadcast(InTabManager)
```

<a id="sym-1103391"></a>

## FStaticMeshEditor::~FStaticMeshEditor

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 243 · function

```
FStaticMeshEditor::~FStaticMeshEditor()
```

AST · строки 243–272

```
245 Если (StaticMesh)
247   Вызывает StaticMesh->GetOnMeshChanged().RemoveAll(this)
250 Если (ViewportTabContent.IsValid())
252   Вызывает ViewportTabContent->OnViewportTabContentLayoutChanged().RemoveAll(this)
255 Вызывает OnStaticMeshEditorClosed().Broadcast()
257 Ветка препроцессора — #if USE_ASYNC_DECOMP
259   Если (GConvexDecompositionNotificationState)
261     Записывает в GConvexDecompositionNotificationState->IsActive значение false
263   Если (DecomposeMeshToHullsAsync)
265     Вызывает DecomposeMeshToHullsAsync->Release()
268 Вызывает FReimportManager::Instance()->OnPostReimport().RemoveAll(this)
270 Вызывает GEditor->UnregisterForUndo( this )
271 Вызывает GEditor->GetEditorSubsystem<UImportSubsystem>()->OnAssetReimport.RemoveAll(this)
```

<a id="sym-1103392"></a>

## FStaticMeshEditor::InitEditorForStaticMesh

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 274 · function

```
void FStaticMeshEditor::InitEditorForStaticMesh(UStaticMesh * ObjectToEdit)
```

AST · строки 274–318

```
276 Вызывает FReimportManager::Instance()->OnPostReimport().AddRaw(this, &FStaticMeshEditor::OnPostReimport)
279 Вызывает ObjectToEdit->SetFlags( RF_Transactional )
280 Если (ObjectToEdit->GetNavCollision())
282   Вызывает ObjectToEdit->GetNavCollision()->SetFlags(RF_Transactional)
285 Вызывает GEditor->RegisterForUndo( this )
288 Вызывает FStaticMeshEditorCommands::Register()
291 Вызывает GEditor->GetEditorSubsystem<UImportSubsystem>()->OnAssetReimport.AddSP(this, &FStaticMeshEditor::OnObjectReimported)
293 Вызывает BindCommands()
296 Объявляет — TSharedRef< SDockTab > DockableTab = SNew(SDockTab);
299 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>(TEXT("PropertyEditor"));
301 Объявляет — FDetailsViewArgs DetailsViewArgs;
302 Записывает в DetailsViewArgs.bAllowSearch значение true
303 Записывает в DetailsViewArgs.bLockable значение false
304 Записывает в DetailsViewArgs.bUpdatesFromSelection значение false
305 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
306 Записывает в DetailsViewArgs.NotifyHook значение this
308 Записывает в StaticMeshDetailsView значение PropertyEditorModule.CreateDetailView( DetailsViewArgs )
310 Объявляет — FOnGetDetailCustomizationInstance LayoutCustomStaticMeshProperties = FOnGetDetailCustomizationInstance::CreateSP( this, &FStaticMeshEditor::MakeStaticMeshDetails );
311 Вызывает StaticMeshDetailsView->RegisterInstancedCustomPropertyLayout( UStaticMesh::StaticClass(), LayoutCustomStaticMeshProperties )
313 Записывает в StaticMesh значение ObjectToEdit
315 Объявляет — IStaticMeshEditorModule* StaticMeshEditorModule = &FModuleManager::LoadModuleChecked<IStaticMeshEditorModule>("StaticMeshEditor");
316 Вызывает StaticMeshEditorModule->OnStaticMeshEditorOpened().Broadcast(SharedThis(this))
```

<a id="sym-1103393"></a>

## FStaticMeshEditor::InitStaticMeshEditor

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 320 · function

```
void FStaticMeshEditor::InitStaticMeshEditor(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,UStaticMesh * ObjectToEdit)
```

AST · строки 320–400

```
322 Вызывает InitEditorForStaticMesh(ObjectToEdit)
324 Объявляет — TSharedRef<FTabManager::FStack> ExtentionTabStack( FTabManager::NewStack() ->SetSizeCoefficient(0.3f) ->AddTab(SocketManagerTabId, ETabState::OpenedTab) ->AddTab(CollisionTabId, ETabState::ClosedTab));
330 Вызывает OnStaticMeshEditorDockingExtentionTabs().Broadcast(ExtentionTabStack)
332 Объявляет — const TSharedRef<FTabManager::FLayout> StandaloneDefaultLayout = FTabManager::NewLayout( "Standalone_StaticMeshEditor_Layout_v6" ) ->AddArea ( FTabManager::NewPrimaryArea() ->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewSplitter() ->SetOrientation(Orient_Horizontal) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.7f) ->AddTab(ViewportTabId, ETabState::OpenedTab) ->SetHideTabWell( true ) ) ->Split ( FTabManager::NewSplitter() ->SetOrientation(Orient_Vertical) ->SetSizeCoefficient(0.25f) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.7f) ->AddTab(PropertiesTabId, ETabState::OpenedTab) ->AddTab(SocketManagerTabId, ETabState::OpenedTab) ->SetForegroundTab(PropertiesTabId) ) ->Split ( ExtentionTabStack ) ) ) );
368 Объявляет — IStaticMeshEditorModule* StaticMeshEditorModule = &FModuleManager::LoadModuleChecked<IStaticMeshEditorModule>("StaticMeshEditor");
369 Объявляет — FLayoutExtender LayoutExtender;
370 Вызывает StaticMeshEditorModule->OnRegisterLayoutExtensions().Broadcast(LayoutExtender)
371 Вызывает StandaloneDefaultLayout->ProcessExtensions(LayoutExtender)
373 Объявляет — const bool bCreateDefaultStandaloneMenu = true;
374 Объявляет — const bool bCreateDefaultToolbar = true;
375 Вызывает FAssetEditorToolkit::InitAssetEditor( Mode, InitToolkitHost, StaticMeshEditorAppIdentifier, StandaloneDefaultLayout, bCreateDefaultToolbar, bCreateDefaultStandaloneMenu, ObjectToEdit )
377 Вызывает GetEditorModeManager().SetDefaultMode(FStaticMeshEditorEdMode::Id)
378 Вызывает GetEditorModeManager().ActivateDefaultMode()
380 Вызывает GetEditorModeManager().SetSupportsViewportITF(true)
382 Если (UModeManagerInteractiveToolsContext* ToolsContext = GetEditorModeManager().GetInteractiveToolsContext())
384   Вызывает ToolsContext->SetViewportInteractionsEnabled(true)
387 Вызывает StaticMeshDetailsView->SetIsPropertyEditingEnabledDelegate(FIsPropertyEditingEnabled::CreateLambda([this] { return GetOpenMethod() == EAssetOpenMethod::Edit; }))
392 Объявляет — TSharedPtr<class IToolkitHost> PinnedToolkitHost = ToolkitHost.Pin();
393 Вызывает check(PinnedToolkitHost.IsValid())
394 Записывает в ModeUILayer значение MakeShareable(new FStaticMeshEditorModeUILayer(PinnedToolkitHost.Get()))
396 Вызывает ExtendMenu()
397 Вызывает ExtendToolBar()
398 Вызывает RegenerateMenusAndToolbars()
399 Вызывает GenerateSecondaryToolbar()
```

<a id="sym-1103394"></a>

## FStaticMeshEditor::InitStaticMeshEditor::__anoncd1f91dd0202

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 388 · function

```
FStaticMeshEditor::InitStaticMeshEditor::__anoncd1f91dd0202
```

Лямбда AST · строки 388–390

```
387 Захват лямбды — [this]
389 Возвращает GetOpenMethod() == EAssetOpenMethod::Edit
```

<a id="sym-1103395"></a>

## FStaticMeshEditor::PostInitAssetEditor

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 403 · function

```
void FStaticMeshEditor::PostInitAssetEditor()
```

AST · строки 403–415

```
407 Если (TSharedPtr<SStaticMeshEditorViewport> StaticMeshViewport = GetStaticMeshViewport())
409   Объявляет — FStaticMeshEditorViewportClient& ViewportClient = StaticMeshViewport->GetViewportClient();
410   Вызывает ViewportClient.ReceivedFocus(ViewportClient.Viewport)
414 Вызывает InitSocketManager()
```

<a id="sym-1103396"></a>

## FStaticMeshEditor::OnBuildViewportInteractions

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 417 · function

```
void FStaticMeshEditor::OnBuildViewportInteractions(UViewportInteractionsBehaviorSource * Source)
```

AST · строки 417–421

```
419 Вызывает FAssetEditorToolkit::OnBuildViewportInteractions(Source)
420 Вызывает FAdvancedPreviewScene::AddPreviewSceneInteractions(Source)
```

<a id="sym-1103397"></a>

## FStaticMeshEditor::GenerateSecondaryToolbar

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 423 · function

```
void FStaticMeshEditor::GenerateSecondaryToolbar()
```

AST · строки 423–486

```
426 Объявляет — TSharedPtr<SDockTab> Tab = TabManager->FindExistingLiveTab(SecondaryToolbarTabId);
428 Объявляет — TSharedPtr<FExtender> Extender = FExtender::Combine(SecondaryToolbarExtenders);
429 Если (Extender->NumExtensions() == 0)
432   Если (Tab)
434     Вызывает Tab->RemoveTabFromParent()
436   Завершает вызов без значения
439 Объявляет — const bool bIsFocusable = true;
441 Объявляет — FToolBarBuilder ToolbarBuilder(GetToolkitCommands(), FMultiBoxCustomization::AllowCustomization(GetToolkitFName()), Extender);
442 Вызывает ToolbarBuilder.SetIsFocusable(bIsFocusable)
443 Вызывает ToolbarBuilder.BeginSection("Extensions")
448 Вызывает ToolbarBuilder.EndSection()
451 Вызывает SecondaryToolbarEntry->SetMenuType(ETabSpawnerMenuType::Enabled)
452 Вызывает SecondaryToolbarEntry->SetDisplayName(SecondaryToolbarDisplayName)
454 Записывает в SecondaryToolbar значение SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .AutoWidth() .VAlign(VAlign_Center) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Bottom) [ ToolbarBuilder.MakeWidget() ] ]
470 Если (SecondaryToolbarWidgetContent.IsValid())
472   Вызывает SecondaryToolbarWidgetContent->SetContent(SecondaryToolbar.ToSharedRef())
475 Если (!Tab)
478   Записывает в Tab значение TSharedPtr<SDockTab>(TabManager->TryInvokeTab(SecondaryToolbarTabId))
482 Если (!SecondaryToolbarDisplayName.IsEmpty())
484   Вызывает Tab->SetLabel(SecondaryToolbarDisplayName)
```

<a id="sym-1103398"></a>

## FStaticMeshEditor::AddSecondaryToolbarExtender

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 488 · function

```
void FStaticMeshEditor::AddSecondaryToolbarExtender(TSharedPtr<FExtender> Extender)
```

Передаёт управление SecondaryToolbarExtenders.AddUnique с аргументами Extender. Сам вызов записан как отдельная инструкция.

AST · строки 488–491

```
490 Вызывает SecondaryToolbarExtenders.AddUnique(Extender)
```

<a id="sym-1103399"></a>

## FStaticMeshEditor::RemoveSecondaryToolbarExtender

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 493 · function

```
void FStaticMeshEditor::RemoveSecondaryToolbarExtender(TSharedPtr<FExtender> Extender)
```

Передаёт управление SecondaryToolbarExtenders.Remove с аргументами Extender. Сам вызов записан как отдельная инструкция.

AST · строки 493–496

```
495 Вызывает SecondaryToolbarExtenders.Remove(Extender)
```

<a id="sym-1103400"></a>

## FStaticMeshEditor::SetSecondaryToolbarDisplayName

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 498 · function

```
void FStaticMeshEditor::SetSecondaryToolbarDisplayName(FText DisplayName)
```

Выполняет присваивание SecondaryToolbarDisplayName из DisplayName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 498–501

```
500 Записывает в SecondaryToolbarDisplayName значение DisplayName
```

<a id="sym-1103401"></a>

## FStaticMeshEditor::MakeStaticMeshDetails

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 503 · function

```
TSharedRef<IDetailCustomization> FStaticMeshEditor::MakeStaticMeshDetails()
```

AST · строки 503–508

```
505 Объявляет — TSharedRef<FStaticMeshDetails> NewDetails = MakeShareable( new FStaticMeshDetails( *this ) );
506 Записывает в StaticMeshDetails значение NewDetails
507 Возвращает NewDetails
```

<a id="sym-1103402"></a>

## FStaticMeshEditor::ExtendMenu

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 510 · function

```
void FStaticMeshEditor::ExtendMenu()
```

AST · строки 510–572

```
513 Объявляет — UToolMenu* Menu = UToolMenus::Get()->ExtendMenu("AssetEditor.StaticMeshEditor.MainMenu.Edit");
514 Объявляет — FToolMenuSection& Section = Menu->AddSection("Sockets", LOCTEXT("EditStaticMeshSockets", "Sockets"));
515 Записывает в Section.InsertPosition значение FToolMenuInsert("EditHistory", EToolMenuInsertType::After)
516 Вызывает Section.AddMenuEntry("DeleteSocket", FGenericCommands::Get().Delete, LOCTEXT("DeleteSocket", "Delete Socket"), LOCTEXT("DeleteSocketToolTip", "Deletes the selected socket from the mesh."))
517 Вызывает Section.AddMenuEntry("DuplicateSocket", FGenericCommands::Get().Duplicate, LOCTEXT("DuplicateSocket", "Duplicate Socket"), LOCTEXT("DuplicateSocketToolTip", "Duplicates the selected socket."))
521 Если (!UToolMenus::Get()->IsMenuRegistered("StaticMeshEditor.Collision"))
523   Вызывает StaticMeshEditor::PopulateCollisionMenu(UToolMenus::Get()->RegisterMenu("StaticMeshEditor.Collision"))
526 Если (!UToolMenus::Get()->IsMenuRegistered("AssetEditor.StaticMeshEditor.MainMenu.Collision"))
528   Вызывает UToolMenus::Get()->RegisterMenu("AssetEditor.StaticMeshEditor.MainMenu.Collision", "StaticMeshEditor.Collision")
532 Объявляет — UToolMenu* Menu = UToolMenus::Get()->ExtendMenu("AssetEditor.StaticMeshEditor.MainMenu");
534 Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection(NAME_None);
536 Вызывает Section.AddDynamicEntry("CollisionDynamic", FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { if (TSharedPtr<FStaticMeshEditor> StaticMeshEditor = StaticMeshEditor::GetStaticMeshEditorFromMenuContext(InSection)) { FToolMenuEntry& Entry = InSection.AddSubMenu("Collision", LOCTEXT("StaticMeshEditorCollisionMenu", "Collision"), LOCTEXT("StaticMeshEditorCollisionMenu_ToolTip", "Opens a menu with commands for editing this mesh's collision"), FNewToolMenuChoice()); Entry.InsertPosition = FToolMenuInsert("Asset", EToolMenuInsertType::After); } }))
553 Объявляет — IStaticMeshEditorModule* StaticMeshEditorModule = &FModuleManager::LoadModuleChecked<IStaticMeshEditorModule>( "StaticMeshEditor" );
554 Вызывает AddMenuExtender(StaticMeshEditorModule->GetMenuExtensibilityManager()->GetAllExtenders(GetToolkitCommands(), GetEditingObjects()))
556 Объявляет — UToolMenu* AssetMenu = UToolMenus::Get()->ExtendMenu("AssetEditor.StaticMeshEditor.MainMenu.Asset");
557 Объявляет — FToolMenuSection& AssetSection = AssetMenu->FindOrAddSection("AssetEditorActions");
558 Объявляет — FToolMenuEntry& Entry = AssetSection.AddDynamicEntry("AssetManagerEditorStaticMeshCommands", FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { InSection.AddMenuEntry(FStaticMeshEditorCommands::Get().FindSource); InSection.AddMenuEntry(FStaticMeshEditorCommands::Get().SetDrawAdditionalData); InSection.AddMenuEntry(FStaticMeshEditorCommands::Get().BakeMaterials); InSection.AddDynamicEntry("SaveGeneratedLODs", FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { static auto* CVar = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.StaticMesh.EnableSaveGeneratedLODsInPackage")); if (CVar && CVar->GetValueOnGameThread() != 0) { InSection.AddMenuEntry(FStaticMeshEditorCommands::Get().SaveGeneratedLODs); } })); }));
```

<a id="sym-1103403"></a>

## FStaticMeshEditor::ExtendMenu::__anoncd1f91dd0302

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 537 · function

```
FStaticMeshEditor::ExtendMenu::__anoncd1f91dd0302(FToolMenuSection& InSection)
```

Лямбда AST · строки 537–547

```
536 Захват лямбды — []
538 Если (TSharedPtr<FStaticMeshEditor> StaticMeshEditor = StaticMeshEditor::GetStaticMeshEditorFromMenuContext(InSection))
540   Объявляет — FToolMenuEntry& Entry = InSection.AddSubMenu("Collision", LOCTEXT("StaticMeshEditorCollisionMenu", "Collision"), LOCTEXT("StaticMeshEditorCollisionMenu_ToolTip", "Opens a menu with commands for editing this mesh's collision"), FNewToolMenuChoice());
545   Записывает в Entry.InsertPosition значение FToolMenuInsert("Asset", EToolMenuInsertType::After)
```

<a id="sym-1103404"></a>

## FStaticMeshEditor::ExtendMenu::__anoncd1f91dd0402

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 559 · function

```
FStaticMeshEditor::ExtendMenu::__anoncd1f91dd0402(FToolMenuSection& InSection)
```

Лямбда AST · строки 559–571

```
558 Захват лямбды — []
560 Вызывает InSection.AddMenuEntry(FStaticMeshEditorCommands::Get().FindSource)
561 Вызывает InSection.AddMenuEntry(FStaticMeshEditorCommands::Get().SetDrawAdditionalData)
562 Вызывает InSection.AddMenuEntry(FStaticMeshEditorCommands::Get().BakeMaterials)
563 Вызывает InSection.AddDynamicEntry("SaveGeneratedLODs", FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { static auto* CVar = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.StaticMesh.EnableSaveGeneratedLODsInPackage")); if (CVar && CVar->GetValueOnGameThread() != 0) { InSection.AddMenuEntry(FStaticMeshEditorCommands::Get().SaveGeneratedLODs); } }))
```

<a id="sym-1103405"></a>

## FStaticMeshEditor::ExtendMenu::__anoncd1f91dd0402::__anoncd1f91dd0502

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 564 · function

```
FStaticMeshEditor::ExtendMenu::__anoncd1f91dd0402::__anoncd1f91dd0502(FToolMenuSection& InSection)
```

Лямбда AST · строки 564–570

```
563 Захват лямбды — []
565 Объявляет — static auto* CVar = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.StaticMesh.EnableSaveGeneratedLODsInPackage"));
566 Если (CVar && CVar->GetValueOnGameThread() != 0)
568   Вызывает InSection.AddMenuEntry(FStaticMeshEditorCommands::Get().SaveGeneratedLODs)
```

<a id="sym-1103406"></a>

## FStaticMeshEditor::AddReferencedObjects

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 574 · function

```
void FStaticMeshEditor::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами  StaticMesh . Сам вызов записан как отдельная инструкция.

AST · строки 574–577

```
576 Вызывает Collector.AddReferencedObject( StaticMesh )
```

<a id="sym-1103407"></a>

## FStaticMeshEditor::SpawnTab_Viewport

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 579 · function

```
TSharedRef<SDockTab> FStaticMeshEditor::SpawnTab_Viewport(const FSpawnTabArgs & Args)
```

AST · строки 579–601

```
581 Объявляет — TSharedRef< SDockTab > DockableTab = SNew(SDockTab);
584 Объявляет — TWeakPtr<IStaticMeshEditor> WeakSharedThis(SharedThis(this));
585 Записывает в MakeViewportFunc значение [WeakSharedThis](const FAssetEditorViewportConstructionArgs& InArgs) { return SNew(SStaticMeshEditorViewport) .StaticMeshEditor(WeakSharedThis); }
592 Записывает в ViewportTabContent значение MakeShareable(new FEditorViewportTabContent())
593 Вызывает ViewportTabContent->OnViewportTabContentLayoutChanged().AddRaw(this, &FStaticMeshEditor::OnEditorLayoutChanged)
595 Объявляет — const FString LayoutId = FString("StaticMeshEditorViewport");
596 Вызывает ViewportTabContent->Initialize(MakeViewportFunc, DockableTab, LayoutId)
598 Вызывает GetStaticMeshViewport()->SetParentTab(DockableTab)
600 Возвращает DockableTab
```

<a id="sym-1103408"></a>

## FStaticMeshEditor::SpawnTab_Viewport::__anoncd1f91dd0602

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 586 · function

```
FStaticMeshEditor::SpawnTab_Viewport::__anoncd1f91dd0602(const FAssetEditorViewportConstructionArgs& InArgs)
```

Лямбда AST · строки 586–589

```
585 Захват лямбды — [WeakSharedThis]
587 Возвращает SNew(SStaticMeshEditorViewport) .StaticMeshEditor(WeakSharedThis)
```

<a id="sym-1103409"></a>

## FStaticMeshEditor::SpawnTab_Properties

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 603 · function

```
TSharedRef<SDockTab> FStaticMeshEditor::SpawnTab_Properties(const FSpawnTabArgs & Args)
```

AST · строки 603–612

```
605 Вызывает check( Args.GetTabId() == PropertiesTabId )
607 Возвращает SNew(SDockTab) .Label( LOCTEXT("StaticMeshProperties_TabTitle", "Details") ) [ StaticMeshDetailsView.ToSharedRef() ]
```

<a id="sym-1103410"></a>

## FStaticMeshEditor::SpawnTab_SocketManager

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 614 · function

```
TSharedRef<SDockTab> FStaticMeshEditor::SpawnTab_SocketManager(const FSpawnTabArgs & Args)
```

AST · строки 614–625

```
616 Вызывает check( Args.GetTabId() == SocketManagerTabId )
618 Вызывает InitSocketManager()
620 Возвращает SNew(SDockTab) .Label( LOCTEXT("StaticMeshSocketManager_TabTitle", "Socket Manager") ) [ SocketManager.ToSharedRef() ]
```

<a id="sym-1103411"></a>

## FStaticMeshEditor::SpawnTab_Collision

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 627 · function

```
TSharedRef<SDockTab> FStaticMeshEditor::SpawnTab_Collision(const FSpawnTabArgs & Args)
```

AST · строки 627–642

```
629 Вызывает check( Args.GetTabId() == CollisionTabId )
631 Если (!ConvexDecomposition)
633   Вызывает SAssignNew( ConvexDecomposition, SConvexDecomposition ) .StaticMeshEditorPtr(SharedThis(this))
637 Возвращает SNew(SDockTab) .Label( LOCTEXT("StaticMeshConvexDecomp_TabTitle", "Convex Decomposition") ) [ ConvexDecomposition.ToSharedRef() ]
```

<a id="sym-1103412"></a>

## FStaticMeshEditor::SpawnTab_PreviewSceneSettings

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 644 · function

```
TSharedRef<SDockTab> FStaticMeshEditor::SpawnTab_PreviewSceneSettings(const FSpawnTabArgs & Args)
```

AST · строки 644–652

```
646 Вызывает check( Args.GetTabId() == PreviewSceneSettingsTabId )
647 Возвращает SAssignNew(PreviewSceneDockTab, SDockTab) .Label( LOCTEXT("StaticMeshPreviewScene_TabTitle", "Preview Scene Settings") ) [ AdvancedPreviewSettingsWidget.IsValid() ? AdvancedPreviewSettingsWidget.ToSharedRef() : SNullWidget::NullWidget ]
```

<a id="sym-1103413"></a>

## FStaticMeshEditor::SpawnTab_SecondaryToolbar

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 654 · function

```
TSharedRef<SDockTab> FStaticMeshEditor::SpawnTab_SecondaryToolbar(const FSpawnTabArgs & Args)
```

AST · строки 654–675

```
656 Вызывает check( Args.GetTabId() == SecondaryToolbarTabId )
658 Объявляет — FText TabLabel = !SecondaryToolbarDisplayName.IsEmpty() ? SecondaryToolbarDisplayName : LOCTEXT("SecondaryToolbar_TabTitle", "Secondary Toolbar");
660 Объявляет — TSharedRef<SDockTab> SpawnedTab = SNew(SDockTab) .Label( TabLabel ) .ShouldAutosize( true ) [ SAssignNew(SecondaryToolbarWidgetContent, SBorder) .Padding(0) .BorderImage(FAppStyle::GetBrush("NoBorder")) ];
669 Если ( SecondaryToolbar.IsValid() )
671   Вызывает SecondaryToolbarWidgetContent->SetContent( SecondaryToolbar.ToSharedRef() )
674 Возвращает SpawnedTab
```

<a id="sym-1103414"></a>

## FStaticMeshEditor::GetStaticMeshViewport

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 677 · function

```
TSharedPtr<SStaticMeshEditorViewport> FStaticMeshEditor::GetStaticMeshViewport() const
```

AST · строки 677–686

```
679 Если (ViewportTabContent.IsValid())
682   Возвращает StaticCastSharedPtr<SStaticMeshEditorViewport>(ViewportTabContent->GetFirstViewport())
685 Возвращает TSharedPtr<SStaticMeshEditorViewport>()
```

<a id="sym-1103415"></a>

## FStaticMeshEditor::OnEditorLayoutChanged

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 688 · function

```
void FStaticMeshEditor::OnEditorLayoutChanged()
```

AST · строки 688–708

```
690 Вызывает SetEditorMesh(StaticMesh)
692 Вызывает BuildSubTools()
694 Объявляет — bool LocalDrawGrids = false;
695 Объявляет — TFunction<void(FName, TSharedPtr<IEditorViewportLayoutEntity>)> CheckShowGridFunc = [this, &LocalDrawGrids](FName Name, TSharedPtr<IEditorViewportLayoutEntity> Entity) { TSharedRef<SStaticMeshEditorViewport> StaticMeshEditorViewport = StaticCastSharedRef<SStaticMeshEditorViewport>(Entity->AsWidget()); FStaticMeshEditorViewportClient& StaticMeshEditorViewportClient = StaticMeshEditorViewport->GetViewportClient(); LocalDrawGrids |= StaticMeshEditorViewportClient.IsSetShowGridChecked(); };
703 Вызывает ViewportTabContent->PerformActionOnViewports(CheckShowGridFunc)
705 Записывает в bDrawGrids значение LocalDrawGrids
707 Вызывает OnPreviewSceneChangedDelegate.Broadcast(GetStaticMeshViewport()->GetPreviewScene())
```

<a id="sym-1103416"></a>

## FStaticMeshEditor::OnEditorLayoutChanged::__anoncd1f91dd0702

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 697 · function

```
FStaticMeshEditor::OnEditorLayoutChanged::__anoncd1f91dd0702(FName Name, TSharedPtr<IEditorViewportLayoutEntity> Entity)
```

Лямбда AST · строки 697–701

```
696 Захват лямбды — [this, &LocalDrawGrids]
698 Объявляет — TSharedRef<SStaticMeshEditorViewport> StaticMeshEditorViewport = StaticCastSharedRef<SStaticMeshEditorViewport>(Entity->AsWidget());
699 Объявляет — FStaticMeshEditorViewportClient& StaticMeshEditorViewportClient = StaticMeshEditorViewport->GetViewportClient();
700 Обновляет LocalDrawGrids операцией |= с StaticMeshEditorViewportClient.IsSetShowGridChecked()
```

<a id="sym-1103417"></a>

## FStaticMeshEditor::BindCommands

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 710 · function

```
void FStaticMeshEditor::BindCommands()
```

AST · строки 710–934

```
712 Объявляет — const FStaticMeshEditorCommands& Commands = FStaticMeshEditorCommands::Get();
714 Объявляет — const TSharedRef<FUICommandList>& UICommandList = GetToolkitCommands();
717 Вызывает UICommandList->MapAction( FGenericCommands::Get().Delete, FExecuteAction::CreateSP( this, &FStaticMeshEditor::DeleteSelected ), FCanExecuteAction::CreateSP(this, &FStaticMeshEditor::CanDeleteSelected))
721 Вызывает UICommandList->MapAction( FGenericCommands::Get().Undo, FExecuteAction::CreateSP( this, &FStaticMeshEditor::UndoAction ) )
724 Вызывает UICommandList->MapAction( FGenericCommands::Get().Redo, FExecuteAction::CreateSP( this, &FStaticMeshEditor::RedoAction ) )
727 Вызывает UICommandList->MapAction( FGenericCommands::Get().Duplicate, FExecuteAction::CreateSP(this, &FStaticMeshEditor::DuplicateSelected), FCanExecuteAction::CreateSP(this, &FStaticMeshEditor::CanDuplicateSelected), FIsActionChecked())
733 Вызывает UICommandList->MapAction( FGenericCommands::Get().Copy, FExecuteAction::CreateSP(this, &FStaticMeshEditor::CopySelected), FCanExecuteAction::CreateSP(this, &FStaticMeshEditor::CanCopySelected))
738 Вызывает UICommandList->MapAction( FGenericCommands::Get().Paste, FExecuteAction::CreateSP(this, &FStaticMeshEditor::PasteCopied), FCanExecuteAction::CreateSP(this, &FStaticMeshEditor::CanPasteCopied))
743 Вызывает UICommandList->MapAction( FGenericCommands::Get().Rename, FExecuteAction::CreateSP(this, &FStaticMeshEditor::RequestRenameSelectedSocket), FCanExecuteAction::CreateSP(this, &FStaticMeshEditor::CanRenameSelected), FIsActionChecked())
749 Вызывает UICommandList->MapAction( Commands.CreateDOP10X, FExecuteAction::CreateSP(this, &FStaticMeshEditor::GenerateKDop, KDopDir10X, (uint32)10))
753 Вызывает UICommandList->MapAction( Commands.CreateDOP10Y, FExecuteAction::CreateSP(this, &FStaticMeshEditor::GenerateKDop, KDopDir10Y, (uint32)10))
757 Вызывает UICommandList->MapAction( Commands.CreateDOP10Z, FExecuteAction::CreateSP(this, &FStaticMeshEditor::GenerateKDop, KDopDir10Z, (uint32)10))
761 Вызывает UICommandList->MapAction( Commands.CreateDOP18, FExecuteAction::CreateSP(this, &FStaticMeshEditor::GenerateKDop, KDopDir18, (uint32)18))
765 Вызывает UICommandList->MapAction( Commands.CreateDOP26, FExecuteAction::CreateSP(this, &FStaticMeshEditor::GenerateKDop, KDopDir26, (uint32)26))
769 Вызывает UICommandList->MapAction( Commands.CreateBoxCollision, FExecuteAction::CreateSP(this, &FStaticMeshEditor::OnCollisionBox))
773 Вызывает UICommandList->MapAction( Commands.CreateSphereCollision, FExecuteAction::CreateSP(this, &FStaticMeshEditor::OnCollisionSphere))
777 Вызывает UICommandList->MapAction( Commands.CreateSphylCollision, FExecuteAction::CreateSP(this, &FStaticMeshEditor::OnCollisionSphyl))
781 Вызывает UICommandList->MapAction(Commands.ToggleShowNormals, FExecuteAction::CreateSP(this, &FStaticMeshEditor::ToggleShowNormals), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FStaticMeshEditor::IsShowNormalsChecked))
786 Вызывает UICommandList->MapAction(Commands.ToggleShowTangents, FExecuteAction::CreateSP(this, &FStaticMeshEditor::ToggleShowTangents), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FStaticMeshEditor::IsShowTangentsChecked))
791 Вызывает UICommandList->MapAction(Commands.ToggleShowBinormals, FExecuteAction::CreateSP(this, &FStaticMeshEditor::ToggleShowBinormals), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FStaticMeshEditor::IsShowBinormalsChecked))
796 Вызывает UICommandList->MapAction(Commands.ToggleShowPivots, FExecuteAction::CreateSP(this, &FStaticMeshEditor::ToggleShowPivots), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FStaticMeshEditor::IsShowPivotsChecked))
801 Вызывает UICommandList->MapAction(Commands.ToggleShowVertices, FExecuteAction::CreateSP(this, &FStaticMeshEditor::ToggleShowVertices), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FStaticMeshEditor::IsShowVerticesChecked))
806 Вызывает UICommandList->MapAction(Commands.ToggleShowGrids, FExecuteAction::CreateSP(this, &FStaticMeshEditor::ToggleShowGrids), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FStaticMeshEditor::IsShowGridsChecked))
811 Вызывает UICommandList->MapAction(Commands.ToggleShowBounds, FExecuteAction::CreateSP(this, &FStaticMeshEditor::ToggleShowBounds), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FStaticMeshEditor::IsShowBoundsChecked))
816 Вызывает UICommandList->MapAction(Commands.ToggleShowSimpleCollisions, FExecuteAction::CreateSP(this, &FStaticMeshEditor::ToggleShowSimpleCollisions), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FStaticMeshEditor::IsShowSimpleCollisionsChecked))
821 Вызывает UICommandList->MapAction(Commands.ToggleShowComplexCollisions, FExecuteAction::CreateSP(this, &FStaticMeshEditor::ToggleShowComplexCollisions), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FStaticMeshEditor::IsShowComplexCollisionsChecked))
826 Вызывает UICommandList->MapAction(Commands.ToggleShowSockets, FExecuteAction::CreateSP(this, &FStaticMeshEditor::ToggleShowSockets), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FStaticMeshEditor::IsShowSocketsChecked))
831 Вызывает UICommandList->MapAction(Commands.ToggleShowWireframes, FExecuteAction::CreateSP(this, &FStaticMeshEditor::ToggleShowWireframes), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FStaticMeshEditor::IsShowWireframesChecked))
836 Вызывает UICommandList->MapAction(Commands.ToggleShowVertexColors, FExecuteAction::CreateSP(this, &FStaticMeshEditor::ToggleShowVertexColors), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FStaticMeshEditor::IsShowVertexColorsChecked))
841 Вызывает UICommandList->MapAction( Commands.RemoveCollision, FExecuteAction::CreateSP(this, &FStaticMeshEditor::OnRemoveCollision), FCanExecuteAction::CreateSP(this, &FStaticMeshEditor::CanRemoveCollision))
846 Вызывает UICommandList->MapAction( Commands.ConvertBoxesToConvex, FExecuteAction::CreateSP(this, &FStaticMeshEditor::OnConvertBoxToConvexCollision))
850 Вызывает UICommandList->MapAction( Commands.CopyCollisionFromSelectedMesh, FExecuteAction::CreateSP(this, &FStaticMeshEditor::OnCopyCollisionFromSelectedStaticMesh), FCanExecuteAction::CreateSP(this, &FStaticMeshEditor::CanCopyCollisionFromSelectedStaticMesh))
856 Вызывает UICommandList->MapAction( Commands.FindSource, FExecuteAction::CreateSP(this, &FStaticMeshEditor::ExecuteFindInExplorer), FCanExecuteAction::CreateSP(this, &FStaticMeshEditor::CanExecuteSourceCommands))
861 Вызывает UICommandList->MapAction( Commands.ChangeMesh, FExecuteAction::CreateSP(this, &FStaticMeshEditor::OnChangeMesh), FCanExecuteAction::CreateSP(this, &FStaticMeshEditor::CanChangeMesh))
866 Вызывает UICommandList->MapAction( Commands.SaveGeneratedLODs, FExecuteAction::CreateSP(this, &FStaticMeshEditor::OnSaveGeneratedLODs))
871 Объявляет — constexpr bool bWithNewFileTrue = true;
872 Объявляет — constexpr bool bWithNewFileFalse = false;
873 Объявляет — constexpr bool bWithDialogTrue = true;
874 Объявляет — constexpr bool bWithDialogFalse = false;
875 Вызывает UICommandList->MapAction( Commands.ReimportMesh, FExecuteAction::CreateSP(this, &FStaticMeshEditor::HandleReimportMesh, FReimportParameters(bWithNewFileFalse, bWithDialogFalse)))
879 Вызывает UICommandList->MapAction( Commands.ReimportAllMesh, FExecuteAction::CreateSP(this, &FStaticMeshEditor::HandleReimportAllMesh, FReimportParameters(bWithNewFileFalse, bWithDialogFalse)))
883 Вызывает UICommandList->MapAction( Commands.ReimportMeshWithNewFile, FExecuteAction::CreateSP(this, &FStaticMeshEditor::HandleReimportMesh, FReimportParameters(bWithNewFileTrue, bWithDialogFalse)))
887 Вызывает UICommandList->MapAction( Commands.ReimportAllMeshWithNewFile, FExecuteAction::CreateSP(this, &FStaticMeshEditor::HandleReimportAllMesh, FReimportParameters(bWithNewFileTrue, bWithDialogFalse)))
891 Вызывает UICommandList->MapAction( Commands.ReimportMeshWithDialog, FExecuteAction::CreateSP(this, &FStaticMeshEditor::HandleReimportMesh, FReimportParameters(bWithNewFileFalse, bWithDialogTrue)))
895 Вызывает UICommandList->MapAction( Commands.ReimportAllMeshWithDialog, FExecuteAction::CreateSP(this, &FStaticMeshEditor::HandleReimportAllMesh, FReimportParameters(bWithNewFileFalse, bWithDialogTrue)))
899 Вызывает UICommandList->MapAction( Commands.ReimportMeshWithNewFileWithDialog, FExecuteAction::CreateSP(this, &FStaticMeshEditor::HandleReimportMesh, FReimportParameters(bWithNewFileTrue, bWithDialogTrue)))
903 Вызывает UICommandList->MapAction( Commands.ReimportAllMeshWithNewFileWithDialog, FExecuteAction::CreateSP(this, &FStaticMeshEditor::HandleReimportAllMesh, FReimportParameters(bWithNewFileTrue, bWithDialogTrue)))
909 Вызывает UICommandList->MapAction( Commands.CreateAutoConvexCollision, FExecuteAction::CreateSP(this, &FStaticMeshEditor::OnConvexDecomposition))
914 Вызывает UICommandList->MapAction( Commands.ResetCamera, FExecuteAction::CreateSP(this, &FStaticMeshEditor::ResetCamera))
919 Вызывает UICommandList->MapAction( Commands.SetDrawAdditionalData, FExecuteAction::CreateSP(this, &FStaticMeshEditor::ToggleDrawAdditionalData), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FStaticMeshEditor::IsDrawAdditionalDataChecked))
926 Вызывает UICommandList->MapAction( Commands.BakeMaterials, FExecuteAction::CreateSP(this, &FStaticMeshEditor::BakeMaterials), FCanExecuteAction::CreateLambda([this]() { return GetOpenMethod() != EAssetOpenMethod::View; }), FIsActionChecked())
```

<a id="sym-1103418"></a>

## FStaticMeshEditor::BindCommands::__anoncd1f91dd0802

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 930 · function

```
FStaticMeshEditor::BindCommands::__anoncd1f91dd0802()
```

Лямбда AST · строки 930–932

```
929 Захват лямбды — [this]
931 Возвращает GetOpenMethod() != EAssetOpenMethod::View
```

<a id="sym-1103419"></a>

## FStaticMeshEditor::ExtendToolBar

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 936 · function

```
void FStaticMeshEditor::ExtendToolBar()
```

AST · строки 936–1072

```
938 Если (!UToolMenus::Get()->IsMenuRegistered("AssetEditor.StaticMeshEditor.ToolBar.Collision"))
940   Вызывает UToolMenus::Get()->RegisterMenu("AssetEditor.StaticMeshEditor.ToolBar.Collision", "StaticMeshEditor.Collision")
945 Объявляет — UToolMenu* Menu = UToolMenus::Get()->ExtendMenu("AssetEditor.StaticMeshEditor.ToolBar");
948 Объявляет — FToolMenuSection& Section = Menu->AddSection("Mesh");
949 Записывает в Section.InsertPosition значение FToolMenuInsert("Asset", EToolMenuInsertType::After)
951 Вызывает Section.AddDynamicEntry("MeshDynamic", FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { if (TSharedPtr<FStaticMeshEditor> StaticMeshEditor = StaticMeshEditor::GetStaticMeshEditorFromMenuContext(InSection)) { //Reimport without dialog { auto ConstructReimportContextMenu = [](UToolMenu* InMenu) { FToolMenuSection& Section = InMenu->AddSection("Reimport"); Section.AddMenuEntry(FStaticMeshEditorCommands::Get().ReimportMesh); Section.AddMenuEntry(FStaticMeshEditorCommands::Get().ReimportMeshWithNewFile); Section.AddMenuEntry(FStaticMeshEditorCommands::Get().ReimportAllMesh); Section.AddMenuEntry(FStaticMeshEditorCommands::Get().ReimportAllMeshWithNewFile); }; FToolMenuEntry& ReimportMeshEntry = InSection.AddEntry(FToolMenuEntry::InitToolBarButton(FStaticMeshEditorCommands::Get().ReimportMesh)); ReimportMeshEntry.StyleNameOverride = "CalloutToolbar"; FToolMenuEntry& ReimportContextMenuEntry = InSection.AddEntry(FToolMenuEntry::InitComboButton( "ReimportContextMenu", FUIAction(), FNewToolMenuDelegate::CreateLambda(ConstructReimportContextMenu), TAttribute<FText>(), TAttribute<FText>(), TAttribute<FSlateIcon>(), true )); ReimportContextMenuEntry.StyleNameOverride = "CalloutToolbar"; } //Reimport force dialog { auto ConstructReimportWithDialogContextMenu = [](UToolMenu* InMenu) { FToolMenuSection& Section = InMenu->AddSection("Reimport"); Section.AddMenuEntry(FStaticMeshEditorCommands::Get().ReimportMeshWithDialog); Section.AddMenuEntry(FStaticMeshEditorCommands::Get().ReimportMeshWithNewFileWithDialog); Section.AddMenuEntry(FStaticMeshEditorCommands::Get().ReimportAllMeshWithDialog); Section.AddMenuEntry(FStaticMeshEditorCommands::Get().ReimportAllMeshWithNewFileWithDialog); }; FToolMenuEntry& ReimportMeshWithDialogEntry = InSection.AddEntry(FToolMenuEntry::InitToolBarButton(FStaticMeshEditorCommands::Get().ReimportMeshWithDialog)); ReimportMeshWithDialogEntry.StyleNameOverride = "CalloutToolbar"; FToolMenuEntry& ReimportWithDialogContextMenuEntry = InSection.AddEntry(FToolMenuEntry::InitComboButton( "ReimportWithDialogContextMenu", FUIAction(), FNewToolMenuDelegate::CreateLambda(ConstructReimportWithDialogContextMenu), TAttribute<FText>(), TAttribute<FText>(), TAttribute<FSlateIcon>(), true )); ReimportWithDialogContextMenuEntry.StyleNameOverride = "CalloutToolbar"; } } }))
1012 Объявляет — FToolMenuSection& Section = Menu->AddSection("Command");
1013 Записывает в Section.InsertPosition значение FToolMenuInsert("Asset", EToolMenuInsertType::After)
1015 Вызывает Section.AddDynamicEntry("MeshDynamic", FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { if (TSharedPtr<FStaticMeshEditor> StaticMeshEditor = StaticMeshEditor::GetStaticMeshEditorFromMenuContext(InSection)) { FToolMenuEntry& CollisionEntry = InSection.AddEntry(FToolMenuEntry::InitComboButton( "Collision", FUIAction(), FNewToolMenuChoice(), // let registered menu be looked up by name "AssetEditor.StaticMeshEditor.ToolBar.Collision" LOCTEXT("Collision_Label", "Collision"), LOCTEXT("Collision_Tooltip", "Collision drawing options"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "StaticMeshEditor.SetShowCollision") )); CollisionEntry.StyleNameOverride = "CalloutToolbar"; } }))
1034 Вызывает Section.AddDynamicEntry("UVToolbarDynamic", FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { if (TSharedPtr<FStaticMeshEditor> StaticMeshEditor = StaticMeshEditor::GetStaticMeshEditorFromMenuContext(InSection)) { FToolMenuEntry& UVToolbarEntry = InSection.AddEntry(FToolMenuEntry::InitComboButton( "UVToolbar", FUIAction(), FNewToolMenuDelegate::CreateSP(StaticMeshEditor.ToSharedRef(), &FStaticMeshEditor::GenerateUVChannelComboList), LOCTEXT("UVToolbarText", "UV"), LOCTEXT("UVToolbarTooltip", "Toggles display of the static mesh's UVs for the specified channel."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "StaticMeshEditor.SetDrawUVs") )); UVToolbarEntry.StyleNameOverride = "CalloutToolbar"; } }))
1054 Если (GetOpenMethod() == EAssetOpenMethod::Edit)
1056   Объявляет — IStaticMeshEditorModule* StaticMeshEditorModule = &FModuleManager::LoadModuleChecked<IStaticMeshEditorModule>("StaticMeshEditor");
1058   Объявляет — TArray<IStaticMeshEditorModule::FStaticMeshEditorToolbarExtender> ToolbarExtenderDelegates = StaticMeshEditorModule->GetAllStaticMeshEditorToolbarExtenders();
1059   Перебор — for (auto& ToolbarExtenderDelegate : ToolbarExtenderDelegates)
1061     Если (ToolbarExtenderDelegate.IsBound())
1063       Вызывает AddToolbarExtender(ToolbarExtenderDelegate.Execute(GetToolkitCommands(), SharedThis(this)))
1067   Записывает в EditorToolbarExtender значение StaticMeshEditorModule->GetToolBarExtensibilityManager()->GetAllExtenders(GetToolkitCommands(), GetEditingObjects())
1068   Вызывает AddToolbarExtender(EditorToolbarExtender)
1069   Вызывает AddSecondaryToolbarExtender(StaticMeshEditorModule->GetSecondaryToolBarExtensibilityManager()->GetAllExtenders(GetToolkitCommands(), GetEditingObjects()))
```

<a id="sym-1103420"></a>

## FStaticMeshEditor::ExtendToolBar::__anoncd1f91dd0902

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 952 · function

```
FStaticMeshEditor::ExtendToolBar::__anoncd1f91dd0902(FToolMenuSection& InSection)
```

Лямбда AST · строки 952–1007

```
951 Захват лямбды — []
953 Если (TSharedPtr<FStaticMeshEditor> StaticMeshEditor = StaticMeshEditor::GetStaticMeshEditorFromMenuContext(InSection))
957   Объявляет — auto ConstructReimportContextMenu = [](UToolMenu* InMenu) { FToolMenuSection& Section = InMenu->AddSection("Reimport"); Section.AddMenuEntry(FStaticMeshEditorCommands::Get().ReimportMesh); Section.AddMenuEntry(FStaticMeshEditorCommands::Get().ReimportMeshWithNewFile); Section.AddMenuEntry(FStaticMeshEditorCommands::Get().ReimportAllMesh); Section.AddMenuEntry(FStaticMeshEditorCommands::Get().ReimportAllMeshWithNewFile); };
966   Объявляет — FToolMenuEntry& ReimportMeshEntry = InSection.AddEntry(FToolMenuEntry::InitToolBarButton(FStaticMeshEditorCommands::Get().ReimportMesh));
967   Записывает в ReimportMeshEntry.StyleNameOverride значение "CalloutToolbar"
969   Объявляет — FToolMenuEntry& ReimportContextMenuEntry = InSection.AddEntry(FToolMenuEntry::InitComboButton( "ReimportContextMenu", FUIAction(), FNewToolMenuDelegate::CreateLambda(ConstructReimportContextMenu), TAttribute<FText>(), TAttribute<FText>(), TAttribute<FSlateIcon>(), true ));
978   Записывает в ReimportContextMenuEntry.StyleNameOverride значение "CalloutToolbar"
983   Объявляет — auto ConstructReimportWithDialogContextMenu = [](UToolMenu* InMenu) { FToolMenuSection& Section = InMenu->AddSection("Reimport"); Section.AddMenuEntry(FStaticMeshEditorCommands::Get().ReimportMeshWithDialog); Section.AddMenuEntry(FStaticMeshEditorCommands::Get().ReimportMeshWithNewFileWithDialog); Section.AddMenuEntry(FStaticMeshEditorCommands::Get().ReimportAllMeshWithDialog); Section.AddMenuEntry(FStaticMeshEditorCommands::Get().ReimportAllMeshWithNewFileWithDialog); };
991   Объявляет — FToolMenuEntry& ReimportMeshWithDialogEntry = InSection.AddEntry(FToolMenuEntry::InitToolBarButton(FStaticMeshEditorCommands::Get().ReimportMeshWithDialog));
992   Записывает в ReimportMeshWithDialogEntry.StyleNameOverride значение "CalloutToolbar"
994   Объявляет — FToolMenuEntry& ReimportWithDialogContextMenuEntry = InSection.AddEntry(FToolMenuEntry::InitComboButton( "ReimportWithDialogContextMenu", FUIAction(), FNewToolMenuDelegate::CreateLambda(ConstructReimportWithDialogContextMenu), TAttribute<FText>(), TAttribute<FText>(), TAttribute<FSlateIcon>(), true ));
1003   Записывает в ReimportWithDialogContextMenuEntry.StyleNameOverride значение "CalloutToolbar"
```

<a id="sym-1103421"></a>

## FStaticMeshEditor::ExtendToolBar::__anoncd1f91dd0902::__anoncd1f91dd0a02

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 958 · function

```
FStaticMeshEditor::ExtendToolBar::__anoncd1f91dd0902::__anoncd1f91dd0a02(UToolMenu* InMenu)
```

Лямбда AST · строки 958–964

```
957 Захват лямбды — []
959 Объявляет — FToolMenuSection& Section = InMenu->AddSection("Reimport");
960 Вызывает Section.AddMenuEntry(FStaticMeshEditorCommands::Get().ReimportMesh)
961 Вызывает Section.AddMenuEntry(FStaticMeshEditorCommands::Get().ReimportMeshWithNewFile)
962 Вызывает Section.AddMenuEntry(FStaticMeshEditorCommands::Get().ReimportAllMesh)
963 Вызывает Section.AddMenuEntry(FStaticMeshEditorCommands::Get().ReimportAllMeshWithNewFile)
```

<a id="sym-1103422"></a>

## FStaticMeshEditor::ExtendToolBar::__anoncd1f91dd0902::__anoncd1f91dd0b02

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 984 · function

```
FStaticMeshEditor::ExtendToolBar::__anoncd1f91dd0902::__anoncd1f91dd0b02(UToolMenu* InMenu)
```

Лямбда AST · строки 984–990

```
983 Захват лямбды — []
985 Объявляет — FToolMenuSection& Section = InMenu->AddSection("Reimport");
986 Вызывает Section.AddMenuEntry(FStaticMeshEditorCommands::Get().ReimportMeshWithDialog)
987 Вызывает Section.AddMenuEntry(FStaticMeshEditorCommands::Get().ReimportMeshWithNewFileWithDialog)
988 Вызывает Section.AddMenuEntry(FStaticMeshEditorCommands::Get().ReimportAllMeshWithDialog)
989 Вызывает Section.AddMenuEntry(FStaticMeshEditorCommands::Get().ReimportAllMeshWithNewFileWithDialog)
```

<a id="sym-1103423"></a>

## FStaticMeshEditor::ExtendToolBar::__anoncd1f91dd0c02

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 1016 · function

```
FStaticMeshEditor::ExtendToolBar::__anoncd1f91dd0c02(FToolMenuSection& InSection)
```

Лямбда AST · строки 1016–1030

```
1015 Захват лямбды — []
1017 Если (TSharedPtr<FStaticMeshEditor> StaticMeshEditor = StaticMeshEditor::GetStaticMeshEditorFromMenuContext(InSection))
1019   Объявляет — FToolMenuEntry& CollisionEntry = InSection.AddEntry(FToolMenuEntry::InitComboButton( "Collision", FUIAction(), FNewToolMenuChoice(), // let registered menu be looked up by name "AssetEditor.StaticMeshEditor.ToolBar.Collision" LOCTEXT("Collision_Label", "Collision"), LOCTEXT("Collision_Tooltip", "Collision drawing options"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "StaticMeshEditor.SetShowCollision") ));
1028   Записывает в CollisionEntry.StyleNameOverride значение "CalloutToolbar"
```

<a id="sym-1103424"></a>

## FStaticMeshEditor::ExtendToolBar::__anoncd1f91dd0d02

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 1035 · function

```
FStaticMeshEditor::ExtendToolBar::__anoncd1f91dd0d02(FToolMenuSection& InSection)
```

Лямбда AST · строки 1035–1048

```
1034 Захват лямбды — []
1036 Если (TSharedPtr<FStaticMeshEditor> StaticMeshEditor = StaticMeshEditor::GetStaticMeshEditorFromMenuContext(InSection))
1038   Объявляет — FToolMenuEntry& UVToolbarEntry = InSection.AddEntry(FToolMenuEntry::InitComboButton( "UVToolbar", FUIAction(), FNewToolMenuDelegate::CreateSP(StaticMeshEditor.ToSharedRef(), &FStaticMeshEditor::GenerateUVChannelComboList), LOCTEXT("UVToolbarText", "UV"), LOCTEXT("UVToolbarTooltip", "Toggles display of the static mesh's UVs for the specified channel."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "StaticMeshEditor.SetDrawUVs") ));
1046   Записывает в UVToolbarEntry.StyleNameOverride значение "CalloutToolbar"
```

<a id="sym-1103425"></a>

## FStaticMeshEditor::BuildSubTools

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 1074 · function

```
void FStaticMeshEditor::BuildSubTools()
```

AST · строки 1074–1086

```
1076 Объявляет — FAdvancedPreviewSceneModule& AdvancedPreviewSceneModule = FModuleManager::LoadModuleChecked<FAdvancedPreviewSceneModule>("AdvancedPreviewScene");
1078 Объявляет — TArray<FAdvancedPreviewSceneModule::FDetailDelegates> Delegates;
1079 Вызывает Delegates.Add({ OnPreviewSceneChangedDelegate })
1080 Записывает в AdvancedPreviewSettingsWidget значение AdvancedPreviewSceneModule.CreateAdvancedPreviewSceneSettingsWidget(GetStaticMeshViewport()->GetPreviewScene(), nullptr, TArray<FAdvancedPreviewSceneModule::FDetailCustomizationInfo>(), TArray<FAdvancedPreviewSceneModule::FPropertyTypeCustomizationInfo>(), Delegates)
1082 Если (PreviewSceneDockTab.IsValid())
1084   Вызывает PreviewSceneDockTab.Pin()->SetContent(AdvancedPreviewSettingsWidget.ToSharedRef())
```

<a id="sym-1103426"></a>

## FStaticMeshEditor::GetToolkitFName

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 1088 · function

```
FName FStaticMeshEditor::GetToolkitFName() const
```

Возвращает результат FName с аргументами "StaticMeshEditor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1088–1091

```
1090 Возвращает FName("StaticMeshEditor")
```

<a id="sym-1103427"></a>

## FStaticMeshEditor::GetBaseToolkitName

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 1093 · function

```
FText FStaticMeshEditor::GetBaseToolkitName() const
```

Возвращает результат LOCTEXT с аргументами "AppLabel", "StaticMesh Editor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1093–1096

```
1095 Возвращает LOCTEXT("AppLabel", "StaticMesh Editor")
```

<a id="sym-1103428"></a>

## FStaticMeshEditor::GetWorldCentricTabPrefix

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 1098 · function

```
FString FStaticMeshEditor::GetWorldCentricTabPrefix() const
```

AST · строки 1098–1101

```
1100 Возвращает LOCTEXT("WorldCentricTabPrefix", "StaticMesh ").ToString()
```

<a id="sym-1103429"></a>

## FStaticMeshEditor::GetWorldCentricTabColorScale

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 1103 · function

```
FLinearColor FStaticMeshEditor::GetWorldCentricTabColorScale() const
```

Возвращает результат FLinearColor с аргументами  0.3f, 0.2f, 0.5f, 0.5f . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1103–1106

```
1105 Возвращает FLinearColor( 0.3f, 0.2f, 0.5f, 0.5f )
```

<a id="sym-1103430"></a>

## FStaticMeshEditor::GetStaticMeshComponent

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 1108 · function

```
UStaticMeshComponent * FStaticMeshEditor::GetStaticMeshComponent() const
```

AST · строки 1108–1111

```
1110 Возвращает GetStaticMeshViewport().IsValid() ? GetStaticMeshViewport()->GetStaticMeshComponent() : nullptr
```

<a id="sym-1103431"></a>

## FStaticMeshEditor::SetSelectedSocket

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 1113 · function

```
void FStaticMeshEditor::SetSelectedSocket(UStaticMeshSocket * InSelectedSocket)
```

Передаёт управление SocketManager->SetSelectedSocket с аргументами InSelectedSocket. Сам вызов записан как отдельная инструкция.

AST · строки 1113–1116

```
1115 Вызывает SocketManager->SetSelectedSocket(InSelectedSocket)
```

<a id="sym-1103432"></a>

## FStaticMeshEditor::AddSelectedSocket

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 1118 · function

```
void FStaticMeshEditor::AddSelectedSocket(UStaticMeshSocket * InSelectedSocket)
```

Передаёт управление SocketManager->AddSelectedSocket с аргументами InSelectedSocket. Сам вызов записан как отдельная инструкция.

AST · строки 1118–1121

```
1120 Вызывает SocketManager->AddSelectedSocket(InSelectedSocket)
```

<a id="sym-1103433"></a>

## FStaticMeshEditor::RemoveSelectedSocket

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 1123 · function

```
void FStaticMeshEditor::RemoveSelectedSocket(const UStaticMeshSocket * InSelectedSocket)
```

Передаёт управление SocketManager->RemoveSelectedSocket с аргументами InSelectedSocket. Сам вызов записан как отдельная инструкция.

AST · строки 1123–1126

```
1125 Вызывает SocketManager->RemoveSelectedSocket(InSelectedSocket)
```

<a id="sym-1103434"></a>

## FStaticMeshEditor::GetSelectedSocket

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 1128 · function

```
UStaticMeshSocket * FStaticMeshEditor::GetSelectedSocket() const
```

AST с фрагментами · строки 1128–1133

```
1130 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return SocketManager.IsValid() ? SocketManager->GetSelectedSocket() : nullptr;
1132 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1103435"></a>

## FStaticMeshEditor::GetSelectedSockets

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 1135 · function

```
TArray<UStaticMeshSocket * > FStaticMeshEditor::GetSelectedSockets() const
```

AST · строки 1135–1138

```
1137 Возвращает SocketManager.IsValid() ? SocketManager->GetSelectedSockets() : TArray<UStaticMeshSocket*>()
```

<a id="sym-1103436"></a>

## FStaticMeshEditor::HasSelectedSockets

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 1140 · function

```
bool FStaticMeshEditor::HasSelectedSockets() const
```

AST · строки 1140–1143

```
1142 Возвращает SocketManager.IsValid() ? SocketManager->HasSelectedSockets() : false
```

<a id="sym-1103437"></a>

## FStaticMeshEditor::DuplicateSelectedSocket

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 1145 · function

```
void FStaticMeshEditor::DuplicateSelectedSocket()
```

AST с фрагментами · строки 1145–1150

```
1147 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS SocketManager->DuplicateSelectedSocket();
1149 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1103438"></a>

## FStaticMeshEditor::DuplicateSelectedSockets

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 1152 · function

```
void FStaticMeshEditor::DuplicateSelectedSockets()
```

Передаёт управление SocketManager->DuplicateSelectedSockets без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1152–1155

```
1154 Вызывает SocketManager->DuplicateSelectedSockets()
```

<a id="sym-1103439"></a>

## FStaticMeshEditor::RequestRenameSelectedSocket

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 1157 · function

```
void FStaticMeshEditor::RequestRenameSelectedSocket()
```

Передаёт управление SocketManager->RequestRenameSelectedSocket без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1157–1160

```
1159 Вызывает SocketManager->RequestRenameSelectedSocket()
```

<a id="sym-1103440"></a>

## FStaticMeshEditor::InitSocketManager

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 1162 · function

```
void FStaticMeshEditor::InitSocketManager()
```

AST · строки 1162–1170

```
1164 Если (!SocketManager)
1166   Объявляет — FSimpleDelegate OnSocketSelectionChanged = FSimpleDelegate::CreateSP(SharedThis(this), &FStaticMeshEditor::OnSocketSelectionChanged);
1168   Записывает в SocketManager значение ISocketManager::CreateSocketManager(SharedThis(this), OnSocketSelectionChanged)
```

<a id="sym-1103441"></a>

## FStaticMeshEditor::IsPrimValid

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 1172 · function

```
bool FStaticMeshEditor::IsPrimValid(const FPrimData & InPrimData) const
```

AST · строки 1172–1193

```
1174 Если (StaticMesh->GetBodySetup())
1176   Объявляет — const FKAggregateGeom* AggGeom = &StaticMesh->GetBodySetup()->AggGeom;
1178   Выбор ветви — switch (InPrimData.PrimType)
1180     Ветка EAggCollisionShape::Sphere
1181       Возвращает AggGeom->SphereElems.IsValidIndex(InPrimData.PrimIndex)
1182     Ветка EAggCollisionShape::Box
1183       Возвращает AggGeom->BoxElems.IsValidIndex(InPrimData.PrimIndex)
1184     Ветка EAggCollisionShape::Sphyl
1185       Возвращает AggGeom->SphylElems.IsValidIndex(InPrimData.PrimIndex)
1186     Ветка EAggCollisionShape::Convex
1187       Возвращает AggGeom->ConvexElems.IsValidIndex(InPrimData.PrimIndex)
1188     Ветка EAggCollisionShape::LevelSet
1189       Возвращает AggGeom->LevelSetElems.IsValidIndex(InPrimData.PrimIndex)
1192 Возвращает false
```

<a id="sym-1103442"></a>

## FStaticMeshEditor::HasSelectedPrims

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 1195 · function

```
bool FStaticMeshEditor::HasSelectedPrims() const
```

AST · строки 1195–1198

```
1197 Возвращает (SelectedPrims.Num() > 0 ? true : false)
```

<a id="sym-1103443"></a>

## FStaticMeshEditor::GetSelectedPrims

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 1200 · function

```
const TArray<IStaticMeshEditor::FPrimData> & FStaticMeshEditor::GetSelectedPrims() const
```

Границы Ctags · строки 1200–1203

```
1202 Возвращает SelectedPrims
```

<a id="sym-1103444"></a>

## FStaticMeshEditor::AddSelectedPrim

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 1205 · function

```
void FStaticMeshEditor::AddSelectedPrim(const FPrimData & InPrimData,bool bClearSelection)
```

AST · строки 1205–1220

```
1207 Вызывает check(IsPrimValid(InPrimData))
1210 Если ( !GetStaticMeshViewport()->GetViewportClient().IsShowSimpleCollisionChecked() )
1212   Вызывает GetStaticMeshViewport()->GetViewportClient().ToggleShowSimpleCollision()
1215 Если ( bClearSelection )
1217   Вызывает ClearSelectedPrims()
1219 Вызывает SelectedPrims.Add(InPrimData)
```

<a id="sym-1103445"></a>

## FStaticMeshEditor::RemoveSelectedPrim

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 1222 · function

```
void FStaticMeshEditor::RemoveSelectedPrim(const FPrimData & InPrimData)
```

Передаёт управление SelectedPrims.Remove с аргументами InPrimData. Сам вызов записан как отдельная инструкция.

AST · строки 1222–1225

```
1224 Вызывает SelectedPrims.Remove(InPrimData)
```

<a id="sym-1103446"></a>

## FStaticMeshEditor::RemoveInvalidPrims

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 1227 · function

```
void FStaticMeshEditor::RemoveInvalidPrims()
```

AST · строки 1227–1238

```
1229 Цикл — for (int32 PrimIdx = SelectedPrims.Num() - 1; PrimIdx >= 0; PrimIdx--)
1231   Объявляет — FPrimData& PrimData = SelectedPrims[PrimIdx];
1233   Если (!IsPrimValid(PrimData))
1235     Вызывает SelectedPrims.RemoveAt(PrimIdx)
```

<a id="sym-1103447"></a>

## FStaticMeshEditor::IsSelectedPrim

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 1240 · function

```
bool FStaticMeshEditor::IsSelectedPrim(const FPrimData & InPrimData) const
```

Возвращает результат SelectedPrims.Contains с аргументами InPrimData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1240–1243

```
1242 Возвращает SelectedPrims.Contains(InPrimData)
```

<a id="sym-1103448"></a>

## FStaticMeshEditor::ClearSelectedPrims

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 1245 · function

```
void FStaticMeshEditor::ClearSelectedPrims()
```

Передаёт управление SelectedPrims.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1245–1248

```
1247 Вызывает SelectedPrims.Empty()
```

<a id="sym-1103449"></a>

## FStaticMeshEditor::DuplicateSelectedPrims

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 1250 · function

```
void FStaticMeshEditor::DuplicateSelectedPrims(const FVector * InOffset)
```

AST · строки 1250–1327

```
1252 Если (SelectedPrims.Num() > 0)
1254   Вызывает check(StaticMesh->GetBodySetup())
1256   Объявляет — FKAggregateGeom* AggGeom = &StaticMesh->GetBodySetup()->AggGeom;
1258   Вызывает GEditor->BeginTransaction(LOCTEXT("FStaticMeshEditor_DuplicateSelectedPrims", "Duplicate Collision"))
1259   Вызывает StaticMesh->GetBodySetup()->Modify()
1262   Вызывает StaticMesh->GetBodySetup()->InvalidatePhysicsData()
1264   Цикл — for (int32 PrimIdx = 0; PrimIdx < SelectedPrims.Num(); PrimIdx++)
1266     Объявляет — FPrimData& PrimData = SelectedPrims[PrimIdx];
1268     Вызывает check(IsPrimValid(PrimData))
1269     Выбор ветви — switch (PrimData.PrimType)
1271       Ветка EAggCollisionShape::Sphere
1273         Объявляет — const FKSphereElem SphereElem = AggGeom->SphereElems[PrimData.PrimIndex];
1274         Записывает в PrimData.PrimIndex значение AggGeom->SphereElems.Add(SphereElem)
1276         Выходит из ближайшего цикла или switch — break;
1277       Ветка EAggCollisionShape::Box
1279         Объявляет — const FKBoxElem BoxElem = AggGeom->BoxElems[PrimData.PrimIndex];
1280         Записывает в PrimData.PrimIndex значение AggGeom->BoxElems.Add(BoxElem)
1282         Выходит из ближайшего цикла или switch — break;
1283       Ветка EAggCollisionShape::Sphyl
1285         Объявляет — const FKSphylElem SphylElem = AggGeom->SphylElems[PrimData.PrimIndex];
1286         Записывает в PrimData.PrimIndex значение AggGeom->SphylElems.Add(SphylElem)
1288         Выходит из ближайшего цикла или switch — break;
1289       Ветка EAggCollisionShape::Convex
1291         Объявляет — const FKConvexElem ConvexElem = AggGeom->ConvexElems[PrimData.PrimIndex];
1292         Записывает в PrimData.PrimIndex значение AggGeom->ConvexElems.Add(ConvexElem)
1294         Выходит из ближайшего цикла или switch — break;
1295       Ветка EAggCollisionShape::LevelSet
1297         Объявляет — const FKLevelSetElem LevelSetElem = AggGeom->LevelSetElems[PrimData.PrimIndex];
1298         Записывает в PrimData.PrimIndex значение AggGeom->LevelSetElems.Add(LevelSetElem)
1300         Выходит из ближайшего цикла или switch — break;
1304     Если (InOffset)
1306       Объявляет — FTransform PrimTransform = GetPrimTransform(PrimData);
1307       Объявляет — FVector PrimLocation = PrimTransform.GetLocation();
1308       Обновляет PrimLocation операцией += с *InOffset
1309       Вызывает PrimTransform.SetLocation(PrimLocation)
1310       Вызывает SetPrimTransform(PrimData, PrimTransform)
1315   Вызывает RefreshCollisionChange(*StaticMesh)
1317   Вызывает GEditor->EndTransaction()
1320   Вызывает StaticMesh->MarkPackageDirty()
1323   Вызывает GetStaticMeshViewport()->RefreshViewport()
1325   Вызывает StaticMesh->SetCustomizedCollision(true)
```

<a id="sym-1103450"></a>

## FStaticMeshEditor::CopySelectedPrims

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 1329 · function

```
int32 FStaticMeshEditor::CopySelectedPrims() const
```

AST · строки 1329–1373

```
1331 Объявляет — int32 OutNumPrimsCopied = 0;
1332 Если (CanCopySelected())
1335   Вызывает UnMarkAllObjects(EObjectMark(OBJECTMARK_TagExp | OBJECTMARK_TagImp))
1338   Объявляет — UBodySetup* NewBodySetup = NewObject<UBodySetup>();
1339   Вызывает NewBodySetup->AddToRoot()
1340   Если (StaticMesh)
1342     Если (const UBodySetup* OldBodySetup = StaticMesh->GetBodySetup())
1344       Объявляет — const FKAggregateGeom& AggGeom = OldBodySetup->AggGeom;
1345       Перебор — for (const FPrimData& Prim : SelectedPrims)
1347         Если (IsPrimValid(Prim))
1349           Если (NewBodySetup->AddCollisionElemFrom(AggGeom, Prim.PrimType, Prim.PrimIndex))
1351             Операция — ++OutNumPrimsCopied
1359   Если (OutNumPrimsCopied > 0)
1361     Объявляет — FStringOutputDevice Archive;
1362     Объявляет — const FExportObjectInnerContext Context;
1363     Вызывает UExporter::ExportToOutputDevice(&Context, NewBodySetup, NULL, Archive, TEXT("copy"), 0, PPF_ExportsNotFullyQualified | PPF_Copy | PPF_Delimited, false)
1364     Объявляет — FString ExportedText = Archive;
1365     Вызывает FPlatformApplicationMisc::ClipboardCopy(*ExportedText)
1369   Вызывает NewBodySetup->RemoveFromRoot()
1372 Возвращает OutNumPrimsCopied
```

<a id="sym-1103451"></a>

## FStaticMeshEditor::PasteCopiedPrims

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 1375 · function

```
int32 FStaticMeshEditor::PasteCopiedPrims()
```

AST · строки 1375–1417

```
1377 Объявляет — int32 OutNumPrimsPasted = 0;
1378 Объявляет — FString TextToImport;
1379 Вызывает FPlatformApplicationMisc::ClipboardPaste(TextToImport)
1380 Если (!TextToImport.IsEmpty())
1382   Объявляет — UPackage* TempPackage = NewObject<UPackage>(nullptr, TEXT("/Engine/Editor/StaticMeshEditor/Transient"), RF_Transient);
1383   Вызывает TempPackage->AddToRoot()
1386   Объявляет — FBodySetupObjectTextFactory Factory;
1387   Вызывает Factory.ProcessBuffer(TempPackage, RF_Transactional, TextToImport)
1388   Если (Factory.NewBodySetups.Num() > 0)
1390     Если (UBodySetup* BodySetup = StaticMesh->GetBodySetup())
1392       Вызывает GEditor->BeginTransaction(LOCTEXT("FStaticMeshEditor_PasteCopiedPrims", "Paste Collision"))
1393       Вызывает BodySetup->Modify()
1394       Вызывает BodySetup->InvalidatePhysicsData()
1397       Перебор — for (const UBodySetup* NewBodySetup : Factory.NewBodySetups)
1399         Вызывает BodySetup->AddCollisionFrom(NewBodySetup->AggGeom)
1400         Обновляет OutNumPrimsPasted операцией += с NewBodySetup->AggGeom.GetElementCount()
1403       Вызывает RefreshCollisionChange(*StaticMesh)
1404       Вызывает GEditor->EndTransaction()
1405       Вызывает StaticMesh->MarkPackageDirty()
1406       Вызывает GetStaticMeshViewport()->RefreshViewport()
1407       Вызывает StaticMesh->SetCustomizedCollision(true)
1413   Вызывает TempPackage->RemoveFromRoot()
1416 Возвращает OutNumPrimsPasted
```

<a id="sym-1103452"></a>

## FStaticMeshEditor::TranslateSelectedPrims

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 1419 · function

```
void FStaticMeshEditor::TranslateSelectedPrims(const FVector & InDrag)
```

AST · строки 1419–1439

```
1421 Вызывает check(StaticMesh->GetBodySetup())
1422 Вызывает StaticMesh->GetBodySetup()->InvalidatePhysicsData()
1424 Цикл — for (int32 PrimIdx = 0; PrimIdx < SelectedPrims.Num(); PrimIdx++)
1426   Объявляет — const FPrimData& PrimData = SelectedPrims[PrimIdx];
1428   Объявляет — FTransform PrimTransform = GetPrimTransform(PrimData);
1430   Объявляет — FVector PrimLocation = PrimTransform.GetLocation();
1431   Обновляет PrimLocation операцией += с InDrag
1432   Вызывает PrimTransform.SetLocation(PrimLocation)
1434   Вызывает SetPrimTransform(PrimData, PrimTransform)
1438 Вызывает RefreshCollisionChange(*StaticMesh)
```

<a id="sym-1103453"></a>

## FStaticMeshEditor::RotateSelectedPrims

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 1441 · function

```
void FStaticMeshEditor::RotateSelectedPrims(const FRotator & InRot)
```

AST · строки 1441–1467

```
1443 Вызывает check(StaticMesh->GetBodySetup())
1444 Вызывает StaticMesh->GetBodySetup()->InvalidatePhysicsData()
1446 Объявляет — const FQuat DeltaQ = InRot.Quaternion();
1448 Цикл — for (int32 PrimIdx = 0; PrimIdx < SelectedPrims.Num(); PrimIdx++)
1450   Объявляет — const FPrimData& PrimData = SelectedPrims[PrimIdx];
1452   Объявляет — FTransform PrimTransform = GetPrimTransform(PrimData);
1454   Объявляет — FRotator ActorRotWind, ActorRotRem;
1455   Вызывает PrimTransform.Rotator().GetWindingAndRemainder(ActorRotWind, ActorRotRem)
1457   Объявляет — const FQuat ActorQ = ActorRotRem.Quaternion();
1458   Объявляет — FRotator NewActorRotRem = FRotator(DeltaQ * ActorQ);
1459   Вызывает NewActorRotRem.Normalize()
1460   Вызывает PrimTransform.SetRotation(NewActorRotRem.Quaternion())
1462   Вызывает SetPrimTransform(PrimData, PrimTransform)
1466 Вызывает RefreshCollisionChange(*StaticMesh)
```

<a id="sym-1103454"></a>

## FStaticMeshEditor::ScaleSelectedPrims

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 1469 · function

```
void FStaticMeshEditor::ScaleSelectedPrims(const FVector & InScale)
```

AST · строки 1469–1516

```
1471 Вызывает check(StaticMesh->GetBodySetup())
1472 Вызывает StaticMesh->GetBodySetup()->InvalidatePhysicsData()
1474 Объявляет — FKAggregateGeom* AggGeom = &StaticMesh->GetBodySetup()->AggGeom;
1476 Объявляет — FVector ModifiedScale = InScale;
1477 Вызывает FSnappingUtils::AdjustPercentageBasedScale(ModifiedScale)
1480 Объявляет — float SimplePrimitiveScaleSpeedFactor = static_cast<float>( StaticMesh->GetBounds().SphereRadius );
1482 Цикл — for (int32 PrimIdx = 0; PrimIdx < SelectedPrims.Num(); PrimIdx++)
1484   Объявляет — const FPrimData& PrimData = SelectedPrims[PrimIdx];
1486   Вызывает check(IsPrimValid(PrimData))
1487   Выбор ветви — switch (PrimData.PrimType)
1489     Ветка EAggCollisionShape::Sphere
1490       Вызывает AggGeom->SphereElems[PrimData.PrimIndex].ScaleElem(SimplePrimitiveScaleSpeedFactor * ModifiedScale, MinPrimSize)
1491       Выходит из ближайшего цикла или switch — break;
1492     Ветка EAggCollisionShape::Box
1493       Вызывает AggGeom->BoxElems[PrimData.PrimIndex].ScaleElem(SimplePrimitiveScaleSpeedFactor * ModifiedScale, MinPrimSize)
1494       Выходит из ближайшего цикла или switch — break;
1495     Ветка EAggCollisionShape::Sphyl
1496       Вызывает AggGeom->SphylElems[PrimData.PrimIndex].ScaleElem(SimplePrimitiveScaleSpeedFactor * ModifiedScale, MinPrimSize)
1497       Выходит из ближайшего цикла или switch — break;
1498     Ветка EAggCollisionShape::Convex
1499       Вызывает AggGeom->ConvexElems[PrimData.PrimIndex].ScaleElem(ModifiedScale, MinPrimSize)
1500       Выходит из ближайшего цикла или switch — break;
1501     Ветка EAggCollisionShape::LevelSet
1504       Объявляет — FTransform ScaledTransform = AggGeom->LevelSetElems[PrimData.PrimIndex].GetCenteredTransform();
1505       Вызывает ScaledTransform.SetScale3D(ScaledTransform.GetScale3D() + ModifiedScale)
1506       Вызывает AggGeom->LevelSetElems[PrimData.PrimIndex].SetCenteredTransform(ScaledTransform)
1507       Выходит из ближайшего цикла или switch — break;
1511   Вызывает StaticMesh->SetCustomizedCollision(true)
1515 Вызывает RefreshCollisionChange(*StaticMesh)
```

<a id="sym-1103455"></a>

## FStaticMeshEditor::CalcSelectedPrimsAABB

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 1518 · function

```
bool FStaticMeshEditor::CalcSelectedPrimsAABB(FBox & OutBox) const
```

AST · строки 1518–1549

```
1520 Вызывает check(StaticMesh->GetBodySetup())
1522 Объявляет — FKAggregateGeom* AggGeom = &StaticMesh->GetBodySetup()->AggGeom;
1524 Цикл — for (int32 PrimIdx = 0; PrimIdx < SelectedPrims.Num(); PrimIdx++)
1526   Объявляет — const FPrimData& PrimData = SelectedPrims[PrimIdx];
1528   Вызывает check(IsPrimValid(PrimData))
1529   Выбор ветви — switch (PrimData.PrimType)
1531     Ветка EAggCollisionShape::Sphere
1532       Обновляет OutBox операцией += с AggGeom->SphereElems[PrimData.PrimIndex].CalcAABB(FTransform::Identity, 1.f)
1533       Выходит из ближайшего цикла или switch — break;
1534     Ветка EAggCollisionShape::Box
1535       Обновляет OutBox операцией += с AggGeom->BoxElems[PrimData.PrimIndex].CalcAABB(FTransform::Identity, 1.f)
1536       Выходит из ближайшего цикла или switch — break;
1537     Ветка EAggCollisionShape::Sphyl
1538       Обновляет OutBox операцией += с AggGeom->SphylElems[PrimData.PrimIndex].CalcAABB(FTransform::Identity, 1.f)
1539       Выходит из ближайшего цикла или switch — break;
1540     Ветка EAggCollisionShape::Convex
1541       Обновляет OutBox операцией += с AggGeom->ConvexElems[PrimData.PrimIndex].CalcAABB(FTransform::Identity, FVector(1.f))
1542       Выходит из ближайшего цикла или switch — break;
1543     Ветка EAggCollisionShape::LevelSet
1544       Обновляет OutBox операцией += с AggGeom->LevelSetElems[PrimData.PrimIndex].CalcAABB(FTransform::Identity, FVector(1.f))
1545       Выходит из ближайшего цикла или switch — break;
1548 Возвращает HasSelectedPrims()
```

<a id="sym-1103456"></a>

## FStaticMeshEditor::GetLastSelectedPrimTransform

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 1551 · function

```
bool FStaticMeshEditor::GetLastSelectedPrimTransform(FTransform & OutTransform) const
```

AST · строки 1551–1590

```
1553 Если (SelectedPrims.Num() > 0)
1555   Вызывает check(StaticMesh->GetBodySetup())
1557   Объявляет — const FKAggregateGeom* AggGeom = &StaticMesh->GetBodySetup()->AggGeom;
1559   Объявляет — const FPrimData& PrimData = SelectedPrims.Last();
1565   Если (IsPrimValid(PrimData) == false)
1567     Возвращает false
1570   Выбор ветви — switch (PrimData.PrimType)
1572     Ветка EAggCollisionShape::Sphere
1573       Записывает в OutTransform значение AggGeom->SphereElems[PrimData.PrimIndex].GetTransform()
1574       Выходит из ближайшего цикла или switch — break;
1575     Ветка EAggCollisionShape::Box
1576       Записывает в OutTransform значение AggGeom->BoxElems[PrimData.PrimIndex].GetTransform()
1577       Выходит из ближайшего цикла или switch — break;
1578     Ветка EAggCollisionShape::Sphyl
1579       Записывает в OutTransform значение AggGeom->SphylElems[PrimData.PrimIndex].GetTransform()
1580       Выходит из ближайшего цикла или switch — break;
1581     Ветка EAggCollisionShape::Convex
1582       Записывает в OutTransform значение AggGeom->ConvexElems[PrimData.PrimIndex].GetTransform()
1583       Выходит из ближайшего цикла или switch — break;
1584     Ветка EAggCollisionShape::LevelSet
1585       Записывает в OutTransform значение AggGeom->LevelSetElems[PrimData.PrimIndex].GetCenteredTransform()
1586       Выходит из ближайшего цикла или switch — break;
1589 Возвращает HasSelectedPrims()
```

<a id="sym-1103457"></a>

## FStaticMeshEditor::GetPrimTransform

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 1592 · function

```
FTransform FStaticMeshEditor::GetPrimTransform(const FPrimData & InPrimData) const
```

AST · строки 1592–1613

```
1594 Вызывает check(StaticMesh->GetBodySetup())
1596 Объявляет — const FKAggregateGeom* AggGeom = &StaticMesh->GetBodySetup()->AggGeom;
1598 Вызывает check(IsPrimValid(InPrimData))
1599 Выбор ветви — switch (InPrimData.PrimType)
1601   Ветка EAggCollisionShape::Sphere
1602     Возвращает AggGeom->SphereElems[InPrimData.PrimIndex].GetTransform()
1603   Ветка EAggCollisionShape::Box
1604     Возвращает AggGeom->BoxElems[InPrimData.PrimIndex].GetTransform()
1605   Ветка EAggCollisionShape::Sphyl
1606     Возвращает AggGeom->SphylElems[InPrimData.PrimIndex].GetTransform()
1607   Ветка EAggCollisionShape::Convex
1608     Возвращает AggGeom->ConvexElems[InPrimData.PrimIndex].GetTransform()
1609   Ветка EAggCollisionShape::LevelSet
1610     Возвращает AggGeom->LevelSetElems[InPrimData.PrimIndex].GetCenteredTransform()
1612 Возвращает FTransform::Identity
```

<a id="sym-1103458"></a>

## FStaticMeshEditor::SetPrimTransform

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 1615 · function

```
void FStaticMeshEditor::SetPrimTransform(const FPrimData & InPrimData,const FTransform & InPrimTransform) const
```

AST · строки 1615–1642

```
1617 Вызывает check(StaticMesh->GetBodySetup())
1619 Объявляет — FKAggregateGeom* AggGeom = &StaticMesh->GetBodySetup()->AggGeom;
1621 Вызывает check(IsPrimValid(InPrimData))
1622 Выбор ветви — switch (InPrimData.PrimType)
1624   Ветка EAggCollisionShape::Sphere
1625     Вызывает AggGeom->SphereElems[InPrimData.PrimIndex].SetTransform(InPrimTransform)
1626     Выходит из ближайшего цикла или switch — break;
1627   Ветка EAggCollisionShape::Box
1628     Вызывает AggGeom->BoxElems[InPrimData.PrimIndex].SetTransform(InPrimTransform)
1629     Выходит из ближайшего цикла или switch — break;
1630   Ветка EAggCollisionShape::Sphyl
1631     Вызывает AggGeom->SphylElems[InPrimData.PrimIndex].SetTransform(InPrimTransform)
1632     Выходит из ближайшего цикла или switch — break;
1633   Ветка EAggCollisionShape::Convex
1634     Вызывает AggGeom->ConvexElems[InPrimData.PrimIndex].SetTransform(InPrimTransform)
1635     Выходит из ближайшего цикла или switch — break;
1636   Ветка EAggCollisionShape::LevelSet
1637     Вызывает AggGeom->LevelSetElems[InPrimData.PrimIndex].SetCenteredTransform(InPrimTransform)
1638     Выходит из ближайшего цикла или switch — break;
1641 Вызывает StaticMesh->SetCustomizedCollision(true)
```

<a id="sym-1103459"></a>

## FStaticMeshEditor::OverlapsExistingPrim

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 1644 · function

```
bool FStaticMeshEditor::OverlapsExistingPrim(const FPrimData & InPrimData) const
```

AST · строки 1644–1757

```
1646 Вызывает check(StaticMesh->GetBodySetup())
1648 Объявляет — const FKAggregateGeom* AggGeom = &StaticMesh->GetBodySetup()->AggGeom;
1651 Вызывает check(IsPrimValid(InPrimData))
1652 Выбор ветви — switch (InPrimData.PrimType)
1654   Ветка EAggCollisionShape::Sphere
1656     Объявляет — const FKSphereElem InSphereElem = AggGeom->SphereElems[InPrimData.PrimIndex];
1657     Объявляет — const FTransform InElemTM = InSphereElem.GetTransform();
1658     Цикл — for (int32 i = 0; i < AggGeom->SphereElems.Num(); ++i)
1660       Если ( i == InPrimData.PrimIndex )
1662         Переходит к следующей итерации — continue;
1665       Объявляет — const FKSphereElem& SphereElem = AggGeom->SphereElems[i];
1666       Объявляет — const FTransform ElemTM = SphereElem.GetTransform();
1667       Если ( InElemTM.Equals(ElemTM) )
1669         Возвращает true
1673     Выходит из ближайшего цикла или switch — break;
1674   Ветка EAggCollisionShape::Box
1676     Объявляет — const FKBoxElem InBoxElem = AggGeom->BoxElems[InPrimData.PrimIndex];
1677     Объявляет — const FTransform InElemTM = InBoxElem.GetTransform();
1678     Цикл — for (int32 i = 0; i < AggGeom->BoxElems.Num(); ++i)
1680       Если ( i == InPrimData.PrimIndex )
1682         Переходит к следующей итерации — continue;
1685       Объявляет — const FKBoxElem& BoxElem = AggGeom->BoxElems[i];
1686       Объявляет — const FTransform ElemTM = BoxElem.GetTransform();
1687       Если ( InElemTM.Equals(ElemTM) )
1689         Возвращает true
1693     Выходит из ближайшего цикла или switch — break;
1694   Ветка EAggCollisionShape::Sphyl
1696     Объявляет — const FKSphylElem InSphylElem = AggGeom->SphylElems[InPrimData.PrimIndex];
1697     Объявляет — const FTransform InElemTM = InSphylElem.GetTransform();
1698     Цикл — for (int32 i = 0; i < AggGeom->SphylElems.Num(); ++i)
1700       Если ( i == InPrimData.PrimIndex )
1702         Переходит к следующей итерации — continue;
1705       Объявляет — const FKSphylElem& SphylElem = AggGeom->SphylElems[i];
1706       Объявляет — const FTransform ElemTM = SphylElem.GetTransform();
1707       Если ( InElemTM.Equals(ElemTM) )
1709         Возвращает true
1713     Выходит из ближайшего цикла или switch — break;
1714   Ветка EAggCollisionShape::Convex
1716     Объявляет — const FKConvexElem InConvexElem = AggGeom->ConvexElems[InPrimData.PrimIndex];
1717     Объявляет — const FTransform InElemTM = InConvexElem.GetTransform();
1718     Цикл — for (int32 i = 0; i < AggGeom->ConvexElems.Num(); ++i)
1720       Если ( i == InPrimData.PrimIndex )
1722         Переходит к следующей итерации — continue;
1725       Объявляет — const FKConvexElem& ConvexElem = AggGeom->ConvexElems[i];
1726       Объявляет — const FTransform ElemTM = ConvexElem.GetTransform();
1727       Если ( InElemTM.Equals(ElemTM) )
1729         Возвращает true
1733     Выходит из ближайшего цикла или switch — break;
1734   Ветка EAggCollisionShape::LevelSet
1736     Объявляет — const FKLevelSetElem InLevelSetElem = AggGeom->LevelSetElems[InPrimData.PrimIndex];
1737     Объявляет — const FTransform InElemTM = InLevelSetElem.GetTransform();
1738     Цикл — for (int32 i = 0; i < AggGeom->LevelSetElems.Num(); ++i)
1740       Если (i == InPrimData.PrimIndex)
1742         Переходит к следующей итерации — continue;
1745       Объявляет — const FKLevelSetElem& LevelSetElem = AggGeom->LevelSetElems[i];
1746       Объявляет — const FTransform ElemTM = LevelSetElem.GetTransform();
1747       Если (InElemTM.Equals(ElemTM))
1749         Возвращает true
1753     Выходит из ближайшего цикла или switch — break;
1756 Возвращает false
```

<a id="sym-1103460"></a>

## FStaticMeshEditor::RefreshTool

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 1759 · function

```
void FStaticMeshEditor::RefreshTool()
```

AST · строки 1759–1772

```
1761 Объявляет — int32 NumLODs = StaticMesh->GetNumLODs();
1762 Цикл — for (int32 LODIndex = 0; LODIndex < NumLODs; ++LODIndex)
1764   Вызывает UpdateLODStats(LODIndex)
1767 Вызывает OnSelectedLODChangedResetOnRefresh.Clear()
1768 Объявляет — bool bForceRefresh = true;
1769 Вызывает StaticMeshDetailsView->SetObject( StaticMesh, bForceRefresh )
1771 Вызывает RefreshViewport()
```

<a id="sym-1103461"></a>

## FStaticMeshEditor::RefreshViewport

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 1774 · function

```
void FStaticMeshEditor::RefreshViewport()
```

AST · строки 1774–1780

```
1776 Если (GetStaticMeshViewport().IsValid())
1778   Вызывает GetStaticMeshViewport()->RefreshViewport()
```

<a id="sym-1103462"></a>

## FStaticMeshEditor::IsShowSimpleCollisionChecked

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 1782 · function

```
bool FStaticMeshEditor::IsShowSimpleCollisionChecked() const
```

AST · строки 1782–1785

```
1784 Возвращает GetStaticMeshViewport().IsValid() && GetStaticMeshViewport()->GetViewportClient().IsShowSimpleCollisionChecked()
```

<a id="sym-1103463"></a>

## FStaticMeshEditor::ToggleShowSimpleCollision

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 1787 · function

```
void FStaticMeshEditor::ToggleShowSimpleCollision()
```

AST · строки 1787–1793

```
1789 Если (GetStaticMeshViewport().IsValid())
1791   Вызывает GetStaticMeshViewport()->GetViewportClient().ToggleShowSimpleCollision()
```

<a id="sym-1103464"></a>

## FStaticMeshEditor::GenerateUVChannelComboList

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 1795 · function

```
void FStaticMeshEditor::GenerateUVChannelComboList(UToolMenu * InMenu)
```

AST · строки 1795–1858

```
1797 Объявляет — FUIAction DrawUVsAction;
1799 Объявляет — FStaticMeshEditorViewportClient& ViewportClient = GetStaticMeshViewport()->GetViewportClient();
1801 Записывает в DrawUVsAction.ExecuteAction значение FExecuteAction::CreateRaw(&ViewportClient, &FStaticMeshEditorViewportClient::SetDrawUVOverlay, false)
1804 Записывает в DrawUVsAction.GetActionCheckState значение FGetActionCheckState::CreateLambda([&ViewportClient]() {return ViewportClient.IsDrawUVOverlayChecked() ? ECheckBoxState::Unchecked : ECheckBoxState::Checked; })
1808 Объявляет — FToolMenuSection& Section = InMenu->AddSection("UVDisplayOptions");
1809 Вызывает Section.AddMenuEntry( "ShowUVSToggle", LOCTEXT("ShowUVSToggle", "None"), LOCTEXT("ShowUVSToggle_Tooltip", "Toggles display of the static mesh's UVs."), FSlateIcon(), DrawUVsAction, EUserInterfaceActionType::RadioButton )
1818 Вызывает Section.AddSeparator("ShowUVSToggleSeperator")
1820 Объявляет — int32 MaxUVChannels = FMath::Max<int32>(GetNumUVChannels(), 1);
1821 Объявляет — FName UVChannelIDName("UVChannel_ID");
1822 Цикл — for (int32 UVChannelID = 0; UVChannelID < MaxUVChannels; ++UVChannelID)
1824   Объявляет — FUIAction MenuAction;
1825   Вызывает MenuAction.ExecuteAction.BindSP(this, &FStaticMeshEditor::SetCurrentViewedUVChannel, UVChannelID)
1826   Вызывает MenuAction.GetActionCheckState.BindSP(this, &FStaticMeshEditor::GetUVChannelCheckState, UVChannelID)
1828   Вызывает UVChannelIDName.SetNumber(UVChannelID+1)
1829   Вызывает Section.AddMenuEntry( UVChannelIDName, FText::Format(LOCTEXT("UVChannel_ID", "UV Channel {0}"), FText::AsNumber(UVChannelID)), FText::Format(LOCTEXT("UVChannel_ID_ToolTip", "Overlay UV Channel {0} on the viewport"), FText::AsNumber(UVChannelID)), FSlateIcon(), MenuAction, EUserInterfaceActionType::RadioButton )
1841 Если (TSharedPtr<FStaticMeshEditor> StaticMeshEditor = StaticMeshEditor::GetStaticMeshEditorFromMenuContext(InMenu))
1843   Объявляет — FToolMenuSection& Section = InMenu->AddSection("UVActionOptions");
1845   Объявляет — FUIAction MenuAction;
1846   Вызывает MenuAction.ExecuteAction.BindSP(this, &FStaticMeshEditor::RemoveCurrentUVChannel)
1847   Вызывает MenuAction.CanExecuteAction.BindSP(this, &FStaticMeshEditor::CanRemoveUVChannel)
1848   Вызывает Section.AddMenuEntry( "Remove_UVChannel", LOCTEXT("Remove_UVChannel", "Remove Selected"), LOCTEXT("Remove_UVChannel_ToolTip", "Remove currently selected UV channel from the static mesh"), FSlateIcon(), MenuAction, EUserInterfaceActionType::Button )
```

<a id="sym-1103465"></a>

## FStaticMeshEditor::GenerateUVChannelComboList::__anoncd1f91dd0e02

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 1804 · function

```
FStaticMeshEditor::GenerateUVChannelComboList::__anoncd1f91dd0e02()
```

Лямбда AST · строки 1804–1804

```
1804 Захват лямбды — [&ViewportClient]
1804 Возвращает ViewportClient.IsDrawUVOverlayChecked() ? ECheckBoxState::Unchecked : ECheckBoxState::Checked
```

<a id="sym-1103466"></a>

## FStaticMeshEditor::UpdateLODStats

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 1861 · function

```
void FStaticMeshEditor::UpdateLODStats(int32 CurrentLOD)
```

AST · строки 1861–1879

```
1863 Записывает в NumTriangles[CurrentLOD] значение 0
1864 Записывает в NumVertices[CurrentLOD] значение 0
1865 Записывает в NumUVChannels[CurrentLOD] значение 0
1866 Объявляет — int32 NumLODLevels = 0;
1868 Если ( StaticMesh->GetRenderData())
1870   Записывает в NumLODLevels значение StaticMesh->GetRenderData()->LODResources.Num()
1871   Если (CurrentLOD >= 0 && CurrentLOD < NumLODLevels)
1873     Объявляет — FStaticMeshLODResources& LODModel = StaticMesh->GetRenderData()->LODResources[CurrentLOD];
1874     Записывает в NumTriangles[CurrentLOD] значение LODModel.GetNumTriangles()
1875     Записывает в NumVertices[CurrentLOD] значение LODModel.GetNumVertices()
1876     Записывает в NumUVChannels[CurrentLOD] значение LODModel.VertexBuffers.StaticMeshVertexBuffer.GetNumTexCoords()
```

<a id="sym-1103467"></a>

## FStaticMeshEditor::ComboBoxSelectionChanged

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 1881 · function

```
void FStaticMeshEditor::ComboBoxSelectionChanged(TSharedPtr<FString> NewSelection,ESelectInfo::Type)
```

AST · строки 1881–1884

```
1883 Вызывает GetStaticMeshViewport()->RefreshViewport()
```

<a id="sym-1103468"></a>

## FStaticMeshEditor::HandleReimportMesh

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 1886 · function

```
void FStaticMeshEditor::HandleReimportMesh(const FReimportParameters ReimportParameters)
```

AST · строки 1886–1907

```
1889 Если (StaticMesh)
1891   Объявляет — constexpr bool bAskForNewFileIfMissingTrue = true;
1892   Объявляет — constexpr bool bShowNotificationTrue = true;
1893   Объявляет — const FString PreferredReimportFileEmpty = TEXT("");
1894   Объявляет — constexpr FReimportHandler* SpecifiedReimportHandlerNull = nullptr;
1895   Объявляет — constexpr int32 SourceFileIndex = INDEX_NONE;
1896   Объявляет — constexpr bool bAutomatedFalse = false;
1897   Вызывает FReimportManager::Instance()->ReimportAsync(StaticMesh , bAskForNewFileIfMissingTrue , bShowNotificationTrue , PreferredReimportFileEmpty , SpecifiedReimportHandlerNull , SourceFileIndex , ReimportParameters.bWithNewFile , bAutomatedFalse , ReimportParameters.bWithDialog)
```

<a id="sym-1103469"></a>

## FStaticMeshEditor::HandleReimportAllMesh

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 1909 · function

```
void FStaticMeshEditor::HandleReimportAllMesh(const FReimportParameters ReimportParameters)
```

AST · строки 1909–1948

```
1912 Если (StaticMesh)
1914   Объявляет — constexpr bool bAskForNewFileIfMissingTrue = true;
1915   Объявляет — constexpr bool bShowNotificationTrue = true;
1916   Объявляет — const FString PreferredReimportFileEmpty = TEXT("");
1917   Объявляет — constexpr FReimportHandler* SpecifiedReimportHandlerNull = nullptr;
1918   Объявляет — constexpr int32 SourceFileIndex = INDEX_NONE;
1919   Объявляет — constexpr bool bAutomatedFalse = false;
1921   Если (FReimportManager::Instance()->Reimport(StaticMesh , bAskForNewFileIfMissingTrue , bShowNotificationTrue , PreferredReimportFileEmpty , SpecifiedReimportHandlerNull , SourceFileIndex , ReimportParameters.bWithNewFile , bAutomatedFalse , ReimportParameters.bWithDialog))
1932     Цикл — for (int32 LodIndex = 1; LodIndex < StaticMesh->GetNumLODs(); ++LodIndex)
1935       Если (StaticMesh->GetSourceModel(LodIndex).bImportWithBaseMesh)
1937         Переходит к следующей итерации — continue;
1940       Объявляет — bool bHasBeenSimplified = !StaticMesh->IsMeshDescriptionValid(LodIndex) || StaticMesh->IsReductionActive(LodIndex);
1941       Если (!bHasBeenSimplified)
1943         Вызывает FbxMeshUtils::ImportMeshLODDialog(StaticMesh, LodIndex)
```

<a id="sym-1103470"></a>

## FStaticMeshEditor::GetCurrentUVChannel

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 1950 · function

```
int32 FStaticMeshEditor::GetCurrentUVChannel()
```

AST · строки 1950–1953

```
1952 Возвращает FMath::Min(CurrentViewedUVChannel, GetNumUVChannels())
```

<a id="sym-1103471"></a>

## FStaticMeshEditor::GetCurrentLODLevel

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 1955 · function

```
int32 FStaticMeshEditor::GetCurrentLODLevel()
```

AST · строки 1955–1962

```
1957 Если (GetStaticMeshComponent())
1959   Возвращает GetStaticMeshComponent()->ForcedLodModel
1961 Возвращает 0
```

<a id="sym-1103472"></a>

## FStaticMeshEditor::GetCurrentLODIndex

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 1964 · function

```
int32 FStaticMeshEditor::GetCurrentLODIndex()
```

AST · строки 1964–1969

```
1966 Объявляет — int32 Index = GetCurrentLODLevel();
1968 Возвращает Index == 0? 0 : Index - 1
```

<a id="sym-1103473"></a>

## FStaticMeshEditor::GetCustomData

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 1971 · function

```
int32 FStaticMeshEditor::GetCustomData(const int32 Key) const
```

AST · строки 1971–1978

```
1973 Если (!CustomEditorData.Contains(Key))
1975   Возвращает INDEX_NONE
1977 Возвращает CustomEditorData[Key]
```

<a id="sym-1103474"></a>

## FStaticMeshEditor::SetCustomData

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 1980 · function

```
void FStaticMeshEditor::SetCustomData(const int32 Key,const int32 CustomData)
```

AST · строки 1980–1983

```
1982 Записывает в CustomEditorData.FindOrAdd(Key) значение CustomData
```

<a id="sym-1103475"></a>

## FStaticMeshEditor::GenerateKDop

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 1985 · function

```
void FStaticMeshEditor::GenerateKDop(const FVector * Directions,uint32 NumDirections)
```

AST · строки 1985–2013

```
1987 Объявляет — TArray<FVector> DirArray;
1988 Цикл — for(uint32 DirectionIndex = 0;DirectionIndex < NumDirections;DirectionIndex++)
1990   Вызывает DirArray.Add(Directions[DirectionIndex])
1993 Вызывает GEditor->BeginTransaction(LOCTEXT("FStaticMeshEditor_GenerateKDop", "Create Convex Collision"))
1994 Объявляет — const int32 PrimIndex = GenerateKDopAsSimpleCollision(StaticMesh, DirArray);
1995 Если (PrimIndex != INDEX_NONE)
1997   Записывает в StaticMesh->GetBodySetup()->AggGeom.ConvexElems[PrimIndex].bIsGenerated значение true
1999 Вызывает GEditor->EndTransaction()
2000 Если (PrimIndex != INDEX_NONE)
2002   Если (FEngineAnalytics::IsAvailable())
2004     Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.StaticMesh.Collision"), TEXT("Type"), TEXT("KDop Collision"))
2006   Объявляет — const FPrimData PrimData = FPrimData(EAggCollisionShape::Convex, PrimIndex);
2007   Вызывает ClearSelectedPrims()
2008   Вызывает AddSelectedPrim(PrimData, true)
2012 Вызывает GetStaticMeshViewport()->RefreshViewport()
```

<a id="sym-1103476"></a>

## FStaticMeshEditor::OnCollisionBox

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 2015 · function

```
void FStaticMeshEditor::OnCollisionBox()
```

AST · строки 2015–2040

```
2017 Вызывает GEditor->BeginTransaction(LOCTEXT("FStaticMeshEditor_OnCollisionBox", "Create Box Collision"))
2018 Объявляет — const int32 PrimIndex = GenerateBoxAsSimpleCollision(StaticMesh);
2019 Если (PrimIndex != INDEX_NONE)
2021   Записывает в StaticMesh->GetBodySetup()->AggGeom.BoxElems[PrimIndex].bIsGenerated значение true
2023 Вызывает GEditor->EndTransaction()
2024 Если (PrimIndex != INDEX_NONE)
2026   Если (FEngineAnalytics::IsAvailable())
2028     Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.StaticMesh.Collision"), TEXT("Type"), TEXT("Box Collision"))
2030   Объявляет — const FPrimData PrimData = FPrimData(EAggCollisionShape::Box, PrimIndex);
2031   Вызывает ClearSelectedPrims()
2032   Вызывает AddSelectedPrim(PrimData, true)
2033   Цикл с условием — while( OverlapsExistingPrim(PrimData) )
2035     Вызывает TranslateSelectedPrims(OverlapNudge)
2039 Вызывает GetStaticMeshViewport()->RefreshViewport()
```

<a id="sym-1103477"></a>

## FStaticMeshEditor::OnCollisionSphere

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 2042 · function

```
void FStaticMeshEditor::OnCollisionSphere()
```

AST · строки 2042–2067

```
2044 Вызывает GEditor->BeginTransaction(LOCTEXT("FStaticMeshEditor_OnCollisionSphere", "Create Sphere Collision"))
2045 Объявляет — const int32 PrimIndex = GenerateSphereAsSimpleCollision(StaticMesh);
2046 Если (PrimIndex != INDEX_NONE)
2048   Записывает в StaticMesh->GetBodySetup()->AggGeom.SphereElems[PrimIndex].bIsGenerated значение true
2050 Вызывает GEditor->EndTransaction()
2051 Если (PrimIndex != INDEX_NONE)
2053   Если (FEngineAnalytics::IsAvailable())
2055     Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.StaticMesh.Collision"), TEXT("Type"), TEXT("Sphere Collision"))
2057   Объявляет — const FPrimData PrimData = FPrimData(EAggCollisionShape::Sphere, PrimIndex);
2058   Вызывает ClearSelectedPrims()
2059   Вызывает AddSelectedPrim(PrimData, true)
2060   Цикл с условием — while( OverlapsExistingPrim(PrimData) )
2062     Вызывает TranslateSelectedPrims(OverlapNudge)
2066 Вызывает GetStaticMeshViewport()->RefreshViewport()
```

<a id="sym-1103478"></a>

## FStaticMeshEditor::OnCollisionSphyl

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 2069 · function

```
void FStaticMeshEditor::OnCollisionSphyl()
```

AST · строки 2069–2094

```
2071 Вызывает GEditor->BeginTransaction(LOCTEXT("FStaticMeshEditor_OnCollisionSphyl", "Create Capsule Collision"))
2072 Объявляет — const int32 PrimIndex = GenerateSphylAsSimpleCollision(StaticMesh);
2073 Если (PrimIndex != INDEX_NONE)
2075   Записывает в StaticMesh->GetBodySetup()->AggGeom.SphylElems[PrimIndex].bIsGenerated значение true
2077 Вызывает GEditor->EndTransaction()
2078 Если (PrimIndex != INDEX_NONE)
2080   Если (FEngineAnalytics::IsAvailable())
2082     Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.StaticMesh.Collision"), TEXT("Type"), TEXT("Capsule Collision"))
2084   Объявляет — const FPrimData PrimData = FPrimData(EAggCollisionShape::Sphyl, PrimIndex);
2085   Вызывает ClearSelectedPrims()
2086   Вызывает AddSelectedPrim(PrimData, true)
2087   Цикл с условием — while( OverlapsExistingPrim(PrimData) )
2089     Вызывает TranslateSelectedPrims(OverlapNudge)
2093 Вызывает GetStaticMeshViewport()->RefreshViewport()
```

<a id="sym-1103479"></a>

## FStaticMeshEditor::OnRemoveCollision

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 2096 · function

```
void FStaticMeshEditor::OnRemoveCollision(void)
```

AST · строки 2096–2123

```
2098 Объявляет — UBodySetup* BS = StaticMesh->GetBodySetup();
2099 Вызывает check(BS != NULL && BS->AggGeom.GetElementCount() > 0)
2101 Вызывает ClearSelectedPrims()
2104 Вызывает FlushRenderingCommands()
2106 Вызывает GEditor->BeginTransaction(LOCTEXT("FStaticMeshEditor_RemoveCollision", "Remove Collision"))
2107 Вызывает StaticMesh->GetBodySetup()->Modify()
2109 Вызывает StaticMesh->GetBodySetup()->RemoveSimpleCollision()
2111 Вызывает GEditor->EndTransaction()
2114 Вызывает RefreshCollisionChange(*StaticMesh)
2117 Вызывает StaticMesh->MarkPackageDirty()
2120 Вызывает GetStaticMeshViewport()->RefreshViewport()
2122 Вызывает StaticMesh->SetCustomizedCollision(true)
```

<a id="sym-1103480"></a>

## FStaticMeshEditor::CanRemoveCollision

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 2125 · function

```
bool FStaticMeshEditor::CanRemoveCollision()
```

AST · строки 2125–2129

```
2127 Объявляет — UBodySetup* BS = StaticMesh->GetBodySetup();
2128 Возвращает (BS != NULL && BS->AggGeom.GetElementCount() > 0)
```

<a id="sym-1103481"></a>

## AddVertexIfNotPresent

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 2132 · function

```
void AddVertexIfNotPresent(TArray<FVector3f> & Vertices,const FVector3f & NewVertex)
```

AST · строки 2132–2150

```
2134 Объявляет — bool bIsPresent = false;
2136 Цикл — for(int32 i=0; i<Vertices.Num(); i++)
2138   Объявляет — float diffSqr = (NewVertex - Vertices[i]).SizeSquared();
2139   Если (diffSqr < 0.01f * 0.01f)
2141     Записывает в bIsPresent значение 1
2142     Выходит из ближайшего цикла или switch — break;
2146 Если (!bIsPresent)
2148   Вызывает Vertices.Add(NewVertex)
```

<a id="sym-1103482"></a>

## FStaticMeshEditor::OnConvertBoxToConvexCollision

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 2152 · function

```
void FStaticMeshEditor::OnConvertBoxToConvexCollision()
```

AST · строки 2152–2214

```
2155 Если (StaticMesh->GetBodySetup())
2157   Объявляет — int32 ShouldReplace = FMessageDialog::Open( EAppMsgType::YesNo, LOCTEXT("ConvertBoxCollisionPrompt", "Are you sure you want to convert all box collision?") );
2158   Если (ShouldReplace == EAppReturnType::Yes)
2160     Объявляет — UBodySetup* BodySetup = StaticMesh->GetBodySetup();
2162     Объявляет — int32 NumBoxElems = BodySetup->AggGeom.BoxElems.Num();
2163     Если (NumBoxElems > 0)
2165       Вызывает ClearSelectedPrims()
2168       Вызывает FlushRenderingCommands()
2170       Объявляет — FKConvexElem* NewConvexColl = NULL;
2174       Объявляет — TArray<FKConvexElem> TempArray;
2176       Цикл — for (int32 i=0; i<NumBoxElems; i++)
2178         Объявляет — const FKBoxElem& BoxColl = BodySetup->AggGeom.BoxElems[i];
2181         Записывает в NewConvexColl значение new(TempArray) FKConvexElem()
2182         Вызывает NewConvexColl->ConvexFromBoxElem(BoxColl)
2186       Вызывает BodySetup->InvalidatePhysicsData()
2189       Вызывает BodySetup->AggGeom.ConvexElems.Append(TempArray)
2192       Вызывает BodySetup->AggGeom.BoxElems.Empty()
2194       Вызывает BodySetup->CreatePhysicsMeshes()
2197       Объявляет — FKAggregateGeom* AggGeom = &StaticMesh->GetBodySetup()->AggGeom;
2198       Цикл — for (int32 i = 0; i < NumBoxElems; ++i)
2200         Вызывает AddSelectedPrim(FPrimData(EAggCollisionShape::Convex, (AggGeom->ConvexElems.Num() - (i+1))), false)
2203       Вызывает RefreshCollisionChange(*StaticMesh)
2205       Вызывает StaticMesh->MarkPackageDirty()
2208       Вызывает GetStaticMeshViewport()->RefreshViewport()
2210       Вызывает StaticMesh->SetCustomizedCollision(true)
```

<a id="sym-1103483"></a>

## FStaticMeshEditor::OnCopyCollisionFromSelectedStaticMesh

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 2216 · function

```
void FStaticMeshEditor::OnCopyCollisionFromSelectedStaticMesh()
```

AST · строки 2216–2258

```
2218 Объявляет — UStaticMesh* SelectedMesh = GetFirstSelectedStaticMeshInContentBrowser();
2219 Вызывает check(SelectedMesh && SelectedMesh != StaticMesh && SelectedMesh->GetBodySetup())
2221 Объявляет — UBodySetup* BodySetup = StaticMesh->GetBodySetup();
2223 Вызывает ClearSelectedPrims()
2226 Вызывает FlushRenderingCommands()
2228 Вызывает GEditor->BeginTransaction(LOCTEXT("FStaticMeshEditor_CopyCollisionFromSelectedStaticMesh", "Copy Collision from Selected Static Mesh"))
2229 Вызывает BodySetup->Modify()
2232 Вызывает BodySetup->CopyBodyPropertiesFrom(SelectedMesh->GetBodySetup())
2235 Если ( !GetStaticMeshViewport()->GetViewportClient().IsShowSimpleCollisionChecked() )
2237   Вызывает GetStaticMeshViewport()->GetViewportClient().ToggleShowSimpleCollision()
2241 Вызывает BodySetup->InvalidatePhysicsData()
2242 Вызывает BodySetup->CreatePhysicsMeshes()
2244 Вызывает GEditor->EndTransaction()
2246 Вызывает RefreshCollisionChange(*StaticMesh)
2248 Вызывает StaticMesh->MarkPackageDirty()
2252 Вызывает GUnrealEd->RedrawLevelEditingViewports()
2255 Вызывает GetStaticMeshViewport()->RefreshViewport()
2257 Вызывает StaticMesh->SetCustomizedCollision(true)
```

<a id="sym-1103484"></a>

## FStaticMeshEditor::CanCopyCollisionFromSelectedStaticMesh

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 2260 · function

```
bool FStaticMeshEditor::CanCopyCollisionFromSelectedStaticMesh() const
```

AST · строки 2260–2280

```
2262 Объявляет — bool CanCopy = false;
2264 Объявляет — TArray<FAssetData> SelectedAssets;
2265 Вызывает GEditor->GetContentBrowserSelections(SelectedAssets)
2266 Если (SelectedAssets.Num() == 1)
2268   Объявляет — FAssetData& Asset = SelectedAssets[0];
2269   Если (Asset.GetClass() == UStaticMesh::StaticClass())
2271     Объявляет — UStaticMesh* SelectedMesh = Cast<UStaticMesh>(Asset.GetAsset());
2272     Если (SelectedMesh && SelectedMesh != StaticMesh && SelectedMesh->GetBodySetup())
2274       Записывает в CanCopy значение true
2279 Возвращает CanCopy
```

<a id="sym-1103485"></a>

## FStaticMeshEditor::GetFirstSelectedStaticMeshInContentBrowser

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 2282 · function

```
UStaticMesh * FStaticMeshEditor::GetFirstSelectedStaticMeshInContentBrowser() const
```

AST · строки 2282–2297

```
2284 Объявляет — TArray<FAssetData> SelectedAssets;
2285 Вызывает GEditor->GetContentBrowserSelections(SelectedAssets)
2287 Перебор — for(auto& Asset : SelectedAssets)
2289   Объявляет — UStaticMesh* SelectedMesh = Cast<UStaticMesh>(Asset.GetAsset());
2290   Если (SelectedMesh)
2292     Возвращает SelectedMesh
2296 Возвращает NULL
```

<a id="sym-1103486"></a>

## FStaticMeshEditor::SetEditorMesh

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 2299 · function

```
void FStaticMeshEditor::SetEditorMesh(UStaticMesh * InStaticMesh,bool bResetCamera)
```

AST · строки 2299–2349

```
2301 Вызывает ClearSelectedPrims()
2303 Если (StaticMesh)
2305   Вызывает StaticMesh->GetOnMeshChanged().RemoveAll(this)
2308 Записывает в StaticMesh значение InStaticMesh
2311 Объявляет — const int32 ArraySize = MAX_STATIC_MESH_LODS;
2312 Вызывает NumVertices.Empty(ArraySize)
2313 Вызывает NumVertices.AddZeroed(ArraySize)
2314 Вызывает NumTriangles.Empty(ArraySize)
2315 Вызывает NumTriangles.AddZeroed(ArraySize)
2316 Вызывает NumUVChannels.Empty(ArraySize)
2317 Вызывает NumUVChannels.AddZeroed(ArraySize)
2319 Если (StaticMesh)
2321   Вызывает StaticMesh->GetOnMeshChanged().AddRaw(this, &FStaticMeshEditor::OnMeshChanged)
2323   Объявляет — int32 NumLODs = StaticMesh->GetNumLODs();
2324   Цикл — for (int32 LODIndex = 0; LODIndex < NumLODs; ++LODIndex)
2326     Вызывает UpdateLODStats(LODIndex)
2331 Вызывает StaticMeshDetailsView->SetObject(StaticMesh)
2333 Если (SStaticMeshEditorViewport* StaticMeshViewport = GetStaticMeshViewport().Get())
2335   Вызывает StaticMeshViewport->UpdatePreviewMesh(StaticMesh, bResetCamera)
2336   Вызывает StaticMeshViewport->RefreshViewport()
2337   Если (EditorModeManager)
2340     Если (USelection* ComponentSet = EditorModeManager->GetSelectedComponents())
2342       Вызывает ComponentSet->BeginBatchSelectOperation()
2343       Вызывает ComponentSet->DeselectAll()
2344       Вызывает ComponentSet->Select(StaticMeshViewport->GetStaticMeshComponent(), true)
2345       Вызывает ComponentSet->EndBatchSelectOperation()
```

<a id="sym-1103487"></a>

## FStaticMeshEditor::OnChangeMesh

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 2351 · function

```
void FStaticMeshEditor::OnChangeMesh()
```

AST · строки 2351–2369

```
2353 Объявляет — UStaticMesh* SelectedMesh = GetFirstSelectedStaticMeshInContentBrowser();
2354 Вызывает check(SelectedMesh != NULL && SelectedMesh != StaticMesh)
2356 Вызывает RemoveEditingObject(StaticMesh)
2357 Вызывает AddEditingObject(SelectedMesh)
2359 Вызывает SetEditorMesh(SelectedMesh)
2362 Вызывает ClearSelectedPrims()
2363 Вызывает GetSelectedEdges().Empty()
2365 Если (SocketManager.IsValid())
2367   Вызывает SocketManager->UpdateStaticMesh()
```

<a id="sym-1103488"></a>

## FStaticMeshEditor::CanChangeMesh

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 2371 · function

```
bool FStaticMeshEditor::CanChangeMesh() const
```

AST · строки 2371–2391

```
2373 Объявляет — bool CanChange = false;
2375 Объявляет — TArray<FAssetData> SelectedAssets;
2376 Вызывает GEditor->GetContentBrowserSelections(SelectedAssets)
2377 Если (SelectedAssets.Num() == 1)
2379   Объявляет — FAssetData& Asset = SelectedAssets[0];
2380   Если (Asset.GetClass() == UStaticMesh::StaticClass())
2382     Объявляет — UStaticMesh* SelectedMesh = Cast<UStaticMesh>(Asset.GetAsset());
2383     Если (SelectedMesh && SelectedMesh != StaticMesh)
2385       Записывает в CanChange значение true
2390 Возвращает CanChange
```

<a id="sym-1103489"></a>

## FStaticMeshEditor::OnSaveGeneratedLODs

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 2393 · function

```
void FStaticMeshEditor::OnSaveGeneratedLODs()
```

AST · строки 2393–2406

```
2395 Если (StaticMesh)
2397   Вызывает StaticMesh->GenerateLodsInPackage()
2400   Объявляет — auto Selected = StaticMeshDetailsView->GetSelectedObjects();
2401   Вызывает StaticMeshDetailsView->SetObjects(Selected, true)
2404   Вызывает GetStaticMeshViewport()->RefreshViewport()
```

<a id="sym-1103490"></a>

## FStaticMeshEditor::DoDecomp

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 2408 · function

```
void FStaticMeshEditor::DoDecomp(uint32 InHullCount,int32 InMaxHullVerts,uint32 InHullPrecision)
```

AST · строки 2408–2497

```
2411 Если (StaticMesh && StaticMesh->GetRenderData())
2413   Объявляет — FStaticMeshLODResources& LODModel = StaticMesh->GetRenderData()->LODResources[0];
2416   Объявляет — const FScopedBusyCursor BusyCursor;
2419   Объявляет — int32 NumVerts = LODModel.VertexBuffers.StaticMeshVertexBuffer.GetNumVertices();
2420   Объявляет — TArray<FVector3f> Verts;
2421   Вызывает Verts.SetNumUninitialized(NumVerts)
2422   Цикл — for(int32 i=0; i<NumVerts; i++)
2424     Объявляет — const FVector3f& Vert = LODModel.VertexBuffers.PositionVertexBuffer.VertexPosition(i);
2425     Записывает в Verts[i] значение Vert
2429   Объявляет — TArray<uint32> AllIndices;
2430   Вызывает LODModel.IndexBuffer.GetCopy(AllIndices)
2433   Объявляет — TArray<uint32> CollidingIndices;
2434   Перебор — for(const FStaticMeshSection& Section : LODModel.Sections)
2436     Если (Section.bEnableCollision)
2438       Цикл — for (uint32 IndexIdx = Section.FirstIndex; IndexIdx < Section.FirstIndex + (Section.NumTriangles * 3); IndexIdx++)
2440         Вызывает CollidingIndices.Add(AllIndices[IndexIdx])
2445   Вызывает ClearSelectedPrims()
2448   Вызывает FlushRenderingCommands()
2451   Объявляет — UBodySetup* bs = StaticMesh->GetBodySetup();
2452   Если (bs)
2454     Вызывает bs->RemoveSimpleCollision()
2456   Иначе
2459     Вызывает StaticMesh->CreateBodySetup()
2460     Записывает в bs значение StaticMesh->GetBodySetup()
2464   Если (Verts.Num() >= 3 && CollidingIndices.Num() >= 3)
2466     Ветка препроцессора — #if USE_ASYNC_DECOMP
2468       Если (DecomposeMeshToHullsAsync)
2470         Вызывает DecomposeMeshToHullsAsync->Release()
2473       Записывает в DecomposeMeshToHullsAsync значение CreateIDecomposeMeshToHullAsync()
2474       Вызывает DecomposeMeshToHullsAsync->DecomposeMeshToHullsAsyncBegin(bs, MoveTemp(Verts), MoveTemp(CollidingIndices), InHullCount, InMaxHullVerts, InHullPrecision)
2475       Ветка препроцессора — #else
2476         Вызывает DecomposeMeshToHulls(bs, Verts, CollidingIndices, InHullCount, InMaxHullVerts, InHullPrecision)
2481   Если ( !GetStaticMeshViewport()->GetViewportClient().IsShowSimpleCollisionChecked() )
2483     Вызывает GetStaticMeshViewport()->GetViewportClient().ToggleShowSimpleCollision()
2487   Вызывает RefreshCollisionChange(*StaticMesh)
2490   Вызывает StaticMesh->MarkPackageDirty()
2493   Вызывает GetStaticMeshViewport()->RefreshViewport()
2495   Вызывает StaticMesh->SetCustomizedCollision(true)
```

<a id="sym-1103491"></a>

## FStaticMeshEditor::GetSelectedEdges

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 2499 · function

```
TSet<int32> & FStaticMeshEditor::GetSelectedEdges()
```

Границы Ctags · строки 2499–2502

```
2501 Возвращает GetStaticMeshViewport()->GetSelectedEdges()
```

<a id="sym-1103492"></a>

## FStaticMeshEditor::GetNumTriangles

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 2504 · function

```
int32 FStaticMeshEditor::GetNumTriangles(int32 LODLevel) const
```

AST · строки 2504–2507

```
2506 Возвращает NumTriangles.IsValidIndex(LODLevel) ? NumTriangles[LODLevel] : 0
```

<a id="sym-1103493"></a>

## FStaticMeshEditor::GetNumVertices

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 2509 · function

```
int32 FStaticMeshEditor::GetNumVertices(int32 LODLevel) const
```

AST · строки 2509–2512

```
2511 Возвращает NumVertices.IsValidIndex(LODLevel) ? NumVertices[LODLevel] : 0
```

<a id="sym-1103494"></a>

## FStaticMeshEditor::GetNumUVChannels

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 2514 · function

```
int32 FStaticMeshEditor::GetNumUVChannels(int32 LODLevel) const
```

AST · строки 2514–2517

```
2516 Возвращает NumUVChannels.IsValidIndex(LODLevel) ? NumUVChannels[LODLevel] : 0
```

<a id="sym-1103495"></a>

## FStaticMeshEditor::DeleteSelected

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 2519 · function

```
void FStaticMeshEditor::DeleteSelected()
```

AST · строки 2519–2530

```
2521 Если (HasSelectedSockets())
2523   Вызывает DeleteSelectedSockets()
2526 Если (HasSelectedPrims())
2528   Вызывает DeleteSelectedPrims()
```

<a id="sym-1103496"></a>

## FStaticMeshEditor::CanDeleteSelected

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 2532 · function

```
bool FStaticMeshEditor::CanDeleteSelected() const
```

AST · строки 2532–2535

```
2534 Возвращает GetOpenMethod() != EAssetOpenMethod::View && (HasSelectedSockets() || HasSelectedPrims())
```

<a id="sym-1103497"></a>

## FStaticMeshEditor::DeleteSelectedSockets

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 2537 · function

```
void FStaticMeshEditor::DeleteSelectedSockets()
```

AST · строки 2537–2542

```
2539 Вызывает check(SocketManager.IsValid())
2541 Вызывает SocketManager->DeleteSelectedSockets()
```

<a id="sym-1103498"></a>

## FStaticMeshEditor::DeleteSelectedPrims

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 2544 · function

```
void FStaticMeshEditor::DeleteSelectedPrims()
```

AST с фрагментами · строки 2544–2611

```
2546 Если (SelectedPrims.Num() > 0)
2549   Операция — struct FCompareFPrimDataPrimIndex { FORCEINLINE bool operator()(const FPrimData& A, const FPrimData& B) const { return A.PrimIndex < B.PrimIndex; } }
2556   Вызывает SelectedPrims.Sort(FCompareFPrimDataPrimIndex())
2558   Вызывает check(StaticMesh->GetBodySetup())
2560   Объявляет — FKAggregateGeom* AggGeom = &StaticMesh->GetBodySetup()->AggGeom;
2562   Вызывает GEditor->BeginTransaction(LOCTEXT("FStaticMeshEditor_DeleteSelectedPrims", "Delete Collision"))
2563   Вызывает StaticMesh->GetBodySetup()->Modify()
2565   Цикл — for (int32 PrimIdx = SelectedPrims.Num() - 1; PrimIdx >= 0; PrimIdx--)
2567     Объявляет — const FPrimData& PrimData = SelectedPrims[PrimIdx];
2569     Вызывает check(IsPrimValid(PrimData))
2570     Выбор ветви — switch (PrimData.PrimType)
2572       Ветка EAggCollisionShape::Sphere
2573         Вызывает AggGeom->SphereElems.RemoveAt(PrimData.PrimIndex)
2574         Выходит из ближайшего цикла или switch — break;
2575       Ветка EAggCollisionShape::Box
2576         Вызывает AggGeom->BoxElems.RemoveAt(PrimData.PrimIndex)
2577         Выходит из ближайшего цикла или switch — break;
2578       Ветка EAggCollisionShape::Sphyl
2579         Вызывает AggGeom->SphylElems.RemoveAt(PrimData.PrimIndex)
2580         Выходит из ближайшего цикла или switch — break;
2581       Ветка EAggCollisionShape::Convex
2582         Вызывает AggGeom->ConvexElems.RemoveAt(PrimData.PrimIndex)
2583         Выходит из ближайшего цикла или switch — break;
2584       Ветка EAggCollisionShape::LevelSet
2585         Вызывает AggGeom->LevelSetElems.RemoveAt(PrimData.PrimIndex)
2586         Выходит из ближайшего цикла или switch — break;
2590   Вызывает GEditor->EndTransaction()
2592   Вызывает ClearSelectedPrims()
2595   Вызывает FlushRenderingCommands()
2598   Вызывает StaticMesh->GetBodySetup()->InvalidatePhysicsData()
2601   Вызывает RefreshCollisionChange(*StaticMesh)
2604   Вызывает StaticMesh->MarkPackageDirty()
2607   Вызывает GetStaticMeshViewport()->RefreshViewport()
2609   Вызывает StaticMesh->SetCustomizedCollision(true)
```

<a id="sym-1103499"></a>

## FStaticMeshEditor::DeleteSelectedPrims::FCompareFPrimDataPrimIndex::operator ()

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 2551 · function

```
bool FStaticMeshEditor::DeleteSelectedPrims::FCompareFPrimDataPrimIndex::operator ()(const FPrimData & A,const FPrimData & B) const
```

Результат определяет оператор < для левого операнда A.PrimIndex и правого операнда B.PrimIndex.

AST · строки 2551–2554

```
2553 Возвращает A.PrimIndex < B.PrimIndex
```

<a id="sym-1103500"></a>

## FStaticMeshEditor::DuplicateSelected

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 2613 · function

```
void FStaticMeshEditor::DuplicateSelected()
```

AST · строки 2613–2619

```
2615 Вызывает DuplicateSelectedSockets()
2617 Объявляет — const FVector InitialOffset(20.f);
2618 Вызывает DuplicateSelectedPrims(&InitialOffset)
```

<a id="sym-1103501"></a>

## FStaticMeshEditor::CanDuplicateSelected

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 2621 · function

```
bool FStaticMeshEditor::CanDuplicateSelected() const
```

AST · строки 2621–2624

```
2623 Возвращает GetOpenMethod() != EAssetOpenMethod::View && (HasSelectedSockets() || HasSelectedPrims())
```

<a id="sym-1103502"></a>

## FStaticMeshEditor::CopySelected

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 2626 · function

```
void FStaticMeshEditor::CopySelected()
```

Передаёт управление CopySelectedPrims без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2626–2629

```
2628 Вызывает CopySelectedPrims()
```

<a id="sym-1103503"></a>

## FStaticMeshEditor::CanCopySelected

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 2631 · function

```
bool FStaticMeshEditor::CanCopySelected() const
```

Возвращает результат HasSelectedPrims без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2631–2634

```
2633 Возвращает HasSelectedPrims()
```

<a id="sym-1103504"></a>

## FStaticMeshEditor::PasteCopied

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 2636 · function

```
void FStaticMeshEditor::PasteCopied()
```

Передаёт управление PasteCopiedPrims без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2636–2639

```
2638 Вызывает PasteCopiedPrims()
```

<a id="sym-1103505"></a>

## FStaticMeshEditor::CanPasteCopied

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 2641 · function

```
bool FStaticMeshEditor::CanPasteCopied() const
```

AST · строки 2641–2652

```
2643 Если (GetOpenMethod() == EAssetOpenMethod::View)
2645   Возвращает false
2648 Объявляет — FString TextToImport;
2649 Вызывает FPlatformApplicationMisc::ClipboardPaste(TextToImport)
2650 Объявляет — FBodySetupObjectTextFactory Factory;
2651 Возвращает Factory.CanCreateObjectsFromText(TextToImport)
```

<a id="sym-1103506"></a>

## FStaticMeshEditor::CanRenameSelected

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 2654 · function

```
bool FStaticMeshEditor::CanRenameSelected() const
```

AST · строки 2654–2657

```
2656 Возвращает GetOpenMethod() != EAssetOpenMethod::View && (HasSelectedSockets())
```

<a id="sym-1103507"></a>

## FStaticMeshEditor::ExecuteFindInExplorer

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 2659 · function

```
void FStaticMeshEditor::ExecuteFindInExplorer()
```

AST · строки 2659–2669

```
2661 Если ( ensure(StaticMesh->GetAssetImportData()) )
2663   Объявляет — const FString SourceFilePath = StaticMesh->GetAssetImportData()->GetFirstFilename();
2664   Если ( SourceFilePath.Len() && IFileManager::Get().FileSize( *SourceFilePath ) != INDEX_NONE )
2666     Вызывает FPlatformProcess::ExploreFolder( *FPaths::GetPath(SourceFilePath) )
```

<a id="sym-1103508"></a>

## FStaticMeshEditor::CanExecuteSourceCommands

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 2671 · function

```
bool FStaticMeshEditor::CanExecuteSourceCommands() const
```

AST · строки 2671–2681

```
2673 Если ( !StaticMesh->GetAssetImportData() )
2675   Возвращает false
2678 Объявляет — const FString& SourceFilePath = StaticMesh->GetAssetImportData()->GetFirstFilename();
2680 Возвращает SourceFilePath.Len() && IFileManager::Get().FileSize(*SourceFilePath) != INDEX_NONE
```

<a id="sym-1103509"></a>

## FStaticMeshEditor::OnObjectReimported

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 2683 · function

```
void FStaticMeshEditor::OnObjectReimported(UObject * InObject)
```

AST · строки 2683–2697

```
2686 Если (StaticMesh == InObject)
2689   Объявляет — bool bResetCamera = false;
2690   Вызывает SetEditorMesh(Cast<UStaticMesh>(InObject), bResetCamera)
2692   Если (SocketManager.IsValid())
2694     Вызывает SocketManager->UpdateStaticMesh()
```

<a id="sym-1103510"></a>

## FStaticMeshEditor::GetViewMode

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 2699 · function

```
EViewModeIndex FStaticMeshEditor::GetViewMode() const
```

AST · строки 2699–2710

```
2701 Если (GetStaticMeshViewport().IsValid())
2703   Объявляет — const FStaticMeshEditorViewportClient& ViewportClient = GetStaticMeshViewport()->GetViewportClient();
2704   Возвращает ViewportClient.GetViewMode()
2706 Иначе
2708   Возвращает VMI_Unknown
```

<a id="sym-1103511"></a>

## FStaticMeshEditor::GetViewportClient

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 2712 · function

```
FEditorViewportClient & FStaticMeshEditor::GetViewportClient()
```

Границы Ctags · строки 2712–2715

```
2714 Возвращает GetStaticMeshViewport()->GetViewportClient()
```

<a id="sym-1103512"></a>

## FStaticMeshEditor::OnConvexDecomposition

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 2717 · function

```
void FStaticMeshEditor::OnConvexDecomposition()
```

Передаёт управление TabManager->TryInvokeTab с аргументами CollisionTabId. Сам вызов записан как отдельная инструкция.

AST · строки 2717–2720

```
2719 Вызывает TabManager->TryInvokeTab(CollisionTabId)
```

<a id="sym-1103513"></a>

## FStaticMeshEditor::OnRequestClose

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 2722 · function

```
bool FStaticMeshEditor::OnRequestClose(EAssetEditorCloseReason InCloseReason)
```

AST · строки 2722–2760

```
2724 Объявляет — bool bAllowClose = true;
2726 Если (GetOpenMethod() != EAssetOpenMethod::View && InCloseReason != EAssetEditorCloseReason::AssetForceDeleted && StaticMeshDetails.IsValid() && StaticMeshDetails.Pin()->IsApplyNeeded())
2729   Объявляет — EAppReturnType::Type YesNoCancelReply = FMessageDialog::Open( EAppMsgType::YesNoCancel, FText::Format( LOCTEXT("ShouldApplyLODChanges", "Would you like to apply level of detail changes to {0}?\n\n(No will lose all changes!)"), FText::FromString( StaticMesh->GetName() ) ) );
2734   Выбор ветви — switch (YesNoCancelReply)
2736     Ветка EAppReturnType::Yes
2737       Вызывает StaticMeshDetails.Pin()->ApplyChanges()
2738       Записывает в bAllowClose значение true
2739       Выходит из ближайшего цикла или switch — break;
2740     Ветка EAppReturnType::No
2742       Записывает в bAllowClose значение true
2743       Выходит из ближайшего цикла или switch — break;
2744     Ветка EAppReturnType::Cancel
2746       Записывает в bAllowClose значение false
2747       Выходит из ближайшего цикла или switch — break;
2751 Обновляет bAllowClose операцией &= с GetEditorModeManager().OnRequestClose()
2754 Если (bAllowClose)
2756   Вызывает GetEditorModeManager().ActivateDefaultMode()
2759 Возвращает bAllowClose
```

<a id="sym-1103514"></a>

## FStaticMeshEditor::SetupReadOnlyMenuProfiles

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 2762 · function

```
void FStaticMeshEditor::SetupReadOnlyMenuProfiles(FReadOnlyAssetEditorCustomization & OutReadOnlyCustomization)
```

AST · строки 2762–2779

```
2764 Объявляет — FName ReadOnlyOwnerName("StaticMeshEditorReadOnly");
2767 Вызывает OutReadOnlyCustomization.ToolbarPermissionList.AddAllowListItem(ReadOnlyOwnerName, "UVToolbar")
2770 Объявляет — FNamePermissionList& AssetMenuPermissionList = OutReadOnlyCustomization.MainMenuSubmenuPermissionLists.FindOrAdd("Asset");
2771 Вызывает AssetMenuPermissionList.AddDenyListItem(ReadOnlyOwnerName, FStaticMeshEditorCommands::Get().BakeMaterials->GetCommandName())
2774 Объявляет — FNamePermissionList& EditMenuPermissionList = OutReadOnlyCustomization.MainMenuSubmenuPermissionLists.FindOrAdd("Edit");
2775 Вызывает EditMenuPermissionList.AddDenyListItem(ReadOnlyOwnerName, "DeleteSocket")
2776 Вызывает EditMenuPermissionList.AddDenyListItem(ReadOnlyOwnerName, "DuplicateSocket")
```

<a id="sym-1103515"></a>

## FStaticMeshEditor::RegisterOnPostUndo

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 2781 · function

```
void FStaticMeshEditor::RegisterOnPostUndo(const FOnPostUndo & Delegate)
```

Передаёт управление OnPostUndo.Add с аргументами  Delegate . Сам вызов записан как отдельная инструкция.

AST · строки 2781–2784

```
2783 Вызывает OnPostUndo.Add( Delegate )
```

<a id="sym-1103516"></a>

## FStaticMeshEditor::UnregisterOnPostUndo

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 2786 · function

```
void FStaticMeshEditor::UnregisterOnPostUndo(SWidget * Widget)
```

Передаёт управление OnPostUndo.RemoveAll с аргументами  Widget . Сам вызов записан как отдельная инструкция.

AST · строки 2786–2789

```
2788 Вызывает OnPostUndo.RemoveAll( Widget )
```

<a id="sym-1103517"></a>

## FStaticMeshEditor::NotifyPostChange

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 2791 · function

```
void FStaticMeshEditor::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,FProperty * PropertyThatChanged)
```

AST · строки 2791–2819

```
2793 Если (StaticMesh && StaticMesh->GetBodySetup())
2795   Вызывает StaticMesh->GetBodySetup()->CreatePhysicsMeshes()
2796   Вызывает RemoveInvalidPrims()
2798   Если (UStaticMesh::GetLODGroupMemberName() == PropertyChangedEvent.GetPropertyName())
2800     Вызывает RefreshTool()
2802   Иначе
2802     Если (PropertyChangedEvent.GetPropertyName() == TEXT("CollisionResponses"))
2804       Цикл — for (FThreadSafeObjectIterator Iter(UStaticMeshComponent::StaticClass()); Iter; ++Iter)
2806         Объявляет — UStaticMeshComponent* StaticMeshComponent = Cast<UStaticMeshComponent>(*Iter);
2807         Если (StaticMeshComponent->GetStaticMesh() == StaticMesh)
2809           Вызывает StaticMeshComponent->UpdateCollisionFromStaticMesh()
2810           Вызывает StaticMeshComponent->MarkRenderTransformDirty()
2815 Иначе
2817   Вызывает RemoveInvalidPrims()
```

<a id="sym-1103518"></a>

## FStaticMeshEditor::UndoAction

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 2821 · function

```
void FStaticMeshEditor::UndoAction()
```

Передаёт управление GEditor->UndoTransaction без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2821–2824

```
2823 Вызывает GEditor->UndoTransaction()
```

<a id="sym-1103519"></a>

## FStaticMeshEditor::RedoAction

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 2826 · function

```
void FStaticMeshEditor::RedoAction()
```

Передаёт управление GEditor->RedoTransaction без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2826–2829

```
2828 Вызывает GEditor->RedoTransaction()
```

<a id="sym-1103520"></a>

## FStaticMeshEditor::PostUndo

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 2831 · function

```
void FStaticMeshEditor::PostUndo(bool bSuccess)
```

AST · строки 2831–2837

```
2833 Вызывает RemoveInvalidPrims()
2834 Вызывает RefreshTool()
2836 Вызывает OnPostUndo.Broadcast()
```

<a id="sym-1103521"></a>

## FStaticMeshEditor::PostRedo

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 2839 · function

```
void FStaticMeshEditor::PostRedo(bool bSuccess)
```

AST · строки 2839–2845

```
2841 Вызывает RemoveInvalidPrims()
2842 Вызывает RefreshTool()
2844 Вызывает OnPostUndo.Broadcast()
```

<a id="sym-1103522"></a>

## FStaticMeshEditor::OnMeshChanged

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 2847 · function

```
void FStaticMeshEditor::OnMeshChanged()
```

AST · строки 2847–2850

```
2849 Вызывает GetStaticMeshViewport()->GetViewportClient().OnMeshChanged()
```

<a id="sym-1103523"></a>

## FStaticMeshEditor::OnSocketSelectionChanged

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 2852 · function

```
void FStaticMeshEditor::OnSocketSelectionChanged()
```

AST · строки 2852–2863

```
2854 Если (HasSelectedSockets())
2856   Вызывает ClearSelectedPrims()
2857   Вызывает GetStaticMeshViewport()->GetViewportClient().OnSocketSelectionChanged(GetSelectedSockets()[0])
2859 Иначе
2861   Вызывает GetStaticMeshViewport()->GetViewportClient().OnSocketSelectionChanged(nullptr)
```

<a id="sym-1103524"></a>

## FStaticMeshEditor::OnPostReimport

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 2865 · function

```
void FStaticMeshEditor::OnPostReimport(UObject * InObject,bool bSuccess)
```

AST · строки 2865–2877

```
2868 Если ( InObject != StaticMesh )
2870   Завершает вызов без значения
2873 Если (bSuccess)
2875   Вызывает RefreshTool()
```

<a id="sym-1103525"></a>

## FStaticMeshEditor::SetCurrentViewedUVChannel

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 2879 · function

```
void FStaticMeshEditor::SetCurrentViewedUVChannel(int32 InNewUVChannel)
```

AST · строки 2879–2883

```
2881 Записывает в CurrentViewedUVChannel значение FMath::Clamp(InNewUVChannel, 0, GetNumUVChannels())
2882 Вызывает GetStaticMeshViewport()->GetViewportClient().SetDrawUVOverlay(true)
```

<a id="sym-1103526"></a>

## FStaticMeshEditor::GetUVChannelCheckState

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 2885 · function

```
ECheckBoxState FStaticMeshEditor::GetUVChannelCheckState(int32 TestUVChannel) const
```

AST · строки 2885–2888

```
2887 Возвращает CurrentViewedUVChannel == TestUVChannel && GetStaticMeshViewport()->GetViewportClient().IsDrawUVOverlayChecked() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1103527"></a>

## FStaticMeshEditor::Tick

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 2890 · function

```
void FStaticMeshEditor::Tick(float DeltaTime)
```

AST · строки 2890–2909

```
2892 Ветка препроцессора — #if USE_ASYNC_DECOMP
2894   Если (DecomposeMeshToHullsAsync)
2896     Если (DecomposeMeshToHullsAsync->IsComplete())
2898       Вызывает DecomposeMeshToHullsAsync->Release()
2899       Записывает в DecomposeMeshToHullsAsync значение nullptr
2900       Записывает в GConvexDecompositionNotificationState->IsActive значение false
2902     Иначе
2902       Если (GConvexDecompositionNotificationState)
2904         Записывает в GConvexDecompositionNotificationState->IsActive значение true
2905         Записывает в GConvexDecompositionNotificationState->Status значение DecomposeMeshToHullsAsync->GetCurrentStatus()
```

<a id="sym-1103528"></a>

## FStaticMeshEditor::GetStatId

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 2911 · function

```
TStatId FStaticMeshEditor::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FStaticMeshEditor, STATGROUP_TaskGraphTasks. Сам вызов записан как отдельная инструкция.

AST · строки 2911–2914

```
2913 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FStaticMeshEditor, STATGROUP_TaskGraphTasks)
```

<a id="sym-1103529"></a>

## FStaticMeshEditor::AddViewportOverlayWidget

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 2916 · function

```
void FStaticMeshEditor::AddViewportOverlayWidget(TSharedRef<SWidget> InOverlaidWidget,int32 ZOrder)
```

AST · строки 2916–2927

```
2918 Объявляет — TSharedPtr<SStaticMeshEditorViewport> Viewport = GetStaticMeshViewport();
2920 Если (Viewport.IsValid() && Viewport->GetViewportOverlay().IsValid())
2922   Операция — Viewport->GetViewportOverlay()->AddSlot(ZOrder) [ InOverlaidWidget ]
```

<a id="sym-1103530"></a>

## FStaticMeshEditor::RemoveViewportOverlayWidget

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 2929 · function

```
void FStaticMeshEditor::RemoveViewportOverlayWidget(TSharedRef<SWidget> InViewportOverlayWidget)
```

AST · строки 2929–2937

```
2931 Объявляет — TSharedPtr<SStaticMeshEditorViewport> Viewport = GetStaticMeshViewport();
2933 Если (Viewport.IsValid() && Viewport->GetViewportOverlay().IsValid())
2935   Вызывает Viewport->GetViewportOverlay()->RemoveSlot(InViewportOverlayWidget)
```

<a id="sym-1103531"></a>

## FStaticMeshEditor::CreateEditorModeManager

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 2940 · function

```
void FStaticMeshEditor::CreateEditorModeManager()
```

AST · строки 2940–2975

```
2952 Объявляет — TSharedPtr<FAssetEditorModeManager> NewManager = MakeShared<FAssetEditorModeManager>();
2954 Объявляет — TSharedPtr<SStaticMeshEditorViewport> StaticMeshEditorViewport = GetStaticMeshViewport();
2955 Если (StaticMeshEditorViewport.IsValid())
2957   Объявляет — TSharedPtr<FEditorModeTools> SharedModeTools = StaticMeshEditorViewport->GetViewportClient().GetModeTools()->AsShared();
2958   Записывает в NewManager значение StaticCastSharedPtr<FAssetEditorModeManager>(SharedModeTools)
2959   Вызывает check(NewManager.IsValid())
2961   Объявляет — TSharedRef<FAdvancedPreviewScene> PreviewScene = StaticMeshEditorViewport->GetPreviewScene();
2962   Вызывает NewManager->SetPreviewScene(&PreviewScene.Get())
2964   Объявляет — UStaticMeshComponent* const Component = StaticMeshEditorViewport->GetStaticMeshComponent();
2967   Объявляет — USelection* ComponentSet = NewManager->GetSelectedComponents();
2968   Вызывает ComponentSet->BeginBatchSelectOperation()
2969   Вызывает ComponentSet->DeselectAll()
2970   Вызывает ComponentSet->Select(Component, true)
2971   Вызывает ComponentSet->EndBatchSelectOperation()
2974 Записывает в EditorModeManager значение NewManager
```

<a id="sym-1103532"></a>

## FStaticMeshEditor::CanRemoveUVChannel

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 2977 · function

```
bool FStaticMeshEditor::CanRemoveUVChannel()
```

AST · строки 2977–2983

```
2981 Возвращает GetStaticMeshViewport()->GetViewportClient().IsDrawUVOverlayChecked() && StaticMesh->GetNumUVChannels(GetCurrentLODIndex()) > 1
```

<a id="sym-1103533"></a>

## FStaticMeshEditor::ToggleShowNormals

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 2985 · function

```
void FStaticMeshEditor::ToggleShowNormals()
```

AST · строки 2985–3002

```
2987 Записывает в bDrawNormals значение !bDrawNormals
2988 Объявляет — TFunction<void(FName, TSharedPtr<IEditorViewportLayoutEntity>)> ToggleShowNormalsFunc = [this](FName Name, TSharedPtr<IEditorViewportLayoutEntity> Entity) { TSharedRef<SStaticMeshEditorViewport> StaticMeshEditorViewport = StaticCastSharedRef<SStaticMeshEditorViewport>(Entity->AsWidget()); FStaticMeshEditorViewportClient& StaticMeshEditorViewportClient = StaticMeshEditorViewport->GetViewportClient(); StaticMeshEditorViewportClient.SetShowNormals(bDrawNormals); };
2996 Вызывает ViewportTabContent->PerformActionOnViewports(ToggleShowNormalsFunc)
2998 Если (FEngineAnalytics::IsAvailable())
3000   Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.StaticMesh.Toolbar"), TEXT("bDrawNormals"), bDrawNormals ? TEXT("True") : TEXT("False"))
```

<a id="sym-1103534"></a>

## FStaticMeshEditor::ToggleShowNormals::__anoncd1f91dd0f02

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 2990 · function

```
FStaticMeshEditor::ToggleShowNormals::__anoncd1f91dd0f02(FName Name, TSharedPtr<IEditorViewportLayoutEntity> Entity)
```

Лямбда AST · строки 2990–2994

```
2989 Захват лямбды — [this]
2991 Объявляет — TSharedRef<SStaticMeshEditorViewport> StaticMeshEditorViewport = StaticCastSharedRef<SStaticMeshEditorViewport>(Entity->AsWidget());
2992 Объявляет — FStaticMeshEditorViewportClient& StaticMeshEditorViewportClient = StaticMeshEditorViewport->GetViewportClient();
2993 Вызывает StaticMeshEditorViewportClient.SetShowNormals(bDrawNormals)
```

<a id="sym-1103535"></a>

## FStaticMeshEditor::IsShowNormalsChecked

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 3004 · function

```
bool FStaticMeshEditor::IsShowNormalsChecked() const
```

AST · строки 3004–3007

```
3006 Возвращает bDrawNormals
```

<a id="sym-1103536"></a>

## FStaticMeshEditor::ToggleShowTangents

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 3009 · function

```
void FStaticMeshEditor::ToggleShowTangents()
```

AST · строки 3009–3026

```
3011 Записывает в bDrawTangents значение !bDrawTangents
3012 Объявляет — TFunction<void(FName, TSharedPtr<IEditorViewportLayoutEntity>)> ToggleShowTangentsFunc = [this](FName Name, TSharedPtr<IEditorViewportLayoutEntity> Entity) { TSharedRef<SStaticMeshEditorViewport> StaticMeshEditorViewport = StaticCastSharedRef<SStaticMeshEditorViewport>(Entity->AsWidget()); FStaticMeshEditorViewportClient& StaticMeshEditorViewportClient = StaticMeshEditorViewport->GetViewportClient(); StaticMeshEditorViewportClient.SetShowTangents(bDrawTangents); };
3020 Вызывает ViewportTabContent->PerformActionOnViewports(ToggleShowTangentsFunc)
3022 Если (FEngineAnalytics::IsAvailable())
3024   Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.StaticMesh.Toolbar"), TEXT("bDrawTangents"), bDrawTangents ? TEXT("True") : TEXT("False"))
```

<a id="sym-1103537"></a>

## FStaticMeshEditor::ToggleShowTangents::__anoncd1f91dd1002

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 3014 · function

```
FStaticMeshEditor::ToggleShowTangents::__anoncd1f91dd1002(FName Name, TSharedPtr<IEditorViewportLayoutEntity> Entity)
```

Лямбда AST · строки 3014–3018

```
3013 Захват лямбды — [this]
3015 Объявляет — TSharedRef<SStaticMeshEditorViewport> StaticMeshEditorViewport = StaticCastSharedRef<SStaticMeshEditorViewport>(Entity->AsWidget());
3016 Объявляет — FStaticMeshEditorViewportClient& StaticMeshEditorViewportClient = StaticMeshEditorViewport->GetViewportClient();
3017 Вызывает StaticMeshEditorViewportClient.SetShowTangents(bDrawTangents)
```

<a id="sym-1103538"></a>

## FStaticMeshEditor::IsShowTangentsChecked

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 3028 · function

```
bool FStaticMeshEditor::IsShowTangentsChecked() const
```

AST · строки 3028–3031

```
3030 Возвращает bDrawTangents
```

<a id="sym-1103539"></a>

## FStaticMeshEditor::ToggleShowBinormals

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 3033 · function

```
void FStaticMeshEditor::ToggleShowBinormals()
```

AST · строки 3033–3050

```
3035 Записывает в bDrawBinormals значение !bDrawBinormals
3036 Объявляет — TFunction<void(FName, TSharedPtr<IEditorViewportLayoutEntity>)> ToggleShowBinormalsFunc = [this](FName Name, TSharedPtr<IEditorViewportLayoutEntity> Entity) { TSharedRef<SStaticMeshEditorViewport> StaticMeshEditorViewport = StaticCastSharedRef<SStaticMeshEditorViewport>(Entity->AsWidget()); FStaticMeshEditorViewportClient& StaticMeshEditorViewportClient = StaticMeshEditorViewport->GetViewportClient(); StaticMeshEditorViewportClient.SetShowBinormals(bDrawBinormals); };
3044 Вызывает ViewportTabContent->PerformActionOnViewports(ToggleShowBinormalsFunc)
3046 Если (FEngineAnalytics::IsAvailable())
3048   Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.StaticMesh.Toolbar"), TEXT("bDrawBinormals"), bDrawBinormals? TEXT("True") : TEXT("False"))
```

<a id="sym-1103540"></a>

## FStaticMeshEditor::ToggleShowBinormals::__anoncd1f91dd1102

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 3038 · function

```
FStaticMeshEditor::ToggleShowBinormals::__anoncd1f91dd1102(FName Name, TSharedPtr<IEditorViewportLayoutEntity> Entity)
```

Лямбда AST · строки 3038–3042

```
3037 Захват лямбды — [this]
3039 Объявляет — TSharedRef<SStaticMeshEditorViewport> StaticMeshEditorViewport = StaticCastSharedRef<SStaticMeshEditorViewport>(Entity->AsWidget());
3040 Объявляет — FStaticMeshEditorViewportClient& StaticMeshEditorViewportClient = StaticMeshEditorViewport->GetViewportClient();
3041 Вызывает StaticMeshEditorViewportClient.SetShowBinormals(bDrawBinormals)
```

<a id="sym-1103541"></a>

## FStaticMeshEditor::IsShowBinormalsChecked

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 3052 · function

```
bool FStaticMeshEditor::IsShowBinormalsChecked() const
```

AST · строки 3052–3055

```
3054 Возвращает bDrawBinormals
```

<a id="sym-1103542"></a>

## FStaticMeshEditor::ToggleShowPivots

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 3057 · function

```
void FStaticMeshEditor::ToggleShowPivots()
```

AST · строки 3057–3074

```
3059 Записывает в bDrawPivots значение !bDrawPivots
3060 Объявляет — TFunction<void(FName, TSharedPtr<IEditorViewportLayoutEntity>)> ToggleShowPivotsFunc = [this](FName Name, TSharedPtr<IEditorViewportLayoutEntity> Entity) { TSharedRef<SStaticMeshEditorViewport> StaticMeshEditorViewport = StaticCastSharedRef<SStaticMeshEditorViewport>(Entity->AsWidget()); FStaticMeshEditorViewportClient& StaticMeshEditorViewportClient = StaticMeshEditorViewport->GetViewportClient(); StaticMeshEditorViewportClient.SetShowPivots(bDrawPivots); };
3068 Вызывает ViewportTabContent->PerformActionOnViewports(ToggleShowPivotsFunc)
3070 Если (FEngineAnalytics::IsAvailable())
3072   Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.StaticMesh.Toolbar"), TEXT("bDrawPivots"), bDrawPivots ? TEXT("True") : TEXT("False"))
```

<a id="sym-1103543"></a>

## FStaticMeshEditor::ToggleShowPivots::__anoncd1f91dd1202

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 3062 · function

```
FStaticMeshEditor::ToggleShowPivots::__anoncd1f91dd1202(FName Name, TSharedPtr<IEditorViewportLayoutEntity> Entity)
```

Лямбда AST · строки 3062–3066

```
3061 Захват лямбды — [this]
3063 Объявляет — TSharedRef<SStaticMeshEditorViewport> StaticMeshEditorViewport = StaticCastSharedRef<SStaticMeshEditorViewport>(Entity->AsWidget());
3064 Объявляет — FStaticMeshEditorViewportClient& StaticMeshEditorViewportClient = StaticMeshEditorViewport->GetViewportClient();
3065 Вызывает StaticMeshEditorViewportClient.SetShowPivots(bDrawPivots)
```

<a id="sym-1103544"></a>

## FStaticMeshEditor::IsShowPivotsChecked

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 3076 · function

```
bool FStaticMeshEditor::IsShowPivotsChecked() const
```

AST · строки 3076–3079

```
3078 Возвращает bDrawPivots
```

<a id="sym-1103545"></a>

## FStaticMeshEditor::ToggleShowVertices

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 3081 · function

```
void FStaticMeshEditor::ToggleShowVertices()
```

AST · строки 3081–3098

```
3083 Записывает в bDrawVertices значение !bDrawVertices
3084 Объявляет — TFunction<void(FName, TSharedPtr<IEditorViewportLayoutEntity>)> ToggleShowVerticesFunc = [this](FName Name, TSharedPtr<IEditorViewportLayoutEntity> Entity) { TSharedRef<SStaticMeshEditorViewport> StaticMeshEditorViewport = StaticCastSharedRef<SStaticMeshEditorViewport>(Entity->AsWidget()); FStaticMeshEditorViewportClient& StaticMeshEditorViewportClient = StaticMeshEditorViewport->GetViewportClient(); StaticMeshEditorViewportClient.SetShowVertices(bDrawVertices); };
3092 Вызывает ViewportTabContent->PerformActionOnViewports(ToggleShowVerticesFunc)
3094 Если (FEngineAnalytics::IsAvailable())
3096   Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.StaticMesh.Toolbar"), TEXT("bDrawVertices"), bDrawVertices ? TEXT("True") : TEXT("False"))
```

<a id="sym-1103546"></a>

## FStaticMeshEditor::ToggleShowVertices::__anoncd1f91dd1302

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 3086 · function

```
FStaticMeshEditor::ToggleShowVertices::__anoncd1f91dd1302(FName Name, TSharedPtr<IEditorViewportLayoutEntity> Entity)
```

Лямбда AST · строки 3086–3090

```
3085 Захват лямбды — [this]
3087 Объявляет — TSharedRef<SStaticMeshEditorViewport> StaticMeshEditorViewport = StaticCastSharedRef<SStaticMeshEditorViewport>(Entity->AsWidget());
3088 Объявляет — FStaticMeshEditorViewportClient& StaticMeshEditorViewportClient = StaticMeshEditorViewport->GetViewportClient();
3089 Вызывает StaticMeshEditorViewportClient.SetShowVertices(bDrawVertices)
```

<a id="sym-1103547"></a>

## FStaticMeshEditor::IsShowVerticesChecked

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 3100 · function

```
bool FStaticMeshEditor::IsShowVerticesChecked() const
```

AST · строки 3100–3103

```
3102 Возвращает bDrawVertices
```

<a id="sym-1103548"></a>

## FStaticMeshEditor::ToggleShowGrids

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 3105 · function

```
void FStaticMeshEditor::ToggleShowGrids()
```

AST · строки 3105–3122

```
3107 Записывает в bDrawGrids значение !IsShowGridsChecked()
3108 Объявляет — TFunction<void(FName, TSharedPtr<IEditorViewportLayoutEntity>)> ToggleShowGridFunc = [this](FName Name, TSharedPtr<IEditorViewportLayoutEntity> Entity) { TSharedRef<SStaticMeshEditorViewport> StaticMeshEditorViewport = StaticCastSharedRef<SStaticMeshEditorViewport>(Entity->AsWidget()); FStaticMeshEditorViewportClient& StaticMeshEditorViewportClient = StaticMeshEditorViewport->GetViewportClient(); StaticMeshEditorViewportClient.SetShowGrids(bDrawGrids); };
3116 Вызывает ViewportTabContent->PerformActionOnViewports(ToggleShowGridFunc)
3118 Если (FEngineAnalytics::IsAvailable())
3120   Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.StaticMesh.Toolbar"), TEXT("bDrawGrids"), bDrawGrids ? TEXT("True") : TEXT("False"))
```

<a id="sym-1103549"></a>

## FStaticMeshEditor::ToggleShowGrids::__anoncd1f91dd1402

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 3110 · function

```
FStaticMeshEditor::ToggleShowGrids::__anoncd1f91dd1402(FName Name, TSharedPtr<IEditorViewportLayoutEntity> Entity)
```

Лямбда AST · строки 3110–3114

```
3109 Захват лямбды — [this]
3111 Объявляет — TSharedRef<SStaticMeshEditorViewport> StaticMeshEditorViewport = StaticCastSharedRef<SStaticMeshEditorViewport>(Entity->AsWidget());
3112 Объявляет — FStaticMeshEditorViewportClient& StaticMeshEditorViewportClient = StaticMeshEditorViewport->GetViewportClient();
3113 Вызывает StaticMeshEditorViewportClient.SetShowGrids(bDrawGrids)
```

<a id="sym-1103550"></a>

## FStaticMeshEditor::IsShowGridsChecked

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 3124 · function

```
bool FStaticMeshEditor::IsShowGridsChecked() const
```

AST · строки 3124–3138

```
3126 Объявляет — bool LocalDrawGrids = false;
3127 Объявляет — TFunction<void(FName, TSharedPtr<IEditorViewportLayoutEntity>)> CheckShowGridFunc = [this, &LocalDrawGrids](FName Name, TSharedPtr<IEditorViewportLayoutEntity> Entity) { TSharedRef<SStaticMeshEditorViewport> StaticMeshEditorViewport = StaticCastSharedRef<SStaticMeshEditorViewport>(Entity->AsWidget()); FStaticMeshEditorViewportClient& StaticMeshEditorViewportClient = StaticMeshEditorViewport->GetViewportClient(); LocalDrawGrids |= StaticMeshEditorViewportClient.IsSetShowGridChecked(); };
3135 Вызывает ViewportTabContent->PerformActionOnViewports(CheckShowGridFunc)
3137 Возвращает LocalDrawGrids
```

<a id="sym-1103551"></a>

## FStaticMeshEditor::IsShowGridsChecked::__anoncd1f91dd1502

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 3129 · function

```
FStaticMeshEditor::IsShowGridsChecked::__anoncd1f91dd1502(FName Name, TSharedPtr<IEditorViewportLayoutEntity> Entity)
```

Лямбда AST · строки 3129–3133

```
3128 Захват лямбды — [this, &LocalDrawGrids]
3130 Объявляет — TSharedRef<SStaticMeshEditorViewport> StaticMeshEditorViewport = StaticCastSharedRef<SStaticMeshEditorViewport>(Entity->AsWidget());
3131 Объявляет — FStaticMeshEditorViewportClient& StaticMeshEditorViewportClient = StaticMeshEditorViewport->GetViewportClient();
3132 Обновляет LocalDrawGrids операцией |= с StaticMeshEditorViewportClient.IsSetShowGridChecked()
```

<a id="sym-1103552"></a>

## FStaticMeshEditor::ToggleShowBounds

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 3141 · function

```
void FStaticMeshEditor::ToggleShowBounds()
```

AST · строки 3141–3158

```
3143 Записывает в bDrawBounds значение !bDrawBounds
3144 Объявляет — TFunction<void(FName, TSharedPtr<IEditorViewportLayoutEntity>)> ToggleShowBoundsFunc = [this](FName Name, TSharedPtr<IEditorViewportLayoutEntity> Entity) { TSharedRef<SStaticMeshEditorViewport> StaticMeshEditorViewport = StaticCastSharedRef<SStaticMeshEditorViewport>(Entity->AsWidget()); FStaticMeshEditorViewportClient& StaticMeshEditorViewportClient = StaticMeshEditorViewport->GetViewportClient(); StaticMeshEditorViewportClient.SetShowBounds(bDrawBounds); };
3152 Вызывает ViewportTabContent->PerformActionOnViewports(ToggleShowBoundsFunc)
3154 Если (FEngineAnalytics::IsAvailable())
3156   Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.StaticMesh.Toolbar"), TEXT("bDrawBounds"), bDrawBounds ? TEXT("True") : TEXT("False"))
```

<a id="sym-1103553"></a>

## FStaticMeshEditor::ToggleShowBounds::__anoncd1f91dd1602

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 3146 · function

```
FStaticMeshEditor::ToggleShowBounds::__anoncd1f91dd1602(FName Name, TSharedPtr<IEditorViewportLayoutEntity> Entity)
```

Лямбда AST · строки 3146–3150

```
3145 Захват лямбды — [this]
3147 Объявляет — TSharedRef<SStaticMeshEditorViewport> StaticMeshEditorViewport = StaticCastSharedRef<SStaticMeshEditorViewport>(Entity->AsWidget());
3148 Объявляет — FStaticMeshEditorViewportClient& StaticMeshEditorViewportClient = StaticMeshEditorViewport->GetViewportClient();
3149 Вызывает StaticMeshEditorViewportClient.SetShowBounds(bDrawBounds)
```

<a id="sym-1103554"></a>

## FStaticMeshEditor::IsShowBoundsChecked

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 3160 · function

```
bool FStaticMeshEditor::IsShowBoundsChecked() const
```

AST · строки 3160–3163

```
3162 Возвращает bDrawBounds
```

<a id="sym-1103555"></a>

## FStaticMeshEditor::ToggleShowSimpleCollisions

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 3166 · function

```
void FStaticMeshEditor::ToggleShowSimpleCollisions()
```

AST · строки 3166–3183

```
3168 Записывает в bDrawSimpleCollisions значение !bDrawSimpleCollisions
3169 Объявляет — TFunction<void(FName, TSharedPtr<IEditorViewportLayoutEntity>)> ToggleShowSimpleCollisionsFunc = [this](FName Name, TSharedPtr<IEditorViewportLayoutEntity> Entity) { TSharedRef<SStaticMeshEditorViewport> StaticMeshEditorViewport = StaticCastSharedRef<SStaticMeshEditorViewport>(Entity->AsWidget()); FStaticMeshEditorViewportClient& StaticMeshEditorViewportClient = StaticMeshEditorViewport->GetViewportClient(); StaticMeshEditorViewportClient.SetShowSimpleCollisions(bDrawSimpleCollisions); };
3177 Вызывает ViewportTabContent->PerformActionOnViewports(ToggleShowSimpleCollisionsFunc)
3179 Если (FEngineAnalytics::IsAvailable())
3181   Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.StaticMesh.Toolbar"), TEXT("bDrawSimpleCollisions"), bDrawSimpleCollisions ? TEXT("True") : TEXT("False"))
```

<a id="sym-1103556"></a>

## FStaticMeshEditor::ToggleShowSimpleCollisions::__anoncd1f91dd1702

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 3171 · function

```
FStaticMeshEditor::ToggleShowSimpleCollisions::__anoncd1f91dd1702(FName Name, TSharedPtr<IEditorViewportLayoutEntity> Entity)
```

Лямбда AST · строки 3171–3175

```
3170 Захват лямбды — [this]
3172 Объявляет — TSharedRef<SStaticMeshEditorViewport> StaticMeshEditorViewport = StaticCastSharedRef<SStaticMeshEditorViewport>(Entity->AsWidget());
3173 Объявляет — FStaticMeshEditorViewportClient& StaticMeshEditorViewportClient = StaticMeshEditorViewport->GetViewportClient();
3174 Вызывает StaticMeshEditorViewportClient.SetShowSimpleCollisions(bDrawSimpleCollisions)
```

<a id="sym-1103557"></a>

## FStaticMeshEditor::IsShowSimpleCollisionsChecked

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 3185 · function

```
bool FStaticMeshEditor::IsShowSimpleCollisionsChecked() const
```

AST · строки 3185–3188

```
3187 Возвращает bDrawSimpleCollisions
```

<a id="sym-1103558"></a>

## FStaticMeshEditor::ToggleShowComplexCollisions

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 3191 · function

```
void FStaticMeshEditor::ToggleShowComplexCollisions()
```

AST · строки 3191–3208

```
3193 Записывает в bDrawComplexCollisions значение !bDrawComplexCollisions
3194 Объявляет — TFunction<void(FName, TSharedPtr<IEditorViewportLayoutEntity>)> ToggleShowComplexCollisionsFunc = [this](FName Name, TSharedPtr<IEditorViewportLayoutEntity> Entity) { TSharedRef<SStaticMeshEditorViewport> StaticMeshEditorViewport = StaticCastSharedRef<SStaticMeshEditorViewport>(Entity->AsWidget()); FStaticMeshEditorViewportClient& StaticMeshEditorViewportClient = StaticMeshEditorViewport->GetViewportClient(); StaticMeshEditorViewportClient.SetShowComplexCollisions(bDrawComplexCollisions); };
3202 Вызывает ViewportTabContent->PerformActionOnViewports(ToggleShowComplexCollisionsFunc)
3204 Если (FEngineAnalytics::IsAvailable())
3206   Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.StaticMesh.Toolbar"), TEXT("bDrawComplexCollisions"), bDrawComplexCollisions ? TEXT("True") : TEXT("False"))
```

<a id="sym-1103559"></a>

## FStaticMeshEditor::ToggleShowComplexCollisions::__anoncd1f91dd1802

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 3196 · function

```
FStaticMeshEditor::ToggleShowComplexCollisions::__anoncd1f91dd1802(FName Name, TSharedPtr<IEditorViewportLayoutEntity> Entity)
```

Лямбда AST · строки 3196–3200

```
3195 Захват лямбды — [this]
3197 Объявляет — TSharedRef<SStaticMeshEditorViewport> StaticMeshEditorViewport = StaticCastSharedRef<SStaticMeshEditorViewport>(Entity->AsWidget());
3198 Объявляет — FStaticMeshEditorViewportClient& StaticMeshEditorViewportClient = StaticMeshEditorViewport->GetViewportClient();
3199 Вызывает StaticMeshEditorViewportClient.SetShowComplexCollisions(bDrawComplexCollisions)
```

<a id="sym-1103560"></a>

## FStaticMeshEditor::IsShowComplexCollisionsChecked

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 3210 · function

```
bool FStaticMeshEditor::IsShowComplexCollisionsChecked() const
```

AST · строки 3210–3213

```
3212 Возвращает bDrawComplexCollisions
```

<a id="sym-1103561"></a>

## FStaticMeshEditor::ToggleShowSockets

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 3215 · function

```
void FStaticMeshEditor::ToggleShowSockets()
```

AST · строки 3215–3232

```
3217 Записывает в bDrawSockets значение !bDrawSockets
3218 Объявляет — TFunction<void(FName, TSharedPtr<IEditorViewportLayoutEntity>)> ToggleShowSocketsFunc = [this](FName Name, TSharedPtr<IEditorViewportLayoutEntity> Entity) { TSharedRef<SStaticMeshEditorViewport> StaticMeshEditorViewport = StaticCastSharedRef<SStaticMeshEditorViewport>(Entity->AsWidget()); FStaticMeshEditorViewportClient& StaticMeshEditorViewportClient = StaticMeshEditorViewport->GetViewportClient(); StaticMeshEditorViewportClient.SetShowPivots(bDrawSockets); };
3226 Вызывает ViewportTabContent->PerformActionOnViewports(ToggleShowSocketsFunc)
3228 Если (FEngineAnalytics::IsAvailable())
3230   Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.StaticMesh.Toolbar"), TEXT("bDrawSockets"), bDrawSockets ? TEXT("True") : TEXT("False"))
```

<a id="sym-1103562"></a>

## FStaticMeshEditor::ToggleShowSockets::__anoncd1f91dd1902

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 3220 · function

```
FStaticMeshEditor::ToggleShowSockets::__anoncd1f91dd1902(FName Name, TSharedPtr<IEditorViewportLayoutEntity> Entity)
```

Лямбда AST · строки 3220–3224

```
3219 Захват лямбды — [this]
3221 Объявляет — TSharedRef<SStaticMeshEditorViewport> StaticMeshEditorViewport = StaticCastSharedRef<SStaticMeshEditorViewport>(Entity->AsWidget());
3222 Объявляет — FStaticMeshEditorViewportClient& StaticMeshEditorViewportClient = StaticMeshEditorViewport->GetViewportClient();
3223 Вызывает StaticMeshEditorViewportClient.SetShowPivots(bDrawSockets)
```

<a id="sym-1103563"></a>

## FStaticMeshEditor::IsShowSocketsChecked

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 3234 · function

```
bool FStaticMeshEditor::IsShowSocketsChecked() const
```

AST · строки 3234–3237

```
3236 Возвращает bDrawSockets
```

<a id="sym-1103564"></a>

## FStaticMeshEditor::ToggleShowWireframes

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 3239 · function

```
void FStaticMeshEditor::ToggleShowWireframes()
```

AST · строки 3239–3258

```
3241 Записывает в bDrawWireframes значение !bDrawWireframes
3242 Объявляет — TFunction<void(FName, TSharedPtr<IEditorViewportLayoutEntity>)> ToggleShowWireframesFunc = [this](FName Name, TSharedPtr<IEditorViewportLayoutEntity> Entity) { TSharedRef<SStaticMeshEditorViewport> StaticMeshEditorViewport = StaticCastSharedRef<SStaticMeshEditorViewport>(Entity->AsWidget()); if (StaticMeshEditorViewport->IsInViewModeWireframeChecked() != bDrawWireframes) { StaticMeshEditorViewport->SetViewModeWireframe(); } };
3252 Вызывает ViewportTabContent->PerformActionOnViewports(ToggleShowWireframesFunc)
3254 Если (FEngineAnalytics::IsAvailable())
3256   Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.StaticMesh.Toolbar"), TEXT("bDrawWireframes"), bDrawWireframes ? TEXT("True") : TEXT("False"))
```

<a id="sym-1103565"></a>

## FStaticMeshEditor::ToggleShowWireframes::__anoncd1f91dd1a02

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 3244 · function

```
FStaticMeshEditor::ToggleShowWireframes::__anoncd1f91dd1a02(FName Name, TSharedPtr<IEditorViewportLayoutEntity> Entity)
```

Лямбда AST · строки 3244–3250

```
3243 Захват лямбды — [this]
3245 Объявляет — TSharedRef<SStaticMeshEditorViewport> StaticMeshEditorViewport = StaticCastSharedRef<SStaticMeshEditorViewport>(Entity->AsWidget());
3246 Если (StaticMeshEditorViewport->IsInViewModeWireframeChecked() != bDrawWireframes)
3248   Вызывает StaticMeshEditorViewport->SetViewModeWireframe()
```

<a id="sym-1103566"></a>

## FStaticMeshEditor::IsShowWireframesChecked

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 3260 · function

```
bool FStaticMeshEditor::IsShowWireframesChecked() const
```

AST · строки 3260–3263

```
3262 Возвращает bDrawWireframes
```

<a id="sym-1103567"></a>

## FStaticMeshEditor::ToggleShowVertexColors

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 3265 · function

```
void FStaticMeshEditor::ToggleShowVertexColors()
```

AST · строки 3265–3294

```
3267 Записывает в bDrawVertexColors значение !bDrawVertexColors
3269 Объявляет — TFunction<void(FName, TSharedPtr<IEditorViewportLayoutEntity>)> ToggleShowVertexColorsFunc = [this](FName Name, TSharedPtr<IEditorViewportLayoutEntity> Entity) { TSharedRef<SStaticMeshEditorViewport> StaticMeshEditorViewport = StaticCastSharedRef<SStaticMeshEditorViewport>(Entity->AsWidget()); if (StaticMeshEditorViewport->IsInViewModeVertexColorChecked() != bDrawVertexColors) { FStaticMeshEditorViewportClient& EditorViewportClient = StaticMeshEditorViewport->GetViewportClient(); EditorViewportClient.EngineShowFlags.SetVertexColors(bDrawVertexColors); EditorViewportClient.EngineShowFlags.SetLighting(!bDrawVertexColors); EditorViewportClient.EngineShowFlags.SetIndirectLightingCache(!bDrawVertexColors); EditorViewportClient.EngineShowFlags.SetPostProcessing(!bDrawVertexColors); EditorViewportClient.SetFloorAndEnvironmentVisibility(!bDrawVertexColors); GetStaticMeshComponent()->bDisplayVertexColors = bDrawVertexColors; GetStaticMeshComponent()->MarkRenderStateDirty(); StaticMeshEditorViewport->Invalidate(); } };
3288 Вызывает ViewportTabContent->PerformActionOnViewports(ToggleShowVertexColorsFunc)
3290 Если (FEngineAnalytics::IsAvailable())
3292   Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.StaticMesh.Toolbar"), TEXT("bDrawVertexColors"), bDrawVertexColors ? TEXT("True") : TEXT("False"))
```

<a id="sym-1103568"></a>

## FStaticMeshEditor::ToggleShowVertexColors::__anoncd1f91dd1b02

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 3271 · function

```
FStaticMeshEditor::ToggleShowVertexColors::__anoncd1f91dd1b02(FName Name, TSharedPtr<IEditorViewportLayoutEntity> Entity)
```

Лямбда AST · строки 3271–3286

```
3270 Захват лямбды — [this]
3272 Объявляет — TSharedRef<SStaticMeshEditorViewport> StaticMeshEditorViewport = StaticCastSharedRef<SStaticMeshEditorViewport>(Entity->AsWidget());
3273 Если (StaticMeshEditorViewport->IsInViewModeVertexColorChecked() != bDrawVertexColors)
3275   Объявляет — FStaticMeshEditorViewportClient& EditorViewportClient = StaticMeshEditorViewport->GetViewportClient();
3277   Вызывает EditorViewportClient.EngineShowFlags.SetVertexColors(bDrawVertexColors)
3278   Вызывает EditorViewportClient.EngineShowFlags.SetLighting(!bDrawVertexColors)
3279   Вызывает EditorViewportClient.EngineShowFlags.SetIndirectLightingCache(!bDrawVertexColors)
3280   Вызывает EditorViewportClient.EngineShowFlags.SetPostProcessing(!bDrawVertexColors)
3281   Вызывает EditorViewportClient.SetFloorAndEnvironmentVisibility(!bDrawVertexColors)
3282   Записывает в GetStaticMeshComponent()->bDisplayVertexColors значение bDrawVertexColors
3283   Вызывает GetStaticMeshComponent()->MarkRenderStateDirty()
3284   Вызывает StaticMeshEditorViewport->Invalidate()
```

<a id="sym-1103569"></a>

## FStaticMeshEditor::IsShowVertexColorsChecked

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 3296 · function

```
bool FStaticMeshEditor::IsShowVertexColorsChecked() const
```

AST · строки 3296–3299

```
3298 Возвращает bDrawVertexColors
```

<a id="sym-1103570"></a>

## FStaticMeshEditor::ResetCamera

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 3301 · function

```
void FStaticMeshEditor::ResetCamera()
```

AST · строки 3301–3317

```
3303 Объявляет — TFunction<void(FName, TSharedPtr<IEditorViewportLayoutEntity>)> ResetCameraFunc = [this](FName Name, TSharedPtr<IEditorViewportLayoutEntity> Entity) { TSharedRef<SStaticMeshEditorViewport> StaticMeshEditorViewport = StaticCastSharedRef<SStaticMeshEditorViewport>(Entity->AsWidget()); StaticMeshEditorViewport->GetViewportClient().FocusViewportOnBox(StaticMeshEditorViewport->GetStaticMeshComponent()->Bounds.GetBox()); StaticMeshEditorViewport->Invalidate(); };
3311 Вызывает ViewportTabContent->PerformActionOnViewports(ResetCameraFunc)
```

<a id="sym-1103571"></a>

## FStaticMeshEditor::ResetCamera::__anoncd1f91dd1c02

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 3305 · function

```
FStaticMeshEditor::ResetCamera::__anoncd1f91dd1c02(FName Name, TSharedPtr<IEditorViewportLayoutEntity> Entity)
```

Лямбда AST · строки 3305–3309

```
3304 Захват лямбды — [this]
3306 Объявляет — TSharedRef<SStaticMeshEditorViewport> StaticMeshEditorViewport = StaticCastSharedRef<SStaticMeshEditorViewport>(Entity->AsWidget());
3307 Вызывает StaticMeshEditorViewport->GetViewportClient().FocusViewportOnBox(StaticMeshEditorViewport->GetStaticMeshComponent()->Bounds.GetBox())
3308 Вызывает StaticMeshEditorViewport->Invalidate()
```

<a id="sym-1103572"></a>

## FStaticMeshEditor::ToggleDrawAdditionalData

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 3319 · function

```
void FStaticMeshEditor::ToggleDrawAdditionalData()
```

AST · строки 3319–3339

```
3321 Записывает в bDrawAdditionalData значение !bDrawAdditionalData
3322 Объявляет — TFunction<void(FName, TSharedPtr<IEditorViewportLayoutEntity>)> ToggleDrawAdditionalDataFunc = [this](FName Name, TSharedPtr<IEditorViewportLayoutEntity> Entity) { TSharedRef<SStaticMeshEditorViewport> StaticMeshEditorViewport = StaticCastSharedRef<SStaticMeshEditorViewport>(Entity->AsWidget()); FStaticMeshEditorViewportClient& StaticMeshEditorViewportClient = StaticMeshEditorViewport->GetViewportClient(); if (StaticMeshEditorViewportClient.IsDrawAdditionalDataChecked() != bDrawAdditionalData) { StaticMeshEditorViewportClient.ToggleDrawAdditionalData(); } };
3333 Вызывает ViewportTabContent->PerformActionOnViewports(ToggleDrawAdditionalDataFunc)
3335 Если (FEngineAnalytics::IsAvailable())
3337   Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.StaticMesh.Toolbar"), TEXT("bDrawAdditionalData"), bDrawAdditionalData ? TEXT("True") : TEXT("False"))
```

<a id="sym-1103573"></a>

## FStaticMeshEditor::ToggleDrawAdditionalData::__anoncd1f91dd1d02

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 3324 · function

```
FStaticMeshEditor::ToggleDrawAdditionalData::__anoncd1f91dd1d02(FName Name, TSharedPtr<IEditorViewportLayoutEntity> Entity)
```

Лямбда AST · строки 3324–3331

```
3323 Захват лямбды — [this]
3325 Объявляет — TSharedRef<SStaticMeshEditorViewport> StaticMeshEditorViewport = StaticCastSharedRef<SStaticMeshEditorViewport>(Entity->AsWidget());
3326 Объявляет — FStaticMeshEditorViewportClient& StaticMeshEditorViewportClient = StaticMeshEditorViewport->GetViewportClient();
3327 Если (StaticMeshEditorViewportClient.IsDrawAdditionalDataChecked() != bDrawAdditionalData)
3329   Вызывает StaticMeshEditorViewportClient.ToggleDrawAdditionalData()
```

<a id="sym-1103574"></a>

## FStaticMeshEditor::IsDrawAdditionalDataChecked

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 3341 · function

```
bool FStaticMeshEditor::IsDrawAdditionalDataChecked() const
```

AST · строки 3341–3344

```
3343 Возвращает bDrawAdditionalData
```

<a id="sym-1103575"></a>

## FStaticMeshEditor::BakeMaterials

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 3346 · function

```
void FStaticMeshEditor::BakeMaterials()
```

AST · строки 3346–3353

```
3348 Если (StaticMesh != nullptr)
3350   Объявляет — const IMeshMergeModule& Module = FModuleManager::Get().LoadModuleChecked<IMeshMergeModule>("MeshMergeUtilities");
3351   Вызывает Module.GetUtilities().BakeMaterialsForMesh(StaticMesh)
```

<a id="sym-1103576"></a>

## FStaticMeshEditor::RemoveCurrentUVChannel

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 3355 · function

```
void FStaticMeshEditor::RemoveCurrentUVChannel()
```

AST · строки 3355–3395

```
3357 Если (!StaticMesh)
3359   Завершает вызов без значения
3362 Объявляет — int32 UVChannelIndex = GetCurrentUVChannel();
3363 Объявляет — int32 LODIndex = GetCurrentLODIndex();
3365 Объявляет — FText RemoveUVChannelText = FText::Format(LOCTEXT("ConfirmRemoveUVChannel", "Please confirm removal of UV Channel {0} from LOD {1} of {2}?"), UVChannelIndex, LODIndex, FText::FromString(StaticMesh->GetName()));
3366 Если (FMessageDialog::Open(EAppMsgType::YesNo, RemoveUVChannelText) == EAppReturnType::Yes)
3368   Объявляет — FMeshBuildSettings& LODBuildSettings = StaticMesh->GetSourceModel(LODIndex).BuildSettings;
3370   Если (LODBuildSettings.bGenerateLightmapUVs)
3372     Объявляет — FText LightmapText;
3373     Если (UVChannelIndex == LODBuildSettings.SrcLightmapIndex)
3375       Записывает в LightmapText значение FText::Format(LOCTEXT("ConfirmDisableSourceLightmap", "UV Channel {0} is currently used as source for lightmap UVs. Please change the \"Source Lightmap Index\" value or disable \"Generate Lightmap UVs\" in the Build Settings."), UVChannelIndex)
3377     Иначе
3377       Если (UVChannelIndex == LODBuildSettings.DstLightmapIndex)
3379         Записывает в LightmapText значение FText::Format(LOCTEXT("ConfirmDisableDestLightmap", "UV Channel {0} is currently used as destination for lightmap UVs. Please change the \"Destination Lightmap Index\" value or disable \"Generate Lightmap UVs\" in the Build Settings."), UVChannelIndex)
3382     Если (!LightmapText.IsEmpty())
3384       Вызывает FMessageDialog::Open(EAppMsgType::Ok, LightmapText)
3385       Завершает вызов без значения
3389   Объявляет — const FScopedTransaction Transaction(LOCTEXT("RemoveUVChannel", "Remove UV Channel"));
3390   Если (StaticMesh->RemoveUVChannel(LODIndex, UVChannelIndex))
3392     Вызывает RefreshTool()
```

<a id="sym-1103577"></a>

## FStaticMeshEditor::OnToolkitHostingStarted

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 3397 · function

```
void FStaticMeshEditor::OnToolkitHostingStarted(const TSharedRef<IToolkit> & Toolkit)
```

Передаёт управление ModeUILayer->OnToolkitHostingStarted с аргументами Toolkit. Сам вызов записан как отдельная инструкция.

AST · строки 3397–3400

```
3399 Вызывает ModeUILayer->OnToolkitHostingStarted(Toolkit)
```

<a id="sym-1103578"></a>

## FStaticMeshEditor::OnToolkitHostingFinished

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.cpp, строка 3403 · function

```
void FStaticMeshEditor::OnToolkitHostingFinished(const TSharedRef<IToolkit> & Toolkit)
```

Передаёт управление ModeUILayer->OnToolkitHostingFinished с аргументами Toolkit. Сам вызов записан как отдельная инструкция.

AST · строки 3403–3406

```
3405 Вызывает ModeUILayer->OnToolkitHostingFinished(Toolkit)
```

<a id="sym-1103579"></a>

## FStaticMeshEditor::FStaticMeshEditor

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 46 · function

```
FStaticMeshEditor::FStaticMeshEditor()
```

AST · строки 46–65

```
47 Инициализирует — : StaticMesh(nullptr) , MinPrimSize(0.5f) , OverlapNudge(10.0f) , CurrentViewedUVChannel(0) , SecondaryToolbarEntry(nullptr) , bDrawNormals(false) , bDrawTangents(false) , bDrawBinormals(false) , bDrawPivots(false) , bDrawVertices(false) , bDrawGrids(false) , bDrawBounds(false) , bDrawSimpleCollisions(false) , bDrawComplexCollisions(false) , bDrawSockets(false) , bDrawWireframes(false) , bDrawVertexColors(false) , bDrawAdditionalData(true)
65 Пустое тело функции.
```

<a id="sym-1103580"></a>

## FStaticMeshEditor::~FStaticMeshEditor

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 67 · prototype

```
FStaticMeshEditor::~FStaticMeshEditor()
```

[Разбор связанной реализации](symbols-1104.md#sym-1103391)

<a id="sym-1103581"></a>

## FStaticMeshEditor::InitEditorForStaticMesh

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 71 · prototype

```
void FStaticMeshEditor::InitEditorForStaticMesh(UStaticMesh * ObjectToEdit)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103392)

Комментарий исходника

```
Initializes the editor to use a static mesh. Should be the first thing called.
```

<a id="sym-1103582"></a>

## FStaticMeshEditor::PostInitAssetEditor

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 73 · prototype

```
void FStaticMeshEditor::PostInitAssetEditor()
```

[Разбор связанной реализации](symbols-1104.md#sym-1103395)

<a id="sym-1103583"></a>

## FStaticMeshEditor::OnBuildViewportInteractions

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 74 · prototype

```
void FStaticMeshEditor::OnBuildViewportInteractions(UViewportInteractionsBehaviorSource * Source)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103396)

<a id="sym-1103584"></a>

## FStaticMeshEditor::RegisterTabSpawners

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 77 · prototype

```
void FStaticMeshEditor::RegisterTabSpawners(const TSharedRef<class FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103389)

<a id="sym-1103585"></a>

## FStaticMeshEditor::UnregisterTabSpawners

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 78 · prototype

```
void FStaticMeshEditor::UnregisterTabSpawners(const TSharedRef<class FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103390)

<a id="sym-1103586"></a>

## FStaticMeshEditor::OnToolkitHostingStarted

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 81 · prototype

```
void FStaticMeshEditor::OnToolkitHostingStarted(const TSharedRef<IToolkit> & Toolkit)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103577)

Комментарий исходника

```
IToolkitHost Interface
```

<a id="sym-1103587"></a>

## FStaticMeshEditor::OnToolkitHostingFinished

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 82 · prototype

```
void FStaticMeshEditor::OnToolkitHostingFinished(const TSharedRef<IToolkit> & Toolkit)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103578)

<a id="sym-1103588"></a>

## FStaticMeshEditor::InitStaticMeshEditor

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 91 · prototype

```
void FStaticMeshEditor::InitStaticMeshEditor(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,UStaticMesh * ObjectToEdit)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103393)

Комментарий исходника

```
Edits the specified static mesh object

@param	Mode					Asset editing mode for this editor (standalone or world-centric)
@param	InitToolkitHost			When Mode is WorldCentric, this is the level editor instance to spawn this editor within
@param	ObjectToEdit			The static mesh to edit
```

<a id="sym-1103589"></a>

## FStaticMeshEditor::MakeStaticMeshDetails

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 94 · prototype

```
TSharedRef<class IDetailCustomization> FStaticMeshEditor::MakeStaticMeshDetails()
```

[Разбор связанной реализации](symbols-1104.md#sym-1103401)

Комментарий исходника

```
Creates details for a static mesh
```

<a id="sym-1103590"></a>

## FStaticMeshEditor::AddReferencedObjects

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 97 · prototype

```
void FStaticMeshEditor::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103406)

Комментарий исходника

```
~ Begin FGCObject Interface
```

<a id="sym-1103591"></a>

## FStaticMeshEditor::GetReferencerName

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 98 · function

```
FString FStaticMeshEditor::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FStaticMeshEditor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–101

```
100 Возвращает TEXT("FStaticMeshEditor")
```

<a id="sym-1103592"></a>

## FStaticMeshEditor::GetToolkitFName

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 105 · prototype

```
FName FStaticMeshEditor::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-1104.md#sym-1103426)

Комментарий исходника

```
IToolkit interface
```

<a id="sym-1103593"></a>

## FStaticMeshEditor::GetBaseToolkitName

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 106 · prototype

```
FText FStaticMeshEditor::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-1104.md#sym-1103427)

<a id="sym-1103594"></a>

## FStaticMeshEditor::GetWorldCentricTabPrefix

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 107 · prototype

```
FString FStaticMeshEditor::GetWorldCentricTabPrefix() const
```

[Разбор связанной реализации](symbols-1104.md#sym-1103428)

<a id="sym-1103595"></a>

## FStaticMeshEditor::GetDocumentationLink

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 110 · function

```
FString FStaticMeshEditor::GetDocumentationLink() const
```

AST · строки 110–113

```
112 Возвращает FString(TEXT("Engine/Content/Types/StaticMeshes/Editor"))
```

<a id="sym-1103596"></a>

## FStaticMeshEditor::GetWorldCentricTabColorScale

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 116 · prototype

```
FLinearColor FStaticMeshEditor::GetWorldCentricTabColorScale() const
```

[Разбор связанной реализации](symbols-1104.md#sym-1103429)

Комментарий исходника

```
@return Returns the color and opacity to use for the color that appears behind the tab text for this toolkit's tab in world-centric mode.
```

<a id="sym-1103597"></a>

## FStaticMeshEditor::GetStaticMesh

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 119 · function

```
UStaticMesh * FStaticMeshEditor::GetStaticMesh()
```

AST · строки 119–119

```
119 Возвращает StaticMesh
```

<a id="sym-1103598"></a>

## FStaticMeshEditor::GetStaticMeshComponent

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 120 · prototype

```
UStaticMeshComponent * FStaticMeshEditor::GetStaticMeshComponent() const
```

[Разбор связанной реализации](symbols-1104.md#sym-1103430)

<a id="sym-1103599"></a>

## FStaticMeshEditor::GetSelectedSocket

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 122 · prototype

```
UStaticMeshSocket * FStaticMeshEditor::GetSelectedSocket() const
```

[Разбор связанной реализации](symbols-1104.md#sym-1103434)

<a id="sym-1103600"></a>

## FStaticMeshEditor::GetSelectedSockets

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 123 · prototype

```
TArray<UStaticMeshSocket * > FStaticMeshEditor::GetSelectedSockets() const
```

[Разбор связанной реализации](symbols-1104.md#sym-1103435)

<a id="sym-1103601"></a>

## FStaticMeshEditor::HasSelectedSockets

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 124 · prototype

```
bool FStaticMeshEditor::HasSelectedSockets() const
```

[Разбор связанной реализации](symbols-1104.md#sym-1103436)

<a id="sym-1103602"></a>

## FStaticMeshEditor::SetSelectedSocket

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 125 · prototype

```
void FStaticMeshEditor::SetSelectedSocket(UStaticMeshSocket * InSelectedSocket)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103431)

<a id="sym-1103603"></a>

## FStaticMeshEditor::AddSelectedSocket

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 126 · prototype

```
void FStaticMeshEditor::AddSelectedSocket(UStaticMeshSocket * InSelectedSocket)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103432)

<a id="sym-1103604"></a>

## FStaticMeshEditor::RemoveSelectedSocket

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 127 · prototype

```
void FStaticMeshEditor::RemoveSelectedSocket(const UStaticMeshSocket * InSelectedSocket)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103433)

<a id="sym-1103605"></a>

## FStaticMeshEditor::DuplicateSelectedSocket

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 128 · prototype

```
void FStaticMeshEditor::DuplicateSelectedSocket()
```

[Разбор связанной реализации](symbols-1104.md#sym-1103437)

<a id="sym-1103606"></a>

## FStaticMeshEditor::DuplicateSelectedSockets

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 129 · prototype

```
void FStaticMeshEditor::DuplicateSelectedSockets()
```

[Разбор связанной реализации](symbols-1104.md#sym-1103438)

<a id="sym-1103607"></a>

## FStaticMeshEditor::RequestRenameSelectedSocket

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 130 · prototype

```
void FStaticMeshEditor::RequestRenameSelectedSocket()
```

[Разбор связанной реализации](symbols-1104.md#sym-1103439)

<a id="sym-1103608"></a>

## FStaticMeshEditor::IsPrimValid

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 132 · prototype

```
bool FStaticMeshEditor::IsPrimValid(const FPrimData & InPrimData) const
```

[Разбор связанной реализации](symbols-1104.md#sym-1103441)

<a id="sym-1103609"></a>

## FStaticMeshEditor::HasSelectedPrims

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 133 · prototype

```
bool FStaticMeshEditor::HasSelectedPrims() const
```

[Разбор связанной реализации](symbols-1104.md#sym-1103442)

<a id="sym-1103610"></a>

## FStaticMeshEditor::GetSelectedPrims

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 134 · prototype

```
const TArray<FPrimData> & FStaticMeshEditor::GetSelectedPrims() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1103611"></a>

## FStaticMeshEditor::AddSelectedPrim

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 135 · prototype

```
void FStaticMeshEditor::AddSelectedPrim(const FPrimData & InPrimData,bool bClearSelection)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103444)

<a id="sym-1103612"></a>

## FStaticMeshEditor::RemoveSelectedPrim

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 136 · prototype

```
void FStaticMeshEditor::RemoveSelectedPrim(const FPrimData & InPrimData)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103445)

<a id="sym-1103613"></a>

## FStaticMeshEditor::RemoveInvalidPrims

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 137 · prototype

```
void FStaticMeshEditor::RemoveInvalidPrims()
```

[Разбор связанной реализации](symbols-1104.md#sym-1103446)

<a id="sym-1103614"></a>

## FStaticMeshEditor::IsSelectedPrim

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 138 · prototype

```
bool FStaticMeshEditor::IsSelectedPrim(const FPrimData & InPrimData) const
```

[Разбор связанной реализации](symbols-1104.md#sym-1103447)

<a id="sym-1103615"></a>

## FStaticMeshEditor::ClearSelectedPrims

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 139 · prototype

```
void FStaticMeshEditor::ClearSelectedPrims()
```

[Разбор связанной реализации](symbols-1104.md#sym-1103448)

<a id="sym-1103616"></a>

## FStaticMeshEditor::DuplicateSelectedPrims

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 140 · prototype

```
void FStaticMeshEditor::DuplicateSelectedPrims(const FVector * InOffset)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103449)

<a id="sym-1103617"></a>

## FStaticMeshEditor::CopySelectedPrims

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 141 · prototype

```
int32 FStaticMeshEditor::CopySelectedPrims() const
```

[Разбор связанной реализации](symbols-1104.md#sym-1103450)

<a id="sym-1103618"></a>

## FStaticMeshEditor::PasteCopiedPrims

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 142 · prototype

```
int32 FStaticMeshEditor::PasteCopiedPrims()
```

[Разбор связанной реализации](symbols-1104.md#sym-1103451)

<a id="sym-1103619"></a>

## FStaticMeshEditor::TranslateSelectedPrims

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 143 · prototype

```
void FStaticMeshEditor::TranslateSelectedPrims(const FVector & InDrag)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103452)

<a id="sym-1103620"></a>

## FStaticMeshEditor::RotateSelectedPrims

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 144 · prototype

```
void FStaticMeshEditor::RotateSelectedPrims(const FRotator & InRot)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103453)

<a id="sym-1103621"></a>

## FStaticMeshEditor::ScaleSelectedPrims

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 145 · prototype

```
void FStaticMeshEditor::ScaleSelectedPrims(const FVector & InScale)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103454)

<a id="sym-1103622"></a>

## FStaticMeshEditor::CalcSelectedPrimsAABB

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 146 · prototype

```
bool FStaticMeshEditor::CalcSelectedPrimsAABB(FBox & OutBox) const
```

[Разбор связанной реализации](symbols-1104.md#sym-1103455)

<a id="sym-1103623"></a>

## FStaticMeshEditor::GetLastSelectedPrimTransform

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 147 · prototype

```
bool FStaticMeshEditor::GetLastSelectedPrimTransform(FTransform & OutTransform) const
```

[Разбор связанной реализации](symbols-1104.md#sym-1103456)

<a id="sym-1103624"></a>

## FStaticMeshEditor::GetPrimTransform

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 148 · prototype

```
FTransform FStaticMeshEditor::GetPrimTransform(const FPrimData & InPrimData) const
```

[Разбор связанной реализации](symbols-1104.md#sym-1103457)

<a id="sym-1103625"></a>

## FStaticMeshEditor::SetPrimTransform

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 149 · prototype

```
void FStaticMeshEditor::SetPrimTransform(const FPrimData & InPrimData,const FTransform & InPrimTransform) const
```

[Разбор связанной реализации](symbols-1104.md#sym-1103458)

<a id="sym-1103626"></a>

## FStaticMeshEditor::OverlapsExistingPrim

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 150 · prototype

```
bool FStaticMeshEditor::OverlapsExistingPrim(const FPrimData & InPrimData) const
```

[Разбор связанной реализации](symbols-1104.md#sym-1103459)

<a id="sym-1103627"></a>

## FStaticMeshEditor::GetNumTriangles

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 152 · prototype

```
int32 FStaticMeshEditor::GetNumTriangles(int32 LODLevel=0) const
```

[Разбор связанной реализации](symbols-1104.md#sym-1103492)

<a id="sym-1103628"></a>

## FStaticMeshEditor::GetNumVertices

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 153 · prototype

```
int32 FStaticMeshEditor::GetNumVertices(int32 LODLevel=0) const
```

[Разбор связанной реализации](symbols-1104.md#sym-1103493)

<a id="sym-1103629"></a>

## FStaticMeshEditor::GetNumUVChannels

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 154 · prototype

```
int32 FStaticMeshEditor::GetNumUVChannels(int32 LODLevel=0) const
```

[Разбор связанной реализации](symbols-1104.md#sym-1103494)

<a id="sym-1103630"></a>

## FStaticMeshEditor::GetCurrentUVChannel

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 156 · prototype

```
int32 FStaticMeshEditor::GetCurrentUVChannel()
```

[Разбор связанной реализации](symbols-1104.md#sym-1103470)

<a id="sym-1103631"></a>

## FStaticMeshEditor::GetCurrentLODLevel

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 157 · prototype

```
int32 FStaticMeshEditor::GetCurrentLODLevel()
```

[Разбор связанной реализации](symbols-1104.md#sym-1103471)

<a id="sym-1103632"></a>

## FStaticMeshEditor::GetCurrentLODIndex

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 158 · prototype

```
int32 FStaticMeshEditor::GetCurrentLODIndex()
```

[Разбор связанной реализации](symbols-1104.md#sym-1103472)

<a id="sym-1103633"></a>

## FStaticMeshEditor::GetCustomData

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 160 · prototype

```
int32 FStaticMeshEditor::GetCustomData(const int32 Key) const
```

[Разбор связанной реализации](symbols-1104.md#sym-1103473)

<a id="sym-1103634"></a>

## FStaticMeshEditor::SetCustomData

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 161 · prototype

```
void FStaticMeshEditor::SetCustomData(const int32 Key,const int32 CustomData)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103474)

<a id="sym-1103635"></a>

## FStaticMeshEditor::RefreshTool

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 163 · prototype

```
void FStaticMeshEditor::RefreshTool()
```

[Разбор связанной реализации](symbols-1104.md#sym-1103460)

<a id="sym-1103636"></a>

## FStaticMeshEditor::RefreshViewport

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 164 · prototype

```
void FStaticMeshEditor::RefreshViewport()
```

[Разбор связанной реализации](symbols-1104.md#sym-1103461)

<a id="sym-1103637"></a>

## FStaticMeshEditor::IsShowSimpleCollisionChecked

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 165 · prototype

```
bool FStaticMeshEditor::IsShowSimpleCollisionChecked() const
```

[Разбор связанной реализации](symbols-1104.md#sym-1103462)

<a id="sym-1103638"></a>

## FStaticMeshEditor::ToggleShowSimpleCollision

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 166 · prototype

```
void FStaticMeshEditor::ToggleShowSimpleCollision()
```

[Разбор связанной реализации](symbols-1104.md#sym-1103463)

<a id="sym-1103639"></a>

## FStaticMeshEditor::DoDecomp

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 167 · prototype

```
void FStaticMeshEditor::DoDecomp(uint32 InHullCount,int32 InMaxHullVerts,uint32 InHullPrecision)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103490)

<a id="sym-1103640"></a>

## FStaticMeshEditor::GetSelectedEdges

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 169 · prototype

```
TSet<int32> & FStaticMeshEditor::GetSelectedEdges()
```

[Разбор связанной реализации](symbols-1104.md#sym-1103491)

<a id="sym-1103641"></a>

## FStaticMeshEditor::GetViewportClient

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 171 · prototype

```
FEditorViewportClient & FStaticMeshEditor::GetViewportClient()
```

[Разбор связанной реализации](symbols-1104.md#sym-1103511)

<a id="sym-1103642"></a>

## FStaticMeshEditor::SetSecondaryToolbarDisplayName

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 173 · prototype

```
void FStaticMeshEditor::SetSecondaryToolbarDisplayName(FText DisplayName)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103400)

<a id="sym-1103643"></a>

## FStaticMeshEditor::ExtendMenu

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 177 · prototype

```
void FStaticMeshEditor::ExtendMenu()
```

[Разбор связанной реализации](symbols-1104.md#sym-1103402)

Комментарий исходника

```
Extends the toolbar menu to include static mesh editor options
```

<a id="sym-1103644"></a>

## FStaticMeshEditor::RegisterOnPostUndo

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 180 · prototype

```
void FStaticMeshEditor::RegisterOnPostUndo(const FOnPostUndo & Delegate)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103515)

Комментарий исходника

```
Registers a delegate to be called after an Undo operation
```

<a id="sym-1103645"></a>

## FStaticMeshEditor::UnregisterOnPostUndo

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 183 · prototype

```
void FStaticMeshEditor::UnregisterOnPostUndo(SWidget * Widget)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103516)

Комментарий исходника

```
Unregisters a delegate to be called after an Undo operation
```

<a id="sym-1103646"></a>

## FStaticMeshEditor::NotifyPostChange

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 186 · prototype

```
void FStaticMeshEditor::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,FProperty * PropertyThatChanged)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103517)

Комментарий исходника

```
From FNotifyHook
```

<a id="sym-1103647"></a>

## FStaticMeshEditor::GetViewMode

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 189 · prototype

```
EViewModeIndex FStaticMeshEditor::GetViewMode() const
```

[Разбор связанной реализации](symbols-1104.md#sym-1103510)

Комментарий исходника

```
Get the active view mode
```

<a id="sym-1103648"></a>

## FStaticMeshEditor::RegisterOnSelectedLODChanged

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 191 · function

```
void FStaticMeshEditor::RegisterOnSelectedLODChanged(const FOnSelectedLODChanged & Delegate,bool UnregisterOnRefresh)
```

AST · строки 191–201

```
193 Если (!UnregisterOnRefresh)
195   Вызывает OnSelectedLODChanged.Add(Delegate)
197 Иначе
199   Вызывает OnSelectedLODChangedResetOnRefresh.Add(Delegate)
```

<a id="sym-1103649"></a>

## FStaticMeshEditor::UnRegisterOnSelectedLODChanged

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 203 · function

```
void FStaticMeshEditor::UnRegisterOnSelectedLODChanged(FDelegateUserObject Thing)
```

AST · строки 203–207

```
205 Вызывает OnSelectedLODChanged.RemoveAll(Thing)
206 Вызывает OnSelectedLODChangedResetOnRefresh.RemoveAll(Thing)
```

<a id="sym-1103650"></a>

## FStaticMeshEditor::BroadcastOnSelectedLODChanged

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 209 · function

```
void FStaticMeshEditor::BroadcastOnSelectedLODChanged()
```

AST · строки 209–215

```
211 Если (OnSelectedLODChanged.IsBound())
213   Вызывает OnSelectedLODChanged.Broadcast()
```

<a id="sym-1103651"></a>

## FStaticMeshEditor::IsTickableInEditor

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 219 · function

```
bool FStaticMeshEditor::IsTickableInEditor() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 219–222

```
221 Возвращает true
```

<a id="sym-1103652"></a>

## FStaticMeshEditor::GetTickableTickType

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 225 · function

```
ETickableTickType FStaticMeshEditor::GetTickableTickType() const
```

AST · строки 225–228

```
227 Возвращает ETickableTickType::Always
```

<a id="sym-1103653"></a>

## FStaticMeshEditor::Tick

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 233 · prototype

```
void FStaticMeshEditor::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103527)

Комментарий исходника

```
Performs the main 'tick' operation on this class.  The 'tick' step checks to see if there is currently
an active asynchronous convex decomopsition task running and, if so, checks to see if it is completed and,
if so, gathers the results and releases the interface
```

<a id="sym-1103654"></a>

## FStaticMeshEditor::GetStatId

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 236 · prototype

```
TStatId FStaticMeshEditor::GetStatId() const
```

[Разбор связанной реализации](symbols-1104.md#sym-1103528)

Комментарий исходника

```
Returns the stat ID for this tickable class
```

<a id="sym-1103655"></a>

## FStaticMeshEditor::AddViewportOverlayWidget

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 239 · prototype

```
void FStaticMeshEditor::AddViewportOverlayWidget(TSharedRef<SWidget> InOverlaidWidget,int32 ZOrder=INDEX_NONE)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103529)

Комментарий исходника

```
Add a widget to the StaticMeshViewport's ViewportOverlay
```

<a id="sym-1103656"></a>

## FStaticMeshEditor::RemoveViewportOverlayWidget

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 242 · prototype

```
void FStaticMeshEditor::RemoveViewportOverlayWidget(TSharedRef<SWidget> InViewportOverlayWidget)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103530)

Комментарий исходника

```
Remove a widget from the StaticMeshViewport's ViewportOverlay
```

<a id="sym-1103657"></a>

## FStaticMeshEditor::CreateEditorModeManager

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 244 · prototype

```
void FStaticMeshEditor::CreateEditorModeManager()
```

[Разбор связанной реализации](symbols-1104.md#sym-1103531)

<a id="sym-1103658"></a>

## FStaticMeshEditor::SpawnTab_Viewport

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 255 · prototype

```
TSharedRef<SDockTab> FStaticMeshEditor::SpawnTab_Viewport(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103407)

<a id="sym-1103659"></a>

## FStaticMeshEditor::SpawnTab_Properties

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 256 · prototype

```
TSharedRef<SDockTab> FStaticMeshEditor::SpawnTab_Properties(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103409)

<a id="sym-1103660"></a>

## FStaticMeshEditor::SpawnTab_SocketManager

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 257 · prototype

```
TSharedRef<SDockTab> FStaticMeshEditor::SpawnTab_SocketManager(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103410)

<a id="sym-1103661"></a>

## FStaticMeshEditor::SpawnTab_Collision

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 258 · prototype

```
TSharedRef<SDockTab> FStaticMeshEditor::SpawnTab_Collision(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103411)

<a id="sym-1103662"></a>

## FStaticMeshEditor::SpawnTab_PreviewSceneSettings

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 259 · prototype

```
TSharedRef<SDockTab> FStaticMeshEditor::SpawnTab_PreviewSceneSettings(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103412)

<a id="sym-1103663"></a>

## FStaticMeshEditor::SpawnTab_SecondaryToolbar

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 260 · prototype

```
TSharedRef<SDockTab> FStaticMeshEditor::SpawnTab_SecondaryToolbar(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103413)

<a id="sym-1103664"></a>

## FStaticMeshEditor::ToggleShowNormals

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 264 · prototype

```
void FStaticMeshEditor::ToggleShowNormals()
```

[Разбор связанной реализации](symbols-1104.md#sym-1103533)

Комментарий исходника

```
Callback for toggling the normals show flag.
```

<a id="sym-1103665"></a>

## FStaticMeshEditor::IsShowNormalsChecked

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 267 · prototype

```
bool FStaticMeshEditor::IsShowNormalsChecked() const
```

[Разбор связанной реализации](symbols-1104.md#sym-1103535)

Комментарий исходника

```
Callback for checking the normals show flag.
```

<a id="sym-1103666"></a>

## FStaticMeshEditor::ToggleShowTangents

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 270 · prototype

```
void FStaticMeshEditor::ToggleShowTangents()
```

[Разбор связанной реализации](symbols-1104.md#sym-1103536)

Комментарий исходника

```
Callback for toggling the tangents show flag.
```

<a id="sym-1103667"></a>

## FStaticMeshEditor::IsShowTangentsChecked

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 273 · prototype

```
bool FStaticMeshEditor::IsShowTangentsChecked() const
```

[Разбор связанной реализации](symbols-1104.md#sym-1103538)

Комментарий исходника

```
Callback for checking the tangents show flag.
```

<a id="sym-1103668"></a>

## FStaticMeshEditor::ToggleShowBinormals

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 276 · prototype

```
void FStaticMeshEditor::ToggleShowBinormals()
```

[Разбор связанной реализации](symbols-1104.md#sym-1103539)

Комментарий исходника

```
Callback for toggling the binormals show flag.
```

<a id="sym-1103669"></a>

## FStaticMeshEditor::IsShowBinormalsChecked

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 279 · prototype

```
bool FStaticMeshEditor::IsShowBinormalsChecked() const
```

[Разбор связанной реализации](symbols-1104.md#sym-1103541)

Комментарий исходника

```
Callback for checking the binormals show flag.
```

<a id="sym-1103670"></a>

## FStaticMeshEditor::ToggleShowPivots

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 282 · prototype

```
void FStaticMeshEditor::ToggleShowPivots()
```

[Разбор связанной реализации](symbols-1104.md#sym-1103542)

Комментарий исходника

```
Callback for toggling the pivots show flag.
```

<a id="sym-1103671"></a>

## FStaticMeshEditor::IsShowPivotsChecked

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 285 · prototype

```
bool FStaticMeshEditor::IsShowPivotsChecked() const
```

[Разбор связанной реализации](symbols-1104.md#sym-1103544)

Комментарий исходника

```
Callback for checking the pivots show flag.
```

<a id="sym-1103672"></a>

## FStaticMeshEditor::ToggleShowVertices

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 288 · prototype

```
void FStaticMeshEditor::ToggleShowVertices()
```

[Разбор связанной реализации](symbols-1104.md#sym-1103545)

Комментарий исходника

```
Callback for toggling the vertices show flag.
```

<a id="sym-1103673"></a>

## FStaticMeshEditor::IsShowVerticesChecked

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 291 · prototype

```
bool FStaticMeshEditor::IsShowVerticesChecked() const
```

[Разбор связанной реализации](symbols-1104.md#sym-1103547)

Комментарий исходника

```
Callback for checking the vertices show flag.
```

<a id="sym-1103674"></a>

## FStaticMeshEditor::ToggleShowGrids

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 294 · prototype

```
void FStaticMeshEditor::ToggleShowGrids()
```

[Разбор связанной реализации](symbols-1104.md#sym-1103548)

Комментарий исходника

```
Callback for toggling the grid show flag.
```

<a id="sym-1103675"></a>

## FStaticMeshEditor::IsShowGridsChecked

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 297 · prototype

```
bool FStaticMeshEditor::IsShowGridsChecked() const
```

[Разбор связанной реализации](symbols-1104.md#sym-1103550)

Комментарий исходника

```
Callback for checking the grid show flag.
```

<a id="sym-1103676"></a>

## FStaticMeshEditor::ToggleShowBounds

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 300 · prototype

```
void FStaticMeshEditor::ToggleShowBounds()
```

[Разбор связанной реализации](symbols-1104.md#sym-1103552)

Комментарий исходника

```
Callback for toggling the bounds show flag.
```

<a id="sym-1103677"></a>

## FStaticMeshEditor::IsShowBoundsChecked

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 303 · prototype

```
bool FStaticMeshEditor::IsShowBoundsChecked() const
```

[Разбор связанной реализации](symbols-1104.md#sym-1103554)

Комментарий исходника

```
Callback for checking the bounds show flag.
```

<a id="sym-1103678"></a>

## FStaticMeshEditor::ToggleShowSimpleCollisions

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 306 · prototype

```
void FStaticMeshEditor::ToggleShowSimpleCollisions()
```

[Разбор связанной реализации](symbols-1104.md#sym-1103555)

Комментарий исходника

```
Callback for toggling the simple collisions show flag.
```

<a id="sym-1103679"></a>

## FStaticMeshEditor::IsShowSimpleCollisionsChecked

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 309 · prototype

```
bool FStaticMeshEditor::IsShowSimpleCollisionsChecked() const
```

[Разбор связанной реализации](symbols-1104.md#sym-1103557)

Комментарий исходника

```
Callback for checking the simple collisions show flag.
```

<a id="sym-1103680"></a>

## FStaticMeshEditor::ToggleShowComplexCollisions

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 312 · prototype

```
void FStaticMeshEditor::ToggleShowComplexCollisions()
```

[Разбор связанной реализации](symbols-1104.md#sym-1103558)

Комментарий исходника

```
Callback for toggling the complex collisions show flag.
```

<a id="sym-1103681"></a>

## FStaticMeshEditor::IsShowComplexCollisionsChecked

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 315 · prototype

```
bool FStaticMeshEditor::IsShowComplexCollisionsChecked() const
```

[Разбор связанной реализации](symbols-1104.md#sym-1103560)

Комментарий исходника

```
Callback for checking the complex collisions show flag.
```

<a id="sym-1103682"></a>

## FStaticMeshEditor::ToggleShowSockets

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 318 · prototype

```
void FStaticMeshEditor::ToggleShowSockets()
```

[Разбор связанной реализации](symbols-1104.md#sym-1103561)

Комментарий исходника

```
Callback for toggling the sockets show flag.
```

<a id="sym-1103683"></a>

## FStaticMeshEditor::IsShowSocketsChecked

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 321 · prototype

```
bool FStaticMeshEditor::IsShowSocketsChecked() const
```

[Разбор связанной реализации](symbols-1104.md#sym-1103563)

Комментарий исходника

```
Callback for checking the sockets show flag.
```

<a id="sym-1103684"></a>

## FStaticMeshEditor::ToggleShowWireframes

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 324 · prototype

```
void FStaticMeshEditor::ToggleShowWireframes()
```

[Разбор связанной реализации](symbols-1104.md#sym-1103564)

Комментарий исходника

```
Callback for toggling the wireframes show flag.
```

<a id="sym-1103685"></a>

## FStaticMeshEditor::IsShowWireframesChecked

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 327 · prototype

```
bool FStaticMeshEditor::IsShowWireframesChecked() const
```

[Разбор связанной реализации](symbols-1104.md#sym-1103566)

Комментарий исходника

```
Callback for checking the wireframes show flag.
```

<a id="sym-1103686"></a>

## FStaticMeshEditor::ToggleShowVertexColors

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 330 · prototype

```
void FStaticMeshEditor::ToggleShowVertexColors()
```

[Разбор связанной реализации](symbols-1104.md#sym-1103567)

Комментарий исходника

```
Callback for toggling the vertex colors show flag.
```

<a id="sym-1103687"></a>

## FStaticMeshEditor::IsShowVertexColorsChecked

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 333 · prototype

```
bool FStaticMeshEditor::IsShowVertexColorsChecked() const
```

[Разбор связанной реализации](symbols-1104.md#sym-1103569)

Комментарий исходника

```
Callback for checking the vertex colors show flag.
```

<a id="sym-1103688"></a>

## FStaticMeshEditor::ResetCamera

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 336 · prototype

```
void FStaticMeshEditor::ResetCamera()
```

[Разбор связанной реализации](symbols-1104.md#sym-1103570)

Комментарий исходника

```
Reset the viewport camera to look at the mesh.
```

<a id="sym-1103689"></a>

## FStaticMeshEditor::ToggleDrawAdditionalData

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 339 · prototype

```
void FStaticMeshEditor::ToggleDrawAdditionalData()
```

[Разбор связанной реализации](symbols-1104.md#sym-1103572)

Комментарий исходника

```
Callback for toggling the draw additional data flag.
```

<a id="sym-1103690"></a>

## FStaticMeshEditor::IsDrawAdditionalDataChecked

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 342 · prototype

```
bool FStaticMeshEditor::IsDrawAdditionalDataChecked() const
```

[Разбор связанной реализации](symbols-1104.md#sym-1103574)

Комментарий исходника

```
Callback for checking the draw additional data flag.
```

<a id="sym-1103691"></a>

## FStaticMeshEditor::BakeMaterials

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 345 · prototype

```
void FStaticMeshEditor::BakeMaterials()
```

[Разбор связанной реализации](symbols-1104.md#sym-1103575)

Комментарий исходника

```
Bake out Materials for give LOD(s). *
```

<a id="sym-1103692"></a>

## FStaticMeshEditor::GetStaticMeshViewport

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 351 · prototype

```
TSharedPtr<class SStaticMeshEditorViewport> FStaticMeshEditor::GetStaticMeshViewport() const
```

[Разбор связанной реализации](symbols-1104.md#sym-1103414)

Комментарий исходника

```
Gets First Viewport from layout.
```

<a id="sym-1103693"></a>

## FStaticMeshEditor::OnEditorLayoutChanged

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 356 · prototype

```
void FStaticMeshEditor::OnEditorLayoutChanged()
```

[Разбор связанной реализации](symbols-1104.md#sym-1103415)

Комментарий исходника

```
Called when the Viewport Layout has changed.
```

<a id="sym-1103694"></a>

## FStaticMeshEditor::BindCommands

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 359 · prototype

```
void FStaticMeshEditor::BindCommands()
```

[Разбор связанной реализации](symbols-1104.md#sym-1103417)

Комментарий исходника

```
Binds commands associated with the Static Mesh Editor.
```

<a id="sym-1103695"></a>

## FStaticMeshEditor::ExtendToolBar

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 362 · prototype

```
void FStaticMeshEditor::ExtendToolBar()
```

[Разбор связанной реализации](symbols-1104.md#sym-1103419)

Комментарий исходника

```
Builds the Static Mesh Editor toolbar.
```

<a id="sym-1103696"></a>

## FStaticMeshEditor::BuildSubTools

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 365 · prototype

```
void FStaticMeshEditor::BuildSubTools()
```

[Разбор связанной реализации](symbols-1104.md#sym-1103425)

Комментарий исходника

```
Builds the sub-tools that are a part of the static mesh editor.
```

<a id="sym-1103697"></a>

## FStaticMeshEditor::UpdateLODStats

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 370 · prototype

```
void FStaticMeshEditor::UpdateLODStats(int32 CurrentLOD)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103466)

Комментарий исходника

```
Updates NumTriangles, NumVertices and NumUVChannels for the given LOD
```

<a id="sym-1103698"></a>

## FStaticMeshEditor::ComboBoxSelectionChanged

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 373 · prototype

```
void FStaticMeshEditor::ComboBoxSelectionChanged(TSharedPtr<FString> NewSelection,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103467)

Комментарий исходника

```
A general callback for the combo boxes in the Static Mesh Editor to force a viewport refresh when a selection changes.
```

<a id="sym-1103699"></a>

## FStaticMeshEditor::FReimportParameters::FReimportParameters

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 377 · function

```
FStaticMeshEditor::FReimportParameters::FReimportParameters(bool bInWithNewFile,bool bInWithDialog)
```

AST · строки 377–380

```
378 Инициализирует — : bWithNewFile(bInWithNewFile) , bWithDialog(bInWithDialog)
380 Пустое тело функции.
```

<a id="sym-1103700"></a>

## FStaticMeshEditor::HandleReimportMesh

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 387 · prototype

```
void FStaticMeshEditor::HandleReimportMesh(const FReimportParameters ReimportParameters)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103468)

Комментарий исходника

```
Callback to reimport the base mesh
```

<a id="sym-1103701"></a>

## FStaticMeshEditor::HandleReimportAllMesh

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 390 · prototype

```
void FStaticMeshEditor::HandleReimportAllMesh(const FReimportParameters ReimportParameters)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103469)

Комментарий исходника

```
Callback to reimport the base mesh and also all custom LODs
```

<a id="sym-1103702"></a>

## FStaticMeshEditor::SetEditorMesh

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 397 · prototype

```
void FStaticMeshEditor::SetEditorMesh(UStaticMesh * InStaticMesh,bool bResetCamera=true)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103486)

Комментарий исходника

```
Sets the editor's current mesh and refreshes various settings to correspond with the new data.

@param	InStaticMesh		The static mesh to use for the editor.
```

<a id="sym-1103703"></a>

## FStaticMeshEditor::GenerateKDop

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 400 · prototype

```
void FStaticMeshEditor::GenerateKDop(const FVector * Directions,uint32 NumDirections)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103475)

Комментарий исходника

```
Helper function for generating K-DOP collision geometry.
```

<a id="sym-1103704"></a>

## FStaticMeshEditor::OnCollisionBox

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 403 · prototype

```
void FStaticMeshEditor::OnCollisionBox()
```

[Разбор связанной реализации](symbols-1104.md#sym-1103476)

Комментарий исходника

```
Callback for creating box collision.
```

<a id="sym-1103705"></a>

## FStaticMeshEditor::OnCollisionSphere

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 406 · prototype

```
void FStaticMeshEditor::OnCollisionSphere()
```

[Разбор связанной реализации](symbols-1104.md#sym-1103477)

Комментарий исходника

```
Callback for creating sphere collision.
```

<a id="sym-1103706"></a>

## FStaticMeshEditor::OnCollisionSphyl

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 409 · prototype

```
void FStaticMeshEditor::OnCollisionSphyl()
```

[Разбор связанной реализации](symbols-1104.md#sym-1103478)

Комментарий исходника

```
Callback for creating sphyl collision.
```

<a id="sym-1103707"></a>

## FStaticMeshEditor::CreateBoxVertsFromBoxCollision

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 418 · prototype

```
void FStaticMeshEditor::CreateBoxVertsFromBoxCollision(const struct FKBoxElem & BoxElem,TArray<FVector> & Verts,float Scale)
```

Комментарий исходника

```
Quick and dirty way of creating box vertices from a box collision representation
Grossly inefficient, but not time critical
@param BoxElem - Box collision to get the vertices for
@param Verts - output listing of vertex data from the box collision
@param Scale - scale to create this box at
```

<a id="sym-1103708"></a>

## FStaticMeshEditor::OnConvertBoxToConvexCollision

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 421 · prototype

```
void FStaticMeshEditor::OnConvertBoxToConvexCollision(void)
```

Комментарий исходника

```
Converts the collision data for the static mesh
```

<a id="sym-1103709"></a>

## FStaticMeshEditor::OnCopyCollisionFromSelectedStaticMesh

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 424 · prototype

```
void FStaticMeshEditor::OnCopyCollisionFromSelectedStaticMesh(void)
```

Комментарий исходника

```
Copy the collision data from the selected static mesh in Content Browser
```

<a id="sym-1103710"></a>

## FStaticMeshEditor::CanCopyCollisionFromSelectedStaticMesh

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 427 · prototype

```
bool FStaticMeshEditor::CanCopyCollisionFromSelectedStaticMesh() const
```

[Разбор связанной реализации](symbols-1104.md#sym-1103484)

Комментарий исходника

```
Whether there is a valid static mesh to copy collision from selected in the content browser
```

<a id="sym-1103711"></a>

## FStaticMeshEditor::GetFirstSelectedStaticMeshInContentBrowser

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 430 · prototype

```
UStaticMesh * FStaticMeshEditor::GetFirstSelectedStaticMeshInContentBrowser() const
```

[Разбор связанной реализации](symbols-1104.md#sym-1103485)

Комментарий исходника

```
Get the first static mesh selected in the content browser
```

<a id="sym-1103712"></a>

## FStaticMeshEditor::OnRemoveCollision

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 433 · prototype

```
void FStaticMeshEditor::OnRemoveCollision(void)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103479)

Комментарий исходника

```
Clears the collision data for the static mesh
```

<a id="sym-1103713"></a>

## FStaticMeshEditor::CanRemoveCollision

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 436 · prototype

```
bool FStaticMeshEditor::CanRemoveCollision()
```

[Разбор связанной реализации](symbols-1104.md#sym-1103480)

Комментарий исходника

```
Whether there is collision to remove from the static mesh
```

<a id="sym-1103714"></a>

## FStaticMeshEditor::OnChangeMesh

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 439 · prototype

```
void FStaticMeshEditor::OnChangeMesh()
```

[Разбор связанной реализации](symbols-1104.md#sym-1103487)

Комментарий исходника

```
Change the mesh the editor is viewing.
```

<a id="sym-1103715"></a>

## FStaticMeshEditor::CanChangeMesh

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 442 · prototype

```
bool FStaticMeshEditor::CanChangeMesh() const
```

[Разбор связанной реализации](symbols-1104.md#sym-1103488)

Комментарий исходника

```
Whether there is a static mesh selected in the content browser to change to
```

<a id="sym-1103716"></a>

## FStaticMeshEditor::OnSaveGeneratedLODs

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 445 · prototype

```
void FStaticMeshEditor::OnSaveGeneratedLODs()
```

[Разбор связанной реализации](symbols-1104.md#sym-1103489)

Комментарий исходника

```
Replace the generated LODs in the original source mesh with the reduced versions.
```

<a id="sym-1103717"></a>

## FStaticMeshEditor::GenerateUVChannelComboList

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 448 · prototype

```
void FStaticMeshEditor::GenerateUVChannelComboList(UToolMenu * InMenu)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103464)

Комментарий исходника

```
Rebuilds the UV Channel combo list and attempts to set it to the same channel.
```

<a id="sym-1103718"></a>

## FStaticMeshEditor::DeleteSelected

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 451 · prototype

```
void FStaticMeshEditor::DeleteSelected()
```

[Разбор связанной реализации](symbols-1104.md#sym-1103495)

Комментарий исходника

```
Delete whats currently selected
```

<a id="sym-1103719"></a>

## FStaticMeshEditor::CanDeleteSelected

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 454 · prototype

```
bool FStaticMeshEditor::CanDeleteSelected() const
```

[Разбор связанной реализации](symbols-1104.md#sym-1103496)

Комментарий исходника

```
Whether we currently have any selected that can be deleted
```

<a id="sym-1103720"></a>

## FStaticMeshEditor::InitSocketManager

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 457 · prototype

```
void FStaticMeshEditor::InitSocketManager()
```

[Разбор связанной реализации](symbols-1104.md#sym-1103440)

Комментарий исходника

```
Init SocketManager (does nothing if it already exists)
```

<a id="sym-1103721"></a>

## FStaticMeshEditor::DeleteSelectedSockets

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 460 · prototype

```
void FStaticMeshEditor::DeleteSelectedSockets()
```

[Разбор связанной реализации](symbols-1104.md#sym-1103497)

Комментарий исходника

```
Delete the currently selected sockets
```

<a id="sym-1103722"></a>

## FStaticMeshEditor::DeleteSelectedPrims

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 463 · prototype

```
void FStaticMeshEditor::DeleteSelectedPrims()
```

[Разбор связанной реализации](symbols-1104.md#sym-1103498)

Комментарий исходника

```
Delete the currently selected prims
```

<a id="sym-1103723"></a>

## FStaticMeshEditor::DuplicateSelected

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 466 · prototype

```
void FStaticMeshEditor::DuplicateSelected()
```

[Разбор связанной реализации](symbols-1104.md#sym-1103500)

Комментарий исходника

```
Duplicate whats currently selected
```

<a id="sym-1103724"></a>

## FStaticMeshEditor::CanDuplicateSelected

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 469 · prototype

```
bool FStaticMeshEditor::CanDuplicateSelected() const
```

[Разбор связанной реализации](symbols-1104.md#sym-1103501)

Комментарий исходника

```
Whether we currently have any selected that can be duplicated
```

<a id="sym-1103725"></a>

## FStaticMeshEditor::CopySelected

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 472 · prototype

```
void FStaticMeshEditor::CopySelected()
```

[Разбор связанной реализации](symbols-1104.md#sym-1103502)

Комментарий исходника

```
Copy what's currently selected to the clipboard
```

<a id="sym-1103726"></a>

## FStaticMeshEditor::CanCopySelected

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 475 · prototype

```
bool FStaticMeshEditor::CanCopySelected() const
```

[Разбор связанной реализации](symbols-1104.md#sym-1103503)

Комментарий исходника

```
Whether we currently have anything selected that can be copied to the clipboard
```

<a id="sym-1103727"></a>

## FStaticMeshEditor::PasteCopied

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 478 · prototype

```
void FStaticMeshEditor::PasteCopied()
```

[Разбор связанной реализации](symbols-1104.md#sym-1103504)

Комментарий исходника

```
Paste what's current on the clipboard
```

<a id="sym-1103728"></a>

## FStaticMeshEditor::CanPasteCopied

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 481 · prototype

```
bool FStaticMeshEditor::CanPasteCopied() const
```

[Разбор связанной реализации](symbols-1104.md#sym-1103505)

Комментарий исходника

```
Whether we can paste what's currently on the clipboard
```

<a id="sym-1103729"></a>

## FStaticMeshEditor::CanRenameSelected

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 484 · prototype

```
bool FStaticMeshEditor::CanRenameSelected() const
```

[Разбор связанной реализации](symbols-1104.md#sym-1103506)

Комментарий исходника

```
Whether we currently have any selected that can be renamed
```

<a id="sym-1103730"></a>

## FStaticMeshEditor::ExecuteFindInExplorer

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 487 · prototype

```
void FStaticMeshEditor::ExecuteFindInExplorer()
```

[Разбор связанной реализации](symbols-1104.md#sym-1103507)

Комментарий исходника

```
Handler for when FindInExplorer is selected
```

<a id="sym-1103731"></a>

## FStaticMeshEditor::CanExecuteSourceCommands

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 490 · prototype

```
bool FStaticMeshEditor::CanExecuteSourceCommands() const
```

[Разбор связанной реализации](symbols-1104.md#sym-1103508)

Комментарий исходника

```
Returns true to allow execution of source file commands
```

<a id="sym-1103732"></a>

## FStaticMeshEditor::OnObjectReimported

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 493 · prototype

```
void FStaticMeshEditor::OnObjectReimported(UObject * InObject)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103509)

Комментарий исходника

```
Callback when an object is reimported, handles steps needed to keep the editor up-to-date.
```

<a id="sym-1103733"></a>

## FStaticMeshEditor::OnConvexDecomposition

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 496 · prototype

```
void FStaticMeshEditor::OnConvexDecomposition()
```

[Разбор связанной реализации](symbols-1104.md#sym-1103512)

Комментарий исходника

```
Opens the convex decomposition tab.
```

<a id="sym-1103734"></a>

## FStaticMeshEditor::OnRequestClose

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 499 · prototype

```
bool FStaticMeshEditor::OnRequestClose(EAssetEditorCloseReason InCloseReason)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103513)

Комментарий исходника

```
~ Begin FAssetEditorToolkit Interface.
```

<a id="sym-1103735"></a>

## FStaticMeshEditor::SetupReadOnlyMenuProfiles

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 500 · prototype

```
void FStaticMeshEditor::SetupReadOnlyMenuProfiles(FReadOnlyAssetEditorCustomization & OutReadOnlyCustomization)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103514)

<a id="sym-1103736"></a>

## FStaticMeshEditor::PostUndo

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 505 · prototype

```
void FStaticMeshEditor::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103520)

Комментарий исходника

```
~ Begin FEditorUndoClient Interface
```

<a id="sym-1103737"></a>

## FStaticMeshEditor::PostRedo

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 506 · prototype

```
void FStaticMeshEditor::PostRedo(bool bSuccess)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103521)

<a id="sym-1103738"></a>

## FStaticMeshEditor::UndoAction

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 510 · prototype

```
void FStaticMeshEditor::UndoAction()
```

[Разбор связанной реализации](symbols-1104.md#sym-1103518)

Комментарий исходника

```
Undo Action*
```

<a id="sym-1103739"></a>

## FStaticMeshEditor::RedoAction

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 513 · prototype

```
void FStaticMeshEditor::RedoAction()
```

[Разбор связанной реализации](symbols-1104.md#sym-1103519)

Комментарий исходника

```
Redo Action *
```

<a id="sym-1103740"></a>

## FStaticMeshEditor::OnMeshChanged

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 516 · prototype

```
void FStaticMeshEditor::OnMeshChanged()
```

[Разбор связанной реализации](symbols-1104.md#sym-1103522)

Комментарий исходника

```
Callback when the mesh change *
```

<a id="sym-1103741"></a>

## FStaticMeshEditor::OnSocketSelectionChanged

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 519 · prototype

```
void FStaticMeshEditor::OnSocketSelectionChanged()
```

[Разбор связанной реализации](symbols-1104.md#sym-1103523)

Комментарий исходника

```
Called when socket selection changes
```

<a id="sym-1103742"></a>

## FStaticMeshEditor::OnPostReimport

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 522 · prototype

```
void FStaticMeshEditor::OnPostReimport(UObject * InObject,bool bSuccess)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103524)

Комментарий исходника

```
Callback when an object has been reimported, and whether it worked
```

<a id="sym-1103743"></a>

## FStaticMeshEditor::SetCurrentViewedUVChannel

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 524 · prototype

```
void FStaticMeshEditor::SetCurrentViewedUVChannel(int32 InNewUVChannel)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103525)

<a id="sym-1103744"></a>

## FStaticMeshEditor::GetUVChannelCheckState

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 526 · prototype

```
ECheckBoxState FStaticMeshEditor::GetUVChannelCheckState(int32 TestUVChannel) const
```

[Разбор связанной реализации](symbols-1104.md#sym-1103526)

<a id="sym-1103745"></a>

## FStaticMeshEditor::CanRemoveUVChannel

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 529 · prototype

```
bool FStaticMeshEditor::CanRemoveUVChannel()
```

[Разбор связанной реализации](symbols-1104.md#sym-1103532)

Комментарий исходника

```
Callbacks for UV edition
```

<a id="sym-1103746"></a>

## FStaticMeshEditor::RemoveCurrentUVChannel

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 530 · prototype

```
void FStaticMeshEditor::RemoveCurrentUVChannel()
```

[Разбор связанной реализации](symbols-1104.md#sym-1103576)

<a id="sym-1103747"></a>

## FStaticMeshEditor::AddSecondaryToolbarExtender

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 533 · prototype

```
void FStaticMeshEditor::AddSecondaryToolbarExtender(TSharedPtr<FExtender> Extender)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103398)

Комментарий исходника

```
Adds or removes extenders to the secondary toolbar
```

<a id="sym-1103748"></a>

## FStaticMeshEditor::RemoveSecondaryToolbarExtender

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 534 · prototype

```
void FStaticMeshEditor::RemoveSecondaryToolbarExtender(TSharedPtr<FExtender> Extender)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103399)

<a id="sym-1103749"></a>

## FStaticMeshEditor::GenerateSecondaryToolbar

Source/Editor/StaticMeshEditor/Private/StaticMeshEditor.h, строка 536 · prototype

```
void FStaticMeshEditor::GenerateSecondaryToolbar()
```

[Разбор связанной реализации](symbols-1104.md#sym-1103397)

<a id="sym-1103750"></a>

## FStaticMeshEditorCommands::RegisterCommands

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorActions.cpp, строка 12 · function

```
void FStaticMeshEditorCommands::RegisterCommands()
```

AST · строки 12–90

```
14 Вызывает UI_COMMAND(SetShowNaniteFallback, "Nanite Fallback", "Toggles the display of the Nanite fallback mesh. The fallback mesh is used when Nanite is not available such as platforms that do not support it.", EUserInterfaceActionType::ToggleButton, FInputChord(EModifierKey::Control, EKeys::N))
15 Вызывает UI_COMMAND(SetShowDistanceField, "Visualize Distance Field", "Toggles the display of the mesh distance field.", EUserInterfaceActionType::ToggleButton, FInputChord())
16 Вызывает UI_COMMAND(SetShowRayTracingFallback, "Ray Tracing Fallback", "Toggles the display of the ray tracing fallback mesh.", EUserInterfaceActionType::ToggleButton, FInputChord())
17 Вызывает UI_COMMAND(SetShowWireframe, "Wireframe", "Toggles the viewmode of the Preview Pane between a lit view and a wireframe view.", EUserInterfaceActionType::ToggleButton, FInputChord())
18 Вызывает UI_COMMAND(SetShowVertexColor, "Vert Colors", "Toggles vertex colors.", EUserInterfaceActionType::ToggleButton, FInputChord())
19 Вызывает UI_COMMAND(SetShowPhysicalMaterialMasks, "Physical Material Masks", "Toggles physical material masks.", EUserInterfaceActionType::ToggleButton, FInputChord())
20 Вызывает UI_COMMAND(SetDrawUVs, "UV", "Toggles display of the static mesh's UVs for the specified channel.", EUserInterfaceActionType::ToggleButton, FInputChord())
21 Вызывает UI_COMMAND(SetShowGrid, "Grid", "Displays the viewport grid.", EUserInterfaceActionType::ToggleButton, FInputChord(EKeys::G, EModifierKey::Alt | EModifierKey::Shift))
22 Вызывает UI_COMMAND(SetShowBounds, "Bounds", "Toggles display of the bounds of the static mesh.", EUserInterfaceActionType::ToggleButton, FInputChord())
23 Вызывает UI_COMMAND(SetShowSimpleCollision, "Simple Collision", "Toggles display of the simplified collision mesh of the static mesh, if present.", EUserInterfaceActionType::ToggleButton, FInputChord())
24 Вызывает UI_COMMAND(SetShowComplexCollision, "Complex Collision", "Toggles display of the complex collision for this static mesh.", EUserInterfaceActionType::ToggleButton, FInputChord())
25 Вызывает UI_COMMAND(ResetCamera, "Reset Camera", "Resets the camera to focus on the static mesh", EUserInterfaceActionType::Button, FInputChord())
26 Вызывает UI_COMMAND(SetShowSockets, "Sockets", "Displays the static mesh sockets.", EUserInterfaceActionType::ToggleButton, FInputChord(EModifierKey::Alt, EKeys::S))
27 Вызывает UI_COMMAND(SetDrawAdditionalData, "Additional Data", "Draw additional user data associated with asset.", EUserInterfaceActionType::ToggleButton, FInputChord())
29 Вызывает UI_COMMAND(ReimportMesh, "Reimport Mesh", "Reimport the base mesh.", EUserInterfaceActionType::Button, FInputChord())
30 Вызывает UI_COMMAND(ReimportMeshWithNewFile, "Reimport Mesh With New File", "Reimport the base mesh using a new source file.", EUserInterfaceActionType::Button, FInputChord())
31 Вызывает UI_COMMAND(ReimportAllMesh, "Reimport Mesh + LODs", "Reimport the base mesh and all the custom LODs.", EUserInterfaceActionType::Button, FInputChord())
32 Вызывает UI_COMMAND(ReimportAllMeshWithNewFile, "Reimport Mesh + LODs With New File", "Reimport the base mesh using a new source file and all the custom LODs (No new source file for the custom LODs).", EUserInterfaceActionType::Button, FInputChord())
33 Вызывает UI_COMMAND(ReimportMeshWithDialog, "Reimport Mesh With Dialog", "Reimport the base mesh and show the re-import dialog.", EUserInterfaceActionType::Button, FInputChord())
34 Вызывает UI_COMMAND(ReimportMeshWithNewFileWithDialog, "Reimport Mesh With New File", "Reimport the base mesh using a new source file.", EUserInterfaceActionType::Button, FInputChord())
35 Вызывает UI_COMMAND(ReimportAllMeshWithDialog, "Reimport Mesh + LODs", "Reimport the base mesh and all the custom LODs.", EUserInterfaceActionType::Button, FInputChord())
36 Вызывает UI_COMMAND(ReimportAllMeshWithNewFileWithDialog, "Reimport Mesh + LODs With New File", "Reimport the base mesh using a new source file and all the custom LODs (No new source file for the custom LODs).", EUserInterfaceActionType::Button, FInputChord())
38 Вызывает UI_COMMAND(ToggleShowNormals, "Normals", "Toggles display of vertex normals in the Preview Pane.", EUserInterfaceActionType::ToggleButton, FInputChord())
39 Вызывает UI_COMMAND(ToggleShowTangents, "Tangents", "Toggles display of vertex tangents in the Preview Pane.", EUserInterfaceActionType::ToggleButton, FInputChord())
40 Вызывает UI_COMMAND(ToggleShowBinormals, "Binormals", "Toggles display of vertex binormals (orthogonal vector to normal and tangent) in the Preview Pane.", EUserInterfaceActionType::ToggleButton, FInputChord())
41 Вызывает UI_COMMAND(ToggleShowVertices, "Vertices", "Toggles display of vertices in the Preview Pane.", EUserInterfaceActionType::ToggleButton, FInputChord())
42 Вызывает UI_COMMAND(ToggleShowPivots, "Show Pivot", "Display the pivot location of the static mesh.", EUserInterfaceActionType::ToggleButton, FInputChord())
43 Вызывает UI_COMMAND(ToggleShowGrids, "Grid", "Displays the viewport grid.", EUserInterfaceActionType::ToggleButton, FInputChord())
44 Вызывает UI_COMMAND(ToggleShowBounds, "Bounds", "Toggles display of the bounds of the static mesh.", EUserInterfaceActionType::ToggleButton, FInputChord())
45 Вызывает UI_COMMAND(ToggleShowSimpleCollisions, "Simple Collision", "Toggles display of the simplified collision mesh of the static mesh, if present.", EUserInterfaceActionType::ToggleButton, FInputChord())
46 Вызывает UI_COMMAND(ToggleShowComplexCollisions, "Complex Collision", "Toggles display of the complex collision for this static mesh.", EUserInterfaceActionType::ToggleButton, FInputChord())
47 Вызывает UI_COMMAND(ToggleShowSockets, "Sockets", "Displays the static mesh sockets.", EUserInterfaceActionType::ToggleButton, FInputChord())
48 Вызывает UI_COMMAND(ToggleShowWireframes, "Wireframe", "Toggles the viewmode of the Preview Pane between a lit view and a wireframe view.", EUserInterfaceActionType::ToggleButton, FInputChord())
49 Вызывает UI_COMMAND(ToggleShowVertexColors, "Vert Colors", "Toggles vertex colors.", EUserInterfaceActionType::ToggleButton, FInputChord())
51 Вызывает UI_COMMAND(SetShowNormals, "Normals", "Toggles display of vertex normals in the Preview Pane.", EUserInterfaceActionType::ToggleButton, FInputChord(EModifierKey::Alt, EKeys::N))
52 Вызывает UI_COMMAND(SetShowTangents, "Tangents", "Toggles display of vertex tangents in the Preview Pane.", EUserInterfaceActionType::ToggleButton, FInputChord(EModifierKey::Alt, EKeys::T))
53 Вызывает UI_COMMAND(SetShowBinormals, "Binormals", "Toggles display of vertex binormals (orthogonal vector to normal and tangent) in the Preview Pane.", EUserInterfaceActionType::ToggleButton, FInputChord(EModifierKey::Alt, EKeys::B))
54 Вызывает UI_COMMAND(SetShowVertices, "Vertices", "Toggles display of vertices in the Preview Pane.", EUserInterfaceActionType::ToggleButton, FInputChord(EModifierKey::Alt, EKeys::V))
55 Вызывает UI_COMMAND(SetShowPivot, "Show Pivot", "Display the pivot location of the static mesh.", EUserInterfaceActionType::ToggleButton, FInputChord(EModifierKey::Alt, EKeys::P))
57 Вызывает UI_COMMAND(CreateDOP10X, "Add 10DOP-X Simplified Collision", "Generates a new axis-aligned box collision mesh with the 4 X-axis aligned edges beveled (10 total sides) encompassing the static mesh.", EUserInterfaceActionType::Button, FInputChord())
58 Вызывает UI_COMMAND(CreateDOP10Y, "Add 10DOP-Y Simplified Collision", "Generates a new axis-aligned box collision mesh with the 4 Y-axis aligned edges beveled (10 total sides) encompassing the static mesh.", EUserInterfaceActionType::Button, FInputChord())
59 Вызывает UI_COMMAND(CreateDOP10Z, "Add 10DOP-Z Simplified Collision", "Generates a new axis-aligned box collision mesh with the 4 Z-axis aligned edges beveled (10 total sides) encompassing the static mesh.", EUserInterfaceActionType::Button, FInputChord())
60 Вызывает UI_COMMAND(CreateDOP18, "Add 18DOP Simplified Collision", "Generates a new axis-aligned box collision mesh with all edges beveled (18 total sides) encompassing the static mesh.", EUserInterfaceActionType::Button, FInputChord())
61 Вызывает UI_COMMAND(CreateDOP26, "Add 26DOP Simplified Collision", "Generates a new axis-aligned box collision mesh with all edges and corners beveled (26 total sides) encompassing the static mesh.", EUserInterfaceActionType::Button, FInputChord())
63 Вызывает UI_COMMAND(CreateBoxCollision, "Add Box Simplified Collision", "Generates a new box collision mesh encompassing the static mesh.", EUserInterfaceActionType::Button, FInputChord())
64 Вызывает UI_COMMAND(CreateSphereCollision, "Add Sphere Simplified Collision", "Generates a new sphere collision mesh encompassing the static mesh.", EUserInterfaceActionType::Button, FInputChord())
65 Вызывает UI_COMMAND(CreateSphylCollision, "Add Capsule Simplified Collision", "Generates a new capsule collision mesh encompassing the static mesh.", EUserInterfaceActionType::Button, FInputChord())
66 Вызывает UI_COMMAND(CreateAutoConvexCollision, "Auto Convex Collision", "Opens the Auto Convex Collision Tool for generating a new convex collision mesh, or meshes.", EUserInterfaceActionType::Button, FInputChord())
67 Вызывает UI_COMMAND(RemoveCollision, "Remove Collision", "Removes any simplified collision assigned to the static mesh.", EUserInterfaceActionType::Button, FInputChord())
68 Вызывает UI_COMMAND(ConvertBoxesToConvex, "Convert Boxes to Convex", "Converts any simple box collision meshes to convex collision meshes.", EUserInterfaceActionType::Button, FInputChord())
70 Вызывает UI_COMMAND(CopyCollisionFromSelectedMesh, "Copy Collision from Selected Static Mesh", "Copy collision from the static mesh selected in Content Browser.", EUserInterfaceActionType::Button, FInputChord())
72 Вызывает UI_COMMAND(FindSource, "Find Source", "Opens explorer at the location of this asset.", EUserInterfaceActionType::Button, FInputChord())
74 Вызывает UI_COMMAND(ChangeMesh, "Change Mesh", "Changes the static mesh asset loaded in the Static Mesh Editor to the asset currently selected in the Content Browser.", EUserInterfaceActionType::Button, FInputChord())
76 Вызывает UI_COMMAND(SaveGeneratedLODs, "Save Generated LODs", "Saves the generated LODs in the mesh package.", EUserInterfaceActionType::Button, FInputChord())
77 Вызывает UI_COMMAND(BakeMaterials, "Bake Out Materials", "Bake out Materials for given LOD(s).", EUserInterfaceActionType::Button, FInputChord())
79 Вызывает UI_COMMAND(SetAspectRatio_Free, "Unconstrained", "Sets the aspect ratio to be unconstrained.", EUserInterfaceActionType::RadioButton, FInputChord())
80 Вызывает UI_COMMAND(SetAspectRatio_Platform, "Platform", "Sets the aspect ratio to be controlled by the current preview platform, if any.", EUserInterfaceActionType::RadioButton, FInputChord())
81 Вызывает UI_COMMAND(SetAspectRatio_6_13, "6:13", "Sets the aspect ratio to be 6:13 (Mobile Portrait Orientation).", EUserInterfaceActionType::RadioButton, FInputChord())
82 Вызывает UI_COMMAND(SetAspectRatio_13_6, "13:6", "Sets the aspect ratio to be 6:13 (Mobile Landscape Orientation).", EUserInterfaceActionType::RadioButton, FInputChord())
83 Вызывает UI_COMMAND(SetAspectRatio_1_1, "1:1", "Sets the aspect ratio to be 1:1 (Square).", EUserInterfaceActionType::RadioButton, FInputChord())
84 Вызывает UI_COMMAND(SetAspectRatio_4_3, "4:3", "Sets the aspect ratio to be 4:3 (Fullscreen).", EUserInterfaceActionType::RadioButton, FInputChord())
85 Вызывает UI_COMMAND(SetAspectRatio_16_10, "16:10", "Sets the aspect ratio to be 16:10 (Laptop).", EUserInterfaceActionType::RadioButton, FInputChord())
86 Вызывает UI_COMMAND(SetAspectRatio_16_9, "16:9", "Sets the aspect ratio to be 16:9 (HD)", EUserInterfaceActionType::RadioButton, FInputChord())
```

<a id="sym-1103751"></a>

## FStaticMeshEditorEdMode::ShouldDrawWidget

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorEdMode.h, строка 15 · function

```
bool FStaticMeshEditorEdMode::ShouldDrawWidget() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 15–15

```
15 Возвращает true
```

<a id="sym-1103752"></a>

## FStaticMeshEditorEdMode::RequiresLegacyViewportInteractions

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorEdMode.h, строка 16 · function

```
bool FStaticMeshEditorEdMode::RequiresLegacyViewportInteractions() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 16–16

```
16 Возвращает false
```

<a id="sym-1103753"></a>

## FStaticMeshEditorEdMode::GetActionEditDuplicate

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorEdMode.h, строка 19 · function

```
EEditAction::Type FStaticMeshEditorEdMode::GetActionEditDuplicate()
```

AST · строки 19–19

```
19 Возвращает EEditAction::Process
```

<a id="sym-1103754"></a>

## UStaticMeshEditorUISubsystem::Initialize

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorModeUILayer.cpp, строка 12 · function

```
void UStaticMeshEditorUISubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 12–16

```
14 Объявляет — IStaticMeshEditorModule& StaticMeshEditorModule = FModuleManager::GetModuleChecked<IStaticMeshEditorModule>("StaticMeshEditor");
15 Вызывает StaticMeshEditorModule.OnRegisterLayoutExtensions().AddUObject(this, &UStaticMeshEditorUISubsystem::RegisterLayoutExtensions)
```

<a id="sym-1103755"></a>

## UStaticMeshEditorUISubsystem::Deinitialize

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorModeUILayer.cpp, строка 18 · function

```
void UStaticMeshEditorUISubsystem::Deinitialize()
```

AST · строки 18–22

```
20 Объявляет — IStaticMeshEditorModule& StaticMeshEditorModule = FModuleManager::GetModuleChecked<IStaticMeshEditorModule>("StaticMeshEditor");
21 Вызывает StaticMeshEditorModule.OnRegisterLayoutExtensions().RemoveAll(this)
```

<a id="sym-1103756"></a>

## UStaticMeshEditorUISubsystem::RegisterLayoutExtensions

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorModeUILayer.cpp, строка 24 · function

```
void UStaticMeshEditorUISubsystem::RegisterLayoutExtensions(FLayoutExtender & Extender)
```

AST · строки 24–28

```
26 Объявляет — FTabManager::FTab NewTab(FTabId(UAssetEditorUISubsystem::TopLeftTabID), ETabState::ClosedTab);
27 Вызывает Extender.ExtendLayout(FStaticMeshEditor::SocketManagerTabId, ELayoutExtensionPosition::After, NewTab)
```

<a id="sym-1103757"></a>

## FStaticMeshEditorModeUILayer::FStaticMeshEditorModeUILayer

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorModeUILayer.cpp, строка 30 · function

```
FStaticMeshEditorModeUILayer::FStaticMeshEditorModeUILayer(const IToolkitHost * InToolkitHost)
```

AST · строки 30–32

```
30 Инициализирует — : FAssetEditorModeUILayer(InToolkitHost)
32 Пустое тело функции.
```

<a id="sym-1103758"></a>

## FStaticMeshEditorModeUILayer::OnToolkitHostingStarted

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorModeUILayer.cpp, строка 34 · function

```
void FStaticMeshEditorModeUILayer::OnToolkitHostingStarted(const TSharedRef<IToolkit> & Toolkit)
```

AST · строки 34–45

```
36 Если (!Toolkit->IsAssetEditor())
38   Вызывает FAssetEditorModeUILayer::OnToolkitHostingStarted(Toolkit)
39   Записывает в HostedToolkit значение Toolkit
40   Вызывает Toolkit->SetModeUILayer(SharedThis(this))
41   Вызывает Toolkit->RegisterTabSpawners(ToolkitHost->GetTabManager().ToSharedRef())
42   Вызывает RegisterModeTabSpawners()
43   Вызывает OnToolkitHostReadyForUI.ExecuteIfBound()
```

<a id="sym-1103759"></a>

## FStaticMeshEditorModeUILayer::OnToolkitHostingFinished

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorModeUILayer.cpp, строка 47 · function

```
void FStaticMeshEditorModeUILayer::OnToolkitHostingFinished(const TSharedRef<IToolkit> & Toolkit)
```

AST · строки 47–53

```
49 Если (HostedToolkit.IsValid() && HostedToolkit.Pin() == Toolkit)
51   Вызывает FAssetEditorModeUILayer::OnToolkitHostingFinished(Toolkit)
```

<a id="sym-1103760"></a>

## FStaticMeshEditorModeUILayer::GetModeMenuCategory

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorModeUILayer.cpp, строка 55 · function

```
TSharedPtr<FWorkspaceItem> FStaticMeshEditorModeUILayer::GetModeMenuCategory() const
```

AST · строки 55–59

```
57 Объявляет — const IWorkspaceMenuStructure& MenuStructure = WorkspaceMenu::GetMenuStructure();
58 Возвращает MenuStructure.GetLevelEditorModesCategory()
```

<a id="sym-1103761"></a>

## UStaticMeshEditorUISubsystem::Initialize

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorModeUILayer.h, строка 14 · prototype

```
void UStaticMeshEditorUISubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103754)

<a id="sym-1103762"></a>

## UStaticMeshEditorUISubsystem::Deinitialize

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorModeUILayer.h, строка 15 · prototype

```
void UStaticMeshEditorUISubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-1104.md#sym-1103755)

<a id="sym-1103763"></a>

## UStaticMeshEditorUISubsystem::RegisterLayoutExtensions

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorModeUILayer.h, строка 16 · prototype

```
void UStaticMeshEditorUISubsystem::RegisterLayoutExtensions(FLayoutExtender & Extender)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103756)

<a id="sym-1103764"></a>

## FStaticMeshEditorModeUILayer::FStaticMeshEditorModeUILayer

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorModeUILayer.h, строка 24 · prototype

```
FStaticMeshEditorModeUILayer::FStaticMeshEditorModeUILayer(const IToolkitHost * InToolkitHost)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103757)

<a id="sym-1103765"></a>

## FStaticMeshEditorModeUILayer::OnToolkitHostingStarted

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorModeUILayer.h, строка 26 · prototype

```
void FStaticMeshEditorModeUILayer::OnToolkitHostingStarted(const TSharedRef<IToolkit> & Toolkit)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103758)

<a id="sym-1103766"></a>

## FStaticMeshEditorModeUILayer::OnToolkitHostingFinished

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorModeUILayer.h, строка 27 · prototype

```
void FStaticMeshEditorModeUILayer::OnToolkitHostingFinished(const TSharedRef<IToolkit> & Toolkit)
```

[Разбор связанной реализации](symbols-1104.md#sym-1103759)

<a id="sym-1103767"></a>

## FStaticMeshEditorModeUILayer::GetModeMenuCategory

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorModeUILayer.h, строка 29 · prototype

```
TSharedPtr<FWorkspaceItem> FStaticMeshEditorModeUILayer::GetModeMenuCategory() const
```

[Разбор связанной реализации](symbols-1104.md#sym-1103760)

<a id="sym-1103768"></a>

## FStaticMeshEditorModule::FStaticMeshEditorModule

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorModule.cpp, строка 19 · function

```
FStaticMeshEditorModule::FStaticMeshEditorModule()
```

AST · строки 19–21

```
20 Пустое тело функции.
```

<a id="sym-1103769"></a>

## FStaticMeshEditorModule::StartupModule

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorModule.cpp, строка 26 · function

```
void FStaticMeshEditorModule::StartupModule()
```

AST · строки 26–36

```
29 Вызывает FModuleManager::Get().LoadModuleChecked("AdvancedPreviewScene")
31 Вызывает FEditorModeRegistry::Get().RegisterMode<FStaticMeshEditorEdMode>(FStaticMeshEditorEdMode::Id)
33 Записывает в MenuExtensibilityManager значение MakeShareable(new FExtensibilityManager)
34 Записывает в ToolBarExtensibilityManager значение MakeShareable(new FExtensibilityManager)
35 Записывает в SecondaryToolBarExtensibilityManager значение MakeShareable(new FExtensibilityManager)
```

<a id="sym-1103770"></a>

## FStaticMeshEditorModule::ShutdownModule

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorModule.cpp, строка 41 · function

```
void FStaticMeshEditorModule::ShutdownModule()
```

AST · строки 41–51

```
43 Если (UObjectInitialized())
45   Вызывает FEditorModeRegistry::Get().UnregisterMode(FStaticMeshEditorEdMode::Id)
48 Вызывает MenuExtensibilityManager.Reset()
49 Вызывает ToolBarExtensibilityManager.Reset()
50 Вызывает SecondaryToolBarExtensibilityManager.Reset()
```

<a id="sym-1103771"></a>

## FStaticMeshEditorModule::CreateStaticMeshEditor

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorModule.cpp, строка 56 · function

```
TSharedRef<IStaticMeshEditor> FStaticMeshEditorModule::CreateStaticMeshEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,UStaticMesh * StaticMesh)
```

AST · строки 56–61

```
58 Объявляет — TSharedRef<FStaticMeshEditor> NewStaticMeshEditor(new FStaticMeshEditor());
59 Вызывает NewStaticMeshEditor->InitStaticMeshEditor(Mode, InitToolkitHost, StaticMesh)
60 Возвращает NewStaticMeshEditor
```

<a id="sym-1103772"></a>

## FStaticMeshEditorModule::GetMenuExtensibilityManager

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorModule.cpp, строка 64 · function

```
TSharedPtr<FExtensibilityManager> FStaticMeshEditorModule::GetMenuExtensibilityManager()
```

AST · строки 64–64

```
64 Возвращает MenuExtensibilityManager
```

<a id="sym-1103773"></a>

## FStaticMeshEditorModule::GetToolBarExtensibilityManager

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorModule.cpp, строка 65 · function

```
TSharedPtr<FExtensibilityManager> FStaticMeshEditorModule::GetToolBarExtensibilityManager()
```

AST · строки 65–65

```
65 Возвращает ToolBarExtensibilityManager
```

<a id="sym-1103774"></a>

## FStaticMeshEditorModule::GetSecondaryToolBarExtensibilityManager

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorModule.cpp, строка 66 · function

```
TSharedPtr<FExtensibilityManager> FStaticMeshEditorModule::GetSecondaryToolBarExtensibilityManager()
```

AST · строки 66–66

```
66 Возвращает SecondaryToolBarExtensibilityManager
```

<a id="sym-1103775"></a>

## FStaticMeshEditorModule::GetAllStaticMeshEditorToolbarExtenders

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorModule.cpp, строка 68 · function

```
TArray<FStaticMeshEditorToolbarExtender> & FStaticMeshEditorModule::GetAllStaticMeshEditorToolbarExtenders()
```

Границы Ctags · строки 68–68

```
68 Возвращает StaticMeshEditorToolbarExtenders
```

<a id="sym-1103776"></a>

## FStaticMeshEditorModule::OnRegisterLayoutExtensions

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorModule.cpp, строка 70 · function

```
FOnRegisterLayoutExtensions & FStaticMeshEditorModule::OnRegisterLayoutExtensions()
```

Границы Ctags · строки 70–70

```
70 Возвращает RegisterLayoutExtensions
```

<a id="sym-1103777"></a>

## IMPLEMENT_MODULE

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorModule.cpp, строка 80 · prototype

```
IMPLEMENT_MODULE(FStaticMeshEditorModule,StaticMeshEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1103778"></a>

## FStaticMeshEditorStyle::FStaticMeshEditorStyle

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorStyle.cpp, строка 14 · function

```
FStaticMeshEditorStyle::FStaticMeshEditorStyle()
```

AST · строки 14–39

```
15 Инициализирует — : FSlateStyleSet(StyleName)
17 Объявляет — const FVector2D IconSize(16.0f, 16.0f);
18 Объявляет — const FVector2D ToolbarIconSize(20.0f, 20.0f);
20 Вызывает SetContentRoot(FPaths::EngineContentDir() / TEXT("Slate/Starship/StaticMeshEditor"))
21 Вызывает SetCoreContentRoot(FPaths::EngineContentDir() / TEXT("Slate"))
24 Объявляет — FSliderStyle SliderStyle = FSliderStyle() .SetNormalBarImage(FSlateRoundedBoxBrush(FStyleColors::Input, 2.0f, FStyleColors::Input, 1.0f)) .SetHoveredBarImage(FSlateRoundedBoxBrush(FStyleColors::Input, 2.0f, FStyleColors::Input, 1.0f)) .SetDisabledBarImage(FSlateRoundedBoxBrush(FStyleColors::Input, 2.0f, FStyleColors::Recessed, 1.0f)) .SetNormalThumbImage(*FCoreStyle::Get().GetBrush("TreeArrow_Expanded")) .SetHoveredThumbImage(*FCoreStyle::Get().GetBrush("TreeArrow_Expanded")) .SetDisabledThumbImage(*FCoreStyle::Get().GetBrush("TreeArrow_Expanded")) .SetBarThickness(0.0f);
32 Вызывает Set("StaticMeshEditor.LODMeter.SliderStyle", SliderStyle)
35 Вызывает Set("StaticMeshEditor.LODMeter.DisabledBrush", new IMAGE_BRUSH("DisabledOverlay_x16", IconSize, FLinearColor::Gray, ESlateBrushTileType::Both))
36 Вызывает Set("StaticMeshEditor.LODMeter.NoBrush",new FSlateNoResource())
38 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*this)
```

<a id="sym-1103779"></a>

## FStaticMeshEditorStyle::~FStaticMeshEditorStyle

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorStyle.cpp, строка 41 · function

```
FStaticMeshEditorStyle::~FStaticMeshEditorStyle()
```

Передаёт управление FSlateStyleRegistry::UnRegisterSlateStyle с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 41–44

```
43 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*this)
```

<a id="sym-1103780"></a>

## FStaticMeshEditorStyle::Get

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorStyle.cpp, строка 46 · function

```
FStaticMeshEditorStyle & FStaticMeshEditorStyle::Get()
```

Границы Ctags · строки 46–50

```
48 Объявляет — static FStaticMeshEditorStyle Inst;
49 Возвращает Inst
```

<a id="sym-1103781"></a>

## FStaticMeshEditorStyle::Get

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorStyle.h, строка 18 · prototype

```
FStaticMeshEditorStyle & FStaticMeshEditorStyle::Get()
```

[Разбор связанной реализации](symbols-1104.md#sym-1103780)

Комментарий исходника

```
Access the singleton instance for this style set
```

<a id="sym-1103782"></a>

## FStaticMeshEditorStyle::FStaticMeshEditorStyle

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorStyle.h, строка 22 · prototype

```
FStaticMeshEditorStyle::FStaticMeshEditorStyle()
```

[Разбор связанной реализации](symbols-1104.md#sym-1103778)

<a id="sym-1103783"></a>

## FStaticMeshEditorStyle::~FStaticMeshEditorStyle

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorStyle.h, строка 23 · prototype

```
FStaticMeshEditorStyle::~FStaticMeshEditorStyle()
```

[Разбор связанной реализации](symbols-1104.md#sym-1103779)

<a id="sym-1103784"></a>

## DEFINE_LOG_CATEGORY

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorSubsystem.cpp, строка 53 · prototype

```
DEFINE_LOG_CATEGORY(LogStaticMeshEditorSubsystem)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1103785"></a>

## InternalEditorMeshLibrary::GenerateConvexCollision

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorSubsystem.cpp, строка 58 · function

```
bool InternalEditorMeshLibrary::GenerateConvexCollision(UStaticMesh * StaticMesh,uint32 HullCount,int32 MaxHullVerts,uint32 HullPrecision)
```

AST с фрагментами · строки 58–127

```
61 Если (!StaticMesh || !StaticMesh->IsMeshDescriptionValid(0))
63   Возвращает false
66 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(GenerateConvexCollision)
69 Если (!StaticMesh->GetRenderData())
71   Вызывает StaticMesh->CacheDerivedData()
74 Объявляет — const FStaticMeshLODResources& LODModel = StaticMesh->GetRenderData()->LODResources[0];
77 Объявляет — int32 NumVerts = LODModel.VertexBuffers.StaticMeshVertexBuffer.GetNumVertices();
78 Объявляет — TArray<FVector3f> Verts;
79 Вызывает Verts.Reserve(NumVerts)
80 Цикл — for (int32 i = 0; i < NumVerts; i++)
82   Вызывает Verts.Add(LODModel.VertexBuffers.PositionVertexBuffer.VertexPosition(i))
86 Объявляет — TArray<uint32> AllIndices;
87 Вызывает LODModel.IndexBuffer.GetCopy(AllIndices)
90 Объявляет — TArray<uint32> CollidingIndices;
91 Перебор — for (const FStaticMeshSection& Section : LODModel.Sections)
93   Если (Section.bEnableCollision)
95     Цикл — for (uint32 IndexIdx = Section.FirstIndex; IndexIdx < Section.FirstIndex + (Section.NumTriangles * 3); IndexIdx++)
97       Вызывает CollidingIndices.Add(AllIndices[IndexIdx])
103 Если (Verts.Num() < 3 || CollidingIndices.Num() < 3)
105   Возвращает false
109 Объявляет — UBodySetup* BodySetup = StaticMesh->GetBodySetup();
110 Если (BodySetup)
112   Вызывает BodySetup->RemoveSimpleCollision()
114 Иначе
117   Вызывает StaticMesh->CreateBodySetup()
118   Записывает в BodySetup значение StaticMesh->GetBodySetup()
122 Вызывает DecomposeMeshToHulls(BodySetup, Verts, CollidingIndices, HullCount, MaxHullVerts, HullPrecision)
124 Вызывает StaticMesh->SetCustomizedCollision(true)
126 Возвращает true
```

<a id="sym-1103786"></a>

## InternalEditorMeshLibrary::IsUVChannelValid

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorSubsystem.cpp, строка 129 · function

```
bool InternalEditorMeshLibrary::IsUVChannelValid(UStaticMesh * StaticMesh,int32 LODIndex,int32 UVChannelIndex)
```

AST · строки 129–157

```
131 Если (StaticMesh == nullptr)
133   Вызывает UE_LOGF(LogStaticMeshEditorSubsystem, Error, "The StaticMesh is null.")
134   Возвращает false
137 Если (LODIndex >= StaticMesh->GetNumLODs() || LODIndex < 0)
139   Вызывает UE_LOGF(LogStaticMeshEditorSubsystem, Error, "The StaticMesh doesn't have LOD %d.", LODIndex)
140   Возвращает false
143 Если (!StaticMesh->IsMeshDescriptionValid(LODIndex))
145   Вызывает UE_LOGF(LogStaticMeshEditorSubsystem, Error, "No mesh description for LOD %d.", LODIndex)
146   Возвращает false
149 Объявляет — int32 NumUVChannels = StaticMesh->GetNumUVChannels(LODIndex);
150 Если (UVChannelIndex < 0 || UVChannelIndex >= NumUVChannels)
152   Вызывает UE_LOGF(LogStaticMeshEditorSubsystem, Error, "The given UV channel index %d is out of bounds.", UVChannelIndex)
153   Возвращает false
156 Возвращает true
```

<a id="sym-1103787"></a>

## InternalEditorMeshLibrary::ReplaceMeshes

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorSubsystem.cpp, строка 160 · function

```
int32 InternalEditorMeshLibrary::ReplaceMeshes(const ArrayType & Array,UStaticMesh * MeshToBeReplaced,UStaticMesh * NewMesh)
```

AST · строки 160–196

```
163 Объявляет — FProperty* StaticMeshProperty = FindFieldChecked<FProperty>(UStaticMeshComponent::StaticClass(), "StaticMesh");
164 Объявляет — TArray<UObject*, TInlineAllocator<16>> ObjectsThatChanged;
165 Объявляет — int32 NumberOfChanges = 0;
167 Перебор — for (UStaticMeshComponent* Component : Array)
169   Объявляет — const bool bIsClassDefaultObject = Component->HasAnyFlags(RF_ClassDefaultObject);
170   Если (!bIsClassDefaultObject)
172     Если (Component->GetStaticMesh() == MeshToBeReplaced)
174       Объявляет — FEditPropertyChain PropertyChain;
175       Вызывает PropertyChain.AddHead(StaticMeshProperty)
176       Вызывает static_cast<UObject*>(Component)->PreEditChange(PropertyChain)
179       Вызывает Component->SetStaticMesh(NewMesh)
180       Операция — ++NumberOfChanges
182       Вызывает ObjectsThatChanged.Add(Component)
189 Перебор — for (UObject* ObjectData : ObjectsThatChanged)
191   Объявляет — FPropertyChangedEvent PropertyEvent(StaticMeshProperty);
192   Вызывает ObjectData->PostEditChangeProperty(PropertyEvent)
195 Возвращает NumberOfChanges
```

<a id="sym-1103788"></a>

## InternalEditorMeshLibrary::ReplaceMaterials

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorSubsystem.cpp, строка 199 · function

```
int32 InternalEditorMeshLibrary::ReplaceMaterials(ArrayType & Array,UMaterialInterface * MaterialToBeReplaced,UMaterialInterface * NewMaterial)
```

AST · строки 199–239

```
202 Объявляет — FProperty* MaterialProperty = FindFieldChecked<FProperty>(UMeshComponent::StaticClass(), GET_MEMBER_NAME_CHECKED(UMeshComponent, OverrideMaterials));
203 Объявляет — TArray<UObject*, TInlineAllocator<16>> ObjectsThatChanged;
204 Объявляет — int32 NumberOfChanges = 0;
206 Перебор — for (UMeshComponent* Component : Array)
208   Объявляет — const bool bIsClassDefaultObject = Component->HasAnyFlags(RF_ClassDefaultObject);
209   Если (!bIsClassDefaultObject)
211     Объявляет — const int32 NumberOfMaterial = Component->GetNumMaterials();
212     Цикл — for (int32 Index = 0; Index < NumberOfMaterial; ++Index)
214       Если (Component->GetMaterial(Index) == MaterialToBeReplaced)
216         Объявляет — FEditPropertyChain PropertyChain;
217         Вызывает PropertyChain.AddHead(MaterialProperty)
218         Вызывает static_cast<UObject*>(Component)->PreEditChange(PropertyChain)
221         Вызывает Component->SetMaterial(Index, NewMaterial)
222         Операция — ++NumberOfChanges
224         Вызывает ObjectsThatChanged.Add(Component)
232 Перебор — for (UObject* ObjectData : ObjectsThatChanged)
234   Объявляет — FPropertyChangedEvent PropertyEvent(MaterialProperty);
235   Вызывает ObjectData->PostEditChangeProperty(PropertyEvent)
238 Возвращает NumberOfChanges
```

<a id="sym-1103789"></a>

## InternalEditorMeshLibrary::FindValidActorAndComponents

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorSubsystem.cpp, строка 242 · function

```
bool InternalEditorMeshLibrary::FindValidActorAndComponents(TArray<AStaticMeshActor * > ActorsToTest,TArray<AStaticMeshActor * > & OutValidActor,TArray<TPrimitiveComponent * > & OutPrimitiveComponent,FVector & OutAverageLocation,FString & OutFailureReason)
```

AST · строки 242–323

```
244 Цикл — for (int32 Index = ActorsToTest.Num() - 1; Index >= 0; --Index)
246   Если (!IsValid(ActorsToTest[Index]))
248     Вызывает ActorsToTest.RemoveAtSwap(Index)
252 Если (ActorsToTest.Num() == 0)
254   Возвращает false
258 Объявляет — UWorld* CurrentWorld = ActorsToTest[0]->GetWorld();
259 Если (CurrentWorld == nullptr)
261   Записывает в OutFailureReason значение TEXT("The actors were not in a valid world.")
262   Возвращает false
264 Если (CurrentWorld->WorldType != EWorldType::Editor && CurrentWorld->WorldType != EWorldType::EditorPreview)
266   Записывает в OutFailureReason значение TEXT("The actors were not in an editor world.")
267   Возвращает false
270 Объявляет — ULevel* CurrentLevel = ActorsToTest[0]->GetLevel();
271 Если (CurrentLevel == nullptr)
273   Записывает в OutFailureReason значение TEXT("The actors were not in a valid level.")
274   Возвращает false
277 Объявляет — FVector PivotLocation = FVector::ZeroVector;
279 Вызывает OutPrimitiveComponent.Reset(ActorsToTest.Num())
280 Вызывает OutValidActor.Reset(ActorsToTest.Num())
282 Объявляет — bool bShowedDifferentLevelMessage = false;
283 Перебор — for (AStaticMeshActor* MeshActor : ActorsToTest)
285   Если (MeshActor->GetWorld() != CurrentWorld)
287     Записывает в OutFailureReason значение TEXT("Some actors were not from the same world.")
288     Возвращает false
291   Если (!bShowedDifferentLevelMessage && MeshActor->GetLevel() != CurrentLevel)
293     Вызывает UE_LOGF(LogStaticMeshEditorSubsystem, Log, "Not all actors are from the same level. The Actor will be created in the first level found.")
294     Записывает в bShowedDifferentLevelMessage значение true
297   Обновляет PivotLocation операцией += с MeshActor->GetActorLocation()
299   Объявляет — TInlineComponentArray<UStaticMeshComponent*> ComponentArray;
300   Вызывает MeshActor->GetComponents(ComponentArray)
302   Объявляет — bool bActorIsValid = false;
303   Перебор — for (UStaticMeshComponent* MeshCmp : ComponentArray)
305     Если (MeshCmp->GetStaticMesh() && MeshCmp->GetStaticMesh()->GetRenderData())
307       Записывает в bActorIsValid значение true
308       Вызывает OutPrimitiveComponent.Add(MeshCmp)
313   Если (bActorIsValid)
315     Вызывает OutValidActor.Add(MeshActor)
320 Записывает в OutAverageLocation значение PivotLocation / OutValidActor.Num()
322 Возвращает true
```

<a id="sym-1103790"></a>

## InternalEditorMeshLibrary::GenerateValidOwnerBasedComponentNameForNewOwner

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorSubsystem.cpp, строка 325 · function

```
FName InternalEditorMeshLibrary::GenerateValidOwnerBasedComponentNameForNewOwner(UStaticMeshComponent * OriginalComponent,AActor * NewOwner)
```

AST · строки 325–347

```
327 Вызывает check(OriginalComponent)
328 Вызывает check(OriginalComponent->GetOwner())
329 Вызывает check(NewOwner)
332 Объявляет — FName NewName = OriginalComponent->GetOwner()->GetFName();
333 Объявляет — const int32 InitialNumber = NewName.GetNumber();
334 Цикл с условием — while (FindObjectFast<UObject>(NewOwner, NewName) != nullptr)
336   Объявляет — uint32 NextNumber = NewName.GetNumber();
337   Если (NextNumber >= 0xfffffe)
339     Записывает в NewName значение NAME_None
340     Выходит из ближайшего цикла или switch — break;
342   Операция — ++NextNumber
343   Вызывает NewName.SetNumber(NextNumber)
346 Возвращает NewName
```

<a id="sym-1103791"></a>

## UStaticMeshEditorSubsystem::UStaticMeshEditorSubsystem

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorSubsystem.cpp, строка 350 · function

```
UStaticMeshEditorSubsystem::UStaticMeshEditorSubsystem()
```

AST · строки 350–354

```
351 Инициализирует — : UEditorSubsystem()
352 Пустое тело функции.
```

<a id="sym-1103792"></a>

## UStaticMeshEditorSubsystem::SetLodsWithNotification

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorSubsystem.cpp, строка 356 · function

```
int32 UStaticMeshEditorSubsystem::SetLodsWithNotification(UStaticMesh * StaticMesh,const FStaticMeshReductionOptions & ReductionOptions,bool bApplyChanges)
```

AST · строки 356–441

```
358 Объявляет — TGuardValue<bool> UnattendedScriptGuard(GIsRunningUnattendedScript, true);
360 Если (!EditorScriptingHelpers::CheckIfInEditorAndPIE())
362   Возвращает -1
365 Если (StaticMesh == nullptr)
367   Вызывает UE_LOGF(LogStaticMeshEditorSubsystem, Error, "SetLODs: The StaticMesh is null.")
368   Возвращает -1
372 Если (StaticMesh->GetNumSourceModels() == 0)
374   Вызывает UE_LOGF(LogStaticMeshEditorSubsystem, Error, "SetLODs: This StaticMesh does not have LOD 0.")
375   Возвращает -1
378 Если (ReductionOptions.ReductionSettings.Num() == 0)
380   Вызывает UE_LOGF(LogStaticMeshEditorSubsystem, Error, "SetLODs: Nothing done as no LOD settings were provided.")
381   Возвращает -1
385 Объявляет — bool bStaticMeshIsEdited = false;
386 Объявляет — UAssetEditorSubsystem* AssetEditorSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>();
387 Если (AssetEditorSubsystem->FindEditorForAsset(StaticMesh, false))
389   Вызывает AssetEditorSubsystem->CloseAllEditorsForAsset(StaticMesh)
390   Записывает в bStaticMeshIsEdited значение true
393 Если (bApplyChanges)
395   Вызывает StaticMesh->Modify()
399 Вызывает StaticMesh->SetNumSourceModels(1)
402 Записывает в StaticMesh->GetSourceModel(0).ReductionSettings.PercentTriangles значение ReductionOptions.ReductionSettings[0].PercentTriangles
403 Записывает в StaticMesh->GetSourceModel(0).ScreenSize значение ReductionOptions.ReductionSettings[0].ScreenSize
405 Объявляет — int32 LODIndex = 1;
406 Цикл — for (; LODIndex < ReductionOptions.ReductionSettings.Num(); ++LODIndex)
409   Объявляет — FStaticMeshSourceModel& SrcModel = StaticMesh->AddSourceModel();
412   Записывает в SrcModel.BuildSettings значение StaticMesh->GetSourceModel(LODIndex - 1).BuildSettings
413   Записывает в SrcModel.ReductionSettings значение StaticMesh->GetSourceModel(LODIndex - 1).ReductionSettings
416   Записывает в SrcModel.ReductionSettings.PercentTriangles значение ReductionOptions.ReductionSettings[LODIndex].PercentTriangles
417   Записывает в SrcModel.ScreenSize значение ReductionOptions.ReductionSettings[LODIndex].ScreenSize
420   Если (StaticMesh->GetNumSourceModels() == MAX_STATIC_MESH_LODS)
422     Выходит из ближайшего цикла или switch — break;
426 Вызывает StaticMesh->SetAutoComputeLODScreenSize(ReductionOptions.bAutoComputeLODScreenSize ? 1 : 0)
428 Если (bApplyChanges)
431   Вызывает StaticMesh->PostEditChange()
434   Если (bStaticMeshIsEdited)
436     Вызывает AssetEditorSubsystem->OpenEditorForAsset(StaticMesh)
440 Возвращает LODIndex
```

<a id="sym-1103793"></a>

## UStaticMeshEditorSubsystem::GetLodReductionSettings

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorSubsystem.cpp, строка 443 · function

```
void UStaticMeshEditorSubsystem::GetLodReductionSettings(const UStaticMesh * StaticMesh,const int32 LodIndex,FMeshReductionSettings & OutReductionOptions)
```

AST · строки 443–469

```
445 Объявляет — TGuardValue<bool> UnattendedScriptGuard(GIsRunningUnattendedScript, true);
447 Если (!EditorScriptingHelpers::CheckIfInEditorAndPIE())
449   Завершает вызов без значения
452 Если (StaticMesh == nullptr)
454   Вызывает UE_LOGF(LogStaticMeshEditorSubsystem, Error, "GetLodReductionSettings: The StaticMesh is null.")
455   Завершает вызов без значения
459 Если (LodIndex < 0 || StaticMesh->GetNumSourceModels() <= LodIndex)
461   Вызывает UE_LOGF(LogStaticMeshEditorSubsystem, Error, "GetLodReductionSettings: Invalid LOD index.")
462   Завершает вызов без значения
465 Объявляет — const FStaticMeshSourceModel& LODModel = StaticMesh->GetSourceModel(LodIndex);
468 Записывает в OutReductionOptions значение LODModel.ReductionSettings
```

<a id="sym-1103794"></a>

## UStaticMeshEditorSubsystem::SetLodReductionSettings

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorSubsystem.cpp, строка 471 · function

```
void UStaticMeshEditorSubsystem::SetLodReductionSettings(UStaticMesh * StaticMesh,const int32 LodIndex,const FMeshReductionSettings & ReductionOptions)
```

AST · строки 471–517

```
473 Объявляет — TGuardValue<bool> UnattendedScriptGuard(GIsRunningUnattendedScript, true);
475 Если (!EditorScriptingHelpers::CheckIfInEditorAndPIE())
477   Завершает вызов без значения
480 Если (StaticMesh == nullptr)
482   Вызывает UE_LOGF(LogStaticMeshEditorSubsystem, Error, "SetLodReductionSettings: The StaticMesh is null.")
483   Завершает вызов без значения
487 Если (LodIndex < 0 || StaticMesh->GetNumSourceModels() <= LodIndex)
489   Вызывает UE_LOGF(LogStaticMeshEditorSubsystem, Error, "SetLodReductionSettings: Invalid LOD index.")
490   Завершает вызов без значения
494 Объявляет — bool bStaticMeshIsEdited = false;
495 Объявляет — UAssetEditorSubsystem* AssetEditorSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>();
496 Если (AssetEditorSubsystem->FindEditorForAsset(StaticMesh, false))
498   Вызывает AssetEditorSubsystem->CloseAllEditorsForAsset(StaticMesh)
499   Записывает в bStaticMeshIsEdited значение true
502 Вызывает StaticMesh->Modify()
504 Объявляет — FStaticMeshSourceModel& LODModel = StaticMesh->GetSourceModel(LodIndex);
507 Записывает в LODModel.ReductionSettings значение ReductionOptions
510 Вызывает StaticMesh->PostEditChange()
513 Если (bStaticMeshIsEdited)
515   Вызывает AssetEditorSubsystem->OpenEditorForAsset(StaticMesh)
```

<a id="sym-1103795"></a>

## UStaticMeshEditorSubsystem::GetLodBuildSettings

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorSubsystem.cpp, строка 519 · function

```
void UStaticMeshEditorSubsystem::GetLodBuildSettings(const UStaticMesh * StaticMesh,const int32 LodIndex,FMeshBuildSettings & OutBuildOptions)
```

AST · строки 519–545

```
521 Объявляет — TGuardValue<bool> UnattendedScriptGuard(GIsRunningUnattendedScript, true);
523 Если (!EditorScriptingHelpers::CheckIfInEditorAndPIE())
525   Завершает вызов без значения
528 Если (StaticMesh == nullptr)
530   Вызывает UE_LOGF(LogStaticMeshEditorSubsystem, Error, "GetLodBuildSettings: The StaticMesh is null.")
531   Завершает вызов без значения
535 Если (LodIndex < 0 || StaticMesh->GetNumSourceModels() <= LodIndex)
537   Вызывает UE_LOGF(LogStaticMeshEditorSubsystem, Error, "GetLodBuildSettings: Invalid LOD index.")
538   Завершает вызов без значения
541 Объявляет — const FStaticMeshSourceModel& LODModel = StaticMesh->GetSourceModel(LodIndex);
544 Записывает в OutBuildOptions значение LODModel.BuildSettings
```

<a id="sym-1103796"></a>

## UStaticMeshEditorSubsystem::SetLodBuildSettings

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorSubsystem.cpp, строка 547 · function

```
void UStaticMeshEditorSubsystem::SetLodBuildSettings(UStaticMesh * StaticMesh,const int32 LodIndex,const FMeshBuildSettings & BuildOptions)
```

AST · строки 547–593

```
549 Объявляет — TGuardValue<bool> UnattendedScriptGuard(GIsRunningUnattendedScript, true);
551 Если (!EditorScriptingHelpers::CheckIfInEditorAndPIE())
553   Завершает вызов без значения
556 Если (StaticMesh == nullptr)
558   Вызывает UE_LOGF(LogStaticMeshEditorSubsystem, Error, "SetLodBuildSettings: The StaticMesh is null.")
559   Завершает вызов без значения
563 Если (LodIndex < 0 || StaticMesh->GetNumSourceModels() <= LodIndex)
565   Вызывает UE_LOGF(LogStaticMeshEditorSubsystem, Error, "SetLodBuildSettings: Invalid LOD index.")
566   Завершает вызов без значения
570 Объявляет — bool bStaticMeshIsEdited = false;
571 Объявляет — UAssetEditorSubsystem* AssetEditorSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>();
572 Если (AssetEditorSubsystem->FindEditorForAsset(StaticMesh, false))
574   Вызывает AssetEditorSubsystem->CloseAllEditorsForAsset(StaticMesh)
575   Записывает в bStaticMeshIsEdited значение true
578 Вызывает StaticMesh->Modify()
580 Объявляет — FStaticMeshSourceModel& LODModel = StaticMesh->GetSourceModel(LodIndex);
583 Записывает в LODModel.BuildSettings значение BuildOptions
586 Вызывает StaticMesh->PostEditChange()
589 Если (bStaticMeshIsEdited)
591   Вызывает AssetEditorSubsystem->OpenEditorForAsset(StaticMesh)
```

<a id="sym-1103797"></a>

## UStaticMeshEditorSubsystem::GetLODGroup

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorSubsystem.cpp, строка 595 · function

```
FName UStaticMeshEditorSubsystem::GetLODGroup(const UStaticMesh * StaticMesh)
```

AST · строки 595–604

```
597 Если (StaticMesh == nullptr)
599   Вызывает UE_LOGF(LogStaticMeshEditorSubsystem, Error, "StaticMesh GetLODGroup: The StaticMesh is null.")
600   Возвращает NAME_None
603 Возвращает StaticMesh->GetLODGroup()
```

<a id="sym-1103798"></a>

## UStaticMeshEditorSubsystem::SetLODGroup

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorSubsystem.cpp, строка 606 · function

```
bool UStaticMeshEditorSubsystem::SetLODGroup(UStaticMesh * StaticMesh,FName LODGroup,bool bRebuildImmediately)
```

AST · строки 606–639

```
608 Если (StaticMesh == nullptr)
610   Вызывает UE_LOGF(LogStaticMeshEditorSubsystem, Error, "StaticMesh SetLODGroup: The StaticMesh is null.")
611   Возвращает false
614 Объявляет — TArray<FName> LODGroups;
615 Вызывает UStaticMesh::GetLODGroups(LODGroups)
617 Если (LODGroups.Contains(LODGroup))
619   Вызывает GWarn->BeginSlowTask(FText::Format(FText::FromString("SetLODGroup: Applying changes to %s"), FText::FromString(StaticMesh->GetName())), true, false)
622   Объявляет — bool bStaticMeshIsEdited = false;
623   Объявляет — UAssetEditorSubsystem* AssetEditorSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>();
624   Если (AssetEditorSubsystem->FindEditorForAsset(StaticMesh, false))
626     Вызывает AssetEditorSubsystem->CloseAllEditorsForAsset(StaticMesh)
627     Записывает в bStaticMeshIsEdited значение true
630   Вызывает StaticMesh->SetLODGroup(LODGroup, bRebuildImmediately)
632   Вызывает GWarn->EndSlowTask()
634   Возвращает true
636 Вызывает UE_LOGF(LogStaticMeshEditorSubsystem, Error, "SetLODGroup: %ls is not a valid LODGroup", *LODGroup.ToString())
637 Возвращает false
```

<a id="sym-1103799"></a>

## UStaticMeshEditorSubsystem::ImportLOD

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorSubsystem.cpp, строка 641 · function

```
int32 UStaticMeshEditorSubsystem::ImportLOD(UStaticMesh * BaseStaticMesh,const int32 LODIndex,const FString & SourceFilename)
```

AST · строки 641–693

```
643 Объявляет — TGuardValue<bool> UnattendedScriptGuard(GIsRunningUnattendedScript, true);
645 Если (!EditorScriptingHelpers::CheckIfInEditorAndPIE())
647   Вызывает UE_LOGF(LogStaticMeshEditorSubsystem, Error, "StaticMesh ImportLOD: Cannot import or re-import when editor PIE is active.")
648   Возвращает INDEX_NONE
651 Если (BaseStaticMesh == nullptr)
653   Вызывает UE_LOGF(LogStaticMeshEditorSubsystem, Error, "StaticMesh ImportLOD: The StaticMesh is null.")
654   Возвращает INDEX_NONE
658 Если (BaseStaticMesh->GetNumSourceModels() < LODIndex)
660   Вызывает UE_LOGF(LogStaticMeshEditorSubsystem, Error, "StaticMesh ImportLOD: Invalid LODIndex, the LOD index cannot be greater the the number of LOD, static mesh cannot have hole in the LOD array.")
661   Возвращает INDEX_NONE
664 Объявляет — FString ResolveFilename = SourceFilename;
665 Объявляет — const bool bSourceFileExists = FPaths::FileExists(ResolveFilename);
666 Если (!bSourceFileExists)
668   Если (BaseStaticMesh->IsSourceModelValid(LODIndex))
670     Объявляет — const FStaticMeshSourceModel& SourceModel = BaseStaticMesh->GetSourceModel(LODIndex);
671     Записывает в ResolveFilename значение SourceModel.SourceImportFilename.IsEmpty() ? SourceModel.SourceImportFilename : UAssetImportData::ResolveImportFilename(SourceModel.SourceImportFilename, nullptr)
677 Если (!FPaths::FileExists(ResolveFilename))
679   Вызывает UE_LOGF(LogStaticMeshEditorSubsystem, Error, "StaticMesh ImportLOD: Invalid source filename.")
680   Возвращает INDEX_NONE
683 Объявляет — constexpr bool bAsyncFalse = false;
684 Если (!FbxMeshUtils::ImportStaticMeshLOD(BaseStaticMesh, ResolveFilename, LODIndex, bAsyncFalse))
686   Вызывает UE_LOGF(LogStaticMeshEditorSubsystem, Error, "StaticMesh ImportLOD: Cannot import mesh LOD.")
687   Возвращает INDEX_NONE
690 Вызывает GEditor->GetEditorSubsystem<UImportSubsystem>()->BroadcastAssetPostLODImport(BaseStaticMesh, LODIndex)
692 Возвращает LODIndex
```

<a id="sym-1103800"></a>

## UStaticMeshEditorSubsystem::ReimportAllCustomLODs

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorSubsystem.cpp, строка 695 · function

```
bool UStaticMeshEditorSubsystem::ReimportAllCustomLODs(UStaticMesh * StaticMesh)
```

AST · строки 695–736

```
697 Объявляет — TGuardValue<bool> UnattendedScriptGuard(GIsRunningUnattendedScript, true);
699 Если (!EditorScriptingHelpers::CheckIfInEditorAndPIE())
701   Вызывает UE_LOGF(LogStaticMeshEditorSubsystem, Error, "StaticMesh ReimportAllCustomLODs: Cannot import or re-import when editor PIE is active.")
702   Возвращает false
705 Если (StaticMesh == nullptr)
707   Вызывает UE_LOGF(LogStaticMeshEditorSubsystem, Error, "StaticMesh ReimportAllCustomLODs: The StaticMesh is null.")
708   Возвращает false
711 Объявляет — bool bResult = true;
712 Объявляет — int32 LODNumber = StaticMesh->GetNumLODs();
714 Цикл — for (int32 LODIndex = 1; LODIndex < LODNumber; ++LODIndex)
716   Объявляет — const FStaticMeshSourceModel& SourceModel = StaticMesh->GetSourceModel(LODIndex);
718   Если (SourceModel.bImportWithBaseMesh)
720     Переходит к следующей итерации — continue;
723   Объявляет — bool bHasBeenSimplified = !StaticMesh->IsMeshDescriptionValid(LODIndex) || StaticMesh->IsReductionActive(LODIndex);
724   Если (bHasBeenSimplified)
726     Переходит к следующей итерации — continue;
729   Если (ImportLOD(StaticMesh, LODIndex, SourceModel.SourceImportFilename) != LODIndex)
731     Вызывает UE_LOGF(LogStaticMeshEditorSubsystem, Error, "StaticMesh ReimportAllCustomLODs: Cannot re-import LOD %d.", LODIndex)
732     Записывает в bResult значение false
735 Возвращает bResult
```

<a id="sym-1103801"></a>

## UStaticMeshEditorSubsystem::SetLodFromStaticMesh

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorSubsystem.cpp, строка 738 · function

```
int32 UStaticMeshEditorSubsystem::SetLodFromStaticMesh(UStaticMesh * DestinationStaticMesh,int32 DestinationLodIndex,UStaticMesh * SourceStaticMesh,int32 SourceLodIndex,bool bReuseExistingMaterialSlots)
```

AST · строки 738–917

```
740 Объявляет — TGuardValue<bool> UnattendedScriptGuard(GIsRunningUnattendedScript, true);
742 Если (!EditorScriptingHelpers::CheckIfInEditorAndPIE())
744   Возвращает -1
748 Если (DestinationStaticMesh == nullptr)
750   Вызывает UE_LOGF(LogStaticMeshEditorSubsystem, Error, "SetLodFromStaticMesh: The DestinationStaticMesh is null.")
751   Возвращает -1
754 Если (SourceStaticMesh == nullptr)
756   Вызывает UE_LOGF(LogStaticMeshEditorSubsystem, Error, "SetLodFromStaticMesh: The SourceStaticMesh is null.")
757   Возвращает -1
760 Если (!SourceStaticMesh->IsSourceModelValid(SourceLodIndex))
762   Вызывает UE_LOGF(LogStaticMeshEditorSubsystem, Error, "SetLodFromStaticMesh: SourceLodIndex is invalid.")
763   Возвращает -1
767 Объявляет — UAssetEditorSubsystem* AssetEditorSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>();
768 Объявляет — bool bStaticMeshIsEdited = false;
769 Если (AssetEditorSubsystem->FindEditorForAsset(DestinationStaticMesh, false))
771   Вызывает AssetEditorSubsystem->CloseAllEditorsForAsset(DestinationStaticMesh)
772   Записывает в bStaticMeshIsEdited значение true
775 Вызывает DestinationStaticMesh->Modify()
777 Если (DestinationStaticMesh->GetNumSourceModels() < DestinationLodIndex + 1)
780   Вызывает DestinationStaticMesh->AddSourceModel()
782   Записывает в DestinationLodIndex значение DestinationStaticMesh->GetNumSourceModels() - 1
785   Вызывает DestinationStaticMesh->CreateMeshDescription(DestinationLodIndex)
789 Объявляет — const FStaticMeshSourceModel& SourceMeshSourceModel = SourceStaticMesh->GetSourceModel(SourceLodIndex);
790 Объявляет — FStaticMeshSourceModel& DestinationMeshSourceModel = DestinationStaticMesh->GetSourceModel(DestinationLodIndex);
791 Записывает в DestinationMeshSourceModel.BuildSettings значение SourceMeshSourceModel.BuildSettings
792 Записывает в DestinationMeshSourceModel.ReductionSettings значение SourceMeshSourceModel.ReductionSettings
794 Записывает в DestinationMeshSourceModel.ReductionSettings.BaseLODModel значение DestinationLodIndex
796 Объявляет — bool bDoesSourceLodUseReduction = SourceStaticMesh->IsReductionActive(SourceLodIndex);
799 Объявляет — int32 BaseSourceLodIndex = bDoesSourceLodUseReduction ? SourceMeshSourceModel.ReductionSettings.BaseLODModel : SourceLodIndex;
800 Объявляет — bool bIsReductionSettingAproximated = false;
803 Цикл с условием — while (!SourceStaticMesh->IsMeshDescriptionValid(BaseSourceLodIndex))
805   Если (!SourceStaticMesh->IsSourceModelValid(BaseSourceLodIndex))
807     Вызывает UE_LOGF(LogStaticMeshEditorSubsystem, Error, "SetLodFromStaticMesh: The SourceStaticMesh is in a invalid state.")
808     Возвращает -1
811   Объявляет — const FMeshReductionSettings& PossibleSourceMeshReductionSetting = SourceStaticMesh->GetSourceModel(BaseSourceLodIndex).ReductionSettings;
812   Обновляет DestinationMeshSourceModel.ReductionSettings.PercentTriangles операцией *= с PossibleSourceMeshReductionSetting.PercentTriangles
813   Обновляет DestinationMeshSourceModel.ReductionSettings.PercentVertices операцией *= с PossibleSourceMeshReductionSetting.PercentVertices
814   Записывает в BaseSourceLodIndex значение SourceStaticMesh->GetSourceModel(BaseSourceLodIndex).ReductionSettings.BaseLODModel
816   Записывает в bIsReductionSettingAproximated значение true
819 Если (bIsReductionSettingAproximated)
821   Объявляет — TArray<FStringFormatArg> InOrderedArguments;
822   Вызывает InOrderedArguments.Reserve(4)
823   Вызывает InOrderedArguments.Add(SourceStaticMesh->GetName())
824   Вызывает InOrderedArguments.Add(SourceLodIndex)
825   Вызывает InOrderedArguments.Add(DestinationLodIndex)
826   Вызывает InOrderedArguments.Add(DestinationStaticMesh->GetName())
828   Вызывает UE_LOGF(LogStaticMeshEditorSubsystem, Warning, "%ls", *FString::Format(TEXT("SetLodFromStaticMesh: The reduction settings from the SourceStaticMesh {0} LOD {1} were approximated." " The LOD {2} from {3} might not be identical."), InOrderedArguments))
833 Записывает в DestinationMeshSourceModel.SourceImportFilename значение SourceStaticMesh->GetSourceModel(BaseSourceLodIndex).SourceImportFilename
836 Объявляет — const FMeshDescription& SourceMeshDescription = *SourceStaticMesh->GetMeshDescription(BaseSourceLodIndex);
837 Объявляет — FMeshDescription& DestinationMeshDescription = *DestinationStaticMesh->GetMeshDescription(DestinationLodIndex);
838 Записывает в DestinationMeshDescription значение SourceMeshDescription
839 Вызывает DestinationStaticMesh->CommitMeshDescription(DestinationLodIndex)
843 Объявляет — auto FindMaterialIndex = [](UStaticMesh* StaticMesh, const UMaterialInterface* Material) -> int32 { for (int32 MaterialIndex = 0; MaterialIndex < StaticMesh->GetStaticMaterials().Num(); ++MaterialIndex) { if (StaticMesh->GetMaterial(MaterialIndex) == Material) { return MaterialIndex; } } return INDEX_NONE; };
856 Объявляет — TMap< int32, int32 > LodSectionMaterialMapping;
858 Объявляет — int32 NumDestinationMaterial = DestinationStaticMesh->GetStaticMaterials().Num();
860 Объявляет — const int32 SourceLodNumSections = SourceStaticMesh->GetSectionInfoMap().GetSectionNumber(SourceLodIndex);
862 Цикл — for (int32 SourceLodSectionIndex = 0; SourceLodSectionIndex < SourceLodNumSections; ++SourceLodSectionIndex)
864   Объявляет — const FMeshSectionInfo& SourceMeshSectionInfo = SourceStaticMesh->GetSectionInfoMap().Get(SourceLodIndex, SourceLodSectionIndex);
866   Объявляет — const UMaterialInterface* SourceMaterial = SourceStaticMesh->GetMaterial(SourceMeshSectionInfo.MaterialIndex);
868   Объявляет — int32 DestinationMaterialIndex = INDEX_NONE;
870   Если (bReuseExistingMaterialSlots)
872     Записывает в DestinationMaterialIndex значение FindMaterialIndex(DestinationStaticMesh, SourceMaterial)
875   Если (DestinationMaterialIndex == INDEX_NONE)
877     Записывает в DestinationMaterialIndex значение NumDestinationMaterial++
880   Вызывает LodSectionMaterialMapping.Add(SourceLodSectionIndex, DestinationMaterialIndex)
883 Цикл — for (TMap< int32, int32 >::TConstIterator It = LodSectionMaterialMapping.CreateConstIterator(); It; ++It)
885   Объявляет — const int32 SectionIndex = It->Key;
887   Объявляет — const FMeshSectionInfo& SourceSectionInfo = SourceStaticMesh->GetSectionInfoMap().Get(SourceLodIndex, SectionIndex);
889   Объявляет — UMaterialInterface* SourceMaterial = SourceStaticMesh->GetMaterial(SourceSectionInfo.MaterialIndex);
891   Объявляет — const int32 SourceMaterialIndex = SourceSectionInfo.MaterialIndex;
892   Объявляет — const int32 DestinationMaterialIndex = It->Value;
894   Если (!DestinationStaticMesh->GetStaticMaterials().IsValidIndex(DestinationMaterialIndex))
896     Вызывает DestinationStaticMesh->GetStaticMaterials().Add(SourceStaticMesh->GetStaticMaterials()[SourceSectionInfo.MaterialIndex])
898     Вызывает ensure(DestinationStaticMesh->GetStaticMaterials().Num() == DestinationMaterialIndex + 1)
901   Объявляет — FMeshSectionInfo DestinationSectionInfo = SourceSectionInfo;
902   Записывает в DestinationSectionInfo.MaterialIndex значение DestinationMaterialIndex
904   Вызывает DestinationStaticMesh->GetSectionInfoMap().Set(DestinationLodIndex, SectionIndex, MoveTemp(DestinationSectionInfo))
908 Вызывает DestinationStaticMesh->PostEditChange()
911 Если (bStaticMeshIsEdited)
913   Вызывает AssetEditorSubsystem->OpenEditorForAsset(DestinationStaticMesh)
916 Возвращает DestinationLodIndex
```

<a id="sym-1103802"></a>

## UStaticMeshEditorSubsystem::SetLodFromStaticMesh::__anon2968aaac0102

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorSubsystem.cpp, строка 844 · function

```
int32 UStaticMeshEditorSubsystem::SetLodFromStaticMesh::__anon2968aaac0102(UStaticMesh* StaticMesh, const UMaterialInterface* Material)
```

Лямбда AST · строки 844–854

```
843 Захват лямбды — []
845 Цикл — for (int32 MaterialIndex = 0; MaterialIndex < StaticMesh->GetStaticMaterials().Num(); ++MaterialIndex)
847   Если (StaticMesh->GetMaterial(MaterialIndex) == Material)
849     Возвращает MaterialIndex
853 Возвращает INDEX_NONE
```

<a id="sym-1103803"></a>

## UStaticMeshEditorSubsystem::GetLodCount

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorSubsystem.cpp, строка 919 · function

```
int32 UStaticMeshEditorSubsystem::GetLodCount(const UStaticMesh * StaticMesh)
```

AST · строки 919–936

```
921 Объявляет — TGuardValue<bool> UnattendedScriptGuard(GIsRunningUnattendedScript, true);
923 Если (StaticMesh == nullptr)
925   Вызывает UE_LOGF(LogStaticMeshEditorSubsystem, Error, "GetLODCount: The StaticMesh is null.")
926   Возвращает -1
929 Если (!EditorScriptingHelpers::CheckIfInEditorAndPIE())
931   Возвращает -1
935 Возвращает StaticMesh->GetNumSourceModels()
```

<a id="sym-1103804"></a>

## UStaticMeshEditorSubsystem::RemoveLods

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorSubsystem.cpp, строка 938 · function

```
bool UStaticMeshEditorSubsystem::RemoveLods(UStaticMesh * StaticMesh)
```

AST · строки 938–984

```
940 Объявляет — TGuardValue<bool> UnattendedScriptGuard(GIsRunningUnattendedScript, true);
942 Если (StaticMesh == nullptr)
944   Вызывает UE_LOGF(LogStaticMeshEditorSubsystem, Error, "RemoveLODs: The StaticMesh is null.")
945   Возвращает false
948 Если (!EditorScriptingHelpers::CheckIfInEditorAndPIE())
950   Возвращает false
955 Если (StaticMesh->GetNumSourceModels() == 0)
957   Вызывает UE_LOGF(LogStaticMeshEditorSubsystem, Error, "RemoveLODs: This StaticMesh does not have LOD 0.")
958   Возвращает false
962 Объявляет — UAssetEditorSubsystem* AssetEditorSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>();
963 Объявляет — bool bStaticMeshIsEdited = false;
964 Если (AssetEditorSubsystem->FindEditorForAsset(StaticMesh, false))
966   Вызывает AssetEditorSubsystem->CloseAllEditorsForAsset(StaticMesh)
967   Записывает в bStaticMeshIsEdited значение true
971 Вызывает StaticMesh->Modify()
972 Вызывает StaticMesh->SetNumSourceModels(1)
975 Вызывает StaticMesh->PostEditChange()
978 Если (bStaticMeshIsEdited)
980   Вызывает AssetEditorSubsystem->OpenEditorForAsset(StaticMesh)
983 Возвращает true
```

<a id="sym-1103805"></a>

## UStaticMeshEditorSubsystem::GetLodScreenSizes

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorSubsystem.cpp, строка 986 · function

```
TArray<float> UStaticMeshEditorSubsystem::GetLodScreenSizes(const UStaticMesh * StaticMesh)
```

AST · строки 986–1018

```
988 Объявляет — TGuardValue<bool> UnattendedScriptGuard(GIsRunningUnattendedScript, true);
990 Объявляет — TArray<float> ScreenSizes;
992 Если (!EditorScriptingHelpers::CheckIfInEditorAndPIE())
994   Возвращает ScreenSizes
997 Если (StaticMesh == nullptr)
999   Вызывает UE_LOGF(LogStaticMeshEditorSubsystem, Error, "GetLodScreenSizes: The StaticMesh is null.")
1000   Возвращает ScreenSizes
1003 Цикл — for (int i = 0; i < StaticMesh->GetNumLODs(); i++)
1005   Если (StaticMesh->GetRenderData())
1007     Объявляет — float CurScreenSize = StaticMesh->GetRenderData()->ScreenSize[i].GetValue();
1008     Вызывает ScreenSizes.Add(CurScreenSize)
1010   Иначе
1012     Вызывает UE_LOGF(LogStaticMeshEditorSubsystem, Warning, "GetLodScreenSizes: The RenderData is invalid for LOD %d.", i)
1016 Возвращает ScreenSizes
```

<a id="sym-1103806"></a>

## UStaticMeshEditorSubsystem::SetLodScreenSizes

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorSubsystem.cpp, строка 1020 · function

```
bool UStaticMeshEditorSubsystem::SetLodScreenSizes(UStaticMesh * StaticMesh,const TArray<float> & ScreenSizes)
```

AST · строки 1020–1097

```
1022 Объявляет — TGuardValue<bool> UnattendedScriptGuard(GIsRunningUnattendedScript, true);
1024 Если (!EditorScriptingHelpers::CheckIfInEditorAndPIE())
1026   Возвращает false
1029 Если (StaticMesh == nullptr)
1031   Вызывает UE_LOGF(LogStaticMeshEditorSubsystem, Error, "SetLodScreenSizes: Input StaticMesh is null.")
1032   Возвращает false
1035 Объявляет — FStaticMeshRenderData* RenderData = StaticMesh->GetRenderData();
1036 Если (RenderData == nullptr || (StaticMesh->GetNumLODs() == 0))
1038   Вызывает UE_LOGF(LogStaticMeshEditorSubsystem, Error, "SetLodScreenSizes: Input StaticMesh is invalid (missing RenderData or meshes).")
1039   Возвращает false
1042 Если (ScreenSizes.Num() == 0)
1044   Вызывает UE_LOGF(LogStaticMeshEditorSubsystem, Error, "SetLodScreenSizes: Input ScreenSizes array is empty.")
1045   Возвращает false
1050 Если (ScreenSizes.Num() < StaticMesh->GetNumLODs())
1052   Вызывает UE_LOGF(LogStaticMeshEditorSubsystem, Warning, "SetLodScreenSizes: Only %d of %d ScreenSizes provided, remainder will be set to arbitrary defaults.", ScreenSizes.Num(), StaticMesh->GetNumLODs())
1056 Объявляет — const float MonotonicDifference = 0.0001f;
1057 Объявляет — bool bSanitizationRequired = false;
1060 Вызывает StaticMesh->SetAutoComputeLODScreenSize(false)
1063 Объявляет — float LastScreenSize = ScreenSizes[0] + 2.0f * MonotonicDifference;
1065 Цикл — for (int i = 0; i < StaticMesh->GetNumLODs(); i++)
1067   Объявляет — float ScreenSizeForLOD;
1068   Если (i < ScreenSizes.Num())
1070     Записывает в ScreenSizeForLOD значение FMath::Min(ScreenSizes[i], LastScreenSize - MonotonicDifference)
1072   Иначе
1074     Записывает в ScreenSizeForLOD значение LastScreenSize - MonotonicDifference
1077   Записывает в ScreenSizeForLOD значение FMath::Max(ScreenSizeForLOD, 0.0f)
1080   Если (i < ScreenSizes.Num() && ScreenSizeForLOD != ScreenSizes[i])
1082     Записывает в bSanitizationRequired значение true
1085   Записывает в RenderData->ScreenSize[i].Default значение ScreenSizeForLOD
1086   Записывает в StaticMesh->GetSourceModel(i).ScreenSize значение ScreenSizeForLOD
1088   Записывает в LastScreenSize значение ScreenSizeForLOD
1091 Если (bSanitizationRequired)
1093   Вызывает UE_LOGF(LogStaticMeshEditorSubsystem, Warning, "SetLodScreenSizes: Some input values were sanitized to be monotonic.")
1096 Возвращает true
```

<a id="sym-1103807"></a>

## UStaticMeshEditorSubsystem::ImportNaniteHiResMesh

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorSubsystem.cpp, строка 1099 · function

```
bool UStaticMeshEditorSubsystem::ImportNaniteHiResMesh(UStaticMesh * StaticMesh,const FString & SourceFilename,bool bShowDialogWhenFileMissing)
```

AST · строки 1099–1171

```
1101 Если (!StaticMesh)
1103   Вызывает UE_LOGF(LogStaticMeshEditorSubsystem, Error, "ImportNaniteHiResMesh: The StaticMesh is null.")
1104   Возвращает false
1106 Объявляет — FStaticMeshSourceModel& HiResModel = StaticMesh->GetHiResSourceModel();
1107 Объявляет — FString ResolveFilename = SourceFilename;
1108 Если (ResolveFilename.IsEmpty())
1111   Записывает в ResolveFilename значение HiResModel.SourceImportFilename
1114 Объявляет — bool bSourceFileExists = FPaths::FileExists(ResolveFilename);
1115 Если (!bSourceFileExists)
1117   Записывает в ResolveFilename значение ResolveFilename.IsEmpty() ? ResolveFilename : UAssetImportData::ResolveImportFilename(ResolveFilename, nullptr)
1122 Записывает в bSourceFileExists значение FPaths::FileExists(ResolveFilename)
1125 Объявляет — UAssetEditorSubsystem* AssetEditorSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>();
1126 Объявляет — bool bStaticMeshIsEdited = false;
1127 Если (AssetEditorSubsystem->FindEditorForAsset(StaticMesh, false))
1129   Вызывает AssetEditorSubsystem->CloseAllEditorsForAsset(StaticMesh)
1130   Записывает в bStaticMeshIsEdited значение true
1133 Объявляет — const bool OriginalEnableNaniteValue = StaticMesh->GetNaniteSettings().bEnabled;
1134 Записывает в StaticMesh->GetNaniteSettings().bEnabled значение true
1135 Объявляет — bool bResult = true;
1136 Объявляет — constexpr bool bAsyncFalse = false;
1137 Если (bSourceFileExists)
1140   Если (!FbxMeshUtils::ImportStaticMeshHiResSourceModel(StaticMesh, ResolveFilename, bAsyncFalse))
1142     Вызывает UE_LOGF(LogStaticMeshEditorSubsystem, Error, "ImportNaniteHiResMesh: Cannot import hi res mesh.")
1143     Записывает в bResult значение false
1146 Иначе
1146   Если (bShowDialogWhenFileMissing)
1148     Если (!FbxMeshUtils::ImportStaticMeshHiResSourceModelDialog(StaticMesh))
1150       Вызывает UE_LOGF(LogStaticMeshEditorSubsystem, Error, "ImportNaniteHiResMesh: Cannot import hi res mesh with dialog.")
1151       Записывает в bResult значение false
1154   Иначе
1156     Вызывает UE_LOGF(LogStaticMeshEditorSubsystem, Error, "ImportNaniteHiResMesh: Cannot import hi res mesh, the provided file is invalid.")
1157     Записывает в bResult значение false
1160 Если (!bResult)
1162   Записывает в StaticMesh->GetNaniteSettings().bEnabled значение OriginalEnableNaniteValue
1165 Если (bStaticMeshIsEdited)
1167   Вызывает AssetEditorSubsystem->OpenEditorForAsset(StaticMesh)
1170 Возвращает bResult
```

<a id="sym-1103808"></a>

## UStaticMeshEditorSubsystem::GetNaniteSourceFilename

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorSubsystem.cpp, строка 1173 · function

```
FString UStaticMeshEditorSubsystem::GetNaniteSourceFilename(const UStaticMesh * StaticMesh)
```

AST · строки 1173–1191

```
1175 Объявляет — FString ResolveFilename;
1176 Если (!StaticMesh)
1178   Вызывает UE_LOGF(LogStaticMeshEditorSubsystem, Error, "GetNaniteSourceFilename: The StaticMesh is null.")
1179   Возвращает ResolveFilename
1181 Объявляет — const FStaticMeshSourceModel& HiResModel = StaticMesh->GetHiResSourceModel();
1182 Записывает в ResolveFilename значение HiResModel.SourceImportFilename
1183 Объявляет — bool bSourceFileExists = FPaths::FileExists(ResolveFilename);
1184 Если (!bSourceFileExists)
1186   Записывает в ResolveFilename значение ResolveFilename.IsEmpty() ? ResolveFilename : UAssetImportData::ResolveImportFilename(ResolveFilename, nullptr)
1190 Возвращает ResolveFilename
```

<a id="sym-1103809"></a>

## UStaticMeshEditorSubsystem::UpdateNaniteSourceFilename

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorSubsystem.cpp, строка 1193 · function

```
bool UStaticMeshEditorSubsystem::UpdateNaniteSourceFilename(UStaticMesh * StaticMesh,const FString & NewSourceFilename)
```

AST · строки 1193–1228

```
1195 Объявляет — bool bResult = false;
1196 Объявляет — FString ResolveFilename = NewSourceFilename;
1197 Если (!StaticMesh)
1199   Вызывает UE_LOGF(LogStaticMeshEditorSubsystem, Error, "UpdateNaniteSourceFilename: The StaticMesh is null.")
1200   Возвращает bResult
1202 Если (!FPaths::FileExists(ResolveFilename))
1204   Записывает в ResolveFilename значение ResolveFilename.IsEmpty() ? ResolveFilename : UAssetImportData::ResolveImportFilename(ResolveFilename, nullptr)
1208 Если (!StaticMesh->GetHiResSourceModel().SourceImportFilename.Equals(ResolveFilename))
1210   Если (ResolveFilename.IsEmpty())
1212     Вызывает FbxMeshUtils::RemoveStaticMeshHiRes(StaticMesh)
1213     Записывает в bResult значение true
1215   Иначе
1215     Если (FPaths::FileExists(ResolveFilename))
1218       Записывает в StaticMesh->GetHiResSourceModel().SourceImportFilename значение ResolveFilename
1219       Вызывает ImportNaniteHiResMesh(StaticMesh, ResolveFilename, false)
1220       Записывает в bResult значение true
1222     Иначе
1224       Вызывает UE_LOGF(LogStaticMeshEditorSubsystem, Error, "UpdateNaniteSourceFilename: The new source filename is invalid (it can be empty or must point to an existing filename).")
1227 Возвращает bResult
```

<a id="sym-1103810"></a>

## UStaticMeshEditorSubsystem::GetNaniteSettings

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorSubsystem.cpp, строка 1230 · function

```
FMeshNaniteSettings UStaticMeshEditorSubsystem::GetNaniteSettings(const UStaticMesh * StaticMesh)
```

AST · строки 1230–1241

```
1232 Если (StaticMesh)
1234   Возвращает StaticMesh->GetNaniteSettings()
1236 Иначе
1238   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call GetNaniteSettings without a static mesh"), ELogVerbosity::Error)
1239   Возвращает FMeshNaniteSettings()
```

<a id="sym-1103811"></a>

## UStaticMeshEditorSubsystem::SetNaniteSettings

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorSubsystem.cpp, строка 1243 · function

```
void UStaticMeshEditorSubsystem::SetNaniteSettings(UStaticMesh * StaticMesh,FMeshNaniteSettings NaniteSettings,bool bApplyChanges)
```

AST · строки 1243–1274

```
1245 Если (!StaticMesh)
1247   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot call SetNaniteSettings without a static mesh"), ELogVerbosity::Error)
1248   Завершает вызов без значения
1252 Объявляет — UAssetEditorSubsystem* AssetEditorSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>();
1253 Объявляет — bool bStaticMeshIsEdited = false;
1254 Если (AssetEditorSubsystem->FindEditorForAsset(StaticMesh, false))
1256   Вызывает AssetEditorSubsystem->CloseAllEditorsForAsset(StaticMesh)
1257   Записывает в bStaticMeshIsEdited значение true
1260 Вызывает StaticMesh->Modify()
1261 Вызывает StaticMesh->SetNaniteSettings(NaniteSettings)
1263 Если (bApplyChanges)
1266   Вызывает StaticMesh->PostEditChange()
1269   Если (bStaticMeshIsEdited)
1271     Вызывает AssetEditorSubsystem->OpenEditorForAsset(StaticMesh)
```

<a id="sym-1103812"></a>

## UStaticMeshEditorSubsystem::AddSimpleCollisionsWithNotification

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorSubsystem.cpp, строка 1276 · function

```
int32 UStaticMeshEditorSubsystem::AddSimpleCollisionsWithNotification(UStaticMesh * StaticMesh,const EScriptCollisionShapeType ShapeType,bool bApplyChanges)
```

AST · строки 1276–1396

```
1278 Объявляет — TGuardValue<bool> UnattendedScriptGuard(GIsRunningUnattendedScript, true);
1280 Если (StaticMesh == nullptr)
1282   Вызывает UE_LOGF(LogStaticMeshEditorSubsystem, Error, "AddSimpleCollisions: The StaticMesh is null.")
1283   Возвращает INDEX_NONE
1286 Если (!EditorScriptingHelpers::CheckIfInEditorAndPIE())
1288   Возвращает INDEX_NONE
1292 Объявляет — UAssetEditorSubsystem* AssetEditorSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>();
1293 Объявляет — bool bStaticMeshIsEdited = false;
1294 Если (AssetEditorSubsystem->FindEditorForAsset(StaticMesh, false))
1296   Вызывает AssetEditorSubsystem->CloseAllEditorsForAsset(StaticMesh)
1297   Записывает в bStaticMeshIsEdited значение true
1300 Объявляет — int32 PrimIndex = INDEX_NONE;
1302 Выбор ветви — switch (ShapeType)
1304   Ветка EScriptCollisionShapeType::Box
1306     Записывает в PrimIndex значение GenerateBoxAsSimpleCollision(StaticMesh)
1307     Если (PrimIndex != INDEX_NONE)
1309       Записывает в StaticMesh->GetBodySetup()->AggGeom.BoxElems[PrimIndex].bIsGenerated значение true
1311     Выходит из ближайшего цикла или switch — break;
1313   Ветка EScriptCollisionShapeType::Sphere
1315     Записывает в PrimIndex значение GenerateSphereAsSimpleCollision(StaticMesh)
1316     Если (PrimIndex != INDEX_NONE)
1318       Записывает в StaticMesh->GetBodySetup()->AggGeom.SphereElems[PrimIndex].bIsGenerated значение true
1320     Выходит из ближайшего цикла или switch — break;
1322   Ветка EScriptCollisionShapeType::Capsule
1324     Записывает в PrimIndex значение GenerateSphylAsSimpleCollision(StaticMesh)
1325     Если (PrimIndex != INDEX_NONE)
1327       Записывает в StaticMesh->GetBodySetup()->AggGeom.SphylElems[PrimIndex].bIsGenerated значение true
1329     Выходит из ближайшего цикла или switch — break;
1331   Ветка EScriptCollisionShapeType::NDOP10_X
1333     Объявляет — TArray<FVector> DirArray(KDopDir10X, 10);
1334     Записывает в PrimIndex значение GenerateKDopAsSimpleCollision(StaticMesh, DirArray)
1335     Если (PrimIndex != INDEX_NONE)
1337       Записывает в StaticMesh->GetBodySetup()->AggGeom.ConvexElems[PrimIndex].bIsGenerated значение true
1339     Выходит из ближайшего цикла или switch — break;
1341   Ветка EScriptCollisionShapeType::NDOP10_Y
1343     Объявляет — TArray<FVector> DirArray(KDopDir10Y, 10);
1344     Записывает в PrimIndex значение GenerateKDopAsSimpleCollision(StaticMesh, DirArray)
1345     Если (PrimIndex != INDEX_NONE)
1347       Записывает в StaticMesh->GetBodySetup()->AggGeom.ConvexElems[PrimIndex].bIsGenerated значение true
1349     Выходит из ближайшего цикла или switch — break;
1351   Ветка EScriptCollisionShapeType::NDOP10_Z
1353     Объявляет — TArray<FVector> DirArray(KDopDir10Z, 10);
1354     Записывает в PrimIndex значение GenerateKDopAsSimpleCollision(StaticMesh, DirArray)
1355     Если (PrimIndex != INDEX_NONE)
1357       Записывает в StaticMesh->GetBodySetup()->AggGeom.ConvexElems[PrimIndex].bIsGenerated значение true
1359     Выходит из ближайшего цикла или switch — break;
1361   Ветка EScriptCollisionShapeType::NDOP18
1363     Объявляет — TArray<FVector> DirArray(KDopDir18, 18);
1364     Записывает в PrimIndex значение GenerateKDopAsSimpleCollision(StaticMesh, DirArray)
1365     Если (PrimIndex != INDEX_NONE)
1367       Записывает в StaticMesh->GetBodySetup()->AggGeom.ConvexElems[PrimIndex].bIsGenerated значение true
1369     Выходит из ближайшего цикла или switch — break;
1371   Ветка EScriptCollisionShapeType::NDOP26
1373     Объявляет — TArray<FVector> DirArray(KDopDir26, 26);
1374     Записывает в PrimIndex значение GenerateKDopAsSimpleCollision(StaticMesh, DirArray)
1375     Если (PrimIndex != INDEX_NONE)
1377       Записывает в StaticMesh->GetBodySetup()->AggGeom.ConvexElems[PrimIndex].bIsGenerated значение true
1379     Выходит из ближайшего цикла или switch — break;
1383 Если (bApplyChanges)
1386   Вызывает StaticMesh->PostEditChange()
1389   Если (bStaticMeshIsEdited)
1391     Вызывает AssetEditorSubsystem->OpenEditorForAsset(StaticMesh)
1395 Возвращает PrimIndex
```

<a id="sym-1103813"></a>

## UStaticMeshEditorSubsystem::GetSimpleCollisionCount

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorSubsystem.cpp, строка 1398 · function

```
int32 UStaticMeshEditorSubsystem::GetSimpleCollisionCount(const UStaticMesh * StaticMesh)
```

AST · строки 1398–1424

```
1400 Объявляет — TGuardValue<bool> UnattendedScriptGuard(GIsRunningUnattendedScript, true);
1402 Если (StaticMesh == nullptr)
1404   Вызывает UE_LOGF(LogStaticMeshEditorSubsystem, Error, "GetSimpleCollisionCount: The StaticMesh is null.")
1405   Возвращает -1
1408 Если (!EditorScriptingHelpers::CheckIfInEditorAndPIE())
1410   Возвращает -1
1413 Объявляет — UBodySetup* BodySetup = StaticMesh->GetBodySetup();
1414 Если (BodySetup == nullptr)
1416   Возвращает 0
1419 Объявляет — int32 Count = BodySetup->AggGeom.BoxElems.Num();
1420 Обновляет Count операцией += с BodySetup->AggGeom.SphereElems.Num()
1421 Обновляет Count операцией += с BodySetup->AggGeom.SphylElems.Num()
1423 Возвращает Count
```

<a id="sym-1103814"></a>

## UStaticMeshEditorSubsystem::GetCollisionComplexity

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorSubsystem.cpp, строка 1426 · function

```
TEnumAsByte<ECollisionTraceFlag> UStaticMeshEditorSubsystem::GetCollisionComplexity(const UStaticMesh * StaticMesh)
```

AST · строки 1426–1447

```
1428 Объявляет — TGuardValue<bool> UnattendedScriptGuard(GIsRunningUnattendedScript, true);
1430 Если (StaticMesh == nullptr)
1432   Вызывает UE_LOGF(LogStaticMeshEditorSubsystem, Error, "GetCollisionComplexity: The StaticMesh is null.")
1433   Возвращает ECollisionTraceFlag::CTF_UseDefault
1436 Если (!EditorScriptingHelpers::CheckIfInEditorAndPIE())
1438   Возвращает ECollisionTraceFlag::CTF_UseDefault
1441 Если (StaticMesh->GetBodySetup())
1443   Возвращает StaticMesh->GetBodySetup()->CollisionTraceFlag
1446 Возвращает ECollisionTraceFlag::CTF_UseDefault
```

<a id="sym-1103815"></a>

## UStaticMeshEditorSubsystem::GetConvexCollisionCount

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorSubsystem.cpp, строка 1449 · function

```
int32 UStaticMeshEditorSubsystem::GetConvexCollisionCount(const UStaticMesh * StaticMesh)
```

AST · строки 1449–1471

```
1451 Объявляет — TGuardValue<bool> UnattendedScriptGuard(GIsRunningUnattendedScript, true);
1453 Если (StaticMesh == nullptr)
1455   Вызывает UE_LOGF(LogStaticMeshEditorSubsystem, Error, "GetConvexCollisionCount: The StaticMesh is null.")
1456   Возвращает -1
1459 Если (!EditorScriptingHelpers::CheckIfInEditorAndPIE())
1461   Возвращает -1
1464 Объявляет — UBodySetup* BodySetup = StaticMesh->GetBodySetup();
1465 Если (BodySetup == nullptr)
1467   Возвращает 0
1470 Возвращает BodySetup->AggGeom.ConvexElems.Num()
```

<a id="sym-1103816"></a>

## UStaticMeshEditorSubsystem::BulkSetConvexDecompositionCollisionsWithNotification

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorSubsystem.cpp, строка 1473 · function

```
bool UStaticMeshEditorSubsystem::BulkSetConvexDecompositionCollisionsWithNotification(const TArray<UStaticMesh * > & InStaticMeshes,int32 HullCount,int32 MaxHullVerts,int32 HullPrecision,bool bApplyChanges)
```

AST с фрагментами · строки 1473–1589

```
1475 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UStaticMeshEditorSubsystem::SetConvexDecompositionCollisionsWithNotification)
1477 Объявляет — TGuardValue<bool> UnattendedScriptGuard(GIsRunningUnattendedScript, true);
1479 Если (!EditorScriptingHelpers::CheckIfInEditorAndPIE())
1481   Возвращает false
1484 Объявляет — TArray<UStaticMesh*> StaticMeshes(InStaticMeshes);
1485 Вызывает StaticMeshes.RemoveAll([](const UStaticMesh* StaticMesh) { return StaticMesh == nullptr || !StaticMesh->IsMeshDescriptionValid(0); })
1487 Если (StaticMeshes.Num() == 0)
1489   Вызывает UE_LOGF(LogStaticMeshEditorSubsystem, Error, "SetConvexDecompositionCollisions: The StaticMesh is null.")
1490   Возвращает false
1493 Если (HullCount < 0 || HullPrecision < 0)
1495   Вызывает UE_LOGF(LogStaticMeshEditorSubsystem, Error, "SetConvexDecompositionCollisions: Parameters HullCount and HullPrecision must be positive.")
1496   Возвращает false
1499 Если (Algo::AnyOf(StaticMeshes, [](const UStaticMesh* StaticMesh) { return StaticMesh->GetRenderData() == nullptr; }))
1501   Вызывает UStaticMesh::BatchBuild(StaticMeshes)
1504 Вызывает Algo::SortBy( StaticMeshes, [](const UStaticMesh* StaticMesh) { return StaticMesh->GetRenderData()->LODResources[0].VertexBuffers.StaticMeshVertexBuffer.GetNumVertices(); }, TGreater<>() )
1511 Объявляет — UAssetEditorSubsystem* AssetEditorSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>();
1513 Объявляет — TSet<UStaticMesh*> EditedStaticMeshes;
1514 Перебор — for (UStaticMesh* StaticMesh : StaticMeshes)
1516   Если (AssetEditorSubsystem->FindEditorForAsset(StaticMesh, false))
1518     Вызывает AssetEditorSubsystem->CloseAllEditorsForAsset(StaticMesh)
1519     Вызывает EditedStaticMeshes.Add(StaticMesh)
1522   Если (StaticMesh->GetBodySetup())
1524     Если (bApplyChanges)
1526       Вызывает StaticMesh->GetBodySetup()->Modify()
1530     Вызывает StaticMesh->GetBodySetup()->RemoveSimpleCollision()
1534 Объявляет — TArray<bool> bResults;
1535 Вызывает bResults.SetNumZeroed(StaticMeshes.Num())
1537 Объявляет — TAtomic<uint32> Processed(0);
1538 Объявляет — TFuture<void> Result = Async( EAsyncExecution::ThreadPool, [&Processed, &bResults, &StaticMeshes, HullCount, MaxHullVerts, HullPrecision]() { ParallelFor( StaticMeshes.Num(), [&Processed, &bResults, &StaticMeshes, HullCount, MaxHullVerts, HullPrecision](int32 Index) { bResults[Index] = InternalEditorMeshLibrary::GenerateConvexCollision(StaticMeshes[Index], HullCount, MaxHullVerts, HullPrecision); Processed++; }, EParallelForFlags::Unbalanced ); } );
1555 Объявляет — uint32 LastProcessed = 0;
1556 Объявляет — const FText ProgressText = LOCTEXT("ComputingConvexCollision", "Computing convex collision for static mesh {0}/{1} ...");
1557 Объявляет — FScopedSlowTask Progress(static_cast<float>(StaticMeshes.Num()), FText::Format(ProgressText, LastProcessed, StaticMeshes.Num()));
1558 Вызывает Progress.MakeDialog()
1560 Цикл с условием — while (!Result.WaitFor(FTimespan::FromMilliseconds(33.0)))
1562   Объявляет — uint32 LocalProcessed = Processed.Load(EMemoryOrder::Relaxed);
1563   Вызывает Progress.EnterProgressFrame(static_cast<float>(LocalProcessed - LastProcessed), FText::Format(ProgressText, LocalProcessed, StaticMeshes.Num()))
1564   Записывает в LastProcessed значение LocalProcessed
1568 Вызывает RefreshCollisionChanges(StaticMeshes)
1570 Если (bApplyChanges)
1572   Перебор — for (UStaticMesh* StaticMesh : StaticMeshes)
1575     Вызывает StaticMesh->MarkPackageDirty()
1578     Вызывает StaticMesh->PostEditChange()
1583 Перебор — for (UStaticMesh* StaticMesh : EditedStaticMeshes)
1585   Вызывает AssetEditorSubsystem->OpenEditorForAsset(StaticMesh)
1588 Возвращает Algo::AllOf(bResults)
```

<a id="sym-1103817"></a>

## UStaticMeshEditorSubsystem::BulkSetConvexDecompositionCollisionsWithNotification::__anon2968aaac0202

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorSubsystem.cpp, строка 1485 · function

```
UStaticMeshEditorSubsystem::BulkSetConvexDecompositionCollisionsWithNotification::__anon2968aaac0202(const UStaticMesh* StaticMesh)
```

Лямбда AST · строки 1485–1485

```
1485 Захват лямбды — []
1485 Возвращает StaticMesh == nullptr || !StaticMesh->IsMeshDescriptionValid(0)
```

<a id="sym-1103818"></a>

## UStaticMeshEditorSubsystem::BulkSetConvexDecompositionCollisionsWithNotification::__anon2968aaac0302

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorSubsystem.cpp, строка 1499 · function

```
UStaticMeshEditorSubsystem::BulkSetConvexDecompositionCollisionsWithNotification::__anon2968aaac0302(const UStaticMesh* StaticMesh)
```

Лямбда AST · строки 1499–1499

```
1499 Захват лямбды — []
1499 Возвращает StaticMesh->GetRenderData() == nullptr
```

<a id="sym-1103819"></a>

## UStaticMeshEditorSubsystem::BulkSetConvexDecompositionCollisionsWithNotification::__anon2968aaac0402

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorSubsystem.cpp, строка 1506 · function

```
UStaticMeshEditorSubsystem::BulkSetConvexDecompositionCollisionsWithNotification::__anon2968aaac0402(const UStaticMesh* StaticMesh)
```

Лямбда AST · строки 1506–1506

```
1506 Захват лямбды — []
1506 Возвращает StaticMesh->GetRenderData()->LODResources[0].VertexBuffers.StaticMeshVertexBuffer.GetNumVertices()
```

<a id="sym-1103820"></a>

## UStaticMeshEditorSubsystem::BulkSetConvexDecompositionCollisionsWithNotification::__anon2968aaac0502

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorSubsystem.cpp, строка 1542 · function

```
UStaticMeshEditorSubsystem::BulkSetConvexDecompositionCollisionsWithNotification::__anon2968aaac0502()
```

Лямбда AST · строки 1542–1552

```
1541 Захват лямбды — [&Processed, &bResults, &StaticMeshes, HullCount, MaxHullVerts, HullPrecision]
1543 Вызывает ParallelFor( StaticMeshes.Num(), [&Processed, &bResults, &StaticMeshes, HullCount, MaxHullVerts, HullPrecision](int32 Index) { bResults[Index] = InternalEditorMeshLibrary::GenerateConvexCollision(StaticMeshes[Index], HullCount, MaxHullVerts, HullPrecision); Processed++; }, EParallelForFlags::Unbalanced )
```

<a id="sym-1103821"></a>

## UStaticMeshEditorSubsystem::BulkSetConvexDecompositionCollisionsWithNotification::__anon2968aaac0502::__anon2968aaac0602

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorSubsystem.cpp, строка 1546 · function

```
UStaticMeshEditorSubsystem::BulkSetConvexDecompositionCollisionsWithNotification::__anon2968aaac0502::__anon2968aaac0602(int32 Index)
```

Лямбда AST · строки 1546–1549

```
1545 Захват лямбды — [&Processed, &bResults, &StaticMeshes, HullCount, MaxHullVerts, HullPrecision]
1547 Записывает в bResults[Index] значение InternalEditorMeshLibrary::GenerateConvexCollision(StaticMeshes[Index], HullCount, MaxHullVerts, HullPrecision)
1548 Операция — Processed++
```

<a id="sym-1103822"></a>

## UStaticMeshEditorSubsystem::SetConvexDecompositionCollisionsWithNotification

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorSubsystem.cpp, строка 1591 · function

```
bool UStaticMeshEditorSubsystem::SetConvexDecompositionCollisionsWithNotification(UStaticMesh * StaticMesh,int32 HullCount,int32 MaxHullVerts,int32 HullPrecision,bool bApplyChanges)
```

Возвращает результат BulkSetConvexDecompositionCollisionsWithNotification с аргументами { StaticMesh }, HullCount, MaxHullVerts, HullPrecision, bApplyChanges. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1591–1594

```
1593 Возвращает BulkSetConvexDecompositionCollisionsWithNotification({ StaticMesh }, HullCount, MaxHullVerts, HullPrecision, bApplyChanges)
```

<a id="sym-1103823"></a>

## UStaticMeshEditorSubsystem::RemoveCollisionsWithNotification

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorSubsystem.cpp, строка 1596 · function

```
bool UStaticMeshEditorSubsystem::RemoveCollisionsWithNotification(UStaticMesh * StaticMesh,bool bApplyChanges)
```

AST · строки 1596–1650

```
1598 Объявляет — TGuardValue<bool> UnattendedScriptGuard(GIsRunningUnattendedScript, true);
1600 Если (!EditorScriptingHelpers::CheckIfInEditorAndPIE())
1602   Возвращает false
1605 Если (StaticMesh == nullptr)
1607   Вызывает UE_LOGF(LogStaticMeshEditorSubsystem, Error, "RemoveCollisions: The StaticMesh is null.")
1608   Возвращает false
1611 Если (StaticMesh->GetBodySetup() == nullptr)
1613   Вызывает UE_LOGF(LogStaticMeshEditorSubsystem, Log, "RemoveCollisions: No collision set up. Nothing to do.")
1614   Возвращает true
1618 Объявляет — UAssetEditorSubsystem* AssetEditorSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>();
1619 Объявляет — bool bStaticMeshIsEdited = false;
1620 Если (AssetEditorSubsystem->FindEditorForAsset(StaticMesh, false))
1622   Вызывает AssetEditorSubsystem->CloseAllEditorsForAsset(StaticMesh)
1623   Записывает в bStaticMeshIsEdited значение true
1626 Если (bApplyChanges)
1628   Вызывает StaticMesh->GetBodySetup()->Modify()
1632 Вызывает StaticMesh->GetBodySetup()->RemoveSimpleCollision()
1635 Вызывает RefreshCollisionChange(*StaticMesh)
1637 Если (bApplyChanges)
1640   Вызывает StaticMesh->PostEditChange()
1643   Если (bStaticMeshIsEdited)
1645     Вызывает AssetEditorSubsystem->OpenEditorForAsset(StaticMesh)
1649 Возвращает true
```

<a id="sym-1103824"></a>

## UStaticMeshEditorSubsystem::CanModifyStaticMeshSection

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorSubsystem.cpp, строка 1652 · function

```
bool UStaticMeshEditorSubsystem::CanModifyStaticMeshSection(const UStaticMesh * StaticMesh,int32 LODIndex,int32 SectionIndex,const FString & LogFunctionName)
```

AST · строки 1652–1678

```
1654 Если (!EditorScriptingHelpers::CheckIfInEditorAndPIE())
1656   Возвращает false
1659 Если (StaticMesh == nullptr)
1661   Вызывает UE_LOGF(LogStaticMeshEditorSubsystem, Error, "%ls: The StaticMesh is null.", *LogFunctionName)
1662   Возвращает false
1665 Если (LODIndex >= StaticMesh->GetNumLODs())
1667   Вызывает UE_LOGF(LogStaticMeshEditorSubsystem, Error, "%ls: Invalid LOD index %d (of %d).", *LogFunctionName, LODIndex, StaticMesh->GetNumLODs())
1668   Возвращает false
1671 Если (SectionIndex >= StaticMesh->GetNumSections(LODIndex))
1673   Вызывает UE_LOGF(LogStaticMeshEditorSubsystem, Error, "%ls: Invalid section index %d (of %d).", *LogFunctionName, SectionIndex, StaticMesh->GetNumSections(LODIndex))
1674   Возвращает false
1677 Возвращает true
```

<a id="sym-1103825"></a>

## UStaticMeshEditorSubsystem::EnableSectionCastShadow

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorSubsystem.cpp, строка 1680 · function

```
void UStaticMeshEditorSubsystem::EnableSectionCastShadow(UStaticMesh * StaticMesh,bool bCastShadow,int32 LODIndex,int32 SectionIndex)
```

AST · строки 1680–1696

```
1682 Объявляет — TGuardValue<bool> UnattendedScriptGuard(GIsRunningUnattendedScript, true);
1684 Если (CanModifyStaticMeshSection(StaticMesh, LODIndex, SectionIndex, "EnableSectionCastShadow"))
1686   Вызывает StaticMesh->Modify()
1688   Объявляет — FMeshSectionInfo SectionInfo = StaticMesh->GetSectionInfoMap().Get(LODIndex, SectionIndex);
1690   Записывает в SectionInfo.bCastShadow значение bCastShadow
1692   Вызывает StaticMesh->GetSectionInfoMap().Set(LODIndex, SectionIndex, SectionInfo)
1694   Вызывает StaticMesh->PostEditChange()
```

<a id="sym-1103826"></a>

## UStaticMeshEditorSubsystem::IsSectionCastShadowEnabled

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorSubsystem.cpp, строка 1698 · function

```
bool UStaticMeshEditorSubsystem::IsSectionCastShadowEnabled(const UStaticMesh * StaticMesh,int32 LODIndex,int32 SectionIndex)
```

AST · строки 1698–1709

```
1700 Объявляет — TGuardValue<bool> UnattendedScriptGuard(GIsRunningUnattendedScript, true);
1702 Если (CanModifyStaticMeshSection(StaticMesh, LODIndex, SectionIndex, "IsSectionCastShadowEnabled"))
1704   Объявляет — FMeshSectionInfo SectionInfo = StaticMesh->GetSectionInfoMap().Get(LODIndex, SectionIndex);
1705   Возвращает SectionInfo.bCastShadow
1708 Возвращает false
```

<a id="sym-1103827"></a>

## UStaticMeshEditorSubsystem::EnableSectionCollision

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorSubsystem.cpp, строка 1711 · function

```
void UStaticMeshEditorSubsystem::EnableSectionCollision(UStaticMesh * StaticMesh,bool bCollisionEnabled,int32 LODIndex,int32 SectionIndex)
```

AST · строки 1711–1727

```
1713 Объявляет — TGuardValue<bool> UnattendedScriptGuard(GIsRunningUnattendedScript, true);
1715 Если (CanModifyStaticMeshSection(StaticMesh, LODIndex, SectionIndex, "EnableSectionCollision"))
1717   Вызывает StaticMesh->Modify()
1719   Объявляет — FMeshSectionInfo SectionInfo = StaticMesh->GetSectionInfoMap().Get(LODIndex, SectionIndex);
1721   Записывает в SectionInfo.bEnableCollision значение bCollisionEnabled
1723   Вызывает StaticMesh->GetSectionInfoMap().Set(LODIndex, SectionIndex, SectionInfo)
1725   Вызывает StaticMesh->PostEditChange()
```

<a id="sym-1103828"></a>

## UStaticMeshEditorSubsystem::IsSectionCollisionEnabled

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorSubsystem.cpp, строка 1729 · function

```
bool UStaticMeshEditorSubsystem::IsSectionCollisionEnabled(const UStaticMesh * StaticMesh,int32 LODIndex,int32 SectionIndex)
```

AST · строки 1729–1739

```
1731 Объявляет — TGuardValue<bool> UnattendedScriptGuard(GIsRunningUnattendedScript, true);
1733 Если (CanModifyStaticMeshSection(StaticMesh, LODIndex, SectionIndex, "IsSectionCollisionEnabled"))
1735   Объявляет — FMeshSectionInfo SectionInfo = StaticMesh->GetSectionInfoMap().Get(LODIndex, SectionIndex);
1736   Возвращает SectionInfo.bEnableCollision
1738 Возвращает false
```

<a id="sym-1103829"></a>

## UStaticMeshEditorSubsystem::EnableSectionVisibleInRayTracing

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorSubsystem.cpp, строка 1741 · function

```
void UStaticMeshEditorSubsystem::EnableSectionVisibleInRayTracing(UStaticMesh * StaticMesh,bool bVisibleInRayTracing,int32 LODIndex,int32 SectionIndex)
```

AST · строки 1741–1757

```
1743 Объявляет — TGuardValue<bool> UnattendedScriptGuard(GIsRunningUnattendedScript, true);
1745 Если (CanModifyStaticMeshSection(StaticMesh, LODIndex, SectionIndex, "EnableSectionVisibleInRayTracing"))
1747   Вызывает StaticMesh->Modify()
1749   Объявляет — FMeshSectionInfo SectionInfo = StaticMesh->GetSectionInfoMap().Get(LODIndex, SectionIndex);
1751   Записывает в SectionInfo.bVisibleInRayTracing значение bVisibleInRayTracing
1753   Вызывает StaticMesh->GetSectionInfoMap().Set(LODIndex, SectionIndex, SectionInfo)
1755   Вызывает StaticMesh->PostEditChange()
```

<a id="sym-1103830"></a>

## UStaticMeshEditorSubsystem::IsSectionVisibleInRayTracingEnabled

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorSubsystem.cpp, строка 1759 · function

```
bool UStaticMeshEditorSubsystem::IsSectionVisibleInRayTracingEnabled(const UStaticMesh * StaticMesh,int32 LODIndex,int32 SectionIndex)
```

AST · строки 1759–1769

```
1761 Объявляет — TGuardValue<bool> UnattendedScriptGuard(GIsRunningUnattendedScript, true);
1763 Если (CanModifyStaticMeshSection(StaticMesh, LODIndex, SectionIndex, "IsSectionVisibleInRayTracingEnabled"))
1765   Объявляет — FMeshSectionInfo SectionInfo = StaticMesh->GetSectionInfoMap().Get(LODIndex, SectionIndex);
1766   Возвращает SectionInfo.bVisibleInRayTracing
1768 Возвращает false
```

<a id="sym-1103831"></a>

## UStaticMeshEditorSubsystem::EnableSectionAffectDistanceFieldLighting

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorSubsystem.cpp, строка 1771 · function

```
void UStaticMeshEditorSubsystem::EnableSectionAffectDistanceFieldLighting(UStaticMesh * StaticMesh,bool bAffectDistanceFieldLighting,int32 LODIndex,int32 SectionIndex)
```

AST · строки 1771–1787

```
1773 Объявляет — TGuardValue<bool> UnattendedScriptGuard(GIsRunningUnattendedScript, true);
1775 Если (CanModifyStaticMeshSection(StaticMesh, LODIndex, SectionIndex, "EnableSectionAffectDistanceFieldLighting"))
1777   Вызывает StaticMesh->Modify()
1779   Объявляет — FMeshSectionInfo SectionInfo = StaticMesh->GetSectionInfoMap().Get(LODIndex, SectionIndex);
1781   Записывает в SectionInfo.bAffectDistanceFieldLighting значение bAffectDistanceFieldLighting
1783   Вызывает StaticMesh->GetSectionInfoMap().Set(LODIndex, SectionIndex, SectionInfo)
1785   Вызывает StaticMesh->PostEditChange()
```

<a id="sym-1103832"></a>

## UStaticMeshEditorSubsystem::IsSectionAffectDistanceFieldLightingEnabled

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorSubsystem.cpp, строка 1789 · function

```
bool UStaticMeshEditorSubsystem::IsSectionAffectDistanceFieldLightingEnabled(const UStaticMesh * StaticMesh,int32 LODIndex,int32 SectionIndex)
```

AST · строки 1789–1799

```
1791 Объявляет — TGuardValue<bool> UnattendedScriptGuard(GIsRunningUnattendedScript, true);
1793 Если (CanModifyStaticMeshSection(StaticMesh, LODIndex, SectionIndex, "IsSectionAffectDistanceFieldLightingEnabled"))
1795   Объявляет — FMeshSectionInfo SectionInfo = StaticMesh->GetSectionInfoMap().Get(LODIndex, SectionIndex);
1796   Возвращает SectionInfo.bAffectDistanceFieldLighting
1798 Возвращает false
```

<a id="sym-1103833"></a>

## UStaticMeshEditorSubsystem::EnableSectionForceOpaque

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorSubsystem.cpp, строка 1801 · function

```
void UStaticMeshEditorSubsystem::EnableSectionForceOpaque(UStaticMesh * StaticMesh,bool bForceOpaque,int32 LODIndex,int32 SectionIndex)
```

AST · строки 1801–1817

```
1803 Объявляет — TGuardValue<bool> UnattendedScriptGuard(GIsRunningUnattendedScript, true);
1805 Если (CanModifyStaticMeshSection(StaticMesh, LODIndex, SectionIndex, "EnableSectionForceOpaque"))
1807   Вызывает StaticMesh->Modify()
1809   Объявляет — FMeshSectionInfo SectionInfo = StaticMesh->GetSectionInfoMap().Get(LODIndex, SectionIndex);
1811   Записывает в SectionInfo.bForceOpaque значение bForceOpaque
1813   Вызывает StaticMesh->GetSectionInfoMap().Set(LODIndex, SectionIndex, SectionInfo)
1815   Вызывает StaticMesh->PostEditChange()
```

<a id="sym-1103834"></a>

## UStaticMeshEditorSubsystem::IsSectionForceOpaqueEnabled

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorSubsystem.cpp, строка 1819 · function

```
bool UStaticMeshEditorSubsystem::IsSectionForceOpaqueEnabled(const UStaticMesh * StaticMesh,int32 LODIndex,int32 SectionIndex)
```

AST · строки 1819–1829

```
1821 Объявляет — TGuardValue<bool> UnattendedScriptGuard(GIsRunningUnattendedScript, true);
1823 Если (CanModifyStaticMeshSection(StaticMesh, LODIndex, SectionIndex, "IsSectionForceOpaqueEnabled"))
1825   Объявляет — FMeshSectionInfo SectionInfo = StaticMesh->GetSectionInfoMap().Get(LODIndex, SectionIndex);
1826   Возвращает SectionInfo.bForceOpaque
1828 Возвращает false
```

<a id="sym-1103835"></a>

## UStaticMeshEditorSubsystem::SetLODMaterialSlot

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorSubsystem.cpp, строка 1831 · function

```
void UStaticMeshEditorSubsystem::SetLODMaterialSlot(UStaticMesh * StaticMesh,int32 MaterialSlotIndex,int32 LODIndex,int32 SectionIndex)
```

AST · строки 1831–1873

```
1833 Объявляет — TGuardValue<bool> UnattendedScriptGuard(GIsRunningUnattendedScript, true);
1835 Если (!EditorScriptingHelpers::CheckIfInEditorAndPIE())
1837   Завершает вызов без значения
1840 Если (StaticMesh == nullptr)
1842   Вызывает UE_LOGF(LogStaticMeshEditorSubsystem, Error, "SetLODMaterialSlot: The StaticMesh is null.")
1843   Завершает вызов без значения
1846 Если (LODIndex >= StaticMesh->GetNumLODs())
1848   Вызывает UE_LOGF(LogStaticMeshEditorSubsystem, Error, "SetLODMaterialSlot: Invalid LOD index %d (of %d).", LODIndex, StaticMesh->GetNumLODs())
1849   Завершает вызов без значения
1852 Если (SectionIndex >= StaticMesh->GetNumSections(LODIndex))
1854   Вызывает UE_LOGF(LogStaticMeshEditorSubsystem, Error, "SetLODMaterialSlot: Invalid section index %d (of %d).", SectionIndex, StaticMesh->GetNumSections(LODIndex))
1855   Завершает вызов без значения
1858 Если (MaterialSlotIndex >= StaticMesh->GetStaticMaterials().Num())
1860   Вызывает UE_LOGF(LogStaticMeshEditorSubsystem, Error, "SetLODMaterialSlot: Invalid slot index %d (of %d).", MaterialSlotIndex, StaticMesh->GetStaticMaterials().Num())
1861   Завершает вызов без значения
1864 Вызывает StaticMesh->Modify()
1866 Объявляет — FMeshSectionInfo SectionInfo = StaticMesh->GetSectionInfoMap().Get(LODIndex, SectionIndex);
1868 Записывает в SectionInfo.MaterialIndex значение MaterialSlotIndex
1870 Вызывает StaticMesh->GetSectionInfoMap().Set(LODIndex, SectionIndex, SectionInfo)
1872 Вызывает StaticMesh->PostEditChange()
```

<a id="sym-1103836"></a>

## UStaticMeshEditorSubsystem::GetLODMaterialSlot

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorSubsystem.cpp, строка 1877 · function

```
int32 UStaticMeshEditorSubsystem::GetLODMaterialSlot(const UStaticMesh * StaticMesh,int32 LODIndex,int32 SectionIndex)
```

AST · строки 1877–1905

```
1879 Объявляет — TGuardValue<bool> UnattendedScriptGuard( GIsRunningUnattendedScript, true );
1881 Если ( !EditorScriptingHelpers::CheckIfInEditorAndPIE() )
1883   Возвращает INDEX_NONE
1886 Если ( StaticMesh == nullptr )
1888   Вызывает UE_LOGF( LogStaticMeshEditorSubsystem, Error, "GetLODMaterialSlot: The StaticMesh is null." )
1889   Возвращает INDEX_NONE
1892 Если ( LODIndex >= StaticMesh->GetNumLODs() )
1894   Вызывает UE_LOGF( LogStaticMeshEditorSubsystem, Error, "GetLODMaterialSlot: Invalid LOD index %d (of %d).", LODIndex, StaticMesh->GetNumLODs() )
1895   Возвращает INDEX_NONE
1898 Если ( SectionIndex >= StaticMesh->GetNumSections( LODIndex ) )
1900   Вызывает UE_LOGF( LogStaticMeshEditorSubsystem, Error, "GetLODMaterialSlot: Invalid section index %d (of %d).", SectionIndex, StaticMesh->GetNumSections( LODIndex ) )
1901   Возвращает INDEX_NONE
1904 Возвращает StaticMesh->GetSectionInfoMap().Get( LODIndex, SectionIndex ).MaterialIndex
```

<a id="sym-1103837"></a>

## UStaticMeshEditorSubsystem::HasVertexColors

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorSubsystem.cpp, строка 1907 · function

```
bool UStaticMeshEditorSubsystem::HasVertexColors(const UStaticMesh * StaticMesh)
```

AST · строки 1907–1942

```
1909 Объявляет — TGuardValue<bool> UnattendedScriptGuard(GIsRunningUnattendedScript, true);
1911 Если (!EditorScriptingHelpers::CheckIfInEditorAndPIE())
1913   Возвращает false
1916 Если (StaticMesh == nullptr)
1918   Вызывает UE_LOGF(LogStaticMeshEditorSubsystem, Error, "HasVertexColors: The StaticMesh is null.")
1919   Возвращает false
1922 Цикл — for (int32 LodIndex = 0; LodIndex < StaticMesh->GetNumSourceModels(); ++LodIndex)
1924   Объявляет — const FMeshDescription* MeshDescription = StaticMesh->GetMeshDescription(LodIndex);
1925   Объявляет — FStaticMeshConstAttributes Attributes(*MeshDescription);
1926   Объявляет — TVertexInstanceAttributesConstRef<FVector4f> VertexInstanceColors = Attributes.GetVertexInstanceColors();
1927   Если (!VertexInstanceColors.IsValid())
1929     Переходит к следующей итерации — continue;
1932   Перебор — for (const FVertexInstanceID VertexInstanceID : MeshDescription->VertexInstances().GetElementIDs())
1934     Объявляет — FLinearColor VertexInstanceColor(VertexInstanceColors[VertexInstanceID]);
1935     Если (VertexInstanceColor != FLinearColor::White)
1937       Возвращает true
1941 Возвращает false
```

<a id="sym-1103838"></a>

## UStaticMeshEditorSubsystem::HasInstanceVertexColors

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorSubsystem.cpp, строка 1944 · function

```
bool UStaticMeshEditorSubsystem::HasInstanceVertexColors(const UStaticMeshComponent * StaticMeshComponent)
```

AST · строки 1944–1968

```
1946 Объявляет — TGuardValue<bool> UnattendedScriptGuard(GIsRunningUnattendedScript, true);
1948 Если (!EditorScriptingHelpers::CheckIfInEditorAndPIE())
1950   Возвращает false
1953 Если (StaticMeshComponent == nullptr)
1955   Вызывает UE_LOGF(LogStaticMeshEditorSubsystem, Error, "HasInstanceVertexColors: The StaticMeshComponent is null.")
1956   Возвращает false
1959 Перебор — for (const FStaticMeshComponentLODInfo& CurrentLODInfo : StaticMeshComponent->LODData)
1961   Если (CurrentLODInfo.OverrideVertexColors != nullptr || CurrentLODInfo.PaintedVertices.Num() > 0)
1963     Возвращает true
1967 Возвращает false
```

<a id="sym-1103839"></a>

## UStaticMeshEditorSubsystem::SetGenerateLightmapUVs

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorSubsystem.cpp, строка 1970 · function

```
bool UStaticMeshEditorSubsystem::SetGenerateLightmapUVs(UStaticMesh * StaticMesh,bool bGenerateLightmapUVs)
```

AST · строки 1970–2015

```
1972 Объявляет — TGuardValue<bool> UnattendedScriptGuard(GIsRunningUnattendedScript, true);
1974 Если (!EditorScriptingHelpers::CheckIfInEditorAndPIE())
1976   Возвращает false
1979 Если (StaticMesh == nullptr)
1981   Вызывает UE_LOGF(LogStaticMeshEditorSubsystem, Error, "SetGenerateLightmapUVs: The StaticMesh is null.")
1982   Возвращает false
1985 Объявляет — bool AnySettingsToChange = false;
1986 Цикл — for (int32 LodIndex = 0; LodIndex < StaticMesh->GetNumSourceModels(); ++LodIndex)
1988   Объявляет — FStaticMeshSourceModel& SourceModel = StaticMesh->GetSourceModel(LodIndex);
1990   Если (StaticMesh->IsMeshDescriptionValid(LodIndex))
1992     Записывает в AnySettingsToChange значение (SourceModel.BuildSettings.bGenerateLightmapUVs != bGenerateLightmapUVs)
1994     Если (AnySettingsToChange)
1996       Выходит из ближайшего цикла или switch — break;
2001 Если (AnySettingsToChange)
2003   Вызывает StaticMesh->Modify()
2004   Цикл — for (int32 LodIndex = 0; LodIndex < StaticMesh->GetNumSourceModels(); LodIndex++)
2006     Записывает в StaticMesh->GetSourceModel(LodIndex).BuildSettings.bGenerateLightmapUVs значение bGenerateLightmapUVs
2009   Вызывает StaticMesh->Build()
2010   Вызывает StaticMesh->PostEditChange()
2011   Возвращает true
2014 Возвращает false
```

<a id="sym-1103840"></a>

## UStaticMeshEditorSubsystem::GetNumberVerts

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorSubsystem.cpp, строка 2017 · function

```
int32 UStaticMeshEditorSubsystem::GetNumberVerts(const UStaticMesh * StaticMesh,int32 LODIndex)
```

AST · строки 2017–2033

```
2019 Объявляет — TGuardValue<bool> UnattendedScriptGuard(GIsRunningUnattendedScript, true);
2021 Если (!EditorScriptingHelpers::CheckIfInEditorAndPIE())
2023   Возвращает 0
2026 Если (StaticMesh == nullptr)
2028   Вызывает UE_LOGF(LogStaticMeshEditorSubsystem, Error, "GetNumberVerts: The StaticMesh is null.")
2029   Возвращает 0
2032 Возвращает StaticMesh->GetNumVertices(LODIndex)
```

<a id="sym-1103841"></a>

## UStaticMeshEditorSubsystem::GetNumberMaterials

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorSubsystem.cpp, строка 2035 · function

```
int32 UStaticMeshEditorSubsystem::GetNumberMaterials(const UStaticMesh * StaticMesh)
```

AST · строки 2035–2051

```
2037 Объявляет — TGuardValue<bool> UnattendedScriptGuard(GIsRunningUnattendedScript, true);
2039 Если (!EditorScriptingHelpers::CheckIfInEditorAndPIE())
2041   Возвращает 0
2044 Если (StaticMesh == nullptr)
2046   Вызывает UE_LOGF(LogStaticMeshEditorSubsystem, Error, "GetNumberMaterials: The StaticMesh is null.")
2047   Возвращает 0
2050 Возвращает StaticMesh->GetStaticMaterials().Num()
```

<a id="sym-1103842"></a>

## UStaticMeshEditorSubsystem::SetAllowCPUAccess

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorSubsystem.cpp, строка 2053 · function

```
void UStaticMeshEditorSubsystem::SetAllowCPUAccess(UStaticMesh * StaticMesh,bool bAllowCPUAccess)
```

AST · строки 2053–2071

```
2055 Объявляет — TGuardValue<bool> UnattendedScriptGuard(GIsRunningUnattendedScript, true);
2057 Если (!EditorScriptingHelpers::CheckIfInEditorAndPIE())
2059   Завершает вызов без значения
2062 Если (StaticMesh == nullptr)
2064   Вызывает UE_LOGF(LogStaticMeshEditorSubsystem, Error, "SetAllowCPUAccess: The StaticMesh is null.")
2065   Завершает вызов без значения
2068 Вызывает StaticMesh->Modify()
2069 Записывает в StaticMesh->bAllowCPUAccess значение bAllowCPUAccess
2070 Вызывает StaticMesh->PostEditChange()
```

<a id="sym-1103843"></a>

## UStaticMeshEditorSubsystem::GetNumUVChannels

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorSubsystem.cpp, строка 2073 · function

```
int32 UStaticMeshEditorSubsystem::GetNumUVChannels(const UStaticMesh * StaticMesh,int32 LODIndex)
```

AST · строки 2073–2095

```
2075 Объявляет — TGuardValue<bool> UnattendedScriptGuard(GIsRunningUnattendedScript, true);
2077 Если (!EditorScriptingHelpers::CheckIfInEditorAndPIE())
2079   Возвращает 0
2082 Если (StaticMesh == nullptr)
2084   Вызывает UE_LOGF(LogStaticMeshEditorSubsystem, Error, "GetNumUVChannels: The StaticMesh is null.")
2085   Возвращает 0
2088 Если (LODIndex >= StaticMesh->GetNumLODs() || LODIndex < 0)
2090   Вызывает UE_LOGF(LogStaticMeshEditorSubsystem, Error, "GetNumUVChannels: The StaticMesh doesn't have LOD %d.", LODIndex)
2091   Возвращает 0
2094 Возвращает StaticMesh->GetNumUVChannels(LODIndex)
```

<a id="sym-1103844"></a>

## UStaticMeshEditorSubsystem::AddUVChannel

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorSubsystem.cpp, строка 2097 · function

```
bool UStaticMeshEditorSubsystem::AddUVChannel(UStaticMesh * StaticMesh,int32 LODIndex)
```

AST · строки 2097–2125

```
2099 Объявляет — TGuardValue<bool> UnattendedScriptGuard(GIsRunningUnattendedScript, true);
2101 Если (!EditorScriptingHelpers::CheckIfInEditorAndPIE())
2103   Возвращает false
2106 Если (StaticMesh == nullptr)
2108   Вызывает UE_LOGF(LogStaticMeshEditorSubsystem, Error, "AddUVChannel: The StaticMesh is null.")
2109   Возвращает false
2112 Если (LODIndex >= StaticMesh->GetNumLODs() || LODIndex < 0)
2114   Вызывает UE_LOGF(LogStaticMeshEditorSubsystem, Error, "AddUVChannel: The StaticMesh doesn't have LOD %d.", LODIndex)
2115   Возвращает false
2118 Если (StaticMesh->GetNumUVChannels(LODIndex) >= MAX_MESH_TEXTURE_COORDS_MD)
2120   Вызывает UE_LOGF(LogStaticMeshEditorSubsystem, Error, "AddUVChannel: Cannot add UV channel. Maximum number of UV channels reached (%d).", MAX_MESH_TEXTURE_COORDS_MD)
2121   Возвращает false
2124 Возвращает StaticMesh->AddUVChannel(LODIndex)
```

<a id="sym-1103845"></a>

## UStaticMeshEditorSubsystem::InsertUVChannel

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorSubsystem.cpp, строка 2127 · function

```
bool UStaticMeshEditorSubsystem::InsertUVChannel(UStaticMesh * StaticMesh,int32 LODIndex,int32 UVChannelIndex)
```

AST · строки 2127–2162

```
2129 Объявляет — TGuardValue<bool> UnattendedScriptGuard(GIsRunningUnattendedScript, true);
2131 Если (!EditorScriptingHelpers::CheckIfInEditorAndPIE())
2133   Возвращает false
2136 Если (StaticMesh == nullptr)
2138   Вызывает UE_LOGF(LogStaticMeshEditorSubsystem, Error, "InsertUVChannel: The StaticMesh is null.")
2139   Возвращает false
2142 Если (LODIndex >= StaticMesh->GetNumLODs() || LODIndex < 0)
2144   Вызывает UE_LOGF(LogStaticMeshEditorSubsystem, Error, "InsertUVChannel: The StaticMesh doesn't have LOD %d.", LODIndex)
2145   Возвращает false
2148 Объявляет — int32 NumUVChannels = StaticMesh->GetNumUVChannels(LODIndex);
2149 Если (UVChannelIndex < 0 || UVChannelIndex > NumUVChannels)
2151   Вызывает UE_LOGF(LogStaticMeshEditorSubsystem, Error, "InsertUVChannel: Cannot insert UV channel. Given UV channel index %d is out of bounds.", UVChannelIndex)
2152   Возвращает false
2155 Если (NumUVChannels >= MAX_MESH_TEXTURE_COORDS_MD)
2157   Вызывает UE_LOGF(LogStaticMeshEditorSubsystem, Error, "InsertUVChannel: Cannot add UV channel. Maximum number of UV channels reached (%d).", MAX_MESH_TEXTURE_COORDS_MD)
2158   Возвращает false
2161 Возвращает StaticMesh->InsertUVChannel(LODIndex, UVChannelIndex)
```

<a id="sym-1103846"></a>

## UStaticMeshEditorSubsystem::RemoveUVChannel

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorSubsystem.cpp, строка 2164 · function

```
bool UStaticMeshEditorSubsystem::RemoveUVChannel(UStaticMesh * StaticMesh,int32 LODIndex,int32 UVChannelIndex)
```

AST · строки 2164–2199

```
2166 Объявляет — TGuardValue<bool> UnattendedScriptGuard(GIsRunningUnattendedScript, true);
2168 Если (!EditorScriptingHelpers::CheckIfInEditorAndPIE())
2170   Возвращает false
2173 Если (StaticMesh == nullptr)
2175   Вызывает UE_LOGF(LogStaticMeshEditorSubsystem, Error, "RemoveUVChannel: The StaticMesh is null.")
2176   Возвращает false
2179 Если (LODIndex >= StaticMesh->GetNumLODs() || LODIndex < 0)
2181   Вызывает UE_LOGF(LogStaticMeshEditorSubsystem, Error, "RemoveUVChannel: The StaticMesh doesn't have LOD %d.", LODIndex)
2182   Возвращает false
2185 Объявляет — int32 NumUVChannels = StaticMesh->GetNumUVChannels(LODIndex);
2186 Если (NumUVChannels == 1)
2188   Вызывает UE_LOGF(LogStaticMeshEditorSubsystem, Error, "RemoveUVChannel: Cannot remove UV channel. There must be at least one channel.")
2189   Возвращает false
2192 Если (UVChannelIndex < 0 || UVChannelIndex >= NumUVChannels)
2194   Вызывает UE_LOGF(LogStaticMeshEditorSubsystem, Error, "RemoveUVChannel: Cannot remove UV channel. Given UV channel index %d is out of bounds.", UVChannelIndex)
2195   Возвращает false
2198 Возвращает StaticMesh->RemoveUVChannel(LODIndex, UVChannelIndex)
```

<a id="sym-1103847"></a>

## UStaticMeshEditorSubsystem::GeneratePlanarUVChannel

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorSubsystem.cpp, строка 2201 · function

```
bool UStaticMeshEditorSubsystem::GeneratePlanarUVChannel(UStaticMesh * StaticMesh,int32 LODIndex,int32 UVChannelIndex,const FVector & Position,const FRotator & Orientation,const FVector2D & Tiling)
```

AST · строки 2201–2223

```
2203 Объявляет — TGuardValue<bool> UnattendedScriptGuard(GIsRunningUnattendedScript, true);
2205 Если (!EditorScriptingHelpers::CheckIfInEditorAndPIE())
2207   Возвращает false
2210 Если (!InternalEditorMeshLibrary::IsUVChannelValid(StaticMesh, LODIndex, UVChannelIndex))
2212   Возвращает false
2215 Объявляет — FMeshDescription* MeshDescription = StaticMesh->GetMeshDescription(LODIndex);
2217 Объявляет — FUVMapParameters UVParameters(Position, Orientation.Quaternion(), StaticMesh->GetBoundingBox().GetSize(), FVector::OneVector, Tiling);
2219 Объявляет — TMap<FVertexInstanceID, FVector2D> TexCoords;
2220 Вызывает FStaticMeshOperations::GeneratePlanarUV(*MeshDescription, UVParameters, TexCoords)
2222 Возвращает StaticMesh->SetUVChannel(LODIndex, UVChannelIndex, TexCoords)
```

<a id="sym-1103848"></a>

## UStaticMeshEditorSubsystem::GenerateCylindricalUVChannel

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorSubsystem.cpp, строка 2225 · function

```
bool UStaticMeshEditorSubsystem::GenerateCylindricalUVChannel(UStaticMesh * StaticMesh,int32 LODIndex,int32 UVChannelIndex,const FVector & Position,const FRotator & Orientation,const FVector2D & Tiling)
```

AST · строки 2225–2247

```
2227 Объявляет — TGuardValue<bool> UnattendedScriptGuard(GIsRunningUnattendedScript, true);
2229 Если (!EditorScriptingHelpers::CheckIfInEditorAndPIE())
2231   Возвращает false
2234 Если (!InternalEditorMeshLibrary::IsUVChannelValid(StaticMesh, LODIndex, UVChannelIndex))
2236   Возвращает false
2239 Объявляет — FMeshDescription* MeshDescription = StaticMesh->GetMeshDescription(LODIndex);
2241 Объявляет — FUVMapParameters UVParameters(Position, Orientation.Quaternion(), StaticMesh->GetBoundingBox().GetSize(), FVector::OneVector, Tiling);
2243 Объявляет — TMap<FVertexInstanceID, FVector2D> TexCoords;
2244 Вызывает FStaticMeshOperations::GenerateCylindricalUV(*MeshDescription, UVParameters, TexCoords)
2246 Возвращает StaticMesh->SetUVChannel(LODIndex, UVChannelIndex, TexCoords)
```

<a id="sym-1103849"></a>

## UStaticMeshEditorSubsystem::GenerateBoxUVChannel

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorSubsystem.cpp, строка 2249 · function

```
bool UStaticMeshEditorSubsystem::GenerateBoxUVChannel(UStaticMesh * StaticMesh,int32 LODIndex,int32 UVChannelIndex,const FVector & Position,const FRotator & Orientation,const FVector & Size)
```

AST · строки 2249–2271

```
2251 Объявляет — TGuardValue<bool> UnattendedScriptGuard(GIsRunningUnattendedScript, true);
2253 Если (!EditorScriptingHelpers::CheckIfInEditorAndPIE())
2255   Возвращает false
2258 Если (!InternalEditorMeshLibrary::IsUVChannelValid(StaticMesh, LODIndex, UVChannelIndex))
2260   Возвращает false
2263 Объявляет — FMeshDescription* MeshDescription = StaticMesh->GetMeshDescription(LODIndex);
2265 Объявляет — FUVMapParameters UVParameters(Position, Orientation.Quaternion(), Size, FVector::OneVector, FVector2D::UnitVector);
2267 Объявляет — TMap<FVertexInstanceID, FVector2D> TexCoords;
2268 Вызывает FStaticMeshOperations::GenerateBoxUV(*MeshDescription, UVParameters, TexCoords)
2270 Возвращает StaticMesh->SetUVChannel(LODIndex, UVChannelIndex, TexCoords)
```

<a id="sym-1103850"></a>

## UStaticMeshEditorSubsystem::ReplaceMeshComponentsMaterials

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorSubsystem.cpp, строка 2273 · function

```
void UStaticMeshEditorSubsystem::ReplaceMeshComponentsMaterials(const TArray<UMeshComponent * > & MeshComponents,UMaterialInterface * MaterialToBeReplaced,UMaterialInterface * NewMaterial)
```

AST · строки 2273–2293

```
2275 Объявляет — TGuardValue<bool> UnattendedScriptGuard(GIsRunningUnattendedScript, true);
2277 Если (!EditorScriptingHelpers::CheckIfInEditorAndPIE())
2279   Завершает вызов без значения
2282 Объявляет — FScopedTransaction ScopedTransaction(LOCTEXT("ReplaceMeshComponentsMaterials", "Replace components materials"));
2284 Объявляет — int32 ChangeCounter = InternalEditorMeshLibrary::ReplaceMaterials(MeshComponents, MaterialToBeReplaced, NewMaterial);
2286 Если (ChangeCounter > 0)
2289   Вызывает GEditor->RedrawLevelEditingViewports()
2292 Вызывает UE_LOGF(LogStaticMeshEditorSubsystem, Log, "ReplaceMeshComponentsMaterials. %d material(s) changed occurred.", ChangeCounter)
```

<a id="sym-1103851"></a>

## UStaticMeshEditorSubsystem::ReplaceMeshComponentsMaterialsOnActors

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorSubsystem.cpp, строка 2295 · function

```
void UStaticMeshEditorSubsystem::ReplaceMeshComponentsMaterialsOnActors(const TArray<AActor * > & Actors,UMaterialInterface * MaterialToBeReplaced,UMaterialInterface * NewMaterial)
```

AST · строки 2295–2325

```
2297 Объявляет — TGuardValue<bool> UnattendedScriptGuard(GIsRunningUnattendedScript, true);
2299 Если (!EditorScriptingHelpers::CheckIfInEditorAndPIE())
2301   Завершает вызов без значения
2304 Объявляет — FScopedTransaction ScopedTransaction(LOCTEXT("ReplaceComponentUsedMaterial", "Replace components materials"));
2306 Объявляет — int32 ChangeCounter = 0;
2307 Объявляет — TInlineComponentArray<UMeshComponent*> ComponentArray;
2309 Перебор — for (AActor* Actor : Actors)
2311   Если (Actor && IsValidChecked(Actor))
2313     Вызывает Actor->GetComponents(ComponentArray)
2314     Обновляет ChangeCounter операцией += с InternalEditorMeshLibrary::ReplaceMaterials(ComponentArray, MaterialToBeReplaced, NewMaterial)
2318 Если (ChangeCounter > 0)
2321   Вызывает GEditor->RedrawLevelEditingViewports()
2324 Вызывает UE_LOGF(LogStaticMeshEditorSubsystem, Log, "ReplaceMeshComponentsMaterialsOnActors. %d material(s) changed occurred.", ChangeCounter)
```

<a id="sym-1103852"></a>

## UStaticMeshEditorSubsystem::ReplaceMeshComponentsMeshes

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorSubsystem.cpp, строка 2328 · function

```
void UStaticMeshEditorSubsystem::ReplaceMeshComponentsMeshes(const TArray<UStaticMeshComponent * > & MeshComponents,UStaticMesh * MeshToBeReplaced,UStaticMesh * NewMesh)
```

AST · строки 2328–2348

```
2330 Объявляет — TGuardValue<bool> UnattendedScriptGuard(GIsRunningUnattendedScript, true);
2332 Если (!EditorScriptingHelpers::CheckIfInEditorAndPIE())
2334   Завершает вызов без значения
2337 Объявляет — FScopedTransaction ScopedTransaction(LOCTEXT("ReplaceMeshComponentsMeshes", "Replace components meshes"));
2339 Объявляет — int32 ChangeCounter = InternalEditorMeshLibrary::ReplaceMeshes(MeshComponents, MeshToBeReplaced, NewMesh);
2341 Если (ChangeCounter > 0)
2344   Вызывает GEditor->RedrawLevelEditingViewports()
2347 Вызывает UE_LOGF(LogStaticMeshEditorSubsystem, Log, "ReplaceMeshComponentsMeshes. %d mesh(es) changed occurred.", ChangeCounter)
```

<a id="sym-1103853"></a>

## UStaticMeshEditorSubsystem::ReplaceMeshComponentsMeshesOnActors

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorSubsystem.cpp, строка 2350 · function

```
void UStaticMeshEditorSubsystem::ReplaceMeshComponentsMeshesOnActors(const TArray<AActor * > & Actors,UStaticMesh * MeshToBeReplaced,UStaticMesh * NewMesh)
```

AST · строки 2350–2380

```
2352 Объявляет — TGuardValue<bool> UnattendedScriptGuard(GIsRunningUnattendedScript, true);
2354 Если (!EditorScriptingHelpers::CheckIfInEditorAndPIE())
2356   Завершает вызов без значения
2359 Объявляет — FScopedTransaction ScopedTransaction(LOCTEXT("ReplaceMeshComponentsMeshes", "Replace components meshes"));
2361 Объявляет — int32 ChangeCounter = 0;
2362 Объявляет — TInlineComponentArray<UStaticMeshComponent*> ComponentArray;
2364 Перебор — for (AActor* Actor : Actors)
2366   Если (Actor && IsValidChecked(Actor))
2368     Вызывает Actor->GetComponents(ComponentArray)
2369     Обновляет ChangeCounter операцией += с InternalEditorMeshLibrary::ReplaceMeshes(ComponentArray, MeshToBeReplaced, NewMesh)
2373 Если (ChangeCounter > 0)
2376   Вызывает GEditor->RedrawLevelEditingViewports()
2379 Вызывает UE_LOGF(LogStaticMeshEditorSubsystem, Log, "ReplaceMeshComponentsMeshesOnActors. %d mesh(es) changed occurred.", ChangeCounter)
```

<a id="sym-1103854"></a>

## UStaticMeshEditorSubsystem::JoinStaticMeshActors

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorSubsystem.cpp, строка 2382 · function

```
AActor * UStaticMeshEditorSubsystem::JoinStaticMeshActors(const TArray<AStaticMeshActor * > & ActorsToMerge,const FJoinStaticMeshActorsOptions & JoinOptions)
```

AST · строки 2382–2460

```
2384 Объявляет — TGuardValue<bool> UnattendedScriptGuard(GIsRunningUnattendedScript, true);
2386 Если (!EditorScriptingHelpers::CheckIfInEditorAndPIE())
2388   Возвращает nullptr
2391 Объявляет — TArray<AStaticMeshActor*> AllActors;
2392 Объявляет — TArray<UStaticMeshComponent*> AllComponents;
2393 Объявляет — FVector PivotLocation;
2394 Объявляет — FString FailureReason;
2395 Если (!InternalEditorMeshLibrary::FindValidActorAndComponents(ActorsToMerge, AllActors, AllComponents, PivotLocation, FailureReason))
2397   Вызывает UE_LOGF(LogStaticMeshEditorSubsystem, Error, "JoinStaticMeshActors failed. %ls", *FailureReason)
2398   Возвращает nullptr
2401 Если (AllActors.Num() < 2)
2403   Вызывает UE_LOGF(LogStaticMeshEditorSubsystem, Error, "JoinStaticMeshActors failed. A merge operation requires at least 2 valid Actors.")
2404   Возвращает nullptr
2408 Объявляет — FActorSpawnParameters Params;
2409 Записывает в Params.OverrideLevel значение AllActors[0]->GetLevel()
2410 Объявляет — AActor* NewActor = AllActors[0]->GetWorld()->SpawnActor<AActor>(PivotLocation, FRotator::ZeroRotator, Params);
2411 Если (!NewActor)
2413   Вызывает UE_LOGF(LogStaticMeshEditorSubsystem, Error, "JoinStaticMeshActors failed. Internal error while creating the join actor.")
2414   Возвращает nullptr
2417 Если (!JoinOptions.NewActorLabel.IsEmpty())
2419   Вызывает NewActor->SetActorLabel(JoinOptions.NewActorLabel)
2423 Объявляет — USceneComponent* NewRootComponent = NewObject<USceneComponent>(NewActor, TEXT("Root"));
2424 Вызывает NewActor->SetRootComponent(NewRootComponent)
2425 Вызывает NewRootComponent->SetMobility(EComponentMobility::Static)
2426 Перебор — for (UStaticMeshComponent* ActorCmp : AllComponents)
2428   Объявляет — FName NewName = NAME_None;
2429   Если (JoinOptions.bRenameComponentsFromSource)
2431     Записывает в NewName значение InternalEditorMeshLibrary::GenerateValidOwnerBasedComponentNameForNewOwner(ActorCmp, NewActor)
2434   Объявляет — UStaticMeshComponent* NewComponent = DuplicateObject<UStaticMeshComponent>(ActorCmp, NewActor, NewName);
2435   Вызывает NewActor->AddInstanceComponent(NewComponent)
2436   Объявляет — FTransform CmpTransform = ActorCmp->GetComponentToWorld();
2437   Вызывает NewComponent->SetComponentToWorld(CmpTransform)
2438   Вызывает NewComponent->AttachToComponent(NewRootComponent, FAttachmentTransformRules::KeepWorldTransform)
2439   Вызывает NewComponent->RegisterComponent()
2442 Если (JoinOptions.bDestroySourceActors)
2444   Объявляет — ULayersSubsystem* Layers = GEditor->GetEditorSubsystem<ULayersSubsystem>();
2445   Объявляет — UWorld* World = AllActors[0]->GetWorld();
2446   Перебор — for (AActor* Actor : AllActors)
2448     Вызывает Layers->DisassociateActorFromLayers(Actor)
2449     Вызывает World->EditorDestroyActor(Actor, true)
2454 Вызывает GEditor->SelectNone(false, true, false)
2455 Вызывает GEditor->SelectActor(NewActor, true, false)
2456 Вызывает GEditor->NoteSelectionChange()
2458 Вызывает UE_LOGF(LogStaticMeshEditorSubsystem, Log, "JoinStaticMeshActors joined %d actors toghether in actor '%ls'.", AllComponents.Num(), *NewActor->GetActorLabel())
2459 Возвращает NewActor
```

<a id="sym-1103855"></a>

## UStaticMeshEditorSubsystem::MergeStaticMeshActors

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorSubsystem.cpp, строка 2462 · function

```
bool UStaticMeshEditorSubsystem::MergeStaticMeshActors(const TArray<AStaticMeshActor * > & ActorsToMerge,const FMergeStaticMeshActorsOptions & MergeOptions,AStaticMeshActor * & OutMergedActor)
```

AST · строки 2462–2563

```
2464 Объявляет — TGuardValue<bool> UnattendedScriptGuard(GIsRunningUnattendedScript, true);
2466 Записывает в OutMergedActor значение nullptr
2468 Если (!EditorScriptingHelpers::CheckIfInEditorAndPIE())
2470   Возвращает false
2473 Объявляет — UUnrealEditorSubsystem* UnrealEditorSubsystem = GEditor->GetEditorSubsystem<UUnrealEditorSubsystem>();
2475 Если (!UnrealEditorSubsystem)
2477   Возвращает false
2480 Объявляет — FString FailureReason;
2481 Объявляет — FString PackageName = EditorScriptingHelpers::ConvertAnyPathToLongPackagePath(MergeOptions.BasePackageName, FailureReason);
2482 Если (PackageName.IsEmpty())
2484   Вызывает UE_LOGF(LogStaticMeshEditorSubsystem, Error, "MergeStaticMeshActors. Failed to convert the BasePackageName. %ls", *FailureReason)
2485   Возвращает false
2488 Объявляет — TArray<AStaticMeshActor*> AllActors;
2489 Объявляет — TArray<UPrimitiveComponent*> AllComponents;
2490 Объявляет — FVector PivotLocation;
2491 Если (!InternalEditorMeshLibrary::FindValidActorAndComponents(ActorsToMerge, AllActors, AllComponents, PivotLocation, FailureReason))
2493   Вызывает UE_LOGF(LogStaticMeshEditorSubsystem, Error, "MergeStaticMeshActors failed. %ls", *FailureReason)
2494   Возвращает false
2500 Объявляет — const IMeshMergeUtilities& MeshUtilities = FModuleManager::Get().LoadModuleChecked<IMeshMergeModule>("MeshMergeUtilities").GetUtilities();
2503 Объявляет — FVector MergedActorLocation;
2504 Объявляет — TArray<UObject*> CreatedAssets;
2505 Объявляет — const float ScreenAreaSize = TNumericLimits<float>::Max();
2506 Вызывает MeshUtilities.MergeComponentsToStaticMesh(AllComponents, AllActors[0]->GetWorld(), MergeOptions.MeshMergingSettings, nullptr, nullptr, PackageName, CreatedAssets, MergedActorLocation, ScreenAreaSize, true)
2508 Объявляет — UStaticMesh* MergedMesh = nullptr;
2509 Если (!CreatedAssets.FindItemByClass(&MergedMesh))
2511   Вызывает UE_LOGF(LogStaticMeshEditorSubsystem, Error, "MergeStaticMeshActors failed. No mesh was created.")
2512   Возвращает false
2515 Объявляет — FAssetRegistryModule& AssetRegistry = FModuleManager::Get().LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
2516 Перебор — for (UObject* Obj : CreatedAssets)
2518   Вызывает AssetRegistry.AssetCreated(Obj)
2522 Если (!IsRunningCommandlet())
2524   Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
2525   Вызывает ContentBrowserModule.Get().SyncBrowserToAssets(CreatedAssets, true)
2529 Если (MergeOptions.bSpawnMergedActor)
2531   Объявляет — FActorSpawnParameters Params;
2532   Записывает в Params.OverrideLevel значение AllActors[0]->GetLevel()
2533   Записывает в OutMergedActor значение AllActors[0]->GetWorld()->SpawnActor<AStaticMeshActor>(MergedActorLocation, FRotator::ZeroRotator, Params)
2534   Если (!OutMergedActor)
2536     Вызывает UE_LOGF(LogStaticMeshEditorSubsystem, Error, "MergeStaticMeshActors failed. Internal error while creating the merged actor.")
2537     Возвращает false
2540   Вызывает OutMergedActor->GetStaticMeshComponent()->SetStaticMesh(MergedMesh)
2541   Вызывает OutMergedActor->SetActorLabel(MergeOptions.NewActorLabel)
2542   Вызывает AllActors[0]->GetWorld()->UpdateCullDistanceVolumes(OutMergedActor, OutMergedActor->GetStaticMeshComponent())
2546 Если (MergeOptions.bDestroySourceActors)
2548   Объявляет — ULayersSubsystem* Layers = GEditor->GetEditorSubsystem<ULayersSubsystem>();
2549   Объявляет — UWorld* World = AllActors[0]->GetWorld();
2550   Перебор — for (AActor* Actor : AllActors)
2552     Вызывает Layers->DisassociateActorFromLayers(Actor)
2553     Вызывает World->EditorDestroyActor(Actor, true)
2558 Вызывает GEditor->SelectNone(false, true, false)
2559 Вызывает GEditor->SelectActor(OutMergedActor, true, false)
2560 Вызывает GEditor->NoteSelectionChange()
2562 Возвращает true
```

<a id="sym-1103856"></a>

## UStaticMeshEditorSubsystem::CreateProxyMeshActor

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorSubsystem.cpp, строка 2565 · function

```
bool UStaticMeshEditorSubsystem::CreateProxyMeshActor(const TArray<class AStaticMeshActor * > & ActorsToMerge,const FCreateProxyMeshActorOptions & MergeOptions,class AStaticMeshActor * & OutMergedActor)
```

AST · строки 2565–2680

```
2568 Объявляет — TGuardValue<bool> UnattendedScriptGuard(GIsRunningUnattendedScript, true);
2570 Записывает в OutMergedActor значение nullptr
2572 Если (!EditorScriptingHelpers::CheckIfInEditorAndPIE())
2574   Возвращает false
2577 Объявляет — UUnrealEditorSubsystem* UnrealEditorSubsystem = GEditor->GetEditorSubsystem<UUnrealEditorSubsystem>();
2579 Если (!UnrealEditorSubsystem)
2581   Возвращает false
2584 Объявляет — FString FailureReason;
2585 Объявляет — FString PackageName = EditorScriptingHelpers::ConvertAnyPathToLongPackagePath(MergeOptions.BasePackageName, FailureReason);
2586 Если (PackageName.IsEmpty())
2588   Вызывает UE_LOGF(LogStaticMeshEditorSubsystem, Error, "CreateProxyMeshActor. Failed to convert the BasePackageName. %ls", *FailureReason)
2589   Возвращает false
2593 Объявляет — TArray<AStaticMeshActor*> StaticMeshActors;
2594 Объявляет — TArray<UPrimitiveComponent*> AllComponents_UNUSED;
2595 Объявляет — FVector PivotLocation;
2596 Если (!InternalEditorMeshLibrary::FindValidActorAndComponents(ActorsToMerge, StaticMeshActors, AllComponents_UNUSED, PivotLocation, FailureReason))
2598   Вызывает UE_LOGF(LogStaticMeshEditorSubsystem, Error, "CreateProxyMeshActor failed. %ls", *FailureReason)
2599   Возвращает false
2601 Объявляет — TArray<AActor*> AllActors(StaticMeshActors);
2603 Объявляет — const IMeshMergeUtilities& MeshUtilities = FModuleManager::Get().LoadModuleChecked<IMeshMergeModule>("MeshMergeUtilities").GetUtilities();
2605 Объявляет — FCreateProxyDelegate ProxyDelegate;
2606 Объявляет — TArray<UObject*> CreatedAssets;
2607 Вызывает ProxyDelegate.BindLambda([&CreatedAssets](const FGuid Guid, TArray<UObject*>& InAssetsToSync) {CreatedAssets.Append(InAssetsToSync); })
2609 Вызывает MeshUtilities.CreateProxyMesh( AllActors, // List of Actors to merge MergeOptions.MeshProxySettings, // Merge settings nullptr, // Base Material used for final proxy material. Note: nullptr for default impl: GEngine->DefaultFlattenMaterial nullptr, // Package for generated assets. Note: if nullptr, BasePackageName is used PackageName, // Will be used for naming generated assets, in case InOuter is not specified ProxyBasePackageName will be used as long package name for creating new packages FGuid::NewGuid(), // Identify a job, First argument of the ProxyDelegate ProxyDelegate // Called back on asset creation )
2619 Объявляет — UStaticMesh* MergedMesh = nullptr;
2620 Если (!CreatedAssets.FindItemByClass(&MergedMesh))
2622   Вызывает UE_LOGF(LogStaticMeshEditorSubsystem, Error, "CreateProxyMeshActor failed. No mesh created.")
2623   Возвращает false
2627 Объявляет — FAssetRegistryModule& AssetRegistry = FModuleManager::Get().LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
2628 Перебор — for (UObject* Asset : CreatedAssets)
2630   Вызывает AssetRegistry.AssetCreated(Asset)
2631   Вызывает GEditor->BroadcastObjectReimported(Asset)
2635 Если (!IsRunningCommandlet())
2637   Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
2638   Вызывает ContentBrowserModule.Get().SyncBrowserToAssets(CreatedAssets, true)
2642 Объявляет — UWorld* ActorWorld = AllActors[0]->GetWorld();
2643 Объявляет — ULevel* ActorLevel = AllActors[0]->GetLevel();
2644 Если (MergeOptions.bSpawnMergedActor)
2646   Объявляет — FActorSpawnParameters Params;
2647   Записывает в Params.OverrideLevel значение ActorLevel
2648   Записывает в OutMergedActor значение ActorWorld->SpawnActor<AStaticMeshActor>(FVector::ZeroVector, FRotator::ZeroRotator, Params)
2649   Если (!OutMergedActor)
2651     Вызывает UE_LOGF(LogStaticMeshEditorSubsystem, Error, "CreateProxyMeshActor failed. Internal error while creating the merged actor.")
2652     Возвращает false
2655   Вызывает OutMergedActor->GetStaticMeshComponent()->SetStaticMesh(MergedMesh)
2656   Вызывает OutMergedActor->SetActorLabel(MergeOptions.NewActorLabel)
2657   Вызывает ActorWorld->UpdateCullDistanceVolumes(OutMergedActor, OutMergedActor->GetStaticMeshComponent())
2661 Если (MergeOptions.bDestroySourceActors)
2663   Объявляет — ULayersSubsystem* Layers = GEditor->GetEditorSubsystem<ULayersSubsystem>();
2664   Перебор — for (AActor* Actor : AllActors)
2666     Вызывает Layers->DisassociateActorFromLayers(Actor)
2667     Вызывает ActorWorld->EditorDestroyActor(Actor, true)
2672 Если (OutMergedActor)
2674   Вызывает GEditor->SelectNone(false, true, false)
2675   Вызывает GEditor->SelectActor(OutMergedActor, true, false)
2676   Вызывает GEditor->NoteSelectionChange()
2679 Возвращает true
```

<a id="sym-1103857"></a>

## UStaticMeshEditorSubsystem::CreateProxyMeshActor::__anon2968aaac0702

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorSubsystem.cpp, строка 2607 · function

```
UStaticMeshEditorSubsystem::CreateProxyMeshActor::__anon2968aaac0702(const FGuid Guid, TArray<UObject*>& InAssetsToSync)
```

Лямбда AST · строки 2607–2607

```
2607 Захват лямбды — [&CreatedAssets]
2607 Вызывает CreatedAssets.Append(InAssetsToSync)
```

<a id="sym-1103858"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 74 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogStaticMeshEditorTools,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1103859"></a>

## FNaniteStaticMeshLayout::FNaniteStaticMeshLayout

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 100 · function

```
FNaniteStaticMeshLayout::FNaniteStaticMeshLayout(FStaticMeshEditor & InStaticMeshEditor)
```

AST · строки 100–118

```
101 Инициализирует — : StaticMeshEditor(InStaticMeshEditor)
103 Записывает в LayoutImpl значение MakeShareable(new FNaniteStaticMeshLayoutImpl())
105 Записывает в LayoutImpl->OnGetMesh значение TDelegate<UStaticMesh*()>::CreateLambda([this] { return StaticMeshEditor.GetStaticMesh(); })
110 Записывает в LayoutImpl->OnRefreshTool значение TDelegate<void()>::CreateLambda([this] { StaticMeshEditor.RefreshTool(); })
115 Объявляет — const UStaticMesh* StaticMesh = LayoutImpl->GetMesh();
116 Вызывает check(StaticMesh)
117 Вызывает LayoutImpl->UpdateSettings(StaticMesh->GetNaniteSettings())
```

<a id="sym-1103860"></a>

## FNaniteStaticMeshLayout::FNaniteStaticMeshLayout::__anon278214ce0102

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 106 · function

```
FNaniteStaticMeshLayout::FNaniteStaticMeshLayout::__anon278214ce0102
```

Лямбда AST · строки 106–108

```
105 Захват лямбды — [this]
107 Возвращает StaticMeshEditor.GetStaticMesh()
```

<a id="sym-1103861"></a>

## FNaniteStaticMeshLayout::FNaniteStaticMeshLayout::__anon278214ce0202

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 111 · function

```
FNaniteStaticMeshLayout::FNaniteStaticMeshLayout::__anon278214ce0202
```

Лямбда AST · строки 111–113

```
110 Захват лямбды — [this]
112 Вызывает StaticMeshEditor.RefreshTool()
```

<a id="sym-1103862"></a>

## FNaniteStaticMeshLayout::~FNaniteStaticMeshLayout

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 120 · function

```
FNaniteStaticMeshLayout::~FNaniteStaticMeshLayout()
```

AST · строки 120–122

```
121 Пустое тело функции.
```

<a id="sym-1103863"></a>

## FNaniteStaticMeshLayout::AddToDetailsPanel

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 124 · function

```
void FNaniteStaticMeshLayout::AddToDetailsPanel(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 124–132

```
126 Объявляет — const bool bInitiallyCollapsed = GIsNaniteStaticMeshSettingsInitiallyCollapsed != 0;
128 Объявляет — UStaticMesh* StaticMesh = StaticMeshEditor.GetStaticMesh();
129 Объявляет — TWeakObjectPtr<UStaticMesh> WeakStaticMesh = StaticMesh;
130 Объявляет — const int32 SortOrder = 10;
131 Вызывает LayoutImpl->AddToDetailsPanel(WeakStaticMesh, DetailBuilder, SortOrder, bInitiallyCollapsed)
```

<a id="sym-1103864"></a>

## FNaniteStaticMeshLayout::IsApplyNeeded

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 134 · function

```
bool FNaniteStaticMeshLayout::IsApplyNeeded() const
```

Возвращает результат LayoutImpl->IsApplyNeeded без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 134–137

```
136 Возвращает LayoutImpl->IsApplyNeeded()
```

<a id="sym-1103865"></a>

## FNaniteStaticMeshLayout::ApplyChanges

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 139 · function

```
void FNaniteStaticMeshLayout::ApplyChanges()
```

Возвращает результат LayoutImpl->ApplyChanges без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 139–142

```
141 Возвращает LayoutImpl->ApplyChanges()
```

<a id="sym-1103866"></a>

## FStaticMeshDetails::FStaticMeshDetails

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 161 · function

```
FStaticMeshDetails::FStaticMeshDetails(class FStaticMeshEditor & InStaticMeshEditor)
```

AST · строки 161–163

```
162 Инициализирует — : StaticMeshEditor( InStaticMeshEditor )
163 Пустое тело функции.
```

<a id="sym-1103867"></a>

## FStaticMeshDetails::~FStaticMeshDetails

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 165 · function

```
FStaticMeshDetails::~FStaticMeshDetails()
```

AST · строки 165–167

```
166 Пустое тело функции.
```

<a id="sym-1103868"></a>

## FStaticMeshDetails::CustomizeDetails

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 169 · function

```
void FStaticMeshDetails::CustomizeDetails(class IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 169–270

```
171 Объявляет — IDetailCategoryBuilder& LODSettingsCategory = DetailBuilder.EditCategory( "LodSettings", LOCTEXT("LodSettingsCategory", "LOD Settings") );
172 Объявляет — IDetailCategoryBuilder& StaticMeshCategory = DetailBuilder.EditCategory( "StaticMesh", LOCTEXT("StaticMeshGeneralSettings", "General Settings") );
173 Объявляет — IDetailCategoryBuilder& CollisionCategory = DetailBuilder.EditCategory( "Collision", LOCTEXT("CollisionCategory", "Collision") );
174 Объявляет — IDetailCategoryBuilder& ImportSettingsCategory = DetailBuilder.EditCategory("ImportSettings");
176 Объявляет — TSharedRef<IPropertyHandle> LightMapCoordinateIndexProperty = DetailBuilder.GetProperty(UStaticMesh::GetLightMapCoordinateIndexName());
177 Объявляет — TSharedRef<IPropertyHandle> LightMapResolutionProperty = DetailBuilder.GetProperty(UStaticMesh::GetLightMapResolutionName());
178 Вызывает LightMapCoordinateIndexProperty->SetOnPropertyValueChanged(FSimpleDelegate::CreateSP(this, &FStaticMeshDetails::OnLightmapSettingsChanged))
179 Вызывает LightMapResolutionProperty->SetOnPropertyValueChanged(FSimpleDelegate::CreateSP(this, &FStaticMeshDetails::OnLightmapSettingsChanged))
181 Объявляет — TSharedRef<IPropertyHandle> StaticMaterials = DetailBuilder.GetProperty(UStaticMesh::GetStaticMaterialsName());
182 Вызывает StaticMaterials->MarkHiddenByCustomization()
184 Объявляет — TSharedRef<IPropertyHandle> ImportSettings = DetailBuilder.GetProperty(UStaticMesh::GetAssetImportDataMemberName());
185 Если (!StaticMeshEditor.GetStaticMesh() || !StaticMeshEditor.GetStaticMesh()->GetAssetImportData() || !StaticMeshEditor.GetStaticMesh()->GetAssetImportData()->IsA<UFbxStaticMeshImportData>())
189   Вызывает ImportSettings->MarkResetToDefaultCustomized()
191   Объявляет — IDetailPropertyRow& Row = ImportSettingsCategory.AddProperty(ImportSettings);
192   Операция — Row.CustomWidget(true) .NameContent() [ ImportSettings->CreatePropertyNameWidget() ]
198 Иначе
203   Вызывает ImportSettings->MarkHiddenByCustomization()
204   Записывает в VertexColorImportOptionHandle значение ImportSettings->GetChildHandle(GET_MEMBER_NAME_CHECKED(UFbxStaticMeshImportData, VertexColorImportOption))
205   Записывает в VertexColorImportOverrideHandle значение ImportSettings->GetChildHandle(GET_MEMBER_NAME_CHECKED(UFbxStaticMeshImportData, VertexOverrideColor))
206   Объявляет — TMap<FName, IDetailGroup*> ExistingGroup;
207   Вызывает PropertyCustomizationHelpers::MakeInstancedPropertyCustomUI(ExistingGroup, ImportSettingsCategory, ImportSettings, FOnInstancedPropertyIteration::CreateSP(this, &FStaticMeshDetails::OnInstancedFbxStaticMeshImportDataPropertyIteration))
210 Вызывает DetailBuilder.EditCategory( "Navigation", FText::GetEmpty(), ECategoryPriority::Uncommon )
212 Записывает в LevelOfDetailSettings значение MakeShareable( new FLevelOfDetailSettingsLayout( StaticMeshEditor ) )
213 Вызывает LevelOfDetailSettings->AddToDetailsPanel( DetailBuilder )
216 Объявляет — TSharedRef<IPropertyHandle> NaniteSettingsProperty = DetailBuilder.GetProperty(UStaticMesh::GetNaniteSettingsMemberName());
217 Вызывает NaniteSettingsProperty->MarkHiddenByCustomization()
219 Записывает в NaniteSettings значение MakeShareable(new FNaniteStaticMeshLayout(StaticMeshEditor))
220 Вызывает NaniteSettings->AddToDetailsPanel(DetailBuilder)
222 Объявляет — TSharedPtr<IPropertyHandle> SupportRayTracingProperty = DetailBuilder.GetProperty(UStaticMesh::GetSupportRayTracingMemberName());
225 Объявляет — TSharedRef<IPropertyHandle> RayTracingProxySettingsProperty = DetailBuilder.GetProperty(UStaticMesh::GetRayTracingProxySettingsMemberName());
226 Вызывает RayTracingProxySettingsProperty->MarkHiddenByCustomization()
228 Записывает в RayTracingProxySettings значение MakeShareable(new FRayTracingProxySettingsLayout(StaticMeshEditor))
230 Объявляет — IDetailCategoryBuilder& RayTracingCategory = DetailBuilder.EditCategory("RayTracing");
231 Вызывает RayTracingCategory.AddProperty(SupportRayTracingProperty)
232 Вызывает RayTracingCategory.AddCustomBuilder(RayTracingProxySettings.ToSharedRef())
234 Объявляет — TSharedRef<IPropertyHandle> BodyProp = DetailBuilder.GetProperty(UStaticMesh::GetBodySetupName());
235 Вызывает BodyProp->MarkHiddenByCustomization()
237 Объявляет — static TArray<FName> HiddenBodyInstanceProps;
239 Если ( HiddenBodyInstanceProps.Num() == 0 )
242   Вызывает HiddenBodyInstanceProps.Add("BoneName")
243   Вызывает HiddenBodyInstanceProps.Add("PhysicsType")
244   Вызывает HiddenBodyInstanceProps.Add("bConsiderForBounds")
245   Вызывает HiddenBodyInstanceProps.Add("CollisionReponse")
248 Объявляет — uint32 NumChildren = 0;
249 Вызывает BodyProp->GetNumChildren( NumChildren )
251 Объявляет — TSharedPtr<IPropertyHandle> BodyPropObject;
253 Если ( NumChildren == 1 )
256   Записывает в BodyPropObject значение BodyProp->GetChildHandle( 0 )
258   Записывает в NumChildren значение 0
259   Вызывает BodyPropObject->GetNumChildren( NumChildren )
261   Цикл — for( uint32 ChildIndex = 0; ChildIndex < NumChildren; ++ChildIndex )
263     Объявляет — TSharedPtr<IPropertyHandle> ChildProp = BodyPropObject->GetChildHandle(ChildIndex);
264     Если ( ChildProp.IsValid() && ChildProp->GetProperty() && !HiddenBodyInstanceProps.Contains(ChildProp->GetProperty()->GetFName()) )
266       Вызывает CollisionCategory.AddProperty( ChildProp )
```

<a id="sym-1103869"></a>

## FStaticMeshDetails::OnInstancedFbxStaticMeshImportDataPropertyIteration

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 272 · function

```
void FStaticMeshDetails::OnInstancedFbxStaticMeshImportDataPropertyIteration(IDetailCategoryBuilder & BaseCategory,IDetailGroup * PropertyGroup,TSharedRef<IPropertyHandle> & Property) const
```

AST · строки 272–299

```
274 Объявляет — IDetailPropertyRow* Row = nullptr;
276 Если (Property->GetBoolMetaData(TEXT("ReimportRestrict")))
279   Завершает вызов без значения
282 Если (PropertyGroup)
284   Записывает в Row значение &PropertyGroup->AddPropertyRow(Property)
286 Иначе
288   Записывает в Row значение &BaseCategory.AddProperty(Property)
291 Если (Row)
294   Если (Property->IsValidHandle() && Property->GetProperty() == VertexColorImportOverrideHandle->GetProperty())
296     Вызывает Row->IsEnabled(TAttribute<bool>(this, &FStaticMeshDetails::GetVertexOverrideColorEnabledState))
```

<a id="sym-1103870"></a>

## FStaticMeshDetails::OnLightmapSettingsChanged

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 301 · function

```
void FStaticMeshDetails::OnLightmapSettingsChanged()
```

AST · строки 301–306

```
303 Объявляет — UStaticMesh* StaticMesh = StaticMeshEditor.GetStaticMesh();
304 Вызывает check(StaticMesh)
305 Вызывает StaticMesh->EnforceLightmapRestrictions(false)
```

<a id="sym-1103871"></a>

## FStaticMeshDetails::GetVertexOverrideColorEnabledState

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 308 · function

```
bool FStaticMeshDetails::GetVertexOverrideColorEnabledState() const
```

AST · строки 308–315

```
310 Объявляет — uint8 VertexColorImportOption;
311 Вызывает check(VertexColorImportOptionHandle.IsValid())
312 Вызывает ensure(VertexColorImportOptionHandle->GetValue(VertexColorImportOption) == FPropertyAccess::Success)
314 Возвращает (VertexColorImportOption == EVertexColorImportOption::Override)
```

<a id="sym-1103872"></a>

## SConvexDecomposition::Construct

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 317 · function

```
void SConvexDecomposition::Construct(const FArguments & InArgs)
```

AST · строки 317–433

```
319 Записывает в StaticMeshEditorPtr значение InArgs._StaticMeshEditorPtr
320 Записывает в CurrentHullPrecision значение DefaultHullPrecision
321 Записывает в CurrentHullCount значение DefaultHullCount
322 Записывает в CurrentMaxVertsPerHullCount значение DefaultVertsPerHull
324 Операция — this->ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(4.0f, 8.0f, 0.0f, 8.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("HullCount_ConvexDecomp", "Hull Count")) ] + SHorizontalBox::Slot() .FillWidth(3.0f) [ SAssignNew(HullCount, SSpinBox<uint32>) .ToolTipText(LOCTEXT("HullCount_ConvexDecomp_Tip", "Maximum number of convex pieces that will be created.")) .MinValue(MinHullCount) .MaxValue(MaxHullCount) .Delta(HullCountDelta) .Value(this, &SConvexDecomposition::GetHullCount) .OnValueCommitted(this, &SConvexDecomposition::OnHullCountCommitted) .OnValueChanged(this, &SConvexDecomposition::OnHullCountChanged) ] ] +SVerticalBox::Slot() .AutoHeight() .Padding(4.0f, 8.0f, 0.0f, 8.0f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text( LOCTEXT("MaxHullVerts_ConvexDecomp", "Max Hull Verts") ) ] +SHorizontalBox::Slot() .FillWidth(3.0f) [ SAssignNew(MaxVertsPerHull, SSpinBox<int32>) .ToolTipText(LOCTEXT("MaxHullVerts_ConvexDecomp_Tip", "Maximum number of vertices allowed for any generated convex hull.")) .MinValue(MinVertsPerHullCount) .MaxValue(MaxVertsPerHullCount) .Value( this, &SConvexDecomposition::GetVertsPerHullCount ) .OnValueCommitted( this, &SConvexDecomposition::OnVertsPerHullCountCommitted ) .OnValueChanged( this, &SConvexDecomposition::OnVertsPerHullCountChanged ) ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(4.0f, 8.0f, 0.0f, 8.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("HullPrecision_ConvexDecomp", "Hull Precision")) ] + SHorizontalBox::Slot() .FillWidth(3.0f) [ SAssignNew(HullPrecision, SSpinBox<uint32>) .ToolTipText(LOCTEXT("HullPrecision_ConvexDecomp_Tip", "Number of voxels to use when generating collision.")) .MinValue(MinHullPrecision) .MaxValue(MaxHullPrecision) .Delta(HullPrecisionDelta) .Value(this, &SConvexDecomposition::GetHullPrecision) .OnValueCommitted(this, &SConvexDecomposition::OnHullPrecisionCommitted) .OnValueChanged(this, &SConvexDecomposition::OnHullPrecisionChanged) ] ] +SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Center) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(8.0f, 0.0f, 8.0f, 0.0f) [ SNew(SButton) .Text( LOCTEXT("Apply_ConvexDecomp", "Apply") ) .OnClicked(this, &SConvexDecomposition::OnApplyDecomp) ] +SHorizontalBox::Slot() .AutoWidth() .Padding(8.0f, 0.0f, 8.0f, 0.0f) [ SNew(SButton) .Text( LOCTEXT("Defaults_ConvexDecomp", "Defaults") ) .OnClicked(this, &SConvexDecomposition::OnDefaults) ] ] ]
```

<a id="sym-1103873"></a>

## FStaticMeshDetails::IsApplyNeeded

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 435 · function

```
bool FStaticMeshDetails::IsApplyNeeded() const
```

AST · строки 435–440

```
437 Возвращает (LevelOfDetailSettings.IsValid() && LevelOfDetailSettings->IsApplyNeeded()) || (NaniteSettings.IsValid() && NaniteSettings->IsApplyNeeded())
```

<a id="sym-1103874"></a>

## FStaticMeshDetails::ApplyChanges

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 442 · function

```
void FStaticMeshDetails::ApplyChanges()
```

AST · строки 442–453

```
444 Если (LevelOfDetailSettings.IsValid())
446   Вызывает LevelOfDetailSettings->ApplyChanges()
449 Если (NaniteSettings.IsValid())
451   Вызывает NaniteSettings->ApplyChanges()
```

<a id="sym-1103875"></a>

## SConvexDecomposition::~SConvexDecomposition

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 455 · function

```
SConvexDecomposition::~SConvexDecomposition()
```

AST · строки 455–458

```
456 Пустое тело функции.
```

<a id="sym-1103876"></a>

## SConvexDecomposition::OnApplyDecomp

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 460 · function

```
FReply SConvexDecomposition::OnApplyDecomp()
```

AST · строки 460–465

```
462 Вызывает StaticMeshEditorPtr.Pin()->DoDecomp(CurrentHullCount, CurrentMaxVertsPerHullCount, CurrentHullPrecision)
464 Возвращает FReply::Handled()
```

<a id="sym-1103877"></a>

## SConvexDecomposition::OnDefaults

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 467 · function

```
FReply SConvexDecomposition::OnDefaults()
```

AST · строки 467–475

```
469 Записывает в CurrentHullCount значение DefaultHullCount
470 Записывает в CurrentHullPrecision значение DefaultHullPrecision
471 Записывает в CurrentMaxVertsPerHullCount значение DefaultVertsPerHull
474 Возвращает FReply::Handled()
```

<a id="sym-1103878"></a>

## SConvexDecomposition::OnHullCountCommitted

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 477 · function

```
void SConvexDecomposition::OnHullCountCommitted(uint32 InNewValue,ETextCommit::Type CommitInfo)
```

Передаёт управление OnHullCountChanged с аргументами InNewValue. Сам вызов записан как отдельная инструкция.

AST · строки 477–480

```
479 Вызывает OnHullCountChanged(InNewValue)
```

<a id="sym-1103879"></a>

## SConvexDecomposition::OnHullCountChanged

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 482 · function

```
void SConvexDecomposition::OnHullCountChanged(uint32 InNewValue)
```

Выполняет присваивание CurrentHullCount из InNewValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 482–485

```
484 Записывает в CurrentHullCount значение InNewValue
```

<a id="sym-1103880"></a>

## SConvexDecomposition::GetHullCount

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 487 · function

```
uint32 SConvexDecomposition::GetHullCount() const
```

AST · строки 487–490

```
489 Возвращает CurrentHullCount
```

<a id="sym-1103881"></a>

## SConvexDecomposition::OnHullPrecisionCommitted

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 492 · function

```
void SConvexDecomposition::OnHullPrecisionCommitted(uint32 InNewValue,ETextCommit::Type CommitInfo)
```

Передаёт управление OnHullPrecisionChanged с аргументами InNewValue. Сам вызов записан как отдельная инструкция.

AST · строки 492–495

```
494 Вызывает OnHullPrecisionChanged(InNewValue)
```

<a id="sym-1103882"></a>

## SConvexDecomposition::OnHullPrecisionChanged

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 497 · function

```
void SConvexDecomposition::OnHullPrecisionChanged(uint32 InNewValue)
```

Выполняет присваивание CurrentHullPrecision из InNewValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 497–500

```
499 Записывает в CurrentHullPrecision значение InNewValue
```

<a id="sym-1103883"></a>

## SConvexDecomposition::GetHullPrecision

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 502 · function

```
uint32 SConvexDecomposition::GetHullPrecision() const
```

AST · строки 502–505

```
504 Возвращает CurrentHullPrecision
```

<a id="sym-1103884"></a>

## SConvexDecomposition::OnVertsPerHullCountCommitted

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 507 · function

```
void SConvexDecomposition::OnVertsPerHullCountCommitted(int32 InNewValue,ETextCommit::Type CommitInfo)
```

Передаёт управление OnVertsPerHullCountChanged с аргументами InNewValue. Сам вызов записан как отдельная инструкция.

AST · строки 507–510

```
509 Вызывает OnVertsPerHullCountChanged(InNewValue)
```

<a id="sym-1103885"></a>

## SConvexDecomposition::OnVertsPerHullCountChanged

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 512 · function

```
void SConvexDecomposition::OnVertsPerHullCountChanged(int32 InNewValue)
```

Выполняет присваивание CurrentMaxVertsPerHullCount из InNewValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 512–515

```
514 Записывает в CurrentMaxVertsPerHullCount значение InNewValue
```

<a id="sym-1103886"></a>

## SConvexDecomposition::GetVertsPerHullCount

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 517 · function

```
int32 SConvexDecomposition::GetVertsPerHullCount() const
```

AST · строки 517–520

```
519 Возвращает CurrentMaxVertsPerHullCount
```

<a id="sym-1103887"></a>

## GetFeatureImportanceEnum

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 522 · function

```
UEnum & GetFeatureImportanceEnum()
```

Границы Ctags · строки 522–532

```
524 Объявляет — static UEnum* FeatureImportanceEnum = nullptr;
525 Если (FeatureImportanceEnum == nullptr)
527   Объявляет — FTopLevelAssetPath MeshFeatureImportanceEnumPath(TEXT("/Script/Engine"), TEXT("EMeshFeatureImportance"));
528   Записывает в FeatureImportanceEnum значение FindObject<UEnum>(MeshFeatureImportanceEnumPath)
529   Вызывает check(FeatureImportanceEnum)
531 Возвращает *FeatureImportanceEnum
```

<a id="sym-1103888"></a>

## GetTerminationCriterionEunum

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 534 · function

```
UEnum & GetTerminationCriterionEunum()
```

Границы Ctags · строки 534–544

```
536 Объявляет — static UEnum* EnumPtr = nullptr;
537 Если (EnumPtr == nullptr)
539   Объявляет — FTopLevelAssetPath StaticMeshReductionTerimationCriterionEnumPath(TEXT("/Script/Engine"), TEXT("EStaticMeshReductionTerimationCriterion"));
540   Записывает в EnumPtr значение FindObject<UEnum>(StaticMeshReductionTerimationCriterionEnumPath)
541   Вызывает check(EnumPtr)
543 Возвращает *EnumPtr
```

<a id="sym-1103889"></a>

## FillEnumOptions

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 546 · function

```
void FillEnumOptions(TArray<TSharedPtr<FString>> & OutStrings,UEnum & InEnum)
```

AST · строки 546–552

```
548 Цикл — for (int32 EnumIndex = 0; EnumIndex < InEnum.NumEnums() - 1; ++EnumIndex)
550   Вызывает OutStrings.Add(MakeShareable(new FString(InEnum.GetNameStringByIndex(EnumIndex))))
```

<a id="sym-1103890"></a>

## FMeshBuildSettingsLayout::FMeshBuildSettingsLayout

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 554 · function

```
FMeshBuildSettingsLayout::FMeshBuildSettingsLayout(TSharedRef<FLevelOfDetailSettingsLayout> InParentLODSettings,int32 InLODIndex)
```

AST · строки 554–559

```
555 Инициализирует — : ParentLODSettings( InParentLODSettings ) , LODIndex(InLODIndex)
557 Пустое тело функции.
```

<a id="sym-1103891"></a>

## FMeshBuildSettingsLayout::~FMeshBuildSettingsLayout

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 561 · function

```
FMeshBuildSettingsLayout::~FMeshBuildSettingsLayout()
```

AST · строки 561–563

```
562 Пустое тело функции.
```

<a id="sym-1103892"></a>

## FMeshBuildSettingsLayout::GenerateHeaderRowContent

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 565 · function

```
void FMeshBuildSettingsLayout::GenerateHeaderRowContent(FDetailWidgetRow & NodeRow)
```

AST · строки 565–573

```
567 Операция — NodeRow.NameContent() [ SNew( STextBlock ) .Text( LOCTEXT("MeshBuildSettings", "Build Settings") ) .Font( IDetailLayoutBuilder::GetDetailFont() ) ]
```

<a id="sym-1103893"></a>

## FMeshBuildSettingsLayout::GetCurrentDistanceFieldReplacementMeshPath

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 575 · function

```
FString FMeshBuildSettingsLayout::GetCurrentDistanceFieldReplacementMeshPath() const
```

AST · строки 575–578

```
577 Возвращает BuildSettings.DistanceFieldReplacementMesh ? BuildSettings.DistanceFieldReplacementMesh->GetPathName() : FString("")
```

<a id="sym-1103894"></a>

## FMeshBuildSettingsLayout::OnDistanceFieldReplacementMeshSelected

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 580 · function

```
void FMeshBuildSettingsLayout::OnDistanceFieldReplacementMeshSelected(const FAssetData & AssetData)
```

AST · строки 580–583

```
582 Записывает в BuildSettings.DistanceFieldReplacementMesh значение Cast<UStaticMesh>(AssetData.GetAsset())
```

<a id="sym-1103895"></a>

## FMeshBuildSettingsLayout::GenerateChildContent

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 585 · function

```
void FMeshBuildSettingsLayout::GenerateChildContent(IDetailChildrenBuilder & ChildrenBuilder)
```

AST · строки 585–942

```
588 Операция — ChildrenBuilder.AddCustomRow( LOCTEXT("RecomputeNormals", "Recompute Normals") ) .RowTag("RecomputeNormals") .NameContent() [ SNew(STextBlock) .Font( IDetailLayoutBuilder::GetDetailFont() ) .Text(LOCTEXT("RecomputeNormals", "Recompute Normals")) ] .ValueContent() [ SNew(SCheckBox) .IsChecked(this, &FMeshBuildSettingsLayout::ShouldRecomputeNormals) .OnCheckStateChanged(this, &FMeshBuildSettingsLayout::OnRecomputeNormalsChanged) ]
606 Операция — ChildrenBuilder.AddCustomRow( LOCTEXT("RecomputeTangents", "Recompute Tangents") ) .RowTag("RecomputeTangents") .NameContent() [ SNew(STextBlock) .Font( IDetailLayoutBuilder::GetDetailFont() ) .Text(LOCTEXT("RecomputeTangents", "Recompute Tangents")) ] .ValueContent() [ SNew(SCheckBox) .IsChecked(this, &FMeshBuildSettingsLayout::ShouldRecomputeTangents) .OnCheckStateChanged(this, &FMeshBuildSettingsLayout::OnRecomputeTangentsChanged) ]
623 Операция — ChildrenBuilder.AddCustomRow( LOCTEXT("UseMikkTSpace", "Use MikkTSpace Tangent Space") ) .RowTag("UseMikkTSpace") .NameContent() [ SNew(STextBlock) .Font( IDetailLayoutBuilder::GetDetailFont() ) .Text(LOCTEXT("UseMikkTSpace", "Use MikkTSpace Tangent Space")) ] .ValueContent() [ SNew(SCheckBox) .IsChecked(this, &FMeshBuildSettingsLayout::ShouldUseMikkTSpace) .OnCheckStateChanged(this, &FMeshBuildSettingsLayout::OnUseMikkTSpaceChanged) ]
640 Операция — ChildrenBuilder.AddCustomRow( LOCTEXT("ComputeWeightedNormals", "Compute Weighted Normals") ) .RowTag("ComputeWeightedNormals") .NameContent() [ SNew(STextBlock) .Font( IDetailLayoutBuilder::GetDetailFont() ) .Text(LOCTEXT("ComputeWeightedNormals", "Compute Weighted Normals")) ] .ValueContent() [ SNew(SCheckBox) .IsChecked(this, &FMeshBuildSettingsLayout::ShouldComputeWeightedNormals) .OnCheckStateChanged(this, &FMeshBuildSettingsLayout::OnComputeWeightedNormalsChanged) ]
657 Операция — ChildrenBuilder.AddCustomRow( LOCTEXT("RemoveDegenerates", "Remove Degenerates") ) .RowTag("RemoveDegenerates") .NameContent() [ SNew(STextBlock) .Font( IDetailLayoutBuilder::GetDetailFont() ) .Text(LOCTEXT("RemoveDegenerates", "Remove Degenerates")) ] .ValueContent() [ SNew(SCheckBox) .IsEnabled(this, &FMeshBuildSettingsLayout::IsRemoveDegeneratesDisabled) .IsChecked(this, &FMeshBuildSettingsLayout::ShouldRemoveDegenerates) .OnCheckStateChanged(this, &FMeshBuildSettingsLayout::OnRemoveDegeneratesChanged) ]
675 Операция — ChildrenBuilder.AddCustomRow( LOCTEXT("BuildReversedIndexBuffer", "Build Reversed Index Buffer") ) .RowTag("BuildReversedIndexBuffer") .NameContent() [ SNew(STextBlock) .Font( IDetailLayoutBuilder::GetDetailFont() ) .Text(LOCTEXT("BuildReversedIndexBuffer", "Build Reversed Index Buffer")) ] .ValueContent() [ SNew(SCheckBox) .IsChecked(this, &FMeshBuildSettingsLayout::ShouldBuildReversedIndexBuffer) .OnCheckStateChanged(this, &FMeshBuildSettingsLayout::OnBuildReversedIndexBufferChanged) ]
692 Операция — ChildrenBuilder.AddCustomRow(LOCTEXT("UseHighPrecisionTangentBasis", "Use High Precision Tangent Basis")) .RowTag("UseHighPrecisionTangentBasis") .NameContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("UseHighPrecisionTangentBasis", "Use High Precision Tangent Basis")) ] .ValueContent() [ SNew(SCheckBox) .IsChecked(this, &FMeshBuildSettingsLayout::ShouldUseHighPrecisionTangentBasis) .OnCheckStateChanged(this, &FMeshBuildSettingsLayout::OnUseHighPrecisionTangentBasisChanged) ]
709 Операция — ChildrenBuilder.AddCustomRow( LOCTEXT("UseFullPrecisionUVs", "Use Full Precision UVs") ) .RowTag("UseFullPrecisionUVs") .NameContent() [ SNew(STextBlock) .Font( IDetailLayoutBuilder::GetDetailFont() ) .Text(LOCTEXT("UseFullPrecisionUVs", "Use Full Precision UVs")) ] .ValueContent() [ SNew(SCheckBox) .IsChecked(this, &FMeshBuildSettingsLayout::ShouldUseFullPrecisionUVs) .OnCheckStateChanged(this, &FMeshBuildSettingsLayout::OnUseFullPrecisionUVsChanged) ]
726 Операция — ChildrenBuilder.AddCustomRow( LOCTEXT("UseBackwardsCompatibleF16TruncUVs", "UE4 Compatible UVs") ) .RowTag("UseBackwardsCompatibleF16TruncUVs") .NameContent() [ SNew(STextBlock) .Font( IDetailLayoutBuilder::GetDetailFont() ) .Text(LOCTEXT("UseBackwardsCompatibleF16TruncUVs", "UE4 Compatible UVs")) ] .ValueContent() [ SNew(SCheckBox) .IsChecked(this, &FMeshBuildSettingsLayout::ShouldUseBackwardsCompatibleF16TruncUVs) .OnCheckStateChanged(this, &FMeshBuildSettingsLayout::OnUseBackwardsCompatibleF16TruncUVsChanged) ]
743 Операция — ChildrenBuilder.AddCustomRow( LOCTEXT("GenerateLightmapUVs", "Generate Lightmap UVs") ) .RowTag("GenerateLightmapUVs") .NameContent() [ SNew(STextBlock) .Font( IDetailLayoutBuilder::GetDetailFont() ) .Text(LOCTEXT("GenerateLightmapUVs", "Generate Lightmap UVs")) ] .ValueContent() [ SNew(SCheckBox) .IsChecked(this, &FMeshBuildSettingsLayout::ShouldGenerateLightmapUVs) .OnCheckStateChanged(this, &FMeshBuildSettingsLayout::OnGenerateLightmapUVsChanged) ]
760 Операция — ChildrenBuilder.AddCustomRow( LOCTEXT("MinLightmapResolution", "Min Lightmap Resolution") ) .RowTag("MinLightmapResolution") .NameContent() [ SNew(STextBlock) .Font( IDetailLayoutBuilder::GetDetailFont() ) .Text(LOCTEXT("MinLightmapResolution", "Min Lightmap Resolution")) ] .ValueContent() [ SNew(SSpinBox<int32>) .Font( IDetailLayoutBuilder::GetDetailFont() ) .MinValue(1) .MaxValue(2048) .Value(this, &FMeshBuildSettingsLayout::GetMinLightmapResolution) .OnValueChanged(this, &FMeshBuildSettingsLayout::OnMinLightmapResolutionChanged) ]
780 Операция — ChildrenBuilder.AddCustomRow( LOCTEXT("SourceLightmapIndex", "Source Lightmap Index") ) .RowTag("SourceLightmapIndex") .NameContent() [ SNew(STextBlock) .Font( IDetailLayoutBuilder::GetDetailFont() ) .Text(LOCTEXT("SourceLightmapIndex", "Source Lightmap Index")) ] .ValueContent() [ SNew(SSpinBox<int32>) .Font( IDetailLayoutBuilder::GetDetailFont() ) .MinValue(0) .MaxValue(7) .Value(this, &FMeshBuildSettingsLayout::GetSrcLightmapIndex) .OnValueChanged(this, &FMeshBuildSettingsLayout::OnSrcLightmapIndexChanged) ]
800 Операция — ChildrenBuilder.AddCustomRow( LOCTEXT("DestinationLightmapIndex", "Destination Lightmap Index") ) .RowTag("DestinationLightmapIndex") .NameContent() [ SNew(STextBlock) .Font( IDetailLayoutBuilder::GetDetailFont() ) .Text(LOCTEXT("DestinationLightmapIndex", "Destination Lightmap Index")) ] .ValueContent() [ SNew(SSpinBox<int32>) .Font( IDetailLayoutBuilder::GetDetailFont() ) .MinValue(0) .MaxValue(7) .Value(this, &FMeshBuildSettingsLayout::GetDstLightmapIndex) .OnValueChanged(this, &FMeshBuildSettingsLayout::OnDstLightmapIndexChanged) ]
820 Операция — ChildrenBuilder.AddCustomRow(LOCTEXT("BuildScale", "Build Scale")) .RowTag("BuildScale") .NameContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("BuildScale", "Build Scale")) .ToolTipText( LOCTEXT("BuildScale_ToolTip", "The local scale applied when building the mesh") ) ] .ValueContent() .MinDesiredWidth(125.0f * 3.0f) .MaxDesiredWidth(125.0f * 3.0f) [ SNew(SVectorInputBox) .X(this, &FMeshBuildSettingsLayout::GetBuildScaleX) .Y(this, &FMeshBuildSettingsLayout::GetBuildScaleY) .Z(this, &FMeshBuildSettingsLayout::GetBuildScaleZ) .bColorAxisLabels(false) .AllowSpin(false) .OnXCommitted(this, &FMeshBuildSettingsLayout::OnBuildScaleXChanged) .OnYCommitted(this, &FMeshBuildSettingsLayout::OnBuildScaleYChanged) .OnZCommitted(this, &FMeshBuildSettingsLayout::OnBuildScaleZChanged) .Font(IDetailLayoutBuilder::GetDetailFont()) ]
847 Операция — ChildrenBuilder.AddCustomRow( LOCTEXT("DistanceFieldResolutionScale", "Distance Field Resolution Scale") ) .RowTag("DistanceFieldResolutionScale") .NameContent() [ SNew(STextBlock) .Font( IDetailLayoutBuilder::GetDetailFont() ) .Text(LOCTEXT("DistanceFieldResolutionScale", "Distance Field Resolution Scale")) ] .ValueContent() [ SNew(SSpinBox<float>) .Font( IDetailLayoutBuilder::GetDetailFont() ) .MinValue(0.0f) .MaxValue(100.0f) .Value(this, &FMeshBuildSettingsLayout::GetDistanceFieldResolutionScale) .OnValueChanged(this, &FMeshBuildSettingsLayout::OnDistanceFieldResolutionScaleChanged) .OnValueCommitted(this, &FMeshBuildSettingsLayout::OnDistanceFieldResolutionScaleCommitted) ]
868 Операция — ChildrenBuilder.AddCustomRow( LOCTEXT("GenerateDistanceFieldAsIfTwoSided", "Two-Sided Distance Field Generation") ) .RowTag("GenerateDistanceFieldAsIfTwoSided") .NameContent() [ SNew(STextBlock) .Font( IDetailLayoutBuilder::GetDetailFont() ) .Text(LOCTEXT("GenerateDistanceFieldAsIfTwoSided", "Two-Sided Distance Field Generation")) ] .ValueContent() [ SNew(SCheckBox) .IsChecked(this, &FMeshBuildSettingsLayout::ShouldGenerateDistanceFieldAsIfTwoSided) .OnCheckStateChanged(this, &FMeshBuildSettingsLayout::OnGenerateDistanceFieldAsIfTwoSidedChanged) ]
885 Объявляет — TSharedRef<SWidget> PropWidget = SNew(SObjectPropertyEntryBox) .AllowedClass(UStaticMesh::StaticClass()) .AllowClear(true) .ObjectPath(this, &FMeshBuildSettingsLayout::GetCurrentDistanceFieldReplacementMeshPath) .OnObjectChanged(this, &FMeshBuildSettingsLayout::OnDistanceFieldReplacementMeshSelected);
891 Операция — ChildrenBuilder.AddCustomRow( LOCTEXT("DistanceFieldReplacementMesh", "Distance Field Replacement Mesh") ) .RowTag("DistanceFieldReplacementMesh") .NameContent() [ SNew(STextBlock) .Font( IDetailLayoutBuilder::GetDetailFont() ) .Text(LOCTEXT("DistanceFieldReplacementMesh", "Distance Field Replacement Mesh")) ] .ValueContent() [ PropWidget ]
906 Операция — ChildrenBuilder.AddCustomRow(LOCTEXT("MaxLumenMeshCards", "Max Lumen Mesh Cards")) .RowTag("MaxLumenMeshCards") .NameContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("MaxLumenMeshCards", "Max Lumen Mesh Cards")) ] .ValueContent() [ SNew(SSpinBox<int32>) .Font(IDetailLayoutBuilder::GetDetailFont()) .MinValue(0) .MaxValue(32) .Value(this, &FMeshBuildSettingsLayout::GetMaxLumenMeshCards) .OnValueChanged(this, &FMeshBuildSettingsLayout::OnMaxLumenMeshCardsChanged) .OnValueCommitted(this, &FMeshBuildSettingsLayout::OnMaxLumenMeshCardsCommitted) ]
927 Операция — ChildrenBuilder.AddCustomRow( LOCTEXT("ApplyChanges", "Apply Changes") ) .RowTag("ApplyChanges") .ValueContent() .HAlign(HAlign_Left) [ SNew(SButton) .OnClicked(this, &FMeshBuildSettingsLayout::OnApplyChanges) .IsEnabled(ParentLODSettings.Pin().ToSharedRef(), &FLevelOfDetailSettingsLayout::IsApplyNeeded) [ SNew( STextBlock ) .Text(LOCTEXT("ApplyChanges", "Apply Changes")) .Font( IDetailLayoutBuilder::GetDetailFont() ) ] ]
```

<a id="sym-1103896"></a>

## FMeshBuildSettingsLayout::UpdateSettings

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 944 · function

```
void FMeshBuildSettingsLayout::UpdateSettings(const FMeshBuildSettings & InSettings)
```

Выполняет присваивание BuildSettings из InSettings. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 944–947

```
946 Записывает в BuildSettings значение InSettings
```

<a id="sym-1103897"></a>

## FMeshBuildSettingsLayout::OnApplyChanges

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 949 · function

```
FReply FMeshBuildSettingsLayout::OnApplyChanges()
```

AST · строки 949–956

```
951 Если ( ParentLODSettings.IsValid() )
953   Вызывает ParentLODSettings.Pin()->ApplyChanges()
955 Возвращает FReply::Handled()
```

<a id="sym-1103898"></a>

## FMeshBuildSettingsLayout::ShouldRecomputeNormals

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 958 · function

```
ECheckBoxState FMeshBuildSettingsLayout::ShouldRecomputeNormals() const
```

Выбирает возвращаемое выражение по условию BuildSettings.bRecomputeNormals. При истинном условии вычисляется ECheckBoxState::Checked, при ложном — ECheckBoxState::Unchecked.

AST · строки 958–961

```
960 Возвращает BuildSettings.bRecomputeNormals ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1103899"></a>

## FMeshBuildSettingsLayout::ShouldRecomputeTangents

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 963 · function

```
ECheckBoxState FMeshBuildSettingsLayout::ShouldRecomputeTangents() const
```

Выбирает возвращаемое выражение по условию BuildSettings.bRecomputeTangents. При истинном условии вычисляется ECheckBoxState::Checked, при ложном — ECheckBoxState::Unchecked.

AST · строки 963–966

```
965 Возвращает BuildSettings.bRecomputeTangents ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1103900"></a>

## FMeshBuildSettingsLayout::ShouldUseMikkTSpace

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 968 · function

```
ECheckBoxState FMeshBuildSettingsLayout::ShouldUseMikkTSpace() const
```

Выбирает возвращаемое выражение по условию BuildSettings.bUseMikkTSpace. При истинном условии вычисляется ECheckBoxState::Checked, при ложном — ECheckBoxState::Unchecked.

AST · строки 968–971

```
970 Возвращает BuildSettings.bUseMikkTSpace ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1103901"></a>

## FMeshBuildSettingsLayout::ShouldComputeWeightedNormals

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 973 · function

```
ECheckBoxState FMeshBuildSettingsLayout::ShouldComputeWeightedNormals() const
```

Выбирает возвращаемое выражение по условию BuildSettings.bComputeWeightedNormals. При истинном условии вычисляется ECheckBoxState::Checked, при ложном — ECheckBoxState::Unchecked.

AST · строки 973–976

```
975 Возвращает BuildSettings.bComputeWeightedNormals ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1103902"></a>

## FMeshBuildSettingsLayout::ShouldRemoveDegenerates

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 978 · function

```
ECheckBoxState FMeshBuildSettingsLayout::ShouldRemoveDegenerates() const
```

Выбирает возвращаемое выражение по условию BuildSettings.bRemoveDegenerates. При истинном условии вычисляется ECheckBoxState::Checked, при ложном — ECheckBoxState::Unchecked.

AST · строки 978–981

```
980 Возвращает BuildSettings.bRemoveDegenerates ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1103903"></a>

## FMeshBuildSettingsLayout::ShouldBuildReversedIndexBuffer

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 983 · function

```
ECheckBoxState FMeshBuildSettingsLayout::ShouldBuildReversedIndexBuffer() const
```

Выбирает возвращаемое выражение по условию BuildSettings.bBuildReversedIndexBuffer. При истинном условии вычисляется ECheckBoxState::Checked, при ложном — ECheckBoxState::Unchecked.

AST · строки 983–986

```
985 Возвращает BuildSettings.bBuildReversedIndexBuffer ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1103904"></a>

## FMeshBuildSettingsLayout::ShouldUseHighPrecisionTangentBasis

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 988 · function

```
ECheckBoxState FMeshBuildSettingsLayout::ShouldUseHighPrecisionTangentBasis() const
```

Выбирает возвращаемое выражение по условию BuildSettings.bUseHighPrecisionTangentBasis. При истинном условии вычисляется ECheckBoxState::Checked, при ложном — ECheckBoxState::Unchecked.

AST · строки 988–991

```
990 Возвращает BuildSettings.bUseHighPrecisionTangentBasis ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1103905"></a>

## FMeshBuildSettingsLayout::ShouldUseFullPrecisionUVs

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 993 · function

```
ECheckBoxState FMeshBuildSettingsLayout::ShouldUseFullPrecisionUVs() const
```

Выбирает возвращаемое выражение по условию BuildSettings.bUseFullPrecisionUVs. При истинном условии вычисляется ECheckBoxState::Checked, при ложном — ECheckBoxState::Unchecked.

AST · строки 993–996

```
995 Возвращает BuildSettings.bUseFullPrecisionUVs ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1103906"></a>

## FMeshBuildSettingsLayout::ShouldUseBackwardsCompatibleF16TruncUVs

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 998 · function

```
ECheckBoxState FMeshBuildSettingsLayout::ShouldUseBackwardsCompatibleF16TruncUVs() const
```

Выбирает возвращаемое выражение по условию BuildSettings.bUseBackwardsCompatibleF16TruncUVs. При истинном условии вычисляется ECheckBoxState::Checked, при ложном — ECheckBoxState::Unchecked.

AST · строки 998–1001

```
1000 Возвращает BuildSettings.bUseBackwardsCompatibleF16TruncUVs ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1103907"></a>

## FMeshBuildSettingsLayout::ShouldGenerateLightmapUVs

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 1003 · function

```
ECheckBoxState FMeshBuildSettingsLayout::ShouldGenerateLightmapUVs() const
```

Выбирает возвращаемое выражение по условию BuildSettings.bGenerateLightmapUVs. При истинном условии вычисляется ECheckBoxState::Checked, при ложном — ECheckBoxState::Unchecked.

AST · строки 1003–1006

```
1005 Возвращает BuildSettings.bGenerateLightmapUVs ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1103908"></a>

## FMeshBuildSettingsLayout::ShouldGenerateDistanceFieldAsIfTwoSided

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 1008 · function

```
ECheckBoxState FMeshBuildSettingsLayout::ShouldGenerateDistanceFieldAsIfTwoSided() const
```

Выбирает возвращаемое выражение по условию BuildSettings.bGenerateDistanceFieldAsIfTwoSided. При истинном условии вычисляется ECheckBoxState::Checked, при ложном — ECheckBoxState::Unchecked.

AST · строки 1008–1011

```
1010 Возвращает BuildSettings.bGenerateDistanceFieldAsIfTwoSided ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1103909"></a>

## FMeshBuildSettingsLayout::IsRemoveDegeneratesDisabled

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 1013 · function

```
bool FMeshBuildSettingsLayout::IsRemoveDegeneratesDisabled() const
```

AST · строки 1013–1021

```
1015 Если (TSharedPtr<FLevelOfDetailSettingsLayout> LODSettingsLayout = ParentLODSettings.Pin())
1017   Возвращает !LODSettingsLayout->IsNaniteEnabled()
1020 Возвращает true
```

<a id="sym-1103910"></a>

## FMeshBuildSettingsLayout::GetMinLightmapResolution

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 1023 · function

```
int32 FMeshBuildSettingsLayout::GetMinLightmapResolution() const
```

AST · строки 1023–1026

```
1025 Возвращает BuildSettings.MinLightmapResolution
```

<a id="sym-1103911"></a>

## FMeshBuildSettingsLayout::GetSrcLightmapIndex

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 1028 · function

```
int32 FMeshBuildSettingsLayout::GetSrcLightmapIndex() const
```

AST · строки 1028–1031

```
1030 Возвращает BuildSettings.SrcLightmapIndex
```

<a id="sym-1103912"></a>

## FMeshBuildSettingsLayout::GetDstLightmapIndex

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 1033 · function

```
int32 FMeshBuildSettingsLayout::GetDstLightmapIndex() const
```

AST · строки 1033–1036

```
1035 Возвращает BuildSettings.DstLightmapIndex
```

<a id="sym-1103913"></a>

## FMeshBuildSettingsLayout::GetBuildScaleX

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 1038 · function

```
TOptional<float> FMeshBuildSettingsLayout::GetBuildScaleX() const
```

AST · строки 1038–1041

```
1040 Возвращает static_cast<float>(BuildSettings.BuildScale3D.X)
```

<a id="sym-1103914"></a>

## FMeshBuildSettingsLayout::GetBuildScaleY

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 1043 · function

```
TOptional<float> FMeshBuildSettingsLayout::GetBuildScaleY() const
```

AST · строки 1043–1046

```
1045 Возвращает static_cast<float>(BuildSettings.BuildScale3D.Y)
```

<a id="sym-1103915"></a>

## FMeshBuildSettingsLayout::GetBuildScaleZ

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 1048 · function

```
TOptional<float> FMeshBuildSettingsLayout::GetBuildScaleZ() const
```

AST · строки 1048–1051

```
1050 Возвращает static_cast<float>(BuildSettings.BuildScale3D.Z)
```

<a id="sym-1103916"></a>

## FMeshBuildSettingsLayout::GetDistanceFieldResolutionScale

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 1053 · function

```
float FMeshBuildSettingsLayout::GetDistanceFieldResolutionScale() const
```

AST · строки 1053–1056

```
1055 Возвращает BuildSettings.DistanceFieldResolutionScale
```

<a id="sym-1103917"></a>

## FMeshBuildSettingsLayout::GetMaxLumenMeshCards

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 1058 · function

```
int32 FMeshBuildSettingsLayout::GetMaxLumenMeshCards() const
```

AST · строки 1058–1061

```
1060 Возвращает BuildSettings.MaxLumenMeshCards
```

<a id="sym-1103918"></a>

## FMeshBuildSettingsLayout::OnRecomputeNormalsChanged

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 1063 · function

```
void FMeshBuildSettingsLayout::OnRecomputeNormalsChanged(ECheckBoxState NewState)
```

AST · строки 1063–1074

```
1065 Объявляет — const bool bRecomputeNormals = (NewState == ECheckBoxState::Checked) ? true : false;
1066 Если (BuildSettings.bRecomputeNormals != bRecomputeNormals)
1068   Если (FEngineAnalytics::IsAvailable())
1070     Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.StaticMesh.BuildSettings"), TEXT("bRecomputeNormals"), bRecomputeNormals ? TEXT("True") : TEXT("False"))
1072   Записывает в BuildSettings.bRecomputeNormals значение bRecomputeNormals
```

<a id="sym-1103919"></a>

## FMeshBuildSettingsLayout::OnRecomputeTangentsChanged

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 1076 · function

```
void FMeshBuildSettingsLayout::OnRecomputeTangentsChanged(ECheckBoxState NewState)
```

AST · строки 1076–1087

```
1078 Объявляет — const bool bRecomputeTangents = (NewState == ECheckBoxState::Checked) ? true : false;
1079 Если (BuildSettings.bRecomputeTangents != bRecomputeTangents)
1081   Если (FEngineAnalytics::IsAvailable())
1083     Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.StaticMesh.BuildSettings"), TEXT("bRecomputeTangents"), bRecomputeTangents ? TEXT("True") : TEXT("False"))
1085   Записывает в BuildSettings.bRecomputeTangents значение bRecomputeTangents
```

<a id="sym-1103920"></a>

## FMeshBuildSettingsLayout::OnUseMikkTSpaceChanged

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 1089 · function

```
void FMeshBuildSettingsLayout::OnUseMikkTSpaceChanged(ECheckBoxState NewState)
```

AST · строки 1089–1096

```
1091 Объявляет — const bool bUseMikkTSpace = (NewState == ECheckBoxState::Checked) ? true : false;
1092 Если (BuildSettings.bUseMikkTSpace != bUseMikkTSpace)
1094   Записывает в BuildSettings.bUseMikkTSpace значение bUseMikkTSpace
```

<a id="sym-1103921"></a>

## FMeshBuildSettingsLayout::OnComputeWeightedNormalsChanged

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 1098 · function

```
void FMeshBuildSettingsLayout::OnComputeWeightedNormalsChanged(ECheckBoxState NewState)
```

AST · строки 1098–1109

```
1100 Объявляет — const bool bComputeWeightedNormals = (NewState == ECheckBoxState::Checked) ? true : false;
1101 Если (BuildSettings.bComputeWeightedNormals != bComputeWeightedNormals)
1103   Если (FEngineAnalytics::IsAvailable())
1105     Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.StaticMesh.BuildSettings"), TEXT("bComputeWeightedNormals"), bComputeWeightedNormals ? TEXT("True") : TEXT("False"))
1107   Записывает в BuildSettings.bComputeWeightedNormals значение bComputeWeightedNormals
```

<a id="sym-1103922"></a>

## FMeshBuildSettingsLayout::OnRemoveDegeneratesChanged

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 1111 · function

```
void FMeshBuildSettingsLayout::OnRemoveDegeneratesChanged(ECheckBoxState NewState)
```

AST · строки 1111–1122

```
1113 Объявляет — const bool bRemoveDegenerates = (NewState == ECheckBoxState::Checked) ? true : false;
1114 Если (BuildSettings.bRemoveDegenerates != bRemoveDegenerates)
1116   Если (FEngineAnalytics::IsAvailable())
1118     Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.StaticMesh.BuildSettings"), TEXT("bRemoveDegenerates"), bRemoveDegenerates ? TEXT("True") : TEXT("False"))
1120   Записывает в BuildSettings.bRemoveDegenerates значение bRemoveDegenerates
```

<a id="sym-1103923"></a>

## FMeshBuildSettingsLayout::OnBuildReversedIndexBufferChanged

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 1124 · function

```
void FMeshBuildSettingsLayout::OnBuildReversedIndexBufferChanged(ECheckBoxState NewState)
```

AST · строки 1124–1135

```
1126 Объявляет — const bool bBuildReversedIndexBuffer = (NewState == ECheckBoxState::Checked) ? true : false;
1127 Если (BuildSettings.bBuildReversedIndexBuffer != bBuildReversedIndexBuffer)
1129   Если (FEngineAnalytics::IsAvailable())
1131     Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.StaticMesh.BuildSettings"), TEXT("bBuildReversedIndexBuffer"), bBuildReversedIndexBuffer ? TEXT("True") : TEXT("False"))
1133   Записывает в BuildSettings.bBuildReversedIndexBuffer значение bBuildReversedIndexBuffer
```

<a id="sym-1103924"></a>

## FMeshBuildSettingsLayout::OnUseHighPrecisionTangentBasisChanged

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 1137 · function

```
void FMeshBuildSettingsLayout::OnUseHighPrecisionTangentBasisChanged(ECheckBoxState NewState)
```

AST · строки 1137–1148

```
1139 Объявляет — const bool bUseHighPrecisionTangents = (NewState == ECheckBoxState::Checked) ? true : false;
1140 Если (BuildSettings.bUseHighPrecisionTangentBasis != bUseHighPrecisionTangents)
1142   Если (FEngineAnalytics::IsAvailable())
1144     Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.StaticMesh.BuildSettings"), TEXT("bUseHighPrecisionTangentBasis"), bUseHighPrecisionTangents ? TEXT("True") : TEXT("False"))
1146   Записывает в BuildSettings.bUseHighPrecisionTangentBasis значение bUseHighPrecisionTangents
```

<a id="sym-1103925"></a>

## FMeshBuildSettingsLayout::OnUseFullPrecisionUVsChanged

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 1150 · function

```
void FMeshBuildSettingsLayout::OnUseFullPrecisionUVsChanged(ECheckBoxState NewState)
```

AST · строки 1150–1161

```
1152 Объявляет — const bool bUseFullPrecisionUVs = (NewState == ECheckBoxState::Checked) ? true : false;
1153 Если (BuildSettings.bUseFullPrecisionUVs != bUseFullPrecisionUVs)
1155   Если (FEngineAnalytics::IsAvailable())
1157     Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.StaticMesh.BuildSettings"), TEXT("bUseFullPrecisionUVs"), bUseFullPrecisionUVs ? TEXT("True") : TEXT("False"))
1159   Записывает в BuildSettings.bUseFullPrecisionUVs значение bUseFullPrecisionUVs
```

<a id="sym-1103926"></a>

## FMeshBuildSettingsLayout::OnUseBackwardsCompatibleF16TruncUVsChanged

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 1163 · function

```
void FMeshBuildSettingsLayout::OnUseBackwardsCompatibleF16TruncUVsChanged(ECheckBoxState NewState)
```

AST · строки 1163–1174

```
1165 Объявляет — const bool bUseBackwardsCompatibleF16TruncUVs = (NewState == ECheckBoxState::Checked) ? true : false;
1166 Если (BuildSettings.bUseBackwardsCompatibleF16TruncUVs != bUseBackwardsCompatibleF16TruncUVs)
1168   Если (FEngineAnalytics::IsAvailable())
1170     Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.StaticMesh.BuildSettings"), TEXT("bUseBackwardsCompatibleF16TruncUVs"), bUseBackwardsCompatibleF16TruncUVs ? TEXT("True") : TEXT("False"))
1172   Записывает в BuildSettings.bUseBackwardsCompatibleF16TruncUVs значение bUseBackwardsCompatibleF16TruncUVs
```

<a id="sym-1103927"></a>

## FMeshBuildSettingsLayout::OnGenerateLightmapUVsChanged

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 1176 · function

```
void FMeshBuildSettingsLayout::OnGenerateLightmapUVsChanged(ECheckBoxState NewState)
```

AST · строки 1176–1187

```
1178 Объявляет — const bool bGenerateLightmapUVs = (NewState == ECheckBoxState::Checked) ? true : false;
1179 Если (BuildSettings.bGenerateLightmapUVs != bGenerateLightmapUVs)
1181   Если (FEngineAnalytics::IsAvailable())
1183     Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.StaticMesh.BuildSettings"), TEXT("bGenerateLightmapUVs"), bGenerateLightmapUVs ? TEXT("True") : TEXT("False"))
1185   Записывает в BuildSettings.bGenerateLightmapUVs значение bGenerateLightmapUVs
```

<a id="sym-1103928"></a>

## FMeshBuildSettingsLayout::OnGenerateDistanceFieldAsIfTwoSidedChanged

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 1189 · function

```
void FMeshBuildSettingsLayout::OnGenerateDistanceFieldAsIfTwoSidedChanged(ECheckBoxState NewState)
```

AST · строки 1189–1200

```
1191 Объявляет — const bool bGenerateDistanceFieldAsIfTwoSided = (NewState == ECheckBoxState::Checked) ? true : false;
1192 Если (BuildSettings.bGenerateDistanceFieldAsIfTwoSided != bGenerateDistanceFieldAsIfTwoSided)
1194   Если (FEngineAnalytics::IsAvailable())
1196     Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.StaticMesh.BuildSettings"), TEXT("bGenerateDistanceFieldAsIfTwoSided"), bGenerateDistanceFieldAsIfTwoSided ? TEXT("True") : TEXT("False"))
1198   Записывает в BuildSettings.bGenerateDistanceFieldAsIfTwoSided значение bGenerateDistanceFieldAsIfTwoSided
```

<a id="sym-1103929"></a>

## FMeshBuildSettingsLayout::OnMinLightmapResolutionChanged

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 1202 · function

```
void FMeshBuildSettingsLayout::OnMinLightmapResolutionChanged(int32 NewValue)
```

AST · строки 1202–1212

```
1204 Если (BuildSettings.MinLightmapResolution != NewValue)
1206   Если (FEngineAnalytics::IsAvailable())
1208     Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.StaticMesh.BuildSettings"), TEXT("MinLightmapResolution"), FString::Printf(TEXT("%i"), NewValue))
1210   Записывает в BuildSettings.MinLightmapResolution значение NewValue
```

<a id="sym-1103930"></a>

## FMeshBuildSettingsLayout::OnSrcLightmapIndexChanged

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 1214 · function

```
void FMeshBuildSettingsLayout::OnSrcLightmapIndexChanged(int32 NewValue)
```

AST · строки 1214–1224

```
1216 Если (BuildSettings.SrcLightmapIndex != NewValue)
1218   Если (FEngineAnalytics::IsAvailable())
1220     Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.StaticMesh.BuildSettings"), TEXT("SrcLightmapIndex"), FString::Printf(TEXT("%i"), NewValue))
1222   Записывает в BuildSettings.SrcLightmapIndex значение NewValue
```

<a id="sym-1103931"></a>

## FMeshBuildSettingsLayout::OnDstLightmapIndexChanged

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 1226 · function

```
void FMeshBuildSettingsLayout::OnDstLightmapIndexChanged(int32 NewValue)
```

AST · строки 1226–1236

```
1228 Если (BuildSettings.DstLightmapIndex != NewValue)
1230   Если (FEngineAnalytics::IsAvailable())
1232     Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.StaticMesh.BuildSettings"), TEXT("DstLightmapIndex"), FString::Printf(TEXT("%i"), NewValue))
1234   Записывает в BuildSettings.DstLightmapIndex значение NewValue
```

<a id="sym-1103932"></a>

## FMeshBuildSettingsLayout::OnBuildScaleXChanged

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 1238 · function

```
void FMeshBuildSettingsLayout::OnBuildScaleXChanged(float NewScaleX,ETextCommit::Type TextCommitType)
```

AST · строки 1238–1248

```
1240 Если (!FMath::IsNearlyEqual(NewScaleX, 0.0f) && BuildSettings.BuildScale3D.X != NewScaleX)
1242   Если (FEngineAnalytics::IsAvailable())
1244     Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.StaticMesh.BuildSettings"), TEXT("BuildScale3D.X"), FString::Printf(TEXT("%.3f"), NewScaleX))
1246   Записывает в BuildSettings.BuildScale3D.X значение NewScaleX
```

<a id="sym-1103933"></a>

## FMeshBuildSettingsLayout::OnBuildScaleYChanged

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 1250 · function

```
void FMeshBuildSettingsLayout::OnBuildScaleYChanged(float NewScaleY,ETextCommit::Type TextCommitType)
```

AST · строки 1250–1260

```
1252 Если (!FMath::IsNearlyEqual(NewScaleY, 0.0f) && BuildSettings.BuildScale3D.Y != NewScaleY)
1254   Если (FEngineAnalytics::IsAvailable())
1256     Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.StaticMesh.BuildSettings"), TEXT("BuildScale3D.Y"), FString::Printf(TEXT("%.3f"), NewScaleY))
1258   Записывает в BuildSettings.BuildScale3D.Y значение NewScaleY
```

<a id="sym-1103934"></a>

## FMeshBuildSettingsLayout::OnBuildScaleZChanged

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 1262 · function

```
void FMeshBuildSettingsLayout::OnBuildScaleZChanged(float NewScaleZ,ETextCommit::Type TextCommitType)
```

AST · строки 1262–1272

```
1264 Если (!FMath::IsNearlyEqual(NewScaleZ, 0.0f) && BuildSettings.BuildScale3D.Z != NewScaleZ)
1266   Если (FEngineAnalytics::IsAvailable())
1268     Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.StaticMesh.BuildSettings"), TEXT("BuildScale3D.Z"), FString::Printf(TEXT("%.3f"), NewScaleZ))
1270   Записывает в BuildSettings.BuildScale3D.Z значение NewScaleZ
```

<a id="sym-1103935"></a>

## FMeshBuildSettingsLayout::OnDistanceFieldResolutionScaleChanged

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 1274 · function

```
void FMeshBuildSettingsLayout::OnDistanceFieldResolutionScaleChanged(float NewValue)
```

Выполняет присваивание BuildSettings.DistanceFieldResolutionScale из NewValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1274–1277

```
1276 Записывает в BuildSettings.DistanceFieldResolutionScale значение NewValue
```

<a id="sym-1103936"></a>

## FMeshBuildSettingsLayout::OnDistanceFieldResolutionScaleCommitted

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 1279 · function

```
void FMeshBuildSettingsLayout::OnDistanceFieldResolutionScaleCommitted(float NewValue,ETextCommit::Type TextCommitType)
```

AST · строки 1279–1286

```
1281 Если (FEngineAnalytics::IsAvailable())
1283   Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.StaticMesh.BuildSettings"), TEXT("DistanceFieldResolutionScale"), FString::Printf(TEXT("%.3f"), NewValue))
1285 Вызывает OnDistanceFieldResolutionScaleChanged(NewValue)
```

<a id="sym-1103937"></a>

## FMeshBuildSettingsLayout::OnMaxLumenMeshCardsChanged

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 1288 · function

```
void FMeshBuildSettingsLayout::OnMaxLumenMeshCardsChanged(int32 NewValue)
```

Выполняет присваивание BuildSettings.MaxLumenMeshCards из NewValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1288–1291

```
1290 Записывает в BuildSettings.MaxLumenMeshCards значение NewValue
```

<a id="sym-1103938"></a>

## FMeshBuildSettingsLayout::OnMaxLumenMeshCardsCommitted

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 1293 · function

```
void FMeshBuildSettingsLayout::OnMaxLumenMeshCardsCommitted(int32 NewValue,ETextCommit::Type TextCommitType)
```

AST · строки 1293–1300

```
1295 Если (FEngineAnalytics::IsAvailable())
1297   Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.StaticMesh.BuildSettings"), TEXT("MaxLumenMeshCards"), FString::Printf(TEXT("%d"), NewValue))
1299 Вызывает OnMaxLumenMeshCardsChanged(NewValue)
```

<a id="sym-1103939"></a>

## FMeshReductionSettingsLayout::FMeshReductionSettingsLayout

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 1303 · function

```
FMeshReductionSettingsLayout::FMeshReductionSettingsLayout(TSharedRef<FLevelOfDetailSettingsLayout> InParentLODSettings,int32 InCurrentLODIndex,bool InCanReduceMyself)
```

AST · строки 1303–1314

```
1304 Инициализирует — : ParentLODSettings( InParentLODSettings ) , CurrentLODIndex(InCurrentLODIndex) , bCanReduceMyself(InCanReduceMyself)
1309 Вызывает FillEnumOptions(ImportanceOptions, GetFeatureImportanceEnum())
1311 Вызывает FillEnumOptions(TerminationOptions, GetTerminationCriterionEunum())
1313 Записывает в bUseQuadricSimplifier значение UseNativeToolLayout()
```

<a id="sym-1103940"></a>

## FMeshReductionSettingsLayout::~FMeshReductionSettingsLayout

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 1316 · function

```
FMeshReductionSettingsLayout::~FMeshReductionSettingsLayout()
```

AST · строки 1316–1318

```
1317 Пустое тело функции.
```

<a id="sym-1103941"></a>

## FMeshReductionSettingsLayout::GenerateHeaderRowContent

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 1320 · function

```
void FMeshReductionSettingsLayout::GenerateHeaderRowContent(FDetailWidgetRow & NodeRow)
```

AST · строки 1320–1328

```
1322 Операция — NodeRow.NameContent() [ SNew( STextBlock ) .Text( LOCTEXT("MeshReductionSettings", "Reduction Settings") ) .Font( IDetailLayoutBuilder::GetDetailFont() ) ]
```

<a id="sym-1103942"></a>

## FMeshReductionSettingsLayout::UseNativeToolLayout

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 1330 · function

```
bool FMeshReductionSettingsLayout::UseNativeToolLayout() const
```

AST · строки 1330–1341

```
1333 Объявляет — IMeshReduction* ReductionModule = FModuleManager::Get().LoadModuleChecked<IMeshReductionManagerModule>("MeshReductionInterface").GetStaticMeshReductionInterface();
1335 Объявляет — FString VersionString = ReductionModule->GetVersionString();
1336 Объявляет — TArray<FString> SplitVersionString;
1337 Вызывает VersionString.ParseIntoArray(SplitVersionString, TEXT("_"), true)
1339 Объявляет — bool bUseQuadricSimplier = SplitVersionString[0].Equals("QuadricMeshReduction");
1340 Возвращает bUseQuadricSimplier
```

<a id="sym-1103943"></a>

## FMeshReductionSettingsLayout::GetTriangleCriterionVisibility

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 1343 · function

```
EVisibility FMeshReductionSettingsLayout::GetTriangleCriterionVisibility() const
```

AST · строки 1343–1358

```
1345 Объявляет — EVisibility VisibilityValue;
1346 Если (!bUseQuadricSimplifier || ReductionSettings.TerminationCriterion == EStaticMeshReductionTerimationCriterion::Triangles || ReductionSettings.TerminationCriterion == EStaticMeshReductionTerimationCriterion::Any)
1350   Записывает в VisibilityValue значение EVisibility::Visible
1352 Иначе
1354   Записывает в VisibilityValue значение EVisibility::Hidden
1356 Возвращает VisibilityValue
```

<a id="sym-1103944"></a>

## FMeshReductionSettingsLayout::GetVertexCriterionVisibility

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 1361 · function

```
EVisibility FMeshReductionSettingsLayout::GetVertexCriterionVisibility() const
```

AST · строки 1361–1376

```
1363 Объявляет — EVisibility VisibilityValue;
1364 Если (!bUseQuadricSimplifier || ReductionSettings.TerminationCriterion == EStaticMeshReductionTerimationCriterion::Vertices || ReductionSettings.TerminationCriterion == EStaticMeshReductionTerimationCriterion::Any)
1368   Записывает в VisibilityValue значение EVisibility::Visible
1370 Иначе
1372   Записывает в VisibilityValue значение EVisibility::Hidden
1374 Возвращает VisibilityValue
```

<a id="sym-1103945"></a>

## FMeshReductionSettingsLayout::GenerateChildContent

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 1379 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void FMeshReductionSettingsLayout::GenerateChildContent(IDetailChildrenBuilder & ChildrenBuilder)
```

AST · строки 1379–1717

```
1382 Если (bUseQuadricSimplifier)
1386   Операция — ChildrenBuilder.AddCustomRow(LOCTEXT("Termination_MeshSimplification", "Termination")) .NameContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("Termination_MeshSimplification", "Termination")) ] .ValueContent() [ SAssignNew(TerminationCriterionCombo, STextComboBox) .Font( IDetailLayoutBuilder::GetDetailFont() ) .OptionsSource(&TerminationOptions) .InitiallySelectedItem(TerminationOptions[static_cast<int32>(ReductionSettings.TerminationCriterion)]) .OnSelectionChanged(this, &FMeshReductionSettingsLayout::OnTerminationCriterionChanged) ]
1406 Вызывает ChildrenBuilder.AddCustomRow( LOCTEXT("PercentTriangles", "Percent Triangles") ) .RowTag("PercentTriangles") .NameContent() [ SNew(STextBlock) .Font( IDetailLayoutBuilder::GetDetailFont() ) .Text(LOCTEXT("PercentTriangles", "Percent Triangles")) ] .ValueContent() [ SNew(SSpinBox<float>) .Font( IDetailLayoutBuilder::GetDetailFont() ) .MinValue(0.0f) .MaxValue(100.0f) .Value(this, &FMeshReductionSettingsLayout::GetPercentTriangles) .OnValueChanged(this, &FMeshReductionSettingsLayout::OnPercentTrianglesChanged) .OnValueCommitted(this, &FMeshReductionSettingsLayout::OnPercentTrianglesCommitted) ] .Visibility(TAttribute<EVisibility>(this, &FMeshReductionSettingsLayout::GetTriangleCriterionVisibility))
1426 Если (bUseQuadricSimplifier)
1428   Вызывает ChildrenBuilder.AddCustomRow( LOCTEXT("MaxTrianglesPercentage_Row", "Max Number of Triangles") ) .RowTag("MaxPercentTriangles") .NameContent() [ SNew(STextBlock) .Font( IDetailLayoutBuilder::GetDetailFont() ) .Text(LOCTEXT("MaxTrianglesPercentage", "Max Triangles Count")) .ToolTipText(LOCTEXT("MaxTrianglesPercentage_ToolTip", "The maximum number of triangles to retain when using percentage criterion.")) ] .ValueContent() [ SNew(SSpinBox<uint32>) .Font( IDetailLayoutBuilder::GetDetailFont() ) .MinValue(2) .MaxValue(MAX_uint32) .Value(this, &FMeshReductionSettingsLayout::GetMaxNumOfPercentTriangles) .OnValueChanged(this, &FMeshReductionSettingsLayout::OnMaxNumOfPercentTrianglesChanged) .OnValueCommitted(this, &FMeshReductionSettingsLayout::OnMaxNumOfPercentTrianglesCommitted) ] .Visibility(TAttribute<EVisibility>(this, &FMeshReductionSettingsLayout::GetTriangleCriterionVisibility))
1451 Если (bUseQuadricSimplifier)
1454   Вызывает ChildrenBuilder.AddCustomRow(LOCTEXT("PercentVertices", "Percent Vertices")) .NameContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("PercentVertices", "Percent Vertices")) ] .ValueContent() [ SNew(SSpinBox<float>) .Font(IDetailLayoutBuilder::GetDetailFont()) .MinValue(0.0f) .MaxValue(100.0f) .Value(this, &FMeshReductionSettingsLayout::GetPercentVertices) .OnValueChanged(this, &FMeshReductionSettingsLayout::OnPercentVerticesChanged) .OnValueCommitted(this, &FMeshReductionSettingsLayout::OnPercentVerticesCommitted) ] .Visibility(TAttribute<EVisibility>(this, &FMeshReductionSettingsLayout::GetVertexCriterionVisibility))
1474   Вызывает ChildrenBuilder.AddCustomRow( LOCTEXT("MaxVerticesPercentage_Row", "Max Number of Vertices") ) .RowTag("MaxVertices") .NameContent() [ SNew(STextBlock) .Font( IDetailLayoutBuilder::GetDetailFont() ) .Text(LOCTEXT("MaxVerticesPercentage", "Max Vertices Count")) .ToolTipText(LOCTEXT("MaxVerticesPercentage_ToolTip", "The maximum number of Vertices to retain when using percentage criterion.")) ] .ValueContent() [ SNew(SSpinBox<uint32>) .Font( IDetailLayoutBuilder::GetDetailFont() ) .MinValue(2) .MaxValue(MAX_uint32) .Value(this, &FMeshReductionSettingsLayout::GetMaxNumOfPercentVertices) .OnValueChanged(this, &FMeshReductionSettingsLayout::OnMaxNumOfPercentVerticesChanged) .OnValueCommitted(this, &FMeshReductionSettingsLayout::OnMaxNumOfPercentVerticesCommitted) ] .Visibility(TAttribute<EVisibility>(this, &FMeshReductionSettingsLayout::GetVertexCriterionVisibility))
1498 Если (!bUseQuadricSimplifier)
1501   Операция — ChildrenBuilder.AddCustomRow(LOCTEXT("MaxDeviation", "Max Deviation")) .NameContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("MaxDeviation", "Max Deviation")) ] .ValueContent() [ SNew(SSpinBox<float>) .Font(IDetailLayoutBuilder::GetDetailFont()) .MinValue(0.0f) .MaxValue(1000.0f) .Value(this, &FMeshReductionSettingsLayout::GetMaxDeviation) .OnValueChanged(this, &FMeshReductionSettingsLayout::OnMaxDeviationChanged) .OnValueCommitted(this, &FMeshReductionSettingsLayout::OnMaxDeviationCommitted) ]
1522   Операция — ChildrenBuilder.AddCustomRow(LOCTEXT("PixelError", "Pixel Error")) .NameContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("PixelError", "Pixel Error")) ] .ValueContent() [ SNew(SSpinBox<float>) .Font(IDetailLayoutBuilder::GetDetailFont()) .MinValue(0.0f) .MaxValue(40.0f) .Value(this, &FMeshReductionSettingsLayout::GetPixelError) .OnValueChanged(this, &FMeshReductionSettingsLayout::OnPixelErrorChanged) .OnValueCommitted(this, &FMeshReductionSettingsLayout::OnPixelErrorCommitted) ]
1543   Операция — ChildrenBuilder.AddCustomRow(LOCTEXT("Silhouette_MeshSimplification", "Silhouette")) .NameContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("Silhouette_MeshSimplification", "Silhouette")) ] .ValueContent() [ SAssignNew(SilhouetteCombo, STextComboBox) //.Font( IDetailLayoutBuilder::GetDetailFont() ) .ContentPadding(0.f) .OptionsSource(&ImportanceOptions) .InitiallySelectedItem(ImportanceOptions[ReductionSettings.SilhouetteImportance]) .OnSelectionChanged(this, &FMeshReductionSettingsLayout::OnSilhouetteImportanceChanged) ]
1563   Операция — ChildrenBuilder.AddCustomRow(LOCTEXT("Texture_MeshSimplification", "Texture")) .NameContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("Texture_MeshSimplification", "Texture")) ] .ValueContent() [ SAssignNew(TextureCombo, STextComboBox) //.Font( IDetailLayoutBuilder::GetDetailFont() ) .ContentPadding(0.f) .OptionsSource(&ImportanceOptions) .InitiallySelectedItem(ImportanceOptions[ReductionSettings.TextureImportance]) .OnSelectionChanged(this, &FMeshReductionSettingsLayout::OnTextureImportanceChanged) ]
1583   Операция — ChildrenBuilder.AddCustomRow(LOCTEXT("Shading_MeshSimplification", "Shading")) .NameContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("Shading_MeshSimplification", "Shading")) ] .ValueContent() [ SAssignNew(ShadingCombo, STextComboBox) //.Font( IDetailLayoutBuilder::GetDetailFont() ) .ContentPadding(0.f) .OptionsSource(&ImportanceOptions) .InitiallySelectedItem(ImportanceOptions[ReductionSettings.ShadingImportance]) .OnSelectionChanged(this, &FMeshReductionSettingsLayout::OnShadingImportanceChanged) ]
1603 Операция — ChildrenBuilder.AddCustomRow( LOCTEXT("WeldingThreshold", "Welding Threshold") ) .NameContent() [ SNew(STextBlock) .Font( IDetailLayoutBuilder::GetDetailFont() ) .Text(LOCTEXT("WeldingThreshold", "Welding Threshold")) ] .ValueContent() [ SNew(SSpinBox<float>) .Font( IDetailLayoutBuilder::GetDetailFont() ) .MinValue(0.0f) .MaxValue(10.0f) .Value(this, &FMeshReductionSettingsLayout::GetWeldingThreshold) .OnValueChanged(this, &FMeshReductionSettingsLayout::OnWeldingThresholdChanged) .OnValueCommitted(this, &FMeshReductionSettingsLayout::OnWeldingThresholdCommitted) ]
1624 Если (!bUseQuadricSimplifier)
1627   Операция — ChildrenBuilder.AddCustomRow(LOCTEXT("RecomputeNormals", "Recompute Normals")) .NameContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("RecomputeNormals", "Recompute Normals")) ] .ValueContent() [ SNew(SCheckBox) .IsChecked(this, &FMeshReductionSettingsLayout::ShouldRecalculateNormals) .OnCheckStateChanged(this, &FMeshReductionSettingsLayout::OnRecalculateNormalsChanged) ]
1644   Операция — ChildrenBuilder.AddCustomRow(LOCTEXT("HardEdgeAngle", "Hard Edge Angle")) .NameContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("HardEdgeAngle", "Hard Edge Angle")) ] .ValueContent() [ SNew(SSpinBox<float>) .Font(IDetailLayoutBuilder::GetDetailFont()) .MinValue(0.0f) .MaxValue(180.0f) .Value(this, &FMeshReductionSettingsLayout::GetHardAngleThreshold) .OnValueChanged(this, &FMeshReductionSettingsLayout::OnHardAngleThresholdChanged) .OnValueCommitted(this, &FMeshReductionSettingsLayout::OnHardAngleThresholdCommitted) ]
1667 Объявляет — int32 MaxBaseReduceIndex = bCanReduceMyself ? CurrentLODIndex : CurrentLODIndex - 1;
1668 Операция — ChildrenBuilder.AddCustomRow(LOCTEXT("ReductionBaseLOD", "Base LOD")) .NameContent() .HAlign(HAlign_Left) [ SNew(STextBlock) .Text(LOCTEXT("ReductionBaseLOD", "Base LOD")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() .HAlign(HAlign_Left) [ SNew(SNumericEntryBox<int32>) .AllowSpin(true) .MinSliderValue(0) .MaxSliderValue(MaxBaseReduceIndex) .MinValue(0) .MaxValue(MaxBaseReduceIndex) .Value(this, &FMeshReductionSettingsLayout::GetBaseLODIndex) .OnValueChanged(this, &FMeshReductionSettingsLayout::SetBaseLODIndex) ]
1691 Операция — ChildrenBuilder.AddCustomRow( LOCTEXT("ApplyChanges", "Apply Changes") ) .RowTag("ApplyChanges") .ValueContent() .HAlign(HAlign_Left) [ SNew(SButton) .OnClicked(this, &FMeshReductionSettingsLayout::OnApplyChanges) .IsEnabled(ParentLODSettings.Pin().ToSharedRef(), &FLevelOfDetailSettingsLayout::IsApplyNeeded) [ SNew( STextBlock ) .Text(LOCTEXT("ApplyChanges", "Apply Changes")) .Font( IDetailLayoutBuilder::GetDetailFont() ) ] ]
1707 Если (!bUseQuadricSimplifier)
1709   Вызывает SilhouetteCombo->SetSelectedItem(ImportanceOptions[ReductionSettings.SilhouetteImportance])
1710   Вызывает TextureCombo->SetSelectedItem(ImportanceOptions[ReductionSettings.TextureImportance])
1711   Вызывает ShadingCombo->SetSelectedItem(ImportanceOptions[ReductionSettings.ShadingImportance])
1713 Иначе
1715   Вызывает TerminationCriterionCombo->SetSelectedItem(TerminationOptions[static_cast<int32>(ReductionSettings.TerminationCriterion)])
```

<a id="sym-1103946"></a>

## FMeshReductionSettingsLayout::GetSettings

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 1720 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION const FMeshReductionSettings & FMeshReductionSettingsLayout::GetSettings() const
```

Границы Ctags · строки 1720–1723

```
1722 Возвращает ReductionSettings
```

<a id="sym-1103947"></a>

## FMeshReductionSettingsLayout::UpdateSettings

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 1725 · function

```
void FMeshReductionSettingsLayout::UpdateSettings(const FMeshReductionSettings & InSettings)
```

Выполняет присваивание ReductionSettings из InSettings. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1725–1728

```
1727 Записывает в ReductionSettings значение InSettings
```

<a id="sym-1103948"></a>

## FMeshReductionSettingsLayout::OnApplyChanges

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 1730 · function

```
FReply FMeshReductionSettingsLayout::OnApplyChanges()
```

AST · строки 1730–1737

```
1732 Если ( ParentLODSettings.IsValid() )
1734   Вызывает ParentLODSettings.Pin()->ApplyChanges()
1736 Возвращает FReply::Handled()
```

<a id="sym-1103949"></a>

## FMeshReductionSettingsLayout::GetPercentTriangles

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 1739 · function

```
float FMeshReductionSettingsLayout::GetPercentTriangles() const
```

AST · строки 1739–1742

```
1741 Возвращает ReductionSettings.PercentTriangles * 100.0f
```

<a id="sym-1103950"></a>

## FMeshReductionSettingsLayout::GetMaxNumOfPercentTriangles

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 1744 · function

```
uint32 FMeshReductionSettingsLayout::GetMaxNumOfPercentTriangles() const
```

AST · строки 1744–1747

```
1746 Возвращает ReductionSettings.MaxNumOfTriangles
```

<a id="sym-1103951"></a>

## FMeshReductionSettingsLayout::GetPercentVertices

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 1749 · function

```
float FMeshReductionSettingsLayout::GetPercentVertices() const
```

AST · строки 1749–1752

```
1751 Возвращает ReductionSettings.PercentVertices * 100.0f
```

<a id="sym-1103952"></a>

## FMeshReductionSettingsLayout::GetMaxNumOfPercentVertices

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 1754 · function

```
uint32 FMeshReductionSettingsLayout::GetMaxNumOfPercentVertices() const
```

AST · строки 1754–1757

```
1756 Возвращает ReductionSettings.MaxNumOfVerts
```

<a id="sym-1103953"></a>

## FMeshReductionSettingsLayout::GetMaxDeviation

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 1759 · function

```
float FMeshReductionSettingsLayout::GetMaxDeviation() const
```

AST · строки 1759–1762

```
1761 Возвращает ReductionSettings.MaxDeviation
```

<a id="sym-1103954"></a>

## FMeshReductionSettingsLayout::GetPixelError

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 1764 · function

```
float FMeshReductionSettingsLayout::GetPixelError() const
```

AST · строки 1764–1767

```
1766 Возвращает ReductionSettings.PixelError
```

<a id="sym-1103955"></a>

## FMeshReductionSettingsLayout::GetWeldingThreshold

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 1769 · function

```
float FMeshReductionSettingsLayout::GetWeldingThreshold() const
```

AST · строки 1769–1772

```
1771 Возвращает ReductionSettings.WeldingThreshold
```

<a id="sym-1103956"></a>

## FMeshReductionSettingsLayout::ShouldRecalculateNormals

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 1774 · function

```
ECheckBoxState FMeshReductionSettingsLayout::ShouldRecalculateNormals() const
```

Выбирает возвращаемое выражение по условию ReductionSettings.bRecalculateNormals. При истинном условии вычисляется ECheckBoxState::Checked, при ложном — ECheckBoxState::Unchecked.

AST · строки 1774–1777

```
1776 Возвращает ReductionSettings.bRecalculateNormals ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1103957"></a>

## FMeshReductionSettingsLayout::GetHardAngleThreshold

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 1779 · function

```
float FMeshReductionSettingsLayout::GetHardAngleThreshold() const
```

AST · строки 1779–1782

```
1781 Возвращает ReductionSettings.HardAngleThreshold
```

<a id="sym-1103958"></a>

## FMeshReductionSettingsLayout::OnPercentTrianglesChanged

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 1784 · function

```
void FMeshReductionSettingsLayout::OnPercentTrianglesChanged(float NewValue)
```

AST · строки 1784–1788

```
1787 Записывает в ReductionSettings.PercentTriangles значение NewValue * 0.01f
```

<a id="sym-1103959"></a>

## FMeshReductionSettingsLayout::OnPercentVerticesChanged

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 1790 · function

```
void FMeshReductionSettingsLayout::OnPercentVerticesChanged(float NewValue)
```

AST · строки 1790–1794

```
1793 Записывает в ReductionSettings.PercentVertices значение NewValue * 0.01f
```

<a id="sym-1103960"></a>

## FMeshReductionSettingsLayout::OnPercentTrianglesCommitted

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 1796 · function

```
void FMeshReductionSettingsLayout::OnPercentTrianglesCommitted(float NewValue,ETextCommit::Type TextCommitType)
```

AST · строки 1796–1803

```
1798 Если (FEngineAnalytics::IsAvailable())
1800   Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.StaticMesh.ReductionSettings"), TEXT("PercentTriangles"), FString::Printf(TEXT("%.1f"), NewValue))
1802 Вызывает OnPercentTrianglesChanged(NewValue)
```

<a id="sym-1103961"></a>

## FMeshReductionSettingsLayout::OnPercentVerticesCommitted

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 1806 · function

```
void FMeshReductionSettingsLayout::OnPercentVerticesCommitted(float NewValue,ETextCommit::Type TextCommitType)
```

AST · строки 1806–1813

```
1808 Если (FEngineAnalytics::IsAvailable())
1810   Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.StaticMesh.ReductionSettings"), TEXT("PercentVertices"), FString::Printf(TEXT("%.1f"), NewValue))
1812 Вызывает OnPercentVerticesChanged(NewValue)
```

<a id="sym-1103962"></a>

## FMeshReductionSettingsLayout::OnMaxNumOfPercentTrianglesChanged

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 1815 · function

```
void FMeshReductionSettingsLayout::OnMaxNumOfPercentTrianglesChanged(uint32 NewValue)
```

Выполняет присваивание ReductionSettings.MaxNumOfTriangles из NewValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1815–1818

```
1817 Записывает в ReductionSettings.MaxNumOfTriangles значение NewValue
```

<a id="sym-1103963"></a>

## FMeshReductionSettingsLayout::OnMaxNumOfPercentTrianglesCommitted

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 1820 · function

```
void FMeshReductionSettingsLayout::OnMaxNumOfPercentTrianglesCommitted(uint32 NewValue,ETextCommit::Type TextCommitType)
```

AST · строки 1820–1827

```
1822 Если (FEngineAnalytics::IsAvailable())
1824   Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.StaticMesh.ReductionSettings"), TEXT("MaxNumOfTrianglesPercentage"), FString::Printf(TEXT("%d"), NewValue))
1826 Вызывает OnMaxNumOfPercentTrianglesChanged(NewValue)
```

<a id="sym-1103964"></a>

## FMeshReductionSettingsLayout::OnMaxNumOfPercentVerticesChanged

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 1830 · function

```
void FMeshReductionSettingsLayout::OnMaxNumOfPercentVerticesChanged(uint32 NewValue)
```

Выполняет присваивание ReductionSettings.MaxNumOfVerts из NewValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1830–1833

```
1832 Записывает в ReductionSettings.MaxNumOfVerts значение NewValue
```

<a id="sym-1103965"></a>

## FMeshReductionSettingsLayout::OnMaxNumOfPercentVerticesCommitted

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 1835 · function

```
void FMeshReductionSettingsLayout::OnMaxNumOfPercentVerticesCommitted(uint32 NewValue,ETextCommit::Type TextCommitType)
```

AST · строки 1835–1842

```
1837 Если (FEngineAnalytics::IsAvailable())
1839   Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.StaticMesh.ReductionSettings"), TEXT("MaxNumOfVertsPercentage"), FString::Printf(TEXT("%d"), NewValue))
1841 Вызывает OnMaxNumOfPercentVerticesChanged(NewValue)
```

<a id="sym-1103966"></a>

## FMeshReductionSettingsLayout::OnMaxDeviationChanged

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 1844 · function

```
void FMeshReductionSettingsLayout::OnMaxDeviationChanged(float NewValue)
```

Выполняет присваивание ReductionSettings.MaxDeviation из NewValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1844–1847

```
1846 Записывает в ReductionSettings.MaxDeviation значение NewValue
```

<a id="sym-1103967"></a>

## FMeshReductionSettingsLayout::OnMaxDeviationCommitted

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 1849 · function

```
void FMeshReductionSettingsLayout::OnMaxDeviationCommitted(float NewValue,ETextCommit::Type TextCommitType)
```

AST · строки 1849–1856

```
1851 Если (FEngineAnalytics::IsAvailable())
1853   Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.StaticMesh.ReductionSettings"), TEXT("MaxDeviation"), FString::Printf(TEXT("%.1f"), NewValue))
1855 Вызывает OnMaxDeviationChanged(NewValue)
```

<a id="sym-1103968"></a>

## FMeshReductionSettingsLayout::OnPixelErrorChanged

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 1858 · function

```
void FMeshReductionSettingsLayout::OnPixelErrorChanged(float NewValue)
```

Выполняет присваивание ReductionSettings.PixelError из NewValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1858–1861

```
1860 Записывает в ReductionSettings.PixelError значение NewValue
```

<a id="sym-1103969"></a>

## FMeshReductionSettingsLayout::OnPixelErrorCommitted

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 1863 · function

```
void FMeshReductionSettingsLayout::OnPixelErrorCommitted(float NewValue,ETextCommit::Type TextCommitType)
```

AST · строки 1863–1870

```
1865 Если (FEngineAnalytics::IsAvailable())
1867   Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.StaticMesh.ReductionSettings"), TEXT("PixelError"), FString::Printf(TEXT("%.1f"), NewValue))
1869 Вызывает OnPixelErrorChanged(NewValue)
```

<a id="sym-1103970"></a>

## FMeshReductionSettingsLayout::OnWeldingThresholdChanged

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 1872 · function

```
void FMeshReductionSettingsLayout::OnWeldingThresholdChanged(float NewValue)
```

Выполняет присваивание ReductionSettings.WeldingThreshold из NewValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1872–1875

```
1874 Записывает в ReductionSettings.WeldingThreshold значение NewValue
```

<a id="sym-1103971"></a>

## FMeshReductionSettingsLayout::OnWeldingThresholdCommitted

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 1877 · function

```
void FMeshReductionSettingsLayout::OnWeldingThresholdCommitted(float NewValue,ETextCommit::Type TextCommitType)
```

AST · строки 1877–1884

```
1879 Если (FEngineAnalytics::IsAvailable())
1881   Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.StaticMesh.ReductionSettings"), TEXT("WeldingThreshold"), FString::Printf(TEXT("%.2f"), NewValue))
1883 Вызывает OnWeldingThresholdChanged(NewValue)
```

<a id="sym-1103972"></a>

## FMeshReductionSettingsLayout::OnRecalculateNormalsChanged

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 1886 · function

```
void FMeshReductionSettingsLayout::OnRecalculateNormalsChanged(ECheckBoxState NewValue)
```

AST · строки 1886–1897

```
1888 Объявляет — const bool bRecalculateNormals = NewValue == ECheckBoxState::Checked;
1889 Если (ReductionSettings.bRecalculateNormals != bRecalculateNormals)
1891   Если (FEngineAnalytics::IsAvailable())
1893     Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.StaticMesh.ReductionSettings"), TEXT("bRecalculateNormals"), bRecalculateNormals ? TEXT("True") : TEXT("False"))
1895   Записывает в ReductionSettings.bRecalculateNormals значение bRecalculateNormals
```

<a id="sym-1103973"></a>

## FMeshReductionSettingsLayout::OnHardAngleThresholdChanged

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 1899 · function

```
void FMeshReductionSettingsLayout::OnHardAngleThresholdChanged(float NewValue)
```

Выполняет присваивание ReductionSettings.HardAngleThreshold из NewValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1899–1902

```
1901 Записывает в ReductionSettings.HardAngleThreshold значение NewValue
```

<a id="sym-1103974"></a>

## FMeshReductionSettingsLayout::OnHardAngleThresholdCommitted

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 1904 · function

```
void FMeshReductionSettingsLayout::OnHardAngleThresholdCommitted(float NewValue,ETextCommit::Type TextCommitType)
```

AST · строки 1904–1911

```
1906 Если (FEngineAnalytics::IsAvailable())
1908   Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.StaticMesh.ReductionSettings"), TEXT("HardAngleThreshold"), FString::Printf(TEXT("%.3f"), NewValue))
1910 Вызывает OnHardAngleThresholdChanged(NewValue)
```

<a id="sym-1103975"></a>

## FMeshReductionSettingsLayout::OnSilhouetteImportanceChanged

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 1913 · function

```
void FMeshReductionSettingsLayout::OnSilhouetteImportanceChanged(TSharedPtr<FString> NewValue,ESelectInfo::Type SelectInfo)
```

AST · строки 1913–1924

```
1915 Объявляет — const EMeshFeatureImportance::Type SilhouetteImportance = (EMeshFeatureImportance::Type)ImportanceOptions.Find(NewValue);
1916 Если (ReductionSettings.SilhouetteImportance != SilhouetteImportance)
1918   Если (FEngineAnalytics::IsAvailable())
1920     Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.StaticMesh.ReductionSettings"), TEXT("SilhouetteImportance"), *NewValue.Get())
1922   Записывает в ReductionSettings.SilhouetteImportance значение SilhouetteImportance
```

<a id="sym-1103976"></a>

## FMeshReductionSettingsLayout::OnTextureImportanceChanged

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 1926 · function

```
void FMeshReductionSettingsLayout::OnTextureImportanceChanged(TSharedPtr<FString> NewValue,ESelectInfo::Type SelectInfo)
```

AST · строки 1926–1937

```
1928 Объявляет — const EMeshFeatureImportance::Type TextureImportance = (EMeshFeatureImportance::Type)ImportanceOptions.Find(NewValue);
1929 Если (ReductionSettings.TextureImportance != TextureImportance)
1931   Если (FEngineAnalytics::IsAvailable())
1933     Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.StaticMesh.ReductionSettings"), TEXT("TextureImportance"), *NewValue.Get())
1935   Записывает в ReductionSettings.TextureImportance значение TextureImportance
```

<a id="sym-1103977"></a>

## FMeshReductionSettingsLayout::OnShadingImportanceChanged

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 1939 · function

```
void FMeshReductionSettingsLayout::OnShadingImportanceChanged(TSharedPtr<FString> NewValue,ESelectInfo::Type SelectInfo)
```

AST · строки 1939–1950

```
1941 Объявляет — const EMeshFeatureImportance::Type ShadingImportance = (EMeshFeatureImportance::Type)ImportanceOptions.Find(NewValue);
1942 Если (ReductionSettings.ShadingImportance != ShadingImportance)
1944   Если (FEngineAnalytics::IsAvailable())
1946     Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.StaticMesh.ReductionSettings"), TEXT("ShadingImportance"), *NewValue.Get())
1948   Записывает в ReductionSettings.ShadingImportance значение ShadingImportance
```

<a id="sym-1103978"></a>

## FMeshReductionSettingsLayout::OnTerminationCriterionChanged

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 1952 · function

```
void FMeshReductionSettingsLayout::OnTerminationCriterionChanged(TSharedPtr<FString> NewValue,ESelectInfo::Type SelectInfo)
```

AST · строки 1952–1963

```
1954 Объявляет — const EStaticMeshReductionTerimationCriterion TerminationCriterion = (EStaticMeshReductionTerimationCriterion)TerminationOptions.Find(NewValue);
1955 Если (ReductionSettings.TerminationCriterion != TerminationCriterion)
1957   Если (FEngineAnalytics::IsAvailable())
1959     Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.StaticMesh.ReductionSettings"), TEXT("TerminationCriterion"), *NewValue.Get())
1961   Записывает в ReductionSettings.TerminationCriterion значение TerminationCriterion
```

<a id="sym-1103979"></a>

## FMeshReductionSettingsLayout::GetBaseLODIndex

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 1965 · function

```
TOptional<int32> FMeshReductionSettingsLayout::GetBaseLODIndex() const
```

AST · строки 1965–1968

```
1967 Возвращает ReductionSettings.BaseLODModel
```

<a id="sym-1103980"></a>

## FMeshReductionSettingsLayout::SetBaseLODIndex

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 1970 · function

```
void FMeshReductionSettingsLayout::SetBaseLODIndex(int32 NewLODBaseIndex)
```

AST · строки 1970–1976

```
1972 Если (NewLODBaseIndex <= CurrentLODIndex)
1974   Записывает в ReductionSettings.BaseLODModel значение NewLODBaseIndex
```

<a id="sym-1103981"></a>

## FMeshSectionSettingsLayout::~FMeshSectionSettingsLayout

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 1978 · function

```
FMeshSectionSettingsLayout::~FMeshSectionSettingsLayout()
```

AST · строки 1978–1980

```
1979 Пустое тело функции.
```

<a id="sym-1103982"></a>

## FMeshSectionSettingsLayout::GetStaticMesh

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 1982 · function

```
UStaticMesh & FMeshSectionSettingsLayout::GetStaticMesh() const
```

Границы Ctags · строки 1982–1987

```
1984 Объявляет — UStaticMesh* StaticMesh = StaticMeshEditor.GetStaticMesh();
1985 Вызывает check(StaticMesh)
1986 Возвращает *StaticMesh
```

<a id="sym-1103983"></a>

## FMeshSectionSettingsLayout::AddToCategory

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 1989 · function

```
void FMeshSectionSettingsLayout::AddToCategory(IDetailCategoryBuilder & CategoryBuilder)
```

AST · строки 1989–2009

```
1991 Объявляет — FSectionListDelegates SectionListDelegates;
1993 Вызывает SectionListDelegates.OnGetSections.BindSP(this, &FMeshSectionSettingsLayout::OnGetSectionsForView, LODIndex)
1994 Вызывает SectionListDelegates.OnSectionChanged.BindSP(this, &FMeshSectionSettingsLayout::OnSectionChanged)
1995 Вызывает SectionListDelegates.OnGenerateCustomNameWidgets.BindSP(this, &FMeshSectionSettingsLayout::OnGenerateCustomNameWidgetsForSection)
1996 Вызывает SectionListDelegates.OnGenerateCustomSectionWidgets.BindSP(this, &FMeshSectionSettingsLayout::OnGenerateCustomSectionWidgetsForSection)
1998 Вызывает SectionListDelegates.OnCopySectionList.BindSP(this, &FMeshSectionSettingsLayout::OnCopySectionList, LODIndex)
1999 Вызывает SectionListDelegates.OnCanCopySectionList.BindSP(this, &FMeshSectionSettingsLayout::OnCanCopySectionList, LODIndex)
2000 Вызывает SectionListDelegates.OnPasteSectionList.BindSP(this, &FMeshSectionSettingsLayout::OnPasteSectionList, LODIndex)
2001 Вызывает SectionListDelegates.OnCopySectionItem.BindSP(this, &FMeshSectionSettingsLayout::OnCopySectionItem)
2002 Вызывает SectionListDelegates.OnCanCopySectionItem.BindSP(this, &FMeshSectionSettingsLayout::OnCanCopySectionItem)
2003 Вызывает SectionListDelegates.OnPasteSectionItem.BindSP(this, &FMeshSectionSettingsLayout::OnPasteSectionItem)
2005 Объявляет — FName StaticMeshSectionListName = FName(*(FString(TEXT("StaticMeshSectionListNameLOD_")) + FString::FromInt(LODIndex)));
2006 Вызывает CategoryBuilder.AddCustomBuilder(MakeShareable(new FSectionList(CategoryBuilder.GetParentLayout(), SectionListDelegates, true, 48, LODIndex, StaticMeshSectionListName)))
2008 Вызывает StaticMeshEditor.RegisterOnSelectedLODChanged(FOnSelectedLODChanged::CreateSP(this, &FMeshSectionSettingsLayout::UpdateLODCategoryVisibility), false)
```

<a id="sym-1103984"></a>

## FMeshSectionSettingsLayout::OnCopySectionList

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 2011 · function

```
void FMeshSectionSettingsLayout::OnCopySectionList(int32 CurrentLODIndex)
```

AST · строки 2011–2047

```
2013 Объявляет — TSharedRef<FJsonObject> RootJsonObject = MakeShareable(new FJsonObject());
2015 Объявляет — UStaticMesh& StaticMesh = GetStaticMesh();
2016 Объявляет — FStaticMeshRenderData* RenderData = StaticMesh.GetRenderData();
2018 Если (RenderData != nullptr && RenderData->LODResources.IsValidIndex(CurrentLODIndex))
2020   Объявляет — FStaticMeshLODResources& LOD = RenderData->LODResources[CurrentLODIndex];
2022   Цикл — for (int32 SectionIndex = 0; SectionIndex < LOD.Sections.Num(); ++SectionIndex)
2024     Объявляет — const FStaticMeshSection& Section = LOD.Sections[SectionIndex];
2026     Объявляет — TSharedPtr<FJsonObject> JSonSection = MakeShareable(new FJsonObject);
2028     Вызывает JSonSection->SetNumberField(TEXT("MaterialIndex"), Section.MaterialIndex)
2029     Вызывает JSonSection->SetBoolField(TEXT("EnableCollision"), Section.bEnableCollision)
2030     Вызывает JSonSection->SetBoolField(TEXT("CastShadow"), Section.bCastShadow)
2032     Вызывает RootJsonObject->SetObjectField(FString::Printf(TEXT("Section_%d"), SectionIndex), JSonSection)
2036 Операция — typedef TJsonWriter<TCHAR, TPrettyJsonPrintPolicy<TCHAR>> FStringWriter;
2037 Операция — typedef TJsonWriterFactory<TCHAR, TPrettyJsonPrintPolicy<TCHAR>> FStringWriterFactory;
2039 Объявляет — FString CopyStr;
2040 Объявляет — TSharedRef<FStringWriter> Writer = FStringWriterFactory::Create(&CopyStr);
2041 Вызывает FJsonSerializer::Serialize(RootJsonObject, Writer)
2043 Если (!CopyStr.IsEmpty())
2045   Вызывает FPlatformApplicationMisc::ClipboardCopy(*CopyStr)
```

<a id="sym-1103985"></a>

## FMeshSectionSettingsLayout::OnCanCopySectionList

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 2049 · function

```
bool FMeshSectionSettingsLayout::OnCanCopySectionList(int32 CurrentLODIndex) const
```

AST · строки 2049–2062

```
2051 Объявляет — UStaticMesh& StaticMesh = GetStaticMesh();
2052 Объявляет — FStaticMeshRenderData* RenderData = StaticMesh.GetRenderData();
2054 Если (RenderData != nullptr && RenderData->LODResources.IsValidIndex(CurrentLODIndex))
2056   Объявляет — FStaticMeshLODResources& LOD = RenderData->LODResources[CurrentLODIndex];
2058   Возвращает LOD.Sections.Num() > 0
2061 Возвращает false
```

<a id="sym-1103986"></a>

## FMeshSectionSettingsLayout::OnPasteSectionList

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 2064 · function

```
void FMeshSectionSettingsLayout::OnPasteSectionList(int32 CurrentLODIndex)
```

AST · строки 2064–2114

```
2066 Объявляет — FString PastedText;
2067 Вызывает FPlatformApplicationMisc::ClipboardPaste(PastedText)
2069 Объявляет — TSharedPtr<FJsonObject> RootJsonObject;
2070 Объявляет — TSharedRef<TJsonReader<>> Reader = TJsonReaderFactory<>::Create(PastedText);
2071 Объявляет — bool bResult = FJsonSerializer::Deserialize(Reader, RootJsonObject);
2073 Если (RootJsonObject.IsValid())
2075   Объявляет — UStaticMesh& StaticMesh = GetStaticMesh();
2076   Объявляет — FStaticMeshRenderData* RenderData = StaticMesh.GetRenderData();
2078   Если (RenderData != nullptr && RenderData->LODResources.IsValidIndex(CurrentLODIndex))
2080     Объявляет — FProperty* Property = UStaticMesh::StaticClass()->FindPropertyByName(UStaticMesh::GetSectionInfoMapName());
2082     Вызывает GetStaticMesh().PreEditChange(Property)
2084     Объявляет — FScopedTransaction Transaction(LOCTEXT("StaticMeshToolChangedPasteSectionList", "Staticmesh editor: Pasted section list"));
2085     Вызывает GetStaticMesh().Modify()
2087     Объявляет — FStaticMeshLODResources& LOD = RenderData->LODResources[CurrentLODIndex];
2089     Цикл — for (int32 SectionIndex = 0; SectionIndex < LOD.Sections.Num(); ++SectionIndex)
2091       Объявляет — FStaticMeshSection& Section = LOD.Sections[SectionIndex];
2093       Объявляет — const TSharedPtr<FJsonObject>* JSonSection = nullptr;
2095       Если (RootJsonObject->TryGetObjectField(FString::Printf(TEXT("Section_%d"), SectionIndex), JSonSection))
2097         Вызывает (*JSonSection)->TryGetNumberField(TEXT("MaterialIndex"), Section.MaterialIndex)
2098         Вызывает (*JSonSection)->TryGetBoolField(TEXT("EnableCollision"), Section.bEnableCollision)
2099         Вызывает (*JSonSection)->TryGetBoolField(TEXT("CastShadow"), Section.bCastShadow)
2102         Объявляет — FMeshSectionInfo Info = StaticMesh.GetSectionInfoMap().Get(LODIndex, SectionIndex);
2103         Записывает в Info.MaterialIndex значение Section.MaterialIndex
2104         Записывает в Info.bCastShadow значение Section.bCastShadow
2105         Записывает в Info.bEnableCollision значение Section.bEnableCollision
2107         Вызывает StaticMesh.GetSectionInfoMap().Set(LODIndex, SectionIndex, Info)
2111     Вызывает CallPostEditChange(Property)
```

<a id="sym-1103987"></a>

## FMeshSectionSettingsLayout::OnCopySectionItem

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 2116 · function

```
void FMeshSectionSettingsLayout::OnCopySectionItem(int32 CurrentLODIndex,int32 SectionIndex)
```

AST · строки 2116–2148

```
2118 Объявляет — TSharedRef<FJsonObject> RootJsonObject = MakeShareable(new FJsonObject());
2120 Объявляет — UStaticMesh& StaticMesh = GetStaticMesh();
2121 Объявляет — FStaticMeshRenderData* RenderData = StaticMesh.GetRenderData();
2123 Если (RenderData != nullptr && RenderData->LODResources.IsValidIndex(CurrentLODIndex))
2125   Объявляет — FStaticMeshLODResources& LOD = RenderData->LODResources[CurrentLODIndex];
2127   Если (LOD.Sections.IsValidIndex(SectionIndex))
2129     Объявляет — const FStaticMeshSection& Section = LOD.Sections[SectionIndex];
2131     Вызывает RootJsonObject->SetNumberField(TEXT("MaterialIndex"), Section.MaterialIndex)
2132     Вызывает RootJsonObject->SetBoolField(TEXT("EnableCollision"), Section.bEnableCollision)
2133     Вызывает RootJsonObject->SetBoolField(TEXT("CastShadow"), Section.bCastShadow)
2137 Операция — typedef TJsonWriter<TCHAR, TPrettyJsonPrintPolicy<TCHAR>> FStringWriter;
2138 Операция — typedef TJsonWriterFactory<TCHAR, TPrettyJsonPrintPolicy<TCHAR>> FStringWriterFactory;
2140 Объявляет — FString CopyStr;
2141 Объявляет — TSharedRef<FStringWriter> Writer = FStringWriterFactory::Create(&CopyStr);
2142 Вызывает FJsonSerializer::Serialize(RootJsonObject, Writer)
2144 Если (!CopyStr.IsEmpty())
2146   Вызывает FPlatformApplicationMisc::ClipboardCopy(*CopyStr)
```

<a id="sym-1103988"></a>

## FMeshSectionSettingsLayout::OnCanCopySectionItem

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 2150 · function

```
bool FMeshSectionSettingsLayout::OnCanCopySectionItem(int32 CurrentLODIndex,int32 SectionIndex) const
```

AST · строки 2150–2163

```
2152 Объявляет — UStaticMesh& StaticMesh = GetStaticMesh();
2153 Объявляет — FStaticMeshRenderData* RenderData = StaticMesh.GetRenderData();
2155 Если (RenderData != nullptr && RenderData->LODResources.IsValidIndex(CurrentLODIndex))
2157   Объявляет — FStaticMeshLODResources& LOD = RenderData->LODResources[CurrentLODIndex];
2159   Возвращает LOD.Sections.IsValidIndex(SectionIndex)
2162 Возвращает false
```

<a id="sym-1103989"></a>

## FMeshSectionSettingsLayout::OnPasteSectionItem

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 2165 · function

```
void FMeshSectionSettingsLayout::OnPasteSectionItem(int32 CurrentLODIndex,int32 SectionIndex)
```

AST · строки 2165–2210

```
2167 Объявляет — FString PastedText;
2168 Вызывает FPlatformApplicationMisc::ClipboardPaste(PastedText)
2170 Объявляет — TSharedPtr<FJsonObject> RootJsonObject;
2171 Объявляет — TSharedRef<TJsonReader<>> Reader = TJsonReaderFactory<>::Create(PastedText);
2172 Объявляет — bool bResult = FJsonSerializer::Deserialize(Reader, RootJsonObject);
2174 Если (RootJsonObject.IsValid())
2176   Объявляет — UStaticMesh& StaticMesh = GetStaticMesh();
2177   Объявляет — FStaticMeshRenderData* RenderData = StaticMesh.GetRenderData();
2179   Если (RenderData != nullptr && RenderData->LODResources.IsValidIndex(CurrentLODIndex))
2181     Объявляет — FProperty* Property = UStaticMesh::StaticClass()->FindPropertyByName(UStaticMesh::GetSectionInfoMapName());
2183     Вызывает GetStaticMesh().PreEditChange(Property)
2185     Объявляет — FScopedTransaction Transaction(LOCTEXT("StaticMeshToolChangedPasteSectionItem", "Staticmesh editor: Pasted section item"));
2186     Вызывает GetStaticMesh().Modify()
2188     Объявляет — FStaticMeshLODResources& LOD = RenderData->LODResources[CurrentLODIndex];
2190     Если (LOD.Sections.IsValidIndex(SectionIndex))
2192       Объявляет — FStaticMeshSection& Section = LOD.Sections[SectionIndex];
2194       Вызывает RootJsonObject->TryGetNumberField(TEXT("MaterialIndex"), Section.MaterialIndex)
2195       Вызывает RootJsonObject->TryGetBoolField(TEXT("EnableCollision"), Section.bEnableCollision)
2196       Вызывает RootJsonObject->TryGetBoolField(TEXT("CastShadow"), Section.bCastShadow)
2199       Объявляет — FMeshSectionInfo Info = StaticMesh.GetSectionInfoMap().Get(LODIndex, SectionIndex);
2200       Записывает в Info.MaterialIndex значение Section.MaterialIndex
2201       Записывает в Info.bCastShadow значение Section.bCastShadow
2202       Записывает в Info.bEnableCollision значение Section.bEnableCollision
2204       Вызывает StaticMesh.GetSectionInfoMap().Set(LODIndex, SectionIndex, Info)
2207     Вызывает CallPostEditChange(Property)
```

<a id="sym-1103990"></a>

## FMeshSectionSettingsLayout::OnGetSectionsForView

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 2212 · function

```
void FMeshSectionSettingsLayout::OnGetSectionsForView(ISectionListBuilder & OutSections,int32 ForLODIndex)
```

AST · строки 2212–2248

```
2214 Вызывает check(LODIndex == ForLODIndex)
2215 Объявляет — UStaticMesh& StaticMesh = GetStaticMesh();
2216 Объявляет — FStaticMeshRenderData* RenderData = StaticMesh.GetRenderData();
2217 Если (RenderData && RenderData->LODResources.IsValidIndex(LODIndex))
2219   Объявляет — FStaticMeshLODResources& LOD = RenderData->LODResources[LODIndex];
2220   Объявляет — int32 NumSections = LOD.Sections.Num();
2222   Цикл — for (int32 SectionIndex = 0; SectionIndex < NumSections; ++SectionIndex)
2224     Объявляет — FMeshSectionInfo Info = StaticMesh.GetSectionInfoMap().Get(LODIndex, SectionIndex);
2225     Объявляет — int32 MaterialIndex = Info.MaterialIndex;
2226     Если (StaticMesh.GetStaticMaterials().IsValidIndex(MaterialIndex))
2228       Объявляет — FName CurrentSectionMaterialSlotName = StaticMesh.GetStaticMaterials()[MaterialIndex].MaterialSlotName;
2229       Объявляет — FName CurrentSectionOriginalImportedMaterialName = StaticMesh.GetStaticMaterials()[MaterialIndex].ImportedMaterialSlotName;
2230       Объявляет — TMap<int32, FName> AvailableSectionName;
2231       Объявляет — int32 CurrentIterMaterialIndex = 0;
2232       Перебор — for (const FStaticMaterial &SkeletalMaterial : StaticMesh.GetStaticMaterials())
2234         Если (MaterialIndex != CurrentIterMaterialIndex)
2235           Вызывает AvailableSectionName.Add(CurrentIterMaterialIndex, SkeletalMaterial.MaterialSlotName)
2236         Операция — CurrentIterMaterialIndex++
2238       Объявляет — UMaterialInterface* SectionMaterial = StaticMesh.GetStaticMaterials()[MaterialIndex].MaterialInterface;
2239       Если (SectionMaterial == NULL)
2241         Записывает в SectionMaterial значение UMaterial::GetDefaultMaterial(MD_Surface)
2244       Вызывает OutSections.AddSection(LODIndex, SectionIndex, CurrentSectionMaterialSlotName, MaterialIndex, CurrentSectionOriginalImportedMaterialName, AvailableSectionName, StaticMesh.GetStaticMaterials()[MaterialIndex].MaterialInterface, false, false, MaterialIndex)
```

<a id="sym-1103991"></a>

## FMeshSectionSettingsLayout::OnSectionChanged

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 2250 · function

```
void FMeshSectionSettingsLayout::OnSectionChanged(int32 ForLODIndex,int32 SectionIndex,int32 NewMaterialSlotIndex,FName NewMaterialSlotName)
```

AST · строки 2250–2293

```
2252 Вызывает check(LODIndex == ForLODIndex)
2253 Объявляет — UStaticMesh& StaticMesh = GetStaticMesh();
2255 Вызывает check(StaticMesh.GetStaticMaterials().IsValidIndex(NewMaterialSlotIndex))
2257 Объявляет — int32 NewStaticMaterialIndex = INDEX_NONE;
2258 Цикл — for (int StaticMaterialIndex = 0; StaticMaterialIndex < StaticMesh.GetStaticMaterials().Num(); ++StaticMaterialIndex)
2260   Если (NewMaterialSlotIndex == StaticMaterialIndex && StaticMesh.GetStaticMaterials()[StaticMaterialIndex].MaterialSlotName == NewMaterialSlotName)
2262     Записывает в NewStaticMaterialIndex значение StaticMaterialIndex
2263     Выходит из ближайшего цикла или switch — break;
2266 Вызывает check(NewStaticMaterialIndex != INDEX_NONE)
2267 Вызывает check(StaticMesh.GetRenderData())
2268 Объявляет — FStaticMeshRenderData* RenderData = StaticMesh.GetRenderData();
2269 Если (RenderData && RenderData->LODResources.IsValidIndex(LODIndex))
2271   Объявляет — bool bRefreshAll = false;
2272   Объявляет — FStaticMeshLODResources& LOD = RenderData->LODResources[LODIndex];
2273   Если (LOD.Sections.IsValidIndex(SectionIndex))
2275     Объявляет — FProperty* Property = UStaticMesh::StaticClass()->FindPropertyByName(UStaticMesh::GetSectionInfoMapName());
2277     Вызывает GetStaticMesh().PreEditChange(Property)
2279     Объявляет — FScopedTransaction Transaction(LOCTEXT("StaticMeshOnSectionChangedTransaction", "Staticmesh editor: Section material slot changed"));
2280     Вызывает GetStaticMesh().Modify()
2281     Объявляет — FMeshSectionInfo Info = StaticMesh.GetSectionInfoMap().Get(LODIndex, SectionIndex);
2282     Объявляет — int32 CancelOldValue = Info.MaterialIndex;
2283     Записывает в Info.MaterialIndex значение NewStaticMaterialIndex
2284     Вызывает StaticMesh.GetSectionInfoMap().Set(LODIndex, SectionIndex, Info)
2286     Вызывает CallPostEditChange()
2288   Если (bRefreshAll)
2290     Вызывает StaticMeshEditor.RefreshTool()
```

<a id="sym-1103992"></a>

## FMeshSectionSettingsLayout::OnGenerateCustomNameWidgetsForSection

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 2295 · function

```
TSharedRef<SWidget> FMeshSectionSettingsLayout::OnGenerateCustomNameWidgetsForSection(int32 ForLODIndex,int32 SectionIndex)
```

AST · строки 2295–2329

```
2297 Возвращает SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SCheckBox) .IsChecked(this, &FMeshSectionSettingsLayout::IsSectionHighlighted, SectionIndex) .OnCheckStateChanged(this, &FMeshSectionSettingsLayout::OnSectionHighlightedChanged, SectionIndex) .ToolTipText(LOCTEXT("Highlight_ToolTip", "Highlights this section in the viewport")) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .ColorAndOpacity( FLinearColor( 0.4f, 0.4f, 0.4f, 1.0f) ) .Text(LOCTEXT("Highlight", "Highlight")) ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(0, 2, 0, 0) [ SNew(SCheckBox) .IsChecked(this, &FMeshSectionSettingsLayout::IsSectionIsolatedEnabled, SectionIndex) .OnCheckStateChanged(this, &FMeshSectionSettingsLayout::OnSectionIsolatedChanged, SectionIndex) .ToolTipText(LOCTEXT("Isolate_ToolTip", "Isolates this section in the viewport")) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .ColorAndOpacity(FLinearColor(0.4f, 0.4f, 0.4f, 1.0f)) .Text(LOCTEXT("Isolate", "Isolate")) ] ]
```

<a id="sym-1103993"></a>

## FMeshSectionSettingsLayout::OnGenerateCustomSectionWidgetsForSection

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 2331 · function

```
TSharedRef<SWidget> FMeshSectionSettingsLayout::OnGenerateCustomSectionWidgetsForSection(int32 ForLODIndex,int32 SectionIndex)
```

AST · строки 2331–2401

```
2333 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(2, 0, 2, 0) [ SNew(SCheckBox) .IsChecked(this, &FMeshSectionSettingsLayout::DoesSectionCastShadow, SectionIndex) .OnCheckStateChanged(this, &FMeshSectionSettingsLayout::OnSectionCastShadowChanged, SectionIndex) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("CastShadow", "Cast Shadow")) ] ] + SHorizontalBox::Slot() .AutoWidth() .Padding(2,0,2,0) [ SNew(SCheckBox) .IsEnabled(this, &FMeshSectionSettingsLayout::SectionCollisionEnabled) .ToolTipText(this, &FMeshSectionSettingsLayout::GetCollisionEnabledToolTip) .IsChecked(this, &FMeshSectionSettingsLayout::DoesSectionCollide, SectionIndex) .OnCheckStateChanged(this, &FMeshSectionSettingsLayout::OnSectionCollisionChanged, SectionIndex) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("EnableCollision", "Enable Collision")) ] ] + SHorizontalBox::Slot() .AutoWidth() .Padding(2, 0, 2, 0) [ SNew(SCheckBox) .IsChecked(this, &FMeshSectionSettingsLayout::IsSectionVisibleInRayTracing, SectionIndex) .OnCheckStateChanged(this, &FMeshSectionSettingsLayout::OnSectionVisibleInRayTracingChanged, SectionIndex) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("VisibleInRayTracing", "Visible In Ray Tracing")) ] ] + SHorizontalBox::Slot() .AutoWidth() .Padding(2, 0, 2, 0) [ SNew(SCheckBox) .IsChecked(this, &FMeshSectionSettingsLayout::DoesSectionAffectDistanceFieldLighting, SectionIndex) .OnCheckStateChanged(this, &FMeshSectionSettingsLayout::OnSectionAffectDistanceFieldLightingChanged, SectionIndex) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("AffectDistanceFieldLighting", "Affect Distance Field Lighting")) ] ] + SHorizontalBox::Slot() .AutoWidth() .Padding(2, 0, 2, 0) [ SNew(SCheckBox) .IsChecked(this, &FMeshSectionSettingsLayout::IsSectionOpaque, SectionIndex) .OnCheckStateChanged(this, &FMeshSectionSettingsLayout::OnSectionForceOpaqueFlagChanged, SectionIndex) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("ForceOpaque", "Force Opaque")) ] ]
```

<a id="sym-1103994"></a>

## FMeshSectionSettingsLayout::IsSectionVisibleInRayTracing

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 2403 · function

```
ECheckBoxState FMeshSectionSettingsLayout::IsSectionVisibleInRayTracing(int32 SectionIndex) const
```

AST · строки 2403–2408

```
2405 Объявляет — UStaticMesh& StaticMesh = GetStaticMesh();
2406 Объявляет — FMeshSectionInfo Info = StaticMesh.GetSectionInfoMap().Get(LODIndex, SectionIndex);
2407 Возвращает Info.bVisibleInRayTracing ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1103995"></a>

## FMeshSectionSettingsLayout::OnSectionVisibleInRayTracingChanged

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 2410 · function

```
void FMeshSectionSettingsLayout::OnSectionVisibleInRayTracingChanged(ECheckBoxState NewState,int32 SectionIndex)
```

AST · строки 2410–2430

```
2412 Объявляет — UStaticMesh& StaticMesh = GetStaticMesh();
2414 Объявляет — FText TransactionTest = LOCTEXT("StaticMeshEditorSetVisibleInRayTracingSectionFlag", "Staticmesh editor: Set VisibleInRayTracing For section, the section will be visible in ray tracing effects");
2415 Если (NewState == ECheckBoxState::Unchecked)
2417   Записывает в TransactionTest значение LOCTEXT("StaticMeshEditorClearVisibleInRayTracingSectionFlag", "Staticmesh editor: Clear VisibleInRayTracing For section")
2419 Объявляет — FScopedTransaction Transaction(TransactionTest);
2421 Объявляет — FProperty* Property = UStaticMesh::StaticClass()->FindPropertyByName(UStaticMesh::GetSectionInfoMapName());
2423 Вызывает StaticMesh.PreEditChange(Property)
2424 Вызывает StaticMesh.Modify()
2426 Объявляет — FMeshSectionInfo Info = StaticMesh.GetSectionInfoMap().Get(LODIndex, SectionIndex);
2427 Записывает в Info.bVisibleInRayTracing значение (NewState == ECheckBoxState::Checked) ? true : false
2428 Вызывает StaticMesh.GetSectionInfoMap().Set(LODIndex, SectionIndex, Info)
2429 Вызывает CallPostEditChange()
```

<a id="sym-1103996"></a>

## FMeshSectionSettingsLayout::DoesSectionAffectDistanceFieldLighting

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 2433 · function

```
ECheckBoxState FMeshSectionSettingsLayout::DoesSectionAffectDistanceFieldLighting(int32 SectionIndex) const
```

AST · строки 2433–2438

```
2435 Объявляет — UStaticMesh& StaticMesh = GetStaticMesh();
2436 Объявляет — FMeshSectionInfo Info = StaticMesh.GetSectionInfoMap().Get(LODIndex, SectionIndex);
2437 Возвращает Info.bAffectDistanceFieldLighting ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1103997"></a>

## FMeshSectionSettingsLayout::OnSectionAffectDistanceFieldLightingChanged

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 2440 · function

```
void FMeshSectionSettingsLayout::OnSectionAffectDistanceFieldLightingChanged(ECheckBoxState NewState,int32 SectionIndex)
```

AST · строки 2440–2460

```
2442 Объявляет — UStaticMesh& StaticMesh = GetStaticMesh();
2444 Объявляет — FText TransactionTest = LOCTEXT("StaticMeshEditorSetAffectDistanceFieldLightingSectionFlag", "Staticmesh editor: Set AffectDistanceFieldLighting For section, the section will be affect distance field lighting");
2445 Если (NewState == ECheckBoxState::Unchecked)
2447   Записывает в TransactionTest значение LOCTEXT("StaticMeshEditorClearAffectDistanceFieldLightingSectionFlag", "Staticmesh editor: Clear AffectDistanceFieldLighting For section")
2449 Объявляет — FScopedTransaction Transaction(TransactionTest);
2451 Объявляет — FProperty* Property = UStaticMesh::StaticClass()->FindPropertyByName(UStaticMesh::GetSectionInfoMapName());
2453 Вызывает StaticMesh.PreEditChange(Property)
2454 Вызывает StaticMesh.Modify()
2456 Объявляет — FMeshSectionInfo Info = StaticMesh.GetSectionInfoMap().Get(LODIndex, SectionIndex);
2457 Записывает в Info.bAffectDistanceFieldLighting значение (NewState == ECheckBoxState::Checked) ? true : false
2458 Вызывает StaticMesh.GetSectionInfoMap().Set(LODIndex, SectionIndex, Info)
2459 Вызывает CallPostEditChange()
```

<a id="sym-1103998"></a>

## FMeshSectionSettingsLayout::IsSectionOpaque

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 2463 · function

```
ECheckBoxState FMeshSectionSettingsLayout::IsSectionOpaque(int32 SectionIndex) const
```

AST · строки 2463–2468

```
2465 Объявляет — UStaticMesh& StaticMesh = GetStaticMesh();
2466 Объявляет — FMeshSectionInfo Info = StaticMesh.GetSectionInfoMap().Get(LODIndex, SectionIndex);
2467 Возвращает Info.bForceOpaque ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1103999"></a>

## FMeshSectionSettingsLayout::OnSectionForceOpaqueFlagChanged

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 2470 · function

```
void FMeshSectionSettingsLayout::OnSectionForceOpaqueFlagChanged(ECheckBoxState NewState,int32 SectionIndex)
```

AST · строки 2470–2490

```
2472 Объявляет — UStaticMesh& StaticMesh = GetStaticMesh();
2474 Объявляет — FText TransactionTest = LOCTEXT("StaticMeshEditorSetForceOpaqueSectionFlag", "Staticmesh editor: Set Force Opaque For section, the section will be considered opaque in ray tracing effects");
2475 Если (NewState == ECheckBoxState::Unchecked)
2477   Записывает в TransactionTest значение LOCTEXT("StaticMeshEditorClearForceOpaqueSectionFlag", "Staticmesh editor: Clear Force Opaque For section")
2479 Объявляет — FScopedTransaction Transaction(TransactionTest);
2481 Объявляет — FProperty* Property = UStaticMesh::StaticClass()->FindPropertyByName(UStaticMesh::GetSectionInfoMapName());
2483 Вызывает StaticMesh.PreEditChange(Property)
2484 Вызывает StaticMesh.Modify()
2486 Объявляет — FMeshSectionInfo Info = StaticMesh.GetSectionInfoMap().Get(LODIndex, SectionIndex);
2487 Записывает в Info.bForceOpaque значение (NewState == ECheckBoxState::Checked) ? true : false
2488 Вызывает StaticMesh.GetSectionInfoMap().Set(LODIndex, SectionIndex, Info)
2489 Вызывает CallPostEditChange()
```

<a id="sym-1104000"></a>

## FMeshSectionSettingsLayout::DoesSectionCastShadow

Source/Editor/StaticMeshEditor/Private/StaticMeshEditorTools.cpp, строка 2492 · function

```
ECheckBoxState FMeshSectionSettingsLayout::DoesSectionCastShadow(int32 SectionIndex) const
```

AST · строки 2492–2497

```
2494 Объявляет — UStaticMesh& StaticMesh = GetStaticMesh();
2495 Объявляет — FMeshSectionInfo Info = StaticMesh.GetSectionInfoMap().Get(LODIndex, SectionIndex);
2496 Возвращает Info.bCastShadow ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

