# Записи 140001–141000

[По модулям](README.md) · [Предыдущий том](symbols-0140.md) · [Следующий том](symbols-0142.md)

<a id="sym-140001"></a>

## UReplicationSessionPresetEditor::GetObjectsToEdit

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserReplicationEditor/Private/StreamEditor/ReplicationSessionPresetEditor.h, строка 22 · prototype

```
void UReplicationSessionPresetEditor::GetObjectsToEdit(TArray<UObject * > & OutObjectsToEdit)
```

[Разбор связанной реализации](symbols-0140.md#sym-139998)

Комментарий исходника

```
~ Begin UAssetEditor Interface
```

<a id="sym-140002"></a>

## UReplicationSessionPresetEditor::CreateToolkit

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserReplicationEditor/Private/StreamEditor/ReplicationSessionPresetEditor.h, строка 23 · prototype

```
TSharedPtr<FBaseAssetToolkit> UReplicationSessionPresetEditor::CreateToolkit()
```

[Разбор связанной реализации](symbols-0140.md#sym-139999)

<a id="sym-140003"></a>

## UE::MultiUserReplicationEditor::FReplicationSessionPresetEditorToolkit::FReplicationSessionPresetEditorToolkit

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserReplicationEditor/Private/StreamEditor/ReplicationSessionPresetEditorToolkit.cpp, строка 23 · function

```
UE::MultiUserReplicationEditor::FReplicationSessionPresetEditorToolkit::FReplicationSessionPresetEditorToolkit(UAssetEditor * InOwningAssetEditor)
```

AST · строки 23–40

```
24 Инициализирует — : FBaseAssetToolkit(InOwningAssetEditor)
26 Записывает в LayoutAppendix значение TEXT("ReplicationStreamEditor_v1")
27 Объявляет — const FString LayoutString = TEXT("Standalone_Layout_") + LayoutAppendix;
28 Записывает в StandaloneDefaultLayout значение FTabManager::NewLayout(FName(LayoutString)) ->AddArea ( FTabManager::NewPrimaryArea()->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(1.f) ->SetHideTabWell(true) ->AddTab(ContentTabId, ETabState::OpenedTab) ) )
```

<a id="sym-140004"></a>

## UE::MultiUserReplicationEditor::FReplicationSessionPresetEditorToolkit::CreateWidgets

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserReplicationEditor/Private/StreamEditor/ReplicationSessionPresetEditorToolkit.cpp, строка 42 · function

```
void UE::MultiUserReplicationEditor::FReplicationSessionPresetEditorToolkit::CreateWidgets()
```

AST · строки 42–46

```
43 Пустое тело функции.
```

<a id="sym-140005"></a>

## UE::MultiUserReplicationEditor::FReplicationSessionPresetEditorToolkit::SetEditingObject

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserReplicationEditor/Private/StreamEditor/ReplicationSessionPresetEditorToolkit.cpp, строка 48 · function

```
void UE::MultiUserReplicationEditor::FReplicationSessionPresetEditorToolkit::SetEditingObject(UObject * InObject)
```

AST · строки 48–51

```
49 Пустое тело функции.
```

<a id="sym-140006"></a>

## UE::MultiUserReplicationEditor::FReplicationSessionPresetEditorToolkit::RegisterTabSpawners

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserReplicationEditor/Private/StreamEditor/ReplicationSessionPresetEditorToolkit.cpp, строка 53 · function

```
void UE::MultiUserReplicationEditor::FReplicationSessionPresetEditorToolkit::RegisterTabSpawners(const TSharedRef<FTabManager> & InTabManager)
```

AST · строки 53–61

```
55 Записывает в WorkspaceMenuCategory значение InTabManager->AddLocalWorkspaceMenuCategory(LOCTEXT("WorkspaceMenu_ReplicationStreamAssetEditor", "Replication Strean Asset Editor"))
56 Вызывает FBaseAssetToolkit::RegisterTabSpawners(InTabManager)
58 Вызывает InTabManager->RegisterTabSpawner(ContentTabId, FOnSpawnTab::CreateSP(this, &FReplicationSessionPresetEditorToolkit::SpawnTab_Content)) .SetDisplayName(LOCTEXT("ConfigTab", "Config")) .SetGroup(WorkspaceMenuCategory.ToSharedRef())
```

<a id="sym-140007"></a>

## UE::MultiUserReplicationEditor::FReplicationSessionPresetEditorToolkit::UnregisterTabSpawners

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserReplicationEditor/Private/StreamEditor/ReplicationSessionPresetEditorToolkit.cpp, строка 63 · function

```
void UE::MultiUserReplicationEditor::FReplicationSessionPresetEditorToolkit::UnregisterTabSpawners(const TSharedRef<FTabManager> & InTabManager)
```

AST · строки 63–67

```
65 Вызывает FAssetEditorToolkit::UnregisterTabSpawners(InTabManager)
66 Вызывает InTabManager->UnregisterTabSpawner(ContentTabId)
```

<a id="sym-140008"></a>

## UE::MultiUserReplicationEditor::FReplicationSessionPresetEditorToolkit::GetEditedStreamAsset

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserReplicationEditor/Private/StreamEditor/ReplicationSessionPresetEditorToolkit.cpp, строка 69 · function

```
UMultiUserReplicationSessionPreset * UE::MultiUserReplicationEditor::FReplicationSessionPresetEditorToolkit::GetEditedStreamAsset() const
```

AST · строки 69–72

```
71 Возвращает CastChecked<UMultiUserReplicationSessionPreset>(GetEditingObject())
```

<a id="sym-140009"></a>

## UE::MultiUserReplicationEditor::FReplicationSessionPresetEditorToolkit::SpawnTab_Content

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserReplicationEditor/Private/StreamEditor/ReplicationSessionPresetEditorToolkit.cpp, строка 74 · function

```
TSharedRef<SDockTab> UE::MultiUserReplicationEditor::FReplicationSessionPresetEditorToolkit::SpawnTab_Content(const FSpawnTabArgs & SpawnTabArgs)
```

AST · строки 74–84

```
76 Объявляет — using namespace ConcertClientSharedSlate;
77 Объявляет — using namespace ConcertSharedSlate;
78 Возвращает SNew(SDockTab) .Label(LOCTEXT("BaseDetailsTitle", "Details")) [ SNew(STextBlock) .Text(LOCTEXT("NotImplemented", "This feature is not implemented")) ]
```

<a id="sym-140010"></a>

## UE::MultiUserReplicationEditor::FReplicationSessionPresetEditorToolkit::FReplicationSessionPresetEditorToolkit

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserReplicationEditor/Private/StreamEditor/ReplicationSessionPresetEditorToolkit.h, строка 20 · prototype

```
UE::MultiUserReplicationEditor::FReplicationSessionPresetEditorToolkit::FReplicationSessionPresetEditorToolkit(UAssetEditor * InOwningAssetEditor)
```

[Разбор связанной реализации](symbols-0141.md#sym-140003)

<a id="sym-140011"></a>

## UE::MultiUserReplicationEditor::FReplicationSessionPresetEditorToolkit::CreateWidgets

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserReplicationEditor/Private/StreamEditor/ReplicationSessionPresetEditorToolkit.h, строка 23 · prototype

```
void UE::MultiUserReplicationEditor::FReplicationSessionPresetEditorToolkit::CreateWidgets()
```

[Разбор связанной реализации](symbols-0141.md#sym-140004)

Комментарий исходника

```
~ Begin FAssetEditorToolkit Interface
```

<a id="sym-140012"></a>

## UE::MultiUserReplicationEditor::FReplicationSessionPresetEditorToolkit::SetEditingObject

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserReplicationEditor/Private/StreamEditor/ReplicationSessionPresetEditorToolkit.h, строка 24 · prototype

```
void UE::MultiUserReplicationEditor::FReplicationSessionPresetEditorToolkit::SetEditingObject(UObject * InObject)
```

[Разбор связанной реализации](symbols-0141.md#sym-140005)

<a id="sym-140013"></a>

## UE::MultiUserReplicationEditor::FReplicationSessionPresetEditorToolkit::RegisterTabSpawners

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserReplicationEditor/Private/StreamEditor/ReplicationSessionPresetEditorToolkit.h, строка 25 · prototype

```
void UE::MultiUserReplicationEditor::FReplicationSessionPresetEditorToolkit::RegisterTabSpawners(const TSharedRef<FTabManager> & InTabManager)
```

[Разбор связанной реализации](symbols-0141.md#sym-140006)

<a id="sym-140014"></a>

## UE::MultiUserReplicationEditor::FReplicationSessionPresetEditorToolkit::UnregisterTabSpawners

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserReplicationEditor/Private/StreamEditor/ReplicationSessionPresetEditorToolkit.h, строка 26 · prototype

```
void UE::MultiUserReplicationEditor::FReplicationSessionPresetEditorToolkit::UnregisterTabSpawners(const TSharedRef<FTabManager> & InTabManager)
```

[Разбор связанной реализации](symbols-0141.md#sym-140007)

<a id="sym-140015"></a>

## UE::MultiUserReplicationEditor::FReplicationSessionPresetEditorToolkit::GetToolkitFName

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserReplicationEditor/Private/StreamEditor/ReplicationSessionPresetEditorToolkit.h, строка 27 · function

```
FName UE::MultiUserReplicationEditor::FReplicationSessionPresetEditorToolkit::GetToolkitFName() const
```

Возвращает результат TEXT с аргументами "ReplicationStreamEditorToolkit". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–27

```
27 Возвращает TEXT("ReplicationStreamEditorToolkit")
```

<a id="sym-140016"></a>

## UE::MultiUserReplicationEditor::FReplicationSessionPresetEditorToolkit::GetEditedStreamAsset

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserReplicationEditor/Private/StreamEditor/ReplicationSessionPresetEditorToolkit.h, строка 35 · prototype

```
UMultiUserReplicationSessionPreset * UE::MultiUserReplicationEditor::FReplicationSessionPresetEditorToolkit::GetEditedStreamAsset() const
```

[Разбор связанной реализации](symbols-0141.md#sym-140008)

<a id="sym-140017"></a>

## UE::MultiUserReplicationEditor::FReplicationSessionPresetEditorToolkit::SpawnTab_Content

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserReplicationEditor/Private/StreamEditor/ReplicationSessionPresetEditorToolkit.h, строка 37 · prototype

```
TSharedRef<SDockTab> UE::MultiUserReplicationEditor::FReplicationSessionPresetEditorToolkit::SpawnTab_Content(const FSpawnTabArgs & SpawnTabArgs)
```

[Разбор связанной реализации](symbols-0141.md#sym-140009)

<a id="sym-140018"></a>

## UE::MultiUserServer::FConcertConsoleCommandExecutor::StaticName

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/ConcertConsoleCommandExecutor.cpp, строка 12 · function

```
FName UE::MultiUserServer::FConcertConsoleCommandExecutor::StaticName()
```

AST · строки 12–16

```
14 Объявляет — static const FName CmdExecName = TEXT("Cmd");
15 Возвращает CmdExecName
```

<a id="sym-140019"></a>

## UE::MultiUserServer::FConcertConsoleCommandExecutor::GetName

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/ConcertConsoleCommandExecutor.cpp, строка 18 · function

```
FName UE::MultiUserServer::FConcertConsoleCommandExecutor::GetName() const
```

Возвращает результат StaticName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–21

```
20 Возвращает StaticName()
```

<a id="sym-140020"></a>

## UE::MultiUserServer::FConcertConsoleCommandExecutor::GetDisplayName

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/ConcertConsoleCommandExecutor.cpp, строка 23 · function

```
FText UE::MultiUserServer::FConcertConsoleCommandExecutor::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "ConsoleCommandExecutorDisplayName", "Cmd". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает LOCTEXT("ConsoleCommandExecutorDisplayName", "Cmd")
```

<a id="sym-140021"></a>

## UE::MultiUserServer::FConcertConsoleCommandExecutor::GetDescription

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/ConcertConsoleCommandExecutor.cpp, строка 28 · function

```
FText UE::MultiUserServer::FConcertConsoleCommandExecutor::GetDescription() const
```

Возвращает результат LOCTEXT с аргументами "ConsoleCommandExecutorDescription", "Execute Unreal Console Commands". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–31

```
30 Возвращает LOCTEXT("ConsoleCommandExecutorDescription", "Execute Unreal Console Commands")
```

<a id="sym-140022"></a>

## UE::MultiUserServer::FConcertConsoleCommandExecutor::GetHintText

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/ConcertConsoleCommandExecutor.cpp, строка 33 · function

```
FText UE::MultiUserServer::FConcertConsoleCommandExecutor::GetHintText() const
```

Возвращает результат LOCTEXT с аргументами "ConsoleCommandExecutorHintText", "Enter Console Command". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–36

```
35 Возвращает LOCTEXT("ConsoleCommandExecutorHintText", "Enter Console Command")
```

<a id="sym-140023"></a>

## UE::MultiUserServer::FConcertConsoleCommandExecutor::GetSuggestedCompletions

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/ConcertConsoleCommandExecutor.cpp, строка 38 · function

```
void UE::MultiUserServer::FConcertConsoleCommandExecutor::GetSuggestedCompletions(const TCHAR * Input,TArray<FConsoleSuggestion> & Out)
```

AST · строки 38–61

```
40 Объявляет — auto OnConsoleVariable = [&Out](const TCHAR *Name, IConsoleObject* CVar) { if (CVar->IsEnabled()) { Out.Add(FConsoleSuggestion(Name, CVar->GetDetailedHelp().ToString())); } };
48 Объявляет — IConsoleManager& ConsoleManager = IConsoleManager::Get();
49 Вызывает ConsoleManager.ForEachConsoleObjectThatContains(FConsoleObjectVisitor::CreateLambda(OnConsoleVariable), Input)
50 Перебор — for (const FString& Name : GetDefault<UConsoleSettings>()->GetFilteredManualAutoCompleteCommands(Input))
52   Объявляет — FString HelpString;
54   Объявляет — const TCHAR* NamePtr = *Name;
55   Если (IConsoleObject* CObj = ConsoleManager.FindConsoleObject(*FParse::Token(NamePtr, /*UseEscape = */false), /*bTrackFrequentCalls = */false); CObj && CObj->IsEnabled())
57     Записывает в HelpString значение CObj->GetDetailedHelp().ToString()
59   Вызывает Out.Add(FConsoleSuggestion(Name, HelpString))
```

<a id="sym-140024"></a>

## UE::MultiUserServer::FConcertConsoleCommandExecutor::GetSuggestedCompletions::__anon779158b00102

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/ConcertConsoleCommandExecutor.cpp, строка 41 · function

```
UE::MultiUserServer::FConcertConsoleCommandExecutor::GetSuggestedCompletions::__anon779158b00102(const TCHAR *Name, IConsoleObject* CVar)
```

Лямбда AST · строки 41–46

```
40 Захват лямбды — [&Out]
42 Если (CVar->IsEnabled())
44   Вызывает Out.Add(FConsoleSuggestion(Name, CVar->GetDetailedHelp().ToString()))
```

<a id="sym-140025"></a>

## UE::MultiUserServer::FConcertConsoleCommandExecutor::GetExecHistory

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/ConcertConsoleCommandExecutor.cpp, строка 63 · function

```
void UE::MultiUserServer::FConcertConsoleCommandExecutor::GetExecHistory(TArray<FString> & Out)
```

AST · строки 63–66

```
65 Вызывает IConsoleManager::Get().GetConsoleHistory(TEXT(""), Out)
```

<a id="sym-140026"></a>

## UE::MultiUserServer::FConcertConsoleCommandExecutor::Exec

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/ConcertConsoleCommandExecutor.cpp, строка 68 · function

```
bool UE::MultiUserServer::FConcertConsoleCommandExecutor::Exec(const TCHAR * Input)
```

AST · строки 68–82

```
70 Вызывает IConsoleManager::Get().AddConsoleHistoryEntry(TEXT(""), Input)
72 Объявляет — FOutputDevice& Output = *GLog;
73 Объявляет — UWorld* World = nullptr;
75 Объявляет — bool bSuccess = IConsoleManager::Get().ProcessUserConsoleInput(Input, Output, World);
76 Если (!bSuccess)
78   Обновляет bSuccess операцией |= с FSelfRegisteringExec::StaticExec(World, Input, Output)
81 Возвращает bSuccess
```

<a id="sym-140027"></a>

## UE::MultiUserServer::FConcertConsoleCommandExecutor::AllowHotKeyClose

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/ConcertConsoleCommandExecutor.cpp, строка 84 · function

```
bool UE::MultiUserServer::FConcertConsoleCommandExecutor::AllowHotKeyClose() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 84–87

```
86 Возвращает true
```

<a id="sym-140028"></a>

## UE::MultiUserServer::FConcertConsoleCommandExecutor::AllowMultiLine

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/ConcertConsoleCommandExecutor.cpp, строка 89 · function

```
bool UE::MultiUserServer::FConcertConsoleCommandExecutor::AllowMultiLine() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 89–92

```
91 Возвращает false
```

<a id="sym-140029"></a>

## UE::MultiUserServer::FConcertConsoleCommandExecutor::GetHotKey

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/ConcertConsoleCommandExecutor.cpp, строка 94 · function

```
FInputChord UE::MultiUserServer::FConcertConsoleCommandExecutor::GetHotKey() const
```

Возвращает результат FInputChord без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–97

```
96 Возвращает FInputChord()
```

<a id="sym-140030"></a>

## UE::MultiUserServer::FConcertConsoleCommandExecutor::GetIterateExecutorHotKey

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/ConcertConsoleCommandExecutor.cpp, строка 99 · function

```
FInputChord UE::MultiUserServer::FConcertConsoleCommandExecutor::GetIterateExecutorHotKey() const
```

Возвращает результат FInputChord без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–102

```
101 Возвращает FInputChord()
```

<a id="sym-140031"></a>

## UE::MultiUserServer::FConcertConsoleCommandExecutor::StaticName

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/ConcertConsoleCommandExecutor.h, строка 16 · prototype

```
FName UE::MultiUserServer::FConcertConsoleCommandExecutor::StaticName()
```

[Разбор связанной реализации](symbols-0141.md#sym-140018)

<a id="sym-140032"></a>

## UE::MultiUserServer::FConcertConsoleCommandExecutor::GetName

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/ConcertConsoleCommandExecutor.h, строка 19 · prototype

```
FName UE::MultiUserServer::FConcertConsoleCommandExecutor::GetName() const
```

[Разбор связанной реализации](symbols-0141.md#sym-140019)

Комментарий исходника

```
~ Begin IConsoleCommandExecutor Interface
```

<a id="sym-140033"></a>

## UE::MultiUserServer::FConcertConsoleCommandExecutor::GetDisplayName

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/ConcertConsoleCommandExecutor.h, строка 20 · prototype

```
FText UE::MultiUserServer::FConcertConsoleCommandExecutor::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0141.md#sym-140020)

<a id="sym-140034"></a>

## UE::MultiUserServer::FConcertConsoleCommandExecutor::GetDescription

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/ConcertConsoleCommandExecutor.h, строка 21 · prototype

```
FText UE::MultiUserServer::FConcertConsoleCommandExecutor::GetDescription() const
```

[Разбор связанной реализации](symbols-0141.md#sym-140021)

<a id="sym-140035"></a>

## UE::MultiUserServer::FConcertConsoleCommandExecutor::GetHintText

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/ConcertConsoleCommandExecutor.h, строка 22 · prototype

```
FText UE::MultiUserServer::FConcertConsoleCommandExecutor::GetHintText() const
```

[Разбор связанной реализации](symbols-0141.md#sym-140022)

<a id="sym-140036"></a>

## UE::MultiUserServer::FConcertConsoleCommandExecutor::GetSuggestedCompletions

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/ConcertConsoleCommandExecutor.h, строка 23 · prototype

```
void UE::MultiUserServer::FConcertConsoleCommandExecutor::GetSuggestedCompletions(const TCHAR * Input,TArray<FConsoleSuggestion> & Out)
```

[Разбор связанной реализации](symbols-0141.md#sym-140023)

<a id="sym-140037"></a>

## UE::MultiUserServer::FConcertConsoleCommandExecutor::GetExecHistory

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/ConcertConsoleCommandExecutor.h, строка 24 · prototype

```
void UE::MultiUserServer::FConcertConsoleCommandExecutor::GetExecHistory(TArray<FString> & Out)
```

[Разбор связанной реализации](symbols-0141.md#sym-140025)

<a id="sym-140038"></a>

## UE::MultiUserServer::FConcertConsoleCommandExecutor::Exec

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/ConcertConsoleCommandExecutor.h, строка 25 · prototype

```
bool UE::MultiUserServer::FConcertConsoleCommandExecutor::Exec(const TCHAR * Input)
```

[Разбор связанной реализации](symbols-0141.md#sym-140026)

<a id="sym-140039"></a>

## UE::MultiUserServer::FConcertConsoleCommandExecutor::AllowHotKeyClose

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/ConcertConsoleCommandExecutor.h, строка 26 · prototype

```
bool UE::MultiUserServer::FConcertConsoleCommandExecutor::AllowHotKeyClose() const
```

[Разбор связанной реализации](symbols-0141.md#sym-140027)

<a id="sym-140040"></a>

## UE::MultiUserServer::FConcertConsoleCommandExecutor::AllowMultiLine

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/ConcertConsoleCommandExecutor.h, строка 27 · prototype

```
bool UE::MultiUserServer::FConcertConsoleCommandExecutor::AllowMultiLine() const
```

[Разбор связанной реализации](symbols-0141.md#sym-140028)

<a id="sym-140041"></a>

## UE::MultiUserServer::FConcertConsoleCommandExecutor::GetHotKey

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/ConcertConsoleCommandExecutor.h, строка 28 · prototype

```
FInputChord UE::MultiUserServer::FConcertConsoleCommandExecutor::GetHotKey() const
```

[Разбор связанной реализации](symbols-0141.md#sym-140029)

<a id="sym-140042"></a>

## UE::MultiUserServer::FConcertConsoleCommandExecutor::GetIterateExecutorHotKey

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/ConcertConsoleCommandExecutor.h, строка 29 · prototype

```
FInputChord UE::MultiUserServer::FConcertConsoleCommandExecutor::GetIterateExecutorHotKey() const
```

[Разбор связанной реализации](symbols-0141.md#sym-140030)

<a id="sym-140043"></a>

## FConcertServerStyle::Initialize

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/ConcertServerStyle.cpp, строка 20 · function

```
void FConcertServerStyle::Initialize()
```

AST · строки 20–27

```
22 Если (!StyleInstance.IsValid())
24   Записывает в StyleInstance значение Create()
25   Вызывает FSlateStyleRegistry::RegisterSlateStyle(*StyleInstance)
```

<a id="sym-140044"></a>

## FConcertServerStyle::Shutdown

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/ConcertServerStyle.cpp, строка 29 · function

```
void FConcertServerStyle::Shutdown()
```

AST · строки 29–37

```
31 Если (StyleInstance)
33   Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*StyleInstance)
34   Вызывает ensure(StyleInstance.IsUnique())
35   Вызывает StyleInstance.Reset()
```

<a id="sym-140045"></a>

## FConcertServerStyle::Get

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/ConcertServerStyle.cpp, строка 39 · function

```
const ISlateStyle & FConcertServerStyle::Get()
```

Границы Ctags · строки 39–42

```
41 Возвращает *StyleInstance
```

<a id="sym-140046"></a>

## FConcertServerStyle::GetStyleSetName

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/ConcertServerStyle.cpp, строка 44 · function

```
FName FConcertServerStyle::GetStyleSetName()
```

AST · строки 44–48

```
46 Объявляет — static FName StyleSetName(TEXT("ConcertServerStyle"));
47 Возвращает StyleSetName
```

<a id="sym-140047"></a>

## FConcertServerStyle::InContent

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/ConcertServerStyle.cpp, строка 54 · function

```
FString FConcertServerStyle::InContent(const FString & RelativePath,const ANSICHAR * Extension)
```

AST · строки 54–58

```
56 Объявляет — static FString ContentDir = IPluginManager::Get().FindPlugin(TEXT("MultiUserServer"))->GetContentDir();
57 Возвращает (ContentDir / RelativePath) + Extension
```

<a id="sym-140048"></a>

## FConcertServerStyle::Create

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/ConcertServerStyle.cpp, строка 60 · function

```
TSharedRef<FSlateStyleSet> FConcertServerStyle::Create()
```

AST · строки 60–152

```
62 Объявляет — TSharedRef<FSlateStyleSet> StyleSet = MakeShared<FSlateStyleSet>(GetStyleSetName());
63 Вызывает StyleSet->SetParentStyleName("CoreStyle")
64 Вызывает FAppStyle::SetAppStyleSet(*StyleSet)
66 Вызывает StyleSet->SetContentRoot(FPaths::EngineContentDir() / TEXT("Slate/Starship/Insights"))
67 Вызывает StyleSet->SetCoreContentRoot(FPaths::EngineContentDir() / TEXT("Slate"))
69 Объявляет — const FVector2D Icon16x16(16.0f, 16.0f);
70 Объявляет — const FVector2D Icon24x24(24.0f, 24.0f);
71 Объявляет — const FVector2D Icon32x32(32.0f, 32.0f);
72 Объявляет — const FVector2D Icon48x48(48.0f, 48.0f);
75 Вызывает StyleSet->Set("AppIcon", new IMAGE_PLUGIN_BRUSH("Icons/App/MultiUserApp_48", Icon48x48))
76 Вызывает StyleSet->Set("AppIconPadding", FMargin(5.0f, 5.0f, 5.0f, 5.0f))
77 Вызывает StyleSet->Set("AppIcon.Small", new IMAGE_PLUGIN_BRUSH("Icons/App/MultiUserApp_24", Icon24x24))
78 Вызывает StyleSet->Set("AppIconPadding.Small", FMargin(4.0f, 4.0f, 0.0f, 0.0f))
81 Вызывает StyleSet->Set("Concert.MultiUser", new IMAGE_PLUGIN_BRUSH("Icons/icon_MultiUser_32x", Icon32x32))
82 Вызывает StyleSet->Set("Concert.SessionContent.ColumnHeader", new IMAGE_PLUGIN_BRUSH_SVG("Icons/Package_16x", Icon16x16))
84 Вызывает StyleSet->Set("Concert.SessionContent.PackageAdded", new IMAGE_PLUGIN_BRUSH_SVG("Icons/PackageAdded_16x", Icon16x16))
85 Вызывает StyleSet->Set("Concert.SessionContent.PackageDeleted", new IMAGE_PLUGIN_BRUSH_SVG("Icons/PackageDeleted_16x", Icon16x16))
86 Вызывает StyleSet->Set("Concert.SessionContent.PackageRenamed", new IMAGE_PLUGIN_BRUSH_SVG("Icons/PackageRenamed_16x", Icon16x16))
87 Вызывает StyleSet->Set("Concert.SessionContent.PackageSaved", new IMAGE_PLUGIN_BRUSH_SVG("Icons/PackageSaved_16x", Icon16x16))
89 Вызывает StyleSet->Set("Concert.Ack.Ack", new IMAGE_PLUGIN_BRUSH("Icons/Ack_Ack_16x", Icon16x16))
90 Вызывает StyleSet->Set("Concert.Ack.Success", new IMAGE_PLUGIN_BRUSH("Icons/Ack_Success_16x", Icon16x16))
91 Вызывает StyleSet->Set("Concert.Ack.Failure", new IMAGE_PLUGIN_BRUSH("Icons/Ack_Fail_16x", Icon16x16))
93 Вызывает StyleSet->Set("Concert.PackageTransmission.Success", new IMAGE_PLUGIN_BRUSH("Icons/Ack_Success_16x", Icon16x16))
94 Вызывает StyleSet->Set("Concert.PackageTransmission.Failure", new IMAGE_PLUGIN_BRUSH("Icons/Ack_Fail_16x", Icon16x16))
96 Вызывает StyleSet->Set("Concert.Muted", new IMAGE_PLUGIN_BRUSH("Icons/Muted_16x", Icon16x16))
97 Вызывает StyleSet->Set("Concert.Unmuted", new IMAGE_PLUGIN_BRUSH("Icons/Unmuted_16x", Icon16x16))
99 Вызывает StyleSet->Set("Concert.HighlightHardDependencies", new IMAGE_PLUGIN_BRUSH("Icons/Ack_Ack_16x", Icon16x16))
102 Вызывает StyleSet->Set("Concert.Icon.Archive", new IMAGE_PLUGIN_BRUSH_SVG("Icons/Archive_16", Icon16x16))
103 Вызывает StyleSet->Set("Concert.Icon.Client", new IMAGE_PLUGIN_BRUSH_SVG("Icons/Client_16", Icon16x16))
104 Вызывает StyleSet->Set("Concert.Icon.CreateMultiUser", new IMAGE_PLUGIN_BRUSH_SVG("Icons/CreateMultiUser_16", Icon16x16))
105 Вызывает StyleSet->Set("Concert.Icon.Export", new IMAGE_PLUGIN_BRUSH_SVG("Icons/Export_16", Icon16x16))
106 Вызывает StyleSet->Set("Concert.Icon.Import", new IMAGE_PLUGIN_BRUSH_SVG("Icons/Import_16", Icon16x16))
107 Вызывает StyleSet->Set("Concert.Icon.LogServer", new IMAGE_PLUGIN_BRUSH_SVG("Icons/LogServer", Icon16x16))
108 Вызывает StyleSet->Set("Concert.Icon.LogSession", new IMAGE_PLUGIN_BRUSH_SVG("Icons/LogSession", Icon16x16))
109 Вызывает StyleSet->Set("Concert.Icon.MultiUser", new IMAGE_PLUGIN_BRUSH_SVG("Icons/MultiUser_16", Icon16x16))
110 Вызывает StyleSet->Set("Concert.Icon.Package", new IMAGE_PLUGIN_BRUSH_SVG("Icons/Package", Icon16x16))
111 Вызывает StyleSet->Set("Concert.Icon.Server", new IMAGE_PLUGIN_BRUSH_SVG("Icons/Server_16", Icon16x16))
114 Вызывает StyleSet->Set("Concert.Clients.DropShadow", new IMAGE_PLUGIN_BOX_BRUSH("ClientThumbnailDropShadow", FMargin(4.0f / 64.0f)))
115 Вызывает StyleSet->Set("Concert.Clients.ThumbnailAreaHoverBackground", new FSlateRoundedBoxBrush(FStyleColors::Hover, 4.0f))
116 Вызывает StyleSet->Set("Concert.Clients.ThumbnailAreaBackground", new FSlateRoundedBoxBrush(FStyleColors::Secondary, 4.0f))
117 Вызывает StyleSet->Set("Concert.Clients.ThumbnailTitle", new FSlateRoundedBoxBrush(FStyleColors::Recessed, 4.0f))
118 Вызывает StyleSet->Set("Concert.Clients.ThumbnailCurveBackground", new FSlateRoundedBoxBrush(FStyleColors::Secondary, 0.0f))
119 Вызывает StyleSet->Set("Concert.Clients.ThumbnailFooter", new FSlateRoundedBoxBrush(FStyleColors::Panel, 0.0f))
120 Вызывает StyleSet->Set("Concert.Clients.TileTableRow", FTableRowStyle() .SetEvenRowBackgroundBrush(FSlateNoResource() ) .SetEvenRowBackgroundHoveredBrush(FSlateNoResource()) .SetOddRowBackgroundBrush(FSlateNoResource()) .SetOddRowBackgroundHoveredBrush(FSlateNoResource()) .SetSelectorFocusedBrush(FSlateNoResource()) .SetActiveBrush(FSlateNoResource()) .SetActiveHoveredBrush(FSlateNoResource()) .SetInactiveBrush(FSlateNoResource()) .SetInactiveHoveredBrush(FSlateNoResource()) .SetTextColor(FSlateColor()) .SetSelectedTextColor(FSlateColor()) )
133 Вызывает StyleSet->Set("Concert.Clients.ClientNameTileFont", DEFAULT_FONT("Regular", 16))
137 Вызывает StyleSet->Set("Concert.Clients.NetworkGraph.Sent.LineColor", 0.7f * FLinearColor(.24f, .38f, .76f, 0.f))
138 Вызывает StyleSet->Set("Concert.Clients.NetworkGraph.Sent.FillColor", 0.4f * FLinearColor(.24f, .38f, .76f, 1.f))
140 Вызывает StyleSet->Set("Concert.Clients.NetworkGraph.Received.LineColor", 0.7f * FLinearColor(.85f, .27f, .27f, 0.f))
141 Вызывает StyleSet->Set("Concert.Clients.NetworkGraph.Received.FillColor", 0.4f * FLinearColor(.85f, .27f, .27f, 1.f))
143 Объявляет — constexpr float LineBrightness = 0.35f;
144 Объявляет — constexpr float TextBrightness = 0.5f;
145 Вызывает StyleSet->Set("Concert.Clients.NetworkGraph.GraphSeparatorLine.Thickness", 3.f)
146 Вызывает StyleSet->Set("Concert.Clients.NetworkGraph.GraphSeparatorLine.LineColor", FLinearColor(LineBrightness, LineBrightness, LineBrightness, 0.35f))
147 Вызывает StyleSet->Set("Concert.Clients.NetworkGraph.HorizontalHelperLine.Thickness", 2.f)
148 Вызывает StyleSet->Set("Concert.Clients.NetworkGraph.HorizontalHelperLine.LineColor", FLinearColor(LineBrightness, LineBrightness, LineBrightness, 0.35f))
149 Вызывает StyleSet->Set("Concert.Clients.NetworkGraph.HorizontalHelperLine.TextColor", FLinearColor(TextBrightness, TextBrightness, TextBrightness))
151 Возвращает StyleSet
```

<a id="sym-140049"></a>

## FConcertServerStyle::Initialize

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/ConcertServerStyle.h, строка 14 · prototype

```
void FConcertServerStyle::Initialize()
```

[Разбор связанной реализации](symbols-0141.md#sym-140043)

<a id="sym-140050"></a>

## FConcertServerStyle::Shutdown

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/ConcertServerStyle.h, строка 15 · prototype

```
void FConcertServerStyle::Shutdown()
```

[Разбор связанной реализации](symbols-0141.md#sym-140044)

<a id="sym-140051"></a>

## FConcertServerStyle::Get

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/ConcertServerStyle.h, строка 17 · prototype

```
const ISlateStyle & FConcertServerStyle::Get()
```

[Разбор связанной реализации](symbols-0141.md#sym-140045)

<a id="sym-140052"></a>

## FConcertServerStyle::GetStyleSetName

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/ConcertServerStyle.h, строка 18 · prototype

```
FName FConcertServerStyle::GetStyleSetName()
```

[Разбор связанной реализации](symbols-0141.md#sym-140046)

<a id="sym-140053"></a>

## FConcertServerStyle::InContent

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/ConcertServerStyle.h, строка 24 · prototype

```
FString FConcertServerStyle::InContent(const FString & RelativePath,const ANSICHAR * Extension)
```

[Разбор связанной реализации](symbols-0141.md#sym-140047)

<a id="sym-140054"></a>

## FConcertServerStyle::Create

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/ConcertServerStyle.h, строка 25 · prototype

```
TSharedRef<FSlateStyleSet> FConcertServerStyle::Create()
```

[Разбор связанной реализации](symbols-0141.md#sym-140048)

<a id="sym-140055"></a>

## UE::MultiUserServer::FConcertServerUIModule::StartupModule

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/MultiUserServerModule.cpp, строка 23 · function

```
void UE::MultiUserServer::FConcertServerUIModule::StartupModule()
```

AST · строки 23–31

```
25 Записывает в MultiUserServerLayoutIni значение GConfig->GetConfigFilename(TEXT("MultiUserServerLayout"))
27 Если (!FDialogCommands::IsRegistered())
29   Вызывает FDialogCommands::Register()
```

<a id="sym-140056"></a>

## UE::MultiUserServer::FConcertServerUIModule::ShutdownModule

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/MultiUserServerModule.cpp, строка 33 · function

```
void UE::MultiUserServer::FConcertServerUIModule::ShutdownModule()
```

AST · строки 33–40

```
35 Вызывает FConcertServerStyle::Shutdown()
37 Вызывает ModalWindowManager.Reset()
38 Вызывает WindowController.Reset()
39 Вызывает FSlateApplication::Shutdown()
```

<a id="sym-140057"></a>

## UE::MultiUserServer::FConcertServerUIModule::InitSlateForServer

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/MultiUserServerModule.cpp, строка 42 · function

```
void UE::MultiUserServer::FConcertServerUIModule::InitSlateForServer(FConcertSyncServerLoopInitArgs & InitArgs)
```

AST · строки 42–49

```
44 Если (ensureMsgf(!WindowController.IsValid(), TEXT("InitSlateForServer is designed to be called at most once to create UI to run alongside the Multi User server.")))
46   Вызывает InitArgs.PostInitServerLoop.AddRaw(this, &FConcertServerUIModule::InitializeSlateApplication)
47   Вызывает InitArgs.TickPostGameThread.AddRaw(this, &FConcertServerUIModule::TickSlate)
```

<a id="sym-140058"></a>

## UE::MultiUserServer::FConcertServerUIModule::PreInitializeMultiUser

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/MultiUserServerModule.cpp, строка 51 · function

```
void UE::MultiUserServer::FConcertServerUIModule::PreInitializeMultiUser()
```

AST · строки 51–59

```
53 Вызывает FModuleManager::Get().LoadModuleChecked("SlateCore")
54 Вызывает FConcertServerStyle::Initialize()
55 Вызывает FConcertFrontendStyle::Initialize()
58 Вызывает FModuleManager::Get().LoadModuleChecked("OutputLog")
```

<a id="sym-140059"></a>

## UE::MultiUserServer::FConcertServerUIModule::InitializeSlateApplication

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/MultiUserServerModule.cpp, строка 61 · function

```
void UE::MultiUserServer::FConcertServerUIModule::InitializeSlateApplication(TSharedRef<IConcertSyncServer> SyncServer)
```

AST · строки 61–76

```
63 Вызывает FSlateApplication::InitializeAsStandaloneApplication(GetStandardStandaloneRenderer())
64 Объявляет — const FText ApplicationTitle = LOCTEXT("AppTitle", "Unreal Multi User Server");
65 Вызывает FGlobalTabmanager::Get()->SetApplicationTitle(ApplicationTitle)
67 Вызывает PreInitializeMultiUser()
69 Записывает в CommandExecutor значение MakeUnique<FConcertConsoleCommandExecutor>()
70 Вызывает IModularFeatures::Get().RegisterModularFeature(IConsoleCommandExecutor::ModularFeatureName(), CommandExecutor.Get())
72 Записывает в WindowController значение MakeShared<FConcertServerWindowController>(FConcertServerWindowInitParams{ SyncServer, MultiUserServerLayoutIni })
73 Объявляет — const TSharedRef<SWindow> MainWindow = WindowController->CreateWindow();
75 Записывает в ModalWindowManager значение MakeShared<FModalWindowManager>(MainWindow)
```

<a id="sym-140060"></a>

## UE::MultiUserServer::FConcertServerUIModule::TickSlate

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/MultiUserServerModule.cpp, строка 78 · function

```
void UE::MultiUserServer::FConcertServerUIModule::TickSlate(double Tick)
```

AST · строки 78–82

```
80 Вызывает FSlateApplication::Get().PumpMessages()
81 Вызывает FSlateApplication::Get().Tick()
```

<a id="sym-140061"></a>

## IMPLEMENT_MODULE

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/MultiUserServerModule.cpp, строка 85 · prototype

```
IMPLEMENT_MODULE(UE::MultiUserServer::FConcertServerUIModule,MultiUserServer)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-140062"></a>

## UE::MultiUserServer::FConcertServerUIModule::Get

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/MultiUserServerModule.h, строка 22 · function

```
FConcertServerUIModule & UE::MultiUserServer::FConcertServerUIModule::Get()
```

Границы Ctags · строки 22–26

```
24 Объявляет — static const FName ModuleName = "MultiUserServer";
25 Возвращает FModuleManager::LoadModuleChecked<FConcertServerUIModule>(ModuleName)
```

<a id="sym-140063"></a>

## UE::MultiUserServer::FConcertServerUIModule::GetModalWindowManager

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/MultiUserServerModule.h, строка 28 · function

```
TSharedPtr<FModalWindowManager> UE::MultiUserServer::FConcertServerUIModule::GetModalWindowManager() const
```

AST · строки 28–28

```
28 Возвращает ModalWindowManager
```

<a id="sym-140064"></a>

## UE::MultiUserServer::FConcertServerUIModule::StartupModule

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/MultiUserServerModule.h, строка 31 · prototype

```
void UE::MultiUserServer::FConcertServerUIModule::StartupModule()
```

[Разбор связанной реализации](symbols-0141.md#sym-140055)

Комментарий исходника

```
~ Begin IModuleInterface Interface
```

<a id="sym-140065"></a>

## UE::MultiUserServer::FConcertServerUIModule::ShutdownModule

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/MultiUserServerModule.h, строка 32 · prototype

```
void UE::MultiUserServer::FConcertServerUIModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0141.md#sym-140056)

<a id="sym-140066"></a>

## UE::MultiUserServer::FConcertServerUIModule::InitSlateForServer

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/MultiUserServerModule.h, строка 36 · prototype

```
void UE::MultiUserServer::FConcertServerUIModule::InitSlateForServer(FConcertSyncServerLoopInitArgs & InitArgs)
```

[Разбор связанной реализации](symbols-0141.md#sym-140057)

Комментарий исходника

```
~ Begin IMultiUserServerModule Interface
```

<a id="sym-140067"></a>

## UE::MultiUserServer::FConcertServerUIModule::PreInitializeMultiUser

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/MultiUserServerModule.h, строка 53 · prototype

```
void UE::MultiUserServer::FConcertServerUIModule::PreInitializeMultiUser()
```

[Разбор связанной реализации](symbols-0141.md#sym-140058)

<a id="sym-140068"></a>

## UE::MultiUserServer::FConcertServerUIModule::InitializeSlateApplication

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/MultiUserServerModule.h, строка 54 · prototype

```
void UE::MultiUserServer::FConcertServerUIModule::InitializeSlateApplication(TSharedRef<IConcertSyncServer> SyncServer)
```

[Разбор связанной реализации](symbols-0141.md#sym-140059)

<a id="sym-140069"></a>

## UE::MultiUserServer::FConcertServerUIModule::TickSlate

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/MultiUserServerModule.h, строка 56 · prototype

```
void UE::MultiUserServer::FConcertServerUIModule::TickSlate(double Tick)
```

[Разбор связанной реализации](symbols-0141.md#sym-140060)

<a id="sym-140070"></a>

## UConcertTransportLogSettings::GetSettings

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Settings/ConcertTransportLogSettings.cpp, строка 5 · function

```
UConcertTransportLogSettings * UConcertTransportLogSettings::GetSettings()
```

AST · строки 5–8

```
7 Возвращает GetMutableDefault<UConcertTransportLogSettings>()
```

<a id="sym-140071"></a>

## UConcertTransportLogSettings::GetSettings

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Settings/ConcertTransportLogSettings.h, строка 17 · prototype

```
UConcertTransportLogSettings * UConcertTransportLogSettings::GetSettings()
```

[Разбор связанной реализации](symbols-0141.md#sym-140070)

<a id="sym-140072"></a>

## UMultiUserServerColumnVisibilitySettings::UMultiUserServerColumnVisibilitySettings

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Settings/MultiUserServerColumnVisibilitySettings.cpp, строка 12 · function

```
UMultiUserServerColumnVisibilitySettings::UMultiUserServerColumnVisibilitySettings()
```

AST · строки 12–47

```
14 Вызывает OnSessionBrowserColumnVisibilityChanged().AddLambda([this](const FColumnVisibilitySnapshot&) { SaveConfig(); })
18 Вызывает OnDeleteActivityDialogColumnVisibility().AddLambda([this](const FColumnVisibilitySnapshot&) { SaveConfig(); })
22 Вызывает OnArchivedActivityBrowserColumnVisibility().AddLambda([this](const FColumnVisibilitySnapshot&) { SaveConfig(); })
26 Вызывает OnLiveActivityBrowserColumnVisibility().AddLambda([this](const FColumnVisibilitySnapshot&) { SaveConfig(); })
30 Вызывает OnLiveSessionContentColumnVisibility().AddLambda([this](const FColumnVisibilitySnapshot&) { SaveConfig(); })
34 Вызывает OnTransportLogColumnVisibility().AddLambda([this](const FColumnVisibilitySnapshot&) { SaveConfig(); })
38 Вызывает OnOnPackageTransmissionColumnVisibilityChanged().AddLambda([this](const FColumnVisibilitySnapshot&) { SaveConfig(); })
43 Вызывает FCoreDelegates::OnPreExit.AddLambda([]() { UE::MultiUserServer::bIsShutdown = true; })
```

<a id="sym-140073"></a>

## UMultiUserServerColumnVisibilitySettings::UMultiUserServerColumnVisibilitySettings::__anonaeeba9090102

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Settings/MultiUserServerColumnVisibilitySettings.cpp, строка 15 · function

```
UMultiUserServerColumnVisibilitySettings::UMultiUserServerColumnVisibilitySettings::__anonaeeba9090102(const FColumnVisibilitySnapshot&)
```

Лямбда AST · строки 15–17

```
14 Захват лямбды — [this]
16 Вызывает SaveConfig()
```

<a id="sym-140074"></a>

## UMultiUserServerColumnVisibilitySettings::UMultiUserServerColumnVisibilitySettings::__anonaeeba9090202

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Settings/MultiUserServerColumnVisibilitySettings.cpp, строка 19 · function

```
UMultiUserServerColumnVisibilitySettings::UMultiUserServerColumnVisibilitySettings::__anonaeeba9090202(const FColumnVisibilitySnapshot&)
```

Лямбда AST · строки 19–21

```
18 Захват лямбды — [this]
20 Вызывает SaveConfig()
```

<a id="sym-140075"></a>

## UMultiUserServerColumnVisibilitySettings::UMultiUserServerColumnVisibilitySettings::__anonaeeba9090302

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Settings/MultiUserServerColumnVisibilitySettings.cpp, строка 23 · function

```
UMultiUserServerColumnVisibilitySettings::UMultiUserServerColumnVisibilitySettings::__anonaeeba9090302(const FColumnVisibilitySnapshot&)
```

Лямбда AST · строки 23–25

```
22 Захват лямбды — [this]
24 Вызывает SaveConfig()
```

<a id="sym-140076"></a>

## UMultiUserServerColumnVisibilitySettings::UMultiUserServerColumnVisibilitySettings::__anonaeeba9090402

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Settings/MultiUserServerColumnVisibilitySettings.cpp, строка 27 · function

```
UMultiUserServerColumnVisibilitySettings::UMultiUserServerColumnVisibilitySettings::__anonaeeba9090402(const FColumnVisibilitySnapshot&)
```

Лямбда AST · строки 27–29

```
26 Захват лямбды — [this]
28 Вызывает SaveConfig()
```

<a id="sym-140077"></a>

## UMultiUserServerColumnVisibilitySettings::UMultiUserServerColumnVisibilitySettings::__anonaeeba9090502

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Settings/MultiUserServerColumnVisibilitySettings.cpp, строка 31 · function

```
UMultiUserServerColumnVisibilitySettings::UMultiUserServerColumnVisibilitySettings::__anonaeeba9090502(const FColumnVisibilitySnapshot&)
```

Лямбда AST · строки 31–33

```
30 Захват лямбды — [this]
32 Вызывает SaveConfig()
```

<a id="sym-140078"></a>

## UMultiUserServerColumnVisibilitySettings::UMultiUserServerColumnVisibilitySettings::__anonaeeba9090602

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Settings/MultiUserServerColumnVisibilitySettings.cpp, строка 35 · function

```
UMultiUserServerColumnVisibilitySettings::UMultiUserServerColumnVisibilitySettings::__anonaeeba9090602(const FColumnVisibilitySnapshot&)
```

Лямбда AST · строки 35–37

```
34 Захват лямбды — [this]
36 Вызывает SaveConfig()
```

<a id="sym-140079"></a>

## UMultiUserServerColumnVisibilitySettings::UMultiUserServerColumnVisibilitySettings::__anonaeeba9090702

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Settings/MultiUserServerColumnVisibilitySettings.cpp, строка 39 · function

```
UMultiUserServerColumnVisibilitySettings::UMultiUserServerColumnVisibilitySettings::__anonaeeba9090702(const FColumnVisibilitySnapshot&)
```

Лямбда AST · строки 39–41

```
38 Захват лямбды — [this]
40 Вызывает SaveConfig()
```

<a id="sym-140080"></a>

## UMultiUserServerColumnVisibilitySettings::UMultiUserServerColumnVisibilitySettings::__anonaeeba9090802

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Settings/MultiUserServerColumnVisibilitySettings.cpp, строка 44 · function

```
UMultiUserServerColumnVisibilitySettings::UMultiUserServerColumnVisibilitySettings::__anonaeeba9090802()
```

Лямбда AST · строки 44–46

```
43 Захват лямбды — []
45 Записывает в UE::MultiUserServer::bIsShutdown значение true
```

<a id="sym-140081"></a>

## UMultiUserServerColumnVisibilitySettings::GetSettings

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Settings/MultiUserServerColumnVisibilitySettings.cpp, строка 49 · function

```
UMultiUserServerColumnVisibilitySettings * UMultiUserServerColumnVisibilitySettings::GetSettings()
```

AST · строки 49–55

```
52 Возвращает UE::MultiUserServer::bIsShutdown ? nullptr : GetMutableDefault<UMultiUserServerColumnVisibilitySettings>()
```

<a id="sym-140082"></a>

## UMultiUserServerColumnVisibilitySettings::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Settings/MultiUserServerColumnVisibilitySettings.h, строка 17 · prototype

```
UMultiUserServerColumnVisibilitySettings::DECLARE_MULTICAST_DELEGATE_OneParam(FOnColumnVisibilitySnapshotChanged,const FColumnVisibilitySnapshot &)
```

Явное объявление · строки 17–17

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnColumnVisibilitySnapshotChanged,const FColumnVisibilitySnapshot &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-140083"></a>

## UMultiUserServerColumnVisibilitySettings::UMultiUserServerColumnVisibilitySettings

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Settings/MultiUserServerColumnVisibilitySettings.h, строка 19 · prototype

```
UMultiUserServerColumnVisibilitySettings::UMultiUserServerColumnVisibilitySettings()
```

[Разбор связанной реализации](symbols-0141.md#sym-140072)

<a id="sym-140084"></a>

## UMultiUserServerColumnVisibilitySettings::GetSettings

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Settings/MultiUserServerColumnVisibilitySettings.h, строка 21 · prototype

```
UMultiUserServerColumnVisibilitySettings * UMultiUserServerColumnVisibilitySettings::GetSettings()
```

[Разбор связанной реализации](symbols-0141.md#sym-140081)

<a id="sym-140085"></a>

## UMultiUserServerColumnVisibilitySettings::GetSessionBrowserColumnVisibility

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Settings/MultiUserServerColumnVisibilitySettings.h, строка 23 · function

```
const FColumnVisibilitySnapshot & UMultiUserServerColumnVisibilitySettings::GetSessionBrowserColumnVisibility() const
```

Границы Ctags · строки 23–23

```
23 Возвращает SessionBrowserColumnVisibility
```

<a id="sym-140086"></a>

## UMultiUserServerColumnVisibilitySettings::SetSessionBrowserColumnVisibility

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Settings/MultiUserServerColumnVisibilitySettings.h, строка 24 · function

```
void UMultiUserServerColumnVisibilitySettings::SetSessionBrowserColumnVisibility(FColumnVisibilitySnapshot NewValue)
```

AST · строки 24–24

```
24 Записывает в SessionBrowserColumnVisibility значение MoveTemp(NewValue)
24 Вызывает OnSessionBrowserColumnVisibilityChangedEvent.Broadcast(SessionBrowserColumnVisibility)
```

<a id="sym-140087"></a>

## UMultiUserServerColumnVisibilitySettings::OnSessionBrowserColumnVisibilityChanged

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Settings/MultiUserServerColumnVisibilitySettings.h, строка 25 · function

```
FOnColumnVisibilitySnapshotChanged & UMultiUserServerColumnVisibilitySettings::OnSessionBrowserColumnVisibilityChanged()
```

Границы Ctags · строки 25–25

```
25 Возвращает OnSessionBrowserColumnVisibilityChangedEvent
```

<a id="sym-140088"></a>

## UMultiUserServerColumnVisibilitySettings::GetDeleteActivityDialogColumnVisibility

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Settings/MultiUserServerColumnVisibilitySettings.h, строка 27 · function

```
const FColumnVisibilitySnapshot & UMultiUserServerColumnVisibilitySettings::GetDeleteActivityDialogColumnVisibility() const
```

Границы Ctags · строки 27–27

```
27 Возвращает DeleteActivityDialogColumnVisibility
```

<a id="sym-140089"></a>

## UMultiUserServerColumnVisibilitySettings::SetDeleteActivityDialogColumnVisibility

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Settings/MultiUserServerColumnVisibilitySettings.h, строка 28 · function

```
void UMultiUserServerColumnVisibilitySettings::SetDeleteActivityDialogColumnVisibility(FColumnVisibilitySnapshot NewValue)
```

AST · строки 28–28

```
28 Записывает в DeleteActivityDialogColumnVisibility значение MoveTemp(NewValue)
28 Вызывает OnDeleteActivityDialogColumnVisibilityEvent.Broadcast(DeleteActivityDialogColumnVisibility)
```

<a id="sym-140090"></a>

## UMultiUserServerColumnVisibilitySettings::OnDeleteActivityDialogColumnVisibility

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Settings/MultiUserServerColumnVisibilitySettings.h, строка 29 · function

```
FOnColumnVisibilitySnapshotChanged & UMultiUserServerColumnVisibilitySettings::OnDeleteActivityDialogColumnVisibility()
```

Границы Ctags · строки 29–29

```
29 Возвращает OnDeleteActivityDialogColumnVisibilityEvent
```

<a id="sym-140091"></a>

## UMultiUserServerColumnVisibilitySettings::GetArchivedActivityBrowserColumnVisibility

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Settings/MultiUserServerColumnVisibilitySettings.h, строка 31 · function

```
const FColumnVisibilitySnapshot & UMultiUserServerColumnVisibilitySettings::GetArchivedActivityBrowserColumnVisibility() const
```

Границы Ctags · строки 31–31

```
31 Возвращает ArchivedActivityBrowserColumnVisibility
```

<a id="sym-140092"></a>

## UMultiUserServerColumnVisibilitySettings::SetArchivedActivityBrowserColumnVisibility

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Settings/MultiUserServerColumnVisibilitySettings.h, строка 32 · function

```
void UMultiUserServerColumnVisibilitySettings::SetArchivedActivityBrowserColumnVisibility(FColumnVisibilitySnapshot NewValue)
```

AST · строки 32–32

```
32 Записывает в ArchivedActivityBrowserColumnVisibility значение MoveTemp(NewValue)
32 Вызывает OnArchivedActivityBrowserColumnVisibilityEvent.Broadcast(ArchivedActivityBrowserColumnVisibility)
```

<a id="sym-140093"></a>

## UMultiUserServerColumnVisibilitySettings::OnArchivedActivityBrowserColumnVisibility

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Settings/MultiUserServerColumnVisibilitySettings.h, строка 33 · function

```
FOnColumnVisibilitySnapshotChanged & UMultiUserServerColumnVisibilitySettings::OnArchivedActivityBrowserColumnVisibility()
```

Границы Ctags · строки 33–33

```
33 Возвращает OnArchivedActivityBrowserColumnVisibilityEvent
```

<a id="sym-140094"></a>

## UMultiUserServerColumnVisibilitySettings::GetLiveActivityBrowserColumnVisibility

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Settings/MultiUserServerColumnVisibilitySettings.h, строка 35 · function

```
const FColumnVisibilitySnapshot & UMultiUserServerColumnVisibilitySettings::GetLiveActivityBrowserColumnVisibility() const
```

Границы Ctags · строки 35–35

```
35 Возвращает LiveActivityBrowserColumnVisibility
```

<a id="sym-140095"></a>

## UMultiUserServerColumnVisibilitySettings::SetLiveActivityBrowserColumnVisibility

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Settings/MultiUserServerColumnVisibilitySettings.h, строка 36 · function

```
void UMultiUserServerColumnVisibilitySettings::SetLiveActivityBrowserColumnVisibility(FColumnVisibilitySnapshot NewValue)
```

AST · строки 36–36

```
36 Записывает в LiveActivityBrowserColumnVisibility значение MoveTemp(NewValue)
36 Вызывает OnLiveActivityBrowserColumnVisibilityEvent.Broadcast(LiveActivityBrowserColumnVisibility)
```

<a id="sym-140096"></a>

## UMultiUserServerColumnVisibilitySettings::OnLiveActivityBrowserColumnVisibility

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Settings/MultiUserServerColumnVisibilitySettings.h, строка 37 · function

```
FOnColumnVisibilitySnapshotChanged & UMultiUserServerColumnVisibilitySettings::OnLiveActivityBrowserColumnVisibility()
```

Границы Ctags · строки 37–37

```
37 Возвращает OnLiveActivityBrowserColumnVisibilityEvent
```

<a id="sym-140097"></a>

## UMultiUserServerColumnVisibilitySettings::GetLiveSessionContentColumnVisibility

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Settings/MultiUserServerColumnVisibilitySettings.h, строка 39 · function

```
const FColumnVisibilitySnapshot & UMultiUserServerColumnVisibilitySettings::GetLiveSessionContentColumnVisibility() const
```

Границы Ctags · строки 39–39

```
39 Возвращает LiveSessionContentColumnVisibility
```

<a id="sym-140098"></a>

## UMultiUserServerColumnVisibilitySettings::SetLiveSessionContentColumnVisibility

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Settings/MultiUserServerColumnVisibilitySettings.h, строка 40 · function

```
void UMultiUserServerColumnVisibilitySettings::SetLiveSessionContentColumnVisibility(FColumnVisibilitySnapshot NewValue)
```

AST · строки 40–40

```
40 Записывает в LiveSessionContentColumnVisibility значение MoveTemp(NewValue)
40 Вызывает OnLiveSessionContentColumnVisibilityEvent.Broadcast(LiveSessionContentColumnVisibility)
```

<a id="sym-140099"></a>

## UMultiUserServerColumnVisibilitySettings::OnLiveSessionContentColumnVisibility

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Settings/MultiUserServerColumnVisibilitySettings.h, строка 41 · function

```
FOnColumnVisibilitySnapshotChanged & UMultiUserServerColumnVisibilitySettings::OnLiveSessionContentColumnVisibility()
```

Границы Ctags · строки 41–41

```
41 Возвращает OnLiveSessionContentColumnVisibilityEvent
```

<a id="sym-140100"></a>

## UMultiUserServerColumnVisibilitySettings::GetTransportLogColumnVisibility

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Settings/MultiUserServerColumnVisibilitySettings.h, строка 43 · function

```
const FColumnVisibilitySnapshot & UMultiUserServerColumnVisibilitySettings::GetTransportLogColumnVisibility() const
```

Границы Ctags · строки 43–43

```
43 Возвращает TransportLogColumnVisibility
```

<a id="sym-140101"></a>

## UMultiUserServerColumnVisibilitySettings::SetTransportLogColumnVisibility

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Settings/MultiUserServerColumnVisibilitySettings.h, строка 44 · function

```
void UMultiUserServerColumnVisibilitySettings::SetTransportLogColumnVisibility(FColumnVisibilitySnapshot NewValue)
```

AST · строки 44–44

```
44 Записывает в TransportLogColumnVisibility значение MoveTemp(NewValue)
44 Вызывает OnTransportLogColumnVisibilityEvent.Broadcast(TransportLogColumnVisibility)
```

<a id="sym-140102"></a>

## UMultiUserServerColumnVisibilitySettings::OnTransportLogColumnVisibility

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Settings/MultiUserServerColumnVisibilitySettings.h, строка 45 · function

```
FOnColumnVisibilitySnapshotChanged & UMultiUserServerColumnVisibilitySettings::OnTransportLogColumnVisibility()
```

Границы Ctags · строки 45–45

```
45 Возвращает OnTransportLogColumnVisibilityEvent
```

<a id="sym-140103"></a>

## UMultiUserServerColumnVisibilitySettings::GetPackageTransmissionColumnVisibility

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Settings/MultiUserServerColumnVisibilitySettings.h, строка 47 · function

```
const FColumnVisibilitySnapshot & UMultiUserServerColumnVisibilitySettings::GetPackageTransmissionColumnVisibility() const
```

Границы Ctags · строки 47–47

```
47 Возвращает PackageTransmissionColumnVisibility
```

<a id="sym-140104"></a>

## UMultiUserServerColumnVisibilitySettings::SetPackageTransmissionColumnVisibility

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Settings/MultiUserServerColumnVisibilitySettings.h, строка 48 · function

```
void UMultiUserServerColumnVisibilitySettings::SetPackageTransmissionColumnVisibility(FColumnVisibilitySnapshot NewValue)
```

AST · строки 48–48

```
48 Записывает в PackageTransmissionColumnVisibility значение MoveTemp(NewValue)
48 Вызывает OnPackageTransmissionColumnVisibilityChangedEvent.Broadcast(PackageTransmissionColumnVisibility)
```

<a id="sym-140105"></a>

## UMultiUserServerColumnVisibilitySettings::OnOnPackageTransmissionColumnVisibilityChanged

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Settings/MultiUserServerColumnVisibilitySettings.h, строка 49 · function

```
FOnColumnVisibilitySnapshotChanged & UMultiUserServerColumnVisibilitySettings::OnOnPackageTransmissionColumnVisibilityChanged()
```

Границы Ctags · строки 49–49

```
49 Возвращает OnPackageTransmissionColumnVisibilityChangedEvent
```

<a id="sym-140106"></a>

## UMultiUserServerPackageTransmissionSettings::GetSettings

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Settings/MultiUserServerPackageTransmissionSettings.cpp, строка 5 · function

```
UMultiUserServerPackageTransmissionSettings * UMultiUserServerPackageTransmissionSettings::GetSettings()
```

AST · строки 5–8

```
7 Возвращает GetMutableDefault<UMultiUserServerPackageTransmissionSettings>()
```

<a id="sym-140107"></a>

## UMultiUserServerPackageTransmissionSettings::GetSettings

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Settings/MultiUserServerPackageTransmissionSettings.h, строка 17 · prototype

```
UMultiUserServerPackageTransmissionSettings * UMultiUserServerPackageTransmissionSettings::GetSettings()
```

[Разбор связанной реализации](symbols-0141.md#sym-140106)

<a id="sym-140108"></a>

## UMultiUserServerUserPreferences::GetSettings

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Settings/MultiUserServerUserPreferences.cpp, строка 5 · function

```
UMultiUserServerUserPreferences * UMultiUserServerUserPreferences::GetSettings()
```

AST · строки 5–8

```
7 Возвращает GetMutableDefault<UMultiUserServerUserPreferences>()
```

<a id="sym-140109"></a>

## UMultiUserServerUserPreferences::GetSettings

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Settings/MultiUserServerUserPreferences.h, строка 16 · prototype

```
UMultiUserServerUserPreferences * UMultiUserServerUserPreferences::GetSettings()
```

[Разбор связанной реализации](symbols-0141.md#sym-140108)

<a id="sym-140110"></a>

## UE::MultiUserServer::FConcertServerSessionBrowserController::GetNumConnectedClients

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Browser/ConcertServerSessionBrowserController.cpp, строка 24 · function

```
int32 UE::MultiUserServer::FConcertServerSessionBrowserController::GetNumConnectedClients(const FGuid & SessionId) const
```

AST · строки 24–28

```
26 Объявляет — TSharedPtr<IConcertServerSession> Session = ServerInstance->GetConcertServer()->GetLiveSession(SessionId);
27 Возвращает ensure(Session) ? Session->GetSessionClients().Num() : 0
```

<a id="sym-140111"></a>

## UE::MultiUserServer::FConcertServerSessionBrowserController::~FConcertServerSessionBrowserController

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Browser/ConcertServerSessionBrowserController.cpp, строка 30 · function

```
UE::MultiUserServer::FConcertServerSessionBrowserController::~FConcertServerSessionBrowserController()
```

AST · строки 30–36

```
32 Вызывает ConcertServerEvents::OnLiveSessionCreated().RemoveAll(this)
33 Вызывает ConcertServerEvents::OnLiveSessionDestroyed().RemoveAll(this)
34 Вызывает ConcertServerEvents::OnArchivedSessionCreated().RemoveAll(this)
35 Вызывает ConcertServerEvents::OnArchivedSessionDestroyed().RemoveAll(this)
```

<a id="sym-140112"></a>

## UE::MultiUserServer::FConcertServerSessionBrowserController::Init

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Browser/ConcertServerSessionBrowserController.cpp, строка 38 · function

```
void UE::MultiUserServer::FConcertServerSessionBrowserController::Init(const FConcertComponentInitParams & Params)
```

AST · строки 38–58

```
40 Записывает в ServerInstance значение Params.Server
41 Записывает в Owner значение Params.WindowController
43 Вызывает FGlobalTabmanager::Get()->RegisterTabSpawner( ConcertServerTabs::GetSessionBrowserTabId(), FOnSpawnTab::CreateRaw(this, &FConcertServerSessionBrowserController::SpawnSessionBrowserTab, Params.WindowController->GetRootWindow()) ) .SetDisplayName(LOCTEXT("SessionBrowserTabTitleLong", "Session Browser")) .SetTooltipText(LOCTEXT("SessionBrowserTooltipText", "A section to browse, start, archive, and restore server sessions.")) .SetIcon(FSlateIcon(FConcertServerStyle::GetStyleSetName(), TEXT("Concert.Icon.MultiUser")) )
51 Вызывает Params.MainStack->AddTab(ConcertServerTabs::GetSessionBrowserTabId(), ETabState::OpenedTab) ->SetForegroundTab(ConcertServerTabs::GetSessionBrowserTabId())
54 Вызывает ConcertServerEvents::OnLiveSessionCreated().AddSP(this, &FConcertServerSessionBrowserController::OnLiveSessionCreated)
55 Вызывает ConcertServerEvents::OnLiveSessionDestroyed().AddSP(this, &FConcertServerSessionBrowserController::OnLiveSessionDestroyed)
56 Вызывает ConcertServerEvents::OnArchivedSessionCreated().AddSP(this, &FConcertServerSessionBrowserController::OnArchivedSessionCreated)
57 Вызывает ConcertServerEvents::OnArchivedSessionDestroyed().AddSP(this, &FConcertServerSessionBrowserController::OnArchivedSessionDestroyed)
```

<a id="sym-140113"></a>

## UE::MultiUserServer::FConcertServerSessionBrowserController::OpenTab

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Browser/ConcertServerSessionBrowserController.cpp, строка 60 · function

```
void UE::MultiUserServer::FConcertServerSessionBrowserController::OpenTab()
```

AST · строки 60–63

```
62 Вызывает FGlobalTabmanager::Get()->TryInvokeTab(ConcertServerTabs::GetSessionBrowserTabId())
```

<a id="sym-140114"></a>

## UE::MultiUserServer::FConcertServerSessionBrowserController::GetServers

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Browser/ConcertServerSessionBrowserController.cpp, строка 65 · function

```
TArray<FConcertServerInfo> UE::MultiUserServer::FConcertServerSessionBrowserController::GetServers() const
```

AST · строки 65–68

```
67 Возвращает { ServerInstance->GetConcertServer()->GetServerInfo() }
```

<a id="sym-140115"></a>

## UE::MultiUserServer::FConcertServerSessionBrowserController::GetActiveSessions

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Browser/ConcertServerSessionBrowserController.cpp, строка 70 · function

```
TArray<IConcertSessionBrowserController::FActiveSessionInfo> UE::MultiUserServer::FConcertServerSessionBrowserController::GetActiveSessions() const
```

AST · строки 70–84

```
72 Объявляет — const FConcertServerInfo& ServerInfo = ServerInstance->GetConcertServer()->GetServerInfo();
73 Объявляет — const TArray<TSharedPtr<IConcertServerSession>> ServerSessions = ServerInstance->GetConcertServer()->GetLiveSessions();
75 Объявляет — TArray<FActiveSessionInfo> Result;
76 Вызывает Result.Reserve(ServerSessions.Num())
77 Перебор — for (const TSharedPtr<IConcertServerSession>& LiveSession : ServerSessions)
79   Объявляет — FActiveSessionInfo Info{ ServerInfo, LiveSession->GetSessionInfo(), LiveSession->GetSessionClients() };
80   Вызывает Result.Add(Info)
83 Возвращает Result
```

<a id="sym-140116"></a>

## UE::MultiUserServer::FConcertServerSessionBrowserController::GetArchivedSessions

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Browser/ConcertServerSessionBrowserController.cpp, строка 86 · function

```
TArray<IConcertSessionBrowserController::FArchivedSessionInfo> UE::MultiUserServer::FConcertServerSessionBrowserController::GetArchivedSessions() const
```

AST · строки 86–99

```
88 Объявляет — const FConcertServerInfo& ServerInfo = ServerInstance->GetConcertServer()->GetServerInfo();
89 Объявляет — const TArray<FConcertSessionInfo> ConcertSessionInfos = ServerInstance->GetConcertServer()->GetArchivedSessionInfos();
91 Объявляет — TArray<FArchivedSessionInfo> Result;
92 Вызывает Result.Reserve(ConcertSessionInfos.Num())
93 Перебор — for (const FConcertSessionInfo& SessionInfo : ConcertSessionInfos)
95   Вызывает Result.Emplace(ServerInfo, SessionInfo)
98 Возвращает Result
```

<a id="sym-140117"></a>

## UE::MultiUserServer::FConcertServerSessionBrowserController::GetActiveSessionInfo

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Browser/ConcertServerSessionBrowserController.cpp, строка 101 · function

```
TOptional<FConcertSessionInfo> UE::MultiUserServer::FConcertServerSessionBrowserController::GetActiveSessionInfo(const FGuid & AdminEndpoint,const FGuid & SessionId) const
```

AST · строки 101–105

```
103 Объявляет — const TSharedPtr<IConcertServerSession> LiveSession = ServerInstance->GetConcertServer()->GetLiveSession(SessionId);
104 Возвращает LiveSession ? LiveSession->GetSessionInfo() : TOptional<FConcertSessionInfo>{}
```

<a id="sym-140118"></a>

## UE::MultiUserServer::FConcertServerSessionBrowserController::GetArchivedSessionInfo

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Browser/ConcertServerSessionBrowserController.cpp, строка 107 · function

```
TOptional<FConcertSessionInfo> UE::MultiUserServer::FConcertServerSessionBrowserController::GetArchivedSessionInfo(const FGuid & AdminEndpoint,const FGuid & SessionId) const
```

AST · строки 107–110

```
109 Возвращает ServerInstance->GetConcertServer()->GetArchivedSessionInfo(SessionId)
```

<a id="sym-140119"></a>

## UE::MultiUserServer::FConcertServerSessionBrowserController::CreateSession

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Browser/ConcertServerSessionBrowserController.cpp, строка 112 · function

```
void UE::MultiUserServer::FConcertServerSessionBrowserController::CreateSession(const FGuid & ServerAdminEndpointId,const FString & SessionName,const FString & ProjectName)
```

AST · строки 112–139

```
114 Объявляет — FConcertSessionInfo SessionInfo = ServerInstance->GetConcertServer()->CreateSessionInfo();
115 Записывает в SessionInfo.SessionName значение SessionName
116 Вызывает SessionInfo.Settings.Initialize()
117 Если (!ProjectName.IsEmpty())
119   Записывает в SessionInfo.Settings.ProjectName значение ProjectName
121 Объявляет — FConcertSessionVersionInfo VersionInfo;
122 Вызывает VersionInfo.Initialize(false /* bSupportMixedBuildTypes */ )
123 Вызывает SessionInfo.VersionInfos.Emplace(VersionInfo)
125 Объявляет — FAsyncTaskNotification Notification( MakeAsyncNotification(FText::Format(LOCTEXT("CreateSessionFmt.InProgress", "Created Session '{0}'"), FText::FromString(SessionName))) );
128 Объявляет — FText FailureReason = FText::GetEmpty();
129 Объявляет — const bool bSuccess = ServerInstance->GetConcertServer()->CreateSession(SessionInfo, FailureReason) != nullptr;
131 Вызывает CloseAsyncNotification( Notification, bSuccess, bSuccess ? FText::Format(LOCTEXT("CreateSessionFmt.Success", "Created Session '{0}'"), FText::FromString(SessionName)) : FText::Format(LOCTEXT("CreateSessionFmt.Failure", "Failed to create Session '{0}'"), FText::FromString(SessionName)), FailureReason )
```

<a id="sym-140120"></a>

## UE::MultiUserServer::FConcertServerSessionBrowserController::ArchiveSession

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Browser/ConcertServerSessionBrowserController.cpp, строка 141 · function

```
void UE::MultiUserServer::FConcertServerSessionBrowserController::ArchiveSession(const FGuid & ServerAdminEndpointId,const FGuid & SessionId,const FString & ArchiveName,const FConcertSessionFilter & SessionFilter)
```

AST · строки 141–158

```
143 Объявляет — FAsyncTaskNotification Notification( MakeAsyncNotification(FText::Format(LOCTEXT("ArchivedSessionFmt.InProgress", "Archiving new Session '{0}'"), FText::FromString(ArchiveName))) );
147 Объявляет — FText FailureReason = FText::GetEmpty();
148 Объявляет — const bool bSuccess = ServerInstance->GetConcertServer()->ArchiveSession(SessionId, ArchiveName, SessionFilter, FailureReason).IsValid();
150 Вызывает CloseAsyncNotification( Notification, bSuccess, bSuccess ? FText::Format(LOCTEXT("ArchiveSessionFmt.Success", "Archived Session '{0}'"), FText::FromString(ArchiveName)) : FText::Format(LOCTEXT("ArchiveSessionFmt.Failure", "Failed to archive Session '{0}'"), FText::FromString(ArchiveName)), FailureReason )
```

<a id="sym-140121"></a>

## UE::MultiUserServer::FConcertServerSessionBrowserController::RestoreSession

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Browser/ConcertServerSessionBrowserController.cpp, строка 160 · function

```
void UE::MultiUserServer::FConcertServerSessionBrowserController::RestoreSession(const FGuid & ServerAdminEndpointId,const FGuid & SessionId,const FString & RestoredName,const FConcertSessionFilter & SessionFilter)
```

AST · строки 160–181

```
162 Если (TOptional<FConcertSessionInfo> SessionInfo = GetArchivedSessionInfo(ServerAdminEndpointId, SessionId))
164   Объявляет — FAsyncTaskNotification Notification( MakeAsyncNotification(FText::Format(LOCTEXT("RestoreSessionFmt.InProgress", "Restoring Session '{0}'"), FText::FromString(RestoredName))) );
168   Объявляет — FText FailureReason = FText::GetEmpty();
169   Записывает в SessionInfo->SessionName значение RestoredName
170   Объявляет — const bool bSuccess = ServerInstance->GetConcertServer()->RestoreSession(SessionId, *SessionInfo, SessionFilter, FailureReason).IsValid();
172   Вызывает CloseAsyncNotification( Notification, bSuccess, bSuccess ? FText::Format(LOCTEXT("RestoreSessionFmt.Success", "Restored Session '{0}'"), FText::FromString(RestoredName)) : FText::Format(LOCTEXT("RestoreSessionFmt.Failure", "Failed to restore Session '{0}'"), FText::FromString(RestoredName)), FailureReason )
```

<a id="sym-140122"></a>

## UE::MultiUserServer::FConcertServerSessionBrowserController::DeleteSessions

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Browser/ConcertServerSessionBrowserController.cpp, строка 183 · function

```
void UE::MultiUserServer::FConcertServerSessionBrowserController::DeleteSessions(const FGuid & ServerAdminEndpointId,const TArray<FGuid> & SessionIds)
```

AST · строки 183–253

```
186 Если (SessionIds.Num() == 1)
188   Объявляет — const FString SessionName = GetSessionName(ServerAdminEndpointId, SessionIds[0]).Get(SessionIds[0].ToString());
189   Объявляет — FAsyncTaskNotification Notification( MakeAsyncNotification(FText::Format(LOCTEXT("DeleteSessionFmt.InProgress", "Deleting session '{0}'"), FText::FromString(SessionName))) );
193   Объявляет — FText FailureReason;
194   Объявляет — const bool bSuccess = DeleteSession(ServerAdminEndpointId, SessionIds[0], FailureReason);
196   Вызывает CloseAsyncNotification( Notification, bSuccess, bSuccess ? FText::Format(LOCTEXT("DeleteSessionFmt.Success", "Deleted Session '{0}'"), FText::FromString(SessionName)) : FText::Format(LOCTEXT("DeleteSessionFmt.Failure", "Failed to archive Session '{0}'"), FText::FromString(SessionIds[0].ToString())), FailureReason )
204   Завершает вызов без значения
207 Объявляет — FAsyncTaskNotification Notification( MakeAsyncNotification(FText::Format(LOCTEXT("DeleteSessionsFmt.InProgress", "Deleting {0} sessions"), SessionIds.Num())) );
211 Операция — using FSessionName = FString;
212 Операция — using FReasonText = FText;
214 Объявляет — TArray<TPair<FSessionName, FReasonText>> Failures;
215 Объявляет — int32 NumberSuccessful = 0;
216 Перебор — for (const FGuid& SessionId : SessionIds)
218   Объявляет — FText FailureReason;
219   Если (DeleteSession(ServerAdminEndpointId, SessionId, FailureReason))
221     Операция — ++NumberSuccessful
223   Иначе
225     Объявляет — const TOptional<FString> SessionName = GetSessionName(ServerAdminEndpointId, SessionId);
226     Вызывает Failures.Add({ SessionName.Get(SessionId.ToString()), FailureReason })
230 Если (Failures.Num() == 0)
232   Вызывает CloseAsyncNotification( Notification, true, FText::Format(LOCTEXT("DeleteSessionsFmt.Success", "Deleted {0} Sessions"), NumberSuccessful) )
238 Иначе
241   Объявляет — TStringBuilder<512> SubText;
242   Перебор — for (const TPair<FSessionName, FReasonText>& Failure : Failures)
244     Операция — SubText << Failure.Key << TEXT(": ") << Failure.Value.ToString() << TEXT("\n")
246   Вызывает CloseAsyncNotification( Notification, false, FText::Format(LOCTEXT("DeletedSessionsFmt.Failure", "Deleted {0} of {1} Sessions."), NumberSuccessful, SessionIds.Num()), FText::FromString(SubText.ToString()) )
```

<a id="sym-140123"></a>

## UE::MultiUserServer::FConcertServerSessionBrowserController::SpawnSessionBrowserTab

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Browser/ConcertServerSessionBrowserController.cpp, строка 255 · function

```
TSharedRef<SDockTab> UE::MultiUserServer::FConcertServerSessionBrowserController::SpawnSessionBrowserTab(const FSpawnTabArgs & Args,TSharedPtr<SWindow> RootWindow)
```

AST · строки 255–271

```
257 Объявляет — const TSharedRef<SDockTab> DockTab = SNew(SDockTab) .Label(LOCTEXT("SessionBrowserTabTitle", "Sessions")) .TabRole(MajorTab) .CanEverClose(false);
262 Вызывает DockTab->SetContent( SAssignNew(ConcertBrowser, SConcertServerSessionBrowser, SharedThis(this)) .ConstructUnderMajorTab(DockTab) .ConstructUnderWindow(RootWindow) .DoubleClickLiveSession(this, &FConcertServerSessionBrowserController::OpenSession) .DoubleClickArchivedSession(this, &FConcertServerSessionBrowserController::OpenSession) )
270 Возвращает DockTab
```

<a id="sym-140124"></a>

## UE::MultiUserServer::FConcertServerSessionBrowserController::RefreshSessionList

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Browser/ConcertServerSessionBrowserController.cpp, строка 273 · function

```
void UE::MultiUserServer::FConcertServerSessionBrowserController::RefreshSessionList()
```

AST · строки 273–281

```
275 Если (ConcertBrowser.IsValid())
279   Вызывает ConcertBrowser->RequestRefreshListNextTick()
```

<a id="sym-140125"></a>

## UE::MultiUserServer::FConcertServerSessionBrowserController::OpenSession

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Browser/ConcertServerSessionBrowserController.cpp, строка 283 · function

```
void UE::MultiUserServer::FConcertServerSessionBrowserController::OpenSession(const TSharedPtr<FConcertSessionTreeItem> & SessionItem)
```

AST · строки 283–286

```
285 Вызывает Owner.Pin()->OpenSessionTab(SessionItem->SessionId)
```

<a id="sym-140126"></a>

## UE::MultiUserServer::FConcertServerSessionBrowserController::RenameActiveSessionInternal

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Browser/ConcertServerSessionBrowserController.cpp, строка 288 · function

```
void UE::MultiUserServer::FConcertServerSessionBrowserController::RenameActiveSessionInternal(const FGuid & ServerAdminEndpointId,const FGuid & SessionId,const FString & NewName)
```

AST · строки 288–294

```
290 Если (const TOptional<FConcertSessionInfo> SessionInfo = GetActiveSessionInfo(ServerAdminEndpointId, SessionId))
292   Вызывает RenameSessionInternal(SessionId, NewName, *SessionInfo)
```

<a id="sym-140127"></a>

## UE::MultiUserServer::FConcertServerSessionBrowserController::RenameArchivedSessionInternal

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Browser/ConcertServerSessionBrowserController.cpp, строка 296 · function

```
void UE::MultiUserServer::FConcertServerSessionBrowserController::RenameArchivedSessionInternal(const FGuid & ServerAdminEndpointId,const FGuid & SessionId,const FString & NewName)
```

AST · строки 296–302

```
298 Если (const TOptional<FConcertSessionInfo> SessionInfo = GetArchivedSessionInfo(ServerAdminEndpointId, SessionId))
300   Вызывает RenameSessionInternal(SessionId, NewName, *SessionInfo)
```

<a id="sym-140128"></a>

## UE::MultiUserServer::FConcertServerSessionBrowserController::RenameSessionInternal

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Browser/ConcertServerSessionBrowserController.cpp, строка 304 · function

```
void UE::MultiUserServer::FConcertServerSessionBrowserController::RenameSessionInternal(const FGuid & SessionId,const FString & NewName,const FConcertSessionInfo & SessionInfo)
```

AST · строки 304–321

```
306 Объявляет — FAsyncTaskNotification Notification( MakeAsyncNotification(FText::Format(LOCTEXT("RenameSessionFmt.InProgress", "Renaming Session {0} "), FText::FromString(SessionInfo.SessionName))) );
310 Объявляет — FText FailureReason = FText::GetEmpty();
311 Объявляет — const bool bSuccess = ServerInstance->GetConcertServer()->RenameSession(SessionId, NewName, FailureReason);
313 Вызывает CloseAsyncNotification( Notification, bSuccess, bSuccess ? FText::Format(LOCTEXT("RenameSessionFmt.Success", "Rename Session '{0}' as '{1}'"), FText::FromString(SessionInfo.SessionName), FText::FromString(NewName)) : FText::Format(LOCTEXT("RenameSessionFmt.Failure", "Failed to rename Session '{0}' as '{1}'"), FText::FromString(SessionInfo.SessionName), FText::FromString(NewName)), FailureReason )
```

<a id="sym-140129"></a>

## UE::MultiUserServer::FConcertServerSessionBrowserController::DeleteSession

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Browser/ConcertServerSessionBrowserController.cpp, строка 323 · function

```
bool UE::MultiUserServer::FConcertServerSessionBrowserController::DeleteSession(const FGuid & ServerAdminEndpointId,const FGuid & SessionId,FText & FailureReason)
```

AST · строки 323–332

```
325 Объявляет — const TOptional<FConcertSessionInfo> ArchivedInfo = GetArchivedSessionInfo(ServerAdminEndpointId, SessionId);
326 Объявляет — const TOptional<FConcertSessionInfo> LiveInfo = GetActiveSessionInfo(ServerAdminEndpointId, SessionId);
327 Если (const TOptional<FString> SessionName = GetSessionName(ServerAdminEndpointId, SessionId))
329   Возвращает ServerInstance->GetConcertServer()->DestroySession(SessionId, FailureReason)
331 Возвращает false
```

<a id="sym-140130"></a>

## UE::MultiUserServer::FConcertServerSessionBrowserController::GetSessionName

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Browser/ConcertServerSessionBrowserController.cpp, строка 334 · function

```
TOptional<FString> UE::MultiUserServer::FConcertServerSessionBrowserController::GetSessionName(const FGuid & ServerAdminEndpointId,const FGuid & SessionId) const
```

AST · строки 334–340

```
336 Объявляет — const TOptional<FConcertSessionInfo> ArchivedInfo = GetArchivedSessionInfo(ServerAdminEndpointId, SessionId);
337 Объявляет — const TOptional<FConcertSessionInfo> LiveInfo = GetActiveSessionInfo(ServerAdminEndpointId, SessionId);
338 Объявляет — const TOptional<FString> SessionName = ArchivedInfo ? ArchivedInfo->SessionName : LiveInfo ? LiveInfo->SessionName : TOptional<FString>{};
339 Возвращает SessionName
```

<a id="sym-140131"></a>

## UE::MultiUserServer::FConcertServerSessionBrowserController::MakeAsyncNotification

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Browser/ConcertServerSessionBrowserController.cpp, строка 342 · function

```
FAsyncTaskNotificationConfig UE::MultiUserServer::FConcertServerSessionBrowserController::MakeAsyncNotification(const FText & Title,const FText & Details)
```

AST · строки 342–349

```
344 Объявляет — FAsyncTaskNotificationConfig NotificationConfig;
345 Записывает в NotificationConfig.bIsHeadless значение false
346 Записывает в NotificationConfig.bKeepOpenOnFailure значение true
347 Записывает в NotificationConfig.TitleText значение Title
348 Возвращает NotificationConfig
```

<a id="sym-140132"></a>

## UE::MultiUserServer::FConcertServerSessionBrowserController::CloseAsyncNotification

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Browser/ConcertServerSessionBrowserController.cpp, строка 351 · function

```
void UE::MultiUserServer::FConcertServerSessionBrowserController::CloseAsyncNotification(FAsyncTaskNotification & Notification,bool bSuccess,const FText & Title,const FText & Details)
```

AST · строки 351–359

```
353 Вызывает Notification.SetComplete(Title, Details, bSuccess)
355 Если (bSuccess)
357   Вызывает ConcertBrowser->RequestRefreshListNextTick()
```

<a id="sym-140133"></a>

## UE::MultiUserServer::FConcertServerSessionBrowserController::GetNumConnectedClients

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Browser/ConcertServerSessionBrowserController.h, строка 33 · prototype

```
int32 UE::MultiUserServer::FConcertServerSessionBrowserController::GetNumConnectedClients(const FGuid & SessionId) const
```

[Разбор связанной реализации](symbols-0141.md#sym-140110)

<a id="sym-140134"></a>

## UE::MultiUserServer::FConcertServerSessionBrowserController::~FConcertServerSessionBrowserController

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Browser/ConcertServerSessionBrowserController.h, строка 35 · prototype

```
UE::MultiUserServer::FConcertServerSessionBrowserController::~FConcertServerSessionBrowserController()
```

[Разбор связанной реализации](symbols-0141.md#sym-140111)

<a id="sym-140135"></a>

## UE::MultiUserServer::FConcertServerSessionBrowserController::Init

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Browser/ConcertServerSessionBrowserController.h, строка 38 · prototype

```
void UE::MultiUserServer::FConcertServerSessionBrowserController::Init(const FConcertComponentInitParams & Params)
```

[Разбор связанной реализации](symbols-0141.md#sym-140112)

Комментарий исходника

```
~ Begin IConcertComponent Interface
```

<a id="sym-140136"></a>

## UE::MultiUserServer::FConcertServerSessionBrowserController::OpenTab

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Browser/ConcertServerSessionBrowserController.h, строка 41 · prototype

```
void UE::MultiUserServer::FConcertServerSessionBrowserController::OpenTab()
```

[Разбор связанной реализации](symbols-0141.md#sym-140113)

<a id="sym-140137"></a>

## UE::MultiUserServer::FConcertServerSessionBrowserController::GetServers

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Browser/ConcertServerSessionBrowserController.h, строка 44 · prototype

```
TArray<FConcertServerInfo> UE::MultiUserServer::FConcertServerSessionBrowserController::GetServers() const
```

[Разбор связанной реализации](symbols-0141.md#sym-140114)

Комментарий исходника

```
~ Begin IConcertSessionBrowserController Interface
```

<a id="sym-140138"></a>

## UE::MultiUserServer::FConcertServerSessionBrowserController::GetActiveSessions

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Browser/ConcertServerSessionBrowserController.h, строка 45 · prototype

```
TArray<FActiveSessionInfo> UE::MultiUserServer::FConcertServerSessionBrowserController::GetActiveSessions() const
```

Реализация для этой записи пока не установлена.

<a id="sym-140139"></a>

## UE::MultiUserServer::FConcertServerSessionBrowserController::GetArchivedSessions

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Browser/ConcertServerSessionBrowserController.h, строка 46 · prototype

```
TArray<FArchivedSessionInfo> UE::MultiUserServer::FConcertServerSessionBrowserController::GetArchivedSessions() const
```

Реализация для этой записи пока не установлена.

<a id="sym-140140"></a>

## UE::MultiUserServer::FConcertServerSessionBrowserController::GetActiveSessionInfo

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Browser/ConcertServerSessionBrowserController.h, строка 47 · prototype

```
TOptional<FConcertSessionInfo> UE::MultiUserServer::FConcertServerSessionBrowserController::GetActiveSessionInfo(const FGuid & AdminEndpoint,const FGuid & SessionId) const
```

[Разбор связанной реализации](symbols-0141.md#sym-140117)

<a id="sym-140141"></a>

## UE::MultiUserServer::FConcertServerSessionBrowserController::GetArchivedSessionInfo

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Browser/ConcertServerSessionBrowserController.h, строка 48 · prototype

```
TOptional<FConcertSessionInfo> UE::MultiUserServer::FConcertServerSessionBrowserController::GetArchivedSessionInfo(const FGuid & AdminEndpoint,const FGuid & SessionId) const
```

[Разбор связанной реализации](symbols-0141.md#sym-140118)

<a id="sym-140142"></a>

## UE::MultiUserServer::FConcertServerSessionBrowserController::CreateSession

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Browser/ConcertServerSessionBrowserController.h, строка 50 · prototype

```
void UE::MultiUserServer::FConcertServerSessionBrowserController::CreateSession(const FGuid & ServerAdminEndpointId,const FString & SessionName,const FString & ProjectName)
```

[Разбор связанной реализации](symbols-0141.md#sym-140119)

<a id="sym-140143"></a>

## UE::MultiUserServer::FConcertServerSessionBrowserController::ArchiveSession

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Browser/ConcertServerSessionBrowserController.h, строка 51 · prototype

```
void UE::MultiUserServer::FConcertServerSessionBrowserController::ArchiveSession(const FGuid & ServerAdminEndpointId,const FGuid & SessionId,const FString & ArchiveName,const FConcertSessionFilter & SessionFilter)
```

[Разбор связанной реализации](symbols-0141.md#sym-140120)

<a id="sym-140144"></a>

## UE::MultiUserServer::FConcertServerSessionBrowserController::RestoreSession

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Browser/ConcertServerSessionBrowserController.h, строка 52 · prototype

```
void UE::MultiUserServer::FConcertServerSessionBrowserController::RestoreSession(const FGuid & ServerAdminEndpointId,const FGuid & SessionId,const FString & RestoredName,const FConcertSessionFilter & SessionFilter)
```

[Разбор связанной реализации](symbols-0141.md#sym-140121)

<a id="sym-140145"></a>

## UE::MultiUserServer::FConcertServerSessionBrowserController::RenameActiveSession

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Browser/ConcertServerSessionBrowserController.h, строка 53 · function

```
void UE::MultiUserServer::FConcertServerSessionBrowserController::RenameActiveSession(const FGuid & ServerAdminEndpointId,const FGuid & SessionId,const FString & NewName)
```

Передаёт управление RenameActiveSessionInternal с аргументами ServerAdminEndpointId, SessionId, NewName. Сам вызов записан как отдельная инструкция.

AST · строки 53–53

```
53 Вызывает RenameActiveSessionInternal(ServerAdminEndpointId, SessionId, NewName)
```

<a id="sym-140146"></a>

## UE::MultiUserServer::FConcertServerSessionBrowserController::RenameArchivedSession

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Browser/ConcertServerSessionBrowserController.h, строка 54 · function

```
void UE::MultiUserServer::FConcertServerSessionBrowserController::RenameArchivedSession(const FGuid & ServerAdminEndpointId,const FGuid & SessionId,const FString & NewName)
```

Передаёт управление RenameArchivedSessionInternal с аргументами ServerAdminEndpointId, SessionId, NewName. Сам вызов записан как отдельная инструкция.

AST · строки 54–54

```
54 Вызывает RenameArchivedSessionInternal(ServerAdminEndpointId, SessionId, NewName)
```

<a id="sym-140147"></a>

## UE::MultiUserServer::FConcertServerSessionBrowserController::DeleteSessions

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Browser/ConcertServerSessionBrowserController.h, строка 55 · prototype

```
void UE::MultiUserServer::FConcertServerSessionBrowserController::DeleteSessions(const FGuid & ServerAdminEndpointId,const TArray<FGuid> & SessionIds)
```

[Разбор связанной реализации](symbols-0141.md#sym-140122)

<a id="sym-140148"></a>

## UE::MultiUserServer::FConcertServerSessionBrowserController::CanRenameActiveSession

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Browser/ConcertServerSessionBrowserController.h, строка 58 · function

```
bool UE::MultiUserServer::FConcertServerSessionBrowserController::CanRenameActiveSession(const FGuid & ServerAdminEndpointId,const FGuid & SessionId) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 58–58

```
58 Возвращает true
```

<a id="sym-140149"></a>

## UE::MultiUserServer::FConcertServerSessionBrowserController::CanRenameArchivedSession

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Browser/ConcertServerSessionBrowserController.h, строка 59 · function

```
bool UE::MultiUserServer::FConcertServerSessionBrowserController::CanRenameArchivedSession(const FGuid & ServerAdminEndpointId,const FGuid & SessionId) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 59–59

```
59 Возвращает true
```

<a id="sym-140150"></a>

## UE::MultiUserServer::FConcertServerSessionBrowserController::CanDeleteActiveSession

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Browser/ConcertServerSessionBrowserController.h, строка 60 · function

```
bool UE::MultiUserServer::FConcertServerSessionBrowserController::CanDeleteActiveSession(const FGuid & ServerAdminEndpointId,const FGuid & SessionId) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 60–60

```
60 Возвращает true
```

<a id="sym-140151"></a>

## UE::MultiUserServer::FConcertServerSessionBrowserController::CanDeleteArchivedSession

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Browser/ConcertServerSessionBrowserController.h, строка 61 · function

```
bool UE::MultiUserServer::FConcertServerSessionBrowserController::CanDeleteArchivedSession(const FGuid & ServerAdminEndpointId,const FGuid & SessionId) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 61–61

```
61 Возвращает true
```

<a id="sym-140152"></a>

## UE::MultiUserServer::FConcertServerSessionBrowserController::CanEverCreateSessions

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Browser/ConcertServerSessionBrowserController.h, строка 62 · function

```
bool UE::MultiUserServer::FConcertServerSessionBrowserController::CanEverCreateSessions() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 62–62

```
62 Возвращает false
```

<a id="sym-140153"></a>

## UE::MultiUserServer::FConcertServerSessionBrowserController::SpawnSessionBrowserTab

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Browser/ConcertServerSessionBrowserController.h, строка 74 · prototype

```
TSharedRef<SDockTab> UE::MultiUserServer::FConcertServerSessionBrowserController::SpawnSessionBrowserTab(const FSpawnTabArgs & Args,TSharedPtr<SWindow> RootWindow)
```

[Разбор связанной реализации](symbols-0141.md#sym-140123)

<a id="sym-140154"></a>

## UE::MultiUserServer::FConcertServerSessionBrowserController::OnLiveSessionCreated

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Browser/ConcertServerSessionBrowserController.h, строка 77 · function

```
void UE::MultiUserServer::FConcertServerSessionBrowserController::OnLiveSessionCreated(bool,const IConcertServer &,TSharedRef<IConcertServerSession>)
```

Передаёт управление RefreshSessionList без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 77–77

```
77 Вызывает RefreshSessionList()
```

<a id="sym-140155"></a>

## UE::MultiUserServer::FConcertServerSessionBrowserController::OnLiveSessionDestroyed

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Browser/ConcertServerSessionBrowserController.h, строка 78 · function

```
void UE::MultiUserServer::FConcertServerSessionBrowserController::OnLiveSessionDestroyed(const IConcertServer &,TSharedRef<IConcertServerSession>)
```

Передаёт управление RefreshSessionList без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 78–78

```
78 Вызывает RefreshSessionList()
```

<a id="sym-140156"></a>

## UE::MultiUserServer::FConcertServerSessionBrowserController::OnArchivedSessionCreated

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Browser/ConcertServerSessionBrowserController.h, строка 79 · function

```
void UE::MultiUserServer::FConcertServerSessionBrowserController::OnArchivedSessionCreated(bool,const IConcertServer &,const FString &,const FConcertSessionInfo &)
```

Передаёт управление RefreshSessionList без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 79–79

```
79 Вызывает RefreshSessionList()
```

<a id="sym-140157"></a>

## UE::MultiUserServer::FConcertServerSessionBrowserController::OnArchivedSessionDestroyed

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Browser/ConcertServerSessionBrowserController.h, строка 80 · function

```
void UE::MultiUserServer::FConcertServerSessionBrowserController::OnArchivedSessionDestroyed(const IConcertServer &,const FGuid &)
```

Передаёт управление RefreshSessionList без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 80–80

```
80 Вызывает RefreshSessionList()
```

<a id="sym-140158"></a>

## UE::MultiUserServer::FConcertServerSessionBrowserController::RefreshSessionList

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Browser/ConcertServerSessionBrowserController.h, строка 82 · prototype

```
void UE::MultiUserServer::FConcertServerSessionBrowserController::RefreshSessionList()
```

[Разбор связанной реализации](symbols-0141.md#sym-140124)

<a id="sym-140159"></a>

## UE::MultiUserServer::FConcertServerSessionBrowserController::OpenSession

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Browser/ConcertServerSessionBrowserController.h, строка 85 · prototype

```
void UE::MultiUserServer::FConcertServerSessionBrowserController::OpenSession(const TSharedPtr<FConcertSessionTreeItem> & SessionItem)
```

[Разбор связанной реализации](symbols-0141.md#sym-140125)

Комментарий исходника

```
Session actions
```

<a id="sym-140160"></a>

## UE::MultiUserServer::FConcertServerSessionBrowserController::RenameActiveSessionInternal

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Browser/ConcertServerSessionBrowserController.h, строка 86 · prototype

```
void UE::MultiUserServer::FConcertServerSessionBrowserController::RenameActiveSessionInternal(const FGuid & ServerAdminEndpointId,const FGuid & SessionId,const FString & NewName)
```

[Разбор связанной реализации](symbols-0141.md#sym-140126)

<a id="sym-140161"></a>

## UE::MultiUserServer::FConcertServerSessionBrowserController::RenameArchivedSessionInternal

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Browser/ConcertServerSessionBrowserController.h, строка 87 · prototype

```
void UE::MultiUserServer::FConcertServerSessionBrowserController::RenameArchivedSessionInternal(const FGuid & ServerAdminEndpointId,const FGuid & SessionId,const FString & NewName)
```

[Разбор связанной реализации](symbols-0141.md#sym-140127)

<a id="sym-140162"></a>

## UE::MultiUserServer::FConcertServerSessionBrowserController::RenameSessionInternal

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Browser/ConcertServerSessionBrowserController.h, строка 88 · prototype

```
void UE::MultiUserServer::FConcertServerSessionBrowserController::RenameSessionInternal(const FGuid & SessionId,const FString & NewName,const FConcertSessionInfo & SessionInfo)
```

[Разбор связанной реализации](symbols-0141.md#sym-140128)

<a id="sym-140163"></a>

## UE::MultiUserServer::FConcertServerSessionBrowserController::DeleteSession

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Browser/ConcertServerSessionBrowserController.h, строка 89 · prototype

```
bool UE::MultiUserServer::FConcertServerSessionBrowserController::DeleteSession(const FGuid & ServerAdminEndpointId,const FGuid & SessionId,FText & FailureReason)
```

[Разбор связанной реализации](symbols-0141.md#sym-140129)

<a id="sym-140164"></a>

## UE::MultiUserServer::FConcertServerSessionBrowserController::GetSessionName

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Browser/ConcertServerSessionBrowserController.h, строка 91 · prototype

```
TOptional<FString> UE::MultiUserServer::FConcertServerSessionBrowserController::GetSessionName(const FGuid & ServerAdminEndpointId,const FGuid & SessionId) const
```

[Разбор связанной реализации](symbols-0141.md#sym-140130)

<a id="sym-140165"></a>

## UE::MultiUserServer::FConcertServerSessionBrowserController::MakeAsyncNotification

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Browser/ConcertServerSessionBrowserController.h, строка 93 · prototype

```
FAsyncTaskNotificationConfig UE::MultiUserServer::FConcertServerSessionBrowserController::MakeAsyncNotification(const FText & Title,const FText & Details=FText::GetEmpty ())
```

[Разбор связанной реализации](symbols-0141.md#sym-140131)

<a id="sym-140166"></a>

## UE::MultiUserServer::FConcertServerSessionBrowserController::CloseAsyncNotification

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Browser/ConcertServerSessionBrowserController.h, строка 94 · prototype

```
void UE::MultiUserServer::FConcertServerSessionBrowserController::CloseAsyncNotification(FAsyncTaskNotification & Notification,bool bSuccess,const FText & Title,const FText & Details=FText::GetEmpty ())
```

[Разбор связанной реализации](symbols-0141.md#sym-140132)

<a id="sym-140167"></a>

## UE::MultiUserServer::SConcertServerSessionBrowser::Construct

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Browser/SConcertServerSessionBrowser.cpp, строка 23 · function

```
void UE::MultiUserServer::SConcertServerSessionBrowser::Construct(const FArguments & InArgs,TSharedRef<FConcertServerSessionBrowserController> InController)
```

AST · строки 23–37

```
25 Записывает в Controller значение InController
26 Вызывает SConcertTabViewWithManagerBase::Construct( SConcertTabViewWithManagerBase::FArguments() .ConstructUnderWindow(InArgs._ConstructUnderWindow) .ConstructUnderMajorTab(InArgs._ConstructUnderMajorTab) .CreateTabs(FCreateTabs::CreateLambda([this, &InArgs](const TSharedRef<FTabManager>& InTabManager, const TSharedRef<FTabManager::FLayout>& InLayout) { CreateTabs(InTabManager, InLayout, InArgs); })) .LayoutName("ConcertSessionBrowserTabView_v0.1"), ConcertServerTabs::GetSessionBrowserTabId() )
```

<a id="sym-140168"></a>

## UE::MultiUserServer::SConcertServerSessionBrowser::Construct::__anon4adcfb7a0102

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Browser/SConcertServerSessionBrowser.cpp, строка 31 · function

```
UE::MultiUserServer::SConcertServerSessionBrowser::Construct::__anon4adcfb7a0102(const TSharedRef<FTabManager>& InTabManager, const TSharedRef<FTabManager::FLayout>& InLayout)
```

Лямбда AST · строки 31–33

```
30 Захват лямбды — [this, &InArgs]
32 Вызывает CreateTabs(InTabManager, InLayout, InArgs)
```

<a id="sym-140169"></a>

## UE::MultiUserServer::SConcertServerSessionBrowser::CreateTabs

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Browser/SConcertServerSessionBrowser.cpp, строка 39 · function

```
void UE::MultiUserServer::SConcertServerSessionBrowser::CreateTabs(const TSharedRef<FTabManager> & InTabManager,const TSharedRef<FTabManager::FLayout> & InLayout,const FArguments & InArgs)
```

AST · строки 39–57

```
41 Объявляет — const TSharedRef<FWorkspaceItem> WorkspaceItem = InTabManager->AddLocalWorkspaceMenuCategory(LOCTEXT("SessionBrowser", "Session Browser"));
43 Вызывает InTabManager->RegisterTabSpawner(SessionBrowserTabId, FOnSpawnTab::CreateSP(this, &SConcertServerSessionBrowser::SpawnSessionBrowserTab, InArgs._DoubleClickLiveSession, InArgs._DoubleClickArchivedSession)) .SetDisplayName(LOCTEXT("SessionBrowserTabLabel", "Sessions")) .SetGroup(WorkspaceItem) .SetIcon(FSlateIcon(FConcertServerStyle::GetStyleSetName(), TEXT("Concert.Icon.MultiUser")))
48 Вызывает InLayout->AddArea ( FTabManager::NewPrimaryArea()->Split ( FTabManager::NewStack() ->AddTab(SessionBrowserTabId, ETabState::OpenedTab) ->SetHideTabWell(true) ) )
```

<a id="sym-140170"></a>

## UE::MultiUserServer::SConcertServerSessionBrowser::SpawnSessionBrowserTab

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Browser/SConcertServerSessionBrowser.cpp, строка 59 · function

```
TSharedRef<SDockTab> UE::MultiUserServer::SConcertServerSessionBrowser::SpawnSessionBrowserTab(const FSpawnTabArgs & InTabArgs,FSessionDelegate DoubleClickLiveSession,FSessionDelegate DoubleClickArchivedSession)
```

AST · строки 59–67

```
61 Возвращает SNew(SDockTab) .Label(LOCTEXT("SessionBrowserTabLabel", "Sessions")) .TabRole(PanelTab) [ MakeSessionTableView(MoveTemp(DoubleClickLiveSession), MoveTemp(DoubleClickArchivedSession)) ]
```

<a id="sym-140171"></a>

## UE::MultiUserServer::SConcertServerSessionBrowser::MakeSessionTableView

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Browser/SConcertServerSessionBrowser.cpp, строка 69 · function

```
TSharedRef<SWidget> UE::MultiUserServer::SConcertServerSessionBrowser::MakeSessionTableView(FSessionDelegate DoubleClickLiveSession,FSessionDelegate DoubleClickArchivedSession)
```

AST · строки 69–83

```
71 Записывает в SearchText значение MakeShared<FText>()
72 Возвращает SAssignNew(SessionBrowser, SConcertSessionBrowser, Controller.Pin().ToSharedRef(), SearchText) .OnLiveSessionDoubleClicked(MoveTemp(DoubleClickLiveSession)) .OnArchivedSessionDoubleClicked(MoveTemp(DoubleClickArchivedSession)) .PostRequestedDeleteSession(this, &SConcertServerSessionBrowser::RequestDeleteSession) // Pretend a modal dialog said no - RequestDeleteSession will show non-modal dialog .AskUserToDeleteSessions_Lambda([](auto) { return false; }) .ColumnVisibilitySnapshot(UMultiUserServerColumnVisibilitySettings::GetSettings()->GetSessionBrowserColumnVisibility()) .SaveColumnVisibilitySnapshot_Lambda([](const FColumnVisibilitySnapshot& Snapshot) { UMultiUserServerColumnVisibilitySettings::GetSettings()->SetSessionBrowserColumnVisibility(Snapshot); })
```

<a id="sym-140172"></a>

## UE::MultiUserServer::SConcertServerSessionBrowser::MakeSessionTableView::__anon4adcfb7a0202

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Browser/SConcertServerSessionBrowser.cpp, строка 77 · function

```
UE::MultiUserServer::SConcertServerSessionBrowser::MakeSessionTableView::__anon4adcfb7a0202(auto)
```

Лямбда AST · строки 77–77

```
77 Захват лямбды — []
77 Возвращает false
```

<a id="sym-140173"></a>

## UE::MultiUserServer::SConcertServerSessionBrowser::MakeSessionTableView::__anon4adcfb7a0302

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Browser/SConcertServerSessionBrowser.cpp, строка 80 · function

```
UE::MultiUserServer::SConcertServerSessionBrowser::MakeSessionTableView::__anon4adcfb7a0302(const FColumnVisibilitySnapshot& Snapshot)
```

Лямбда AST · строки 80–82

```
79 Захват лямбды — []
81 Вызывает UMultiUserServerColumnVisibilitySettings::GetSettings()->SetSessionBrowserColumnVisibility(Snapshot)
```

<a id="sym-140174"></a>

## UE::MultiUserServer::SConcertServerSessionBrowser::RequestDeleteSession

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Browser/SConcertServerSessionBrowser.cpp, строка 85 · function

```
void UE::MultiUserServer::SConcertServerSessionBrowser::RequestDeleteSession(const TArray<TSharedPtr<FConcertSessionTreeItem>> & SessionItems)
```

AST · строки 85–121

```
87 Если (SessionItems.Num() == 0)
89   Завершает вызов без значения
92 Объявляет — const FText Message = [this, &SessionItems]() { if (SessionItems.Num() > 1) { return FText::Format( LOCTEXT("DeletedMultipleDescription", "Deleting a session will force all connected clients to disconnect and all associated data to be removed.\n\nDelete {0} sessions?"), SessionItems.Num() ); } switch (SessionItems[0]->Type) { case FConcertSessionTreeItem::EType::ActiveSession: return FText::Format( LOCTEXT("DeletedActiveDescription", "There {0}|plural(one=is,other=are) {0} connected {0}|plural(one=client,other=clients) in the current session.\nDeleting a session will force all connected clients to disconnect.\n\nDelete {1}?"), Controller.Pin()->GetNumConnectedClients(SessionItems[0]->SessionId), FText::FromString(SessionItems[0]->SessionName) ); case FConcertSessionTreeItem::EType::ArchivedSession: return FText::Format( LOCTEXT("DeleteArchivedDescription", "Deleting a session will cause all associated data to be removed.\n\nDelete {0}?"), FText::FromString(SessionItems[0]->SessionName) ); default: checkNoEntry(); return FText::GetEmpty(); } }();
120 Вызывает DeleteSessionsWithFakeModalQuestion(Message, SessionItems)
```

<a id="sym-140175"></a>

## UE::MultiUserServer::SConcertServerSessionBrowser::RequestDeleteSession::__anon4adcfb7a0402

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Browser/SConcertServerSessionBrowser.cpp, строка 93 · function

```
UE::MultiUserServer::SConcertServerSessionBrowser::RequestDeleteSession::__anon4adcfb7a0402()
```

Лямбда AST · строки 93–119

```
92 Захват лямбды — [this, &SessionItems]
94 Если (SessionItems.Num() > 1)
96   Возвращает FText::Format( LOCTEXT("DeletedMultipleDescription", "Deleting a session will force all connected clients to disconnect and all associated data to be removed.\n\nDelete {0} sessions?"), SessionItems.Num() )
102 Выбор ветви — switch (SessionItems[0]->Type)
104   Ветка FConcertSessionTreeItem::EType::ActiveSession
105     Возвращает FText::Format( LOCTEXT("DeletedActiveDescription", "There {0}|plural(one=is,other=are) {0} connected {0}|plural(one=client,other=clients) in the current session.\nDeleting a session will force all connected clients to disconnect.\n\nDelete {1}?"), Controller.Pin()->GetNumConnectedClients(SessionItems[0]->SessionId), FText::FromString(SessionItems[0]->SessionName) )
110   Ветка FConcertSessionTreeItem::EType::ArchivedSession
111     Возвращает FText::Format( LOCTEXT("DeleteArchivedDescription", "Deleting a session will cause all associated data to be removed.\n\nDelete {0}?"), FText::FromString(SessionItems[0]->SessionName) )
115   Ветка default
116     Вызывает checkNoEntry()
117     Возвращает FText::GetEmpty()
```

<a id="sym-140176"></a>

## UE::MultiUserServer::SConcertServerSessionBrowser::DeleteSessionsWithFakeModalQuestion

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Browser/SConcertServerSessionBrowser.cpp, строка 123 · function

```
void UE::MultiUserServer::SConcertServerSessionBrowser::DeleteSessionsWithFakeModalQuestion(const FText & Message,const TArray<TSharedPtr<FConcertSessionTreeItem>> & SessionItems)
```

AST · строки 123–148

```
125 Объявляет — auto DeleteArchived = [WeakController = TWeakPtr<FConcertServerSessionBrowserController>(Controller), SessionItems]() { if (const TSharedPtr<FConcertServerSessionBrowserController> PinnedController = WeakController.Pin()) { ConcertBrowserUtils::RequestItemDeletion(*PinnedController.Get(), SessionItems); } };
132 Объявляет — const TSharedRef<SMessageDialog> Dialog = SNew(SMessageDialog) .Title(LOCTEXT("DisconnectUsersTitle", "Delete session?")) .Icon(FAppStyle::Get().GetBrush("Icons.WarningWithColor.Large")) .Message(Message) .UseScrollBox(false) .Buttons({ SMessageDialog::FButton(LOCTEXT("DeleteArchivedButton", "Delete")) .SetOnClicked(FSimpleDelegate::CreateLambda(DeleteArchived)), SMessageDialog::FButton(LOCTEXT("CancelButton", "Cancel")) .SetPrimary(true) .SetFocus() });
145 Вызывает UE::MultiUserServer::FConcertServerUIModule::Get() .GetModalWindowManager() ->ShowFakeModalWindow(Dialog)
```

<a id="sym-140177"></a>

## UE::MultiUserServer::SConcertServerSessionBrowser::DeleteSessionsWithFakeModalQuestion::__anon4adcfb7a0502

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Browser/SConcertServerSessionBrowser.cpp, строка 126 · function

```
UE::MultiUserServer::SConcertServerSessionBrowser::DeleteSessionsWithFakeModalQuestion::__anon4adcfb7a0502()
```

Лямбда AST · строки 126–131

```
125 Захват лямбды — [WeakController = TWeakPtr<FConcertServerSessionBrowserController>(Controller), SessionItems]
127 Если (const TSharedPtr<FConcertServerSessionBrowserController> PinnedController = WeakController.Pin())
129   Вызывает ConcertBrowserUtils::RequestItemDeletion(*PinnedController.Get(), SessionItems)
```

<a id="sym-140178"></a>

## UE::MultiUserServer::SConcertServerSessionBrowser::SLATE_BEGIN_ARGS

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Browser/SConcertServerSessionBrowser.h, строка 21 · function

```
UE::MultiUserServer::SConcertServerSessionBrowser::SLATE_BEGIN_ARGS(SConcertServerSessionBrowser)
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-140179"></a>

## UE::MultiUserServer::SConcertServerSessionBrowser::SLATE_ARGUMENT

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Browser/SConcertServerSessionBrowser.h, строка 22 · prototype

```
UE::MultiUserServer::SConcertServerSessionBrowser::SLATE_ARGUMENT(TSharedPtr<SDockTab>,ConstructUnderMajorTab)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-140180"></a>

## UE::MultiUserServer::SConcertServerSessionBrowser::RequestRefreshListNextTick

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Browser/SConcertServerSessionBrowser.h, строка 30 · function

```
void UE::MultiUserServer::SConcertServerSessionBrowser::RequestRefreshListNextTick()
```

Выполняет присваивание bRequestedRefresh из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 30–30

```
30 Записывает в bRequestedRefresh значение true
```

<a id="sym-140181"></a>

## UE::MultiUserServer::SConcertServerSessionBrowser::Tick

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Browser/SConcertServerSessionBrowser.h, строка 31 · function

```
void UE::MultiUserServer::SConcertServerSessionBrowser::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 31–40

```
33 Если (bRequestedRefresh)
35   Вызывает SessionBrowser->RefreshSessionList()
36   Записывает в bRequestedRefresh значение false
39 Вызывает SCompoundWidget::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
```

<a id="sym-140182"></a>

## UE::MultiUserServer::SConcertServerSessionBrowser::CreateTabs

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Browser/SConcertServerSessionBrowser.h, строка 52 · prototype

```
void UE::MultiUserServer::SConcertServerSessionBrowser::CreateTabs(const TSharedRef<FTabManager> & InTabManager,const TSharedRef<FTabManager::FLayout> & InLayout,const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0141.md#sym-140169)

<a id="sym-140183"></a>

## UE::MultiUserServer::SConcertServerSessionBrowser::SpawnSessionBrowserTab

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Browser/SConcertServerSessionBrowser.h, строка 54 · prototype

```
TSharedRef<SDockTab> UE::MultiUserServer::SConcertServerSessionBrowser::SpawnSessionBrowserTab(const FSpawnTabArgs & InTabArgs,FSessionDelegate DoubleClickLiveSession,FSessionDelegate DoubleClickArchivedSession)
```

[Разбор связанной реализации](symbols-0141.md#sym-140170)

<a id="sym-140184"></a>

## UE::MultiUserServer::SConcertServerSessionBrowser::MakeSessionTableView

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Browser/SConcertServerSessionBrowser.h, строка 55 · prototype

```
TSharedRef<SWidget> UE::MultiUserServer::SConcertServerSessionBrowser::MakeSessionTableView(FSessionDelegate DoubleClickLiveSession,FSessionDelegate DoubleClickArchivedSession)
```

[Разбор связанной реализации](symbols-0141.md#sym-140171)

<a id="sym-140185"></a>

## UE::MultiUserServer::SConcertServerSessionBrowser::RequestDeleteSession

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Browser/SConcertServerSessionBrowser.h, строка 57 · prototype

```
void UE::MultiUserServer::SConcertServerSessionBrowser::RequestDeleteSession(const TArray<TSharedPtr<FConcertSessionTreeItem>> & SessionItems)
```

[Разбор связанной реализации](symbols-0141.md#sym-140174)

<a id="sym-140186"></a>

## UE::MultiUserServer::SConcertServerSessionBrowser::DeleteSessionsWithFakeModalQuestion

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Browser/SConcertServerSessionBrowser.h, строка 58 · prototype

```
void UE::MultiUserServer::SConcertServerSessionBrowser::DeleteSessionsWithFakeModalQuestion(const FText & Message,const TArray<TSharedPtr<FConcertSessionTreeItem>> & SessionItems)
```

[Разбор связанной реализации](symbols-0141.md#sym-140176)

<a id="sym-140187"></a>

## UE::MultiUserServer::SClientNetworkGraphs::Construct

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Graph/SClientNetworkGraphs.cpp, строка 17 · function

```
void UE::MultiUserServer::SClientNetworkGraphs::Construct(const FArguments & InArgs,TSharedRef<ITransferStatisticsModel> InTransferStatsModel)
```

AST · строки 17–29

```
19 Записывает в TransferStatisticsModel значение MoveTemp(InTransferStatsModel)
21 Операция — ChildSlot [ SNew(SBorder) .BorderImage(FConcertServerStyle::Get().GetBrush("Concert.Clients.ThumbnailCurveBackground")) [ BuildGraphWidgets(InArgs) ] ]
```

<a id="sym-140188"></a>

## UE::MultiUserServer::SClientNetworkGraphs::BuildGraphWidgets

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Graph/SClientNetworkGraphs.cpp, строка 31 · function

```
TSharedRef<SWidget> UE::MultiUserServer::SClientNetworkGraphs::BuildGraphWidgets(const FArguments & InArgs)
```

AST · строки 31–96

```
33 Операция — static_assert(static_cast<int32>(EConcertTransferStatistic::Count) == 2, "Update the styles");
34 Объявляет — auto GetLineColor = [](EConcertTransferStatistic Stats) { switch (Stats) { case EConcertTransferStatistic::SentToClient: return FConcertServerStyle::Get().GetColor("Concert.Clients.NetworkGraph.Sent.LineColor"); case EConcertTransferStatistic::ReceivedFromClient: return FConcertServerStyle::Get().GetColor("Concert.Clients.NetworkGraph.Received.LineColor"); case EConcertTransferStatistic::Count: default: checkNoEntry(); return FLinearColor{}; } };
46 Объявляет — auto GetFillColor = [](EConcertTransferStatistic Stats) { switch (Stats) { case EConcertTransferStatistic::SentToClient: return FConcertServerStyle::Get().GetColor("Concert.Clients.NetworkGraph.Sent.FillColor"); case EConcertTransferStatistic::ReceivedFromClient: return FConcertServerStyle::Get().GetColor("Concert.Clients.NetworkGraph.Received.FillColor"); case EConcertTransferStatistic::Count: default: checkNoEntry(); return FLinearColor{}; } };
59 Объявляет — TSharedRef<SVerticalBox> Root = SNew(SVerticalBox);
61 Объявляет — bool bNeedsSeparator = false;
62 Цикл — for (int32 i = 0; i < static_cast<int32>(EConcertTransferStatistic::Count); ++i)
64   Если (bNeedsSeparator)
66     Операция — Root->AddSlot() .AutoHeight() .Padding(0.f, 1.f, 0.f, 0.f) [ SNew(SSeparator) .Thickness(FConcertServerStyle::Get().GetFloat("Concert.Clients.NetworkGraph.GraphSeparatorLine.Thickness")) .ColorAndOpacity(FConcertServerStyle::Get().GetColor("Concert.Clients.NetworkGraph.GraphSeparatorLine.LineColor")) ]
75   Записывает в bNeedsSeparator значение true
77   Объявляет — const EConcertTransferStatistic Stat = static_cast<EConcertTransferStatistic>(i);
78   Объявляет — TSharedPtr<SNetworkGraph> Graph;
79   Операция — Root->AddSlot() [ SAssignNew(Graph, SNetworkGraph) .RequestViewUpdate_Lambda([this, Stat]() { OnTransferStatisticsUpdated(Stat); }) .CurrentNetworkValue(this, &SClientNetworkGraphs::GetStatTextValue, Stat) .DisplayedTimeRange(InArgs._TimeRange) .CurveColor(GetLineColor(Stat)) .FillColor(GetFillColor(Stat)) ]
91   Вызывает Graphs.Add(Stat, Graph)
92   Вызывает TransferStatisticsModel->OnTransferTimelineUpdated(Stat).AddSP(this, &SClientNetworkGraphs::OnTransferStatisticsUpdated, Stat)
95 Возвращает Root
```

<a id="sym-140189"></a>

## UE::MultiUserServer::SClientNetworkGraphs::BuildGraphWidgets::__anonb51aacdd0102

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Graph/SClientNetworkGraphs.cpp, строка 35 · function

```
UE::MultiUserServer::SClientNetworkGraphs::BuildGraphWidgets::__anonb51aacdd0102(EConcertTransferStatistic Stats)
```

Лямбда AST · строки 35–45

```
34 Захват лямбды — []
36 Выбор ветви — switch (Stats)
38   Ветка EConcertTransferStatistic::SentToClient
38     Возвращает FConcertServerStyle::Get().GetColor("Concert.Clients.NetworkGraph.Sent.LineColor")
39   Ветка EConcertTransferStatistic::ReceivedFromClient
39     Возвращает FConcertServerStyle::Get().GetColor("Concert.Clients.NetworkGraph.Received.LineColor")
40   Ветка EConcertTransferStatistic::Count
41   Ветка default
42     Вызывает checkNoEntry()
43     Возвращает FLinearColor{}
```

<a id="sym-140190"></a>

## UE::MultiUserServer::SClientNetworkGraphs::BuildGraphWidgets::__anonb51aacdd0202

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Graph/SClientNetworkGraphs.cpp, строка 47 · function

```
UE::MultiUserServer::SClientNetworkGraphs::BuildGraphWidgets::__anonb51aacdd0202(EConcertTransferStatistic Stats)
```

Лямбда AST · строки 47–57

```
46 Захват лямбды — []
48 Выбор ветви — switch (Stats)
50   Ветка EConcertTransferStatistic::SentToClient
50     Возвращает FConcertServerStyle::Get().GetColor("Concert.Clients.NetworkGraph.Sent.FillColor")
51   Ветка EConcertTransferStatistic::ReceivedFromClient
51     Возвращает FConcertServerStyle::Get().GetColor("Concert.Clients.NetworkGraph.Received.FillColor")
52   Ветка EConcertTransferStatistic::Count
53   Ветка default
54     Вызывает checkNoEntry()
55     Возвращает FLinearColor{}
```

<a id="sym-140191"></a>

## UE::MultiUserServer::SClientNetworkGraphs::BuildGraphWidgets::__anonb51aacdd0302

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Graph/SClientNetworkGraphs.cpp, строка 83 · function

```
UE::MultiUserServer::SClientNetworkGraphs::BuildGraphWidgets::__anonb51aacdd0302()
```

Лямбда AST · строки 83–85

```
82 Захват лямбды — [this, Stat]
84 Вызывает OnTransferStatisticsUpdated(Stat)
```

<a id="sym-140192"></a>

## UE::MultiUserServer::SClientNetworkGraphs::GetStatTextValue

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Graph/SClientNetworkGraphs.cpp, строка 98 · function

```
FText UE::MultiUserServer::SClientNetworkGraphs::GetStatTextValue(EConcertTransferStatistic Stat) const
```

AST · строки 98–122

```
100 Объявляет — const FString Label = [Stat]() { switch (Stat) { case EConcertTransferStatistic::SentToClient: return TEXT("S"); case EConcertTransferStatistic::ReceivedFromClient: return TEXT("R"); case EConcertTransferStatistic::Count: default: checkNoEntry(); return TEXT("Null"); } }();
113 Объявляет — const TArray<FConcertTransferSamplePoint>& TransferStatistics = TransferStatisticsModel->GetTransferStatTimeline(Stat);
114 Если (TransferStatistics.Num() > 0)
116   Объявляет — const uint64 BytesSent = TransferStatistics[TransferStatistics.Num() - 1].BytesTransferred;
117   Объявляет — const FNumericUnit<uint64> TargetUnit = FUnitConversion::QuantizeUnitsToBestFit(BytesSent, EUnit::Bytes);
118   Возвращает FText::Format(LOCTEXT("DataTextFmt", "{0}: {1} {2}"), FText::FromString(Label), TargetUnit.Value, FText::FromString(FUnitConversion::GetUnitDisplayString(TargetUnit.Units)))
121 Возвращает FText::Format(LOCTEXT("NoDataTextFmt", "{0}: n/a"), FText::FromString(Label))
```

<a id="sym-140193"></a>

## UE::MultiUserServer::SClientNetworkGraphs::GetStatTextValue::__anonb51aacdd0402

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Graph/SClientNetworkGraphs.cpp, строка 101 · function

```
UE::MultiUserServer::SClientNetworkGraphs::GetStatTextValue::__anonb51aacdd0402()
```

Лямбда AST · строки 101–111

```
100 Захват лямбды — [Stat]
102 Выбор ветви — switch (Stat)
104   Ветка EConcertTransferStatistic::SentToClient
104     Возвращает TEXT("S")
105   Ветка EConcertTransferStatistic::ReceivedFromClient
105     Возвращает TEXT("R")
106   Ветка EConcertTransferStatistic::Count
107   Ветка default
108     Вызывает checkNoEntry()
109     Возвращает TEXT("Null")
```

<a id="sym-140194"></a>

## UE::MultiUserServer::SClientNetworkGraphs::OnTransferStatisticsUpdated

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Graph/SClientNetworkGraphs.cpp, строка 124 · function

```
void UE::MultiUserServer::SClientNetworkGraphs::OnTransferStatisticsUpdated(EConcertTransferStatistic Stat)
```

AST · строки 124–131

```
126 Объявляет — const TArray<FConcertTransferSamplePoint>& Timeline = TransferStatisticsModel->GetTransferStatTimeline(Stat);
127 Вызывает Graphs[Stat]->UpdateView(Timeline.Num(), [&Timeline](uint32 Index) { return SNetworkGraph::FGraphData{ Timeline[Index].BytesTransferred, Timeline[Index].LocalTime }; })
```

<a id="sym-140195"></a>

## UE::MultiUserServer::SClientNetworkGraphs::OnTransferStatisticsUpdated::__anonb51aacdd0502

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Graph/SClientNetworkGraphs.cpp, строка 128 · function

```
UE::MultiUserServer::SClientNetworkGraphs::OnTransferStatisticsUpdated::__anonb51aacdd0502(uint32 Index)
```

Лямбда AST · строки 128–130

```
127 Захват лямбды — [&Timeline]
129 Возвращает SNetworkGraph::FGraphData{ Timeline[Index].BytesTransferred, Timeline[Index].LocalTime }
```

<a id="sym-140196"></a>

## UE::MultiUserServer::SClientNetworkGraphs::SLATE_BEGIN_ARGS

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Graph/SClientNetworkGraphs.h, строка 19 · function

```
UE::MultiUserServer::SClientNetworkGraphs::SLATE_BEGIN_ARGS(SClientNetworkGraphs)
```

AST · строки 19–21

```
20 Инициализирует — : _TimeRange(FTimespan::FromSeconds(15))
21 Пустое тело функции.
```

<a id="sym-140197"></a>

## UE::MultiUserServer::SClientNetworkGraphs::SLATE_ARGUMENT

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Graph/SClientNetworkGraphs.h, строка 23 · prototype

```
UE::MultiUserServer::SClientNetworkGraphs::SLATE_ARGUMENT(FTimespan,TimeRange)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
The last x time of traffic to display
```

<a id="sym-140198"></a>

## UE::MultiUserServer::SClientNetworkGraphs::BuildGraphWidgets

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Graph/SClientNetworkGraphs.h, строка 35 · prototype

```
TSharedRef<SWidget> UE::MultiUserServer::SClientNetworkGraphs::BuildGraphWidgets(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0141.md#sym-140188)

<a id="sym-140199"></a>

## UE::MultiUserServer::SClientNetworkGraphs::GetStatTextValue

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Graph/SClientNetworkGraphs.h, строка 36 · prototype

```
FText UE::MultiUserServer::SClientNetworkGraphs::GetStatTextValue(EConcertTransferStatistic Stat) const
```

[Разбор связанной реализации](symbols-0141.md#sym-140192)

<a id="sym-140200"></a>

## UE::MultiUserServer::SClientNetworkGraphs::OnTransferStatisticsUpdated

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Graph/SClientNetworkGraphs.h, строка 38 · prototype

```
void UE::MultiUserServer::SClientNetworkGraphs::OnTransferStatisticsUpdated(EConcertTransferStatistic Stat)
```

[Разбор связанной реализации](symbols-0141.md#sym-140194)

<a id="sym-140201"></a>

## SCurveTimelineView::Construct

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Graph/SCurveTimelineView.cpp, строка 12 · function

```
void SCurveTimelineView::Construct(const SCurveTimelineView::FArguments & InArgs)
```

AST · строки 12–23

```
14 Записывает в ViewRange значение InArgs._ViewRange
15 Записывает в CurveColor значение InArgs._CurveColor
16 Записывает в FillColor значение InArgs._FillColor
17 Записывает в RenderFill значение InArgs._RenderFill
18 Записывает в DesiredSize значение InArgs._DesiredSize
19 Записывает в CurveData значение InArgs._CurveData
22 Записывает в Clipping значение EWidgetClipping::ClipToBounds
```

<a id="sym-140202"></a>

## SCurveTimelineView::OnPaint

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Graph/SCurveTimelineView.cpp, строка 25 · function

```
int32 SCurveTimelineView::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 25–30

```
27 Объявляет — int32 NewLayer = PaintCurve( AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled );
29 Возвращает FMath::Max( NewLayer, SCompoundWidget::OnPaint(Args, AllottedGeometry, MyCullingRect, OutDrawElements, NewLayer, InWidgetStyle, ShouldBeEnabled( bParentEnabled ) ) )
```

<a id="sym-140203"></a>

## SCurveTimelineView::ComputeDesiredSize

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Graph/SCurveTimelineView.cpp, строка 33 · function

```
FVector2D SCurveTimelineView::ComputeDesiredSize(float) const
```

Возвращает результат DesiredSize.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–36

```
35 Возвращает DesiredSize.Get()
```

<a id="sym-140204"></a>

## SCurveTimelineView::PaintCurve

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Graph/SCurveTimelineView.cpp, строка 38 · function

```
int32 SCurveTimelineView::PaintCurve(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 38–188

```
40 Объявляет — static const float LargeFrameTime = 1.125;
43 Объявляет — TRange<double> DebugTimeRange = ViewRange.Get();
44 Объявляет — FLinearColor LineColor = CurveColor.Get();
46 Объявляет — SSimpleTimeSlider::FScrubRangeToScreen RangeToScreen( DebugTimeRange, AllottedGeometry.GetLocalSize() );
47 Объявляет — FVector2D Size = AllottedGeometry.GetLocalSize();
49 Если (TSharedPtr<FTimelineCurveData> Curve = CurveData.Get())
53   Объявляет — float MinValue = 1.0e10;
54   Объявляет — float MaxValue = -1.0e10;
56   Если (bUseFixedRange)
58     Записывает в MinValue значение FixedRangeMin
59     Записывает в MaxValue значение FixedRangeMax
61   Иначе
63     Перебор — for(auto& Point : Curve->Points)
65       Записывает в MinValue значение FMath::Min(MinValue, Point.Value)
66       Записывает в MaxValue значение FMath::Max(MaxValue, Point.Value)
70   Объявляет — float Range = FMath::Max(1.0,MaxValue - MinValue);
72   Объявляет — auto &CurvePoints = Curve->Points;
73   Объявляет — const int NumPoints = CurvePoints.Num();
75   Объявляет — const ESlateDrawEffect LineDrawEffects = ESlateDrawEffect::NoBlending | ESlateDrawEffect::NoPixelSnapping;
77   Если (NumPoints > 0)
79     Если (RenderFill.Get())
82       Объявляет — FSlateResourceHandle ResourceHandle = FSlateApplication::Get().GetRenderer()->GetResourceHandle(*FAppStyle::GetBrush("Sequencer.SectionArea.Background"));
84       Объявляет — const FSlateRenderTransform& Transform = AllottedGeometry.GetAccumulatedRenderTransform();
85       Объявляет — FColor Color = FillColor.Get().ToFColor(true);
88       Объявляет — TArray<FSlateVertex> Vertices;
89       Объявляет — TArray<SlateIndex> Indices;
90       Вызывает Vertices.Reserve((NumPoints-1)*4)
91       Вызывает Indices.Reserve((NumPoints-1)*6)
93       Цикл — for(int i=1; i<NumPoints; i++)
95         Объявляет — const FTimelineCurveData::FCurvePoint& Point1 = CurvePoints[i-1];
96         Объявляет — const FTimelineCurveData::FCurvePoint& Point2 = CurvePoints[i];
98         Если (Point2.Time - Point1.Time < LargeFrameTime)
100           Объявляет — float X1 = RangeToScreen.InputToLocalX(Point1.Time);
101           Объявляет — const float NormalizedValue1 = (Point1.Value - MinValue) / Range;
102           Объявляет — float Y1 = Size.Y - (Size.Y - 2) * NormalizedValue1;
103           Объявляет — float X2 = RangeToScreen.InputToLocalX(Point2.Time);
104           Объявляет — const float NormalizedValue2 = (Point2.Value - MinValue) / Range;
105           Объявляет — float Y2 = Size.Y - (Size.Y - 2) * NormalizedValue2;
107           Вызывает Vertices.Add(FSlateVertex::Make<ESlateVertexRounding::Disabled>(Transform, FVector2f(X1,Size.Y-1) ,FVector2f(0,0), Color))
108           Вызывает Vertices.Add(FSlateVertex::Make<ESlateVertexRounding::Disabled>(Transform, FVector2f(X1,Y1),FVector2f(0,0), Color))
109           Вызывает Vertices.Add(FSlateVertex::Make<ESlateVertexRounding::Disabled>(Transform, FVector2f(X2,Y2),FVector2f(0,0), Color))
110           Вызывает Vertices.Add(FSlateVertex::Make<ESlateVertexRounding::Disabled>(Transform, FVector2f(X2,Size.Y-1),FVector2f(0,0), Color))
112           Объявляет — int32 Index0 = Vertices.Num() - 4;
113           Объявляет — int32 Index1 = Vertices.Num() - 3;
114           Объявляет — int32 Index2 = Vertices.Num() - 2;
115           Объявляет — int32 Index3 = Vertices.Num() - 1;
117           Вызывает Indices.Add(Index0)
118           Вызывает Indices.Add(Index1)
119           Вызывает Indices.Add(Index2)
120           Вызывает Indices.Add(Index0)
121           Вызывает Indices.Add(Index2)
122           Вызывает Indices.Add(Index3)
125         Вызывает FSlateDrawElement::MakeCustomVerts( OutDrawElements, LayerId++, ResourceHandle, Vertices, Indices, nullptr, 0, 0)
140     Объявляет — TArray<FVector2D> Points;
141     Вызывает Points.Reserve(NumPoints)
143     Объявляет — float PrevTime = CurvePoints[0].Time;
144     Цикл — for(int i=0; i<NumPoints; i++)
146       Объявляет — const FTimelineCurveData::FCurvePoint& Point = CurvePoints[i];
147       Если (Point.Time - PrevTime > LargeFrameTime && Points.Num()>1)
150         Вызывает FSlateDrawElement::MakeLines( OutDrawElements, LayerId++, AllottedGeometry.ToPaintGeometry(), Points, LineDrawEffects, LineColor, false )
159         Вызывает Points.SetNum(0,EAllowShrinking::No)
162       Объявляет — float X = RangeToScreen.InputToLocalX(Point.Time);
163       Записывает в PrevTime значение Point.Time
164       Объявляет — const float NormalizedValue = (Point.Value - MinValue) / Range;
165       Объявляет — float Y = Size.Y - (Size.Y - 2) * NormalizedValue;
166       Вызывает Points.Add(FVector2D(X,Y))
169     Вызывает FSlateDrawElement::MakeLines( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(), Points, LineDrawEffects, LineColor, true )
187 Возвращает LayerId
```

<a id="sym-140205"></a>

## SCurveTimelineView::SLATE_BEGIN_ARGS

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Graph/SCurveTimelineView.h, строка 32 · function

```
SCurveTimelineView::SLATE_BEGIN_ARGS(SCurveTimelineView)
```

AST · строки 32–36

```
33 Инициализирует — : _ViewRange(TRange<double>(0,10)) , _DesiredSize(FVector2D(100.f,20.f)) , _RenderFill(false)
36 Пустое тело функции.
```

<a id="sym-140206"></a>

## SCurveTimelineView::SLATE_ATTRIBUTE

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Graph/SCurveTimelineView.h, строка 38 · prototype

```
SCurveTimelineView::SLATE_ATTRIBUTE(TRange<double>,ViewRange)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
View time range
```

<a id="sym-140207"></a>

## SCurveTimelineView::SLATE_ATTRIBUTE

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Graph/SCurveTimelineView.h, строка 41 · prototype

```
SCurveTimelineView::SLATE_ATTRIBUTE(TSharedPtr<FTimelineCurveData>,CurveData)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
Data for curve to render
```

<a id="sym-140208"></a>

## SCurveTimelineView::SLATE_ATTRIBUTE

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Graph/SCurveTimelineView.h, строка 44 · prototype

```
SCurveTimelineView::SLATE_ATTRIBUTE(FVector2D,DesiredSize)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
Desired widget size
```

<a id="sym-140209"></a>

## SCurveTimelineView::SLATE_ATTRIBUTE

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Graph/SCurveTimelineView.h, строка 47 · prototype

```
SCurveTimelineView::SLATE_ATTRIBUTE(FLinearColor,CurveColor)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
Curve Color
```

<a id="sym-140210"></a>

## SCurveTimelineView::SLATE_ATTRIBUTE

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Graph/SCurveTimelineView.h, строка 50 · prototype

```
SCurveTimelineView::SLATE_ATTRIBUTE(FLinearColor,FillColor)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
Fill Color
```

<a id="sym-140211"></a>

## SCurveTimelineView::SLATE_ATTRIBUTE

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Graph/SCurveTimelineView.h, строка 53 · prototype

```
SCurveTimelineView::SLATE_ATTRIBUTE(bool,RenderFill)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
Enable Fill rendering
```

<a id="sym-140212"></a>

## SCurveTimelineView::SLATE_END_ARGS

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Graph/SCurveTimelineView.h, строка 55 · prototype

```
SCurveTimelineView::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-140213"></a>

## SCurveTimelineView::SetFixedRange

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Graph/SCurveTimelineView.h, строка 66 · function

```
void SCurveTimelineView::SetFixedRange(float Min,float Max)
```

AST · строки 66–71

```
68 Записывает в bUseFixedRange значение true
69 Записывает в FixedRangeMin значение Min
70 Записывает в FixedRangeMax значение Max
```

<a id="sym-140214"></a>

## SCurveTimelineView::ComputeDesiredSize

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Graph/SCurveTimelineView.h, строка 75 · prototype

```
FVector2D SCurveTimelineView::ComputeDesiredSize(float) const
```

[Разбор связанной реализации](symbols-0141.md#sym-140203)

Комментарий исходника

```
SWidget interface
```

<a id="sym-140215"></a>

## SCurveTimelineView::OnPaint

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Graph/SCurveTimelineView.h, строка 76 · prototype

```
int32 SCurveTimelineView::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-0141.md#sym-140202)

<a id="sym-140216"></a>

## SCurveTimelineView::PaintCurve

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Graph/SCurveTimelineView.h, строка 78 · prototype

```
int32 SCurveTimelineView::PaintCurve(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-0141.md#sym-140204)

<a id="sym-140217"></a>

## UE::MultiUserServer::SNetworkGraph::Construct

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Graph/SNetworkGraph.cpp, строка 18 · function

```
void UE::MultiUserServer::SNetworkGraph::Construct(const FArguments & InArgs)
```

AST · строки 18–67

```
20 Вызывает check(InArgs._DisplayedTimeRange.IsBound() || InArgs._DisplayedTimeRange.IsSet())
21 Вызывает check(InArgs._RequestViewUpdate.IsBound())
22 Вызывает check(InArgs._TimeSliceSize > 0.f)
24 Записывает в DisplayedTimeRange значение InArgs._DisplayedTimeRange
25 Записывает в RequestViewUpdate значение InArgs._RequestViewUpdate
26 Записывает в MinimumYAxisRange значение InArgs._MinimumYAxisRange
27 Записывает в TimeSliceSize значение InArgs._TimeSliceSize
28 Записывает в TimeBucketAnchor значение FDateTime::Now()
30 Записывает в CurveData значение MakeShared<SCurveTimelineView::FTimelineCurveData>()
32 Операция — ChildSlot [ SNew(SOverlay) +SOverlay::Slot() .Padding(0.f, 5.f, 0.f, 0.f) [ SAssignNew(Graph, SCurveTimelineView) .ViewRange(TRange<double>{ 0.0, DisplayedTimeRange.Get().GetTotalSeconds() }) .CurveData(CurveData) .CurveColor(InArgs._CurveColor) .FillColor(InArgs._FillColor) .RenderFill(true) ] +SOverlay::Slot() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .VAlign(VAlign_Top) .HAlign(HAlign_Right) [ SNew(STextBlock) .Text(InArgs._CurrentNetworkValue) .ColorAndOpacity(FColor::White) ] ] +SOverlay::Slot() [ CreateHorizontalLines() ] ]
66 Вызывает SetTimerForForceRefresh()
```

<a id="sym-140218"></a>

## UE::MultiUserServer::DistributeIntoTimeBuckets

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Graph/SNetworkGraph.cpp, строка 71 · prototype

```
TArray<FCurvePoint> UE::MultiUserServer::DistributeIntoTimeBuckets(TArrayView<FCurvePoint> Curve,float TimeRange,float TimeSliceSize,const FDateTime & Now,const FDateTime & TimeAnchor)
```

[Разбор связанной реализации](symbols-0141.md#sym-140221)

Комментарий исходника

```
Distributes the points into time slices so the graph consists of n segements across the x-axis
```

<a id="sym-140219"></a>

## UE::MultiUserServer::FlattenCurve

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Graph/SNetworkGraph.cpp, строка 73 · prototype

```
TArray<FCurvePoint> UE::MultiUserServer::FlattenCurve(TArrayView<FCurvePoint> Curve)
```

[Разбор связанной реализации](symbols-0141.md#sym-140222)

Комментарий исходника

```
Makes a curve with corners flat so there are no longer an spiky corners on it. Imagine it like a curve of rectangles.
```

<a id="sym-140220"></a>

## UE::MultiUserServer::SNetworkGraph::UpdateView

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Graph/SNetworkGraph.cpp, строка 75 · function

```
void UE::MultiUserServer::SNetworkGraph::UpdateView(uint32 Num,FGetGraphData GetDataFunc)
```

AST · строки 75–102

```
77 Объявляет — const FTimespan TimeRange = DisplayedTimeRange.Get();
78 Объявляет — const double DisplayTimeRangInSeconds = TimeRange.GetTotalSeconds();
79 Объявляет — const FDateTime LocalNow = FDateTime::Now();
80 Записывает в LastViewUpdate значение LocalNow
82 Объявляет — TArray<FCurvePoint> Points;
83 Записывает в MaxDataInDisplayTime значение MinimumYAxisRange
84 Цикл — for (uint32 i = 0; i < Num; ++i)
86   Объявляет — const FGraphData GraphData = GetDataFunc(i);
87   Объявляет — const FTimespan TimeSinceSample = LocalNow - GraphData.LocalTime;
88   Если (TimeSinceSample <= TimeRange)
90     Записывает в MaxDataInDisplayTime значение FMath::Max(MaxDataInDisplayTime, GraphData.Data)
91     Объявляет — const double TimeLocation = DisplayTimeRangInSeconds - TimeSinceSample.GetTotalSeconds();
92     Объявляет — const float Value = GraphData.Data;
94     Объявляет — const SCurveTimelineView::FTimelineCurveData::FCurvePoint Point{ TimeLocation, Value };
95     Вызывает Points.Add(Point)
99 Записывает в Points значение DistributeIntoTimeBuckets(Points, DisplayTimeRangInSeconds, TimeSliceSize, LocalNow, TimeBucketAnchor)
100 Записывает в CurveData->Points значение FlattenCurve(Points)
101 Вызывает Graph->SetFixedRange(0, GetMaxRange())
```

<a id="sym-140221"></a>

## UE::MultiUserServer::DistributeIntoTimeBuckets

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Graph/SNetworkGraph.cpp, строка 104 · function

```
TArray<FCurvePoint> UE::MultiUserServer::DistributeIntoTimeBuckets(TArrayView<FCurvePoint> Curve,float TimeRange,float TimeSliceSize,const FDateTime & Now,const FDateTime & TimeAnchor)
```

AST · строки 104–139

```
109 Объявляет — const int32 ResultNum = TimeRange / TimeSliceSize;
110 Объявляет — TArray<FCurvePoint> Result;
111 Вызывает Result.SetNumUninitialized(ResultNum)
112 Цикл — for (int32 ResultIdx = 0; ResultIdx < ResultNum; ++ResultIdx)
114   Записывает в Result[ResultIdx] значение { static_cast<float>(ResultIdx) * TimeSliceSize, 0 }
120 Объявляет — const FTimespan SinceAnchor = Now - TimeAnchor;
121 Объявляет — const double BucketsSinceAnchor = SinceAnchor.GetTotalSeconds() / TimeSliceSize;
122 Объявляет — const int32 NextBucketIndexAfterNow = static_cast<int32>(BucketsSinceAnchor) + 1;
123 Объявляет — const FTimespan TimeUntilNextBucketAfterNow = FTimespan::FromSeconds(NextBucketIndexAfterNow * TimeSliceSize);
124 Объявляет — const FDateTime StartTimeOfNextBucketAfterNow = TimeAnchor + TimeUntilNextBucketAfterNow;
126 Объявляет — const double TimeToOffset = -(StartTimeOfNextBucketAfterNow - Now).GetTotalSeconds();
129 Перебор — for (const FCurvePoint& CurvePoint : Curve)
134   Объявляет — const int32 Index = FMath::Clamp<int32>(FMath::RoundToFloat(CurvePoint.Time + TimeToOffset) / TimeSliceSize, 0, ResultNum - 1);
135   Обновляет Result[Index].Value операцией += с CurvePoint.Value
138 Возвращает Result
```

<a id="sym-140222"></a>

## UE::MultiUserServer::FlattenCurve

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Graph/SNetworkGraph.cpp, строка 141 · function

```
TArray<FCurvePoint> UE::MultiUserServer::FlattenCurve(TArrayView<FCurvePoint> Curve)
```

AST · строки 141–154

```
143 Объявляет — TArray<FCurvePoint> Result;
144 Цикл — for (int32 i = 0; i < Curve.Num() - 1; ++i)
146   Объявляет — const FCurvePoint& Left = Curve[i];
147   Объявляет — const FCurvePoint& Right = Curve[i + 1];
149   Вызывает Result.Add({ Left.Time, Left.Value })
150   Вызывает Result.Add({ Left.Time, Right.Value })
151   Вызывает Result.Add({ Right.Time, Right.Value })
153 Возвращает Result
```

<a id="sym-140223"></a>

## UE::MultiUserServer::SNetworkGraph::CreateHorizontalLines

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Graph/SNetworkGraph.cpp, строка 156 · function

```
TSharedRef<SWidget> UE::MultiUserServer::SNetworkGraph::CreateHorizontalLines() const
```

AST · строки 156–225

```
160 Объявляет — constexpr float LineFillHeight = 2;
161 Объявляет — constexpr float BufferFillHeight = 1;
162 Возвращает SNew(SVerticalBox) +SVerticalBox::Slot() .FillHeight(BufferFillHeight) [ SNullWidget::NullWidget ] +SVerticalBox::Slot() .FillHeight(LineFillHeight) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text_Lambda([this](){ return GetBytesDisplayText(2 * GetMaxRange() / 3); }) .ColorAndOpacity(FConcertServerStyle::Get().GetColor("Concert.Clients.NetworkGraph.HorizontalHelperLine.TextColor")) ] +SHorizontalBox::Slot() .FillWidth(1.f) .Padding(2.f, 0.f, 0.f, 0.f) .VAlign(VAlign_Center) [ SNew(SSeparator) .Thickness(FConcertServerStyle::Get().GetFloat("Concert.Clients.NetworkGraph.HorizontalHelperLine.Thickness")) .ColorAndOpacity(FConcertServerStyle::Get().GetColor("Concert.Clients.NetworkGraph.HorizontalHelperLine.LineColor")) ] ] +SVerticalBox::Slot() .FillHeight(LineFillHeight) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text_Lambda([this](){ return GetBytesDisplayText(GetMaxRange() / 3); }) .ColorAndOpacity(FConcertServerStyle::Get().GetColor("Concert.Clients.NetworkGraph.HorizontalHelperLine.TextColor")) ] +SHorizontalBox::Slot() .FillWidth(1.f) .Padding(2.f, 0.f, 0.f, 0.f) .VAlign(VAlign_Center) [ SNew(SSeparator) .Thickness(FConcertServerStyle::Get().GetFloat("Concert.Clients.NetworkGraph.HorizontalHelperLine.Thickness")) .ColorAndOpacity(FConcertServerStyle::Get().GetColor("Concert.Clients.NetworkGraph.HorizontalHelperLine.LineColor")) ] ] +SVerticalBox::Slot() .FillHeight(BufferFillHeight) [ SNullWidget::NullWidget ]
```

<a id="sym-140224"></a>

## UE::MultiUserServer::SNetworkGraph::CreateHorizontalLines::__anon28bcaaab0102

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Graph/SNetworkGraph.cpp, строка 180 · function

```
UE::MultiUserServer::SNetworkGraph::CreateHorizontalLines::__anon28bcaaab0102()
```

Лямбда AST · строки 180–180

```
180 Захват лямбды — [this]
180 Возвращает GetBytesDisplayText(2 * GetMaxRange() / 3)
```

<a id="sym-140225"></a>

## UE::MultiUserServer::SNetworkGraph::CreateHorizontalLines::__anon28bcaaab0202

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Graph/SNetworkGraph.cpp, строка 205 · function

```
UE::MultiUserServer::SNetworkGraph::CreateHorizontalLines::__anon28bcaaab0202()
```

Лямбда AST · строки 205–205

```
205 Захват лямбды — [this]
205 Возвращает GetBytesDisplayText(GetMaxRange() / 3)
```

<a id="sym-140226"></a>

## UE::MultiUserServer::SNetworkGraph::GetBytesDisplayText

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Graph/SNetworkGraph.cpp, строка 227 · function

```
FText UE::MultiUserServer::SNetworkGraph::GetBytesDisplayText(uint64 Data) const
```

AST · строки 227–231

```
229 Объявляет — const FNumericUnit<uint64> TargetUnit = FUnitConversion::QuantizeUnitsToBestFit(Data, EUnit::Bytes);
230 Возвращает FText::Format(LOCTEXT("BytesFmt", "{0} {1}"), TargetUnit.Value, FText::FromString(FUnitConversion::GetUnitDisplayString(TargetUnit.Units)))
```

<a id="sym-140227"></a>

## UE::MultiUserServer::SNetworkGraph::SetTimerForForceRefresh

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Graph/SNetworkGraph.cpp, строка 233 · function

```
void UE::MultiUserServer::SNetworkGraph::SetTimerForForceRefresh()
```

AST · строки 233–244

```
235 Вызывает RegisterActiveTimer(TimeSliceSize, FWidgetActiveTimerDelegate::CreateLambda([this](double InCurrentTime, float InDeltaTime) { const FTimespan TimeSinceLastUpdate = LastViewUpdate - FDateTime::Now(); if (TimeSinceLastUpdate.GetTotalSeconds() < TimeSliceSize) { RequestViewUpdate.Execute(); } return EActiveTimerReturnType::Continue; }))
```

<a id="sym-140228"></a>

## UE::MultiUserServer::SNetworkGraph::SetTimerForForceRefresh::__anon28bcaaab0302

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Graph/SNetworkGraph.cpp, строка 236 · function

```
UE::MultiUserServer::SNetworkGraph::SetTimerForForceRefresh::__anon28bcaaab0302(double InCurrentTime, float InDeltaTime)
```

Лямбда AST · строки 236–243

```
235 Захват лямбды — [this]
237 Объявляет — const FTimespan TimeSinceLastUpdate = LastViewUpdate - FDateTime::Now();
238 Если (TimeSinceLastUpdate.GetTotalSeconds() < TimeSliceSize)
240   Вызывает RequestViewUpdate.Execute()
242 Возвращает EActiveTimerReturnType::Continue
```

<a id="sym-140229"></a>

## UE::MultiUserServer::SNetworkGraph::DECLARE_DELEGATE

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Graph/SNetworkGraph.h, строка 16 · prototype

```
UE::MultiUserServer::SNetworkGraph::DECLARE_DELEGATE(FRequestViewUpdate)
```

Явное объявление · строки 16–16

```
Объявляет одноадресный делегат. Аргументы объявления — (FRequestViewUpdate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-140230"></a>

## UE::MultiUserServer::SNetworkGraph::SLATE_BEGIN_ARGS

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Graph/SNetworkGraph.h, строка 26 · function

```
UE::MultiUserServer::SNetworkGraph::SLATE_BEGIN_ARGS(SNetworkGraph)
```

AST · строки 26–29

```
27 Инициализирует — : _MinimumYAxisRange(FMath::Pow(2.f, 13.f)) // 8 kilobytes , _TimeSliceSize(1.f)
29 Пустое тело функции.
```

<a id="sym-140231"></a>

## UE::MultiUserServer::SNetworkGraph::SLATE_ATTRIBUTE

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Graph/SNetworkGraph.h, строка 31 · prototype

```
UE::MultiUserServer::SNetworkGraph::SLATE_ATTRIBUTE(FText,CurrentNetworkValue)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
Displayed at the top-right of the graph, e.g. S: 128 kB
```

<a id="sym-140232"></a>

## UE::MultiUserServer::SNetworkGraph::UpdateView

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Graph/SNetworkGraph.h, строка 48 · prototype

```
void UE::MultiUserServer::SNetworkGraph::UpdateView(uint32 Num,FGetGraphData GetDataFunc)
```

[Разбор связанной реализации](symbols-0141.md#sym-140220)

Комментарий исходника

```
Updates the graph view to display the given data.
```

<a id="sym-140233"></a>

## UE::MultiUserServer::SNetworkGraph::CreateHorizontalLines

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Graph/SNetworkGraph.h, строка 81 · prototype

```
TSharedRef<SWidget> UE::MultiUserServer::SNetworkGraph::CreateHorizontalLines() const
```

[Разбор связанной реализации](symbols-0141.md#sym-140223)

<a id="sym-140234"></a>

## UE::MultiUserServer::SNetworkGraph::GetBytesDisplayText

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Graph/SNetworkGraph.h, строка 82 · prototype

```
FText UE::MultiUserServer::SNetworkGraph::GetBytesDisplayText(uint64 Data) const
```

[Разбор связанной реализации](symbols-0141.md#sym-140226)

<a id="sym-140235"></a>

## UE::MultiUserServer::SNetworkGraph::SetTimerForForceRefresh

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Graph/SNetworkGraph.h, строка 85 · prototype

```
void UE::MultiUserServer::SNetworkGraph::SetTimerForForceRefresh()
```

[Разбор связанной реализации](symbols-0141.md#sym-140227)

Комментарий исходника

```
Updates the graph in an interval of TimeSliceSize in case no network data is received in that time.
```

<a id="sym-140236"></a>

## UE::MultiUserServer::SNetworkGraph::GetMaxRange

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Graph/SNetworkGraph.h, строка 87 · function

```
uint64 UE::MultiUserServer::SNetworkGraph::GetMaxRange() const
```

AST · строки 87–87

```
87 Возвращает MaxDataInDisplayTime * 1.15
```

<a id="sym-140237"></a>

## UE::MultiUserServer::FClientBrowserItem::FClientBrowserItem

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Item/ClientBrowserItem.cpp, строка 14 · function

```
UE::MultiUserServer::FClientBrowserItem::FClientBrowserItem(TSharedRef<IClientNetworkStatisticsModel> NetworkStatisticsModel,TSharedRef<FEndpointToUserNameCache> UserLookup,const FMessageAddress & ClientAddress,const FGuid & MessageNodeId)
```

AST · строки 14–20

```
15 Инициализирует — : NetworkStatisticsModel(MoveTemp(NetworkStatisticsModel)) , UserLookup(MoveTemp(UserLookup)) , TransferStatisticsModel(MakeShared<FClientTransferStatisticsModel>(ClientAddress)) , ClientAddress(ClientAddress) , MessageNodeId(MessageNodeId)
20 Пустое тело функции.
```

<a id="sym-140238"></a>

## UE::MultiUserServer::FClientBrowserItem::GetDisplayName

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Item/ClientBrowserItem.cpp, строка 22 · function

```
FString UE::MultiUserServer::FClientBrowserItem::GetDisplayName() const
```

AST · строки 22–34

```
24 Если (const TOptional<FConcertClientInfo> ClientInfo = UserLookup->GetClientInfoFromNodeId(MessageNodeId))
26   Возвращает ClientInfo->DisplayName
29 Объявляет — const FString NodeIdAsString = MessageNodeId.ToString(EGuidFormats::DigitsWithHyphens);
30 Объявляет — int32 Index = INDEX_NONE;
31 Объявляет — const bool bFound = NodeIdAsString.FindChar('-', Index);
33 Возвращает FString::Printf(TEXT("Admin (%s)"), bFound ? *NodeIdAsString.Left(Index) : *NodeIdAsString)
```

<a id="sym-140239"></a>

## UE::MultiUserServer::FClientBrowserItem::GetToolTip

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Item/ClientBrowserItem.cpp, строка 36 · function

```
FText UE::MultiUserServer::FClientBrowserItem::GetToolTip() const
```

AST · строки 36–51

```
38 Если (const TOptional<FConcertClientInfo> ClientInfo = UserLookup->GetClientInfoFromNodeId(MessageNodeId))
40   Возвращает FText::Format( LOCTEXT("Name.Available.TooltipFmt", "NodeID: {0}\nAddress ID: {1}"), FText::FromString(MessageNodeId.ToString(EGuidFormats::DigitsWithHyphens)), FText::FromString(ClientAddress.ToString()) )
46 Возвращает FText::Format( LOCTEXT("Name.NotAvailable.TooltipFmt", "This client's display information becomes available after joining a session.\nNodeID: {0}\nAddress ID: {1}"), FText::FromString(MessageNodeId.ToString(EGuidFormats::DigitsWithHyphens)), FText::FromString(ClientAddress.ToString()) )
```

<a id="sym-140240"></a>

## UE::MultiUserServer::FClientBrowserItem::GetTransferStatistics

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Item/ClientBrowserItem.cpp, строка 53 · function

```
TSharedRef<ITransferStatisticsModel> UE::MultiUserServer::FClientBrowserItem::GetTransferStatistics() const
```

AST · строки 53–56

```
55 Возвращает TransferStatisticsModel
```

<a id="sym-140241"></a>

## UE::MultiUserServer::FClientBrowserItem::GetLatestNetworkStatistics

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Item/ClientBrowserItem.cpp, строка 58 · function

```
TOptional<FMessageTransportStatistics> UE::MultiUserServer::FClientBrowserItem::GetLatestNetworkStatistics() const
```

Возвращает результат NetworkStatisticsModel->GetLatestNetworkStatistics с аргументами ClientAddress. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–61

```
60 Возвращает NetworkStatisticsModel->GetLatestNetworkStatistics(ClientAddress)
```

<a id="sym-140242"></a>

## UE::MultiUserServer::FClientBrowserItem::IsOnline

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Item/ClientBrowserItem.cpp, строка 63 · function

```
bool UE::MultiUserServer::FClientBrowserItem::IsOnline() const
```

Возвращает результат NetworkStatisticsModel->IsOnline с аргументами ClientAddress. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–66

```
65 Возвращает NetworkStatisticsModel->IsOnline(ClientAddress)
```

<a id="sym-140243"></a>

## UE::MultiUserServer::DECLARE_DELEGATE_RetVal

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Item/ClientBrowserItem.h, строка 18 · prototype

```
UE::MultiUserServer::DECLARE_DELEGATE_RetVal(TOptional<FConcertClientInfo>,FGetClientInfo)
```

Явное объявление · строки 18–18

```
Объявляет одноадресный делегат. Аргументы объявления — (TOptional<FConcertClientInfo>,FGetClientInfo). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-140244"></a>

## UE::MultiUserServer::FClientBrowserItem::FClientBrowserItem

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Item/ClientBrowserItem.h, строка 24 · prototype

```
UE::MultiUserServer::FClientBrowserItem::FClientBrowserItem(TSharedRef<IClientNetworkStatisticsModel> NetworkStatisticsModel,TSharedRef<FEndpointToUserNameCache> UserLookup,const FMessageAddress & ClientAddress,const FGuid & MessageNodeId)
```

[Разбор связанной реализации](symbols-0141.md#sym-140237)

<a id="sym-140245"></a>

## UE::MultiUserServer::FClientBrowserItem::OnJoinSession

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Item/ClientBrowserItem.h, строка 26 · function

```
void UE::MultiUserServer::FClientBrowserItem::OnJoinSession(const FGuid & SessionId)
```

Выполняет присваивание CurrentSession из SessionId. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 26–26

```
26 Записывает в CurrentSession значение SessionId
```

<a id="sym-140246"></a>

## UE::MultiUserServer::FClientBrowserItem::OnLeaveSession

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Item/ClientBrowserItem.h, строка 27 · function

```
void UE::MultiUserServer::FClientBrowserItem::OnLeaveSession()
```

Передаёт управление CurrentSession.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 27–27

```
27 Вызывает CurrentSession.Reset()
```

<a id="sym-140247"></a>

## UE::MultiUserServer::FClientBrowserItem::GetCurrentSession

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Item/ClientBrowserItem.h, строка 28 · function

```
const TOptional<FGuid> & UE::MultiUserServer::FClientBrowserItem::GetCurrentSession() const
```

Границы Ctags · строки 28–28

```
28 Возвращает CurrentSession
```

<a id="sym-140248"></a>

## UE::MultiUserServer::FClientBrowserItem::GetMessageNodeId

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Item/ClientBrowserItem.h, строка 29 · function

```
const FGuid & UE::MultiUserServer::FClientBrowserItem::GetMessageNodeId() const
```

Границы Ctags · строки 29–29

```
29 Возвращает MessageNodeId
```

<a id="sym-140249"></a>

## UE::MultiUserServer::FClientBrowserItem::OnClientDisconnected

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Item/ClientBrowserItem.h, строка 31 · function

```
void UE::MultiUserServer::FClientBrowserItem::OnClientDisconnected()
```

Выполняет присваивание bIsDisconnected из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 31–31

```
31 Записывает в bIsDisconnected значение true
```

<a id="sym-140250"></a>

## UE::MultiUserServer::FClientBrowserItem::OnClientReconnected

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Item/ClientBrowserItem.h, строка 32 · function

```
void UE::MultiUserServer::FClientBrowserItem::OnClientReconnected()
```

Выполняет присваивание bIsDisconnected из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 32–32

```
32 Записывает в bIsDisconnected значение false
```

<a id="sym-140251"></a>

## UE::MultiUserServer::FClientBrowserItem::IsDisconnected

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Item/ClientBrowserItem.h, строка 34 · function

```
bool UE::MultiUserServer::FClientBrowserItem::IsDisconnected() const
```

AST · строки 34–34

```
34 Возвращает bIsDisconnected
```

<a id="sym-140252"></a>

## UE::MultiUserServer::FClientBrowserItem::GetDisplayName

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Item/ClientBrowserItem.h, строка 36 · prototype

```
FString UE::MultiUserServer::FClientBrowserItem::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0141.md#sym-140238)

<a id="sym-140253"></a>

## UE::MultiUserServer::FClientBrowserItem::GetToolTip

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Item/ClientBrowserItem.h, строка 37 · prototype

```
FText UE::MultiUserServer::FClientBrowserItem::GetToolTip() const
```

[Разбор связанной реализации](symbols-0141.md#sym-140239)

<a id="sym-140254"></a>

## UE::MultiUserServer::FClientBrowserItem::GetTransferStatistics

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Item/ClientBrowserItem.h, строка 38 · prototype

```
TSharedRef<ITransferStatisticsModel> UE::MultiUserServer::FClientBrowserItem::GetTransferStatistics() const
```

[Разбор связанной реализации](symbols-0141.md#sym-140240)

<a id="sym-140255"></a>

## UE::MultiUserServer::FClientBrowserItem::GetLatestNetworkStatistics

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Item/ClientBrowserItem.h, строка 39 · prototype

```
TOptional<FMessageTransportStatistics> UE::MultiUserServer::FClientBrowserItem::GetLatestNetworkStatistics() const
```

[Разбор связанной реализации](symbols-0141.md#sym-140241)

<a id="sym-140256"></a>

## UE::MultiUserServer::FClientBrowserItem::IsOnline

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Item/ClientBrowserItem.h, строка 40 · prototype

```
bool UE::MultiUserServer::FClientBrowserItem::IsOnline() const
```

[Разбор связанной реализации](symbols-0141.md#sym-140242)

<a id="sym-140257"></a>

## UE::MultiUserServer::FConcertBrowserItemCommonImpl::SetDisplayMode

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Item/IConcertBrowserItem.cpp, строка 11 · function

```
void UE::MultiUserServer::FConcertBrowserItemCommonImpl::SetDisplayMode(EConcertBrowserItemDisplayMode Value)
```

Выполняет присваивание ItemDisplayMode из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 11–14

```
13 Записывает в ItemDisplayMode значение Value
```

<a id="sym-140258"></a>

## UE::MultiUserServer::FConcertBrowserItemCommonImpl::GetDisplayMode

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Item/IConcertBrowserItem.cpp, строка 16 · function

```
EConcertBrowserItemDisplayMode UE::MultiUserServer::FConcertBrowserItemCommonImpl::GetDisplayMode() const
```

AST · строки 16–19

```
18 Возвращает ItemDisplayMode
```

<a id="sym-140259"></a>

## UE::MultiUserServer::FConcertBrowserItemCommonImpl::AppendSearchTerms

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Item/IConcertBrowserItem.cpp, строка 21 · function

```
void UE::MultiUserServer::FConcertBrowserItemCommonImpl::AppendSearchTerms(TArray<FString> & SearchTerms) const
```

AST · строки 21–35

```
23 Вызывает SearchTerms.Add(GetDisplayName())
24 Объявляет — const TOptional<FMessageTransportStatistics> Stats = GetLatestNetworkStatistics();
25 Вызывает SearchTerms.Add(NetworkStatistics::FormatIPv4AsString(Stats))
27 Если (Stats)
29   Вызывает SearchTerms.Add(NetworkStatistics::FormatTotalBytesSent(*Stats))
30   Вызывает SearchTerms.Add(NetworkStatistics::FormatTotalBytesReceived(*Stats))
31   Вызывает SearchTerms.Add(NetworkStatistics::FormatAverageRTT(*Stats))
32   Вызывает SearchTerms.Add(NetworkStatistics::FormatBytesInflight(*Stats))
33   Вызывает SearchTerms.Add(NetworkStatistics::FormatTotalBytesLost(*Stats))
```

<a id="sym-140260"></a>

## UE::MultiUserServer::IConcertBrowserItem::GetDisplayName

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Item/IConcertBrowserItem.h, строка 33 · prototype

```
FString UE::MultiUserServer::IConcertBrowserItem::GetDisplayName() const
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-140261"></a>

## UE::MultiUserServer::IConcertBrowserItem::GetToolTip

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Item/IConcertBrowserItem.h, строка 35 · prototype

```
FText UE::MultiUserServer::IConcertBrowserItem::GetToolTip() const
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-140262"></a>

## UE::MultiUserServer::IConcertBrowserItem::SetDisplayMode

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Item/IConcertBrowserItem.h, строка 37 · prototype

```
void UE::MultiUserServer::IConcertBrowserItem::SetDisplayMode(EConcertBrowserItemDisplayMode Value)
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-140263"></a>

## UE::MultiUserServer::IConcertBrowserItem::GetDisplayMode

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Item/IConcertBrowserItem.h, строка 38 · prototype

```
EConcertBrowserItemDisplayMode UE::MultiUserServer::IConcertBrowserItem::GetDisplayMode() const
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-140264"></a>

## UE::MultiUserServer::IConcertBrowserItem::GetTransferStatistics

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Item/IConcertBrowserItem.h, строка 41 · prototype

```
TSharedRef<ITransferStatisticsModel> UE::MultiUserServer::IConcertBrowserItem::GetTransferStatistics() const
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-140265"></a>

## UE::MultiUserServer::IConcertBrowserItem::AppendSearchTerms

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Item/IConcertBrowserItem.h, строка 44 · prototype

```
void UE::MultiUserServer::IConcertBrowserItem::AppendSearchTerms(TArray<FString> & SearchTerms) const
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-140266"></a>

## UE::MultiUserServer::IConcertBrowserItem::GetLatestNetworkStatistics

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Item/IConcertBrowserItem.h, строка 47 · prototype

```
TOptional<FMessageTransportStatistics> UE::MultiUserServer::IConcertBrowserItem::GetLatestNetworkStatistics() const
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-140267"></a>

## UE::MultiUserServer::IConcertBrowserItem::IsOnline

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Item/IConcertBrowserItem.h, строка 49 · prototype

```
bool UE::MultiUserServer::IConcertBrowserItem::IsOnline() const
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-140268"></a>

## UE::MultiUserServer::IConcertBrowserItem::~IConcertBrowserItem

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Item/IConcertBrowserItem.h, строка 51 · prototype

```
UE::MultiUserServer::IConcertBrowserItem::~IConcertBrowserItem()
```

Явное объявление · строки 51–51

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-140269"></a>

## UE::MultiUserServer::FConcertBrowserItemCommonImpl::SetDisplayMode

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Item/IConcertBrowserItem.h, строка 59 · prototype

```
void UE::MultiUserServer::FConcertBrowserItemCommonImpl::SetDisplayMode(EConcertBrowserItemDisplayMode Value)
```

[Разбор связанной реализации](symbols-0141.md#sym-140257)

<a id="sym-140270"></a>

## UE::MultiUserServer::FConcertBrowserItemCommonImpl::GetDisplayMode

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Item/IConcertBrowserItem.h, строка 60 · prototype

```
EConcertBrowserItemDisplayMode UE::MultiUserServer::FConcertBrowserItemCommonImpl::GetDisplayMode() const
```

[Разбор связанной реализации](symbols-0141.md#sym-140258)

<a id="sym-140271"></a>

## UE::MultiUserServer::FConcertBrowserItemCommonImpl::AppendSearchTerms

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Item/IConcertBrowserItem.h, строка 61 · prototype

```
void UE::MultiUserServer::FConcertBrowserItemCommonImpl::AppendSearchTerms(TArray<FString> & SearchTerms) const
```

[Разбор связанной реализации](symbols-0141.md#sym-140259)

<a id="sym-140272"></a>

## UE::MultiUserServer::FServerBrowserItem::FServerBrowserItem

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Item/ServerBrowserItem.cpp, строка 15 · function

```
UE::MultiUserServer::FServerBrowserItem::FServerBrowserItem(TSharedRef<IConcertServer> Server,TSharedRef<IClientNetworkStatisticsModel> NetworkStatisticsModel)
```

AST · строки 15–19

```
16 Инициализирует — : Server(MoveTemp(Server)) , NetworkStatisticsModel(MoveTemp(NetworkStatisticsModel)) , ServerTransferStats(MakeShared<FServerTransferStatisticsModel>())
19 Пустое тело функции.
```

<a id="sym-140273"></a>

## UE::MultiUserServer::FServerBrowserItem::GetDisplayName

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Item/ServerBrowserItem.cpp, строка 21 · function

```
FString UE::MultiUserServer::FServerBrowserItem::GetDisplayName() const
```

Возвращает результат TEXT с аргументами "Server". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает TEXT("Server")
```

<a id="sym-140274"></a>

## UE::MultiUserServer::FServerBrowserItem::GetToolTip

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Item/ServerBrowserItem.cpp, строка 26 · function

```
FText UE::MultiUserServer::FServerBrowserItem::GetToolTip() const
```

Возвращает результат LOCTEXT с аргументами "ServerTooltip", "The server sums up all connected client statistics.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–29

```
28 Возвращает LOCTEXT("ServerTooltip", "The server sums up all connected client statistics.")
```

<a id="sym-140275"></a>

## UE::MultiUserServer::FServerBrowserItem::GetTransferStatistics

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Item/ServerBrowserItem.cpp, строка 31 · function

```
TSharedRef<ITransferStatisticsModel> UE::MultiUserServer::FServerBrowserItem::GetTransferStatistics() const
```

AST · строки 31–34

```
33 Возвращает ServerTransferStats
```

<a id="sym-140276"></a>

## UE::MultiUserServer::FServerBrowserItem::GetLatestNetworkStatistics

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Item/ServerBrowserItem.cpp, строка 36 · function

```
TOptional<FMessageTransportStatistics> UE::MultiUserServer::FServerBrowserItem::GetLatestNetworkStatistics() const
```

AST · строки 36–65

```
38 Объявляет — TArray<FMessageTransportStatistics> AllStats;
39 Перебор — for (const TSharedPtr<IConcertServerSession>& Session : Server->GetLiveSessions())
41   Перебор — for (const FConcertSessionClientInfo& ClientInfo : Session->GetSessionClients())
43     Объявляет — const FMessageAddress ClientAddress = Session->GetClientAddress(ClientInfo.ClientEndpointId);
44     Объявляет — const TOptional<FMessageTransportStatistics> Stats = NetworkStatisticsModel->GetLatestNetworkStatistics(ClientAddress);
45     Если (Stats)
47       Вызывает AllStats.Add(*Stats)
53 Перебор — for (const FConcertEndpointContext& RemoteClientAdminEndpoints : Server->GetRemoteAdminEndpoints())
55   Объявляет — const TOptional<FMessageTransportStatistics> Stats = NetworkStatisticsModel->GetLatestNetworkStatistics(Server->GetRemoteAddress(RemoteClientAdminEndpoints.EndpointId));
56   Если (Stats)
58     Вызывает AllStats.Add(*Stats)
62 Объявляет — FMessageTransportStatistics Result = SumUpStats(AllStats);
63 Записывает в Result.IPv4AsString значение TEXT("localhost")
64 Возвращает Result
```

<a id="sym-140277"></a>

## UE::MultiUserServer::FServerBrowserItem::SumUpStats

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Item/ServerBrowserItem.cpp, строка 67 · function

```
FMessageTransportStatistics UE::MultiUserServer::FServerBrowserItem::SumUpStats(const TArray<FMessageTransportStatistics> & StatArray) const
```

AST · строки 67–92

```
69 Объявляет — FMessageTransportStatistics Result;
71 Перебор — for (const FMessageTransportStatistics& Stats : StatArray)
73   Обновляет Result.TotalBytesSent операцией += с Stats.TotalBytesSent
74   Обновляет Result.TotalBytesLost операцией += с Stats.TotalBytesLost
75   Обновляет Result.TotalBytesReceived операцией += с Stats.TotalBytesReceived
76   Обновляет Result.BytesInflight операцией += с Stats.BytesInflight
77   Обновляет Result.PacketsSent операцией += с Stats.PacketsSent
78   Обновляет Result.PacketsLost операцией += с Stats.PacketsLost
79   Обновляет Result.PacketsAcked операцией += с Stats.PacketsAcked
80   Обновляет Result.PacketsReceived операцией += с Stats.PacketsReceived
81   Обновляет Result.PacketsInFlight операцией += с Stats.PacketsInFlight
82   Обновляет Result.AverageRTT операцией += с Stats.AverageRTT
85 Если (StatArray.Num() > 0)
87   Обновляет Result.AverageRTT операцией /= с StatArray.Num()
89 Записывает в Result.WindowSize значение 0
91 Возвращает Result
```

<a id="sym-140278"></a>

## UE::MultiUserServer::FServerBrowserItem::FServerBrowserItem

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Item/ServerBrowserItem.h, строка 19 · prototype

```
UE::MultiUserServer::FServerBrowserItem::FServerBrowserItem(TSharedRef<IConcertServer> Server,TSharedRef<IClientNetworkStatisticsModel> NetworkStatisticsModel)
```

[Разбор связанной реализации](symbols-0141.md#sym-140272)

<a id="sym-140279"></a>

## UE::MultiUserServer::FServerBrowserItem::GetDisplayName

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Item/ServerBrowserItem.h, строка 21 · prototype

```
FString UE::MultiUserServer::FServerBrowserItem::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0141.md#sym-140273)

<a id="sym-140280"></a>

## UE::MultiUserServer::FServerBrowserItem::GetToolTip

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Item/ServerBrowserItem.h, строка 22 · prototype

```
FText UE::MultiUserServer::FServerBrowserItem::GetToolTip() const
```

[Разбор связанной реализации](symbols-0141.md#sym-140274)

<a id="sym-140281"></a>

## UE::MultiUserServer::FServerBrowserItem::GetTransferStatistics

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Item/ServerBrowserItem.h, строка 23 · prototype

```
TSharedRef<ITransferStatisticsModel> UE::MultiUserServer::FServerBrowserItem::GetTransferStatistics() const
```

[Разбор связанной реализации](symbols-0141.md#sym-140275)

<a id="sym-140282"></a>

## UE::MultiUserServer::FServerBrowserItem::GetLatestNetworkStatistics

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Item/ServerBrowserItem.h, строка 24 · prototype

```
TOptional<FMessageTransportStatistics> UE::MultiUserServer::FServerBrowserItem::GetLatestNetworkStatistics() const
```

[Разбор связанной реализации](symbols-0141.md#sym-140276)

<a id="sym-140283"></a>

## UE::MultiUserServer::FServerBrowserItem::IsOnline

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Item/ServerBrowserItem.h, строка 25 · function

```
bool UE::MultiUserServer::FServerBrowserItem::IsOnline() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 25–25

```
25 Возвращает true
```

<a id="sym-140284"></a>

## UE::MultiUserServer::FServerBrowserItem::SumUpStats

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Item/ServerBrowserItem.h, строка 33 · prototype

```
FMessageTransportStatistics UE::MultiUserServer::FServerBrowserItem::SumUpStats(const TArray<FMessageTransportStatistics> & Stats) const
```

[Разбор связанной реализации](symbols-0141.md#sym-140277)

<a id="sym-140285"></a>

## UE::MultiUserServer::FClientBrowserModel::FClientBrowserModel

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Models/ClientBrowserModel.cpp, строка 15 · function

```
UE::MultiUserServer::FClientBrowserModel::FClientBrowserModel(TSharedRef<IConcertServer> InServer,TSharedRef<FEndpointToUserNameCache> ClientInfoCache,TSharedRef<IClientNetworkStatisticsModel> NetworkStatisticsModel)
```

Границы Ctags · строки 15–32

```
20 Вызывает ConcertServerEvents::OnLiveSessionCreated().AddRaw(this, &FClientBrowserModel::OnLiveSessionCreated)
21 Вызывает ConcertServerEvents::OnLiveSessionDestroyed().AddRaw(this, &FClientBrowserModel::OnLiveSessionDestroyed)
22 Перебор — for (const TSharedPtr<IConcertServerSession>& LiveSession : Server->GetLiveSessions())
24   Вызывает SubscribeToClientConnectionEvents(LiveSession.ToSharedRef())
27 Перебор — for (const FConcertEndpointContext& Context : Server->GetRemoteAdminEndpoints())
29   Вызывает AddClientAdminEndpoint(Context)
31 Вызывает Server->OnRemoteEndpointConnectionChanged().AddRaw(this, &FClientBrowserModel::OnAdminClientEndpointConnectionChanged)
```

<a id="sym-140286"></a>

## UE::MultiUserServer::FClientBrowserModel::~FClientBrowserModel

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Models/ClientBrowserModel.cpp, строка 34 · function

```
UE::MultiUserServer::FClientBrowserModel::~FClientBrowserModel()
```

Границы Ctags · строки 34–44

```
36 Вызывает ConcertServerEvents::OnLiveSessionCreated().RemoveAll(this)
37 Вызывает ConcertServerEvents::OnLiveSessionDestroyed().RemoveAll(this)
38 Перебор — for (const TSharedPtr<IConcertServerSession>& LiveSession : Server->GetLiveSessions())
40   Вызывает UnsubscribeFromClientConnectionEvents(LiveSession.ToSharedRef())
43 Вызывает Server->OnRemoteEndpointConnectionChanged().RemoveAll(this)
```

<a id="sym-140287"></a>

## UE::MultiUserServer::FClientBrowserModel::GetSessions

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Models/ClientBrowserModel.cpp, строка 46 · function

```
TSet<FGuid> UE::MultiUserServer::FClientBrowserModel::GetSessions() const
```

Границы Ctags · строки 46–52

```
48 Объявляет — const TArray<TSharedPtr<IConcertServerSession>> LiveSessions = Server->GetLiveSessions();
49 Объявляет — TSet<FGuid> Result;
50 Вызывает Algo::Transform(LiveSessions, Result, [](const TSharedPtr<IConcertServerSession>& ServerSession){ return ServerSession->GetId(); })
51 Возвращает Result
```

<a id="sym-140288"></a>

## UE::MultiUserServer::FClientBrowserModel::GetSessions::__anonf07e6ca20102

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Models/ClientBrowserModel.cpp, строка 50 · function

```
UE::MultiUserServer::FClientBrowserModel::GetSessions::__anonf07e6ca20102(const TSharedPtr<IConcertServerSession>& ServerSession)
```

Лямбда AST · строки 50–50

```
50 Захват лямбды — []
50 Возвращает ServerSession->GetId()
```

<a id="sym-140289"></a>

## UE::MultiUserServer::FClientBrowserModel::GetSessionInfo

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Models/ClientBrowserModel.cpp, строка 54 · function

```
TOptional<FConcertSessionInfo> UE::MultiUserServer::FClientBrowserModel::GetSessionInfo(const FGuid & SessionID) const
```

Границы Ctags · строки 54–60

```
56 Объявляет — const TSharedPtr<IConcertServerSession> LiveSession = Server->GetLiveSession(SessionID);
57 Возвращает LiveSession ? LiveSession->GetSessionInfo() : TOptional<FConcertSessionInfo>()
```

<a id="sym-140290"></a>

## UE::MultiUserServer::FClientBrowserModel::SetKeepClientsAfterDisconnect

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Models/ClientBrowserModel.cpp, строка 62 · function

```
void UE::MultiUserServer::FClientBrowserModel::SetKeepClientsAfterDisconnect(bool bNewValue)
```

Границы Ctags · строки 62–83

```
64 Если (bNewValue == bKeepClientsAfterDisconnect)
66   Завершает вызов без значения
69 Записывает в bKeepClientsAfterDisconnect значение bNewValue
71 Если (bKeepClientsAfterDisconnect)
73   Завершает вызов без значения
75 Цикл — for (auto It = Clients.CreateIterator(); It; ++It)
77   Если (It->Get()->IsDisconnected())
79     Вызывает OnClientListChanged().Broadcast(*It, EClientUpdateType::Removed)
80     Вызывает It.RemoveCurrent()
```

<a id="sym-140291"></a>

## UE::MultiUserServer::FClientBrowserModel::OnLiveSessionCreated

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Models/ClientBrowserModel.cpp, строка 85 · function

```
void UE::MultiUserServer::FClientBrowserModel::OnLiveSessionCreated(bool bSuccess,const IConcertServer & InServer,TSharedRef<IConcertServerSession> InLiveSession)
```

Границы Ctags · строки 85–93

```
87 Если (bSuccess)
89   Вызывает SubscribeToClientConnectionEvents(InLiveSession)
92 Вызывает OnSessionCreatedEvent.Broadcast(InLiveSession->GetId())
```

<a id="sym-140292"></a>

## UE::MultiUserServer::FClientBrowserModel::OnLiveSessionDestroyed

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Models/ClientBrowserModel.cpp, строка 95 · function

```
void UE::MultiUserServer::FClientBrowserModel::OnLiveSessionDestroyed(const IConcertServer & InServer,TSharedRef<IConcertServerSession> InLiveSession) const
```

Границы Ctags · строки 95–98

```
97 Вызывает OnSessionCreatedEvent.Broadcast(InLiveSession->GetId())
```

<a id="sym-140293"></a>

## UE::MultiUserServer::FClientBrowserModel::SubscribeToClientConnectionEvents

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Models/ClientBrowserModel.cpp, строка 100 · function

```
void UE::MultiUserServer::FClientBrowserModel::SubscribeToClientConnectionEvents(const TSharedRef<IConcertServerSession> & InLiveSession)
```

Границы Ctags · строки 100–103

```
102 Вызывает InLiveSession->OnSessionClientChanged().AddRaw(this, &FClientBrowserModel::OnClientListUpdated)
```

<a id="sym-140294"></a>

## UE::MultiUserServer::FClientBrowserModel::UnsubscribeFromClientConnectionEvents

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Models/ClientBrowserModel.cpp, строка 105 · function

```
void UE::MultiUserServer::FClientBrowserModel::UnsubscribeFromClientConnectionEvents(const TSharedRef<IConcertServerSession> & InLiveSession) const
```

Границы Ctags · строки 105–108

```
107 Вызывает InLiveSession->OnSessionClientChanged().RemoveAll(this)
```

<a id="sym-140295"></a>

## UE::MultiUserServer::FClientBrowserModel::OnClientListUpdated

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Models/ClientBrowserModel.cpp, строка 110 · function

```
void UE::MultiUserServer::FClientBrowserModel::OnClientListUpdated(IConcertServerSession & Session,EConcertClientStatus Status,const FConcertSessionClientInfo & ClientInfo)
```

Границы Ctags · строки 110–125

```
112 Выбор ветви — switch (Status)
114   Ветка EConcertClientStatus::Connected
115     Вызывает OnClientJoinSession(Session, ClientInfo.ClientEndpointId)
116     Выходит из ближайшего цикла или switch — break;
117   Ветка EConcertClientStatus::Disconnected
118     Вызывает OnClientLeaveSession(Session, ClientInfo.ClientEndpointId)
119     Выходит из ближайшего цикла или switch — break;
120   Ветка EConcertClientStatus::Updated
121     Выходит из ближайшего цикла или switch — break;
122   Ветка default
123     Вызывает checkNoEntry()
```

<a id="sym-140296"></a>

## UE::MultiUserServer::FClientBrowserModel::OnClientJoinSession

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Models/ClientBrowserModel.cpp, строка 127 · function

```
void UE::MultiUserServer::FClientBrowserModel::OnClientJoinSession(IConcertServerSession & Session,const FGuid & EndpointId)
```

Границы Ctags · строки 127–130

```
129 Вызывает UpdateClientSessionId(Session, EndpointId, Session.GetId())
```

<a id="sym-140297"></a>

## UE::MultiUserServer::FClientBrowserModel::OnClientLeaveSession

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Models/ClientBrowserModel.cpp, строка 132 · function

```
void UE::MultiUserServer::FClientBrowserModel::OnClientLeaveSession(IConcertServerSession & Session,const FGuid & EndpointId)
```

Передаёт управление UpdateClientSessionId с аргументами Session, EndpointId, {}. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 132–135

```
134 Вызывает UpdateClientSessionId(Session, EndpointId, {})
```

<a id="sym-140298"></a>

## UE::MultiUserServer::FClientBrowserModel::UpdateClientSessionId

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Models/ClientBrowserModel.cpp, строка 137 · function

```
void UE::MultiUserServer::FClientBrowserModel::UpdateClientSessionId(IConcertServerSession & Session,const FGuid & EndpointId,TOptional<FGuid> SessionId)
```

Границы Ctags · строки 137–169

```
139 Объявляет — IModularFeatures& ModularFeatures = IModularFeatures::Get();
140 Если (!ensure(ModularFeatures.IsModularFeatureAvailable(INetworkMessagingExtension::ModularFeatureName)))
142   Завершает вызов без значения
144 Объявляет — const INetworkMessagingExtension& Extension = ModularFeatures.GetModularFeature<INetworkMessagingExtension>(INetworkMessagingExtension::ModularFeatureName);
146 Объявляет — const FMessageAddress Address = Session.GetClientAddress(EndpointId);
148 Если (!Address.IsValid())
150   Завершает вызов без значения
153 Объявляет — const FGuid NodeId = Extension.GetNodeIdFromAddress(Address);
154 Объявляет — const int32 Index = Clients.IndexOfByPredicate([&NodeId](const TSharedPtr<FClientBrowserItem>& Item) { return Item->GetMessageNodeId() == NodeId; });
158 Если (Clients.IsValidIndex(Index))
160   Если (SessionId)
162     Вызывает Clients[Index]->OnJoinSession(*SessionId)
164   Иначе
166     Вызывает Clients[Index]->OnLeaveSession()
```

<a id="sym-140299"></a>

## UE::MultiUserServer::FClientBrowserModel::UpdateClientSessionId::__anonf07e6ca20202

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Models/ClientBrowserModel.cpp, строка 155 · function

```
UE::MultiUserServer::FClientBrowserModel::UpdateClientSessionId::__anonf07e6ca20202(const TSharedPtr<FClientBrowserItem>& Item)
```

Лямбда AST · строки 155–157

```
154 Захват лямбды — [&NodeId]
156 Возвращает Item->GetMessageNodeId() == NodeId
```

<a id="sym-140300"></a>

## UE::MultiUserServer::FClientBrowserModel::OnAdminClientEndpointConnectionChanged

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Models/ClientBrowserModel.cpp, строка 171 · function

```
void UE::MultiUserServer::FClientBrowserModel::OnAdminClientEndpointConnectionChanged(const FConcertEndpointContext & Context,EConcertRemoteEndpointConnection ConnectionState)
```

Границы Ctags · строки 171–185

```
173 Выбор ветви — switch (ConnectionState)
175   Ветка EConcertRemoteEndpointConnection::Discovered
176     Вызывает AddClientAdminEndpoint(Context)
177     Выходит из ближайшего цикла или switch — break;
178   Ветка EConcertRemoteEndpointConnection::TimedOut
179   Ветка EConcertRemoteEndpointConnection::ClosedRemotely
180     Вызывает RemoveClientAdminEndpoint(Context)
181     Выходит из ближайшего цикла или switch — break;
182   Ветка default
183     Вызывает checkNoEntry()
```

<a id="sym-140301"></a>

## UE::MultiUserServer::FClientBrowserModel::AddClientAdminEndpoint

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Models/ClientBrowserModel.cpp, строка 187 · function

```
void UE::MultiUserServer::FClientBrowserModel::AddClientAdminEndpoint(const FConcertEndpointContext & Context)
```

Границы Ctags · строки 187–224

```
189 Объявляет — const FMessageAddress Address = Server->GetRemoteAddress(Context.EndpointId);
191 Если (!ensure(Address.IsValid()))
193   Завершает вызов без значения
196 Объявляет — IModularFeatures& ModularFeatures = IModularFeatures::Get();
197 Объявляет — const INetworkMessagingExtension* MessagingExtension = ModularFeatures.IsModularFeatureAvailable(INetworkMessagingExtension::ModularFeatureName) ? &ModularFeatures.GetModularFeature<INetworkMessagingExtension>(INetworkMessagingExtension::ModularFeatureName) : nullptr;
200 Если (!ensure(MessagingExtension))
202   Завершает вызов без значения
204 Объявляет — const FGuid NodeId = MessagingExtension->GetNodeIdFromAddress(Address);
205 Объявляет — const TSharedPtr<FClientBrowserItem>* ExistingItem = Clients.FindByPredicate([&NodeId](const TSharedPtr<FClientBrowserItem>& Item) { return Item->GetMessageNodeId() == NodeId; });
209 Если (ExistingItem)
211   Вызывает ExistingItem->Get()->OnClientReconnected()
212   Завершает вызов без значения
215 Объявляет — const TSharedRef<FClientBrowserItem> Item = MakeShared<FClientBrowserItem>( NetworkStatisticsModel, ClientInfoCache, Address, NodeId );
221 Вызывает Clients.Add(Item)
222 Вызывает EndpointToNodeId.Add(Context.EndpointId, NodeId)
223 Вызывает OnClientListChangedEvent.Broadcast(Item, EClientUpdateType::Added)
```

<a id="sym-140302"></a>

## UE::MultiUserServer::FClientBrowserModel::AddClientAdminEndpoint::__anonf07e6ca20302

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Models/ClientBrowserModel.cpp, строка 206 · function

```
UE::MultiUserServer::FClientBrowserModel::AddClientAdminEndpoint::__anonf07e6ca20302(const TSharedPtr<FClientBrowserItem>& Item)
```

Лямбда AST · строки 206–208

```
205 Захват лямбды — [&NodeId]
207 Возвращает Item->GetMessageNodeId() == NodeId
```

<a id="sym-140303"></a>

## UE::MultiUserServer::FClientBrowserModel::RemoveClientAdminEndpoint

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Models/ClientBrowserModel.cpp, строка 226 · function

```
void UE::MultiUserServer::FClientBrowserModel::RemoveClientAdminEndpoint(const FConcertEndpointContext & Context)
```

Границы Ctags · строки 226–252

```
228 Объявляет — const FMessageNodeId* NodeId = EndpointToNodeId.Find(Context.EndpointId);
229 Если (!NodeId)
231   Завершает вызов без значения
234 Объявляет — const int32 Index = Clients.IndexOfByPredicate([NodeId](const TSharedPtr<FClientBrowserItem>& Item) { return Item->GetMessageNodeId() == *NodeId; });
239 Если (ensure(Clients.IsValidIndex(Index)))
241   Вызывает EndpointToNodeId.Remove(Context.EndpointId)
242   Объявляет — const TSharedPtr<FClientBrowserItem> Item = Clients[Index];
243   Если (bKeepClientsAfterDisconnect)
245     Вызывает Item->OnClientDisconnected()
246     Завершает вызов без значения
249   Вызывает Clients.RemoveAt(Index)
250   Вызывает OnClientListChangedEvent.Broadcast(Item, EClientUpdateType::Removed)
```

<a id="sym-140304"></a>

## UE::MultiUserServer::FClientBrowserModel::RemoveClientAdminEndpoint::__anonf07e6ca20402

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Models/ClientBrowserModel.cpp, строка 235 · function

```
UE::MultiUserServer::FClientBrowserModel::RemoveClientAdminEndpoint::__anonf07e6ca20402(const TSharedPtr<FClientBrowserItem>& Item)
```

Лямбда AST · строки 235–237

```
234 Захват лямбды — [NodeId]
236 Возвращает Item->GetMessageNodeId() == *NodeId
```

<a id="sym-140305"></a>

## UE::MultiUserServer::FClientBrowserModel::FClientBrowserModel

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Models/ClientBrowserModel.h, строка 25 · prototype

```
UE::MultiUserServer::FClientBrowserModel::FClientBrowserModel(TSharedRef<IConcertServer> InServer,TSharedRef<FEndpointToUserNameCache> ClientInfoCache,TSharedRef<IClientNetworkStatisticsModel> NetworkStatisticsModel)
```

[Разбор связанной реализации](symbols-0141.md#sym-140285)

<a id="sym-140306"></a>

## UE::MultiUserServer::FClientBrowserModel::GetSessions

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Models/ClientBrowserModel.h, строка 29 · prototype

```
TSet<FGuid> UE::MultiUserServer::FClientBrowserModel::GetSessions() const
```

[Разбор связанной реализации](symbols-0141.md#sym-140287)

Комментарий исходника

```
~ Begin IClientBrowserModel Interface
```

<a id="sym-140307"></a>

## UE::MultiUserServer::FClientBrowserModel::GetSessionInfo

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Models/ClientBrowserModel.h, строка 30 · prototype

```
TOptional<FConcertSessionInfo> UE::MultiUserServer::FClientBrowserModel::GetSessionInfo(const FGuid & SessionID) const
```

[Разбор связанной реализации](symbols-0141.md#sym-140289)

<a id="sym-140308"></a>

## UE::MultiUserServer::FClientBrowserModel::GetItems

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Models/ClientBrowserModel.h, строка 31 · function

```
const TArray<TSharedPtr<FClientBrowserItem>> & UE::MultiUserServer::FClientBrowserModel::GetItems() const
```

Границы Ctags · строки 31–31

```
31 Возвращает Clients
```

<a id="sym-140309"></a>

## UE::MultiUserServer::FClientBrowserModel::SetKeepClientsAfterDisconnect

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Models/ClientBrowserModel.h, строка 32 · prototype

```
void UE::MultiUserServer::FClientBrowserModel::SetKeepClientsAfterDisconnect(bool bNewValue)
```

[Разбор связанной реализации](symbols-0141.md#sym-140290)

<a id="sym-140310"></a>

## UE::MultiUserServer::FClientBrowserModel::ShouldKeepClientsAfterDisconnect

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Models/ClientBrowserModel.h, строка 33 · function

```
bool UE::MultiUserServer::FClientBrowserModel::ShouldKeepClientsAfterDisconnect() const
```

AST · строки 33–33

```
33 Возвращает bKeepClientsAfterDisconnect
```

<a id="sym-140311"></a>

## UE::MultiUserServer::FClientBrowserModel::OnClientListChanged

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Models/ClientBrowserModel.h, строка 34 · function

```
FOnClientListChanged & UE::MultiUserServer::FClientBrowserModel::OnClientListChanged()
```

Границы Ctags · строки 34–34

```
34 Возвращает OnClientListChangedEvent
```

<a id="sym-140312"></a>

## UE::MultiUserServer::FClientBrowserModel::OnSessionCreated

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Models/ClientBrowserModel.h, строка 35 · function

```
FOnSessionListChanged & UE::MultiUserServer::FClientBrowserModel::OnSessionCreated()
```

Границы Ctags · строки 35–35

```
35 Возвращает OnSessionCreatedEvent
```

<a id="sym-140313"></a>

## UE::MultiUserServer::FClientBrowserModel::OnSessionDestroyed

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Models/ClientBrowserModel.h, строка 36 · function

```
FOnSessionListChanged & UE::MultiUserServer::FClientBrowserModel::OnSessionDestroyed()
```

Границы Ctags · строки 36–36

```
36 Возвращает OnSessionDestroyedEvent
```

<a id="sym-140314"></a>

## UE::MultiUserServer::FClientBrowserModel::OnLiveSessionCreated

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Models/ClientBrowserModel.h, строка 59 · prototype

```
void UE::MultiUserServer::FClientBrowserModel::OnLiveSessionCreated(bool bSuccess,const IConcertServer & InServer,TSharedRef<IConcertServerSession> InLiveSession)
```

[Разбор связанной реализации](symbols-0141.md#sym-140291)

Комментарий исходника

```
Session events
```

<a id="sym-140315"></a>

## UE::MultiUserServer::FClientBrowserModel::OnLiveSessionDestroyed

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Models/ClientBrowserModel.h, строка 60 · prototype

```
void UE::MultiUserServer::FClientBrowserModel::OnLiveSessionDestroyed(const IConcertServer & InServer,TSharedRef<IConcertServerSession> InLiveSession) const
```

[Разбор связанной реализации](symbols-0141.md#sym-140292)

<a id="sym-140316"></a>

## UE::MultiUserServer::FClientBrowserModel::SubscribeToClientConnectionEvents

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Models/ClientBrowserModel.h, строка 61 · prototype

```
void UE::MultiUserServer::FClientBrowserModel::SubscribeToClientConnectionEvents(const TSharedRef<IConcertServerSession> & InLiveSession)
```

[Разбор связанной реализации](symbols-0141.md#sym-140293)

<a id="sym-140317"></a>

## UE::MultiUserServer::FClientBrowserModel::UnsubscribeFromClientConnectionEvents

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Models/ClientBrowserModel.h, строка 62 · prototype

```
void UE::MultiUserServer::FClientBrowserModel::UnsubscribeFromClientConnectionEvents(const TSharedRef<IConcertServerSession> & InLiveSession) const
```

[Разбор связанной реализации](symbols-0141.md#sym-140294)

<a id="sym-140318"></a>

## UE::MultiUserServer::FClientBrowserModel::OnClientListUpdated

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Models/ClientBrowserModel.h, строка 65 · prototype

```
void UE::MultiUserServer::FClientBrowserModel::OnClientListUpdated(IConcertServerSession & Session,EConcertClientStatus Status,const FConcertSessionClientInfo & ClientInfo)
```

[Разбор связанной реализации](symbols-0141.md#sym-140295)

Комментарий исходника

```
Handle session clients
```

<a id="sym-140319"></a>

## UE::MultiUserServer::FClientBrowserModel::OnClientJoinSession

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Models/ClientBrowserModel.h, строка 66 · prototype

```
void UE::MultiUserServer::FClientBrowserModel::OnClientJoinSession(IConcertServerSession & Session,const FGuid & EndpointId)
```

[Разбор связанной реализации](symbols-0141.md#sym-140296)

<a id="sym-140320"></a>

## UE::MultiUserServer::FClientBrowserModel::OnClientLeaveSession

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Models/ClientBrowserModel.h, строка 67 · prototype

```
void UE::MultiUserServer::FClientBrowserModel::OnClientLeaveSession(IConcertServerSession & Session,const FGuid & EndpointId)
```

[Разбор связанной реализации](symbols-0141.md#sym-140297)

<a id="sym-140321"></a>

## UE::MultiUserServer::FClientBrowserModel::UpdateClientSessionId

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Models/ClientBrowserModel.h, строка 68 · prototype

```
void UE::MultiUserServer::FClientBrowserModel::UpdateClientSessionId(IConcertServerSession & Session,const FGuid & EndpointId,TOptional<FGuid> SessionId)
```

[Разбор связанной реализации](symbols-0141.md#sym-140298)

<a id="sym-140322"></a>

## UE::MultiUserServer::FClientBrowserModel::OnAdminClientEndpointConnectionChanged

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Models/ClientBrowserModel.h, строка 70 · prototype

```
void UE::MultiUserServer::FClientBrowserModel::OnAdminClientEndpointConnectionChanged(const FConcertEndpointContext & Context,EConcertRemoteEndpointConnection ConnectionState)
```

[Разбор связанной реализации](symbols-0141.md#sym-140300)

<a id="sym-140323"></a>

## UE::MultiUserServer::FClientBrowserModel::AddClientAdminEndpoint

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Models/ClientBrowserModel.h, строка 71 · prototype

```
void UE::MultiUserServer::FClientBrowserModel::AddClientAdminEndpoint(const FConcertEndpointContext & Context)
```

[Разбор связанной реализации](symbols-0141.md#sym-140301)

<a id="sym-140324"></a>

## UE::MultiUserServer::FClientBrowserModel::RemoveClientAdminEndpoint

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Models/ClientBrowserModel.h, строка 72 · prototype

```
void UE::MultiUserServer::FClientBrowserModel::RemoveClientAdminEndpoint(const FConcertEndpointContext & Context)
```

[Разбор связанной реализации](symbols-0141.md#sym-140303)

<a id="sym-140325"></a>

## UE::MultiUserServer::Private::GetMessagingStatistics

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Models/ClientNetworkStatisticsModel.cpp, строка 11 · function

```
INetworkMessagingExtension * UE::MultiUserServer::Private::GetMessagingStatistics()
```

AST с фрагментами · строки 11–38

```
13 Объявляет — IModularFeatures& ModularFeatures = IModularFeatures::Get();
14 Если (IsInGameThread())
16   Если (ModularFeatures.IsModularFeatureAvailable(INetworkMessagingExtension::ModularFeatureName))
18     Возвращает &ModularFeatures.GetModularFeature<INetworkMessagingExtension>(INetworkMessagingExtension::ModularFeatureName)
21 Иначе
23   Вызывает ModularFeatures.LockModularFeatureList()
24   Операция — ON_SCOPE_EXIT { ModularFeatures.UnlockModularFeatureList(); }
29   Если (ModularFeatures.IsModularFeatureAvailable(INetworkMessagingExtension::ModularFeatureName))
31     Возвращает &ModularFeatures.GetModularFeature<INetworkMessagingExtension>(INetworkMessagingExtension::ModularFeatureName)
36 Вызывает ensureMsgf(false, TEXT("Feature %s is unavailable"), *INetworkMessagingExtension::ModularFeatureName.ToString())
37 Возвращает nullptr
```

<a id="sym-140326"></a>

## UE::MultiUserServer::FClientNetworkStatisticsModel::GetLatestNetworkStatistics

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Models/ClientNetworkStatisticsModel.cpp, строка 41 · function

```
TOptional<FMessageTransportStatistics> UE::MultiUserServer::FClientNetworkStatisticsModel::GetLatestNetworkStatistics(const FMessageAddress & ClientAddress) const
```

Границы Ctags · строки 41–49

```
43 Если (INetworkMessagingExtension* Statistics = Private::GetMessagingStatistics())
45   Объявляет — const FGuid NodeId = Statistics->GetNodeIdFromAddress(ClientAddress);
46   Возвращает NodeId.IsValid() ? Statistics->GetLatestNetworkStatistics(NodeId) : TOptional<FMessageTransportStatistics>()
48 Возвращает {}
```

<a id="sym-140327"></a>

## UE::MultiUserServer::FClientNetworkStatisticsModel::IsOnline

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Models/ClientNetworkStatisticsModel.cpp, строка 51 · function

```
bool UE::MultiUserServer::FClientNetworkStatisticsModel::IsOnline(const FMessageAddress & ClientAddress) const
```

Границы Ctags · строки 51–55

```
53 Объявляет — INetworkMessagingExtension* Statistics = Private::GetMessagingStatistics();
54 Возвращает Statistics && Statistics->GetNodeIdFromAddress(ClientAddress).IsValid()
```

<a id="sym-140328"></a>

## UE::MultiUserServer::FClientNetworkStatisticsModel::GetLatestNetworkStatistics

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Models/ClientNetworkStatisticsModel.h, строка 16 · prototype

```
TOptional<FMessageTransportStatistics> UE::MultiUserServer::FClientNetworkStatisticsModel::GetLatestNetworkStatistics(const FMessageAddress & ClientAddress) const
```

[Разбор связанной реализации](symbols-0141.md#sym-140326)

Комментарий исходника

```
~ Begin IClientNetworkStatisticsModel Interface
```

<a id="sym-140329"></a>

## UE::MultiUserServer::FClientNetworkStatisticsModel::IsOnline

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Models/ClientNetworkStatisticsModel.h, строка 17 · prototype

```
bool UE::MultiUserServer::FClientNetworkStatisticsModel::IsOnline(const FMessageAddress & ClientAddress) const
```

[Разбор связанной реализации](symbols-0141.md#sym-140327)

<a id="sym-140330"></a>

## UE::MultiUserServer::IClientBrowserModel::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Models/IClientBrowserModel.h, строка 28 · prototype

```
UE::MultiUserServer::IClientBrowserModel::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnClientListChanged,TSharedPtr<FClientBrowserItem>,EClientUpdateType)
```

Явное объявление · строки 28–28

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnClientListChanged,TSharedPtr<FClientBrowserItem>,EClientUpdateType). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-140331"></a>

## UE::MultiUserServer::IClientBrowserModel::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Models/IClientBrowserModel.h, строка 29 · prototype

```
UE::MultiUserServer::IClientBrowserModel::DECLARE_MULTICAST_DELEGATE_OneParam(FOnSessionListChanged,const FGuid &)
```

Явное объявление · строки 29–29

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSessionListChanged,const FGuid &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-140332"></a>

## UE::MultiUserServer::IClientBrowserModel::GetSessions

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Models/IClientBrowserModel.h, строка 32 · prototype

```
TSet<FGuid> UE::MultiUserServer::IClientBrowserModel::GetSessions() const
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-140333"></a>

## UE::MultiUserServer::IClientBrowserModel::GetSessionInfo

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Models/IClientBrowserModel.h, строка 34 · prototype

```
TOptional<FConcertSessionInfo> UE::MultiUserServer::IClientBrowserModel::GetSessionInfo(const FGuid & SessionID) const
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-140334"></a>

## UE::MultiUserServer::IClientBrowserModel::GetItems

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Models/IClientBrowserModel.h, строка 36 · prototype

```
const TArray<TSharedPtr<FClientBrowserItem>> & UE::MultiUserServer::IClientBrowserModel::GetItems() const
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-140335"></a>

## UE::MultiUserServer::IClientBrowserModel::SetKeepClientsAfterDisconnect

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Models/IClientBrowserModel.h, строка 38 · prototype

```
void UE::MultiUserServer::IClientBrowserModel::SetKeepClientsAfterDisconnect(bool bNewValue)
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-140336"></a>

## UE::MultiUserServer::IClientBrowserModel::ShouldKeepClientsAfterDisconnect

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Models/IClientBrowserModel.h, строка 39 · prototype

```
bool UE::MultiUserServer::IClientBrowserModel::ShouldKeepClientsAfterDisconnect() const
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-140337"></a>

## UE::MultiUserServer::IClientBrowserModel::OnClientListChanged

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Models/IClientBrowserModel.h, строка 42 · prototype

```
FOnClientListChanged & UE::MultiUserServer::IClientBrowserModel::OnClientListChanged()
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-140338"></a>

## UE::MultiUserServer::IClientBrowserModel::OnSessionCreated

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Models/IClientBrowserModel.h, строка 44 · prototype

```
FOnSessionListChanged & UE::MultiUserServer::IClientBrowserModel::OnSessionCreated()
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-140339"></a>

## UE::MultiUserServer::IClientBrowserModel::OnSessionDestroyed

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Models/IClientBrowserModel.h, строка 45 · prototype

```
FOnSessionListChanged & UE::MultiUserServer::IClientBrowserModel::OnSessionDestroyed()
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-140340"></a>

## UE::MultiUserServer::IClientBrowserModel::~IClientBrowserModel

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Models/IClientBrowserModel.h, строка 47 · prototype

```
UE::MultiUserServer::IClientBrowserModel::~IClientBrowserModel()
```

Явное объявление · строки 47–47

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-140341"></a>

## UE::MultiUserServer::NetworkStatistics::FormatIPv4AsString

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Models/IClientNetworkStatisticsModel.cpp, строка 10 · function

```
FString UE::MultiUserServer::NetworkStatistics::FormatIPv4AsString(const TOptional<FMessageTransportStatistics> & Stats)
```

AST · строки 10–21

```
12 Объявляет — const FString Fallback(TEXT("No IP available"));
13 Если (Stats)
15   Объявляет — const FString DisplayString = Stats->IPv4AsString.IsEmpty() ? Fallback : Stats->IPv4AsString;
18   Возвращает DisplayString
20 Возвращает Fallback
```

<a id="sym-140342"></a>

## UE::MultiUserServer::NetworkStatistics::FormatTotalBytesSent

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Models/IClientNetworkStatisticsModel.cpp, строка 23 · function

```
FString UE::MultiUserServer::NetworkStatistics::FormatTotalBytesSent(const FMessageTransportStatistics & Stats)
```

AST · строки 23–27

```
25 Объявляет — const FNumericUnit<uint64> Unit = FUnitConversion::QuantizeUnitsToBestFit(Stats.TotalBytesSent, EUnit::Bytes);
26 Возвращает FString::Printf(TEXT("%lld %s"), Unit.Value, FUnitConversion::GetUnitDisplayString(Unit.Units))
```

<a id="sym-140343"></a>

## UE::MultiUserServer::NetworkStatistics::FormatTotalBytesReceived

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Models/IClientNetworkStatisticsModel.cpp, строка 29 · function

```
FString UE::MultiUserServer::NetworkStatistics::FormatTotalBytesReceived(const FMessageTransportStatistics & Stats)
```

AST · строки 29–33

```
31 Объявляет — const FNumericUnit<uint64> Unit = FUnitConversion::QuantizeUnitsToBestFit(Stats.TotalBytesReceived, EUnit::Bytes);
32 Возвращает FString::Printf(TEXT("%lld %s"), Unit.Value, FUnitConversion::GetUnitDisplayString(Unit.Units))
```

<a id="sym-140344"></a>

## UE::MultiUserServer::NetworkStatistics::FormatAverageRTT

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Models/IClientNetworkStatisticsModel.cpp, строка 35 · function

```
FString UE::MultiUserServer::NetworkStatistics::FormatAverageRTT(const FMessageTransportStatistics & Stats)
```

AST · строки 35–39

```
37 Объявляет — const FNumericUnit<uint64> Unit = FUnitConversion::QuantizeUnitsToBestFit(static_cast<uint64>(Stats.AverageRTT.GetTotalMilliseconds()), EUnit::Milliseconds);
38 Возвращает FString::Printf(TEXT("%lld %s"), Unit.Value, FUnitConversion::GetUnitDisplayString(Unit.Units))
38 Операция — ;
```

<a id="sym-140345"></a>

## UE::MultiUserServer::NetworkStatistics::FormatBytesInflight

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Models/IClientNetworkStatisticsModel.cpp, строка 41 · function

```
FString UE::MultiUserServer::NetworkStatistics::FormatBytesInflight(const FMessageTransportStatistics & Stats)
```

AST · строки 41–45

```
43 Объявляет — const FNumericUnit<uint64> Unit = FUnitConversion::QuantizeUnitsToBestFit(Stats.BytesInflight, EUnit::Bytes);
44 Возвращает FString::Printf(TEXT("%lld %s"), Unit.Value, FUnitConversion::GetUnitDisplayString(Unit.Units))
```

<a id="sym-140346"></a>

## UE::MultiUserServer::NetworkStatistics::FormatWindowSize

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Models/IClientNetworkStatisticsModel.cpp, строка 47 · function

```
FString UE::MultiUserServer::NetworkStatistics::FormatWindowSize(const FMessageTransportStatistics & Stats)
```

AST · строки 47–50

```
49 Возвращает FString::Printf(TEXT("%d"), Stats.WindowSize)
```

<a id="sym-140347"></a>

## UE::MultiUserServer::NetworkStatistics::FormatTotalBytesLost

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Models/IClientNetworkStatisticsModel.cpp, строка 52 · function

```
FString UE::MultiUserServer::NetworkStatistics::FormatTotalBytesLost(const FMessageTransportStatistics & Stats)
```

AST · строки 52–56

```
54 Объявляет — const FNumericUnit<uint64> Unit = FUnitConversion::QuantizeUnitsToBestFit(Stats.TotalBytesLost, EUnit::Bytes);
55 Возвращает FString::Printf(TEXT("%lld %s"), Unit.Value, FUnitConversion::GetUnitDisplayString(Unit.Units))
```

<a id="sym-140348"></a>

## UE::MultiUserServer::IClientNetworkStatisticsModel::GetLatestNetworkStatistics

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Models/IClientNetworkStatisticsModel.h, строка 22 · prototype

```
TOptional<FMessageTransportStatistics> UE::MultiUserServer::IClientNetworkStatisticsModel::GetLatestNetworkStatistics(const FMessageAddress & ClientAddress) const
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-140349"></a>

## UE::MultiUserServer::IClientNetworkStatisticsModel::IsOnline

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Models/IClientNetworkStatisticsModel.h, строка 24 · prototype

```
bool UE::MultiUserServer::IClientNetworkStatisticsModel::IsOnline(const FMessageAddress & ClientAddress) const
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-140350"></a>

## UE::MultiUserServer::IClientNetworkStatisticsModel::~IClientNetworkStatisticsModel

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Models/IClientNetworkStatisticsModel.h, строка 26 · prototype

```
UE::MultiUserServer::IClientNetworkStatisticsModel::~IClientNetworkStatisticsModel()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-140351"></a>

## UE::MultiUserServer::NetworkStatistics::FormatIPv4AsString

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Models/IClientNetworkStatisticsModel.h, строка 32 · prototype

```
FString UE::MultiUserServer::NetworkStatistics::FormatIPv4AsString(const TOptional<FMessageTransportStatistics> & Stats)
```

[Разбор связанной реализации](symbols-0141.md#sym-140341)

<a id="sym-140352"></a>

## UE::MultiUserServer::NetworkStatistics::FormatTotalBytesSent

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Models/IClientNetworkStatisticsModel.h, строка 34 · prototype

```
FString UE::MultiUserServer::NetworkStatistics::FormatTotalBytesSent(const FMessageTransportStatistics & Stats)
```

[Разбор связанной реализации](symbols-0141.md#sym-140342)

<a id="sym-140353"></a>

## UE::MultiUserServer::NetworkStatistics::FormatTotalBytesReceived

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Models/IClientNetworkStatisticsModel.h, строка 35 · prototype

```
FString UE::MultiUserServer::NetworkStatistics::FormatTotalBytesReceived(const FMessageTransportStatistics & Stats)
```

[Разбор связанной реализации](symbols-0141.md#sym-140343)

<a id="sym-140354"></a>

## UE::MultiUserServer::NetworkStatistics::FormatAverageRTT

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Models/IClientNetworkStatisticsModel.h, строка 36 · prototype

```
FString UE::MultiUserServer::NetworkStatistics::FormatAverageRTT(const FMessageTransportStatistics & Stats)
```

[Разбор связанной реализации](symbols-0141.md#sym-140344)

<a id="sym-140355"></a>

## UE::MultiUserServer::NetworkStatistics::FormatBytesInflight

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Models/IClientNetworkStatisticsModel.h, строка 37 · prototype

```
FString UE::MultiUserServer::NetworkStatistics::FormatBytesInflight(const FMessageTransportStatistics & Stats)
```

[Разбор связанной реализации](symbols-0141.md#sym-140345)

<a id="sym-140356"></a>

## UE::MultiUserServer::NetworkStatistics::FormatWindowSize

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Models/IClientNetworkStatisticsModel.h, строка 38 · prototype

```
FString UE::MultiUserServer::NetworkStatistics::FormatWindowSize(const FMessageTransportStatistics & Stats)
```

[Разбор связанной реализации](symbols-0141.md#sym-140346)

<a id="sym-140357"></a>

## UE::MultiUserServer::NetworkStatistics::FormatTotalBytesLost

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Models/IClientNetworkStatisticsModel.h, строка 39 · prototype

```
FString UE::MultiUserServer::NetworkStatistics::FormatTotalBytesLost(const FMessageTransportStatistics & Stats)
```

[Разбор связанной реализации](symbols-0141.md#sym-140347)

<a id="sym-140358"></a>

## UE::MultiUserServer::DECLARE_MULTICAST_DELEGATE

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Models/ITransferStatisticsModel.h, строка 23 · prototype

```
UE::MultiUserServer::DECLARE_MULTICAST_DELEGATE(FOnTransferTimelineUpdated)
```

Явное объявление · строки 23–23

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnTransferTimelineUpdated). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-140359"></a>

## UE::MultiUserServer::DECLARE_MULTICAST_DELEGATE

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Models/ITransferStatisticsModel.h, строка 24 · prototype

```
UE::MultiUserServer::DECLARE_MULTICAST_DELEGATE(FOnTransferGroupsUpdated)
```

Явное объявление · строки 24–24

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnTransferGroupsUpdated). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-140360"></a>

## UE::MultiUserServer::FConcertTransferSamplePoint::FConcertTransferSamplePoint

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Models/ITransferStatisticsModel.h, строка 34 · prototype

```
UE::MultiUserServer::FConcertTransferSamplePoint::FConcertTransferSamplePoint()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-140361"></a>

## UE::MultiUserServer::FConcertTransferSamplePoint::FConcertTransferSamplePoint

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Models/ITransferStatisticsModel.h, строка 35 · function

```
UE::MultiUserServer::FConcertTransferSamplePoint::FConcertTransferSamplePoint(const FDateTime & Time,uint64 BytesTransferred=0)
```

AST · строки 35–38

```
36 Инициализирует — : LocalTime(Time) , BytesTransferred(BytesTransferred)
38 Пустое тело функции.
```

<a id="sym-140362"></a>

## UE::MultiUserServer::ITransferStatisticsModel::GetTransferStatTimeline

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Models/ITransferStatisticsModel.h, строка 47 · prototype

```
const TArray<FConcertTransferSamplePoint> & UE::MultiUserServer::ITransferStatisticsModel::GetTransferStatTimeline(EConcertTransferStatistic StatisticType) const
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-140363"></a>

## UE::MultiUserServer::ITransferStatisticsModel::GetOutboundTransferStatsGroupedById

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Models/ITransferStatisticsModel.h, строка 49 · prototype

```
const TArray<TSharedPtr<FOutboundTransferStatistics>> & UE::MultiUserServer::ITransferStatisticsModel::GetOutboundTransferStatsGroupedById() const
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-140364"></a>

## UE::MultiUserServer::ITransferStatisticsModel::GetInboundTransferStatsGroupedById

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Models/ITransferStatisticsModel.h, строка 51 · prototype

```
const TArray<TSharedPtr<FInboundTransferStatistics>> & UE::MultiUserServer::ITransferStatisticsModel::GetInboundTransferStatsGroupedById() const
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-140365"></a>

## UE::MultiUserServer::ITransferStatisticsModel::OnTransferTimelineUpdated

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Models/ITransferStatisticsModel.h, строка 54 · prototype

```
FOnTransferTimelineUpdated & UE::MultiUserServer::ITransferStatisticsModel::OnTransferTimelineUpdated(EConcertTransferStatistic StatisticType)
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-140366"></a>

## UE::MultiUserServer::ITransferStatisticsModel::OnOutboundTransferGroupsUpdated

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Models/ITransferStatisticsModel.h, строка 56 · prototype

```
FOnTransferGroupsUpdated & UE::MultiUserServer::ITransferStatisticsModel::OnOutboundTransferGroupsUpdated()
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-140367"></a>

## UE::MultiUserServer::ITransferStatisticsModel::OnInboundTransferGroupsUpdated

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Models/ITransferStatisticsModel.h, строка 58 · prototype

```
FOnTransferGroupsUpdated & UE::MultiUserServer::ITransferStatisticsModel::OnInboundTransferGroupsUpdated()
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-140368"></a>

## UE::MultiUserServer::ITransferStatisticsModel::~ITransferStatisticsModel

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Models/ITransferStatisticsModel.h, строка 60 · prototype

```
UE::MultiUserServer::ITransferStatisticsModel::~ITransferStatisticsModel()
```

Явное объявление · строки 60–60

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-140369"></a>

## UE::MultiUserServer::Private::ClientTransferStatisticsModel::GetMessagingStatistics

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Models/Transfer/ClientTransferStatisticsModel.cpp, строка 13 · function

```
INetworkMessagingExtension * UE::MultiUserServer::Private::ClientTransferStatisticsModel::GetMessagingStatistics()
```

AST с фрагментами · строки 13–39

```
15 Объявляет — IModularFeatures& ModularFeatures = IModularFeatures::Get();
16 Если (IsInGameThread())
18   Если (ModularFeatures.IsModularFeatureAvailable(INetworkMessagingExtension::ModularFeatureName))
20     Возвращает &ModularFeatures.GetModularFeature<INetworkMessagingExtension>(INetworkMessagingExtension::ModularFeatureName)
23 Иначе
25   Вызывает ModularFeatures.LockModularFeatureList()
26   Операция — ON_SCOPE_EXIT { ModularFeatures.UnlockModularFeatureList(); }
31   Если (ModularFeatures.IsModularFeatureAvailable(INetworkMessagingExtension::ModularFeatureName))
33     Возвращает &ModularFeatures.GetModularFeature<INetworkMessagingExtension>(INetworkMessagingExtension::ModularFeatureName)
37 Вызывает ensureMsgf(false, TEXT("Feature %s is unavailable"), *INetworkMessagingExtension::ModularFeatureName.ToString())
38 Возвращает nullptr
```

<a id="sym-140370"></a>

## UE::MultiUserServer::FClientTransferStatisticsModel::FClientTransferStatisticsModel

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Models/Transfer/ClientTransferStatisticsModel.cpp, строка 42 · function

```
UE::MultiUserServer::FClientTransferStatisticsModel::FClientTransferStatisticsModel(const FMessageAddress & ClientAddress)
```

AST · строки 42–47

```
43 Инициализирует — : FTransferStatisticsModelBase( TClientTransferStatTracker<FOutboundTransferStatistics>::FShouldInclude::CreateStatic(&FClientTransferStatisticsModel::ShouldIncludeOutboundStat, ClientAddress), TClientTransferStatTracker<FInboundTransferStatistics>::FShouldInclude::CreateStatic(&FClientTransferStatisticsModel::ShouldIncludeInboundStat, ClientAddress) )
47 Пустое тело функции.
```

<a id="sym-140371"></a>

## UE::MultiUserServer::FClientTransferStatisticsModel::ShouldIncludeOutboundStat

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Models/Transfer/ClientTransferStatisticsModel.cpp, строка 49 · function

```
bool UE::MultiUserServer::FClientTransferStatisticsModel::ShouldIncludeOutboundStat(const FOutboundTransferStatistics & Item,const FMessageAddress ClientAddress)
```

AST · строки 49–57

```
51 Если (const INetworkMessagingExtension* Statistics = Private::ClientTransferStatisticsModel::GetMessagingStatistics())
53   Объявляет — const FGuid ClientNodeId = Statistics->GetNodeIdFromAddress(ClientAddress);
54   Возвращает ClientNodeId == Item.DestinationId
56 Возвращает false
```

<a id="sym-140372"></a>

## UE::MultiUserServer::FClientTransferStatisticsModel::ShouldIncludeInboundStat

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Models/Transfer/ClientTransferStatisticsModel.cpp, строка 59 · function

```
bool UE::MultiUserServer::FClientTransferStatisticsModel::ShouldIncludeInboundStat(const FInboundTransferStatistics & Item,const FMessageAddress ClientAddress)
```

AST · строки 59–67

```
61 Если (const INetworkMessagingExtension* Statistics = Private::ClientTransferStatisticsModel::GetMessagingStatistics())
63   Объявляет — const FGuid ClientNodeId = Statistics->GetNodeIdFromAddress(ClientAddress);
64   Возвращает ClientNodeId == Item.OriginId
66 Возвращает false
```

<a id="sym-140373"></a>

## UE::MultiUserServer::FClientTransferStatisticsModel::FClientTransferStatisticsModel

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Models/Transfer/ClientTransferStatisticsModel.h, строка 14 · prototype

```
UE::MultiUserServer::FClientTransferStatisticsModel::FClientTransferStatisticsModel(const FMessageAddress & ClientAddress)
```

[Разбор связанной реализации](symbols-0141.md#sym-140370)

<a id="sym-140374"></a>

## UE::MultiUserServer::FClientTransferStatisticsModel::ShouldIncludeOutboundStat

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Models/Transfer/ClientTransferStatisticsModel.h, строка 18 · prototype

```
bool UE::MultiUserServer::FClientTransferStatisticsModel::ShouldIncludeOutboundStat(const FOutboundTransferStatistics & Item,const FMessageAddress ClientAddress)
```

[Разбор связанной реализации](symbols-0141.md#sym-140371)

<a id="sym-140375"></a>

## UE::MultiUserServer::FClientTransferStatisticsModel::ShouldIncludeInboundStat

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Models/Transfer/ClientTransferStatisticsModel.h, строка 19 · prototype

```
bool UE::MultiUserServer::FClientTransferStatisticsModel::ShouldIncludeInboundStat(const FInboundTransferStatistics & Item,const FMessageAddress ClientAddress)
```

[Разбор связанной реализации](symbols-0141.md#sym-140372)

<a id="sym-140376"></a>

## UE::MultiUserServer::FServerTransferStatisticsModel::__anon5f2f975f0102

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Models/Transfer/ServerTransferStatisticsModel.h, строка 16 · function

```
UE::MultiUserServer::FServerTransferStatisticsModel::__anon5f2f975f0102(const auto&)
```

Лямбда AST · строки 16–16

```
16 Захват лямбды — []
16 Возвращает true
```

<a id="sym-140377"></a>

## UE::MultiUserServer::FServerTransferStatisticsModel::__anon5f2f975f0202

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Models/Transfer/ServerTransferStatisticsModel.h, строка 17 · function

```
UE::MultiUserServer::FServerTransferStatisticsModel::__anon5f2f975f0202(const auto& )
```

Лямбда AST · строки 17–17

```
17 Захват лямбды — []
17 Возвращает true
```

<a id="sym-140378"></a>

## UE::MultiUserServer::FServerTransferStatisticsModel::FServerTransferStatisticsModel

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Models/Transfer/ServerTransferStatisticsModel.h, строка 13 · function

```
UE::MultiUserServer::FServerTransferStatisticsModel::FServerTransferStatisticsModel()
```

AST · строки 13–19

```
14 Инициализирует — : FTransferStatisticsModelBase( TClientTransferStatTracker<FOutboundTransferStatistics>::FShouldInclude::CreateLambda([](const auto&){ return true; }), TClientTransferStatTracker<FInboundTransferStatistics>::FShouldInclude::CreateLambda([](const auto& ){ return true; }) )
19 Пустое тело функции.
```

<a id="sym-140379"></a>

## UE::MultiUserServer::Private::TransferStatisticsModel::GetMessagingStatistics

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Models/Transfer/TransferStatisticsModel.cpp, строка 12 · function

```
INetworkMessagingExtension * UE::MultiUserServer::Private::TransferStatisticsModel::GetMessagingStatistics()
```

AST с фрагментами · строки 12–38

```
14 Объявляет — IModularFeatures& ModularFeatures = IModularFeatures::Get();
15 Если (IsInGameThread())
17   Если (ModularFeatures.IsModularFeatureAvailable(INetworkMessagingExtension::ModularFeatureName))
19     Возвращает &ModularFeatures.GetModularFeature<INetworkMessagingExtension>(INetworkMessagingExtension::ModularFeatureName)
22 Иначе
24   Вызывает ModularFeatures.LockModularFeatureList()
25   Операция — ON_SCOPE_EXIT { ModularFeatures.UnlockModularFeatureList(); }
30   Если (ModularFeatures.IsModularFeatureAvailable(INetworkMessagingExtension::ModularFeatureName))
32     Возвращает &ModularFeatures.GetModularFeature<INetworkMessagingExtension>(INetworkMessagingExtension::ModularFeatureName)
36 Вызывает ensureMsgf(false, TEXT("Feature %s is unavailable"), *INetworkMessagingExtension::ModularFeatureName.ToString())
37 Возвращает nullptr
```

<a id="sym-140380"></a>

## UE::MultiUserServer::Private::TransferStatisticsModel::MakeOutbound

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Models/Transfer/TransferStatisticsModel.cpp, строка 40 · function

```
TSharedRef<TClientTransferStatTracker<FOutboundTransferStatistics>> UE::MultiUserServer::Private::TransferStatisticsModel::MakeOutbound(TClientTransferStatTracker<FOutboundTransferStatistics>::FShouldInclude ShouldIncludeOutboundFunc)
```

AST · строки 40–51

```
42 Возвращает MakeShared<TClientTransferStatTracker<FOutboundTransferStatistics>>( MoveTemp(ShouldIncludeOutboundFunc), TClientTransferStatTracker<FOutboundTransferStatistics>::FStatGetter::CreateLambda( [](const FOutboundTransferStatistics& Stats) { return Stats.BytesSent; } ) )
```

<a id="sym-140381"></a>

## UE::MultiUserServer::Private::TransferStatisticsModel::MakeOutbound::__anonc347e8a30102

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Models/Transfer/TransferStatisticsModel.cpp, строка 46 · function

```
UE::MultiUserServer::Private::TransferStatisticsModel::MakeOutbound::__anonc347e8a30102(const FOutboundTransferStatistics& Stats)
```

Лямбда AST · строки 46–48

```
45 Захват лямбды — []
47 Возвращает Stats.BytesSent
```

<a id="sym-140382"></a>

## UE::MultiUserServer::Private::TransferStatisticsModel::MakeInbound

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Models/Transfer/TransferStatisticsModel.cpp, строка 53 · function

```
TSharedRef<TClientTransferStatTracker<FInboundTransferStatistics>> UE::MultiUserServer::Private::TransferStatisticsModel::MakeInbound(TClientTransferStatTracker<FInboundTransferStatistics>::FShouldInclude ShouldIncludeInboundFunc)
```

AST · строки 53–64

```
55 Возвращает MakeShared<TClientTransferStatTracker<FInboundTransferStatistics>>( MoveTemp(ShouldIncludeInboundFunc), TClientTransferStatTracker<FInboundTransferStatistics>::FStatGetter::CreateLambda( [](const FInboundTransferStatistics& Stats) { return Stats.BytesReceived; } ) )
```

<a id="sym-140383"></a>

## UE::MultiUserServer::Private::TransferStatisticsModel::MakeInbound::__anonc347e8a30202

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Models/Transfer/TransferStatisticsModel.cpp, строка 59 · function

```
UE::MultiUserServer::Private::TransferStatisticsModel::MakeInbound::__anonc347e8a30202(const FInboundTransferStatistics& Stats)
```

Лямбда AST · строки 59–61

```
58 Захват лямбды — []
60 Возвращает Stats.BytesReceived
```

<a id="sym-140384"></a>

## UE::MultiUserServer::FTransferStatisticsModelBase::FTransferStatisticsModelBase

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Models/Transfer/TransferStatisticsModel.cpp, строка 67 · function

```
UE::MultiUserServer::FTransferStatisticsModelBase::FTransferStatisticsModelBase(TClientTransferStatTracker<FOutboundTransferStatistics>::FShouldInclude ShouldIncludeOutboundFunc,TClientTransferStatTracker<FInboundTransferStatistics>::FShouldInclude ShouldIncludeInboundFunc)
```

AST · строки 67–80

```
70 Инициализирует — : OutboundStatTracker(Private::TransferStatisticsModel::MakeOutbound(MoveTemp(ShouldIncludeOutboundFunc))) , InboundStatTracker(Private::TransferStatisticsModel::MakeInbound(MoveTemp(ShouldIncludeInboundFunc)))
73 Если (INetworkMessagingExtension* Statistics = Private::TransferStatisticsModel::GetMessagingStatistics())
75   Вызывает Statistics->OnOutboundTransferUpdatedFromThread().AddSP(OutboundStatTracker, &TClientTransferStatTracker<FOutboundTransferStatistics>::OnTransferUpdatedFromThread)
76   Вызывает Statistics->OnInboundTransferUpdatedFromThread().AddSP(InboundStatTracker, &TClientTransferStatTracker<FInboundTransferStatistics>::OnTransferUpdatedFromThread)
77   Записывает в InboundTickHandle значение FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateSP(OutboundStatTracker, &TClientTransferStatTracker<FOutboundTransferStatistics>::Tick))
78   Записывает в OutboundTickHandle значение FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateSP(InboundStatTracker, &TClientTransferStatTracker<FInboundTransferStatistics>::Tick))
```

<a id="sym-140385"></a>

## UE::MultiUserServer::FTransferStatisticsModelBase::~FTransferStatisticsModelBase

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Models/Transfer/TransferStatisticsModel.cpp, строка 82 · function

```
UE::MultiUserServer::FTransferStatisticsModelBase::~FTransferStatisticsModelBase()
```

AST · строки 82–92

```
84 Если (INetworkMessagingExtension* Statistics = Private::TransferStatisticsModel::GetMessagingStatistics())
86   Вызывает Statistics->OnOutboundTransferUpdatedFromThread().RemoveAll(&OutboundStatTracker)
87   Вызывает Statistics->OnInboundTransferUpdatedFromThread().RemoveAll(&InboundStatTracker)
90 Вызывает FTSTicker::RemoveTicker(InboundTickHandle)
91 Вызывает FTSTicker::RemoveTicker(OutboundTickHandle)
```

<a id="sym-140386"></a>

## UE::MultiUserServer::FTransferStatisticsModelBase::GetTransferStatTimeline

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Models/Transfer/TransferStatisticsModel.cpp, строка 94 · function

```
const TArray<FConcertTransferSamplePoint> & UE::MultiUserServer::FTransferStatisticsModelBase::GetTransferStatTimeline(EConcertTransferStatistic StatisticType) const
```

Границы Ctags · строки 94–105

```
96 Выбор ветви — switch (StatisticType)
98   Ветка EConcertTransferStatistic::SentToClient
98     Возвращает OutboundStatTracker->GetTransferStatisticsTimeline()
99   Ветка EConcertTransferStatistic::ReceivedFromClient
99     Возвращает InboundStatTracker->GetTransferStatisticsTimeline()
99     Операция — ;
100   Ветка EConcertTransferStatistic::Count
101   Ветка default
102     Вызывает checkNoEntry()
103     Возвращает OutboundStatTracker->GetTransferStatisticsTimeline()
```

<a id="sym-140387"></a>

## UE::MultiUserServer::FTransferStatisticsModelBase::OnTransferTimelineUpdated

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Models/Transfer/TransferStatisticsModel.cpp, строка 107 · function

```
FOnTransferTimelineUpdated & UE::MultiUserServer::FTransferStatisticsModelBase::OnTransferTimelineUpdated(EConcertTransferStatistic StatisticType)
```

Границы Ctags · строки 107–118

```
109 Выбор ветви — switch (StatisticType)
111   Ветка EConcertTransferStatistic::SentToClient
111     Возвращает OutboundStatTracker->GetOnTimelineUpdatedDelegates()
112   Ветка EConcertTransferStatistic::ReceivedFromClient
112     Возвращает InboundStatTracker->GetOnTimelineUpdatedDelegates()
112     Операция — ;
113   Ветка EConcertTransferStatistic::Count
114   Ветка default
115     Вызывает checkNoEntry()
116     Возвращает OutboundStatTracker->GetOnTimelineUpdatedDelegates()
```

<a id="sym-140388"></a>

## UE::MultiUserServer::TClientTransferStatTracker::TStatItem::TStatItem

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Models/Transfer/TransferStatisticsModel.h, строка 25 · function

```
UE::MultiUserServer::TClientTransferStatTracker::TStatItem::TStatItem(const FDateTime & LocalTime,TStatBase Data)
```

AST · строки 25–28

```
26 Инициализирует — : TStatBase(Data) , LocalTime(LocalTime)
28 Пустое тело функции.
```

<a id="sym-140389"></a>

## UE::MultiUserServer::TClientTransferStatTracker::DECLARE_DELEGATE_RetVal_OneParam

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Models/Transfer/TransferStatisticsModel.h, строка 35 · prototype

```
UE::MultiUserServer::TClientTransferStatTracker::DECLARE_DELEGATE_RetVal_OneParam(bool,FShouldInclude,const TStatBase &)
```

Явное объявление · строки 35–35

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FShouldInclude,const TStatBase &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-140390"></a>

## UE::MultiUserServer::TClientTransferStatTracker::DECLARE_DELEGATE_RetVal_OneParam

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Models/Transfer/TransferStatisticsModel.h, строка 36 · prototype

```
UE::MultiUserServer::TClientTransferStatTracker::DECLARE_DELEGATE_RetVal_OneParam(uint64,FStatGetter,const TStatBase &)
```

Явное объявление · строки 36–36

```
Объявляет одноадресный делегат. Аргументы объявления — (uint64,FStatGetter,const TStatBase &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-140391"></a>

## UE::MultiUserServer::TClientTransferStatTracker::TClientTransferStatTracker

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Models/Transfer/TransferStatisticsModel.h, строка 38 · function

```
UE::MultiUserServer::TClientTransferStatTracker::TClientTransferStatTracker(FShouldInclude ShouldIncludeFunc,FStatGetter StatGetterFunc)
```

AST · строки 38–41

```
39 Инициализирует — : ShouldIncludeFunc(MoveTemp(ShouldIncludeFunc)) , StatGetterFunc(MoveTemp(StatGetterFunc))
41 Пустое тело функции.
```

<a id="sym-140392"></a>

## UE::MultiUserServer::TClientTransferStatTracker::OnTransferUpdatedFromThread

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Models/Transfer/TransferStatisticsModel.h, строка 43 · function

```
void UE::MultiUserServer::TClientTransferStatTracker::OnTransferUpdatedFromThread(TStatBase TransferStatistics)
```

AST · строки 43–49

```
45 Если (ShouldIncludeFunc.Execute(TransferStatistics))
47   Вызывает AsyncStatQueue.Enqueue(TStatItem{ FDateTime::Now(), TransferStatistics })
```

<a id="sym-140393"></a>

## UE::MultiUserServer::TClientTransferStatTracker::Tick

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Models/Transfer/TransferStatisticsModel.h, строка 51 · function

```
bool UE::MultiUserServer::TClientTransferStatTracker::Tick(float DeltaTime)
```

AST · строки 51–74

```
53 Объявляет — const bool bRemovedOldStats = RemoveOldStatTimelines();
54 Объявляет — const bool bRemovedAnyGroups = RemoveOldGroupedStats();
55 Объявляет — const bool bUpdatedAnyTimeline = !AsyncStatQueue.IsEmpty();
57 Объявляет — const FDateTime Now = FDateTime::Now();
58 Объявляет — FConcertTransferSamplePoint SamplingThisTick{ Now };
59 Цикл с условием — while (const TOptional<TStatItem> TransferStatistics = AsyncStatQueue.Dequeue())
61   Вызывает UpdateStatTimeline(TransferStatistics.GetValue(), SamplingThisTick)
62   Вызывает UpdateGroupedStats(TransferStatistics.GetValue())
65 Если (bRemovedOldStats || bUpdatedAnyTimeline || bRemovedAnyGroups)
67   Вызывает TransferStatisticsTimeline.Add(SamplingThisTick)
68   Вызывает OnTimelineUpdatedDelegates.Broadcast()
70   Вызывает OnGroupsUpdatedDelegate.Broadcast()
73 Возвращает true
```

<a id="sym-140394"></a>

## UE::MultiUserServer::TClientTransferStatTracker::GetOnTimelineUpdatedDelegates

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Models/Transfer/TransferStatisticsModel.h, строка 76 · function

```
FOnTransferTimelineUpdated & UE::MultiUserServer::TClientTransferStatTracker::GetOnTimelineUpdatedDelegates()
```

Границы Ctags · строки 76–76

```
76 Возвращает OnTimelineUpdatedDelegates
```

<a id="sym-140395"></a>

## UE::MultiUserServer::TClientTransferStatTracker::GetOnGroupsUpdatedDelegate

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Models/Transfer/TransferStatisticsModel.h, строка 77 · function

```
FOnTransferGroupsUpdated & UE::MultiUserServer::TClientTransferStatTracker::GetOnGroupsUpdatedDelegate()
```

Границы Ctags · строки 77–77

```
77 Возвращает OnGroupsUpdatedDelegate
```

<a id="sym-140396"></a>

## UE::MultiUserServer::TClientTransferStatTracker::GetTransferStatisticsTimeline

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Models/Transfer/TransferStatisticsModel.h, строка 78 · function

```
const TArray<FConcertTransferSamplePoint> & UE::MultiUserServer::TClientTransferStatTracker::GetTransferStatisticsTimeline() const
```

Границы Ctags · строки 78–78

```
78 Возвращает TransferStatisticsTimeline
```

<a id="sym-140397"></a>

## UE::MultiUserServer::TClientTransferStatTracker::GetTransferStatisticsGroupedById

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Models/Transfer/TransferStatisticsModel.h, строка 79 · function

```
const TArray<TSharedPtr<TStatBase>> & UE::MultiUserServer::TClientTransferStatTracker::GetTransferStatisticsGroupedById() const
```

Границы Ctags · строки 79–79

```
79 Возвращает TransferStatisticsGroupedById
```

<a id="sym-140398"></a>

## UE::MultiUserServer::TClientTransferStatTracker::IsTooOld

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Models/Transfer/TransferStatisticsModel.h, строка 97 · function

```
bool UE::MultiUserServer::TClientTransferStatTracker::IsTooOld(const FDateTime & StatCreationTime,const FDateTime & Now)
```

AST · строки 97–101

```
99 Объявляет — const FTimespan RetainTime = FTimespan::FromSeconds(60.f);
100 Возвращает RetainTime < Now - StatCreationTime
```

<a id="sym-140399"></a>

## UE::MultiUserServer::TClientTransferStatTracker::RemoveOldStatTimelines

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Models/Transfer/TransferStatisticsModel.h, строка 103 · function

```
bool UE::MultiUserServer::TClientTransferStatTracker::RemoveOldStatTimelines()
```

AST · строки 103–126

```
105 Объявляет — bool bModifiedTimelines = false;
107 Объявляет — const FDateTime Now = FDateTime::Now();
108 Цикл — for (auto SampleIt = TransferStatisticsTimeline.CreateIterator(); SampleIt; ++SampleIt)
110   Если (IsTooOld(SampleIt->LocalTime, Now))
112     Вызывает SampleIt.RemoveCurrent()
113     Записывает в bModifiedTimelines значение true
117 Цикл — for (auto IncompleteIt = IncompleteStatsUntilNow.CreateIterator(); IncompleteIt; ++IncompleteIt)
119   Если (IsTooOld(IncompleteIt->Value.LastUpdate, Now))
121     Вызывает IncompleteIt.RemoveCurrent()
125 Возвращает bModifiedTimelines
```

<a id="sym-140400"></a>

## UE::MultiUserServer::TClientTransferStatTracker::RemoveOldGroupedStats

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Models/Transfer/TransferStatisticsModel.h, строка 128 · function

```
bool UE::MultiUserServer::TClientTransferStatTracker::RemoveOldGroupedStats()
```

AST · строки 128–143

```
130 Объявляет — bool bRemovedAny = false;
131 Объявляет — const FDateTime Now = FDateTime::Now();
132 Цикл — for (auto It = TransferStatisticsGroupedById.CreateIterator(); It; ++It)
134   Объявляет — const TSharedPtr<TStatBase>& Stat = *It;
135   Если (IsTooOld(LastUpdateGroupUpdates[Stat->MessageId], Now))
137     Вызывает LastUpdateGroupUpdates.Remove(Stat->MessageId)
138     Вызывает It.RemoveCurrent()
139     Записывает в bRemovedAny значение true
142 Возвращает bRemovedAny
```

<a id="sym-140401"></a>

## UE::MultiUserServer::TClientTransferStatTracker::UpdateStatTimeline

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Models/Transfer/TransferStatisticsModel.h, строка 145 · function

```
void UE::MultiUserServer::TClientTransferStatTracker::UpdateStatTimeline(const TStatBase & TransferStatistics,FConcertTransferSamplePoint & SamplingThisTick)
```

AST · строки 145–156

```
147 Объявляет — uint64 BytesSentSinceLastTime = StatGetterFunc.Execute(TransferStatistics);
149 Если (FIncompleteMessageData* ItemThisTick = IncompleteStatsUntilNow.Find(TransferStatistics.MessageId))
151   Обновляет BytesSentSinceLastTime операцией -= с ItemThisTick->BytesTransferredSoFar
154 Вызывает IncompleteStatsUntilNow.Add(TransferStatistics.MessageId, { StatGetterFunc.Execute(TransferStatistics), FDateTime::Now() })
155 Обновляет SamplingThisTick.BytesTransferred операцией += с BytesSentSinceLastTime
```

<a id="sym-140402"></a>

## UE::MultiUserServer::TClientTransferStatTracker::UpdateGroupedStats

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Models/Transfer/TransferStatisticsModel.h, строка 158 · function

```
void UE::MultiUserServer::TClientTransferStatTracker::UpdateGroupedStats(const TStatBase & TransferStatistics)
```

AST · строки 158–175

```
160 Объявляет — const TSharedPtr<TStatBase> NewValue = MakeShared<TStatBase>(TransferStatistics);
161 Объявляет — const auto Pos = Algo::LowerBound(TransferStatisticsGroupedById, NewValue, [](const TSharedPtr<TStatBase>& Value, const TSharedPtr<TStatBase>& Check) { return Value->MessageId < Check->MessageId; });
165 Если (TransferStatisticsGroupedById.Num() > 0 && Pos < TransferStatisticsGroupedById.Num() && TransferStatisticsGroupedById[Pos] && TransferStatisticsGroupedById[Pos]->MessageId == NewValue->MessageId)
167   Записывает в *TransferStatisticsGroupedById[Pos] значение *NewValue
169 Иначе
171   Вызывает TransferStatisticsGroupedById.Insert(NewValue, Pos)
174 Вызывает LastUpdateGroupUpdates.Add(NewValue->MessageId, FDateTime::Now())
```

<a id="sym-140403"></a>

## UE::MultiUserServer::TClientTransferStatTracker::UpdateGroupedStats::__anonc4f08d080102

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Models/Transfer/TransferStatisticsModel.h, строка 162 · function

```
UE::MultiUserServer::TClientTransferStatTracker::UpdateGroupedStats::__anonc4f08d080102(const TSharedPtr<TStatBase>& Value, const TSharedPtr<TStatBase>& Check)
```

Лямбда AST · строки 162–164

```
161 Захват лямбды — []
163 Возвращает Value->MessageId < Check->MessageId
```

<a id="sym-140404"></a>

## UE::MultiUserServer::FTransferStatisticsModelBase::FTransferStatisticsModelBase

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Models/Transfer/TransferStatisticsModel.h, строка 182 · prototype

```
UE::MultiUserServer::FTransferStatisticsModelBase::FTransferStatisticsModelBase(TClientTransferStatTracker<FOutboundTransferStatistics>::FShouldInclude ShouldIncludeOutboundFunc,TClientTransferStatTracker<FInboundTransferStatistics>::FShouldInclude ShouldIncludeInboundFunc)
```

[Разбор связанной реализации](symbols-0141.md#sym-140384)

<a id="sym-140405"></a>

## UE::MultiUserServer::FTransferStatisticsModelBase::GetTransferStatTimeline

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Models/Transfer/TransferStatisticsModel.h, строка 188 · prototype

```
const TArray<FConcertTransferSamplePoint> & UE::MultiUserServer::FTransferStatisticsModelBase::GetTransferStatTimeline(EConcertTransferStatistic StatisticType) const
```

[Разбор связанной реализации](symbols-0141.md#sym-140386)

<a id="sym-140406"></a>

## UE::MultiUserServer::FTransferStatisticsModelBase::GetOutboundTransferStatsGroupedById

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Models/Transfer/TransferStatisticsModel.h, строка 189 · function

```
const TArray<TSharedPtr<FOutboundTransferStatistics>> & UE::MultiUserServer::FTransferStatisticsModelBase::GetOutboundTransferStatsGroupedById() const
```

Возвращает результат OutboundStatTracker->GetTransferStatisticsGroupedById без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 189–189

```
189 Возвращает OutboundStatTracker->GetTransferStatisticsGroupedById()
```

<a id="sym-140407"></a>

## UE::MultiUserServer::FTransferStatisticsModelBase::GetInboundTransferStatsGroupedById

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Models/Transfer/TransferStatisticsModel.h, строка 190 · function

```
const TArray<TSharedPtr<FInboundTransferStatistics>> & UE::MultiUserServer::FTransferStatisticsModelBase::GetInboundTransferStatsGroupedById() const
```

Возвращает результат InboundStatTracker->GetTransferStatisticsGroupedById без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 190–190

```
190 Возвращает InboundStatTracker->GetTransferStatisticsGroupedById()
```

<a id="sym-140408"></a>

## UE::MultiUserServer::FTransferStatisticsModelBase::OnTransferTimelineUpdated

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Models/Transfer/TransferStatisticsModel.h, строка 191 · prototype

```
FOnTransferTimelineUpdated & UE::MultiUserServer::FTransferStatisticsModelBase::OnTransferTimelineUpdated(EConcertTransferStatistic StatisticType)
```

[Разбор связанной реализации](symbols-0141.md#sym-140387)

<a id="sym-140409"></a>

## UE::MultiUserServer::FTransferStatisticsModelBase::OnOutboundTransferGroupsUpdated

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Models/Transfer/TransferStatisticsModel.h, строка 192 · function

```
FOnTransferGroupsUpdated & UE::MultiUserServer::FTransferStatisticsModelBase::OnOutboundTransferGroupsUpdated()
```

Возвращает результат OutboundStatTracker->GetOnGroupsUpdatedDelegate без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 192–192

```
192 Возвращает OutboundStatTracker->GetOnGroupsUpdatedDelegate()
```

<a id="sym-140410"></a>

## UE::MultiUserServer::FTransferStatisticsModelBase::OnInboundTransferGroupsUpdated

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Models/Transfer/TransferStatisticsModel.h, строка 193 · function

```
FOnTransferGroupsUpdated & UE::MultiUserServer::FTransferStatisticsModelBase::OnInboundTransferGroupsUpdated()
```

Возвращает результат InboundStatTracker->GetOnGroupsUpdatedDelegate без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 193–193

```
193 Возвращает InboundStatTracker->GetOnGroupsUpdatedDelegate()
```

<a id="sym-140411"></a>

## UE::MultiUserServer::SClientNetworkStats::Construct

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/SClientNetworkStats.cpp, строка 13 · function

```
void UE::MultiUserServer::SClientNetworkStats::Construct(const FArguments & InArgs)
```

AST · строки 13–25

```
15 Записывает в NetworkStatistics значение InArgs._NetworkStatistics
17 Записывает в HighlightText значение InArgs._HighlightText
18 Вызывает check(HighlightText)
20 Операция — ChildSlot .HAlign(HAlign_Fill) [ CreateStatTable() ]
```

<a id="sym-140412"></a>

## UE::MultiUserServer::SClientNetworkStats::Tick

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/SClientNetworkStats.cpp, строка 27 · function

```
void UE::MultiUserServer::SClientNetworkStats::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 27–35

```
29 Вызывает SCompoundWidget::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
31 Если (const TOptional<FMessageTransportStatistics> Stats = NetworkStatistics.Get())
33   Вызывает UpdateStatistics(*Stats)
```

<a id="sym-140413"></a>

## UE::MultiUserServer::SClientNetworkStats::UpdateStatistics

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/SClientNetworkStats.cpp, строка 37 · function

```
void UE::MultiUserServer::SClientNetworkStats::UpdateStatistics(const FMessageTransportStatistics & Statistics) const
```

AST · строки 37–45

```
39 Вызывает SendText->SetText(FText::FromString(NetworkStatistics::FormatTotalBytesSent(Statistics)))
40 Вызывает ReceiveText->SetText(FText::FromString(NetworkStatistics::FormatTotalBytesReceived(Statistics)))
41 Вызывает RoundTripTimeText->SetText(FText::FromString(NetworkStatistics::FormatAverageRTT(Statistics)))
42 Вызывает InflightText->SetText(FText::FromString(NetworkStatistics::FormatBytesInflight(Statistics)))
43 Вызывает WindowSize->SetText(FText::FromString(NetworkStatistics::FormatWindowSize(Statistics)))
44 Вызывает LossText->SetText(FText::FromString(NetworkStatistics::FormatTotalBytesLost(Statistics)))
```

<a id="sym-140414"></a>

## UE::MultiUserServer::SClientNetworkStats::CreateStatTable

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/SClientNetworkStats.cpp, строка 47 · function

```
TSharedRef<SWidget> UE::MultiUserServer::SClientNetworkStats::CreateStatTable()
```

AST · строки 47–68

```
49 Объявляет — const TSharedRef<SHorizontalBox> Content = SNew(SHorizontalBox) .ToolTipText_Lambda([this]() { const TOptional<FMessageTransportStatistics> Stats = NetworkStatistics.Get(); return Stats.IsSet() ? FText::GetEmpty() : LOCTEXT("ErrorGettingStats", "Error getting stats"); });
56 Вызывает AddStatistic(Content, LOCTEXT("SentLabel", "Sent"), LOCTEXT("SentTooltip", "Total bytes sent to this client"), SendText)
57 Вызывает AddStatistic(Content, LOCTEXT("ReceiveLabel", "Received"), LOCTEXT("ReceiveTooltip", "Total bytes received from this client"), ReceiveText)
58 Вызывает AddStatistic(Content, LOCTEXT("RttLabel", "RTT"), LOCTEXT("RttTooltip", "Round trip time"), RoundTripTimeText)
59 Вызывает AddStatistic(Content, LOCTEXT("InflightLabel", "Inflight"), LOCTEXT("InflightTooltip", "Total reliable bytes awaiting an ack from client"), InflightText)
60 Вызывает AddStatistic(Content, LOCTEXT("WindowLabel", "WSize"), LOCTEXT("WindowSizeTooltip", "The window size for the end point. This is how big of a window we utilize for sending data. Bigger values are better. Small values indicate poor performance."), WindowSize)
62 Объявляет — SHorizontalBox::FScopedWidgetSlotArguments LossSlat = Content->AddSlot();
63 Вызывает AddStatistic(LossSlat, LOCTEXT("LossLabel", "Lost"), LOCTEXT("LostTooltip", "Total bytes lost while sending to the client"), LossText)
64 Вызывает LossSlat.HAlign(HAlign_Right)
65 Вызывает LossSlat.FillWidth(1.f)
67 Возвращает Content
```

<a id="sym-140415"></a>

## UE::MultiUserServer::SClientNetworkStats::CreateStatTable::__anon2f88e2660102

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/SClientNetworkStats.cpp, строка 51 · function

```
UE::MultiUserServer::SClientNetworkStats::CreateStatTable::__anon2f88e2660102()
```

Лямбда AST · строки 51–54

```
50 Захват лямбды — [this]
52 Объявляет — const TOptional<FMessageTransportStatistics> Stats = NetworkStatistics.Get();
53 Возвращает Stats.IsSet() ? FText::GetEmpty() : LOCTEXT("ErrorGettingStats", "Error getting stats")
```

<a id="sym-140416"></a>

## UE::MultiUserServer::SClientNetworkStats::AddStatistic

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/SClientNetworkStats.cpp, строка 70 · function

```
void UE::MultiUserServer::SClientNetworkStats::AddStatistic(const TSharedRef<SHorizontalBox> & AddTo,const FText & StatisticName,const FText & StatisticToolTip,TSharedPtr<STextBlock> & AssignTo)
```

AST · строки 70–74

```
72 Объявляет — SHorizontalBox::FScopedWidgetSlotArguments Slot = AddTo->AddSlot();
73 Вызывает AddStatistic(Slot, StatisticName, StatisticToolTip, AssignTo)
```

<a id="sym-140417"></a>

## UE::MultiUserServer::SClientNetworkStats::AddStatistic

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/SClientNetworkStats.cpp, строка 76 · function

```
void UE::MultiUserServer::SClientNetworkStats::AddStatistic(SHorizontalBox::FScopedWidgetSlotArguments & Slot,const FText & StatisticName,const FText & StatisticToolTip,TSharedPtr<STextBlock> & AssignTo)
```

AST · строки 76–101

```
78 Операция — Slot .AutoWidth() .Padding(3.f) [ SNew(SVerticalBox) .ToolTipText(StatisticToolTip) +SVerticalBox::Slot() .AutoHeight() [ SNew(STextBlock) .Text(StatisticName) .ColorAndOpacity(FColor::White) ] +SVerticalBox::Slot() .AutoHeight() [ SAssignNew(AssignTo, STextBlock) .ColorAndOpacity(FColor::White) .HighlightText_Lambda([this](){ return *HighlightText; }) ] ]
```

<a id="sym-140418"></a>

## UE::MultiUserServer::SClientNetworkStats::AddStatistic::__anon2f88e2660202

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/SClientNetworkStats.cpp, строка 98 · function

```
UE::MultiUserServer::SClientNetworkStats::AddStatistic::__anon2f88e2660202()
```

Лямбда AST · строки 98–98

```
98 Захват лямбды — [this]
98 Возвращает *HighlightText
```

<a id="sym-140419"></a>

## UE::MultiUserServer::SClientNetworkStats::SLATE_BEGIN_ARGS

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/SClientNetworkStats.h, строка 20 · function

```
UE::MultiUserServer::SClientNetworkStats::SLATE_BEGIN_ARGS(SClientNetworkStats)
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-140420"></a>

## UE::MultiUserServer::SClientNetworkStats::SLATE_ARGUMENT

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/SClientNetworkStats.h, строка 21 · prototype

```
UE::MultiUserServer::SClientNetworkStats::SLATE_ARGUMENT(TSharedPtr<FText>,HighlightText)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-140421"></a>

## UE::MultiUserServer::SClientNetworkStats::Tick

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/SClientNetworkStats.h, строка 28 · prototype

```
void UE::MultiUserServer::SClientNetworkStats::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0141.md#sym-140412)

Комментарий исходника

```
~ Begin SCompoundWidget Interface
```

<a id="sym-140422"></a>

## UE::MultiUserServer::SClientNetworkStats::UpdateStatistics

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/SClientNetworkStats.h, строка 45 · prototype

```
void UE::MultiUserServer::SClientNetworkStats::UpdateStatistics(const FMessageTransportStatistics & Statistics) const
```

[Разбор связанной реализации](symbols-0141.md#sym-140413)

<a id="sym-140423"></a>

## UE::MultiUserServer::SClientNetworkStats::CreateStatTable

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/SClientNetworkStats.h, строка 47 · prototype

```
TSharedRef<SWidget> UE::MultiUserServer::SClientNetworkStats::CreateStatTable()
```

[Разбор связанной реализации](symbols-0141.md#sym-140414)

<a id="sym-140424"></a>

## UE::MultiUserServer::SClientNetworkStats::AddStatistic

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/SClientNetworkStats.h, строка 48 · prototype

```
void UE::MultiUserServer::SClientNetworkStats::AddStatistic(const TSharedRef<SHorizontalBox> & AddTo,const FText & StatisticName,const FText & StatisticToolTip,TSharedPtr<STextBlock> & AssignTo)
```

[Разбор связанной реализации](symbols-0141.md#sym-140416)

<a id="sym-140425"></a>

## UE::MultiUserServer::SClientNetworkStats::AddStatistic

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/SClientNetworkStats.h, строка 49 · prototype

```
void UE::MultiUserServer::SClientNetworkStats::AddStatistic(SHorizontalBox::FScopedWidgetSlotArguments & Slot,const FText & StatisticName,const FText & StatisticToolTip,TSharedPtr<STextBlock> & AssignTo)
```

[Разбор связанной реализации](symbols-0141.md#sym-140417)

<a id="sym-140426"></a>

## UE::MultiUserServer::SConcertBrowserItem::Construct

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/SConcertBrowserItem.cpp, строка 22 · function

```
void UE::MultiUserServer::SConcertBrowserItem::Construct(const FArguments & InArgs,TSharedRef<IConcertBrowserItem> InClientItem)
```

Границы Ctags · строки 22–81

```
24 Записывает в Item значение MoveTemp(InClientItem)
25 Записывает в HighlightText значение InArgs._HighlightText
27 Операция — ChildSlot .Padding(FMargin(0.0f, 0.0f, 4.0f, 4.0f)) [ // Shadow behind thumbnail SNew(SBorder) .BorderImage(FConcertServerStyle::Get().GetBrush("Concert.Clients.DropShadow")) .Padding(FMargin(0.0f, 0.0f, 5.0f, 5.0f)) [ // Change outside of thumbnail depending on hover state; lighter than inside SNew(SBorder) .BorderImage(this, &SConcertBrowserItem::GetBackgroundImage) .Padding(2.f) [ // Inside of thumbnail is darker SNew(SBorder) .BorderImage(FConcertServerStyle::Get().GetBrush("Concert.Clients.ThumbnailTitle")) .Padding(2.f) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Top) [ CreateHeader() ] +SVerticalBox::Slot() .FillHeight(1.f) .Padding(-2.f, 5.f, -2.f, 0.f) [ CreateContentArea() ] +SVerticalBox::Slot() .AutoHeight() .Padding(0.f, 5.f, 0.f, 0.f) .HAlign(HAlign_Fill) .VAlign(VAlign_Bottom) [ CreateStats() ] +SVerticalBox::Slot() .AutoHeight() .Padding(-2.f, 5.f, -2.f, -2.f) .VAlign(VAlign_Bottom) [ CreateFooter() ] ] ] ] ]
```

<a id="sym-140427"></a>

## UE::MultiUserServer::SConcertBrowserItem::Tick

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/SConcertBrowserItem.cpp, строка 83 · function

```
void UE::MultiUserServer::SConcertBrowserItem::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

Границы Ctags · строки 83–91

```
85 Вызывает SCompoundWidget::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
87 Если (const TOptional<FMessageTransportStatistics> Stats = Item->GetLatestNetworkStatistics())
89   Записывает в LastAvailableIp значение NetworkStatistics::FormatIPv4AsString(Stats)
```

<a id="sym-140428"></a>

## UE::MultiUserServer::SConcertBrowserItem::CreateHeader

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/SConcertBrowserItem.cpp, строка 93 · function

```
TSharedRef<SWidget> UE::MultiUserServer::SConcertBrowserItem::CreateHeader()
```

Границы Ctags · строки 93–101

```
95 Возвращает SAssignNew(ClientName, STextBlock) .Font(FConcertServerStyle::Get().GetFontStyle("Concert.Clients.ClientNameTileFont")) .Text_Lambda([this](){ return FText::FromString(Item->GetDisplayName()); }) .ToolTipText_Lambda([this](){ return Item->GetToolTip(); }) .HighlightText_Lambda([this](){ return *HighlightText; }) .ColorAndOpacity(FColor::White)
```

<a id="sym-140429"></a>

## UE::MultiUserServer::SConcertBrowserItem::CreateHeader::__anonb8ce898f0102

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/SConcertBrowserItem.cpp, строка 97 · function

```
UE::MultiUserServer::SConcertBrowserItem::CreateHeader::__anonb8ce898f0102()
```

Лямбда AST · строки 97–97

```
97 Захват лямбды — [this]
97 Возвращает FText::FromString(Item->GetDisplayName())
```

<a id="sym-140430"></a>

## UE::MultiUserServer::SConcertBrowserItem::CreateHeader::__anonb8ce898f0202

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/SConcertBrowserItem.cpp, строка 98 · function

```
UE::MultiUserServer::SConcertBrowserItem::CreateHeader::__anonb8ce898f0202()
```

Лямбда AST · строки 98–98

```
98 Захват лямбды — [this]
98 Возвращает Item->GetToolTip()
```

<a id="sym-140431"></a>

## UE::MultiUserServer::SConcertBrowserItem::CreateHeader::__anonb8ce898f0302

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/SConcertBrowserItem.cpp, строка 99 · function

```
UE::MultiUserServer::SConcertBrowserItem::CreateHeader::__anonb8ce898f0302()
```

Лямбда AST · строки 99–99

```
99 Захват лямбды — [this]
99 Возвращает *HighlightText
```

<a id="sym-140432"></a>

## UE::MultiUserServer::SConcertBrowserItem::CreateContentArea

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/SConcertBrowserItem.cpp, строка 103 · function

```
TSharedRef<SWidget> UE::MultiUserServer::SConcertBrowserItem::CreateContentArea()
```

Границы Ctags · строки 103–121

```
105 Возвращает SNew(SOverlay) +SOverlay::Slot() [ SNew(SClientNetworkGraphs, Item->GetTransferStatistics()) .Visibility_Lambda([this](){ return Item->GetDisplayMode() == EConcertBrowserItemDisplayMode::NetworkGraph ? EVisibility::Visible : EVisibility::Collapsed; }) ] +SOverlay::Slot().Padding(4.f, 0.f) [ SNew(SClientOutboundTransferStatTable, Item->GetTransferStatistics()) .Visibility_Lambda([this](){ return Item->GetDisplayMode() == EConcertBrowserItemDisplayMode::OutboundSegementTable ? EVisibility::Visible : EVisibility::Collapsed; }) ] +SOverlay::Slot().Padding(4.f, 0.f) [ SNew(SClientInboundTransferStatTable, Item->GetTransferStatistics()) .Visibility_Lambda([this](){ return Item->GetDisplayMode() == EConcertBrowserItemDisplayMode::InboundSegmentTable ? EVisibility::Visible : EVisibility::Collapsed; }) ]
```

<a id="sym-140433"></a>

## UE::MultiUserServer::SConcertBrowserItem::CreateContentArea::__anonb8ce898f0402

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/SConcertBrowserItem.cpp, строка 109 · function

```
UE::MultiUserServer::SConcertBrowserItem::CreateContentArea::__anonb8ce898f0402()
```

Лямбда AST · строки 109–109

```
109 Захват лямбды — [this]
109 Возвращает Item->GetDisplayMode() == EConcertBrowserItemDisplayMode::NetworkGraph ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-140434"></a>

## UE::MultiUserServer::SConcertBrowserItem::CreateContentArea::__anonb8ce898f0502

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/SConcertBrowserItem.cpp, строка 114 · function

```
UE::MultiUserServer::SConcertBrowserItem::CreateContentArea::__anonb8ce898f0502()
```

Лямбда AST · строки 114–114

```
114 Захват лямбды — [this]
114 Возвращает Item->GetDisplayMode() == EConcertBrowserItemDisplayMode::OutboundSegementTable ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-140435"></a>

## UE::MultiUserServer::SConcertBrowserItem::CreateContentArea::__anonb8ce898f0602

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/SConcertBrowserItem.cpp, строка 119 · function

```
UE::MultiUserServer::SConcertBrowserItem::CreateContentArea::__anonb8ce898f0602()
```

Лямбда AST · строки 119–119

```
119 Захват лямбды — [this]
119 Возвращает Item->GetDisplayMode() == EConcertBrowserItemDisplayMode::InboundSegmentTable ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-140436"></a>

## UE::MultiUserServer::SConcertBrowserItem::CreateStats

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/SConcertBrowserItem.cpp, строка 123 · function

```
TSharedRef<SWidget> UE::MultiUserServer::SConcertBrowserItem::CreateStats()
```

Границы Ctags · строки 123–133

```
125 Возвращает SNew(SScaleBox) .Stretch(EStretch::ScaleToFit) .HAlign(HAlign_Fill) [ SAssignNew(NetworkStats, SClientNetworkStats) .HighlightText(HighlightText) .NetworkStatistics_Lambda([this](){ return Item->GetLatestNetworkStatistics(); }) ]
```

<a id="sym-140437"></a>

## UE::MultiUserServer::SConcertBrowserItem::CreateStats::__anonb8ce898f0702

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/SConcertBrowserItem.cpp, строка 131 · function

```
UE::MultiUserServer::SConcertBrowserItem::CreateStats::__anonb8ce898f0702()
```

Лямбда AST · строки 131–131

```
131 Захват лямбды — [this]
131 Возвращает Item->GetLatestNetworkStatistics()
```

<a id="sym-140438"></a>

## UE::MultiUserServer::SConcertBrowserItem::CreateFooter

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/SConcertBrowserItem.cpp, строка 135 · function

```
TSharedRef<SWidget> UE::MultiUserServer::SConcertBrowserItem::CreateFooter()
```

Границы Ctags · строки 135–174

```
137 Возвращает SNew(SBorder) .BorderImage(FConcertServerStyle::Get().GetBrush("Concert.Clients.ThumbnailFooter")) [ SNew(SHorizontalBox) // Online / offline indicator +SHorizontalBox::Slot() .HAlign(HAlign_Left) .Padding(2.f) [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.FilledCircle")) .ColorAndOpacity_Lambda([this]() { return Item->IsOnline() ? FStyleColors::AccentGreen : FStyleColors::AccentGray; }) .ToolTipText_Lambda([this]() { return Item->IsOnline() ? LOCTEXT("ConnectionIndicator.Online", "Connected") : LOCTEXT("ConnectionIndicator.Offline", "Not reachable"); }) ] // IP address +SHorizontalBox::Slot() .HAlign(HAlign_Right) .Padding(2.f) [ SAssignNew(ClientIP4, STextBlock) .ColorAndOpacity(FColor::White) .HighlightText_Lambda([this](){ return *HighlightText; }) .Text(this, &SConcertBrowserItem::GetIpText) ] ]
```

<a id="sym-140439"></a>

## UE::MultiUserServer::SConcertBrowserItem::CreateFooter::__anonb8ce898f0802

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/SConcertBrowserItem.cpp, строка 150 · function

```
UE::MultiUserServer::SConcertBrowserItem::CreateFooter::__anonb8ce898f0802()
```

Лямбда AST · строки 150–154

```
149 Захват лямбды — [this]
151 Возвращает Item->IsOnline() ? FStyleColors::AccentGreen : FStyleColors::AccentGray
```

<a id="sym-140440"></a>

## UE::MultiUserServer::SConcertBrowserItem::CreateFooter::__anonb8ce898f0902

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/SConcertBrowserItem.cpp, строка 156 · function

```
UE::MultiUserServer::SConcertBrowserItem::CreateFooter::__anonb8ce898f0902()
```

Лямбда AST · строки 156–160

```
155 Захват лямбды — [this]
157 Возвращает Item->IsOnline() ? LOCTEXT("ConnectionIndicator.Online", "Connected") : LOCTEXT("ConnectionIndicator.Offline", "Not reachable")
```

<a id="sym-140441"></a>

## UE::MultiUserServer::SConcertBrowserItem::CreateFooter::__anonb8ce898f0a02

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/SConcertBrowserItem.cpp, строка 170 · function

```
UE::MultiUserServer::SConcertBrowserItem::CreateFooter::__anonb8ce898f0a02()
```

Лямбда AST · строки 170–170

```
170 Захват лямбды — [this]
170 Возвращает *HighlightText
```

<a id="sym-140442"></a>

## UE::MultiUserServer::SConcertBrowserItem::GetIpText

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/SConcertBrowserItem.cpp, строка 176 · function

```
FText UE::MultiUserServer::SConcertBrowserItem::GetIpText() const
```

Границы Ctags · строки 176–183

```
178 Если (LastAvailableIp)
180   Возвращает FText::FromString(*LastAvailableIp)
182 Возвращает FText::FromString(NetworkStatistics::FormatIPv4AsString({}))
```

<a id="sym-140443"></a>

## UE::MultiUserServer::SConcertBrowserItem::GetBackgroundImage

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/SConcertBrowserItem.cpp, строка 185 · function

```
const FSlateBrush * UE::MultiUserServer::SConcertBrowserItem::GetBackgroundImage() const
```

Границы Ctags · строки 185–192

```
187 Если (IsHovered())
189   Возвращает FConcertServerStyle::Get().GetBrush("Concert.Clients.ThumbnailAreaHoverBackground")
191 Возвращает FConcertServerStyle::Get().GetBrush("Concert.Clients.ThumbnailAreaBackground")
```

<a id="sym-140444"></a>

## UE::MultiUserServer::SConcertBrowserItem::SLATE_BEGIN_ARGS

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/SConcertBrowserItem.h, строка 20 · function

```
UE::MultiUserServer::SConcertBrowserItem::SLATE_BEGIN_ARGS(SConcertBrowserItem)
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-140445"></a>

## UE::MultiUserServer::SConcertBrowserItem::SLATE_ARGUMENT

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/SConcertBrowserItem.h, строка 21 · prototype

```
UE::MultiUserServer::SConcertBrowserItem::SLATE_ARGUMENT(TSharedPtr<FText>,HighlightText)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-140446"></a>

## UE::MultiUserServer::SConcertBrowserItem::Tick

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/SConcertBrowserItem.h, строка 26 · prototype

```
void UE::MultiUserServer::SConcertBrowserItem::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0141.md#sym-140427)

Комментарий исходника

```
Updates LastAvailableIp
```

<a id="sym-140447"></a>

## UE::MultiUserServer::SConcertBrowserItem::CreateHeader

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/SConcertBrowserItem.h, строка 43 · prototype

```
TSharedRef<SWidget> UE::MultiUserServer::SConcertBrowserItem::CreateHeader()
```

[Разбор связанной реализации](symbols-0141.md#sym-140428)

<a id="sym-140448"></a>

## UE::MultiUserServer::SConcertBrowserItem::CreateContentArea

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/SConcertBrowserItem.h, строка 44 · prototype

```
TSharedRef<SWidget> UE::MultiUserServer::SConcertBrowserItem::CreateContentArea()
```

[Разбор связанной реализации](symbols-0141.md#sym-140432)

<a id="sym-140449"></a>

## UE::MultiUserServer::SConcertBrowserItem::CreateStats

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/SConcertBrowserItem.h, строка 45 · prototype

```
TSharedRef<SWidget> UE::MultiUserServer::SConcertBrowserItem::CreateStats()
```

[Разбор связанной реализации](symbols-0141.md#sym-140436)

<a id="sym-140450"></a>

## UE::MultiUserServer::SConcertBrowserItem::CreateFooter

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/SConcertBrowserItem.h, строка 46 · prototype

```
TSharedRef<SWidget> UE::MultiUserServer::SConcertBrowserItem::CreateFooter()
```

[Разбор связанной реализации](symbols-0141.md#sym-140438)

<a id="sym-140451"></a>

## UE::MultiUserServer::SConcertBrowserItem::GetIpText

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/SConcertBrowserItem.h, строка 48 · prototype

```
FText UE::MultiUserServer::SConcertBrowserItem::GetIpText() const
```

[Разбор связанной реализации](symbols-0141.md#sym-140442)

<a id="sym-140452"></a>

## UE::MultiUserServer::SConcertBrowserItem::GetBackgroundImage

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/SConcertBrowserItem.h, строка 50 · prototype

```
const FSlateBrush * UE::MultiUserServer::SConcertBrowserItem::GetBackgroundImage() const
```

[Разбор связанной реализации](symbols-0141.md#sym-140443)

<a id="sym-140453"></a>

## UE::MultiUserServer::SConcertNetworkBrowser::Construct

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/SConcertNetworkBrowser.cpp, строка 28 · function

```
void UE::MultiUserServer::SConcertNetworkBrowser::Construct(const FArguments & InArgs,TSharedRef<IClientBrowserModel> InBrowserModel,TSharedRef<IClientNetworkStatisticsModel> NetworkStatisticsModel,TSharedRef<IConcertServer> Server)
```

Границы Ctags · строки 28–82

```
30 Записывает в BrowserModel значение MoveTemp(InBrowserModel)
32 Записывает в ServerItem значение MakeShared<FServerBrowserItem>(Server, NetworkStatisticsModel)
34 Записывает в HighlightText значение MakeShared<FText>()
35 Записывает в SessionFilter значение MakeShared<FBrowserItemTextFilter>(FBrowserItemTextFilter::FItemToStringArray::CreateSP(this, &SConcertNetworkBrowser::GenerateSearchTerms))
36 Вызывает SessionFilter->OnChanged().AddSP(this, &SConcertNetworkBrowser::UpdateTileViewFromAllowedSessions)
38 Записывает в OnServerDoubleClicked значение InArgs._OnServerDoubleClicked
39 Записывает в OnClientDoubleClicked значение InArgs._OnClientDoubleClicked
41 Операция — ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .Padding(4.f) .AutoHeight() [ CreateSearchArea(InArgs) ] +SVerticalBox::Slot() .FillHeight(1.f) .Padding(5.f) [ SNew(SOverlay) +SOverlay::Slot() [ CreateTileView() ] +SOverlay::Slot() [ SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Visibility_Lambda([this](){ return DisplayedItems.Num() == 0 ? EVisibility::Visible : EVisibility::Hidden; }) [ SNew(STextBlock) .Text(this, &SConcertNetworkBrowser::GetErrorMessageText) ] ] ] ]
77 Вызывает BrowserModel->OnSessionCreated().AddSP(this, &SConcertNetworkBrowser::OnSessionCreated)
78 Вызывает BrowserModel->OnSessionDestroyed().AddSP(this, &SConcertNetworkBrowser::OnSessionDestroyed)
79 Вызывает BrowserModel->OnClientListChanged().AddSP(this, &SConcertNetworkBrowser::OnClientListChanged)
81 Вызывает AllowAllSessions()
```

<a id="sym-140454"></a>

## UE::MultiUserServer::SConcertNetworkBrowser::Construct::__anon8c99408a0102

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/SConcertNetworkBrowser.cpp, строка 68 · function

```
UE::MultiUserServer::SConcertNetworkBrowser::Construct::__anon8c99408a0102()
```

Лямбда AST · строки 68–68

```
68 Захват лямбды — [this]
68 Возвращает DisplayedItems.Num() == 0 ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-140455"></a>

## UE::MultiUserServer::SConcertNetworkBrowser::ShowOnlyClientsFromSession

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/SConcertNetworkBrowser.cpp, строка 84 · function

```
void UE::MultiUserServer::SConcertNetworkBrowser::ShowOnlyClientsFromSession(const FGuid & SessionId)
```

Границы Ctags · строки 84–88

```
86 Записывает в AllowedSessions значение { SessionId }
87 Вызывает UpdateTileViewFromAllowedSessions()
```

<a id="sym-140456"></a>

## UE::MultiUserServer::SConcertNetworkBrowser::CreateSearchArea

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/SConcertNetworkBrowser.cpp, строка 90 · function

```
TSharedRef<SWidget> UE::MultiUserServer::SConcertNetworkBrowser::CreateSearchArea(const FArguments & InArgs)
```

Границы Ctags · строки 90–137

```
92 Возвращает SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SNew(SComboButton) .OnGetMenuContent(this, &SConcertNetworkBrowser::CreateSessionFilterOptionMenu) .ButtonContent() [ SNew(STextBlock) .Text_Lambda([this]() { return AllowedSessions.Num() == BrowserModel->GetSessions().Num() ? LOCTEXT("MessageActionFilter.Selection.All", "All") : FText::FromString(FString::FromInt(AllowedSessions.Num())); }) ] ] +SHorizontalBox::Slot() .AutoWidth() .FillWidth(0.65f) .Padding(4.f, 0.f) .VAlign(VAlign_Fill) [ SNew(SSearchBox) .OnTextChanged_Lambda([this](const FText& SearchText) { *HighlightText = SearchText; SessionFilter->SetRawFilterText(SearchText); }) ] +SHorizontalBox::Slot() .AutoWidth() [ InArgs._RightOfSearch.Widget ] +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) [ CreateOptionsButton() ]
```

<a id="sym-140457"></a>

## UE::MultiUserServer::SConcertNetworkBrowser::CreateSearchArea::__anon8c99408a0202

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/SConcertNetworkBrowser.cpp, строка 103 · function

```
UE::MultiUserServer::SConcertNetworkBrowser::CreateSearchArea::__anon8c99408a0202()
```

Лямбда AST · строки 103–107

```
102 Захват лямбды — [this]
104 Возвращает AllowedSessions.Num() == BrowserModel->GetSessions().Num() ? LOCTEXT("MessageActionFilter.Selection.All", "All") : FText::FromString(FString::FromInt(AllowedSessions.Num()))
```

<a id="sym-140458"></a>

## UE::MultiUserServer::SConcertNetworkBrowser::CreateSearchArea::__anon8c99408a0302

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/SConcertNetworkBrowser.cpp, строка 119 · function

```
UE::MultiUserServer::SConcertNetworkBrowser::CreateSearchArea::__anon8c99408a0302(const FText& SearchText)
```

Лямбда AST · строки 119–122

```
118 Захват лямбды — [this]
120 Записывает в *HighlightText значение SearchText
121 Вызывает SessionFilter->SetRawFilterText(SearchText)
```

<a id="sym-140459"></a>

## UE::MultiUserServer::SConcertNetworkBrowser::CreateOptionsButton

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/SConcertNetworkBrowser.cpp, строка 139 · function

```
TSharedRef<SWidget> UE::MultiUserServer::SConcertNetworkBrowser::CreateOptionsButton()
```

Границы Ctags · строки 139–151

```
141 Возвращает SNew(SComboButton) .ComboButtonStyle( FAppStyle::Get(), "SimpleComboButtonWithIcon" ) .OnGetMenuContent( this, &SConcertNetworkBrowser::CreateOptionsButtonMenu) .HasDownArrow(false) .ButtonContent() [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image( FAppStyle::Get().GetBrush("Icons.Settings") ) ]
```

<a id="sym-140460"></a>

## UE::MultiUserServer::SConcertNetworkBrowser::CreateTileView

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/SConcertNetworkBrowser.cpp, строка 153 · function

```
TSharedRef<SWidget> UE::MultiUserServer::SConcertNetworkBrowser::CreateTileView()
```

Границы Ctags · строки 153–166

```
155 Объявляет — constexpr int32 Height = 270;
156 Объявляет — constexpr int32 Width = 270;
157 Возвращает SAssignNew(TileView, STileView<TSharedPtr<IConcertBrowserItem>>) .SelectionMode(ESelectionMode::Multi) .ListItemsSource(&DisplayedItems) .OnGenerateTile(this, &SConcertNetworkBrowser::MakeTileViewWidget) .OnContextMenuOpening(this, &SConcertNetworkBrowser::OnGetContextMenuContent) .OnMouseButtonDoubleClick(this, &SConcertNetworkBrowser::OnListMouseButtonDoubleClick) .ItemHeight(Height) .ItemWidth(Width)
```

<a id="sym-140461"></a>

## UE::MultiUserServer::SConcertNetworkBrowser::CreateOptionsButtonMenu

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/SConcertNetworkBrowser.cpp, строка 168 · function

```
TSharedRef<SWidget> UE::MultiUserServer::SConcertNetworkBrowser::CreateOptionsButtonMenu()
```

Границы Ctags · строки 168–186

```
170 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
172 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("KeepDisconnectedClients.Label", "Keep Disconnected"), LOCTEXT("KeepDisconnectedClients.Tooltip", "Whether to keep clients that have disconnected in memory. This may be useful in unstable networks when you want to analyse why clients keep disconnecting."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this](){ ToggleShouldKeepDisconnected(); }), FCanExecuteAction::CreateLambda([](){ return true; }), FIsActionChecked::CreateLambda([this](){ return BrowserModel->ShouldKeepClientsAfterDisconnect(); }) ), NAME_None, EUserInterfaceActionType::ToggleButton )
185 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-140462"></a>

## UE::MultiUserServer::SConcertNetworkBrowser::CreateOptionsButtonMenu::__anon8c99408a0402

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/SConcertNetworkBrowser.cpp, строка 177 · function

```
UE::MultiUserServer::SConcertNetworkBrowser::CreateOptionsButtonMenu::__anon8c99408a0402()
```

Лямбда AST · строки 177–177

```
177 Захват лямбды — [this]
177 Вызывает ToggleShouldKeepDisconnected()
```

<a id="sym-140463"></a>

## UE::MultiUserServer::SConcertNetworkBrowser::CreateOptionsButtonMenu::__anon8c99408a0502

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/SConcertNetworkBrowser.cpp, строка 178 · function

```
UE::MultiUserServer::SConcertNetworkBrowser::CreateOptionsButtonMenu::__anon8c99408a0502()
```

Лямбда AST · строки 178–178

```
178 Захват лямбды — []
178 Возвращает true
```

<a id="sym-140464"></a>

## UE::MultiUserServer::SConcertNetworkBrowser::CreateOptionsButtonMenu::__anon8c99408a0602

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/SConcertNetworkBrowser.cpp, строка 179 · function

```
UE::MultiUserServer::SConcertNetworkBrowser::CreateOptionsButtonMenu::__anon8c99408a0602()
```

Лямбда AST · строки 179–179

```
179 Захват лямбды — [this]
179 Возвращает BrowserModel->ShouldKeepClientsAfterDisconnect()
```

<a id="sym-140465"></a>

## UE::MultiUserServer::SConcertNetworkBrowser::ToggleShouldKeepDisconnected

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/SConcertNetworkBrowser.cpp, строка 188 · function

```
void UE::MultiUserServer::SConcertNetworkBrowser::ToggleShouldKeepDisconnected()
```

Границы Ctags · строки 188–220

```
190 Объявляет — const bool bKeepDisconnected = !BrowserModel->ShouldKeepClientsAfterDisconnect();
191 Если (bKeepDisconnected)
193   Вызывает BrowserModel->SetKeepClientsAfterDisconnect(true)
194   Завершает вызов без значения
197 Объявляет — const int32 NumDisconnected = Algo::CountIf(BrowserModel->GetItems(), [](const TSharedPtr<FClientBrowserItem>& Item) { return Item->IsDisconnected(); });
198 Если (NumDisconnected == 0)
200   Вызывает BrowserModel->SetKeepClientsAfterDisconnect(false)
201   Завершает вызов без значения
204 Объявляет — const TSharedRef<SMessageDialog> Dialog = SNew(SMessageDialog) .Title(LOCTEXT("RemoveDisconnectedClients.Title", "Remove disconnected clients?")) .Icon(FAppStyle::Get().GetBrush("Icons.WarningWithColor.Large")) .Message(FText::Format(LOCTEXT("RemoveDisconnectedClients.MessageFmt", "There are {0} disconnected clients. If you proceed, these clients will be removed from the session browser; opened log tabs will remain open.\nProceed?"), NumDisconnected)) .UseScrollBox(false) .Buttons({ SMessageDialog::FButton(LOCTEXT("RemoveButton", "Remove")) .SetOnClicked(FSimpleDelegate::CreateLambda([this]() { BrowserModel->SetKeepClientsAfterDisconnect(false); })), SMessageDialog::FButton(LOCTEXT("CancelButton", "Keep")) .SetPrimary(true) .SetFocus() });
219 Вызывает FConcertServerUIModule::Get().GetModalWindowManager()->ShowFakeModalWindow(Dialog)
```

<a id="sym-140466"></a>

## UE::MultiUserServer::SConcertNetworkBrowser::ToggleShouldKeepDisconnected::__anon8c99408a0702

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/SConcertNetworkBrowser.cpp, строка 197 · function

```
UE::MultiUserServer::SConcertNetworkBrowser::ToggleShouldKeepDisconnected::__anon8c99408a0702(const TSharedPtr<FClientBrowserItem>& Item)
```

Лямбда AST · строки 197–197

```
197 Захват лямбды — []
197 Возвращает Item->IsDisconnected()
```

<a id="sym-140467"></a>

## UE::MultiUserServer::SConcertNetworkBrowser::ToggleShouldKeepDisconnected::__anon8c99408a0802

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/SConcertNetworkBrowser.cpp, строка 212 · function

```
UE::MultiUserServer::SConcertNetworkBrowser::ToggleShouldKeepDisconnected::__anon8c99408a0802()
```

Лямбда AST · строки 212–214

```
211 Захват лямбды — [this]
213 Вызывает BrowserModel->SetKeepClientsAfterDisconnect(false)
```

<a id="sym-140468"></a>

## UE::MultiUserServer::SConcertNetworkBrowser::OnSessionCreated

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/SConcertNetworkBrowser.cpp, строка 222 · function

```
void UE::MultiUserServer::SConcertNetworkBrowser::OnSessionCreated(const FGuid & SessionId)
```

Границы Ctags · строки 222–229

```
224 Если (bShowAllSessions)
226   Вызывает AllowedSessions.Add(SessionId)
227   Вызывает UpdateTileViewFromAllowedSessions()
```

<a id="sym-140469"></a>

## UE::MultiUserServer::SConcertNetworkBrowser::OnSessionDestroyed

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/SConcertNetworkBrowser.cpp, строка 231 · function

```
void UE::MultiUserServer::SConcertNetworkBrowser::OnSessionDestroyed(const FGuid & SessionId)
```

Границы Ctags · строки 231–238

```
233 Если (AllowedSessions.Contains(SessionId))
235   Вызывает AllowedSessions.Remove(SessionId)
236   Вызывает UpdateTileViewFromAllowedSessions()
```

<a id="sym-140470"></a>

## UE::MultiUserServer::SConcertNetworkBrowser::OnClientListChanged

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/SConcertNetworkBrowser.cpp, строка 240 · function

```
void UE::MultiUserServer::SConcertNetworkBrowser::OnClientListChanged(TSharedPtr<FClientBrowserItem> Item,IClientBrowserModel::EClientUpdateType UpdateType)
```

Границы Ctags · строки 240–260

```
242 Выбор ветви — switch (UpdateType)
244   Ветка IClientBrowserModel::EClientUpdateType::Added
245     Если (PassesFilter(Item))
247       Вызывает DisplayedClientItems.Add(Item)
248       Вызывает DisplayedItems.Add(Item)
250     Выходит из ближайшего цикла или switch — break;
251   Ветка IClientBrowserModel::EClientUpdateType::Removed
252     Вызывает DisplayedClientItems.Remove(Item)
253     Вызывает DisplayedItems.Remove(Item)
254     Выходит из ближайшего цикла или switch — break;
255   Ветка default
256     Вызывает checkNoEntry()
259 Вызывает TileView->RequestListRefresh()
```

<a id="sym-140471"></a>

## UE::MultiUserServer::SConcertNetworkBrowser::SConcertNetworkBrowser::CreateSessionFilterOptionMenu

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/SConcertNetworkBrowser.cpp, строка 262 · function

```
TSharedRef<SWidget> UE::MultiUserServer::SConcertNetworkBrowser::SConcertNetworkBrowser::CreateSessionFilterOptionMenu()
```

Границы Ctags · строки 262–329

```
264 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
266 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("SelectAll", "All"), FText::GetEmpty(), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this]() { if (BrowserModel->GetSessions().Num() == AllowedSessions.Num()) { DisallowAllSessions(); } else { AllowAllSessions(); } }), FCanExecuteAction::CreateLambda([] { return true; }), FIsActionChecked::CreateLambda([this](){ return BrowserModel->GetSessions().Num() == AllowedSessions.Num(); })), NAME_None, EUserInterfaceActionType::Check )
287 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("SessionlessEndpoints.Label", "Show Sessionless clients"), LOCTEXT("SessionlessEndpoints.Tooltip", "Whether to show clients that are only discovering available sessions"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this]() { bShowSessionlessClients = !bShowSessionlessClients; UpdateTileViewFromAllowedSessions(); }), FCanExecuteAction::CreateLambda([] { return true; }), FIsActionChecked::CreateLambda([this](){ return bShowSessionlessClients; })), NAME_None, EUserInterfaceActionType::Check )
302 Вызывает MenuBuilder.AddSeparator()
303 Перебор — for (const FGuid& SessionId : BrowserModel->GetSessions())
305   Вызывает MenuBuilder.AddMenuEntry( FText::FromString(BrowserModel->GetSessionInfo(SessionId)->SessionName), FText::GetEmpty(), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this, SessionId]() { if (AllowedSessions.Contains(SessionId)) { AllowedSessions.Remove(SessionId); } else { AllowedSessions.Add(SessionId); } UpdateTileViewFromAllowedSessions(); }), FCanExecuteAction::CreateLambda([] { return true; }), FIsActionChecked::CreateLambda([this, SessionId]{ return AllowedSessions.Contains(SessionId); })), NAME_None, EUserInterfaceActionType::Check )
328 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-140472"></a>

## UE::MultiUserServer::SConcertNetworkBrowser::SConcertNetworkBrowser::CreateSessionFilterOptionMenu::__anon8c99408a0902

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/SConcertNetworkBrowser.cpp, строка 272 · function

```
UE::MultiUserServer::SConcertNetworkBrowser::SConcertNetworkBrowser::CreateSessionFilterOptionMenu::__anon8c99408a0902()
```

Лямбда AST · строки 272–281

```
271 Захват лямбды — [this]
273 Если (BrowserModel->GetSessions().Num() == AllowedSessions.Num())
275   Вызывает DisallowAllSessions()
277 Иначе
279   Вызывает AllowAllSessions()
```

<a id="sym-140473"></a>

## UE::MultiUserServer::SConcertNetworkBrowser::SConcertNetworkBrowser::CreateSessionFilterOptionMenu::__anon8c99408a0a02

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/SConcertNetworkBrowser.cpp, строка 282 · function

```
UE::MultiUserServer::SConcertNetworkBrowser::SConcertNetworkBrowser::CreateSessionFilterOptionMenu::__anon8c99408a0a02
```

Лямбда AST · строки 282–282

```
282 Захват лямбды — []
282 Возвращает true
```

<a id="sym-140474"></a>

## UE::MultiUserServer::SConcertNetworkBrowser::SConcertNetworkBrowser::CreateSessionFilterOptionMenu::__anon8c99408a0b02

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/SConcertNetworkBrowser.cpp, строка 283 · function

```
UE::MultiUserServer::SConcertNetworkBrowser::SConcertNetworkBrowser::CreateSessionFilterOptionMenu::__anon8c99408a0b02()
```

Лямбда AST · строки 283–283

```
283 Захват лямбды — [this]
283 Возвращает BrowserModel->GetSessions().Num() == AllowedSessions.Num()
```

<a id="sym-140475"></a>

## UE::MultiUserServer::SConcertNetworkBrowser::SConcertNetworkBrowser::CreateSessionFilterOptionMenu::__anon8c99408a0c02

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/SConcertNetworkBrowser.cpp, строка 293 · function

```
UE::MultiUserServer::SConcertNetworkBrowser::SConcertNetworkBrowser::CreateSessionFilterOptionMenu::__anon8c99408a0c02()
```

Лямбда AST · строки 293–296

```
292 Захват лямбды — [this]
294 Записывает в bShowSessionlessClients значение !bShowSessionlessClients
295 Вызывает UpdateTileViewFromAllowedSessions()
```

<a id="sym-140476"></a>

## UE::MultiUserServer::SConcertNetworkBrowser::SConcertNetworkBrowser::CreateSessionFilterOptionMenu::__anon8c99408a0d02

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/SConcertNetworkBrowser.cpp, строка 297 · function

```
UE::MultiUserServer::SConcertNetworkBrowser::SConcertNetworkBrowser::CreateSessionFilterOptionMenu::__anon8c99408a0d02
```

Лямбда AST · строки 297–297

```
297 Захват лямбды — []
297 Возвращает true
```

<a id="sym-140477"></a>

## UE::MultiUserServer::SConcertNetworkBrowser::SConcertNetworkBrowser::CreateSessionFilterOptionMenu::__anon8c99408a0e02

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/SConcertNetworkBrowser.cpp, строка 298 · function

```
UE::MultiUserServer::SConcertNetworkBrowser::SConcertNetworkBrowser::CreateSessionFilterOptionMenu::__anon8c99408a0e02()
```

Лямбда AST · строки 298–298

```
298 Захват лямбды — [this]
298 Возвращает bShowSessionlessClients
```

<a id="sym-140478"></a>

## UE::MultiUserServer::SConcertNetworkBrowser::SConcertNetworkBrowser::CreateSessionFilterOptionMenu::__anon8c99408a0f02

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/SConcertNetworkBrowser.cpp, строка 311 · function

```
UE::MultiUserServer::SConcertNetworkBrowser::SConcertNetworkBrowser::CreateSessionFilterOptionMenu::__anon8c99408a0f02()
```

Лямбда AST · строки 311–321

```
310 Захват лямбды — [this, SessionId]
312 Если (AllowedSessions.Contains(SessionId))
314   Вызывает AllowedSessions.Remove(SessionId)
316 Иначе
318   Вызывает AllowedSessions.Add(SessionId)
320 Вызывает UpdateTileViewFromAllowedSessions()
```

<a id="sym-140479"></a>

## UE::MultiUserServer::SConcertNetworkBrowser::SConcertNetworkBrowser::CreateSessionFilterOptionMenu::__anon8c99408a1002

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/SConcertNetworkBrowser.cpp, строка 322 · function

```
UE::MultiUserServer::SConcertNetworkBrowser::SConcertNetworkBrowser::CreateSessionFilterOptionMenu::__anon8c99408a1002
```

Лямбда AST · строки 322–322

```
322 Захват лямбды — []
322 Возвращает true
```

<a id="sym-140480"></a>

## UE::MultiUserServer::SConcertNetworkBrowser::SConcertNetworkBrowser::CreateSessionFilterOptionMenu::__anon8c99408a1102

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/SConcertNetworkBrowser.cpp, строка 323 · function

```
UE::MultiUserServer::SConcertNetworkBrowser::SConcertNetworkBrowser::CreateSessionFilterOptionMenu::__anon8c99408a1102
```

Лямбда AST · строки 323–323

```
323 Захват лямбды — [this, SessionId]
323 Возвращает AllowedSessions.Contains(SessionId)
```

<a id="sym-140481"></a>

## UE::MultiUserServer::SConcertNetworkBrowser::GetErrorMessageText

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/SConcertNetworkBrowser.cpp, строка 331 · function

```
FText UE::MultiUserServer::SConcertNetworkBrowser::GetErrorMessageText() const
```

Границы Ctags · строки 331–350

```
333 Если (BrowserModel->GetSessions().Num() == 0)
335   Возвращает LOCTEXT("NoLiveSessions", "No live sessions")
338 Если (AllowedSessions.Num() == 0)
340   Возвращает LOCTEXT("NoSessionsSelected", "All live sessions filtered out")
343 Объявляет — const bool bAtLeastOneClient = BrowserModel->GetItems().Num() > 0;
344 Если (bAtLeastOneClient)
346   Возвращает LOCTEXT("AllFilteredOut", "All results have been filtered. Try changing your active filters above.")
349 Возвращает LOCTEXT("NoClients", "No known clients")
```

<a id="sym-140482"></a>

## UE::MultiUserServer::SConcertNetworkBrowser::MakeTileViewWidget

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/SConcertNetworkBrowser.cpp, строка 352 · function

```
TSharedRef<ITableRow> UE::MultiUserServer::SConcertNetworkBrowser::MakeTileViewWidget(TSharedPtr<IConcertBrowserItem> ClientItem,const TSharedRef<STableViewBase> & OwnerTable)
```

Границы Ctags · строки 352–362

```
354 Возвращает SNew(STableRow<TSharedPtr<FClientBrowserItem>>, OwnerTable ) .Padding(2.f) .Style(FConcertServerStyle::Get(), "Concert.Clients.TileTableRow") .Content() [ SNew(SConcertBrowserItem, ClientItem.ToSharedRef()) .HighlightText(HighlightText) ]
```

<a id="sym-140483"></a>

## UE::MultiUserServer::SConcertNetworkBrowser::OnGetContextMenuContent

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/SConcertNetworkBrowser.cpp, строка 364 · function

```
TSharedPtr<SWidget> UE::MultiUserServer::SConcertNetworkBrowser::OnGetContextMenuContent()
```

Границы Ctags · строки 364–401

```
366 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
368 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("OpenLog", "Open log"), LOCTEXT("OpenLogTooltip", "Opens a new tab in which you can filter log events related to this client"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this]() { TArray<TSharedPtr<IConcertBrowserItem>> Items = TileView->GetSelectedItems(); for (const TSharedPtr<IConcertBrowserItem>& Item : Items) { OnListMouseButtonDoubleClick(Item); } }), FCanExecuteAction::CreateLambda([] { return true; }), FIsActionChecked()), NAME_None, EUserInterfaceActionType::Button )
387 Вызывает MenuBuilder.AddSeparator()
388 Вызывает AddDisplayModeEntry(MenuBuilder, EConcertBrowserItemDisplayMode::NetworkGraph, LOCTEXT("DisplayMode.NetworkGraph.Title", "Network graph"), LOCTEXT("DisplayMode.NetworkGraph.Tooltip", "Show the up and down stream network traffic on a graph") )
392 Вызывает AddDisplayModeEntry(MenuBuilder, EConcertBrowserItemDisplayMode::OutboundSegementTable, LOCTEXT("DisplayMode.OutboundSegementTable.Title", "Outbound segment table"), LOCTEXT("DisplayMode.OutboundSegementTable.Tooltip", "A table displaying the messaging protocol's outbound segments' MessageId, Sent, Acked and Size data in realtime.") )
396 Вызывает AddDisplayModeEntry(MenuBuilder, EConcertBrowserItemDisplayMode::InboundSegmentTable, LOCTEXT("DisplayMode.InboundSegementTable.Title", "Inbound Segment table"), LOCTEXT("DisplayMode.InboundSegementTable.Tooltip", "A table displaying the messaging protocol's inbound segments' MessageId, Received and Size data in realtime.") )
400 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-140484"></a>

## UE::MultiUserServer::SConcertNetworkBrowser::OnGetContextMenuContent::__anon8c99408a1202

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/SConcertNetworkBrowser.cpp, строка 374 · function

```
UE::MultiUserServer::SConcertNetworkBrowser::OnGetContextMenuContent::__anon8c99408a1202()
```

Лямбда AST · строки 374–380

```
373 Захват лямбды — [this]
375 Объявляет — TArray<TSharedPtr<IConcertBrowserItem>> Items = TileView->GetSelectedItems();
376 Перебор — for (const TSharedPtr<IConcertBrowserItem>& Item : Items)
378   Вызывает OnListMouseButtonDoubleClick(Item)
```

<a id="sym-140485"></a>

## UE::MultiUserServer::SConcertNetworkBrowser::OnGetContextMenuContent::__anon8c99408a1302

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/SConcertNetworkBrowser.cpp, строка 381 · function

```
UE::MultiUserServer::SConcertNetworkBrowser::OnGetContextMenuContent::__anon8c99408a1302
```

Лямбда AST · строки 381–381

```
381 Захват лямбды — []
381 Возвращает true
```

<a id="sym-140486"></a>

## UE::MultiUserServer::SConcertNetworkBrowser::AddDisplayModeEntry

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/SConcertNetworkBrowser.cpp, строка 403 · function

```
void UE::MultiUserServer::SConcertNetworkBrowser::AddDisplayModeEntry(FMenuBuilder & MenuBuilder,EConcertBrowserItemDisplayMode DisplayMode,FText Title,FText Tooltip) const
```

Границы Ctags · строки 403–429

```
405 Вызывает MenuBuilder.AddMenuEntry( Title, Tooltip, FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this, DisplayMode]() { TArray<TSharedPtr<IConcertBrowserItem>> Items = TileView->GetSelectedItems(); for (const TSharedPtr<IConcertBrowserItem>& Item : Items) { Item->SetDisplayMode(DisplayMode); } }), FCanExecuteAction::CreateLambda([] { return true; }), FIsActionChecked::CreateLambda([this, DisplayMode]() { return Algo::AllOf(TileView->GetSelectedItems(), [this, DisplayMode](const TSharedPtr<IConcertBrowserItem>& Item) { return Item->GetDisplayMode() == DisplayMode; }); })), NAME_None, EUserInterfaceActionType::Check )
```

<a id="sym-140487"></a>

## UE::MultiUserServer::SConcertNetworkBrowser::AddDisplayModeEntry::__anon8c99408a1402

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/SConcertNetworkBrowser.cpp, строка 411 · function

```
UE::MultiUserServer::SConcertNetworkBrowser::AddDisplayModeEntry::__anon8c99408a1402()
```

Лямбда AST · строки 411–417

```
410 Захват лямбды — [this, DisplayMode]
412 Объявляет — TArray<TSharedPtr<IConcertBrowserItem>> Items = TileView->GetSelectedItems();
413 Перебор — for (const TSharedPtr<IConcertBrowserItem>& Item : Items)
415   Вызывает Item->SetDisplayMode(DisplayMode)
```

<a id="sym-140488"></a>

## UE::MultiUserServer::SConcertNetworkBrowser::AddDisplayModeEntry::__anon8c99408a1502

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/SConcertNetworkBrowser.cpp, строка 418 · function

```
UE::MultiUserServer::SConcertNetworkBrowser::AddDisplayModeEntry::__anon8c99408a1502
```

Лямбда AST · строки 418–418

```
418 Захват лямбды — []
418 Возвращает true
```

<a id="sym-140489"></a>

## UE::MultiUserServer::SConcertNetworkBrowser::AddDisplayModeEntry::__anon8c99408a1602

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/SConcertNetworkBrowser.cpp, строка 420 · function

```
UE::MultiUserServer::SConcertNetworkBrowser::AddDisplayModeEntry::__anon8c99408a1602()
```

Лямбда AST · строки 420–425

```
419 Захват лямбды — [this, DisplayMode]
421 Возвращает Algo::AllOf(TileView->GetSelectedItems(), [this, DisplayMode](const TSharedPtr<IConcertBrowserItem>& Item) { return Item->GetDisplayMode() == DisplayMode; })
```

<a id="sym-140490"></a>

## UE::MultiUserServer::SConcertNetworkBrowser::AddDisplayModeEntry::__anon8c99408a1602::__anon8c99408a1702

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/SConcertNetworkBrowser.cpp, строка 422 · function

```
UE::MultiUserServer::SConcertNetworkBrowser::AddDisplayModeEntry::__anon8c99408a1602::__anon8c99408a1702(const TSharedPtr<IConcertBrowserItem>& Item)
```

Лямбда AST · строки 422–424

```
421 Захват лямбды — [this, DisplayMode]
423 Возвращает Item->GetDisplayMode() == DisplayMode
```

<a id="sym-140491"></a>

## UE::MultiUserServer::SConcertNetworkBrowser::OnListMouseButtonDoubleClick

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/SConcertNetworkBrowser.cpp, строка 431 · function

```
void UE::MultiUserServer::SConcertNetworkBrowser::OnListMouseButtonDoubleClick(TSharedPtr<IConcertBrowserItem> Item)
```

Границы Ctags · строки 431–445

```
433 Объявляет — const int32 Index = DisplayedClientItems.IndexOfByPredicate([&Item](const TSharedPtr<FClientBrowserItem>& ClientItem) { return Item == ClientItem; });
437 Если (Index != INDEX_NONE)
439   Вызывает OnClientDoubleClicked.ExecuteIfBound(DisplayedClientItems[Index]->GetMessageNodeId())
441 Иначе
443   Вызывает OnServerDoubleClicked.ExecuteIfBound()
```

<a id="sym-140492"></a>

## UE::MultiUserServer::SConcertNetworkBrowser::OnListMouseButtonDoubleClick::__anon8c99408a1802

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/SConcertNetworkBrowser.cpp, строка 434 · function

```
UE::MultiUserServer::SConcertNetworkBrowser::OnListMouseButtonDoubleClick::__anon8c99408a1802(const TSharedPtr<FClientBrowserItem>& ClientItem)
```

Лямбда AST · строки 434–436

```
433 Захват лямбды — [&Item]
435 Возвращает Item == ClientItem
```

<a id="sym-140493"></a>

## UE::MultiUserServer::SConcertNetworkBrowser::SConcertNetworkBrowser::AllowAllSessions

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/SConcertNetworkBrowser.cpp, строка 447 · function

```
void UE::MultiUserServer::SConcertNetworkBrowser::SConcertNetworkBrowser::AllowAllSessions()
```

Границы Ctags · строки 447–451

```
449 Записывает в AllowedSessions значение BrowserModel->GetSessions()
450 Вызывает UpdateTileViewFromAllowedSessions()
```

<a id="sym-140494"></a>

## UE::MultiUserServer::SConcertNetworkBrowser::DisallowAllSessions

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/SConcertNetworkBrowser.cpp, строка 453 · function

```
void UE::MultiUserServer::SConcertNetworkBrowser::DisallowAllSessions()
```

Границы Ctags · строки 453–457

```
455 Вызывает AllowedSessions.Reset()
456 Вызывает UpdateTileViewFromAllowedSessions()
```

<a id="sym-140495"></a>

## UE::MultiUserServer::SConcertNetworkBrowser::UpdateTileViewFromAllowedSessions

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/SConcertNetworkBrowser.cpp, строка 459 · function

```
void UE::MultiUserServer::SConcertNetworkBrowser::UpdateTileViewFromAllowedSessions()
```

Границы Ctags · строки 459–480

```
461 Записывает в bShowAllSessions значение AllowedSessions.Num() == BrowserModel->GetSessions().Num()
462 Вызывает DisplayedClientItems.Empty()
463 Вызывает DisplayedItems.Empty()
465 Если (PassesFilter(ServerItem))
467   Вызывает DisplayedItems.Add(ServerItem)
470 Перебор — for (const TSharedPtr<FClientBrowserItem>& Item : BrowserModel->GetItems())
472   Если (PassesFilter(Item))
474     Вызывает DisplayedClientItems.Add(Item)
475     Вызывает DisplayedItems.Add(Item)
479 Вызывает TileView->RequestListRefresh()
```

<a id="sym-140496"></a>

## UE::MultiUserServer::SConcertNetworkBrowser::PassesFilter

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/SConcertNetworkBrowser.cpp, строка 482 · function

```
bool UE::MultiUserServer::SConcertNetworkBrowser::PassesFilter(const TSharedPtr<FServerBrowserItem> & Client) const
```

Возвращает результат SessionFilter->PassesFilter с аргументами Client. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 482–485

```
484 Возвращает SessionFilter->PassesFilter(Client)
```

<a id="sym-140497"></a>

## UE::MultiUserServer::SConcertNetworkBrowser::PassesFilter

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/SConcertNetworkBrowser.cpp, строка 487 · function

```
bool UE::MultiUserServer::SConcertNetworkBrowser::PassesFilter(const TSharedPtr<FClientBrowserItem> & Client) const
```

Границы Ctags · строки 487–492

```
489 Объявляет — const bool bIsSessionAllowed = Client->GetCurrentSession().IsSet() && AllowedSessions.Contains(*Client->GetCurrentSession());
490 Объявляет — const bool bAllowBaseOnSession = bIsSessionAllowed || (bShowSessionlessClients && !Client->GetCurrentSession().IsSet());
491 Возвращает bAllowBaseOnSession && SessionFilter->PassesFilter(Client)
```

<a id="sym-140498"></a>

## UE::MultiUserServer::SConcertNetworkBrowser::GenerateSearchTerms

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/SConcertNetworkBrowser.cpp, строка 494 · function

```
void UE::MultiUserServer::SConcertNetworkBrowser::GenerateSearchTerms(const TSharedPtr<IConcertBrowserItem> & Client,TArray<FString> & SearchTerms) const
```

Передаёт управление Client->AppendSearchTerms с аргументами SearchTerms. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 494–497

```
496 Вызывает Client->AppendSearchTerms(SearchTerms)
```

<a id="sym-140499"></a>

## UE::MultiUserServer::SConcertNetworkBrowser::DECLARE_DELEGATE_OneParam

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/SConcertNetworkBrowser.h, строка 36 · prototype

```
UE::MultiUserServer::SConcertNetworkBrowser::DECLARE_DELEGATE_OneParam(FOnClientDoubleClicked,const FGuid &)
```

Явное объявление · строки 36–36

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnClientDoubleClicked,const FGuid &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-140500"></a>

## UE::MultiUserServer::SConcertNetworkBrowser::DECLARE_DELEGATE

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/SConcertNetworkBrowser.h, строка 37 · prototype

```
UE::MultiUserServer::SConcertNetworkBrowser::DECLARE_DELEGATE(FOnServerDoubleClicked)
```

Явное объявление · строки 37–37

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnServerDoubleClicked). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-140501"></a>

## UE::MultiUserServer::SConcertNetworkBrowser::SLATE_BEGIN_ARGS

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/SConcertNetworkBrowser.h, строка 39 · function

```
UE::MultiUserServer::SConcertNetworkBrowser::SLATE_BEGIN_ARGS(SConcertNetworkBrowser)
```

AST · строки 39–39

```
39 Пустое тело функции.
```

<a id="sym-140502"></a>

## UE::MultiUserServer::SConcertNetworkBrowser::SLATE_NAMED_SLOT

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/SConcertNetworkBrowser.h, строка 41 · prototype

```
UE::MultiUserServer::SConcertNetworkBrowser::SLATE_NAMED_SLOT(FArguments,RightOfSearch)
```

[Одноимённые определения макроса](macros.md#macro-1812)

Комментарий исходника

```
Extension point to the right of the search bar
```

<a id="sym-140503"></a>

## UE::MultiUserServer::SConcertNetworkBrowser::ShowOnlyClientsFromSession

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/SConcertNetworkBrowser.h, строка 49 · prototype

```
void UE::MultiUserServer::SConcertNetworkBrowser::ShowOnlyClientsFromSession(const FGuid & SessionId)
```

[Разбор связанной реализации](symbols-0141.md#sym-140455)

Комментарий исходника

```
Shows only the clients connected to the given session ID
```

<a id="sym-140504"></a>

## UE::MultiUserServer::SConcertNetworkBrowser::CreateSearchArea

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/SConcertNetworkBrowser.h, строка 82 · prototype

```
TSharedRef<SWidget> UE::MultiUserServer::SConcertNetworkBrowser::CreateSearchArea(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0141.md#sym-140456)

<a id="sym-140505"></a>

## UE::MultiUserServer::SConcertNetworkBrowser::CreateOptionsButton

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/SConcertNetworkBrowser.h, строка 83 · prototype

```
TSharedRef<SWidget> UE::MultiUserServer::SConcertNetworkBrowser::CreateOptionsButton()
```

[Разбор связанной реализации](symbols-0141.md#sym-140459)

<a id="sym-140506"></a>

## UE::MultiUserServer::SConcertNetworkBrowser::CreateTileView

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/SConcertNetworkBrowser.h, строка 84 · prototype

```
TSharedRef<SWidget> UE::MultiUserServer::SConcertNetworkBrowser::CreateTileView()
```

[Разбор связанной реализации](symbols-0141.md#sym-140460)

<a id="sym-140507"></a>

## UE::MultiUserServer::SConcertNetworkBrowser::CreateOptionsButtonMenu

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/SConcertNetworkBrowser.h, строка 86 · prototype

```
TSharedRef<SWidget> UE::MultiUserServer::SConcertNetworkBrowser::CreateOptionsButtonMenu()
```

[Разбор связанной реализации](symbols-0141.md#sym-140461)

<a id="sym-140508"></a>

## UE::MultiUserServer::SConcertNetworkBrowser::ToggleShouldKeepDisconnected

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/SConcertNetworkBrowser.h, строка 87 · prototype

```
void UE::MultiUserServer::SConcertNetworkBrowser::ToggleShouldKeepDisconnected()
```

[Разбор связанной реализации](symbols-0141.md#sym-140465)

<a id="sym-140509"></a>

## UE::MultiUserServer::SConcertNetworkBrowser::OnSessionCreated

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/SConcertNetworkBrowser.h, строка 90 · prototype

```
void UE::MultiUserServer::SConcertNetworkBrowser::OnSessionCreated(const FGuid & SessionId)
```

[Разбор связанной реализации](symbols-0141.md#sym-140468)

Комментарий исходника

```
Model events
```

<a id="sym-140510"></a>

## UE::MultiUserServer::SConcertNetworkBrowser::OnSessionDestroyed

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/SConcertNetworkBrowser.h, строка 91 · prototype

```
void UE::MultiUserServer::SConcertNetworkBrowser::OnSessionDestroyed(const FGuid & SessionId)
```

[Разбор связанной реализации](symbols-0141.md#sym-140469)

<a id="sym-140511"></a>

## UE::MultiUserServer::SConcertNetworkBrowser::OnClientListChanged

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/SConcertNetworkBrowser.h, строка 92 · prototype

```
void UE::MultiUserServer::SConcertNetworkBrowser::OnClientListChanged(TSharedPtr<FClientBrowserItem> Item,IClientBrowserModel::EClientUpdateType UpdateType)
```

[Разбор связанной реализации](symbols-0141.md#sym-140470)

<a id="sym-140512"></a>

## UE::MultiUserServer::SConcertNetworkBrowser::CreateSessionFilterOptionMenu

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/SConcertNetworkBrowser.h, строка 95 · prototype

```
TSharedRef<SWidget> UE::MultiUserServer::SConcertNetworkBrowser::CreateSessionFilterOptionMenu()
```

Комментарий исходника

```
Combo button
```

<a id="sym-140513"></a>

## UE::MultiUserServer::SConcertNetworkBrowser::GetErrorMessageText

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/SConcertNetworkBrowser.h, строка 97 · prototype

```
FText UE::MultiUserServer::SConcertNetworkBrowser::GetErrorMessageText() const
```

[Разбор связанной реализации](symbols-0141.md#sym-140481)

<a id="sym-140514"></a>

## UE::MultiUserServer::SConcertNetworkBrowser::MakeTileViewWidget

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/SConcertNetworkBrowser.h, строка 100 · prototype

```
TSharedRef<ITableRow> UE::MultiUserServer::SConcertNetworkBrowser::MakeTileViewWidget(TSharedPtr<IConcertBrowserItem> ClientItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0141.md#sym-140482)

Комментарий исходника

```
TileView events
```

<a id="sym-140515"></a>

## UE::MultiUserServer::SConcertNetworkBrowser::OnGetContextMenuContent

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/SConcertNetworkBrowser.h, строка 101 · prototype

```
TSharedPtr<SWidget> UE::MultiUserServer::SConcertNetworkBrowser::OnGetContextMenuContent()
```

[Разбор связанной реализации](symbols-0141.md#sym-140483)

<a id="sym-140516"></a>

## UE::MultiUserServer::SConcertNetworkBrowser::AddDisplayModeEntry

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/SConcertNetworkBrowser.h, строка 102 · prototype

```
void UE::MultiUserServer::SConcertNetworkBrowser::AddDisplayModeEntry(FMenuBuilder & MenuBuilder,EConcertBrowserItemDisplayMode DisplayMode,FText Title,FText Tooltip) const
```

[Разбор связанной реализации](symbols-0141.md#sym-140486)

<a id="sym-140517"></a>

## UE::MultiUserServer::SConcertNetworkBrowser::OnListMouseButtonDoubleClick

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/SConcertNetworkBrowser.h, строка 103 · prototype

```
void UE::MultiUserServer::SConcertNetworkBrowser::OnListMouseButtonDoubleClick(TSharedPtr<IConcertBrowserItem> ClientItem)
```

[Разбор связанной реализации](symbols-0141.md#sym-140491)

<a id="sym-140518"></a>

## UE::MultiUserServer::SConcertNetworkBrowser::AllowAllSessions

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/SConcertNetworkBrowser.h, строка 106 · prototype

```
void UE::MultiUserServer::SConcertNetworkBrowser::AllowAllSessions()
```

Комментарий исходника

```
Filtering
```

<a id="sym-140519"></a>

## UE::MultiUserServer::SConcertNetworkBrowser::DisallowAllSessions

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/SConcertNetworkBrowser.h, строка 107 · prototype

```
void UE::MultiUserServer::SConcertNetworkBrowser::DisallowAllSessions()
```

[Разбор связанной реализации](symbols-0141.md#sym-140494)

<a id="sym-140520"></a>

## UE::MultiUserServer::SConcertNetworkBrowser::UpdateTileViewFromAllowedSessions

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/SConcertNetworkBrowser.h, строка 108 · prototype

```
void UE::MultiUserServer::SConcertNetworkBrowser::UpdateTileViewFromAllowedSessions()
```

[Разбор связанной реализации](symbols-0141.md#sym-140495)

<a id="sym-140521"></a>

## UE::MultiUserServer::SConcertNetworkBrowser::PassesFilter

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/SConcertNetworkBrowser.h, строка 109 · prototype

```
bool UE::MultiUserServer::SConcertNetworkBrowser::PassesFilter(const TSharedPtr<FServerBrowserItem> & Client) const
```

[Разбор связанной реализации](symbols-0141.md#sym-140496)

<a id="sym-140522"></a>

## UE::MultiUserServer::SConcertNetworkBrowser::PassesFilter

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/SConcertNetworkBrowser.h, строка 110 · prototype

```
bool UE::MultiUserServer::SConcertNetworkBrowser::PassesFilter(const TSharedPtr<FClientBrowserItem> & Client) const
```

[Разбор связанной реализации](symbols-0141.md#sym-140497)

<a id="sym-140523"></a>

## UE::MultiUserServer::SConcertNetworkBrowser::GenerateSearchTerms

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/SConcertNetworkBrowser.h, строка 111 · prototype

```
void UE::MultiUserServer::SConcertNetworkBrowser::GenerateSearchTerms(const TSharedPtr<IConcertBrowserItem> & Client,TArray<FString> & SearchTerms) const
```

[Разбор связанной реализации](symbols-0141.md#sym-140498)

<a id="sym-140524"></a>

## UE::MultiUserServer::SClientInboundTransferStatTableRow::SLATE_BEGIN_ARGS

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Table/SClientInboundTransferStatTable.cpp, строка 23 · function

```
UE::MultiUserServer::SClientInboundTransferStatTableRow::SLATE_BEGIN_ARGS(SClientInboundTransferStatTableRow)
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-140525"></a>

## UE::MultiUserServer::SClientInboundTransferStatTableRow::SLATE_ARGUMENT

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Table/SClientInboundTransferStatTable.cpp, строка 24 · function

```
UE::MultiUserServer::SClientInboundTransferStatTableRow::SLATE_ARGUMENT(TSharedPtr<FInboundTransferStatistics>,Stats)
```

Границы Ctags · строки 24–31

```
29 Записывает в Stats значение InArgs._Stats
30 Вызывает Super::Construct(Super::FArguments(), InOwerTableView)
```

<a id="sym-140526"></a>

## UE::MultiUserServer::SClientInboundTransferStatTableRow::GenerateWidgetForColumn

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Table/SClientInboundTransferStatTable.cpp, строка 37 · function

```
TSharedRef<SWidget> UE::MultiUserServer::SClientInboundTransferStatTableRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 37–77

```
39 Объявляет — using namespace Private;
40 Если (HeaderIdName_MessageId == ColumnName)
42   Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Text(FText::AsNumber(Stats->MessageId)) ]
52 Если (HeaderIdName_ReceivedSegments == ColumnName)
54   Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Text_Lambda([this](){ return FText::AsNumber(Stats->BytesReceived); }) ]
64 Если (HeaderIdName_TotalSize == ColumnName)
66   Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Text(FText::AsNumber(Stats->BytesToReceive)) ]
76 Возвращает SNullWidget::NullWidget
```

<a id="sym-140527"></a>

## UE::MultiUserServer::SClientInboundTransferStatTableRow::GenerateWidgetForColumn::__anond6b9347c0102

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Table/SClientInboundTransferStatTable.cpp, строка 61 · function

```
UE::MultiUserServer::SClientInboundTransferStatTableRow::GenerateWidgetForColumn::__anond6b9347c0102()
```

Лямбда AST · строки 61–61

```
61 Захват лямбды — [this]
61 Возвращает FText::AsNumber(Stats->BytesReceived)
```

<a id="sym-140528"></a>

## UE::MultiUserServer::SClientInboundTransferStatTable::Construct

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Table/SClientInboundTransferStatTable.cpp, строка 80 · function

```
void UE::MultiUserServer::SClientInboundTransferStatTable::Construct(const FArguments & InArgs,TSharedRef<ITransferStatisticsModel> InStatsModel)
```

AST · строки 80–106

```
82 Записывает в StatsModel значение InStatsModel
84 Вызывает StatsModel->OnOutboundTransferGroupsUpdated().AddSP(this, &SClientInboundTransferStatTable::OnTransferStatisticsUpdated)
86 Операция — ChildSlot [ SAssignNew(SegmenterListView, SListView<TSharedPtr<FInboundTransferStatistics>>) .ListItemsSource(&InStatsModel->GetInboundTransferStatsGroupedById()) .OnGenerateRow(this, &SClientInboundTransferStatTable::OnGenerateActivityRowWidget) .SelectionMode(ESelectionMode::Multi) .HeaderRow ( SNew(SHeaderRow) + SHeaderRow::Column(SClientInboundTransferStatTableRow::HeaderIdName_MessageId) .FillWidth(2.f) .DefaultLabel(LOCTEXT("HeaderName_MessageId", "Id")) + SHeaderRow::Column(SClientInboundTransferStatTableRow::HeaderIdName_ReceivedSegments) .FillWidth(2.f) .DefaultLabel(LOCTEXT("HeaderName_AckSegments", "Received")) + SHeaderRow::Column(SClientInboundTransferStatTableRow::HeaderIdName_TotalSize) .FillWidth(2.f) .DefaultLabel(LOCTEXT("HeaderName_TotalSize", "Size")) ) ]
```

<a id="sym-140529"></a>

## UE::MultiUserServer::SClientInboundTransferStatTable::OnGenerateActivityRowWidget

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Table/SClientInboundTransferStatTable.cpp, строка 108 · function

```
TSharedRef<ITableRow> UE::MultiUserServer::SClientInboundTransferStatTable::OnGenerateActivityRowWidget(TSharedPtr<FInboundTransferStatistics> InStats,const TSharedRef<STableViewBase> & OwnerTable) const
```

AST · строки 108–112

```
110 Возвращает SNew(SClientInboundTransferStatTableRow, OwnerTable) .Stats(InStats)
111 Операция — ;
```

<a id="sym-140530"></a>

## UE::MultiUserServer::SClientInboundTransferStatTable::OnTransferStatisticsUpdated

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Table/SClientInboundTransferStatTable.cpp, строка 114 · function

```
void UE::MultiUserServer::SClientInboundTransferStatTable::OnTransferStatisticsUpdated() const
```

Передаёт управление SegmenterListView->RequestListRefresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 114–117

```
116 Вызывает SegmenterListView->RequestListRefresh()
```

<a id="sym-140531"></a>

## UE::MultiUserServer::SClientInboundTransferStatTable::SLATE_BEGIN_ARGS

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Table/SClientInboundTransferStatTable.h, строка 25 · function

```
UE::MultiUserServer::SClientInboundTransferStatTable::SLATE_BEGIN_ARGS(SClientInboundTransferStatTable)
```

AST · строки 25–26

```
26 Пустое тело функции.
```

<a id="sym-140532"></a>

## UE::MultiUserServer::SClientInboundTransferStatTable::SLATE_END_ARGS

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Table/SClientInboundTransferStatTable.h, строка 27 · prototype

```
UE::MultiUserServer::SClientInboundTransferStatTable::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-140533"></a>

## UE::MultiUserServer::SClientInboundTransferStatTable::OnGenerateActivityRowWidget

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Table/SClientInboundTransferStatTable.h, строка 38 · prototype

```
TSharedRef<ITableRow> UE::MultiUserServer::SClientInboundTransferStatTable::OnGenerateActivityRowWidget(TSharedPtr<FInboundTransferStatistics> InStats,const TSharedRef<STableViewBase> & OwnerTable) const
```

[Разбор связанной реализации](symbols-0141.md#sym-140529)

<a id="sym-140534"></a>

## UE::MultiUserServer::SClientInboundTransferStatTable::OnTransferStatisticsUpdated

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Table/SClientInboundTransferStatTable.h, строка 39 · prototype

```
void UE::MultiUserServer::SClientInboundTransferStatTable::OnTransferStatisticsUpdated() const
```

[Разбор связанной реализации](symbols-0141.md#sym-140530)

<a id="sym-140535"></a>

## UE::MultiUserServer::SClientOutboundTransferStatTableRow::SLATE_BEGIN_ARGS

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Table/SClientOutboundTransferStatTable.cpp, строка 28 · function

```
UE::MultiUserServer::SClientOutboundTransferStatTableRow::SLATE_BEGIN_ARGS(SClientOutboundTransferStatTableRow)
```

AST · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-140536"></a>

## UE::MultiUserServer::SClientOutboundTransferStatTableRow::SLATE_ARGUMENT

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Table/SClientOutboundTransferStatTable.cpp, строка 29 · function

```
UE::MultiUserServer::SClientOutboundTransferStatTableRow::SLATE_ARGUMENT(TSharedPtr<FOutboundTransferStatistics>,Stats)
```

Границы Ctags · строки 29–36

```
34 Записывает в Stats значение InArgs._Stats
35 Вызывает Super::Construct(Super::FArguments(), InOwerTableView)
```

<a id="sym-140537"></a>

## UE::MultiUserServer::SClientOutboundTransferStatTableRow::GenerateWidgetForColumn

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Table/SClientOutboundTransferStatTable.cpp, строка 42 · function

```
TSharedRef<SWidget> UE::MultiUserServer::SClientOutboundTransferStatTableRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 42–94

```
44 Объявляет — using namespace Private;
45 Если (HeaderIdName_MessageId == ColumnName)
47   Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Text(FText::AsNumber(Stats->MessageId)) ]
57 Если (HeaderIdName_SentSegments == ColumnName)
59   Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Text_Lambda([this](){ return FText::AsNumber(Stats->BytesSent); }) ]
69 Если (HeaderIdName_AckSegments == ColumnName)
71   Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Text_Lambda([this](){ return FText::AsNumber(Stats->BytesAcknowledged); }) ]
81 Если (HeaderIdName_TotalSize == ColumnName)
83   Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Text(FText::AsNumber(Stats->BytesToSend)) ]
93 Возвращает SNullWidget::NullWidget
```

<a id="sym-140538"></a>

## UE::MultiUserServer::SClientOutboundTransferStatTableRow::GenerateWidgetForColumn::__anonea346bdd0102

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Table/SClientOutboundTransferStatTable.cpp, строка 66 · function

```
UE::MultiUserServer::SClientOutboundTransferStatTableRow::GenerateWidgetForColumn::__anonea346bdd0102()
```

Лямбда AST · строки 66–66

```
66 Захват лямбды — [this]
66 Возвращает FText::AsNumber(Stats->BytesSent)
```

<a id="sym-140539"></a>

## UE::MultiUserServer::SClientOutboundTransferStatTableRow::GenerateWidgetForColumn::__anonea346bdd0202

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Table/SClientOutboundTransferStatTable.cpp, строка 78 · function

```
UE::MultiUserServer::SClientOutboundTransferStatTableRow::GenerateWidgetForColumn::__anonea346bdd0202()
```

Лямбда AST · строки 78–78

```
78 Захват лямбды — [this]
78 Возвращает FText::AsNumber(Stats->BytesAcknowledged)
```

<a id="sym-140540"></a>

## UE::MultiUserServer::SClientOutboundTransferStatTable::Construct

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Table/SClientOutboundTransferStatTable.cpp, строка 97 · function

```
void UE::MultiUserServer::SClientOutboundTransferStatTable::Construct(const FArguments & InArgs,TSharedRef<ITransferStatisticsModel> InStatsModel)
```

AST · строки 97–126

```
99 Записывает в StatsModel значение InStatsModel
101 Вызывает StatsModel->OnOutboundTransferGroupsUpdated().AddSP(this, &SClientOutboundTransferStatTable::OnTransferStatisticsUpdated)
103 Операция — ChildSlot [ SAssignNew(SegmenterListView, SListView<TSharedPtr<FOutboundTransferStatistics>>) .ListItemsSource(&InStatsModel->GetOutboundTransferStatsGroupedById()) .OnGenerateRow(this, &SClientOutboundTransferStatTable::OnGenerateActivityRowWidget) .SelectionMode(ESelectionMode::Multi) .HeaderRow ( SNew(SHeaderRow) + SHeaderRow::Column(Private::HeaderIdName_MessageId) .FillWidth(2.f) .DefaultLabel(LOCTEXT("HeaderName_MessageId", "Id")) + SHeaderRow::Column(Private::HeaderIdName_SentSegments) .FillWidth(2.f) .DefaultLabel(LOCTEXT("HeaderName_SentSegments", "Sent")) + SHeaderRow::Column(Private::HeaderIdName_AckSegments) .FillWidth(2.f) .DefaultLabel(LOCTEXT("HeaderName_AckSegments", "Ack")) + SHeaderRow::Column(Private::HeaderIdName_TotalSize) .FillWidth(2.f) .DefaultLabel(LOCTEXT("HeaderName_TotalSize", "Size")) ) ]
```

<a id="sym-140541"></a>

## UE::MultiUserServer::SClientOutboundTransferStatTable::OnGenerateActivityRowWidget

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Table/SClientOutboundTransferStatTable.cpp, строка 128 · function

```
TSharedRef<ITableRow> UE::MultiUserServer::SClientOutboundTransferStatTable::OnGenerateActivityRowWidget(TSharedPtr<FOutboundTransferStatistics> InStats,const TSharedRef<STableViewBase> & OwnerTable) const
```

AST · строки 128–132

```
130 Возвращает SNew(SClientOutboundTransferStatTableRow, OwnerTable) .Stats(InStats)
131 Операция — ;
```

<a id="sym-140542"></a>

## UE::MultiUserServer::SClientOutboundTransferStatTable::OnTransferStatisticsUpdated

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Table/SClientOutboundTransferStatTable.cpp, строка 134 · function

```
void UE::MultiUserServer::SClientOutboundTransferStatTable::OnTransferStatisticsUpdated() const
```

Передаёт управление SegmenterListView->RequestListRefresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 134–137

```
136 Вызывает SegmenterListView->RequestListRefresh()
```

<a id="sym-140543"></a>

## UE::MultiUserServer::SClientOutboundTransferStatTable::SLATE_BEGIN_ARGS

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Table/SClientOutboundTransferStatTable.h, строка 23 · function

```
UE::MultiUserServer::SClientOutboundTransferStatTable::SLATE_BEGIN_ARGS(SClientOutboundTransferStatTable)
```

AST · строки 23–24

```
24 Пустое тело функции.
```

<a id="sym-140544"></a>

## UE::MultiUserServer::SClientOutboundTransferStatTable::SLATE_END_ARGS

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Table/SClientOutboundTransferStatTable.h, строка 25 · prototype

```
UE::MultiUserServer::SClientOutboundTransferStatTable::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-140545"></a>

## UE::MultiUserServer::SClientOutboundTransferStatTable::OnGenerateActivityRowWidget

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Table/SClientOutboundTransferStatTable.h, строка 36 · prototype

```
TSharedRef<ITableRow> UE::MultiUserServer::SClientOutboundTransferStatTable::OnGenerateActivityRowWidget(TSharedPtr<FOutboundTransferStatistics> InStats,const TSharedRef<STableViewBase> & OwnerTable) const
```

[Разбор связанной реализации](symbols-0141.md#sym-140541)

<a id="sym-140546"></a>

## UE::MultiUserServer::SClientOutboundTransferStatTable::OnTransferStatisticsUpdated

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Browser/Table/SClientOutboundTransferStatTable.h, строка 37 · prototype

```
void UE::MultiUserServer::SClientOutboundTransferStatTable::OnTransferStatisticsUpdated() const
```

[Разбор связанной реализации](symbols-0141.md#sym-140542)

<a id="sym-140547"></a>

## UE::MultiUserServer::FConcertClientsTabController::Init

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/ConcertClientsTabController.cpp, строка 22 · function

```
void UE::MultiUserServer::FConcertClientsTabController::Init(const FConcertComponentInitParams & Params)
```

AST · строки 22–36

```
24 Записывает в LogBuffer значение MakeShared<FGlobalLogSource>(UE::MultiUserServer::GlobalLogCapacity)
25 Записывает в AckTracker значение MakeShared<FLogAckTracker>(LogBuffer.ToSharedRef(), Params.Server->GetConcertServer())
27 Вызывает FGlobalTabmanager::Get()->RegisterTabSpawner( ConcertServerTabs::GetClientsTabID(), FOnSpawnTab::CreateRaw(this, &FConcertClientsTabController::SpawnClientsTab, Params.WindowController->GetRootWindow(), Params.Server) ) .SetDisplayName(LOCTEXT("ClientsTabTitle", "Clients")) .SetTooltipText(LOCTEXT("ClientsTooltipText", "View network statistics for connected clients.")) .SetIcon(FSlateIcon(FConcertServerStyle::GetStyleSetName(), TEXT("Concert.Icon.Client")) )
35 Вызывает Params.MainStack->AddTab(ConcertServerTabs::GetClientsTabID(), ETabState::OpenedTab)
```

<a id="sym-140548"></a>

## UE::MultiUserServer::FConcertClientsTabController::ShowConnectedClients

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/ConcertClientsTabController.cpp, строка 38 · function

```
void UE::MultiUserServer::FConcertClientsTabController::ShowConnectedClients(const FGuid & SessionId) const
```

AST · строки 38–42

```
40 Вызывает FGlobalTabmanager::Get()->TryInvokeTab(ConcertServerTabs::GetClientsTabID())
41 Вызывает ClientsView->ShowConnectedClients(SessionId)
```

<a id="sym-140549"></a>

## UE::MultiUserServer::FConcertClientsTabController::SpawnClientsTab

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/ConcertClientsTabController.cpp, строка 44 · function

```
TSharedRef<SDockTab> UE::MultiUserServer::FConcertClientsTabController::SpawnClientsTab(const FSpawnTabArgs & Args,TSharedPtr<SWindow> RootWindow,TSharedRef<IConcertSyncServer> Server)
```

AST · строки 44–56

```
46 Объявляет — const TSharedRef<SDockTab> DockTab = SNew(SDockTab) .Label(LOCTEXT("ClientsTabTitle", "Clients")) .TabRole(MajorTab) .CanEverClose(false);
50 Вызывает DockTab->SetContent( SAssignNew(ClientsView, SConcertClientsTabView, ConcertServerTabs::GetClientsTabID(), Server, LogBuffer.ToSharedRef()) .ConstructUnderMajorTab(DockTab) .ConstructUnderWindow(RootWindow) )
55 Возвращает DockTab
```

<a id="sym-140550"></a>

## UE::MultiUserServer::FConcertClientsTabController::Init

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/ConcertClientsTabController.h, строка 22 · prototype

```
void UE::MultiUserServer::FConcertClientsTabController::Init(const FConcertComponentInitParams & Params)
```

[Разбор связанной реализации](symbols-0141.md#sym-140547)

Комментарий исходника

```
~ Begin IConcertComponent Interface
```

<a id="sym-140551"></a>

## UE::MultiUserServer::FConcertClientsTabController::ShowConnectedClients

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/ConcertClientsTabController.h, строка 26 · prototype

```
void UE::MultiUserServer::FConcertClientsTabController::ShowConnectedClients(const FGuid & SessionId) const
```

[Разбор связанной реализации](symbols-0141.md#sym-140548)

Комментарий исходника

```
Highlights this tab and sets the client filter such that all connected clients of the given session ID are shown.
```

<a id="sym-140552"></a>

## UE::MultiUserServer::FConcertClientsTabController::SpawnClientsTab

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/ConcertClientsTabController.h, строка 38 · prototype

```
TSharedRef<SDockTab> UE::MultiUserServer::FConcertClientsTabController::SpawnClientsTab(const FSpawnTabArgs & Args,TSharedPtr<SWindow> RootWindow,TSharedRef<IConcertSyncServer>)
```

[Разбор связанной реализации](symbols-0141.md#sym-140549)

<a id="sym-140553"></a>

## UE::MultiUserServer::FConcertLogFilter_Ack::GetAllOptions

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/ConcertFrontendLogFilter_Ack.h, строка 15 · function

```
TSet<EConcertLogAckState> UE::MultiUserServer::FConcertLogFilter_Ack::GetAllOptions()
```

AST · строки 15–24

```
17 Возвращает { EConcertLogAckState::Ack, EConcertLogAckState::AckFailure, EConcertLogAckState::AckReceived, EConcertLogAckState::InProgress, EConcertLogAckState::NotNeeded }
```

<a id="sym-140554"></a>

## UE::MultiUserServer::FConcertLogFilter_Ack::GetOptionDisplayString

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/ConcertFrontendLogFilter_Ack.h, строка 26 · function

```
FString UE::MultiUserServer::FConcertLogFilter_Ack::GetOptionDisplayString(const EConcertLogAckState & Item)
```

AST · строки 26–37

```
28 Выбор ветви — switch(Item)
30   Ветка EConcertLogAckState::Ack
30     Возвращает TEXT("Ack")
31   Ветка EConcertLogAckState::AckFailure
31     Возвращает TEXT("Ack Failure")
32   Ветка EConcertLogAckState::AckReceived
32     Возвращает TEXT("Ack Received")
33   Ветка EConcertLogAckState::InProgress
33     Возвращает TEXT("In Progress")
34   Ветка EConcertLogAckState::NotNeeded
34     Возвращает TEXT("Not needed")
35   Ветка default
35     Вызывает checkNoEntry()
35     Возвращает {}
```

<a id="sym-140555"></a>

## UE::MultiUserServer::FConcertLogFilter_Ack::PassesFilter

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/ConcertFrontendLogFilter_Ack.h, строка 40 · function

```
bool UE::MultiUserServer::FConcertLogFilter_Ack::PassesFilter(const FConcertLogEntry & InItem) const
```

Возвращает результат IsItemAllowed с аргументами InItem.LogMetaData.AckState. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–43

```
42 Возвращает IsItemAllowed(InItem.LogMetaData.AckState)
```

<a id="sym-140556"></a>

## UE::MultiUserServer::FConcertFrontendLogFilter_Ack::FConcertFrontendLogFilter_Ack

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/ConcertFrontendLogFilter_Ack.h, строка 51 · function

```
UE::MultiUserServer::FConcertFrontendLogFilter_Ack::FConcertFrontendLogFilter_Ack(TSharedRef<FFilterCategory> FilterCategory)
```

AST · строки 51–53

```
52 Инициализирует — : TConcertFrontendLogFilter_BaseSetSelection<FConcertLogFilter_Ack>(MoveTemp(FilterCategory), NSLOCTEXT("UnrealMultiUserUI.Filter.Ack", "Name", "ACKs"))
53 Пустое тело функции.
```

<a id="sym-140557"></a>

## UE::MultiUserServer::FConcertFrontendLogFilter_Ack::GetName

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/ConcertFrontendLogFilter_Ack.h, строка 55 · function

```
FString UE::MultiUserServer::FConcertFrontendLogFilter_Ack::GetName() const
```

Возвращает результат TEXT с аргументами "Acknowledgement". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–55

```
55 Возвращает TEXT("Acknowledgement")
```

<a id="sym-140558"></a>

## UE::MultiUserServer::FConcertFrontendLogFilter_Ack::GetDisplayName

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/ConcertFrontendLogFilter_Ack.h, строка 56 · function

```
FText UE::MultiUserServer::FConcertFrontendLogFilter_Ack::GetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "UnrealMultiUserUI.FConcertFrontendLogFilter_Ack", "DisplayLabel", "Acknowledgement". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–56

```
56 Возвращает NSLOCTEXT("UnrealMultiUserUI.FConcertFrontendLogFilter_Ack", "DisplayLabel", "Acknowledgement")
```

<a id="sym-140559"></a>

## UE::MultiUserServer::TConcertLogFilter_BaseSetSelection::TConcertLogFilter_BaseSetSelection

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/ConcertFrontendLogFilter_BaseSetSelection.h, строка 29 · function

```
UE::MultiUserServer::TConcertLogFilter_BaseSetSelection::TConcertLogFilter_BaseSetSelection()
```

AST · строки 29–31

```
30 Инициализирует — : AllowedItems(TRealFilterImpl::GetAllOptions())
31 Пустое тело функции.
```

<a id="sym-140560"></a>

## UE::MultiUserServer::TConcertLogFilter_BaseSetSelection::AllowAll

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/ConcertFrontendLogFilter_BaseSetSelection.h, строка 33 · function

```
void UE::MultiUserServer::TConcertLogFilter_BaseSetSelection::AllowAll()
```

AST · строки 33–41

```
35 Объявляет — TSet<TSetType> Allowed = TRealFilterImpl::GetAllOptions();
36 Если (Allowed.Num() != AllowedItems.Num())
38   Записывает в AllowedItems значение MoveTemp(Allowed)
39   Вызывает OnChanged().Broadcast()
```

<a id="sym-140561"></a>

## UE::MultiUserServer::TConcertLogFilter_BaseSetSelection::DisallowAll

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/ConcertFrontendLogFilter_BaseSetSelection.h, строка 42 · function

```
void UE::MultiUserServer::TConcertLogFilter_BaseSetSelection::DisallowAll()
```

AST · строки 42–49

```
44 Если (AllowedItems.Num() > 0)
46   Вызывает AllowedItems.Reset()
47   Вызывает OnChanged().Broadcast()
```

<a id="sym-140562"></a>

## UE::MultiUserServer::TConcertLogFilter_BaseSetSelection::ToggleAll

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/ConcertFrontendLogFilter_BaseSetSelection.h, строка 50 · function

```
void UE::MultiUserServer::TConcertLogFilter_BaseSetSelection::ToggleAll(const TSet<TSetType> & ToToggle)
```

AST · строки 50–68

```
52 Перебор — for (const TSetType Item : ToToggle)
54   Если (IsItemAllowed(Item))
56     Вызывает DisallowItem(Item)
58   Иначе
60     Вызывает AllowItem(Item)
64 Если (ToToggle.Num() > 0)
66   Вызывает OnChanged().Broadcast()
```

<a id="sym-140563"></a>

## UE::MultiUserServer::TConcertLogFilter_BaseSetSelection::AllowItem

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/ConcertFrontendLogFilter_BaseSetSelection.h, строка 70 · function

```
void UE::MultiUserServer::TConcertLogFilter_BaseSetSelection::AllowItem(const TSetType & MessageTypeName)
```

AST · строки 70–77

```
72 Если (!AllowedItems.Contains(MessageTypeName))
74   Вызывает AllowedItems.Add(MessageTypeName)
75   Вызывает OnChanged().Broadcast()
```

<a id="sym-140564"></a>

## UE::MultiUserServer::TConcertLogFilter_BaseSetSelection::DisallowItem

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/ConcertFrontendLogFilter_BaseSetSelection.h, строка 78 · function

```
void UE::MultiUserServer::TConcertLogFilter_BaseSetSelection::DisallowItem(const TSetType & MessageTypeName)
```

AST · строки 78–85

```
80 Если (AllowedItems.Contains(MessageTypeName))
82   Вызывает AllowedItems.Remove(MessageTypeName)
83   Вызывает OnChanged().Broadcast()
```

<a id="sym-140565"></a>

## UE::MultiUserServer::TConcertLogFilter_BaseSetSelection::IsItemAllowed

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/ConcertFrontendLogFilter_BaseSetSelection.h, строка 87 · function

```
bool UE::MultiUserServer::TConcertLogFilter_BaseSetSelection::IsItemAllowed(const TSetType & MessageTypeName) const
```

Возвращает результат AllowedItems.Contains с аргументами MessageTypeName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–90

```
89 Возвращает AllowedItems.Contains(MessageTypeName)
```

<a id="sym-140566"></a>

## UE::MultiUserServer::TConcertLogFilter_BaseSetSelection::AreAllAllowed

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/ConcertFrontendLogFilter_BaseSetSelection.h, строка 91 · function

```
bool UE::MultiUserServer::TConcertLogFilter_BaseSetSelection::AreAllAllowed() const
```

AST · строки 91–94

```
93 Возвращает AllowedItems.Num() == TRealFilterImpl::GetAllOptions().Num()
```

<a id="sym-140567"></a>

## UE::MultiUserServer::TConcertLogFilter_BaseSetSelection::GetNumSelected

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/ConcertFrontendLogFilter_BaseSetSelection.h, строка 95 · function

```
uint8 UE::MultiUserServer::TConcertLogFilter_BaseSetSelection::GetNumSelected() const
```

Возвращает результат AllowedItems.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–95

```
95 Возвращает AllowedItems.Num()
```

<a id="sym-140568"></a>

## UE::MultiUserServer::TConcertLogFilter_BaseSetSelection::OnChanged

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/ConcertFrontendLogFilter_BaseSetSelection.h, строка 97 · function

```
FChangedEvent & UE::MultiUserServer::TConcertLogFilter_BaseSetSelection::OnChanged()
```

Границы Ctags · строки 97–97

```
97 Возвращает ChangedEvent
```

<a id="sym-140569"></a>

## UE::MultiUserServer::TConcertFrontendLogFilter_BaseSetSelection::TConcertFrontendLogFilter_BaseSetSelection

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/ConcertFrontendLogFilter_BaseSetSelection.h, строка 112 · function

```
UE::MultiUserServer::TConcertFrontendLogFilter_BaseSetSelection::TConcertFrontendLogFilter_BaseSetSelection(TSharedRef<FFilterCategory> FilterCategory,FText FilterName)
```

AST · строки 112–114

```
113 Инициализирует — : Super(MoveTemp(FilterCategory))
114 Пустое тело функции.
```

<a id="sym-140570"></a>

## UE::MultiUserServer::TConcertFrontendLogFilter_BaseSetSelection::ExposeEditWidgets

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/ConcertFrontendLogFilter_BaseSetSelection.h, строка 116 · function

```
void UE::MultiUserServer::TConcertFrontendLogFilter_BaseSetSelection::ExposeEditWidgets(FMenuBuilder & MenuBuilder)
```

AST · строки 116–165

```
118 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("BaseSetSelection.SelectAll.", "Select all"), LOCTEXT("BaseSetSelection.SelectAll.Tooltip", "Allows all items"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this](){ this->Implementation.AllowAll(); }), FCanExecuteAction::CreateLambda([] { return true; }), FIsActionChecked()), NAME_None, EUserInterfaceActionType::Button )
129 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("BaseSetSelection.DeselectAll.", "Deselect all"), LOCTEXT("BaseSetSelection.DeelectAll.Tooltip", "Disallows all items"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this](){ this->Implementation.DisallowAll(); }), FCanExecuteAction::CreateLambda([] { return true; }), FIsActionChecked()), NAME_None, EUserInterfaceActionType::Button )
141 Перебор — for (const TItemType& Item : TRealFilterImpl::GetAllOptions())
143   Вызывает MenuBuilder.AddMenuEntry( FText::FromString(TRealFilterImpl::GetOptionDisplayString(Item)), FText::GetEmpty(), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this, Item]() { if (this->Implementation.IsItemAllowed(Item)) { this->Implementation.DisallowItem(Item); } else { this->Implementation.AllowItem(Item); } }), FCanExecuteAction::CreateLambda([] { return true; }), FIsActionChecked::CreateLambda([this, Item]() { return this->Implementation.IsItemAllowed(Item); })), NAME_None, EUserInterfaceActionType::ToggleButton )
```

<a id="sym-140571"></a>

## UE::MultiUserServer::TConcertFrontendLogFilter_BaseSetSelection::ExposeEditWidgets::__anonae98003a0102

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/ConcertFrontendLogFilter_BaseSetSelection.h, строка 123 · function

```
UE::MultiUserServer::TConcertFrontendLogFilter_BaseSetSelection::ExposeEditWidgets::__anonae98003a0102()
```

Лямбда AST · строки 123–123

```
123 Захват лямбды — [this]
123 Вызывает this->Implementation.AllowAll()
```

<a id="sym-140572"></a>

## UE::MultiUserServer::TConcertFrontendLogFilter_BaseSetSelection::ExposeEditWidgets::__anonae98003a0202

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/ConcertFrontendLogFilter_BaseSetSelection.h, строка 124 · function

```
UE::MultiUserServer::TConcertFrontendLogFilter_BaseSetSelection::ExposeEditWidgets::__anonae98003a0202
```

Лямбда AST · строки 124–124

```
124 Захват лямбды — []
124 Возвращает true
```

<a id="sym-140573"></a>

## UE::MultiUserServer::TConcertFrontendLogFilter_BaseSetSelection::ExposeEditWidgets::__anonae98003a0302

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/ConcertFrontendLogFilter_BaseSetSelection.h, строка 134 · function

```
UE::MultiUserServer::TConcertFrontendLogFilter_BaseSetSelection::ExposeEditWidgets::__anonae98003a0302()
```

Лямбда AST · строки 134–134

```
134 Захват лямбды — [this]
134 Вызывает this->Implementation.DisallowAll()
```

<a id="sym-140574"></a>

## UE::MultiUserServer::TConcertFrontendLogFilter_BaseSetSelection::ExposeEditWidgets::__anonae98003a0402

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/ConcertFrontendLogFilter_BaseSetSelection.h, строка 135 · function

```
UE::MultiUserServer::TConcertFrontendLogFilter_BaseSetSelection::ExposeEditWidgets::__anonae98003a0402
```

Лямбда AST · строки 135–135

```
135 Захват лямбды — []
135 Возвращает true
```

<a id="sym-140575"></a>

## UE::MultiUserServer::TConcertFrontendLogFilter_BaseSetSelection::ExposeEditWidgets::__anonae98003a0502

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/ConcertFrontendLogFilter_BaseSetSelection.h, строка 149 · function

```
UE::MultiUserServer::TConcertFrontendLogFilter_BaseSetSelection::ExposeEditWidgets::__anonae98003a0502()
```

Лямбда AST · строки 149–158

```
148 Захват лямбды — [this, Item]
150 Если (this->Implementation.IsItemAllowed(Item))
152   Вызывает this->Implementation.DisallowItem(Item)
154 Иначе
156   Вызывает this->Implementation.AllowItem(Item)
```

<a id="sym-140576"></a>

## UE::MultiUserServer::TConcertFrontendLogFilter_BaseSetSelection::ExposeEditWidgets::__anonae98003a0602

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/ConcertFrontendLogFilter_BaseSetSelection.h, строка 159 · function

```
UE::MultiUserServer::TConcertFrontendLogFilter_BaseSetSelection::ExposeEditWidgets::__anonae98003a0602
```

Лямбда AST · строки 159–159

```
159 Захват лямбды — []
159 Возвращает true
```

<a id="sym-140577"></a>

## UE::MultiUserServer::TConcertFrontendLogFilter_BaseSetSelection::ExposeEditWidgets::__anonae98003a0702

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/ConcertFrontendLogFilter_BaseSetSelection.h, строка 160 · function

```
UE::MultiUserServer::TConcertFrontendLogFilter_BaseSetSelection::ExposeEditWidgets::__anonae98003a0702()
```

Лямбда AST · строки 160–160

```
160 Захват лямбды — [this, Item]
160 Возвращает this->Implementation.IsItemAllowed(Item)
```

<a id="sym-140578"></a>

## UE::MultiUserServer::FConcertLogFilter_Client::PassesFilter

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/ConcertFrontendLogFilter_Client.cpp, строка 10 · function

```
bool UE::MultiUserServer::FConcertLogFilter_Client::PassesFilter(const FConcertLogEntry & InItem) const
```

AST · строки 10–14

```
12 Возвращает AllowedClientMessagingNodeId == EndpointCache->TranslateEndpointIdToNodeId(InItem.Log.OriginEndpointId) || AllowedClientMessagingNodeId == EndpointCache->TranslateEndpointIdToNodeId(InItem.Log.DestinationEndpointId)
```

<a id="sym-140579"></a>

## UE::MultiUserServer::FConcertLogFilter_Client::FConcertLogFilter_Client

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/ConcertFrontendLogFilter_Client.h, строка 19 · function

```
UE::MultiUserServer::FConcertLogFilter_Client::FConcertLogFilter_Client(const FGuid & SingleAllowedId,TSharedRef<FEndpointToUserNameCache> EndpointCache)
```

AST · строки 19–22

```
20 Инициализирует — : AllowedClientMessagingNodeId(SingleAllowedId) , EndpointCache(MoveTemp(EndpointCache))
22 Пустое тело функции.
```

<a id="sym-140580"></a>

## UE::MultiUserServer::FConcertLogFilter_Client::PassesFilter

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/ConcertFrontendLogFilter_Client.h, строка 25 · prototype

```
bool UE::MultiUserServer::FConcertLogFilter_Client::PassesFilter(const FConcertLogEntry & InItem) const
```

[Разбор связанной реализации](symbols-0141.md#sym-140578)

Комментарий исходника

```
~ Begin FConcertLogFilter Interface
```

<a id="sym-140581"></a>

## UE::MultiUserServer::FConcertLogFilter_Client::OnChanged

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/ConcertFrontendLogFilter_Client.h, строка 26 · function

```
FChangedEvent & UE::MultiUserServer::FConcertLogFilter_Client::OnChanged()
```

Границы Ctags · строки 26–26

```
26 Возвращает ChangedEvent
```

<a id="sym-140582"></a>

## UE::MultiUserServer::FConcertLogFilter_MessageAction::GetAllOptions

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/ConcertFrontendLogFilter_MessageAction.h, строка 16 · function

```
TSet<FName> UE::MultiUserServer::FConcertLogFilter_MessageAction::GetAllOptions()
```

Возвращает результат MessageActionUtils::GetAllMessageActionNames без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–19

```
18 Возвращает MessageActionUtils::GetAllMessageActionNames()
```

<a id="sym-140583"></a>

## UE::MultiUserServer::FConcertLogFilter_MessageAction::GetOptionDisplayString

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/ConcertFrontendLogFilter_MessageAction.h, строка 21 · function

```
FString UE::MultiUserServer::FConcertLogFilter_MessageAction::GetOptionDisplayString(const FName & Item)
```

Возвращает результат MessageActionUtils::GetActionDisplayString с аргументами Item. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает MessageActionUtils::GetActionDisplayString(Item)
```

<a id="sym-140584"></a>

## UE::MultiUserServer::FConcertLogFilter_MessageAction::PassesFilter

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/ConcertFrontendLogFilter_MessageAction.h, строка 27 · function

```
bool UE::MultiUserServer::FConcertLogFilter_MessageAction::PassesFilter(const FConcertLogEntry & InItem) const
```

AST · строки 27–30

```
29 Возвращает IsItemAllowed(MessageActionUtils::ConvertActionToName(InItem.Log.MessageAction))
```

<a id="sym-140585"></a>

## UE::MultiUserServer::FConcertFrontendLogFilter_MessageAction::FConcertFrontendLogFilter_MessageAction

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/ConcertFrontendLogFilter_MessageAction.h, строка 38 · function

```
UE::MultiUserServer::FConcertFrontendLogFilter_MessageAction::FConcertFrontendLogFilter_MessageAction(TSharedRef<FFilterCategory> FilterCategory)
```

AST · строки 38–40

```
39 Инициализирует — : TConcertFrontendLogFilter_BaseSetSelection<FConcertLogFilter_MessageAction>(MoveTemp(FilterCategory), NSLOCTEXT("UnrealMultiUserUI.Filter.MessageAction", "Name", "Actions"))
40 Пустое тело функции.
```

<a id="sym-140586"></a>

## UE::MultiUserServer::FConcertFrontendLogFilter_MessageAction::GetName

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/ConcertFrontendLogFilter_MessageAction.h, строка 42 · function

```
FString UE::MultiUserServer::FConcertFrontendLogFilter_MessageAction::GetName() const
```

Возвращает результат TEXT с аргументами "Message Action". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–42

```
42 Возвращает TEXT("Message Action")
```

<a id="sym-140587"></a>

## UE::MultiUserServer::FConcertFrontendLogFilter_MessageAction::GetDisplayName

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/ConcertFrontendLogFilter_MessageAction.h, строка 43 · function

```
FText UE::MultiUserServer::FConcertFrontendLogFilter_MessageAction::GetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "UnrealMultiUserUI.FConcertFrontendLogFilter_MessageAction", "DisplayLabel", "Action". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–43

```
43 Возвращает NSLOCTEXT("UnrealMultiUserUI.FConcertFrontendLogFilter_MessageAction", "DisplayLabel", "Action")
```

<a id="sym-140588"></a>

## UE::MultiUserServer::FConcertLogFilter_MessageType::GetAllOptions

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/ConcertFrontendLogFilter_MessageType.h, строка 16 · function

```
TSet<FName> UE::MultiUserServer::FConcertLogFilter_MessageType::GetAllOptions()
```

Возвращает результат MessageTypeUtils::GetAllMessageTypeNames без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–19

```
18 Возвращает MessageTypeUtils::GetAllMessageTypeNames()
```

<a id="sym-140589"></a>

## UE::MultiUserServer::FConcertLogFilter_MessageType::GetOptionDisplayString

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/ConcertFrontendLogFilter_MessageType.h, строка 21 · function

```
FString UE::MultiUserServer::FConcertLogFilter_MessageType::GetOptionDisplayString(const FName & Item)
```

Возвращает результат MessageTypeUtils::SanitizeMessageTypeName с аргументами Item. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает MessageTypeUtils::SanitizeMessageTypeName(Item)
```

<a id="sym-140590"></a>

## UE::MultiUserServer::FConcertLogFilter_MessageType::PassesFilter

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/ConcertFrontendLogFilter_MessageType.h, строка 27 · function

```
bool UE::MultiUserServer::FConcertLogFilter_MessageType::PassesFilter(const FConcertLogEntry & InItem) const
```

Возвращает результат IsItemAllowed с аргументами InItem.Log.MessageTypeName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает IsItemAllowed(InItem.Log.MessageTypeName)
```

<a id="sym-140591"></a>

## UE::MultiUserServer::FConcertFrontendLogFilter_MessageType::FConcertFrontendLogFilter_MessageType

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/ConcertFrontendLogFilter_MessageType.h, строка 42 · function

```
UE::MultiUserServer::FConcertFrontendLogFilter_MessageType::FConcertFrontendLogFilter_MessageType(TSharedRef<FFilterCategory> FilterCategory)
```

AST · строки 42–44

```
43 Инициализирует — : TConcertFrontendLogFilter_BaseSetSelection<FConcertLogFilter_MessageType>(MoveTemp(FilterCategory), NSLOCTEXT("UnrealMultiUserUI.Filter.MessageType", "Name", "Message Type"))
44 Пустое тело функции.
```

<a id="sym-140592"></a>

## UE::MultiUserServer::FConcertFrontendLogFilter_MessageType::GetName

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/ConcertFrontendLogFilter_MessageType.h, строка 46 · function

```
FString UE::MultiUserServer::FConcertFrontendLogFilter_MessageType::GetName() const
```

Возвращает результат TEXT с аргументами "Message Type". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–46

```
46 Возвращает TEXT("Message Type")
```

<a id="sym-140593"></a>

## UE::MultiUserServer::FConcertFrontendLogFilter_MessageType::GetDisplayName

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/ConcertFrontendLogFilter_MessageType.h, строка 47 · function

```
FText UE::MultiUserServer::FConcertFrontendLogFilter_MessageType::GetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "UnrealMultiUserUI.FConcertFrontendLogFilter_MessageType", "DisplayLabel", "Type". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–47

```
47 Возвращает NSLOCTEXT("UnrealMultiUserUI.FConcertFrontendLogFilter_MessageType", "DisplayLabel", "Type")
```

<a id="sym-140594"></a>

## UE::MultiUserServer::FConcertLogFilter_Size::PassesFilter

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/ConcertFrontendLogFilter_Size.cpp, строка 14 · function

```
bool UE::MultiUserServer::FConcertLogFilter_Size::PassesFilter(const FConcertLogEntry & InItem) const
```

AST · строки 14–30

```
16 Вызывает check(InItem.Log.CustomPayloadUncompressedByteSize >= 0)
19 Объявляет — const uint32 ComparisionSizeInBytes = FUnitConversion::Convert(SizeInBytes, DataUnit, EUnit::Bytes);
20 Выбор ветви — switch (FilterMode)
22   Ветка ESizeFilterMode::LessThanOrEqual
23     Возвращает ComparisionSizeInBytes >= static_cast<uint32>(InItem.Log.CustomPayloadUncompressedByteSize)
24   Ветка ESizeFilterMode::BiggerThanOrEqual
25     Возвращает ComparisionSizeInBytes <= static_cast<uint32>(InItem.Log.CustomPayloadUncompressedByteSize)
26   Ветка default
27     Вызывает checkNoEntry()
28     Возвращает false
```

<a id="sym-140595"></a>

## UE::MultiUserServer::FConcertLogFilter_Size::SetOperator

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/ConcertFrontendLogFilter_Size.cpp, строка 32 · function

```
void UE::MultiUserServer::FConcertLogFilter_Size::SetOperator(ESizeFilterMode Operator)
```

AST · строки 32–39

```
34 Если (FilterMode != Operator)
36   Записывает в FilterMode значение Operator
37   Вызывает OnChanged().Broadcast()
```

<a id="sym-140596"></a>

## UE::MultiUserServer::FConcertLogFilter_Size::SetSizeInBytes

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/ConcertFrontendLogFilter_Size.cpp, строка 41 · function

```
void UE::MultiUserServer::FConcertLogFilter_Size::SetSizeInBytes(uint32 NewSizeInBytes)
```

AST · строки 41–48

```
43 Если (NewSizeInBytes != SizeInBytes)
45   Записывает в SizeInBytes значение NewSizeInBytes
46   Вызывает OnChanged().Broadcast()
```

<a id="sym-140597"></a>

## UE::MultiUserServer::FConcertLogFilter_Size::SetDataUnit

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/ConcertFrontendLogFilter_Size.cpp, строка 50 · function

```
void UE::MultiUserServer::FConcertLogFilter_Size::SetDataUnit(EUnit NewUnit)
```

AST · строки 50–57

```
52 Если (DataUnit != NewUnit && ensure(GetAllowedUnits().Contains(NewUnit)))
54   Записывает в DataUnit значение NewUnit
55   Вызывает OnChanged().Broadcast()
```

<a id="sym-140598"></a>

## UE::MultiUserServer::FConcertFrontendLogFilter_Size::FConcertFrontendLogFilter_Size

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/ConcertFrontendLogFilter_Size.cpp, строка 59 · function

```
UE::MultiUserServer::FConcertFrontendLogFilter_Size::FConcertFrontendLogFilter_Size(TSharedRef<FFilterCategory> FilterCategory)
```

AST · строки 59–61

```
60 Инициализирует — : Super(MoveTemp(FilterCategory))
61 Пустое тело функции.
```

<a id="sym-140599"></a>

## UE::MultiUserServer::FConcertFrontendLogFilter_Size::ExposeEditWidgets

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/ConcertFrontendLogFilter_Size.cpp, строка 63 · function

```
void UE::MultiUserServer::FConcertFrontendLogFilter_Size::ExposeEditWidgets(FMenuBuilder & MenuBuilder)
```

AST · строки 63–108

```
65 Объявляет — using namespace ConcertFilterUtils;
67 Объявляет — constexpr float MenuWidth = 100.f;
68 Вызывает TRadialMenuBuilder<ESizeFilterMode>::AddRadialSubMenu( MenuBuilder, LOCTEXT("Operator", "Operator"), TAttribute<ESizeFilterMode>::CreateLambda([this](){ return Implementation.GetOperator(); }), TArray<ESizeFilterMode>{ ESizeFilterMode::BiggerThanOrEqual, ESizeFilterMode::LessThanOrEqual }, TRadialMenuBuilder<ESizeFilterMode>::FItemToText::CreateLambda([this](const ESizeFilterMode& Operator) { switch (Operator) { case ESizeFilterMode::BiggerThanOrEqual: return LOCTEXT("BiggerThanOrEqual.Text", ">= (Greater)") ; case ESizeFilterMode::LessThanOrEqual: return LOCTEXT("LessThanOrEqual.Text", "<= (Less)") ; default: return FText::GetEmpty(); } }), TRadialMenuBuilder<ESizeFilterMode>::FOnSelectItem::CreateLambda([this](const ESizeFilterMode& Operator) { Implementation.SetOperator(Operator); }), MenuWidth)
87 Объявляет — const TSharedRef<SWidget> SizeWidget = SNew(SNumericEntryBox<uint32>) .AllowSpin(true) .MinDesiredValueWidth(30) .MaxSliderValue(1000) .OnValueChanged_Lambda([this](uint32 NewValue){ Implementation.SetSizeInBytes(NewValue); }) .Value_Lambda([this](){ return Implementation.GetSizeInBytes(); });
93 Вызывает MenuBuilder.AddWidget(SetMenuWidgetWidth(SizeWidget), LOCTEXT("Size", "Size"), true)
95 Вызывает TRadialMenuBuilder<EUnit>::AddRadialSubMenu( MenuBuilder, LOCTEXT("Unit", "Unit"), TAttribute<EUnit>::CreateLambda([this](){ return Implementation.GetDataUnit(); }), TArray<EUnit>{ EUnit::Bytes, EUnit::Kilobytes, EUnit::Megabytes }, TRadialMenuBuilder<EUnit>::FItemToText::CreateLambda([this](const EUnit& Unit) { return FText::FromString(FUnitConversion::GetUnitDisplayString(Unit)); }), TRadialMenuBuilder<EUnit>::FOnSelectItem::CreateLambda([this](const EUnit& Unit) { Implementation.SetDataUnit(Unit); }), MenuWidth)
```

<a id="sym-140600"></a>

## UE::MultiUserServer::FConcertFrontendLogFilter_Size::ExposeEditWidgets::__anon0ac819630102

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/ConcertFrontendLogFilter_Size.cpp, строка 71 · function

```
UE::MultiUserServer::FConcertFrontendLogFilter_Size::ExposeEditWidgets::__anon0ac819630102()
```

Лямбда AST · строки 71–71

```
71 Захват лямбды — [this]
71 Возвращает Implementation.GetOperator()
```

<a id="sym-140601"></a>

## UE::MultiUserServer::FConcertFrontendLogFilter_Size::ExposeEditWidgets::__anon0ac819630202

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/ConcertFrontendLogFilter_Size.cpp, строка 74 · function

```
UE::MultiUserServer::FConcertFrontendLogFilter_Size::ExposeEditWidgets::__anon0ac819630202(const ESizeFilterMode& Operator)
```

Лямбда AST · строки 74–81

```
73 Захват лямбды — [this]
75 Выбор ветви — switch (Operator)
77   Ветка ESizeFilterMode::BiggerThanOrEqual
77     Возвращает LOCTEXT("BiggerThanOrEqual.Text", ">= (Greater)")
78   Ветка ESizeFilterMode::LessThanOrEqual
78     Возвращает LOCTEXT("LessThanOrEqual.Text", "<= (Less)")
79   Ветка default
79     Возвращает FText::GetEmpty()
```

<a id="sym-140602"></a>

## UE::MultiUserServer::FConcertFrontendLogFilter_Size::ExposeEditWidgets::__anon0ac819630302

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/ConcertFrontendLogFilter_Size.cpp, строка 83 · function

```
UE::MultiUserServer::FConcertFrontendLogFilter_Size::ExposeEditWidgets::__anon0ac819630302(const ESizeFilterMode& Operator)
```

Лямбда AST · строки 83–85

```
82 Захват лямбды — [this]
84 Вызывает Implementation.SetOperator(Operator)
```

<a id="sym-140603"></a>

## UE::MultiUserServer::FConcertFrontendLogFilter_Size::ExposeEditWidgets::__anon0ac819630402

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/ConcertFrontendLogFilter_Size.cpp, строка 91 · function

```
UE::MultiUserServer::FConcertFrontendLogFilter_Size::ExposeEditWidgets::__anon0ac819630402(uint32 NewValue)
```

Лямбда AST · строки 91–91

```
91 Захват лямбды — [this]
91 Вызывает Implementation.SetSizeInBytes(NewValue)
```

<a id="sym-140604"></a>

## UE::MultiUserServer::FConcertFrontendLogFilter_Size::ExposeEditWidgets::__anon0ac819630502

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/ConcertFrontendLogFilter_Size.cpp, строка 92 · function

```
UE::MultiUserServer::FConcertFrontendLogFilter_Size::ExposeEditWidgets::__anon0ac819630502()
```

Лямбда AST · строки 92–92

```
92 Захват лямбды — [this]
92 Возвращает Implementation.GetSizeInBytes()
```

<a id="sym-140605"></a>

## UE::MultiUserServer::FConcertFrontendLogFilter_Size::ExposeEditWidgets::__anon0ac819630602

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/ConcertFrontendLogFilter_Size.cpp, строка 98 · function

```
UE::MultiUserServer::FConcertFrontendLogFilter_Size::ExposeEditWidgets::__anon0ac819630602()
```

Лямбда AST · строки 98–98

```
98 Захват лямбды — [this]
98 Возвращает Implementation.GetDataUnit()
```

<a id="sym-140606"></a>

## UE::MultiUserServer::FConcertFrontendLogFilter_Size::ExposeEditWidgets::__anon0ac819630702

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/ConcertFrontendLogFilter_Size.cpp, строка 101 · function

```
UE::MultiUserServer::FConcertFrontendLogFilter_Size::ExposeEditWidgets::__anon0ac819630702(const EUnit& Unit)
```

Лямбда AST · строки 101–103

```
100 Захват лямбды — [this]
102 Возвращает FText::FromString(FUnitConversion::GetUnitDisplayString(Unit))
```

<a id="sym-140607"></a>

## UE::MultiUserServer::FConcertFrontendLogFilter_Size::ExposeEditWidgets::__anon0ac819630802

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/ConcertFrontendLogFilter_Size.cpp, строка 105 · function

```
UE::MultiUserServer::FConcertFrontendLogFilter_Size::ExposeEditWidgets::__anon0ac819630802(const EUnit& Unit)
```

Лямбда AST · строки 105–107

```
104 Захват лямбды — [this]
106 Вызывает Implementation.SetDataUnit(Unit)
```

<a id="sym-140608"></a>

## UE::MultiUserServer::FConcertLogFilter_Size::PassesFilter

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/ConcertFrontendLogFilter_Size.h, строка 28 · prototype

```
bool UE::MultiUserServer::FConcertLogFilter_Size::PassesFilter(const FConcertLogEntry & InItem) const
```

[Разбор связанной реализации](symbols-0141.md#sym-140594)

Комментарий исходника

```
~ Begin FConcertLogFilter Interface
```

<a id="sym-140609"></a>

## UE::MultiUserServer::FConcertLogFilter_Size::OnChanged

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/ConcertFrontendLogFilter_Size.h, строка 29 · function

```
FChangedEvent & UE::MultiUserServer::FConcertLogFilter_Size::OnChanged()
```

Границы Ctags · строки 29–29

```
29 Возвращает ChangedEvent
```

<a id="sym-140610"></a>

## UE::MultiUserServer::FConcertLogFilter_Size::SetOperator

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/ConcertFrontendLogFilter_Size.h, строка 32 · prototype

```
void UE::MultiUserServer::FConcertLogFilter_Size::SetOperator(ESizeFilterMode Operator)
```

[Разбор связанной реализации](symbols-0141.md#sym-140595)

<a id="sym-140611"></a>

## UE::MultiUserServer::FConcertLogFilter_Size::SetSizeInBytes

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/ConcertFrontendLogFilter_Size.h, строка 33 · prototype

```
void UE::MultiUserServer::FConcertLogFilter_Size::SetSizeInBytes(uint32 NewSizeInBytes)
```

[Разбор связанной реализации](symbols-0141.md#sym-140596)

<a id="sym-140612"></a>

## UE::MultiUserServer::FConcertLogFilter_Size::SetDataUnit

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/ConcertFrontendLogFilter_Size.h, строка 34 · prototype

```
void UE::MultiUserServer::FConcertLogFilter_Size::SetDataUnit(EUnit NewUnit)
```

[Разбор связанной реализации](symbols-0141.md#sym-140597)

<a id="sym-140613"></a>

## UE::MultiUserServer::FConcertLogFilter_Size::GetOperator

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/ConcertFrontendLogFilter_Size.h, строка 36 · function

```
ESizeFilterMode UE::MultiUserServer::FConcertLogFilter_Size::GetOperator() const
```

AST · строки 36–36

```
36 Возвращает FilterMode
```

<a id="sym-140614"></a>

## UE::MultiUserServer::FConcertLogFilter_Size::GetSizeInBytes

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/ConcertFrontendLogFilter_Size.h, строка 37 · function

```
uint32 UE::MultiUserServer::FConcertLogFilter_Size::GetSizeInBytes() const
```

AST · строки 37–37

```
37 Возвращает SizeInBytes
```

<a id="sym-140615"></a>

## UE::MultiUserServer::FConcertLogFilter_Size::GetDataUnit

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/ConcertFrontendLogFilter_Size.h, строка 38 · function

```
EUnit UE::MultiUserServer::FConcertLogFilter_Size::GetDataUnit() const
```

AST · строки 38–38

```
38 Возвращает DataUnit
```

<a id="sym-140616"></a>

## UE::MultiUserServer::FConcertLogFilter_Size::GetAllowedUnits

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/ConcertFrontendLogFilter_Size.h, строка 39 · function

```
TSet<EUnit> UE::MultiUserServer::FConcertLogFilter_Size::GetAllowedUnits() const
```

AST · строки 39–39

```
39 Возвращает { EUnit::Bytes, EUnit::Kilobytes, EUnit::Megabytes }
```

<a id="sym-140617"></a>

## UE::MultiUserServer::FConcertFrontendLogFilter_Size::FConcertFrontendLogFilter_Size

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/ConcertFrontendLogFilter_Size.h, строка 55 · prototype

```
UE::MultiUserServer::FConcertFrontendLogFilter_Size::FConcertFrontendLogFilter_Size(TSharedRef<FFilterCategory> FilterCategory)
```

[Разбор связанной реализации](symbols-0141.md#sym-140598)

<a id="sym-140618"></a>

## UE::MultiUserServer::FConcertFrontendLogFilter_Size::GetName

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/ConcertFrontendLogFilter_Size.h, строка 57 · function

```
FString UE::MultiUserServer::FConcertFrontendLogFilter_Size::GetName() const
```

Возвращает результат TEXT с аргументами "Size". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–57

```
57 Возвращает TEXT("Size")
```

<a id="sym-140619"></a>

## UE::MultiUserServer::FConcertFrontendLogFilter_Size::GetDisplayName

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/ConcertFrontendLogFilter_Size.h, строка 58 · function

```
FText UE::MultiUserServer::FConcertFrontendLogFilter_Size::GetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "UnrealMultiUserUI.FConcertFrontendLogFilter_Size", "DisplayLabel", "Size". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–58

```
58 Возвращает NSLOCTEXT("UnrealMultiUserUI.FConcertFrontendLogFilter_Size", "DisplayLabel", "Size")
```

<a id="sym-140620"></a>

## UE::MultiUserServer::FConcertFrontendLogFilter_Size::ExposeEditWidgets

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/ConcertFrontendLogFilter_Size.h, строка 60 · prototype

```
void UE::MultiUserServer::FConcertFrontendLogFilter_Size::ExposeEditWidgets(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0141.md#sym-140599)

<a id="sym-140621"></a>

## UE::MultiUserServer::FConcertLogFilter_TextSearch::FConcertLogFilter_TextSearch

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/ConcertFrontendLogFilter_TextSearch.h, строка 18 · function

```
UE::MultiUserServer::FConcertLogFilter_TextSearch::FConcertLogFilter_TextSearch(TSharedRef<FConcertLogTokenizer> Tokenizer)
```

AST · строки 18–20

```
19 Инициализирует — : Tokenizer(MoveTemp(Tokenizer))
20 Пустое тело функции.
```

<a id="sym-140622"></a>

## UE::MultiUserServer::FConcertLogFilter_TextSearch::GenerateSearchTerms

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/ConcertFrontendLogFilter_TextSearch.h, строка 22 · function

```
void UE::MultiUserServer::FConcertLogFilter_TextSearch::GenerateSearchTerms(const FConcertLogEntry & InItem,TArray<FString> & OutTerms) const
```

AST · строки 22–28

```
24 Цикл — for (TFieldIterator<const FProperty> PropertyIt(FConcertLog::StaticStruct()); PropertyIt; ++PropertyIt)
26   Вызывает OutTerms.Add(Tokenizer->Tokenize(InItem.Log, **PropertyIt))
```

<a id="sym-140623"></a>

## UE::MultiUserServer::FConcertFrontendLogFilter_TextSearch::FConcertFrontendLogFilter_TextSearch

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/ConcertFrontendLogFilter_TextSearch.h, строка 42 · function

```
UE::MultiUserServer::FConcertFrontendLogFilter_TextSearch::FConcertFrontendLogFilter_TextSearch(TSharedPtr<FFilterCategory> InCategory,TSharedRef<FConcertLogTokenizer> Tokenizer)
```

AST · строки 42–44

```
43 Инициализирует — : Super(MoveTemp(InCategory), MoveTemp(Tokenizer))
44 Пустое тело функции.
```

<a id="sym-140624"></a>

## UE::MultiUserServer::FConcertLogFilter_Time::FConcertLogFilter_Time

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/ConcertFrontendLogFilter_Time.cpp, строка 14 · function

```
UE::MultiUserServer::FConcertLogFilter_Time::FConcertLogFilter_Time(ETimeFilter FilterMode)
```

AST · строки 14–18

```
15 Инициализирует — : FilterMode(FilterMode) // Make the filter allow everything by default , Time(MakeResetTime())
18 Пустое тело функции.
```

<a id="sym-140625"></a>

## UE::MultiUserServer::FConcertLogFilter_Time::ResetToInfiniteTime

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/ConcertFrontendLogFilter_Time.cpp, строка 20 · function

```
void UE::MultiUserServer::FConcertLogFilter_Time::ResetToInfiniteTime()
```

AST · строки 20–23

```
22 Вызывает SetTime(MakeResetTime())
```

<a id="sym-140626"></a>

## UE::MultiUserServer::FConcertLogFilter_Time::MakeResetTime

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/ConcertFrontendLogFilter_Time.cpp, строка 25 · function

```
FDateTime UE::MultiUserServer::FConcertLogFilter_Time::MakeResetTime() const
```

AST · строки 25–28

```
27 Возвращает FilterMode == ETimeFilter::AllowAfter ? FDateTime() : FDateTime::MaxValue()
```

<a id="sym-140627"></a>

## UE::MultiUserServer::FConcertLogFilter_Time::PassesFilter

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/ConcertFrontendLogFilter_Time.cpp, строка 30 · function

```
bool UE::MultiUserServer::FConcertLogFilter_Time::PassesFilter(const FConcertLogEntry & InItem) const
```

AST · строки 30–40

```
32 Выбор ветви — switch (FilterMode)
34   Ветка ETimeFilter::AllowAfter
34     Возвращает InItem.Log.Timestamp >= Time
35   Ветка ETimeFilter::AllowBefore
35     Возвращает InItem.Log.Timestamp <= Time
36   Ветка default
37     Вызывает checkNoEntry()
38     Возвращает true
```

<a id="sym-140628"></a>

## UE::MultiUserServer::FConcertLogFilter_Time::SetFilterMode

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/ConcertFrontendLogFilter_Time.cpp, строка 42 · function

```
void UE::MultiUserServer::FConcertLogFilter_Time::SetFilterMode(ETimeFilter InFilterMode)
```

AST · строки 42–49

```
44 Если (FilterMode != InFilterMode)
46   Записывает в FilterMode значение InFilterMode
47   Вызывает OnChanged().Broadcast()
```

<a id="sym-140629"></a>

## UE::MultiUserServer::FConcertLogFilter_Time::SetTime

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/ConcertFrontendLogFilter_Time.cpp, строка 51 · function

```
void UE::MultiUserServer::FConcertLogFilter_Time::SetTime(const FDateTime & InTime)
```

AST · строки 51–58

```
53 Если (Time != InTime)
55   Записывает в Time значение InTime
56   Вызывает OnChanged().Broadcast()
```

<a id="sym-140630"></a>

## UE::MultiUserServer::FConcertFrontendLogFilter_Time::FConcertFrontendLogFilter_Time

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/ConcertFrontendLogFilter_Time.cpp, строка 60 · function

```
UE::MultiUserServer::FConcertFrontendLogFilter_Time::FConcertFrontendLogFilter_Time(TSharedRef<FFilterCategory> FilterCategory,ETimeFilter TimeFilter)
```

AST · строки 60–63

```
61 Инициализирует — : Super(MoveTemp(FilterCategory), TimeFilter) , TimeFilter(TimeFilter)
63 Пустое тело функции.
```

<a id="sym-140631"></a>

## UE::MultiUserServer::FConcertFrontendLogFilter_Time::ExposeEditWidgets

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/ConcertFrontendLogFilter_Time.cpp, строка 65 · function

```
void UE::MultiUserServer::FConcertFrontendLogFilter_Time::ExposeEditWidgets(FMenuBuilder & MenuBuilder)
```

AST · строки 65–158

```
67 Объявляет — using namespace UE::ConcertFilterUtils;
69 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("TimeFilter.Reset.", "Reset"), LOCTEXT("TimeFilter.Reset.Tooltip", "Sets the time so that this filter has no effect"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this](){ Implementation.ResetToInfiniteTime(); }), FCanExecuteAction::CreateLambda([] { return true; }), FIsActionChecked()), NAME_None, EUserInterfaceActionType::Button )
80 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("TimeFilter.Now.", "Now"), LOCTEXT("TimeFilter.Now.Tooltip", "Sets the time to now in local time"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this](){ Implementation.SetTime(FDateTime::UtcNow()); }), FCanExecuteAction::CreateLambda([] { return true; }), FIsActionChecked()), NAME_None, EUserInterfaceActionType::Button )
92 Вызывает MenuBuilder.AddSeparator()
95 Вызывает MenuBuilder.AddWidget(SetMenuWidgetWidth(CreateDateComponentNumericWidget(ETimeComponent::Year)), LOCTEXT("Year", "Year"), true)
98 Операция — using FMonth = int32;
99 Вызывает TRadialMenuBuilder<FMonth>::AddRadialSubMenu( MenuBuilder, LOCTEXT("Month", "Month"), TAttribute<FMonth>::CreateLambda([this](){ return Implementation.GetTime().GetMonth(); }), TArray<FMonth>{ 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12 }, TRadialMenuBuilder<FMonth>::FItemToText::CreateLambda([](const FMonth& Month) { const FDateTime Date(1, Month, 1); return FText::FromString(Date.ToFormattedString(TEXT("%B"))); }), TRadialMenuBuilder<FMonth>::FOnSelectItem::CreateLambda([this](const FMonth& Month) { const FDateTime CurrentTime = Implementation.GetTime(); const int32 Day = FMath::Clamp(CurrentTime.GetDay(), 1, FDateTime::DaysInMonth(CurrentTime.GetYear(), Month)); const FDateTime NewTime(CurrentTime.GetYear(), Month, Day, CurrentTime.GetHour(), CurrentTime.GetMinute(), CurrentTime.GetSecond()); Implementation.SetTime(NewTime); }) )
119 Вызывает MenuBuilder.AddWidget(SetMenuWidgetWidth(CreateDateComponentNumericWidget(ETimeComponent::Day)), LOCTEXT("Day", "Day"), true)
122 Объявляет — const TSharedRef<SWidget> TimeWidget = SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ CreateDateComponentNumericWidget(ETimeComponent::Hour) ] +SHorizontalBox::Slot() .FillWidth(1.f) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("Colon", ":")) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ CreateDateComponentNumericWidget(ETimeComponent::Minute) ] +SHorizontalBox::Slot() .FillWidth(1.f) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("Colon", ":")) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ CreateDateComponentNumericWidget(ETimeComponent::Second) ];
157 Вызывает MenuBuilder.AddWidget(SetMenuWidgetWidth(TimeWidget), LOCTEXT("Time", "Time"), true)
```

<a id="sym-140632"></a>

## UE::MultiUserServer::FConcertFrontendLogFilter_Time::ExposeEditWidgets::__anond8b6de170102

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/ConcertFrontendLogFilter_Time.cpp, строка 74 · function

```
UE::MultiUserServer::FConcertFrontendLogFilter_Time::ExposeEditWidgets::__anond8b6de170102()
```

Лямбда AST · строки 74–74

```
74 Захват лямбды — [this]
74 Вызывает Implementation.ResetToInfiniteTime()
```

<a id="sym-140633"></a>

## UE::MultiUserServer::FConcertFrontendLogFilter_Time::ExposeEditWidgets::__anond8b6de170202

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/ConcertFrontendLogFilter_Time.cpp, строка 75 · function

```
UE::MultiUserServer::FConcertFrontendLogFilter_Time::ExposeEditWidgets::__anond8b6de170202
```

Лямбда AST · строки 75–75

```
75 Захват лямбды — []
75 Возвращает true
```

<a id="sym-140634"></a>

## UE::MultiUserServer::FConcertFrontendLogFilter_Time::ExposeEditWidgets::__anond8b6de170302

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/ConcertFrontendLogFilter_Time.cpp, строка 85 · function

```
UE::MultiUserServer::FConcertFrontendLogFilter_Time::ExposeEditWidgets::__anond8b6de170302()
```

Лямбда AST · строки 85–85

```
85 Захват лямбды — [this]
85 Вызывает Implementation.SetTime(FDateTime::UtcNow())
```

<a id="sym-140635"></a>

## UE::MultiUserServer::FConcertFrontendLogFilter_Time::ExposeEditWidgets::__anond8b6de170402

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/ConcertFrontendLogFilter_Time.cpp, строка 86 · function

```
UE::MultiUserServer::FConcertFrontendLogFilter_Time::ExposeEditWidgets::__anond8b6de170402
```

Лямбда AST · строки 86–86

```
86 Захват лямбды — []
86 Возвращает true
```

<a id="sym-140636"></a>

## UE::MultiUserServer::FConcertFrontendLogFilter_Time::ExposeEditWidgets::__anond8b6de170502

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/ConcertFrontendLogFilter_Time.cpp, строка 102 · function

```
UE::MultiUserServer::FConcertFrontendLogFilter_Time::ExposeEditWidgets::__anond8b6de170502()
```

Лямбда AST · строки 102–102

```
102 Захват лямбды — [this]
102 Возвращает Implementation.GetTime().GetMonth()
```

<a id="sym-140637"></a>

## UE::MultiUserServer::FConcertFrontendLogFilter_Time::ExposeEditWidgets::__anond8b6de170602

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/ConcertFrontendLogFilter_Time.cpp, строка 105 · function

```
UE::MultiUserServer::FConcertFrontendLogFilter_Time::ExposeEditWidgets::__anond8b6de170602(const FMonth& Month)
```

Лямбда AST · строки 105–108

```
104 Захват лямбды — []
106 Объявляет — const FDateTime Date(1, Month, 1);
107 Возвращает FText::FromString(Date.ToFormattedString(TEXT("%B")))
```

<a id="sym-140638"></a>

## UE::MultiUserServer::FConcertFrontendLogFilter_Time::ExposeEditWidgets::__anond8b6de170702

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/ConcertFrontendLogFilter_Time.cpp, строка 110 · function

```
UE::MultiUserServer::FConcertFrontendLogFilter_Time::ExposeEditWidgets::__anond8b6de170702(const FMonth& Month)
```

Лямбда AST · строки 110–115

```
109 Захват лямбды — [this]
111 Объявляет — const FDateTime CurrentTime = Implementation.GetTime();
112 Объявляет — const int32 Day = FMath::Clamp(CurrentTime.GetDay(), 1, FDateTime::DaysInMonth(CurrentTime.GetYear(), Month));
113 Объявляет — const FDateTime NewTime(CurrentTime.GetYear(), Month, Day, CurrentTime.GetHour(), CurrentTime.GetMinute(), CurrentTime.GetSecond());
114 Вызывает Implementation.SetTime(NewTime)
```

<a id="sym-140639"></a>

## UE::MultiUserServer::FConcertFrontendLogFilter_Time::BuildMonthSubMenu

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/ConcertFrontendLogFilter_Time.cpp, строка 160 · function

```
void UE::MultiUserServer::FConcertFrontendLogFilter_Time::BuildMonthSubMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 160–183

```
162 Цикл — for (int32 MonthIdx = 1; MonthIdx <= 12; ++MonthIdx)
164   Объявляет — const FDateTime Date(1, MonthIdx, 1);
165   Вызывает MenuBuilder.AddMenuEntry( // B means long month name FText::FromString(Date.ToFormattedString(TEXT("%B"))), FText::GetEmpty(), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this, MonthIdx]() { const FDateTime CurrentTime = Implementation.GetTime(); const FDateTime NewTime(CurrentTime.GetYear(), MonthIdx, CurrentTime.GetDay(), CurrentTime.GetHour(), CurrentTime.GetMinute(), CurrentTime.GetSecond()); Implementation.SetTime(NewTime); }), FCanExecuteAction::CreateLambda([] { return true; }), FIsActionChecked::CreateLambda([this, MonthIdx](){ return Implementation.GetTime().GetMonth() == MonthIdx; })), NAME_None, EUserInterfaceActionType::RadioButton )
```

<a id="sym-140640"></a>

## UE::MultiUserServer::FConcertFrontendLogFilter_Time::BuildMonthSubMenu::__anond8b6de170802

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/ConcertFrontendLogFilter_Time.cpp, строка 172 · function

```
UE::MultiUserServer::FConcertFrontendLogFilter_Time::BuildMonthSubMenu::__anond8b6de170802()
```

Лямбда AST · строки 172–176

```
171 Захват лямбды — [this, MonthIdx]
173 Объявляет — const FDateTime CurrentTime = Implementation.GetTime();
174 Объявляет — const FDateTime NewTime(CurrentTime.GetYear(), MonthIdx, CurrentTime.GetDay(), CurrentTime.GetHour(), CurrentTime.GetMinute(), CurrentTime.GetSecond());
175 Вызывает Implementation.SetTime(NewTime)
```

<a id="sym-140641"></a>

## UE::MultiUserServer::FConcertFrontendLogFilter_Time::BuildMonthSubMenu::__anond8b6de170902

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/ConcertFrontendLogFilter_Time.cpp, строка 177 · function

```
UE::MultiUserServer::FConcertFrontendLogFilter_Time::BuildMonthSubMenu::__anond8b6de170902
```

Лямбда AST · строки 177–177

```
177 Захват лямбды — []
177 Возвращает true
```

<a id="sym-140642"></a>

## UE::MultiUserServer::FConcertFrontendLogFilter_Time::BuildMonthSubMenu::__anond8b6de170a02

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/ConcertFrontendLogFilter_Time.cpp, строка 178 · function

```
UE::MultiUserServer::FConcertFrontendLogFilter_Time::BuildMonthSubMenu::__anond8b6de170a02()
```

Лямбда AST · строки 178–178

```
178 Захват лямбды — [this, MonthIdx]
178 Возвращает Implementation.GetTime().GetMonth() == MonthIdx
```

<a id="sym-140643"></a>

## UE::MultiUserServer::FConcertFrontendLogFilter_Time::CreateDateComponentNumericWidget

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/ConcertFrontendLogFilter_Time.cpp, строка 185 · function

```
TSharedRef<SWidget> UE::MultiUserServer::FConcertFrontendLogFilter_Time::CreateDateComponentNumericWidget(ETimeComponent TimeComponent)
```

AST · строки 185–254

```
187 Объявляет — const uint32 Min = [TimeComponent]() { switch (TimeComponent) { case ETimeComponent::Year: return 1; case ETimeComponent::Day: return 1; case ETimeComponent::Hour: return 0; case ETimeComponent::Minute: return 0; case ETimeComponent::Second: return 0; default: checkNoEntry(); return 0;; } }();
199 Объявляет — const uint32 Max = [TimeComponent]() { switch (TimeComponent) { case ETimeComponent::Year: return 9999; case ETimeComponent::Day: return 31; case ETimeComponent::Hour: return 23; case ETimeComponent::Minute: return 59; case ETimeComponent::Second: return 59; default: checkNoEntry(); return 0;; } }();
212 Объявляет — auto MaxLambda = [this, TimeComponent, Max]() -> uint32 { if (TimeComponent == ETimeComponent::Day) { const FDateTime Time = Implementation.GetTime(); return FDateTime::DaysInMonth(Time.GetYear(), Time.GetMonth()); } return Max; };
222 Возвращает SNew(SNumericEntryBox<uint32>) .AllowSpin(true) .MinDesiredValueWidth(Min) .MinValue(Min) .MinSliderValue(Min) .MaxSliderValue_Lambda(MaxLambda) .MaxValue_Lambda(MaxLambda) .OnValueChanged_Lambda([this, TimeComponent](uint32 NewValue) { const FDateTime CurrentTime = Implementation.GetTime(); switch (TimeComponent) { case ETimeComponent::Year: Implementation.SetTime({ static_cast<int32>(NewValue), CurrentTime.GetMonth(), CurrentTime.GetDay(), CurrentTime.GetHour(), CurrentTime.GetMinute(), CurrentTime.GetSecond() }); break; case ETimeComponent::Day: Implementation.SetTime({ CurrentTime.GetYear(), CurrentTime.GetMonth(), static_cast<int32>(NewValue), CurrentTime.GetHour(), CurrentTime.GetMinute(), CurrentTime.GetSecond() }); break; case ETimeComponent::Hour: Implementation.SetTime({ CurrentTime.GetYear(), CurrentTime.GetMonth(), CurrentTime.GetDay(), static_cast<int32>(NewValue), CurrentTime.GetMinute(), CurrentTime.GetSecond() }); break; case ETimeComponent::Minute: Implementation.SetTime({ CurrentTime.GetYear(), CurrentTime.GetMonth(), CurrentTime.GetDay(), CurrentTime.GetHour(), static_cast<int32>(NewValue), CurrentTime.GetSecond() }); break; case ETimeComponent::Second: Implementation.SetTime({ CurrentTime.GetYear(), CurrentTime.GetMonth(), CurrentTime.GetDay(), CurrentTime.GetHour(), CurrentTime.GetMinute(), static_cast<int32>(NewValue) }); break; default: ; } }) .Value_Lambda([this, TimeComponent]() { switch (TimeComponent) { case ETimeComponent::Year: return Implementation.GetTime().GetYear(); case ETimeComponent::Day: return Implementation.GetTime().GetDay(); case ETimeComponent::Hour: return Implementation.GetTime().GetHour(); case ETimeComponent::Minute: return Implementation.GetTime().GetMinute(); case ETimeComponent::Second: return Implementation.GetTime().GetSecond(); default: return 0; } })
```

<a id="sym-140644"></a>

## UE::MultiUserServer::FConcertFrontendLogFilter_Time::CreateDateComponentNumericWidget::__anond8b6de170b02

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/ConcertFrontendLogFilter_Time.cpp, строка 188 · function

```
UE::MultiUserServer::FConcertFrontendLogFilter_Time::CreateDateComponentNumericWidget::__anond8b6de170b02()
```

Лямбда AST · строки 188–198

```
187 Захват лямбды — [TimeComponent]
189 Выбор ветви — switch (TimeComponent)
191   Ветка ETimeComponent::Year
191     Возвращает 1
192   Ветка ETimeComponent::Day
192     Возвращает 1
193   Ветка ETimeComponent::Hour
193     Возвращает 0
194   Ветка ETimeComponent::Minute
194     Возвращает 0
195   Ветка ETimeComponent::Second
195     Возвращает 0
196   Ветка default
196     Вызывает checkNoEntry()
196     Возвращает 0
196     Операция — ;
```

<a id="sym-140645"></a>

## UE::MultiUserServer::FConcertFrontendLogFilter_Time::CreateDateComponentNumericWidget::__anond8b6de170c02

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/ConcertFrontendLogFilter_Time.cpp, строка 200 · function

```
UE::MultiUserServer::FConcertFrontendLogFilter_Time::CreateDateComponentNumericWidget::__anond8b6de170c02()
```

Лямбда AST · строки 200–210

```
199 Захват лямбды — [TimeComponent]
201 Выбор ветви — switch (TimeComponent)
203   Ветка ETimeComponent::Year
203     Возвращает 9999
204   Ветка ETimeComponent::Day
204     Возвращает 31
205   Ветка ETimeComponent::Hour
205     Возвращает 23
206   Ветка ETimeComponent::Minute
206     Возвращает 59
207   Ветка ETimeComponent::Second
207     Возвращает 59
208   Ветка default
208     Вызывает checkNoEntry()
208     Возвращает 0
208     Операция — ;
```

<a id="sym-140646"></a>

## UE::MultiUserServer::FConcertFrontendLogFilter_Time::CreateDateComponentNumericWidget::__anond8b6de170d02

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/ConcertFrontendLogFilter_Time.cpp, строка 213 · function

```
uint32 UE::MultiUserServer::FConcertFrontendLogFilter_Time::CreateDateComponentNumericWidget::__anond8b6de170d02()
```

Лямбда AST · строки 213–220

```
212 Захват лямбды — [this, TimeComponent, Max]
214 Если (TimeComponent == ETimeComponent::Day)
216   Объявляет — const FDateTime Time = Implementation.GetTime();
217   Возвращает FDateTime::DaysInMonth(Time.GetYear(), Time.GetMonth())
219 Возвращает Max
```

<a id="sym-140647"></a>

## UE::MultiUserServer::FConcertFrontendLogFilter_Time::CreateDateComponentNumericWidget::__anond8b6de170e02

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/ConcertFrontendLogFilter_Time.cpp, строка 230 · function

```
UE::MultiUserServer::FConcertFrontendLogFilter_Time::CreateDateComponentNumericWidget::__anond8b6de170e02(uint32 NewValue)
```

Лямбда AST · строки 230–241

```
229 Захват лямбды — [this, TimeComponent]
231 Объявляет — const FDateTime CurrentTime = Implementation.GetTime();
232 Выбор ветви — switch (TimeComponent)
234   Ветка ETimeComponent::Year
234     Вызывает Implementation.SetTime({ static_cast<int32>(NewValue), CurrentTime.GetMonth(), CurrentTime.GetDay(), CurrentTime.GetHour(), CurrentTime.GetMinute(), CurrentTime.GetSecond() })
234     Выходит из ближайшего цикла или switch — break;
235   Ветка ETimeComponent::Day
235     Вызывает Implementation.SetTime({ CurrentTime.GetYear(), CurrentTime.GetMonth(), static_cast<int32>(NewValue), CurrentTime.GetHour(), CurrentTime.GetMinute(), CurrentTime.GetSecond() })
235     Выходит из ближайшего цикла или switch — break;
236   Ветка ETimeComponent::Hour
236     Вызывает Implementation.SetTime({ CurrentTime.GetYear(), CurrentTime.GetMonth(), CurrentTime.GetDay(), static_cast<int32>(NewValue), CurrentTime.GetMinute(), CurrentTime.GetSecond() })
236     Выходит из ближайшего цикла или switch — break;
237   Ветка ETimeComponent::Minute
237     Вызывает Implementation.SetTime({ CurrentTime.GetYear(), CurrentTime.GetMonth(), CurrentTime.GetDay(), CurrentTime.GetHour(), static_cast<int32>(NewValue), CurrentTime.GetSecond() })
237     Выходит из ближайшего цикла или switch — break;
238   Ветка ETimeComponent::Second
238     Вызывает Implementation.SetTime({ CurrentTime.GetYear(), CurrentTime.GetMonth(), CurrentTime.GetDay(), CurrentTime.GetHour(), CurrentTime.GetMinute(), static_cast<int32>(NewValue) })
238     Выходит из ближайшего цикла или switch — break;
239   Ветка default
239     Операция — ;
```

<a id="sym-140648"></a>

## UE::MultiUserServer::FConcertFrontendLogFilter_Time::CreateDateComponentNumericWidget::__anond8b6de170f02

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/ConcertFrontendLogFilter_Time.cpp, строка 243 · function

```
UE::MultiUserServer::FConcertFrontendLogFilter_Time::CreateDateComponentNumericWidget::__anond8b6de170f02()
```

Лямбда AST · строки 243–253

```
242 Захват лямбды — [this, TimeComponent]
244 Выбор ветви — switch (TimeComponent)
246   Ветка ETimeComponent::Year
246     Возвращает Implementation.GetTime().GetYear()
247   Ветка ETimeComponent::Day
247     Возвращает Implementation.GetTime().GetDay()
248   Ветка ETimeComponent::Hour
248     Возвращает Implementation.GetTime().GetHour()
249   Ветка ETimeComponent::Minute
249     Возвращает Implementation.GetTime().GetMinute()
250   Ветка ETimeComponent::Second
250     Возвращает Implementation.GetTime().GetSecond()
251   Ветка default
251     Возвращает 0
```

<a id="sym-140649"></a>

## UE::MultiUserServer::FConcertLogFilter_Time::FConcertLogFilter_Time

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/ConcertFrontendLogFilter_Time.h, строка 24 · prototype

```
UE::MultiUserServer::FConcertLogFilter_Time::FConcertLogFilter_Time(ETimeFilter FilterMode)
```

[Разбор связанной реализации](symbols-0141.md#sym-140624)

<a id="sym-140650"></a>

## UE::MultiUserServer::FConcertLogFilter_Time::ResetToInfiniteTime

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/ConcertFrontendLogFilter_Time.h, строка 26 · prototype

```
void UE::MultiUserServer::FConcertLogFilter_Time::ResetToInfiniteTime()
```

[Разбор связанной реализации](symbols-0141.md#sym-140625)

<a id="sym-140651"></a>

## UE::MultiUserServer::FConcertLogFilter_Time::PassesFilter

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/ConcertFrontendLogFilter_Time.h, строка 29 · prototype

```
bool UE::MultiUserServer::FConcertLogFilter_Time::PassesFilter(const FConcertLogEntry & InItem) const
```

[Разбор связанной реализации](symbols-0141.md#sym-140627)

Комментарий исходника

```
~ Begin FConcertLogFilter Interface
```

<a id="sym-140652"></a>

## UE::MultiUserServer::FConcertLogFilter_Time::OnChanged

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/ConcertFrontendLogFilter_Time.h, строка 30 · function

```
FChangedEvent & UE::MultiUserServer::FConcertLogFilter_Time::OnChanged()
```

Границы Ctags · строки 30–30

```
30 Возвращает ChangedEvent
```

<a id="sym-140653"></a>

## UE::MultiUserServer::FConcertLogFilter_Time::GetFilterMode

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/ConcertFrontendLogFilter_Time.h, строка 33 · function

```
ETimeFilter UE::MultiUserServer::FConcertLogFilter_Time::GetFilterMode() const
```

AST · строки 33–33

```
33 Возвращает FilterMode
```

<a id="sym-140654"></a>

## UE::MultiUserServer::FConcertLogFilter_Time::GetTime

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/ConcertFrontendLogFilter_Time.h, строка 34 · function

```
FDateTime UE::MultiUserServer::FConcertLogFilter_Time::GetTime() const
```

AST · строки 34–34

```
34 Возвращает Time
```

<a id="sym-140655"></a>

## UE::MultiUserServer::FConcertLogFilter_Time::SetFilterMode

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/ConcertFrontendLogFilter_Time.h, строка 36 · prototype

```
void UE::MultiUserServer::FConcertLogFilter_Time::SetFilterMode(ETimeFilter InFilterMode)
```

[Разбор связанной реализации](symbols-0141.md#sym-140628)

<a id="sym-140656"></a>

## UE::MultiUserServer::FConcertLogFilter_Time::SetTime

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/ConcertFrontendLogFilter_Time.h, строка 37 · prototype

```
void UE::MultiUserServer::FConcertLogFilter_Time::SetTime(const FDateTime & InTime)
```

[Разбор связанной реализации](symbols-0141.md#sym-140629)

<a id="sym-140657"></a>

## UE::MultiUserServer::FConcertLogFilter_Time::MakeResetTime

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/ConcertFrontendLogFilter_Time.h, строка 45 · prototype

```
FDateTime UE::MultiUserServer::FConcertLogFilter_Time::MakeResetTime() const
```

[Разбор связанной реализации](symbols-0141.md#sym-140626)

<a id="sym-140658"></a>

## UE::MultiUserServer::FConcertFrontendLogFilter_Time::FConcertFrontendLogFilter_Time

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/ConcertFrontendLogFilter_Time.h, строка 53 · prototype

```
UE::MultiUserServer::FConcertFrontendLogFilter_Time::FConcertFrontendLogFilter_Time(TSharedRef<FFilterCategory> FilterCategory,ETimeFilter TimeFilter)
```

[Разбор связанной реализации](symbols-0141.md#sym-140630)

<a id="sym-140659"></a>

## UE::MultiUserServer::FConcertFrontendLogFilter_Time::GetName

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/ConcertFrontendLogFilter_Time.h, строка 55 · function

```
FString UE::MultiUserServer::FConcertFrontendLogFilter_Time::GetName() const
```

AST · строки 55–55

```
55 Возвращает TimeFilter == ETimeFilter::AllowAfter ? TEXT("After") : TEXT("Before")
```

<a id="sym-140660"></a>

## UE::MultiUserServer::FConcertFrontendLogFilter_Time::GetDisplayName

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/ConcertFrontendLogFilter_Time.h, строка 56 · function

```
FText UE::MultiUserServer::FConcertFrontendLogFilter_Time::GetDisplayName() const
```

AST · строки 56–61

```
58 Возвращает TimeFilter == ETimeFilter::AllowAfter ? NSLOCTEXT("UnrealMultiUserUI.FConcertFrontendLogFilter_Time", "DisplayLabel.After", "After Timestamp") : NSLOCTEXT("UnrealMultiUserUI.FConcertFrontendLogFilter_Time", "DisplayLabel.Before", "Before Timestamp")
```

<a id="sym-140661"></a>

## UE::MultiUserServer::FConcertFrontendLogFilter_Time::ExposeEditWidgets

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/ConcertFrontendLogFilter_Time.h, строка 63 · prototype

```
void UE::MultiUserServer::FConcertFrontendLogFilter_Time::ExposeEditWidgets(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0141.md#sym-140631)

<a id="sym-140662"></a>

## UE::MultiUserServer::FConcertFrontendLogFilter_Time::BuildMonthSubMenu

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/ConcertFrontendLogFilter_Time.h, строка 78 · prototype

```
void UE::MultiUserServer::FConcertFrontendLogFilter_Time::BuildMonthSubMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0141.md#sym-140639)

<a id="sym-140663"></a>

## UE::MultiUserServer::FConcertFrontendLogFilter_Time::CreateDateComponentNumericWidget

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/ConcertFrontendLogFilter_Time.h, строка 79 · prototype

```
TSharedRef<SWidget> UE::MultiUserServer::FConcertFrontendLogFilter_Time::CreateDateComponentNumericWidget(ETimeComponent TimeComponent)
```

[Разбор связанной реализации](symbols-0141.md#sym-140643)

<a id="sym-140664"></a>

## UE::MultiUserServer::Private::CreateCommonFilters

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/ConcertLogFilter_FrontendRoot.cpp, строка 19 · function

```
TArray<TSharedRef<TConcertFrontendFilter<const FConcertLogEntry &>>> UE::MultiUserServer::Private::CreateCommonFilters(const TSharedRef<FFilterCategory> & FilterCategory)
```

AST · строки 19–29

```
21 Возвращает { MakeShared<FConcertFrontendLogFilter_MessageAction>(FilterCategory), MakeShared<FConcertFrontendLogFilter_MessageType>(FilterCategory), MakeShared<FConcertFrontendLogFilter_Time>(FilterCategory, ETimeFilter::AllowAfter), MakeShared<FConcertFrontendLogFilter_Time>(FilterCategory, ETimeFilter::AllowBefore), MakeShared<FConcertFrontendLogFilter_Size>(FilterCategory), MakeShared<FConcertFrontendLogFilter_Ack>(FilterCategory) }
```

<a id="sym-140665"></a>

## UE::MultiUserServer::MakeGlobalLogFilter

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/ConcertLogFilter_FrontendRoot.cpp, строка 32 · function

```
TSharedRef<FConcertLogFilter_FrontendRoot> UE::MultiUserServer::MakeGlobalLogFilter(TSharedRef<FConcertLogTokenizer> Tokenizer)
```

AST · строки 32–43

```
34 Объявляет — TSharedRef<FFilterCategory> FilterCategory = MakeShared<FFilterCategory>( NSLOCTEXT("UnrealMultiUserUI.TConcertFrontendRootFilter", "DefaultCategoryLabel", "Default"), FText::GetEmpty() );
38 Возвращает MakeShared<FConcertLogFilter_FrontendRoot>( MoveTemp(Tokenizer), Private::CreateCommonFilters(FilterCategory), FilterCategory )
```

<a id="sym-140666"></a>

## UE::MultiUserServer::MakeClientLogFilter

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/ConcertLogFilter_FrontendRoot.cpp, строка 45 · function

```
TSharedRef<FConcertLogFilter_FrontendRoot> UE::MultiUserServer::MakeClientLogFilter(TSharedRef<FConcertLogTokenizer> Tokenizer,const FGuid & ClientMessageNodeId,const TSharedRef<FEndpointToUserNameCache> & EndpointCache)
```

AST · строки 45–61

```
47 Объявляет — TSharedRef<FFilterCategory> FilterCategory = MakeShared<FFilterCategory>( NSLOCTEXT("UnrealMultiUserUI.TConcertFrontendRootFilter", "DefaultCategoryLabel", "Default"), FText::GetEmpty() );
51 Объявляет — const TArray<TSharedRef<TConcertFrontendFilter<const FConcertLogEntry&>>> CommonFilters = Private::CreateCommonFilters(FilterCategory);
52 Объявляет — const TArray<TSharedRef<IFilter<const FConcertLogEntry&>>> NonVisuals = { MakeShared<FConcertLogFilter_Client>(ClientMessageNodeId, EndpointCache) };
55 Возвращает MakeShared<FConcertLogFilter_FrontendRoot>( MoveTemp(Tokenizer), CommonFilters, MoveTemp(FilterCategory), NonVisuals )
```

<a id="sym-140667"></a>

## UE::MultiUserServer::FConcertLogFilter_FrontendRoot::FConcertLogFilter_FrontendRoot

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/ConcertLogFilter_FrontendRoot.h, строка 23 · function

```
UE::MultiUserServer::FConcertLogFilter_FrontendRoot::FConcertLogFilter_FrontendRoot(TSharedRef<FConcertLogTokenizer> Tokenizer,TArray<TSharedRef<TConcertFrontendFilter<const FConcertLogEntry &>>> FrontendFilters,TSharedRef<FFilterCategory> DefaultCategory,const TArray<TSharedRef<IFilter<const FConcertLogEntry &>>> & NonVisualFilters={} )
```

AST · строки 23–30

```
29 Инициализирует — : Super(MakeShared<FConcertFrontendLogFilter_TextSearch>(DefaultCategory, MoveTemp(Tokenizer)), MoveTemp(FrontendFilters), NonVisualFilters, DefaultCategory)
30 Пустое тело функции.
```

<a id="sym-140668"></a>

## UE::MultiUserServer::MakeGlobalLogFilter

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/ConcertLogFilter_FrontendRoot.h, строка 34 · prototype

```
TSharedRef<FConcertLogFilter_FrontendRoot> UE::MultiUserServer::MakeGlobalLogFilter(TSharedRef<FConcertLogTokenizer> Tokenizer)
```

[Разбор связанной реализации](symbols-0141.md#sym-140665)

Комментарий исходника

```
Creates a filter for the global filter log window
```

<a id="sym-140669"></a>

## UE::MultiUserServer::MakeClientLogFilter

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/ConcertLogFilter_FrontendRoot.h, строка 42 · prototype

```
TSharedRef<FConcertLogFilter_FrontendRoot> UE::MultiUserServer::MakeClientLogFilter(TSharedRef<FConcertLogTokenizer> Tokenizer,const FGuid & ClientMessageNodeId,const TSharedRef<FEndpointToUserNameCache> & EndpointCache)
```

[Разбор связанной реализации](symbols-0141.md#sym-140666)

Комментарий исходника

```
Creates a filter for a filter log window intended for a client
@param Tokenizer Used for text search
@param ClientMessageNodeId The Id of this client's messaging node - this is used to filter messages involving this client
@param EndpointCache Needed to filter messages involving this client - converts Concert endpoint Ids to the message node Id
```

<a id="sym-140670"></a>

## UE::MultiUserServer::FFilteredConcertLogList::FFilteredConcertLogList

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/FilteredConcertLogList.cpp, строка 8 · function

```
UE::MultiUserServer::FFilteredConcertLogList::FFilteredConcertLogList(TSharedRef<IConcertLogSource> InLogSource,TSharedPtr<IFilter<const FConcertLogEntry &>> InOptionalFilter)
```

AST · строки 8–21

```
9 Инициализирует — : LogSource(MoveTemp(InLogSource)) , Filter(MoveTemp(InOptionalFilter))
12 Вызывает LogSource->OnLowestLogEntryChanged().AddRaw(this, &FFilteredConcertLogList::OnLowestLogEntryChanged)
13 Вызывает LogSource->OnLogEntryAdded().AddRaw(this, &FFilteredConcertLogList::OnNewLogEntryAdded)
15 Если (Filter)
17   Вызывает Filter->OnChanged().AddRaw(this, &FFilteredConcertLogList::RebuildFilteredResult)
20 Вызывает RebuildFilteredResult()
```

<a id="sym-140671"></a>

## UE::MultiUserServer::FFilteredConcertLogList::~FFilteredConcertLogList

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/FilteredConcertLogList.cpp, строка 23 · function

```
UE::MultiUserServer::FFilteredConcertLogList::~FFilteredConcertLogList()
```

AST · строки 23–35

```
27 Вызывает LogSource->OnLowestLogEntryChanged().RemoveAll(this)
28 Вызывает LogSource->OnLogEntryAdded().RemoveAll(this)
31 Если (Filter)
33   Вызывает Filter->OnChanged().RemoveAll(this)
```

<a id="sym-140672"></a>

## UE::MultiUserServer::FFilteredConcertLogList::OnLowestLogEntryChanged

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/FilteredConcertLogList.cpp, строка 37 · function

```
void UE::MultiUserServer::FFilteredConcertLogList::OnLowestLogEntryChanged(FConcertLogID NewLowestValidID)
```

AST · строки 37–47

```
39 Цикл — for (size_t i = 0; i < FilteredLogs.Num() && FilteredLogs[i]->LogId < NewLowestValidID; ++i)
43   Вызывает RemoveMessageIdToLogEntry(FilteredLogs[i])
44   Вызывает FilteredLogs.RemoveAt(i)
45   Операция — --i
```

<a id="sym-140673"></a>

## UE::MultiUserServer::FFilteredConcertLogList::OnNewLogEntryAdded

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/FilteredConcertLogList.cpp, строка 49 · function

```
void UE::MultiUserServer::FFilteredConcertLogList::OnNewLogEntryAdded(const TSharedRef<FConcertLogEntry> & NewLogEntry)
```

AST · строки 49–57

```
51 Если (!Filter || Filter->PassesFilter(*NewLogEntry))
53   Вызывает MessageIdToLogs.FindOrAdd(NewLogEntry->Log.MessageId).AddUnique(NewLogEntry)
54   Вызывает FilteredLogs.Emplace(NewLogEntry)
55   Вызывает OnLogListChanged().Broadcast(GetFilteredLogs())
```

<a id="sym-140674"></a>

## UE::MultiUserServer::FFilteredConcertLogList::RebuildFilteredResult

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/FilteredConcertLogList.cpp, строка 59 · function

```
void UE::MultiUserServer::FFilteredConcertLogList::RebuildFilteredResult()
```

AST · строки 59–73

```
61 Вызывает MessageIdToLogs.Reset()
62 Вызывает FilteredLogs.Reset()
63 Вызывает LogSource->ForEachLog([this](const TSharedPtr<FConcertLogEntry>& LogEntry) { if (!Filter || Filter->PassesFilter(*LogEntry)) { MessageIdToLogs.FindOrAdd(LogEntry->Log.MessageId).AddUnique(LogEntry); FilteredLogs.Emplace(LogEntry); } })
72 Вызывает OnLogListChanged().Broadcast(GetFilteredLogs())
```

<a id="sym-140675"></a>

## UE::MultiUserServer::FFilteredConcertLogList::RebuildFilteredResult::__anonb320be4e0102

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/FilteredConcertLogList.cpp, строка 64 · function

```
UE::MultiUserServer::FFilteredConcertLogList::RebuildFilteredResult::__anonb320be4e0102(const TSharedPtr<FConcertLogEntry>& LogEntry)
```

Лямбда AST · строки 64–70

```
63 Захват лямбды — [this]
65 Если (!Filter || Filter->PassesFilter(*LogEntry))
67   Вызывает MessageIdToLogs.FindOrAdd(LogEntry->Log.MessageId).AddUnique(LogEntry)
68   Вызывает FilteredLogs.Emplace(LogEntry)
```

<a id="sym-140676"></a>

## UE::MultiUserServer::FFilteredConcertLogList::RemoveMessageIdToLogEntry

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/FilteredConcertLogList.cpp, строка 75 · function

```
void UE::MultiUserServer::FFilteredConcertLogList::RemoveMessageIdToLogEntry(const TSharedPtr<FConcertLogEntry> & Log)
```

AST · строки 75–91

```
77 Объявляет — TArray<TSharedPtr<FConcertLogEntry>>* Entries = MessageIdToLogs.Find(Log->Log.MessageId);
78 Если (!Entries)
80   Завершает вызов без значения
83 Если (Entries->Num() == 1)
85   Вызывает MessageIdToLogs.Remove(Log->Log.MessageId)
87 Иначе
89   Вызывает Entries->RemoveSingle(Log)
```

<a id="sym-140677"></a>

## UE::MultiUserServer::FPagedFilteredConcertLogList::FPagedFilteredConcertLogList

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/FilteredConcertLogList.cpp, строка 93 · function

```
UE::MultiUserServer::FPagedFilteredConcertLogList::FPagedFilteredConcertLogList(TSharedRef<IConcertLogSource> LogSource,TSharedPtr<IFilter<const FConcertLogEntry &>> OptionalFilter,uint16 InitialLogsPerPage)
```

AST · строки 93–101

```
94 Инициализирует — : FFilteredConcertLogList(MoveTemp(LogSource), MoveTemp(OptionalFilter)) , LogsPerPage(FMath::Max<uint16>(InitialLogsPerPage, 1))
97 Вызывает checkf(InitialLogsPerPage >= 1, TEXT("Unreasonable page size"))
99 Вызывает OnLogListChanged().AddRaw(this, &FPagedFilteredConcertLogList::HandeOnLogListChanged)
100 Вызывает CheckAndConditionallyPopulatePage()
```

<a id="sym-140678"></a>

## UE::MultiUserServer::FPagedFilteredConcertLogList::GetPageOf

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/FilteredConcertLogList.cpp, строка 103 · function

```
TOptional<FPagedFilteredConcertLogList::FPageCount> UE::MultiUserServer::FPagedFilteredConcertLogList::GetPageOf(const size_t ItemIndex) const
```

AST · строки 103–111

```
105 Объявляет — const FPageCount Page = ItemIndex / GetLogsPerPage();
106 Если (Page < GetNumPages())
108   Возвращает Page
110 Возвращает {}
```

<a id="sym-140679"></a>

## UE::MultiUserServer::FPagedFilteredConcertLogList::SetLogsPerPage

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/FilteredConcertLogList.cpp, строка 113 · function

```
void UE::MultiUserServer::FPagedFilteredConcertLogList::SetLogsPerPage(uint16 NewLogsPerPage)
```

AST · строки 113–126

```
115 Если (LogsPerPage != NewLogsPerPage && ensure(NewLogsPerPage > 0))
117   Объявляет — size_t StartIndex, LastIndex;
118   Записывает в Tie(StartIndex, LastIndex) значение GetLogIndicesForPage()
120   Записывает в LogsPerPage значение NewLogsPerPage
122   Записывает в CurrentPageIndex значение StartIndex / LogsPerPage
124   Вызывает RepopulatePage()
```

<a id="sym-140680"></a>

## UE::MultiUserServer::FPagedFilteredConcertLogList::SetPage

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/FilteredConcertLogList.cpp, строка 128 · function

```
void UE::MultiUserServer::FPagedFilteredConcertLogList::SetPage(const uint32 PageIndex)
```

AST · строки 128–135

```
130 Если (CurrentPageIndex != PageIndex && PageIndex < GetNumPages())
132   Записывает в CurrentPageIndex значение PageIndex
133   Вызывает RepopulatePage()
```

<a id="sym-140681"></a>

## UE::MultiUserServer::FPagedFilteredConcertLogList::HandeOnLogListChanged

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/FilteredConcertLogList.cpp, строка 137 · function

```
void UE::MultiUserServer::FPagedFilteredConcertLogList::HandeOnLogListChanged(const TArray<TSharedPtr<FConcertLogEntry>> & NewFilteredLogList)
```

AST · строки 137–149

```
140 Если (CurrentPageIndex >= GetNumPages())
142   Записывает в CurrentPageIndex значение 0
143   Вызывает RepopulatePage()
145 Иначе
147   Вызывает CheckAndConditionallyPopulatePage()
```

<a id="sym-140682"></a>

## UE::MultiUserServer::FPagedFilteredConcertLogList::RepopulatePage

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/FilteredConcertLogList.cpp, строка 151 · function

```
void UE::MultiUserServer::FPagedFilteredConcertLogList::RepopulatePage()
```

AST · строки 151–160

```
153 Вызывает PageView.Empty(LogsPerPage)
154 Вызывает ForEachLogIndexOnPage([this](size_t i) { PageView.Emplace(GetFilteredLogs()[i]); })
159 Вызывает OnPageViewChanged().Broadcast(PageView)
```

<a id="sym-140683"></a>

## UE::MultiUserServer::FPagedFilteredConcertLogList::RepopulatePage::__anonb320be4e0202

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/FilteredConcertLogList.cpp, строка 155 · function

```
UE::MultiUserServer::FPagedFilteredConcertLogList::RepopulatePage::__anonb320be4e0202(size_t i)
```

Лямбда AST · строки 155–157

```
154 Захват лямбды — [this]
156 Вызывает PageView.Emplace(GetFilteredLogs()[i])
```

<a id="sym-140684"></a>

## UE::MultiUserServer::FPagedFilteredConcertLogList::CheckAndConditionallyPopulatePage

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/FilteredConcertLogList.cpp, строка 162 · function

```
void UE::MultiUserServer::FPagedFilteredConcertLogList::CheckAndConditionallyPopulatePage()
```

AST · строки 162–199

```
164 Объявляет — bool bChanged = false;
165 Объявляет — size_t PageViewIndex = 0;
166 Вызывает ForEachLogIndexOnPage([this, &PageViewIndex, &bChanged](size_t i) { if (PageView[PageViewIndex] != GetFilteredLogs()[i]) { PageView[PageViewIndex] = GetFilteredLogs()[i]; bChanged = true; } ++PageViewIndex; }, FMath::Min(PageView.Num(), GetFilteredLogs().Num()))
177 Объявляет — size_t StartIndex, ItemsOnPage;
178 Записывает в Tie(StartIndex, ItemsOnPage) значение GetLogIndicesForPage()
181 Обновляет bChanged операцией |= с PageView.Num() < ItemsOnPage
182 Цикл — for (size_t i = PageView.Num(); i < ItemsOnPage && GetFilteredLogs().IsValidIndex(i); ++i) //-V614
184   Вызывает PageView.Emplace(GetFilteredLogs()[i])
188 Объявляет — const size_t NumToRemove = PageView.Num() - ItemsOnPage;
189 Обновляет bChanged операцией |= с NumToRemove > 0
190 Цикл — for (size_t i = 0; i < NumToRemove; ++i)
192   Вызывает PageView.RemoveAt(PageView.Num() - 1)
195 Если (bChanged)
197   Вызывает OnPageViewChanged().Broadcast(PageView)
```

<a id="sym-140685"></a>

## UE::MultiUserServer::FPagedFilteredConcertLogList::CheckAndConditionallyPopulatePage::__anonb320be4e0302

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/FilteredConcertLogList.cpp, строка 167 · function

```
UE::MultiUserServer::FPagedFilteredConcertLogList::CheckAndConditionallyPopulatePage::__anonb320be4e0302(size_t i)
```

Лямбда AST · строки 167–175

```
166 Захват лямбды — [this, &PageViewIndex, &bChanged]
168 Если (PageView[PageViewIndex] != GetFilteredLogs()[i])
170   Записывает в PageView[PageViewIndex] значение GetFilteredLogs()[i]
171   Записывает в bChanged значение true
174 Операция — ++PageViewIndex
```

<a id="sym-140686"></a>

## UE::MultiUserServer::FPagedFilteredConcertLogList::ForEachLogIndexOnPage

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/FilteredConcertLogList.cpp, строка 201 · function

```
void UE::MultiUserServer::FPagedFilteredConcertLogList::ForEachLogIndexOnPage(TFunctionRef<void (size_t Index)> Callback,FLogsPerPageCount MaxItems)
```

AST · строки 201–209

```
203 Объявляет — size_t StartIndex, NumItems;
204 Записывает в Tie(StartIndex, NumItems) значение GetLogIndicesForPage()
205 Цикл — for (size_t i = 0; i < NumItems && i < MaxItems; ++i) //-V614
207   Вызывает Callback(StartIndex + i)
```

<a id="sym-140687"></a>

## UE::MultiUserServer::FPagedFilteredConcertLogList::GetLogIndicesForPage

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/FilteredConcertLogList.cpp, строка 211 · function

```
TTuple<size_t,size_t> UE::MultiUserServer::FPagedFilteredConcertLogList::GetLogIndicesForPage() const
```

AST · строки 211–222

```
213 Объявляет — const size_t StartIndex = CurrentPageIndex * LogsPerPage;
214 Объявляет — const size_t NumberItems = FMath::Min<size_t>( // Used when page is full LogsPerPage, // Used when last page is not full GetFilteredLogs().Num() - StartIndex );
220 Вызывает check(GetFilteredLogs().Num() == 0 || GetFilteredLogs().IsValidIndex(StartIndex))
221 Возвращает { StartIndex, NumberItems }
```

<a id="sym-140688"></a>

## UE::MultiUserServer::FFilteredConcertLogList::FFilteredConcertLogList

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/FilteredConcertLogList.h, строка 19 · prototype

```
UE::MultiUserServer::FFilteredConcertLogList::FFilteredConcertLogList(TSharedRef<IConcertLogSource> InLogSource,TSharedPtr<IFilter<const FConcertLogEntry &>> InOptionalFilter)
```

[Разбор связанной реализации](symbols-0141.md#sym-140670)

<a id="sym-140689"></a>

## UE::MultiUserServer::FFilteredConcertLogList::~FFilteredConcertLogList

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/FilteredConcertLogList.h, строка 20 · prototype

```
UE::MultiUserServer::FFilteredConcertLogList::~FFilteredConcertLogList()
```

[Разбор связанной реализации](symbols-0141.md#sym-140671)

<a id="sym-140690"></a>

## UE::MultiUserServer::FFilteredConcertLogList::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/FilteredConcertLogList.h, строка 22 · prototype

```
UE::MultiUserServer::FFilteredConcertLogList::DECLARE_MULTICAST_DELEGATE_OneParam(FOnLogListChanged,const TArray<TSharedPtr<FConcertLogEntry>> &)
```

Явное объявление · строки 22–22

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnLogListChanged,const TArray<TSharedPtr<FConcertLogEntry>> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-140691"></a>

## UE::MultiUserServer::FFilteredConcertLogList::OnLogListChanged

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/FilteredConcertLogList.h, строка 23 · function

```
FOnLogListChanged & UE::MultiUserServer::FFilteredConcertLogList::OnLogListChanged()
```

Границы Ctags · строки 23–23

```
23 Возвращает OnLogListChangedEvent
```

<a id="sym-140692"></a>

## UE::MultiUserServer::FFilteredConcertLogList::IsBufferFull

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/FilteredConcertLogList.h, строка 25 · function

```
bool UE::MultiUserServer::FFilteredConcertLogList::IsBufferFull() const
```

Возвращает результат LogSource->IsBufferFull без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–25

```
25 Возвращает LogSource->IsBufferFull()
```

<a id="sym-140693"></a>

## UE::MultiUserServer::FFilteredConcertLogList::GetFilteredLogs

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/FilteredConcertLogList.h, строка 26 · function

```
const TArray<TSharedPtr<FConcertLogEntry>> & UE::MultiUserServer::FFilteredConcertLogList::GetFilteredLogs() const
```

Границы Ctags · строки 26–26

```
26 Возвращает FilteredLogs
```

<a id="sym-140694"></a>

## UE::MultiUserServer::FFilteredConcertLogList::GetFilteredLogsWithId

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/FilteredConcertLogList.h, строка 27 · function

```
TArray<TSharedPtr<FConcertLogEntry>> UE::MultiUserServer::FFilteredConcertLogList::GetFilteredLogsWithId(const FGuid & MessageId) const
```

AST · строки 27–31

```
29 Объявляет — const TArray<TSharedPtr<FConcertLogEntry>>* Result = MessageIdToLogs.Find(MessageId);
30 Возвращает Result ? *Result : TArray<TSharedPtr<FConcertLogEntry>>{}
```

<a id="sym-140695"></a>

## UE::MultiUserServer::FFilteredConcertLogList::GetLogSource

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/FilteredConcertLogList.h, строка 35 · function

```
const TSharedRef<IConcertLogSource> & UE::MultiUserServer::FFilteredConcertLogList::GetLogSource() const
```

Границы Ctags · строки 35–35

```
35 Возвращает LogSource
```

<a id="sym-140696"></a>

## UE::MultiUserServer::FFilteredConcertLogList::OnLowestLogEntryChanged

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/FilteredConcertLogList.h, строка 54 · prototype

```
void UE::MultiUserServer::FFilteredConcertLogList::OnLowestLogEntryChanged(FConcertLogID NewLowestValidID)
```

[Разбор связанной реализации](symbols-0141.md#sym-140672)

<a id="sym-140697"></a>

## UE::MultiUserServer::FFilteredConcertLogList::OnNewLogEntryAdded

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/FilteredConcertLogList.h, строка 55 · prototype

```
void UE::MultiUserServer::FFilteredConcertLogList::OnNewLogEntryAdded(const TSharedRef<FConcertLogEntry> & NewLogEntry)
```

[Разбор связанной реализации](symbols-0141.md#sym-140673)

<a id="sym-140698"></a>

## UE::MultiUserServer::FFilteredConcertLogList::RebuildFilteredResult

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/FilteredConcertLogList.h, строка 56 · prototype

```
void UE::MultiUserServer::FFilteredConcertLogList::RebuildFilteredResult()
```

[Разбор связанной реализации](symbols-0141.md#sym-140674)

<a id="sym-140699"></a>

## UE::MultiUserServer::FFilteredConcertLogList::RemoveMessageIdToLogEntry

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/FilteredConcertLogList.h, строка 58 · prototype

```
void UE::MultiUserServer::FFilteredConcertLogList::RemoveMessageIdToLogEntry(const TSharedPtr<FConcertLogEntry> & Log)
```

[Разбор связанной реализации](symbols-0141.md#sym-140676)

<a id="sym-140700"></a>

## UE::MultiUserServer::FPagedFilteredConcertLogList::FPagedFilteredConcertLogList

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/FilteredConcertLogList.h, строка 69 · prototype

```
UE::MultiUserServer::FPagedFilteredConcertLogList::FPagedFilteredConcertLogList(TSharedRef<IConcertLogSource> LogSource,TSharedPtr<IFilter<const FConcertLogEntry &>> OptionalFilter,uint16 FLogsPerPageCount=500)
```

[Разбор связанной реализации](symbols-0141.md#sym-140677)

<a id="sym-140701"></a>

## UE::MultiUserServer::FPagedFilteredConcertLogList::GetNumPages

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/FilteredConcertLogList.h, строка 71 · function

```
FPageCount UE::MultiUserServer::FPagedFilteredConcertLogList::GetNumPages() const
```

AST · строки 71–71

```
71 Объявляет — const FPageCount PageCount = GetFilteredLogs().Num() / LogsPerPage;
71 Возвращает GetFilteredLogs().Num() % LogsPerPage == 0 ? PageCount : PageCount + 1
```

<a id="sym-140702"></a>

## UE::MultiUserServer::FPagedFilteredConcertLogList::GetCurrentPage

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/FilteredConcertLogList.h, строка 72 · function

```
FPageCount UE::MultiUserServer::FPagedFilteredConcertLogList::GetCurrentPage() const
```

AST · строки 72–72

```
72 Возвращает CurrentPageIndex
```

<a id="sym-140703"></a>

## UE::MultiUserServer::FPagedFilteredConcertLogList::GetPageOf

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/FilteredConcertLogList.h, строка 73 · prototype

```
TOptional<FPageCount> UE::MultiUserServer::FPagedFilteredConcertLogList::GetPageOf(const size_t ItemIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-140704"></a>

## UE::MultiUserServer::FPagedFilteredConcertLogList::GetLogsPerPage

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/FilteredConcertLogList.h, строка 74 · function

```
FLogsPerPageCount UE::MultiUserServer::FPagedFilteredConcertLogList::GetLogsPerPage() const
```

AST · строки 74–74

```
74 Возвращает LogsPerPage
```

<a id="sym-140705"></a>

## UE::MultiUserServer::FPagedFilteredConcertLogList::GetPageView

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/FilteredConcertLogList.h, строка 75 · function

```
const TArray<TSharedPtr<FConcertLogEntry>> & UE::MultiUserServer::FPagedFilteredConcertLogList::GetPageView() const
```

Границы Ctags · строки 75–75

```
75 Возвращает PageView
```

<a id="sym-140706"></a>

## UE::MultiUserServer::FPagedFilteredConcertLogList::SetLogsPerPage

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/FilteredConcertLogList.h, строка 77 · prototype

```
void UE::MultiUserServer::FPagedFilteredConcertLogList::SetLogsPerPage(FLogsPerPageCount NewLogsPerPage)
```

Реализация для этой записи пока не установлена.

<a id="sym-140707"></a>

## UE::MultiUserServer::FPagedFilteredConcertLogList::SetPage

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/FilteredConcertLogList.h, строка 78 · prototype

```
void UE::MultiUserServer::FPagedFilteredConcertLogList::SetPage(const FPageCount PageIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-140708"></a>

## UE::MultiUserServer::FPagedFilteredConcertLogList::OnPageViewChanged

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/FilteredConcertLogList.h, строка 80 · function

```
FOnLogListChanged & UE::MultiUserServer::FPagedFilteredConcertLogList::OnPageViewChanged()
```

Границы Ctags · строки 80–80

```
80 Возвращает OnPageViewChangedEvent
```

<a id="sym-140709"></a>

## UE::MultiUserServer::FPagedFilteredConcertLogList::HandeOnLogListChanged

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/FilteredConcertLogList.h, строка 97 · prototype

```
void UE::MultiUserServer::FPagedFilteredConcertLogList::HandeOnLogListChanged(const TArray<TSharedPtr<FConcertLogEntry>> & NewFilteredLogList)
```

[Разбор связанной реализации](symbols-0141.md#sym-140681)

<a id="sym-140710"></a>

## UE::MultiUserServer::FPagedFilteredConcertLogList::RepopulatePage

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/FilteredConcertLogList.h, строка 98 · prototype

```
void UE::MultiUserServer::FPagedFilteredConcertLogList::RepopulatePage()
```

[Разбор связанной реализации](symbols-0141.md#sym-140682)

<a id="sym-140711"></a>

## UE::MultiUserServer::FPagedFilteredConcertLogList::CheckAndConditionallyPopulatePage

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/FilteredConcertLogList.h, строка 99 · prototype

```
void UE::MultiUserServer::FPagedFilteredConcertLogList::CheckAndConditionallyPopulatePage()
```

[Разбор связанной реализации](symbols-0141.md#sym-140684)

<a id="sym-140712"></a>

## UE::MultiUserServer::FPagedFilteredConcertLogList::ForEachLogIndexOnPage

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/FilteredConcertLogList.h, строка 104 · prototype

```
void UE::MultiUserServer::FPagedFilteredConcertLogList::ForEachLogIndexOnPage(TFunctionRef<void (size_t FilteredLogIndex)> Callback,FLogsPerPageCount MaxItems=TNumericLimits<FLogsPerPageCount>::Max ())
```

Комментарий исходника

```
Given the current page settings (not validated - assumed corrected), calls Callback with each index in GetFilteredLogs()
that should be an item on the current page.
```

<a id="sym-140713"></a>

## UE::MultiUserServer::FPagedFilteredConcertLogList::GetLogIndicesForPage

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Filter/FilteredConcertLogList.h, строка 106 · prototype

```
TTuple<size_t,size_t> UE::MultiUserServer::FPagedFilteredConcertLogList::GetLogIndicesForPage() const
```

[Разбор связанной реализации](symbols-0141.md#sym-140687)

Комментарий исходника

```
@return Start and last index in GetFilteredLogs() array to accommodate current page settings
```

<a id="sym-140714"></a>

## UE::MultiUserServer::DECLARE_DELEGATE_RetVal_ThreeParams

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/LogScrollingDelegates.h, строка 9 · prototype

```
UE::MultiUserServer::DECLARE_DELEGATE_RetVal_ThreeParams(bool,FCanScrollToLog,const FGuid &,FConcertLogEntryFilterFunc,FText &)
```

Явное объявление · строки 9–9

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FCanScrollToLog,const FGuid &,FConcertLogEntryFilterFunc,FText &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:72  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type, Param3Type))
```

<a id="sym-140715"></a>

## UE::MultiUserServer::DECLARE_DELEGATE_TwoParams

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/LogScrollingDelegates.h, строка 10 · prototype

```
UE::MultiUserServer::DECLARE_DELEGATE_TwoParams(FScrollToLog,const FGuid &,FConcertLogEntryFilterFunc)
```

Явное объявление · строки 10–10

```
Объявляет одноадресный делегат. Аргументы объявления — (FScrollToLog,const FGuid &,FConcertLogEntryFilterFunc). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-140716"></a>

## UE::MultiUserServer::SConcertTransportLog::~SConcertTransportLog

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/SConcertTransportLog.cpp, строка 25 · function

```
UE::MultiUserServer::SConcertTransportLog::~SConcertTransportLog()
```

AST · строки 25–29

```
27 Вызывает ConcertTransportEvents::OnConcertTransportLoggingEnabledChangedEvent().RemoveAll(this)
28 Вызывает UMultiUserServerColumnVisibilitySettings::GetSettings()->OnTransportLogColumnVisibility().RemoveAll(this)
```

<a id="sym-140717"></a>

## UE::MultiUserServer::SConcertTransportLog::Construct

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/SConcertTransportLog.cpp, строка 31 · function

```
void UE::MultiUserServer::SConcertTransportLog::Construct(const FArguments & InArgs,TSharedRef<IConcertLogSource> LogSource,TSharedRef<FEndpointToUserNameCache> InEndpointCache,TSharedRef<FConcertLogTokenizer> InLogTokenizer)
```

AST · строки 31–91

```
33 Записывает в PagedLogList значение MakeShared<FPagedFilteredConcertLogList>(MoveTemp(LogSource), InArgs._Filter)
34 Записывает в EndpointCache значение MoveTemp(InEndpointCache)
35 Записывает в LogTokenizer значение MoveTemp(InLogTokenizer)
36 Записывает в Filter значение InArgs._Filter
38 Операция — ChildSlot [ SAssignNew(EnableLoggingPromptOverlay, SOverlay) +SOverlay::Slot() [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("ToolPanel.GroupBorder")) .BorderBackgroundColor(FSlateColor(FLinearColor(0.6f, 0.6f, 0.6f))) .Padding(2) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Top) [ InArgs._Filter ? InArgs._Filter->BuildFilterWidgets ( FFilterWidgetArgs() .RightOfSearchBar ( ConcertFrontendUtils::CreateViewOptionsComboButton(FOnGetContent::CreateSP(this, &SConcertTransportLog::CreateViewOptionsMenu)) ) ) : SNullWidget::NullWidget ] +SVerticalBox::Slot() .FillHeight(1.f) .Padding(0, 5, 0, 0) [ CreateTableView() ] +SVerticalBox::Slot() .AutoHeight() [ SNew(SConcertTransportLogFooter, PagedLogList.ToSharedRef()) ] ] ] ]
84 Вызывает PagedLogList->OnPageViewChanged().AddSP(this, &SConcertTransportLog::OnPageViewChanged)
86 Вызывает UMultiUserServerColumnVisibilitySettings::GetSettings()->OnTransportLogColumnVisibility().AddSP(this, &SConcertTransportLog::OnColumnVisibilitySettingsChanged)
87 Вызывает ConcertSharedSlate::RestoreColumnVisibilityState(HeaderRow.ToSharedRef(), UMultiUserServerColumnVisibilitySettings::GetSettings()->GetTransportLogColumnVisibility())
89 Вызывает ConcertTransportEvents::OnConcertTransportLoggingEnabledChangedEvent().AddSP(this, &SConcertTransportLog::OnConcertLoggingEnabledChanged)
90 Вызывает OnConcertLoggingEnabledChanged(ConcertTransportEvents::IsLoggingEnabled())
```

<a id="sym-140718"></a>

## UE::MultiUserServer::SConcertTransportLog::CanScrollToLog

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/SConcertTransportLog.cpp, строка 93 · function

```
bool UE::MultiUserServer::SConcertTransportLog::CanScrollToLog(const FGuid & MessageId,FConcertLogEntryFilterFunc FilterFunc) const
```

AST · строки 93–99

```
95 Возвращает PagedLogList->GetFilteredLogsWithId(MessageId).ContainsByPredicate([FilterFunc](const TSharedPtr<FConcertLogEntry>& LogEntry) { return FilterFunc(*LogEntry); })
```

<a id="sym-140719"></a>

## UE::MultiUserServer::SConcertTransportLog::CanScrollToLog::__anon70f8982e0102

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/SConcertTransportLog.cpp, строка 96 · function

```
UE::MultiUserServer::SConcertTransportLog::CanScrollToLog::__anon70f8982e0102(const TSharedPtr<FConcertLogEntry>& LogEntry)
```

Лямбда AST · строки 96–98

```
95 Захват лямбды — [FilterFunc]
97 Возвращает FilterFunc(*LogEntry)
```

<a id="sym-140720"></a>

## UE::MultiUserServer::SConcertTransportLog::ScrollToLog

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/SConcertTransportLog.cpp, строка 101 · function

```
void UE::MultiUserServer::SConcertTransportLog::ScrollToLog(const FGuid & MessageId,FConcertLogEntryFilterFunc FilterFunc) const
```

AST · строки 101–109

```
104 Объявляет — const int32 Index = PagedLogList->GetFilteredLogs().IndexOfByPredicate([MessageId, FilterFunc](const TSharedPtr<FConcertLogEntry>& Entry) { return Entry->Log.MessageId == MessageId && FilterFunc(*Entry); });
108 Вызывает ScrollToLog(Index)
```

<a id="sym-140721"></a>

## UE::MultiUserServer::SConcertTransportLog::ScrollToLog::__anon70f8982e0202

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/SConcertTransportLog.cpp, строка 105 · function

```
UE::MultiUserServer::SConcertTransportLog::ScrollToLog::__anon70f8982e0202(const TSharedPtr<FConcertLogEntry>& Entry)
```

Лямбда AST · строки 105–107

```
104 Захват лямбды — [MessageId, FilterFunc]
106 Возвращает Entry->Log.MessageId == MessageId && FilterFunc(*Entry)
```

<a id="sym-140722"></a>

## UE::MultiUserServer::SConcertTransportLog::CreateTableView

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/SConcertTransportLog.cpp, строка 111 · function

```
TSharedRef<SWidget> UE::MultiUserServer::SConcertTransportLog::CreateTableView()
```

AST · строки 111–120

```
113 Вызывает CreateHeaderRow()
114 Возвращает SAssignNew(LogView, SListView<TSharedPtr<FConcertLogEntry>>) .ListItemsSource(&PagedLogList->GetPageView()) .OnGenerateRow(this, &SConcertTransportLog::OnGenerateActivityRowWidget) .OnContextMenuOpening_Lambda([this](){ return ConcertSharedSlate::MakeTableContextMenu(HeaderRow.ToSharedRef(), GetDefaultColumnVisibilities(), true); }) .SelectionMode(ESelectionMode::Multi) .HeaderRow(HeaderRow)
```

<a id="sym-140723"></a>

## UE::MultiUserServer::SConcertTransportLog::CreateTableView::__anon70f8982e0302

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/SConcertTransportLog.cpp, строка 117 · function

```
UE::MultiUserServer::SConcertTransportLog::CreateTableView::__anon70f8982e0302()
```

Лямбда AST · строки 117–117

```
117 Захват лямбды — [this]
117 Возвращает ConcertSharedSlate::MakeTableContextMenu(HeaderRow.ToSharedRef(), GetDefaultColumnVisibilities(), true)
```

<a id="sym-140724"></a>

## UE::MultiUserServer::SConcertTransportLog::CreateHeaderRow

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/SConcertTransportLog.cpp, строка 122 · function

```
TSharedRef<SHeaderRow> UE::MultiUserServer::SConcertTransportLog::CreateHeaderRow()
```

AST · строки 122–187

```
124 Записывает в HeaderRow значение SNew(SHeaderRow) .OnHiddenColumnsListChanged_Lambda([this]() { if (!bIsUpdatingColumnVisibility) { UMultiUserServerColumnVisibilitySettings::GetSettings()->SetTransportLogColumnVisibility( UE::ConcertSharedSlate::SnapshotColumnVisibilityState(HeaderRow.ToSharedRef()) ); } }) // Create tiny dummy row showing avatar colour to handle the case when a user hides all columns +SHeaderRow::Column(FirstColumnId) .DefaultLabel(FText::GetEmpty()) .FixedWidth(8) // Cannot be hidden .ShouldGenerateWidget(true) .ToolTipText(LOCTEXT("AvatarColumnToolTipText", "The colour of the avatar is affected by log"))
143 Вызывает ForEachPropertyColumn([this](const FProperty& Property, FName ColumnId) { const TMap<FName, FString> ColumnNameOverrides = { { GET_MEMBER_NAME_CHECKED(FConcertLog, MessageAction), TEXT("Action") }, { GET_MEMBER_NAME_CHECKED(FConcertLog, MessageOrderIndex), TEXT("Order Index") }, { GET_MEMBER_NAME_CHECKED(FConcertLog, ChannelId), TEXT("Channel") }, { GET_MEMBER_NAME_CHECKED(FConcertLog, CustomPayloadUncompressedByteSize), TEXT("Size") }, { GET_MEMBER_NAME_CHECKED(FConcertLog, OriginEndpointId), TEXT("Origin") }, { GET_MEMBER_NAME_CHECKED(FConcertLog, DestinationEndpointId), TEXT("Destination") }, { GET_MEMBER_NAME_CHECKED(FConcertLogMetadata, AckState), TEXT("Ack") } }; const TMap<FName, float> ManuallySizeColumns = { { GET_MEMBER_NAME_CHECKED(FConcertLog, Frame), 60 }, { GET_MEMBER_NAME_CHECKED(FConcertLog, MessageId), 280 }, { GET_MEMBER_NAME_CHECKED(FConcertLog, MessageOrderIndex), 60 }, { GET_MEMBER_NAME_CHECKED(FConcertLog, ChannelId), 60 }, { GET_MEMBER_NAME_CHECKED(FConcertLog, Timestamp), 160 }, { GET_MEMBER_NAME_CHECKED(FConcertLog, MessageAction), 80 }, { GET_MEMBER_NAME_CHECKED(FConcertLog, MessageTypeName), 200 }, { GET_MEMBER_NAME_CHECKED(FConcertLog, CustomPayloadTypename), 400 }, { GET_MEMBER_NAME_CHECKED(FConcertLog, MessageAction), 80 }, { GET_MEMBER_NAME_CHECKED(FConcertLog, CustomPayloadUncompressedByteSize), 100 }, { GET_MEMBER_NAME_CHECKED(FConcertLogMetadata, AckState), 45 } }; const FString* LabelOverride = ColumnNameOverrides.Find(ColumnId); const FString PropertyName = LabelOverride ? *LabelOverride : Property.GetAuthoredName(); SHeaderRow::FColumn::FArguments Args = SHeaderRow::FColumn::FArguments() .ColumnId(ColumnId) .DefaultLabel(FText::FromString(PropertyName)) .HAlignCell(HAlign_Center); if (const float* ManualSize = ManuallySizeColumns.Find(ColumnId)) { Args.ManualWidth(*ManualSize); } HeaderRow->AddColumn(Args); })
183 Объявляет — TGuardValue<bool> DoNotSave(bIsUpdatingColumnVisibility, true);
184 Вызывает RestoreDefaultColumnVisiblities()
186 Возвращает HeaderRow.ToSharedRef()
```

<a id="sym-140725"></a>

## UE::MultiUserServer::SConcertTransportLog::CreateHeaderRow::__anon70f8982e0402

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/SConcertTransportLog.cpp, строка 126 · function

```
UE::MultiUserServer::SConcertTransportLog::CreateHeaderRow::__anon70f8982e0402()
```

Лямбда AST · строки 126–133

```
125 Захват лямбды — [this]
127 Если (!bIsUpdatingColumnVisibility)
129   Вызывает UMultiUserServerColumnVisibilitySettings::GetSettings()->SetTransportLogColumnVisibility( UE::ConcertSharedSlate::SnapshotColumnVisibilityState(HeaderRow.ToSharedRef()) )
```

<a id="sym-140726"></a>

## UE::MultiUserServer::SConcertTransportLog::CreateHeaderRow::__anon70f8982e0502

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/SConcertTransportLog.cpp, строка 144 · function

```
UE::MultiUserServer::SConcertTransportLog::CreateHeaderRow::__anon70f8982e0502(const FProperty& Property, FName ColumnId)
```

Лямбда AST · строки 144–181

```
143 Захват лямбды — [this]
145 Объявляет — const TMap<FName, FString> ColumnNameOverrides = { { GET_MEMBER_NAME_CHECKED(FConcertLog, MessageAction), TEXT("Action") }, { GET_MEMBER_NAME_CHECKED(FConcertLog, MessageOrderIndex), TEXT("Order Index") }, { GET_MEMBER_NAME_CHECKED(FConcertLog, ChannelId), TEXT("Channel") }, { GET_MEMBER_NAME_CHECKED(FConcertLog, CustomPayloadUncompressedByteSize), TEXT("Size") }, { GET_MEMBER_NAME_CHECKED(FConcertLog, OriginEndpointId), TEXT("Origin") }, { GET_MEMBER_NAME_CHECKED(FConcertLog, DestinationEndpointId), TEXT("Destination") }, { GET_MEMBER_NAME_CHECKED(FConcertLogMetadata, AckState), TEXT("Ack") } };
154 Объявляет — const TMap<FName, float> ManuallySizeColumns = { { GET_MEMBER_NAME_CHECKED(FConcertLog, Frame), 60 }, { GET_MEMBER_NAME_CHECKED(FConcertLog, MessageId), 280 }, { GET_MEMBER_NAME_CHECKED(FConcertLog, MessageOrderIndex), 60 }, { GET_MEMBER_NAME_CHECKED(FConcertLog, ChannelId), 60 }, { GET_MEMBER_NAME_CHECKED(FConcertLog, Timestamp), 160 }, { GET_MEMBER_NAME_CHECKED(FConcertLog, MessageAction), 80 }, { GET_MEMBER_NAME_CHECKED(FConcertLog, MessageTypeName), 200 }, { GET_MEMBER_NAME_CHECKED(FConcertLog, CustomPayloadTypename), 400 }, { GET_MEMBER_NAME_CHECKED(FConcertLog, MessageAction), 80 }, { GET_MEMBER_NAME_CHECKED(FConcertLog, CustomPayloadUncompressedByteSize), 100 }, { GET_MEMBER_NAME_CHECKED(FConcertLogMetadata, AckState), 45 } };
168 Объявляет — const FString* LabelOverride = ColumnNameOverrides.Find(ColumnId);
169 Объявляет — const FString PropertyName = LabelOverride ? *LabelOverride : Property.GetAuthoredName();
170 Объявляет — SHeaderRow::FColumn::FArguments Args = SHeaderRow::FColumn::FArguments() .ColumnId(ColumnId) .DefaultLabel(FText::FromString(PropertyName)) .HAlignCell(HAlign_Center);
175 Если (const float* ManualSize = ManuallySizeColumns.Find(ColumnId))
177   Вызывает Args.ManualWidth(*ManualSize)
180 Вызывает HeaderRow->AddColumn(Args)
```

<a id="sym-140727"></a>

## UE::MultiUserServer::SConcertTransportLog::OnGenerateActivityRowWidget

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/SConcertTransportLog.cpp, строка 189 · function

```
TSharedRef<ITableRow> UE::MultiUserServer::SConcertTransportLog::OnGenerateActivityRowWidget(TSharedPtr<FConcertLogEntry> Item,const TSharedRef<STableViewBase> & OwnerTable) const
```

AST · строки 189–204

```
191 Объявляет — const TOptional<FConcertClientInfo> OriginInfo = EndpointCache->GetClientInfo(Item->Log.OriginEndpointId);
192 Объявляет — const TOptional<FConcertClientInfo> DestinationInfo = EndpointCache->GetClientInfo(Item->Log.DestinationEndpointId);
193 Объявляет — const FLinearColor AvatarColor = OriginInfo.IsSet() ? OriginInfo->AvatarColor : DestinationInfo.IsSet() ? DestinationInfo->AvatarColor : FLinearColor::Black;
197 Возвращает SNew(SConcertTransportLogRow, Item, OwnerTable, LogTokenizer.ToSharedRef()) .HighlightText_Lambda([this](){ return Filter.IsValid() ? Filter->GetTextSearchFilter()->GetSearchText() : FText(); }) .AvatarColor(AvatarColor) .CanScrollToAckLog(this, &SConcertTransportLog::CanScrollToAckLog) .CanScrollToAckedLog(this, &SConcertTransportLog::CanScrollToAckedLog) .ScrollToAckLog(this, &SConcertTransportLog::ScrollToAckLog) .ScrollToAckedLog(this, &SConcertTransportLog::ScrollToAckedLog)
```

<a id="sym-140728"></a>

## UE::MultiUserServer::SConcertTransportLog::OnGenerateActivityRowWidget::__anon70f8982e0602

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/SConcertTransportLog.cpp, строка 198 · function

```
UE::MultiUserServer::SConcertTransportLog::OnGenerateActivityRowWidget::__anon70f8982e0602()
```

Лямбда AST · строки 198–198

```
198 Захват лямбды — [this]
198 Возвращает Filter.IsValid() ? Filter->GetTextSearchFilter()->GetSearchText() : FText()
```

<a id="sym-140729"></a>

## UE::MultiUserServer::SConcertTransportLog::ForEachPropertyColumn

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/SConcertTransportLog.cpp, строка 206 · function

```
void UE::MultiUserServer::SConcertTransportLog::ForEachPropertyColumn(TFunctionRef<void (const FProperty & ColumnPropertyId,FName ColumnId)> Callback)
```

AST · строки 206–219

```
208 Цикл — for (TFieldIterator<const FProperty> PropertyIt(FConcertLog::StaticStruct()); PropertyIt; ++PropertyIt)
210   Если (!PropertyIt->HasAnyPropertyFlags(CPF_Transient))
212     Вызывает Callback(**PropertyIt, PropertyIt->GetFName())
215 Цикл — for (TFieldIterator<const FProperty> PropertyIt(FConcertLogMetadata::StaticStruct()); PropertyIt; ++PropertyIt)
217   Вызывает Callback(**PropertyIt, PropertyIt->GetFName())
```

<a id="sym-140730"></a>

## UE::MultiUserServer::SConcertTransportLog::RestoreDefaultColumnVisiblities

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/SConcertTransportLog.cpp, строка 221 · function

```
void UE::MultiUserServer::SConcertTransportLog::RestoreDefaultColumnVisiblities()
```

AST · строки 221–229

```
223 Объявляет — const TMap<FName, bool> DefaultVisibilities = GetDefaultColumnVisibilities();
224 Вызывает ForEachPropertyColumn([this, &DefaultVisibilities](const FProperty& Property, FName ColumnId) { const bool* Visibility = DefaultVisibilities.Find(ColumnId); HeaderRow->SetShowGeneratedColumn(ColumnId, Visibility ? *Visibility : true); })
```

<a id="sym-140731"></a>

## UE::MultiUserServer::SConcertTransportLog::RestoreDefaultColumnVisiblities::__anon70f8982e0702

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/SConcertTransportLog.cpp, строка 225 · function

```
UE::MultiUserServer::SConcertTransportLog::RestoreDefaultColumnVisiblities::__anon70f8982e0702(const FProperty& Property, FName ColumnId)
```

Лямбда AST · строки 225–228

```
224 Захват лямбды — [this, &DefaultVisibilities]
226 Объявляет — const bool* Visibility = DefaultVisibilities.Find(ColumnId);
227 Вызывает HeaderRow->SetShowGeneratedColumn(ColumnId, Visibility ? *Visibility : true)
```

<a id="sym-140732"></a>

## UE::MultiUserServer::SConcertTransportLog::GetDefaultColumnVisibilities

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/SConcertTransportLog.cpp, строка 231 · function

```
TMap<FName,bool> UE::MultiUserServer::SConcertTransportLog::GetDefaultColumnVisibilities() const
```

AST · строки 231–241

```
233 Возвращает { { GET_MEMBER_NAME_CHECKED(FConcertLog, Frame), false }, { GET_MEMBER_NAME_CHECKED(FConcertLog, MessageId), false }, { GET_MEMBER_NAME_CHECKED(FConcertLog, MessageOrderIndex), false }, { GET_MEMBER_NAME_CHECKED(FConcertLog, ChannelId), false }, { GET_MEMBER_NAME_CHECKED(FConcertLog, CustomPayloadTypename), false }, { GET_MEMBER_NAME_CHECKED(FConcertLog, StringPayload), false} }
```

<a id="sym-140733"></a>

## UE::MultiUserServer::SConcertTransportLog::CreateViewOptionsMenu

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/SConcertTransportLog.cpp, строка 243 · function

```
TSharedRef<SWidget> UE::MultiUserServer::SConcertTransportLog::CreateViewOptionsMenu()
```

AST · строки 243–278

```
245 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
247 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("AutoScroll", "Auto Scroll"), LOCTEXT("AutoScroll_Tooltip", "Automatically scroll as new logs arrive (affects last page)"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this](){ bAutoScroll = !bAutoScroll; }), FCanExecuteAction::CreateLambda([] { return true; }), FIsActionChecked::CreateLambda([this] { return bAutoScroll; })), NAME_None, EUserInterfaceActionType::ToggleButton )
259 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("DisplayTimestampInRelativeTime", "Display Relative Time"), TAttribute<FText>::CreateLambda([this]() { const bool bIsVisible = HeaderRow->IsColumnVisible(GET_MEMBER_NAME_CHECKED(FConcertLog, Timestamp)); return bIsVisible ? LOCTEXT("DisplayTimestampInRelativeTime.Tooltip.Visible", "Display the Last Modified column in relative time?") : LOCTEXT("DisplayTimestampInRelativeTime.Tooltip.Hidden", "Disabled because the Timestamp column is hidden."); }), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SConcertTransportLog::OnFilterMenuChecked), FCanExecuteAction::CreateLambda([this] { return HeaderRow->IsColumnVisible(GET_MEMBER_NAME_CHECKED(FConcertLog, Timestamp)); }), FIsActionChecked::CreateLambda([this] { return UConcertTransportLogSettings::GetSettings()->TimestampTimeFormat == ETimeFormat::Relative; })), NAME_None, EUserInterfaceActionType::ToggleButton )
277 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-140734"></a>

## UE::MultiUserServer::SConcertTransportLog::CreateViewOptionsMenu::__anon70f8982e0802

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/SConcertTransportLog.cpp, строка 252 · function

```
UE::MultiUserServer::SConcertTransportLog::CreateViewOptionsMenu::__anon70f8982e0802()
```

Лямбда AST · строки 252–252

```
252 Захват лямбды — [this]
252 Записывает в bAutoScroll значение !bAutoScroll
```

<a id="sym-140735"></a>

## UE::MultiUserServer::SConcertTransportLog::CreateViewOptionsMenu::__anon70f8982e0902

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/SConcertTransportLog.cpp, строка 253 · function

```
UE::MultiUserServer::SConcertTransportLog::CreateViewOptionsMenu::__anon70f8982e0902
```

Лямбда AST · строки 253–253

```
253 Захват лямбды — []
253 Возвращает true
```

<a id="sym-140736"></a>

## UE::MultiUserServer::SConcertTransportLog::CreateViewOptionsMenu::__anon70f8982e0a02

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/SConcertTransportLog.cpp, строка 254 · function

```
UE::MultiUserServer::SConcertTransportLog::CreateViewOptionsMenu::__anon70f8982e0a02
```

Лямбда AST · строки 254–254

```
254 Захват лямбды — [this]
254 Возвращает bAutoScroll
```

<a id="sym-140737"></a>

## UE::MultiUserServer::SConcertTransportLog::CreateViewOptionsMenu::__anon70f8982e0b02

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/SConcertTransportLog.cpp, строка 262 · function

```
UE::MultiUserServer::SConcertTransportLog::CreateViewOptionsMenu::__anon70f8982e0b02()
```

Лямбда AST · строки 262–267

```
261 Захват лямбды — [this]
263 Объявляет — const bool bIsVisible = HeaderRow->IsColumnVisible(GET_MEMBER_NAME_CHECKED(FConcertLog, Timestamp));
264 Возвращает bIsVisible ? LOCTEXT("DisplayTimestampInRelativeTime.Tooltip.Visible", "Display the Last Modified column in relative time?") : LOCTEXT("DisplayTimestampInRelativeTime.Tooltip.Hidden", "Disabled because the Timestamp column is hidden.")
```

<a id="sym-140738"></a>

## UE::MultiUserServer::SConcertTransportLog::CreateViewOptionsMenu::__anon70f8982e0c02

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/SConcertTransportLog.cpp, строка 271 · function

```
UE::MultiUserServer::SConcertTransportLog::CreateViewOptionsMenu::__anon70f8982e0c02
```

Лямбда AST · строки 271–271

```
271 Захват лямбды — [this]
271 Возвращает HeaderRow->IsColumnVisible(GET_MEMBER_NAME_CHECKED(FConcertLog, Timestamp))
```

<a id="sym-140739"></a>

## UE::MultiUserServer::SConcertTransportLog::CreateViewOptionsMenu::__anon70f8982e0d02

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/SConcertTransportLog.cpp, строка 272 · function

```
UE::MultiUserServer::SConcertTransportLog::CreateViewOptionsMenu::__anon70f8982e0d02
```

Лямбда AST · строки 272–272

```
272 Захват лямбды — [this]
272 Возвращает UConcertTransportLogSettings::GetSettings()->TimestampTimeFormat == ETimeFormat::Relative
```

<a id="sym-140740"></a>

## UE::MultiUserServer::SConcertTransportLog::OnFilterMenuChecked

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/SConcertTransportLog.cpp, строка 280 · function

```
void UE::MultiUserServer::SConcertTransportLog::OnFilterMenuChecked()
```

AST · строки 280–297

```
282 Объявляет — UConcertTransportLogSettings* Settings = UConcertTransportLogSettings::GetSettings();
284 Выбор ветви — switch (Settings->TimestampTimeFormat)
286   Ветка ETimeFormat::Relative
287     Записывает в Settings->TimestampTimeFormat значение ETimeFormat::Absolute
288     Выходит из ближайшего цикла или switch — break;
289   Ветка ETimeFormat::Absolute
290     Записывает в Settings->TimestampTimeFormat значение ETimeFormat::Relative
291     Выходит из ближайшего цикла или switch — break;
292   Ветка default
293     Вызывает checkNoEntry()
296 Вызывает Settings->SaveConfig()
```

<a id="sym-140741"></a>

## UE::MultiUserServer::SConcertTransportLog::OnPageViewChanged

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/SConcertTransportLog.cpp, строка 299 · function

```
void UE::MultiUserServer::SConcertTransportLog::OnPageViewChanged(const TArray<TSharedPtr<FConcertLogEntry>> &)
```

AST · строки 299–307

```
301 Вызывает LogView->RequestListRefresh()
303 Если (bAutoScroll && PagedLogList->GetCurrentPage() == PagedLogList->GetNumPages() - 1)
305   Вызывает LogView->ScrollToBottom()
```

<a id="sym-140742"></a>

## UE::MultiUserServer::SConcertTransportLog::OnColumnVisibilitySettingsChanged

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/SConcertTransportLog.cpp, строка 309 · function

```
void UE::MultiUserServer::SConcertTransportLog::OnColumnVisibilitySettingsChanged(const FColumnVisibilitySnapshot & ColumnSnapshot)
```

AST · строки 309–313

```
311 Объявляет — TGuardValue<bool> GuardValue(bIsUpdatingColumnVisibility, true);
312 Вызывает ConcertSharedSlate::RestoreColumnVisibilityState(HeaderRow.ToSharedRef(), ColumnSnapshot)
```

<a id="sym-140743"></a>

## UE::MultiUserServer::SConcertTransportLog::OnConcertLoggingEnabledChanged

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/SConcertTransportLog.cpp, строка 315 · function

```
void UE::MultiUserServer::SConcertTransportLog::OnConcertLoggingEnabledChanged(bool bNewEnabled)
```

AST · строки 315–325

```
317 Если (!bNewEnabled)
319   Вызывает EnableLoggingPromptOverlay->AddSlot().AttachWidget(SAssignNew(EnableLoggingPrompt, SPromptConcertLoggingEnabled))
321 Иначе
321   Если (EnableLoggingPrompt)
323     Вызывает EnableLoggingPromptOverlay->RemoveSlot(EnableLoggingPrompt.ToSharedRef())
```

<a id="sym-140744"></a>

## UE::MultiUserServer::SConcertTransportLog::CanScrollToAckLog

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/SConcertTransportLog.cpp, строка 327 · function

```
bool UE::MultiUserServer::SConcertTransportLog::CanScrollToAckLog(const FGuid & MessageId) const
```

AST · строки 327–333

```
329 Возвращает CanScrollToLog(MessageId, [MessageId](const FConcertLogEntry& Entry) { return SharedCanScrollToAckLog(MessageId, Entry); })
```

<a id="sym-140745"></a>

## UE::MultiUserServer::SConcertTransportLog::CanScrollToAckLog::__anon70f8982e0e02

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/SConcertTransportLog.cpp, строка 330 · function

```
UE::MultiUserServer::SConcertTransportLog::CanScrollToAckLog::__anon70f8982e0e02(const FConcertLogEntry& Entry)
```

Лямбда AST · строки 330–332

```
329 Захват лямбды — [MessageId]
331 Возвращает SharedCanScrollToAckLog(MessageId, Entry)
```

<a id="sym-140746"></a>

## UE::MultiUserServer::SConcertTransportLog::CanScrollToAckedLog

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/SConcertTransportLog.cpp, строка 335 · function

```
bool UE::MultiUserServer::SConcertTransportLog::CanScrollToAckedLog(const FGuid & MessageId) const
```

AST · строки 335–341

```
337 Возвращает CanScrollToLog(MessageId, [MessageId](const FConcertLogEntry& Entry) { return SharedCanScrollToAckedLog(MessageId, Entry); })
```

<a id="sym-140747"></a>

## UE::MultiUserServer::SConcertTransportLog::CanScrollToAckedLog::__anon70f8982e0f02

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/SConcertTransportLog.cpp, строка 338 · function

```
UE::MultiUserServer::SConcertTransportLog::CanScrollToAckedLog::__anon70f8982e0f02(const FConcertLogEntry& Entry)
```

Лямбда AST · строки 338–340

```
337 Захват лямбды — [MessageId]
339 Возвращает SharedCanScrollToAckedLog(MessageId, Entry)
```

<a id="sym-140748"></a>

## UE::MultiUserServer::SConcertTransportLog::ScrollToAckLog

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/SConcertTransportLog.cpp, строка 343 · function

```
void UE::MultiUserServer::SConcertTransportLog::ScrollToAckLog(const FGuid & MessageId) const
```

AST · строки 343–349

```
345 Вызывает ScrollToLog(MessageId, [MessageId](const FConcertLogEntry& Entry) { return SharedCanScrollToAckLog(MessageId, Entry); })
```

<a id="sym-140749"></a>

## UE::MultiUserServer::SConcertTransportLog::ScrollToAckLog::__anon70f8982e1002

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/SConcertTransportLog.cpp, строка 346 · function

```
UE::MultiUserServer::SConcertTransportLog::ScrollToAckLog::__anon70f8982e1002(const FConcertLogEntry& Entry)
```

Лямбда AST · строки 346–348

```
345 Захват лямбды — [MessageId]
347 Возвращает SharedCanScrollToAckLog(MessageId, Entry)
```

<a id="sym-140750"></a>

## UE::MultiUserServer::SConcertTransportLog::ScrollToAckedLog

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/SConcertTransportLog.cpp, строка 351 · function

```
void UE::MultiUserServer::SConcertTransportLog::ScrollToAckedLog(const FGuid & MessageId) const
```

AST · строки 351–357

```
353 Вызывает ScrollToLog(MessageId, [MessageId](const FConcertLogEntry& Entry) { return SharedCanScrollToAckedLog(MessageId, Entry); })
```

<a id="sym-140751"></a>

## UE::MultiUserServer::SConcertTransportLog::ScrollToAckedLog::__anon70f8982e1102

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/SConcertTransportLog.cpp, строка 354 · function

```
UE::MultiUserServer::SConcertTransportLog::ScrollToAckedLog::__anon70f8982e1102(const FConcertLogEntry& Entry)
```

Лямбда AST · строки 354–356

```
353 Захват лямбды — [MessageId]
355 Возвращает SharedCanScrollToAckedLog(MessageId, Entry)
```

<a id="sym-140752"></a>

## UE::MultiUserServer::SConcertTransportLog::SharedCanScrollToAckLog

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/SConcertTransportLog.cpp, строка 359 · function

```
bool UE::MultiUserServer::SConcertTransportLog::SharedCanScrollToAckLog(const FGuid & MessageId,const FConcertLogEntry & Entry)
```

AST · строки 359–363

```
362 Возвращает Entry.Log.MessageId == MessageId && Entry.Log.MessageAction == EConcertLogMessageAction::Process
```

<a id="sym-140753"></a>

## UE::MultiUserServer::SConcertTransportLog::SharedCanScrollToAckedLog

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/SConcertTransportLog.cpp, строка 365 · function

```
bool UE::MultiUserServer::SConcertTransportLog::SharedCanScrollToAckedLog(const FGuid & MessageId,const FConcertLogEntry & Entry)
```

AST · строки 365–369

```
368 Возвращает Entry.Log.MessageId == MessageId && Entry.Log.MessageAction == EConcertLogMessageAction::Send
```

<a id="sym-140754"></a>

## UE::MultiUserServer::SConcertTransportLog::ScrollToLog

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/SConcertTransportLog.cpp, строка 371 · function

```
void UE::MultiUserServer::SConcertTransportLog::ScrollToLog(const int32 LogIndex) const
```

AST · строки 371–379

```
373 Если (const TOptional<FPagedFilteredConcertLogList::FPageCount> PageIndex = PagedLogList->GetPageOf(LogIndex); PageIndex && PagedLogList->GetFilteredLogs().IsValidIndex(LogIndex))
375   Вызывает PagedLogList->SetPage(*PageIndex)
376   Вызывает LogView->RequestNavigateToItem(PagedLogList->GetFilteredLogs()[LogIndex])
377   Вызывает LogView->SetSelection(PagedLogList->GetFilteredLogs()[LogIndex])
```

<a id="sym-140755"></a>

## UE::MultiUserServer::SConcertTransportLog::SLATE_BEGIN_ARGS

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/SConcertTransportLog.h, строка 38 · function

```
UE::MultiUserServer::SConcertTransportLog::SLATE_BEGIN_ARGS(SConcertTransportLog)
```

AST · строки 38–39

```
39 Пустое тело функции.
```

<a id="sym-140756"></a>

## UE::MultiUserServer::SConcertTransportLog::SLATE_ARGUMENT

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/SConcertTransportLog.h, строка 41 · prototype

```
UE::MultiUserServer::SConcertTransportLog::SLATE_ARGUMENT(TSharedPtr<FConcertLogFilter_FrontendRoot>,Filter)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
Optional filters to display in UI
```

<a id="sym-140757"></a>

## UE::MultiUserServer::SConcertTransportLog::Construct

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/SConcertTransportLog.h, строка 45 · prototype

```
void UE::MultiUserServer::SConcertTransportLog::Construct(const FArguments & InArgs,TSharedRef<IConcertLogSource> LogSource,TSharedRef<FEndpointToUserNameCache> InEndpointCache,TSharedRef<FConcertLogTokenizer> InLogTokenizer)
```

[Разбор связанной реализации](symbols-0141.md#sym-140717)

<a id="sym-140758"></a>

## UE::MultiUserServer::SConcertTransportLog::CanScrollToLog

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/SConcertTransportLog.h, строка 47 · prototype

```
bool UE::MultiUserServer::SConcertTransportLog::CanScrollToLog(const FGuid & MessageId,FConcertLogEntryFilterFunc FilterFunc) const
```

[Разбор связанной реализации](symbols-0141.md#sym-140718)

<a id="sym-140759"></a>

## UE::MultiUserServer::SConcertTransportLog::ScrollToLog

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/SConcertTransportLog.h, строка 48 · prototype

```
void UE::MultiUserServer::SConcertTransportLog::ScrollToLog(const FGuid & MessageId,FConcertLogEntryFilterFunc FilterFunc) const
```

[Разбор связанной реализации](symbols-0141.md#sym-140720)

<a id="sym-140760"></a>

## UE::MultiUserServer::SConcertTransportLog::CreateTableView

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/SConcertTransportLog.h, строка 77 · prototype

```
TSharedRef<SWidget> UE::MultiUserServer::SConcertTransportLog::CreateTableView()
```

[Разбор связанной реализации](symbols-0141.md#sym-140722)

Комментарий исходника

```
Table view creation
```

<a id="sym-140761"></a>

## UE::MultiUserServer::SConcertTransportLog::CreateHeaderRow

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/SConcertTransportLog.h, строка 78 · prototype

```
TSharedRef<SHeaderRow> UE::MultiUserServer::SConcertTransportLog::CreateHeaderRow()
```

[Разбор связанной реализации](symbols-0141.md#sym-140724)

<a id="sym-140762"></a>

## UE::MultiUserServer::SConcertTransportLog::OnGenerateActivityRowWidget

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/SConcertTransportLog.h, строка 79 · prototype

```
TSharedRef<ITableRow> UE::MultiUserServer::SConcertTransportLog::OnGenerateActivityRowWidget(TSharedPtr<FConcertLogEntry> Item,const TSharedRef<STableViewBase> & OwnerTable) const
```

[Разбор связанной реализации](symbols-0141.md#sym-140727)

<a id="sym-140763"></a>

## UE::MultiUserServer::SConcertTransportLog::ForEachPropertyColumn

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/SConcertTransportLog.h, строка 81 · prototype

```
void UE::MultiUserServer::SConcertTransportLog::ForEachPropertyColumn(TFunctionRef<void (const FProperty & ColumnPropertyId,FName ColumnId)> Callback)
```

[Разбор связанной реализации](symbols-0141.md#sym-140729)

<a id="sym-140764"></a>

## UE::MultiUserServer::SConcertTransportLog::RestoreDefaultColumnVisiblities

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/SConcertTransportLog.h, строка 83 · prototype

```
void UE::MultiUserServer::SConcertTransportLog::RestoreDefaultColumnVisiblities()
```

[Разбор связанной реализации](symbols-0141.md#sym-140730)

<a id="sym-140765"></a>

## UE::MultiUserServer::SConcertTransportLog::GetDefaultColumnVisibilities

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/SConcertTransportLog.h, строка 84 · prototype

```
TMap<FName,bool> UE::MultiUserServer::SConcertTransportLog::GetDefaultColumnVisibilities() const
```

[Разбор связанной реализации](symbols-0141.md#sym-140732)

<a id="sym-140766"></a>

## UE::MultiUserServer::SConcertTransportLog::CreateViewOptionsMenu

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/SConcertTransportLog.h, строка 86 · prototype

```
TSharedRef<SWidget> UE::MultiUserServer::SConcertTransportLog::CreateViewOptionsMenu()
```

[Разбор связанной реализации](symbols-0141.md#sym-140733)

<a id="sym-140767"></a>

## UE::MultiUserServer::SConcertTransportLog::OnFilterMenuChecked

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/SConcertTransportLog.h, строка 87 · prototype

```
void UE::MultiUserServer::SConcertTransportLog::OnFilterMenuChecked()
```

[Разбор связанной реализации](symbols-0141.md#sym-140740)

<a id="sym-140768"></a>

## UE::MultiUserServer::SConcertTransportLog::OnPageViewChanged

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/SConcertTransportLog.h, строка 88 · prototype

```
void UE::MultiUserServer::SConcertTransportLog::OnPageViewChanged(const TArray<TSharedPtr<FConcertLogEntry>> &)
```

[Разбор связанной реализации](symbols-0141.md#sym-140741)

<a id="sym-140769"></a>

## UE::MultiUserServer::SConcertTransportLog::OnColumnVisibilitySettingsChanged

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/SConcertTransportLog.h, строка 89 · prototype

```
void UE::MultiUserServer::SConcertTransportLog::OnColumnVisibilitySettingsChanged(const FColumnVisibilitySnapshot & ColumnSnapshot)
```

[Разбор связанной реализации](symbols-0141.md#sym-140742)

<a id="sym-140770"></a>

## UE::MultiUserServer::SConcertTransportLog::OnConcertLoggingEnabledChanged

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/SConcertTransportLog.h, строка 91 · prototype

```
void UE::MultiUserServer::SConcertTransportLog::OnConcertLoggingEnabledChanged(bool bNewEnabled)
```

[Разбор связанной реализации](symbols-0141.md#sym-140743)

<a id="sym-140771"></a>

## UE::MultiUserServer::SConcertTransportLog::CanScrollToAckLog

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/SConcertTransportLog.h, строка 93 · prototype

```
bool UE::MultiUserServer::SConcertTransportLog::CanScrollToAckLog(const FGuid & MessageId) const
```

[Разбор связанной реализации](symbols-0141.md#sym-140744)

<a id="sym-140772"></a>

## UE::MultiUserServer::SConcertTransportLog::CanScrollToAckedLog

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/SConcertTransportLog.h, строка 94 · prototype

```
bool UE::MultiUserServer::SConcertTransportLog::CanScrollToAckedLog(const FGuid & MessageId) const
```

[Разбор связанной реализации](symbols-0141.md#sym-140746)

<a id="sym-140773"></a>

## UE::MultiUserServer::SConcertTransportLog::ScrollToAckLog

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/SConcertTransportLog.h, строка 95 · prototype

```
void UE::MultiUserServer::SConcertTransportLog::ScrollToAckLog(const FGuid & MessageId) const
```

[Разбор связанной реализации](symbols-0141.md#sym-140748)

<a id="sym-140774"></a>

## UE::MultiUserServer::SConcertTransportLog::ScrollToAckedLog

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/SConcertTransportLog.h, строка 96 · prototype

```
void UE::MultiUserServer::SConcertTransportLog::ScrollToAckedLog(const FGuid & MessageId) const
```

[Разбор связанной реализации](symbols-0141.md#sym-140750)

<a id="sym-140775"></a>

## UE::MultiUserServer::SConcertTransportLog::SharedCanScrollToAckLog

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/SConcertTransportLog.h, строка 97 · prototype

```
bool UE::MultiUserServer::SConcertTransportLog::SharedCanScrollToAckLog(const FGuid & MessageId,const FConcertLogEntry & Entry)
```

[Разбор связанной реализации](symbols-0141.md#sym-140752)

<a id="sym-140776"></a>

## UE::MultiUserServer::SConcertTransportLog::SharedCanScrollToAckedLog

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/SConcertTransportLog.h, строка 98 · prototype

```
bool UE::MultiUserServer::SConcertTransportLog::SharedCanScrollToAckedLog(const FGuid & MessageId,const FConcertLogEntry & Entry)
```

[Разбор связанной реализации](symbols-0141.md#sym-140753)

<a id="sym-140777"></a>

## UE::MultiUserServer::SConcertTransportLog::ScrollToLog

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/SConcertTransportLog.h, строка 100 · prototype

```
void UE::MultiUserServer::SConcertTransportLog::ScrollToLog(const int32 LogIndex) const
```

[Разбор связанной реализации](symbols-0141.md#sym-140754)

<a id="sym-140778"></a>

## UE::MultiUserServer::SConcertTransportLogFooter::Construct

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/SConcertTransportLogFooter.cpp, строка 32 · function

```
void UE::MultiUserServer::SConcertTransportLogFooter::Construct(const FArguments & InArgs,TSharedRef<FPagedFilteredConcertLogList> InPagedLogList)
```

AST · строки 32–123

```
34 Объявляет — using namespace UE::MultiUserServer::Private;
35 Записывает в PagedLogList значение MoveTemp(InPagedLogList)
37 Операция — ChildSlot [ SNew(SHorizontalBox) // Page selection +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SSpinBox<FPagedFilteredConcertLogList::FPageCount>) .Value_Lambda([this](){ return PagedLogList->GetFilteredLogs().Num() == 0 ? 0 : PagedLogList->GetCurrentPage() + 1; }) .OnValueChanged_Lambda([this](FPagedFilteredConcertLogList::FPageCount NewValue) { PagedLogList->SetPage(NewValue - 1); }) .MinValue(0) .MaxValue_Lambda([this]() { return PagedLogList->GetNumPages(); }) ] // Page counter +SHorizontalBox::Slot() .AutoWidth() .Padding(2, 0, 0, 0) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text_Lambda([this](){ return FText::Format(LOCTEXT("PageCounterFormat", "of {0} {0}|plural(one=page,other=pages)"), PagedLogList->GetNumPages()); }) ] // Logs per page text +SHorizontalBox::Slot() .AutoWidth() .Padding(30, 0, 0, 0) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("LogePerPageText", "Logs per page")) ] // Logs per page combo box +SHorizontalBox::Slot() .AutoWidth() .Padding(3, 0, 0, 0) .VAlign(VAlign_Center) [ SNew(SComboBox<TSharedPtr<FPagedFilteredConcertLogList::FLogsPerPageCount>>) .InitiallySelectedItem(PageSizeOptions[DefaultPageSizeIndex]) .OnSelectionChanged_Lambda([this](const TSharedPtr<FPagedFilteredConcertLogList::FLogsPerPageCount>& NewCount, ESelectInfo::Type){ PagedLogList->SetLogsPerPage(*NewCount); }) .OnGenerateWidget_Lambda([](const TSharedPtr<FPagedFilteredConcertLogList::FLogsPerPageCount>& Count) { return SNew(STextBlock).Text(FText::FromString(FString::FromInt(*Count))); }) .OptionsSource(&PageSizeOptions) [ SNew(STextBlock).Text_Lambda([this](){ return FText::FromString(FString::FromInt(PagedLogList->GetLogsPerPage())); }) ] ] // Log counter +SHorizontalBox::Slot() .AutoWidth() .Padding(30, 0, 0, 0) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text_Lambda([this]() { return PagedLogList->IsBufferFull() ? FText::Format(LOCTEXT("LogCounterFormat.Full", "{0} filtered {0}|plural(one=log,other=logs) (buffer full)"), PagedLogList->GetFilteredLogs().Num()) : FText::Format(LOCTEXT("LogCounterFormat.NotFull", "{0} filtered {0}|plural(one=log,other=logs)"), PagedLogList->GetFilteredLogs().Num()); }) ] // Gap Filler +SHorizontalBox::Slot() .FillWidth(1.0) [ SNew(SSpacer) ] // Disable logging button +SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .OnClicked_Lambda([](){ ConcertTransportEvents::SetLoggingEnabled(false); return FReply::Handled(); }) .ToolTipText(LOCTEXT("DisableLoggingVisibility.Button.Tooltip", "Executes Concert.DisableLogging")) [ SNew(STextBlock) .Text(LOCTEXT("DisableLoggingVisibility.Button.Text", "Disable Logging")) ] ] ]
```

<a id="sym-140779"></a>

## UE::MultiUserServer::SConcertTransportLogFooter::Construct::__anonc63e665d0102

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/SConcertTransportLogFooter.cpp, строка 47 · function

```
UE::MultiUserServer::SConcertTransportLogFooter::Construct::__anonc63e665d0102()
```

Лямбда AST · строки 47–47

```
47 Захват лямбды — [this]
47 Возвращает PagedLogList->GetFilteredLogs().Num() == 0 ? 0 : PagedLogList->GetCurrentPage() + 1
```

<a id="sym-140780"></a>

## UE::MultiUserServer::SConcertTransportLogFooter::Construct::__anonc63e665d0202

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/SConcertTransportLogFooter.cpp, строка 48 · function

```
UE::MultiUserServer::SConcertTransportLogFooter::Construct::__anonc63e665d0202(FPagedFilteredConcertLogList::FPageCount NewValue)
```

Лямбда AST · строки 48–48

```
48 Захват лямбды — [this]
48 Вызывает PagedLogList->SetPage(NewValue - 1)
```

<a id="sym-140781"></a>

## UE::MultiUserServer::SConcertTransportLogFooter::Construct::__anonc63e665d0302

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/SConcertTransportLogFooter.cpp, строка 50 · function

```
UE::MultiUserServer::SConcertTransportLogFooter::Construct::__anonc63e665d0302()
```

Лямбда AST · строки 50–50

```
50 Захват лямбды — [this]
50 Возвращает PagedLogList->GetNumPages()
```

<a id="sym-140782"></a>

## UE::MultiUserServer::SConcertTransportLogFooter::Construct::__anonc63e665d0402

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/SConcertTransportLogFooter.cpp, строка 60 · function

```
UE::MultiUserServer::SConcertTransportLogFooter::Construct::__anonc63e665d0402()
```

Лямбда AST · строки 60–60

```
60 Захват лямбды — [this]
60 Возвращает FText::Format(LOCTEXT("PageCounterFormat", "of {0} {0}|plural(one=page,other=pages)"), PagedLogList->GetNumPages())
```

<a id="sym-140783"></a>

## UE::MultiUserServer::SConcertTransportLogFooter::Construct::__anonc63e665d0502

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/SConcertTransportLogFooter.cpp, строка 81 · function

```
UE::MultiUserServer::SConcertTransportLogFooter::Construct::__anonc63e665d0502(const TSharedPtr<FPagedFilteredConcertLogList::FLogsPerPageCount>& NewCount, ESelectInfo::Type)
```

Лямбда AST · строки 81–81

```
81 Захват лямбды — [this]
81 Вызывает PagedLogList->SetLogsPerPage(*NewCount)
```

<a id="sym-140784"></a>

## UE::MultiUserServer::SConcertTransportLogFooter::Construct::__anonc63e665d0602

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/SConcertTransportLogFooter.cpp, строка 82 · function

```
UE::MultiUserServer::SConcertTransportLogFooter::Construct::__anonc63e665d0602(const TSharedPtr<FPagedFilteredConcertLogList::FLogsPerPageCount>& Count)
```

Лямбда AST · строки 82–82

```
82 Захват лямбды — []
82 Возвращает SNew(STextBlock).Text(FText::FromString(FString::FromInt(*Count)))
```

<a id="sym-140785"></a>

## UE::MultiUserServer::SConcertTransportLogFooter::Construct::__anonc63e665d0702

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/SConcertTransportLogFooter.cpp, строка 85 · function

```
UE::MultiUserServer::SConcertTransportLogFooter::Construct::__anonc63e665d0702()
```

Лямбда AST · строки 85–85

```
85 Захват лямбды — [this]
85 Возвращает FText::FromString(FString::FromInt(PagedLogList->GetLogsPerPage()))
```

<a id="sym-140786"></a>

## UE::MultiUserServer::SConcertTransportLogFooter::Construct::__anonc63e665d0802

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/SConcertTransportLogFooter.cpp, строка 97 · function

```
UE::MultiUserServer::SConcertTransportLogFooter::Construct::__anonc63e665d0802()
```

Лямбда AST · строки 97–101

```
96 Захват лямбды — [this]
98 Возвращает PagedLogList->IsBufferFull() ? FText::Format(LOCTEXT("LogCounterFormat.Full", "{0} filtered {0}|plural(one=log,other=logs) (buffer full)"), PagedLogList->GetFilteredLogs().Num()) : FText::Format(LOCTEXT("LogCounterFormat.NotFull", "{0} filtered {0}|plural(one=log,other=logs)"), PagedLogList->GetFilteredLogs().Num())
```

<a id="sym-140787"></a>

## UE::MultiUserServer::SConcertTransportLogFooter::Construct::__anonc63e665d0902

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/SConcertTransportLogFooter.cpp, строка 115 · function

```
UE::MultiUserServer::SConcertTransportLogFooter::Construct::__anonc63e665d0902()
```

Лямбда AST · строки 115–115

```
115 Захват лямбды — []
115 Вызывает ConcertTransportEvents::SetLoggingEnabled(false)
115 Возвращает FReply::Handled()
```

<a id="sym-140788"></a>

## UE::MultiUserServer::SConcertTransportLogFooter::DECLARE_DELEGATE_OneParam

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/SConcertTransportLogFooter.h, строка 20 · function

```
UE::MultiUserServer::SConcertTransportLogFooter::DECLARE_DELEGATE_OneParam(FExtendContextMenu,FMenuBuilder &)
```

Границы Ctags · строки 20–21

```
21 Пустое тело функции.
```

<a id="sym-140789"></a>

## UE::MultiUserServer::SConcertTransportLogFooter::SLATE_END_ARGS

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/SConcertTransportLogFooter.h, строка 22 · prototype

```
UE::MultiUserServer::SConcertTransportLogFooter::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-140790"></a>

## UE::MultiUserServer::SConcertTransportLogRow::Construct

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/SConcertTransportLogRow.cpp, строка 22 · function

```
void UE::MultiUserServer::SConcertTransportLogRow::Construct(const FArguments & InArgs,TSharedPtr<FConcertLogEntry> InLogEntry,const TSharedRef<STableViewBase> & InOwnerTableView,TSharedRef<FConcertLogTokenizer> InTokenizer)
```

AST · строки 22–36

```
24 Записывает в LogEntry значение MoveTemp(InLogEntry)
25 Записывает в Tokenizer значение MoveTemp(InTokenizer)
26 Записывает в HighlightText значение InArgs._HighlightText
28 Записывает в AvatarColor значение InArgs._AvatarColor
29 Записывает в CanScrollToAckLogFunc значение InArgs._CanScrollToAckLog
30 Записывает в CanScrollToAckedLogFunc значение InArgs._CanScrollToAckedLog
31 Записывает в ScrollToAckLogFunc значение InArgs._ScrollToAckLog
32 Записывает в ScrollToAckedLogFunc значение InArgs._ScrollToAckedLog
33 Вызывает check(ScrollToAckLogFunc.IsBound() && ScrollToAckedLogFunc.IsBound())
35 Вызывает SMultiColumnTableRow<TSharedPtr<FConcertLogEntry>>::Construct(FSuperRowType::FArguments(), InOwnerTableView)
```

<a id="sym-140791"></a>

## UE::MultiUserServer::SConcertTransportLogRow::GenerateWidgetForColumn

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/SConcertTransportLogRow.cpp, строка 38 · function

```
TSharedRef<SWidget> UE::MultiUserServer::SConcertTransportLogRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST с фрагментами · строки 38–62

```
40 Если (ColumnName == SConcertTransportLog::FirstColumnId)
42   Возвращает SNew(SHorizontalBox) +SHorizontalBox::Slot() .Padding(2, 1) [ SNew(SColorBlock) .Color(AvatarColor) .Size(FVector2D(4.f, 16.f)) ]
52 Операция — using FColumnWidgetFactoryFunc = TSharedRef<SWidget>(SConcertTransportLogRow::*)(const FName& InColumnName);
53 Объявляет — const TMap<FName, FColumnWidgetFactoryFunc> OverrideFactories = { { GET_MEMBER_NAME_CHECKED(FConcertLogMetadata, AckState), &SConcertTransportLogRow::CreateAckColumn } };
56 Объявляет — const FColumnWidgetFactoryFunc FallbackFactoryFunc = &SConcertTransportLogRow::CreateDefaultColumn;
58 Объявляет — const FColumnWidgetFactoryFunc* FactoryFunc = OverrideFactories.Find(ColumnName);
59 Возвращает FactoryFunc ? Invoke(*FactoryFunc, this, ColumnName) : Invoke(FallbackFactoryFunc, this, ColumnName)
```

<a id="sym-140792"></a>

## UE::MultiUserServer::SConcertTransportLogRow::CreateDefaultColumn

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/SConcertTransportLogRow.cpp, строка 64 · function

```
TSharedRef<SWidget> UE::MultiUserServer::SConcertTransportLogRow::CreateDefaultColumn(const FName & PropertyName)
```

AST · строки 64–91

```
66 Возвращает SNew(STextBlock) .Text_Lambda([PropertyName, WeakEntry = TWeakPtr<FConcertLogEntry>(LogEntry), WeakTokenizer = TWeakPtr<FConcertLogTokenizer>(Tokenizer)]() { TSharedPtr<FConcertLogEntry> PinnedEntry = WeakEntry.Pin(); TSharedPtr<FConcertLogTokenizer> PinnedTokenizer = WeakTokenizer.Pin(); if (!ensure(PinnedEntry && PinnedTokenizer)) { return FText::GetEmpty(); } const FProperty* ConcertLogProperty = FConcertLog::StaticStruct()->FindPropertyByName(PropertyName); if (ConcertLogProperty) { return FText::FromString(PinnedTokenizer->Tokenize(PinnedEntry->Log, *ConcertLogProperty)); } const FProperty* ConcertLogEntryProperty = FConcertLogMetadata::StaticStruct()->FindPropertyByName(PropertyName); if (ConcertLogEntryProperty) { return FText::FromString(PinnedTokenizer->Tokenize(PinnedEntry->LogMetaData, *ConcertLogEntryProperty)); } return FText::GetEmpty(); }) .HighlightText(HighlightText)
```

<a id="sym-140793"></a>

## UE::MultiUserServer::SConcertTransportLogRow::CreateDefaultColumn::__anonb0f572a60102

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/SConcertTransportLogRow.cpp, строка 68 · function

```
UE::MultiUserServer::SConcertTransportLogRow::CreateDefaultColumn::__anonb0f572a60102()
```

Лямбда AST · строки 68–89

```
67 Захват лямбды — [PropertyName, WeakEntry = TWeakPtr<FConcertLogEntry>(LogEntry), WeakTokenizer = TWeakPtr<FConcertLogTokenizer>(Tokenizer)]
69 Объявляет — TSharedPtr<FConcertLogEntry> PinnedEntry = WeakEntry.Pin();
70 Объявляет — TSharedPtr<FConcertLogTokenizer> PinnedTokenizer = WeakTokenizer.Pin();
71 Если (!ensure(PinnedEntry && PinnedTokenizer))
73   Возвращает FText::GetEmpty()
76 Объявляет — const FProperty* ConcertLogProperty = FConcertLog::StaticStruct()->FindPropertyByName(PropertyName);
77 Если (ConcertLogProperty)
79   Возвращает FText::FromString(PinnedTokenizer->Tokenize(PinnedEntry->Log, *ConcertLogProperty))
82 Объявляет — const FProperty* ConcertLogEntryProperty = FConcertLogMetadata::StaticStruct()->FindPropertyByName(PropertyName);
83 Если (ConcertLogEntryProperty)
85   Возвращает FText::FromString(PinnedTokenizer->Tokenize(PinnedEntry->LogMetaData, *ConcertLogEntryProperty))
88 Возвращает FText::GetEmpty()
```

<a id="sym-140794"></a>

## UE::MultiUserServer::SConcertTransportLogRow::CreateAckColumn

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/SConcertTransportLogRow.cpp, строка 93 · function

```
TSharedRef<SWidget> UE::MultiUserServer::SConcertTransportLogRow::CreateAckColumn(const FName & PropertyName)
```

AST · строки 93–132

```
95 Возвращает SNew(SOverlay) +SOverlay::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ CreateAckInProgressWidget() ] +SOverlay::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ CreateAckFailureWidget() ] +SOverlay::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ CreateAckNotNeededWidget() ] +SOverlay::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ CreateAckSuccessWidget() ] +SOverlay::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ CreateAckWidget() ]
```

<a id="sym-140795"></a>

## UE::MultiUserServer::SConcertTransportLogRow::CreateAckInProgressWidget

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/SConcertTransportLogRow.cpp, строка 134 · function

```
TSharedRef<SWidget> UE::MultiUserServer::SConcertTransportLogRow::CreateAckInProgressWidget() const
```

AST · строки 134–149

```
136 Возвращает SNew(SScaleBox) .Stretch(EStretch::ScaleToFit) [ SNew(SThrobber) .Animate(SThrobber::VerticalAndOpacity) .Visibility_Lambda([this]() { return LogEntry->LogMetaData.AckState == EConcertLogAckState::InProgress ? EVisibility::Visible : EVisibility::Hidden; }) .ToolTipText(LOCTEXT("InProgress", "Awaiting ACK...")) ]
```

<a id="sym-140796"></a>

## UE::MultiUserServer::SConcertTransportLogRow::CreateAckInProgressWidget::__anonb0f572a60202

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/SConcertTransportLogRow.cpp, строка 142 · function

```
UE::MultiUserServer::SConcertTransportLogRow::CreateAckInProgressWidget::__anonb0f572a60202()
```

Лямбда AST · строки 142–146

```
141 Захват лямбды — [this]
143 Возвращает LogEntry->LogMetaData.AckState == EConcertLogAckState::InProgress ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-140797"></a>

## UE::MultiUserServer::SConcertTransportLogRow::CreateAckSuccessWidget

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/SConcertTransportLogRow.cpp, строка 151 · function

```
TSharedRef<SWidget> UE::MultiUserServer::SConcertTransportLogRow::CreateAckSuccessWidget() const
```

AST · строки 151–183

```
153 Возвращает SNew(SButton) .ContentPadding(0.f) .IsEnabled_Lambda([this]() { return LogEntry->LogMetaData.AckingMessageId.IsSet() && CanScrollToAckLogFunc.Execute(*LogEntry->LogMetaData.AckingMessageId); }) .OnPressed_Lambda([this]() { if (LogEntry->LogMetaData.AckingMessageId.IsSet()) { ScrollToAckLogFunc.Execute(*LogEntry->LogMetaData.AckingMessageId); } }) .Visibility_Lambda([this]() { return LogEntry->LogMetaData.AckState == EConcertLogAckState::AckReceived ? EVisibility::Visible : EVisibility::Hidden; }) .ToolTipText_Lambda([this]() { return LogEntry->LogMetaData.AckingMessageId.IsSet() && CanScrollToAckLogFunc.Execute(*LogEntry->LogMetaData.AckingMessageId) ? LOCTEXT("Acked.Scroll.Enabled", "ACK received. Press to jump to the log that ACKs this log") : LOCTEXT("Acked.Scroll.Disabled", "ACK received\nThis button is disabled because the corresponding ACK log is filtered out."); }) [ SNew(SImage) .DesiredSizeOverride(FVector2D(16.f, 16.f)) .Image(FConcertServerStyle::Get().GetBrush("Concert.Ack.Success")) ]
```

<a id="sym-140798"></a>

## UE::MultiUserServer::SConcertTransportLogRow::CreateAckSuccessWidget::__anonb0f572a60302

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/SConcertTransportLogRow.cpp, строка 156 · function

```
UE::MultiUserServer::SConcertTransportLogRow::CreateAckSuccessWidget::__anonb0f572a60302()
```

Лямбда AST · строки 156–158

```
155 Захват лямбды — [this]
157 Возвращает LogEntry->LogMetaData.AckingMessageId.IsSet() && CanScrollToAckLogFunc.Execute(*LogEntry->LogMetaData.AckingMessageId)
```

<a id="sym-140799"></a>

## UE::MultiUserServer::SConcertTransportLogRow::CreateAckSuccessWidget::__anonb0f572a60402

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/SConcertTransportLogRow.cpp, строка 160 · function

```
UE::MultiUserServer::SConcertTransportLogRow::CreateAckSuccessWidget::__anonb0f572a60402()
```

Лямбда AST · строки 160–165

```
159 Захват лямбды — [this]
161 Если (LogEntry->LogMetaData.AckingMessageId.IsSet())
163   Вызывает ScrollToAckLogFunc.Execute(*LogEntry->LogMetaData.AckingMessageId)
```

<a id="sym-140800"></a>

## UE::MultiUserServer::SConcertTransportLogRow::CreateAckSuccessWidget::__anonb0f572a60502

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/SConcertTransportLogRow.cpp, строка 167 · function

```
UE::MultiUserServer::SConcertTransportLogRow::CreateAckSuccessWidget::__anonb0f572a60502()
```

Лямбда AST · строки 167–171

```
166 Захват лямбды — [this]
168 Возвращает LogEntry->LogMetaData.AckState == EConcertLogAckState::AckReceived ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-140801"></a>

## UE::MultiUserServer::SConcertTransportLogRow::CreateAckSuccessWidget::__anonb0f572a60602

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/SConcertTransportLogRow.cpp, строка 173 · function

```
UE::MultiUserServer::SConcertTransportLogRow::CreateAckSuccessWidget::__anonb0f572a60602()
```

Лямбда AST · строки 173–177

```
172 Захват лямбды — [this]
174 Возвращает LogEntry->LogMetaData.AckingMessageId.IsSet() && CanScrollToAckLogFunc.Execute(*LogEntry->LogMetaData.AckingMessageId) ? LOCTEXT("Acked.Scroll.Enabled", "ACK received. Press to jump to the log that ACKs this log") : LOCTEXT("Acked.Scroll.Disabled", "ACK received\nThis button is disabled because the corresponding ACK log is filtered out.")
```

<a id="sym-140802"></a>

## UE::MultiUserServer::SConcertTransportLogRow::CreateAckFailureWidget

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/SConcertTransportLogRow.cpp, строка 185 · function

```
TSharedRef<SWidget> UE::MultiUserServer::SConcertTransportLogRow::CreateAckFailureWidget() const
```

AST · строки 185–197

```
187 Возвращает SNew(SImage) .DesiredSizeOverride(FVector2D(16.f, 16.f)) .Image(FConcertServerStyle::Get().GetBrush("Concert.Ack.Failure")) .Visibility_Lambda([this]() { return LogEntry->LogMetaData.AckState == EConcertLogAckState::AckFailure ? EVisibility::Visible : EVisibility::Hidden; }) .ToolTipText(LOCTEXT("AckFailure", "No ACK received: retries exhausted."))
```

<a id="sym-140803"></a>

## UE::MultiUserServer::SConcertTransportLogRow::CreateAckFailureWidget::__anonb0f572a60702

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/SConcertTransportLogRow.cpp, строка 191 · function

```
UE::MultiUserServer::SConcertTransportLogRow::CreateAckFailureWidget::__anonb0f572a60702()
```

Лямбда AST · строки 191–195

```
190 Захват лямбды — [this]
192 Возвращает LogEntry->LogMetaData.AckState == EConcertLogAckState::AckFailure ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-140804"></a>

## UE::MultiUserServer::SConcertTransportLogRow::CreateAckNotNeededWidget

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/SConcertTransportLogRow.cpp, строка 199 · function

```
TSharedRef<SWidget> UE::MultiUserServer::SConcertTransportLogRow::CreateAckNotNeededWidget() const
```

AST · строки 199–210

```
201 Возвращает SNew(STextBlock) .Text(LOCTEXT("NotApplicable", "n/a")) .Visibility_Lambda([this]() { return LogEntry->LogMetaData.AckState == EConcertLogAckState::NotNeeded ? EVisibility::Visible : EVisibility::Hidden; }) .ToolTipText(LOCTEXT("Received", "No ACK needed."))
```

<a id="sym-140805"></a>

## UE::MultiUserServer::SConcertTransportLogRow::CreateAckNotNeededWidget::__anonb0f572a60802

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/SConcertTransportLogRow.cpp, строка 204 · function

```
UE::MultiUserServer::SConcertTransportLogRow::CreateAckNotNeededWidget::__anonb0f572a60802()
```

Лямбда AST · строки 204–208

```
203 Захват лямбды — [this]
205 Возвращает LogEntry->LogMetaData.AckState == EConcertLogAckState::NotNeeded ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-140806"></a>

## UE::MultiUserServer::SConcertTransportLogRow::CreateAckWidget

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/SConcertTransportLogRow.cpp, строка 212 · function

```
TSharedRef<SWidget> UE::MultiUserServer::SConcertTransportLogRow::CreateAckWidget() const
```

AST · строки 212–266

```
214 Возвращает SNew(SComboButton) .HasDownArrow(false) .ToolTipText_Lambda([this]() { const bool bIsEnabled = LogEntry->LogMetaData.AckedMessageId && Algo::AnyOf(*LogEntry->LogMetaData.AckedMessageId, [this](const FGuid& MessageId) { return CanScrollToAckedLogFunc.Execute(MessageId); }); return bIsEnabled ? LOCTEXT("Ack.Scroll.Disabled", "This is an ACK. Press to jump to the log this log ACKs.") : LOCTEXT("Ack.Scroll.Enabled", "This is an ACK.\nThis button is disabled because all logs this log ACKs are filtered out."); }) .IsEnabled_Lambda([this]() { return LogEntry->LogMetaData.AckedMessageId && Algo::AnyOf(*LogEntry->LogMetaData.AckedMessageId, [this](const FGuid& MessageId) { return CanScrollToAckedLogFunc.Execute(MessageId); }); }) .OnGetMenuContent_Lambda([this]() { FMenuBuilder MenuBuilder(true, nullptr); for (const FGuid& MessageId : *LogEntry->LogMetaData.AckedMessageId) { MenuBuilder.AddMenuEntry( FText::FromString(MessageId.ToString(EGuidFormats::DigitsWithHyphens)), CanScrollToAckedLogFunc.Execute(MessageId) ? FText() : LOCTEXT("Ack.Scroll.ComoboEntry.Disabled", "This log is filtered out."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this, MessageId]() { ScrollToAckedLogFunc.Execute(MessageId); }), FCanExecuteAction::CreateLambda([this, MessageId] { return CanScrollToAckedLogFunc.Execute(MessageId); })), NAME_None, EUserInterfaceActionType::Button ); } return MenuBuilder.MakeWidget(); }) .Visibility_Lambda([this]() { return LogEntry->LogMetaData.AckState == EConcertLogAckState::Ack ? EVisibility::Visible : EVisibility::Hidden; }) .ButtonContent() [ SNew(SImage) .DesiredSizeOverride(FVector2D(16.f, 16.f)) .Image(FConcertServerStyle::Get().GetBrush("Concert.Ack.Ack")) ]
```

<a id="sym-140807"></a>

## UE::MultiUserServer::SConcertTransportLogRow::CreateAckWidget::__anonb0f572a60902

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/SConcertTransportLogRow.cpp, строка 217 · function

```
UE::MultiUserServer::SConcertTransportLogRow::CreateAckWidget::__anonb0f572a60902()
```

Лямбда AST · строки 217–225

```
216 Захват лямбды — [this]
218 Объявляет — const bool bIsEnabled = LogEntry->LogMetaData.AckedMessageId && Algo::AnyOf(*LogEntry->LogMetaData.AckedMessageId, [this](const FGuid& MessageId) { return CanScrollToAckedLogFunc.Execute(MessageId); });
222 Возвращает bIsEnabled ? LOCTEXT("Ack.Scroll.Disabled", "This is an ACK. Press to jump to the log this log ACKs.") : LOCTEXT("Ack.Scroll.Enabled", "This is an ACK.\nThis button is disabled because all logs this log ACKs are filtered out.")
```

<a id="sym-140808"></a>

## UE::MultiUserServer::SConcertTransportLogRow::CreateAckWidget::__anonb0f572a60902::__anonb0f572a60a02

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/SConcertTransportLogRow.cpp, строка 219 · function

```
UE::MultiUserServer::SConcertTransportLogRow::CreateAckWidget::__anonb0f572a60902::__anonb0f572a60a02(const FGuid& MessageId)
```

Лямбда AST · строки 219–221

```
218 Захват лямбды — [this]
220 Возвращает CanScrollToAckedLogFunc.Execute(MessageId)
```

<a id="sym-140809"></a>

## UE::MultiUserServer::SConcertTransportLogRow::CreateAckWidget::__anonb0f572a60b02

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/SConcertTransportLogRow.cpp, строка 227 · function

```
UE::MultiUserServer::SConcertTransportLogRow::CreateAckWidget::__anonb0f572a60b02()
```

Лямбда AST · строки 227–232

```
226 Захват лямбды — [this]
228 Возвращает LogEntry->LogMetaData.AckedMessageId && Algo::AnyOf(*LogEntry->LogMetaData.AckedMessageId, [this](const FGuid& MessageId) { return CanScrollToAckedLogFunc.Execute(MessageId); })
```

<a id="sym-140810"></a>

## UE::MultiUserServer::SConcertTransportLogRow::CreateAckWidget::__anonb0f572a60b02::__anonb0f572a60c02

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/SConcertTransportLogRow.cpp, строка 229 · function

```
UE::MultiUserServer::SConcertTransportLogRow::CreateAckWidget::__anonb0f572a60b02::__anonb0f572a60c02(const FGuid& MessageId)
```

Лямбда AST · строки 229–231

```
228 Захват лямбды — [this]
230 Возвращает CanScrollToAckedLogFunc.Execute(MessageId)
```

<a id="sym-140811"></a>

## UE::MultiUserServer::SConcertTransportLogRow::CreateAckWidget::__anonb0f572a60d02

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/SConcertTransportLogRow.cpp, строка 234 · function

```
UE::MultiUserServer::SConcertTransportLogRow::CreateAckWidget::__anonb0f572a60d02()
```

Лямбда AST · строки 234–253

```
233 Захват лямбды — [this]
235 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
236 Перебор — for (const FGuid& MessageId : *LogEntry->LogMetaData.AckedMessageId)
238   Вызывает MenuBuilder.AddMenuEntry( FText::FromString(MessageId.ToString(EGuidFormats::DigitsWithHyphens)), CanScrollToAckedLogFunc.Execute(MessageId) ? FText() : LOCTEXT("Ack.Scroll.ComoboEntry.Disabled", "This log is filtered out."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this, MessageId]() { ScrollToAckedLogFunc.Execute(MessageId); }), FCanExecuteAction::CreateLambda([this, MessageId] { return CanScrollToAckedLogFunc.Execute(MessageId); })), NAME_None, EUserInterfaceActionType::Button )
252 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-140812"></a>

## UE::MultiUserServer::SConcertTransportLogRow::CreateAckWidget::__anonb0f572a60d02::__anonb0f572a60e02

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/SConcertTransportLogRow.cpp, строка 244 · function

```
UE::MultiUserServer::SConcertTransportLogRow::CreateAckWidget::__anonb0f572a60d02::__anonb0f572a60e02()
```

Лямбда AST · строки 244–246

```
243 Захват лямбды — [this, MessageId]
245 Вызывает ScrollToAckedLogFunc.Execute(MessageId)
```

<a id="sym-140813"></a>

## UE::MultiUserServer::SConcertTransportLogRow::CreateAckWidget::__anonb0f572a60d02::__anonb0f572a60f02

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/SConcertTransportLogRow.cpp, строка 247 · function

```
UE::MultiUserServer::SConcertTransportLogRow::CreateAckWidget::__anonb0f572a60d02::__anonb0f572a60f02
```

Лямбда AST · строки 247–247

```
247 Захват лямбды — [this, MessageId]
247 Возвращает CanScrollToAckedLogFunc.Execute(MessageId)
```

<a id="sym-140814"></a>

## UE::MultiUserServer::SConcertTransportLogRow::CreateAckWidget::__anonb0f572a61002

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/SConcertTransportLogRow.cpp, строка 255 · function

```
UE::MultiUserServer::SConcertTransportLogRow::CreateAckWidget::__anonb0f572a61002()
```

Лямбда AST · строки 255–259

```
254 Захват лямбды — [this]
256 Возвращает LogEntry->LogMetaData.AckState == EConcertLogAckState::Ack ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-140815"></a>

## UE::MultiUserServer::SConcertTransportLogRow::DECLARE_DELEGATE_OneParam

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/SConcertTransportLogRow.h, строка 21 · prototype

```
UE::MultiUserServer::SConcertTransportLogRow::DECLARE_DELEGATE_OneParam(FScrollToLog,const FGuid &)
```

Явное объявление · строки 21–21

```
Объявляет одноадресный делегат. Аргументы объявления — (FScrollToLog,const FGuid &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-140816"></a>

## UE::MultiUserServer::SConcertTransportLogRow::DECLARE_DELEGATE_RetVal_OneParam

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/SConcertTransportLogRow.h, строка 22 · prototype

```
UE::MultiUserServer::SConcertTransportLogRow::DECLARE_DELEGATE_RetVal_OneParam(bool,FCanScrollToLog,const FGuid &)
```

Явное объявление · строки 22–22

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FCanScrollToLog,const FGuid &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-140817"></a>

## UE::MultiUserServer::SConcertTransportLogRow::SLATE_BEGIN_ARGS

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/SConcertTransportLogRow.h, строка 24 · function

```
UE::MultiUserServer::SConcertTransportLogRow::SLATE_BEGIN_ARGS(SConcertTransportLogRow)
```

AST · строки 24–25

```
25 Пустое тело функции.
```

<a id="sym-140818"></a>

## UE::MultiUserServer::SConcertTransportLogRow::SLATE_ATTRIBUTE

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/SConcertTransportLogRow.h, строка 26 · prototype

```
UE::MultiUserServer::SConcertTransportLogRow::SLATE_ATTRIBUTE(FText,HighlightText)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-140819"></a>

## UE::MultiUserServer::SConcertTransportLogRow::GenerateWidgetForColumn

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/SConcertTransportLogRow.h, строка 37 · prototype

```
TSharedRef<SWidget> UE::MultiUserServer::SConcertTransportLogRow::GenerateWidgetForColumn(const FName & ColumnName)
```

[Разбор связанной реализации](symbols-0141.md#sym-140791)

Комментарий исходника

```
~ Begin SMultiColumnTableRow Interface
```

<a id="sym-140820"></a>

## UE::MultiUserServer::SConcertTransportLogRow::CreateDefaultColumn

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/SConcertTransportLogRow.h, строка 54 · prototype

```
TSharedRef<SWidget> UE::MultiUserServer::SConcertTransportLogRow::CreateDefaultColumn(const FName & PropertyName)
```

[Разбор связанной реализации](symbols-0141.md#sym-140792)

<a id="sym-140821"></a>

## UE::MultiUserServer::SConcertTransportLogRow::CreateAckColumn

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/SConcertTransportLogRow.h, строка 56 · prototype

```
TSharedRef<SWidget> UE::MultiUserServer::SConcertTransportLogRow::CreateAckColumn(const FName & PropertyName)
```

[Разбор связанной реализации](symbols-0141.md#sym-140794)

<a id="sym-140822"></a>

## UE::MultiUserServer::SConcertTransportLogRow::CreateAckInProgressWidget

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/SConcertTransportLogRow.h, строка 57 · prototype

```
TSharedRef<SWidget> UE::MultiUserServer::SConcertTransportLogRow::CreateAckInProgressWidget() const
```

[Разбор связанной реализации](symbols-0141.md#sym-140795)

<a id="sym-140823"></a>

## UE::MultiUserServer::SConcertTransportLogRow::CreateAckSuccessWidget

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/SConcertTransportLogRow.h, строка 58 · prototype

```
TSharedRef<SWidget> UE::MultiUserServer::SConcertTransportLogRow::CreateAckSuccessWidget() const
```

[Разбор связанной реализации](symbols-0141.md#sym-140797)

<a id="sym-140824"></a>

## UE::MultiUserServer::SConcertTransportLogRow::CreateAckFailureWidget

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/SConcertTransportLogRow.h, строка 59 · prototype

```
TSharedRef<SWidget> UE::MultiUserServer::SConcertTransportLogRow::CreateAckFailureWidget() const
```

[Разбор связанной реализации](symbols-0141.md#sym-140802)

<a id="sym-140825"></a>

## UE::MultiUserServer::SConcertTransportLogRow::CreateAckNotNeededWidget

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/SConcertTransportLogRow.h, строка 60 · prototype

```
TSharedRef<SWidget> UE::MultiUserServer::SConcertTransportLogRow::CreateAckNotNeededWidget() const
```

[Разбор связанной реализации](symbols-0141.md#sym-140804)

<a id="sym-140826"></a>

## UE::MultiUserServer::SConcertTransportLogRow::CreateAckWidget

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/SConcertTransportLogRow.h, строка 61 · prototype

```
TSharedRef<SWidget> UE::MultiUserServer::SConcertTransportLogRow::CreateAckWidget() const
```

[Разбор связанной реализации](symbols-0141.md#sym-140806)

<a id="sym-140827"></a>

## FGlobalLogSource::FGlobalLogSource

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Source/GlobalLogSource.cpp, строка 12 · function

```
FGlobalLogSource::FGlobalLogSource(size_t LogCapacity)
```

AST · строки 12–31

```
13 Инициализирует — : LogPtrs(TCircularBuffer<TSharedPtr<FConcertLogEntry>>(LogCapacity)) , LogEntries(TCircularBuffer<FConcertLogEntry>(LogCapacity))
16 Вызывает checkf(LogCapacity > 2, TEXT("Minimum log capacity must be 2 for AddLog's invariant for the lowest new ID to hold"))
18 Цикл — for (size_t i = 0; i < LogPtrs.Capacity(); ++i)
20   Записывает в LogPtrs[i] значение TSharedPtr<FConcertLogEntry>( // Our buffer holds the memory &LogEntries[i], // No additional work is needed to "free" the memory [](auto){} )
27   Записывает в LogEntries[i].LogId значение UE::MultiUserServer::Private::InvalidID
30 Вызывает ConcertTransportEvents::OnConcertServerLogEvent().AddRaw(this, &FGlobalLogSource::OnLogProduced)
```

<a id="sym-140828"></a>

## FGlobalLogSource::FGlobalLogSource::__anon2eeacc820102

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Source/GlobalLogSource.cpp, строка 24 · function

```
FGlobalLogSource::FGlobalLogSource::__anon2eeacc820102(auto)
```

Лямбда AST · строки 24–24

```
24 Захват лямбды — []
24 Пустое тело функции.
```

<a id="sym-140829"></a>

## FGlobalLogSource::~FGlobalLogSource

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Source/GlobalLogSource.cpp, строка 33 · function

```
FGlobalLogSource::~FGlobalLogSource()
```

AST · строки 33–36

```
35 Вызывает ConcertTransportEvents::OnConcertServerLogEvent().RemoveAll(this)
```

<a id="sym-140830"></a>

## FGlobalLogSource::OnLogProduced

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Source/GlobalLogSource.cpp, строка 38 · function

```
void FGlobalLogSource::OnLogProduced(const IConcertServer &,const FConcertLog & Log)
```

AST · строки 38–42

```
40 Вызывает check(IsInGameThread())
41 Вызывает AddLog(Log)
```

<a id="sym-140831"></a>

## FGlobalLogSource::AddLog

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Source/GlobalLogSource.cpp, строка 44 · function

```
void FGlobalLogSource::AddLog(const FConcertLog & NewLog)
```

AST · строки 44–69

```
46 Объявляет — const TSharedRef<FConcertLogEntry> NewEntry = LogPtrs[NextIndexToAddTo].ToSharedRef();
48 Объявляет — const bool bNeedToOverrideOldEntry = NewEntry->LogId != UE::MultiUserServer::Private::InvalidID;
49 Если (bNeedToOverrideOldEntry)
53   Записывает в OldestLogEntryIndex значение NextIndexToAddTo
54   Вызывает OnLowestLogEntryChanged().Broadcast(NewEntry->LogId + 1)
58 Записывает в NewEntry->LogId значение NextLogID
59 Записывает в NewEntry->Log значение NewLog
61 Записывает в NextIndexToAddTo значение LogPtrs.GetNextIndex(NextIndexToAddTo)
62 Операция — ++NextLogID
63 Записывает в NumberOfLogs значение FMath::Min<size_t>(NumberOfLogs + 1, LogPtrs.Capacity())
66 Вызывает checkf(NextLogID != UE::MultiUserServer::Private::InvalidID, TEXT("Reached max possible log ID"))
68 Вызывает OnLogEntryAdded().Broadcast(NewEntry)
```

<a id="sym-140832"></a>

## FGlobalLogSource::FGlobalLogSource

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Source/GlobalLogSource.h, строка 22 · prototype

```
FGlobalLogSource::FGlobalLogSource(size_t LogCapacity)
```

[Разбор связанной реализации](symbols-0141.md#sym-140827)

<a id="sym-140833"></a>

## FGlobalLogSource::IsBufferFull

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Source/GlobalLogSource.h, строка 26 · function

```
bool FGlobalLogSource::IsBufferFull() const
```

AST · строки 26–26

```
26 Возвращает NumberOfLogs == LogPtrs.Capacity()
```

<a id="sym-140834"></a>

## FGlobalLogSource::GetNumLogs

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Source/GlobalLogSource.h, строка 27 · function

```
size_t FGlobalLogSource::GetNumLogs() const
```

AST · строки 27–27

```
27 Возвращает NumberOfLogs
```

<a id="sym-140835"></a>

## FGlobalLogSource::GetElement_Unchecked

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Source/GlobalLogSource.h, строка 28 · function

```
const TSharedPtr<FConcertLogEntry> & FGlobalLogSource::GetElement_Unchecked(size_t Index) const
```

Границы Ctags · строки 28–28

```
28 Возвращает LogPtrs[OldestLogEntryIndex + Index]
```

<a id="sym-140836"></a>

## FGlobalLogSource::OnLowestLogEntryChanged

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Source/GlobalLogSource.h, строка 29 · function

```
FLogEntryIdEvent & FGlobalLogSource::OnLowestLogEntryChanged()
```

Границы Ctags · строки 29–29

```
29 Возвращает OnLowestEntryChangedEvent
```

<a id="sym-140837"></a>

## FGlobalLogSource::OnLogEntryAdded

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Source/GlobalLogSource.h, строка 30 · function

```
FLogEntryEvent & FGlobalLogSource::OnLogEntryAdded()
```

Границы Ctags · строки 30–30

```
30 Возвращает OnLogEntryAddedEvent
```

<a id="sym-140838"></a>

## FGlobalLogSource::OnLogProduced

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Source/GlobalLogSource.h, строка 53 · prototype

```
void FGlobalLogSource::OnLogProduced(const IConcertServer &,const FConcertLog & Log)
```

[Разбор связанной реализации](symbols-0141.md#sym-140830)

<a id="sym-140839"></a>

## FGlobalLogSource::AddLog

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Source/GlobalLogSource.h, строка 54 · prototype

```
void FGlobalLogSource::AddLog(const FConcertLog & NewLog)
```

[Разбор связанной реализации](symbols-0141.md#sym-140831)

<a id="sym-140840"></a>

## IConcertLogSource::~IConcertLogSource

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Source/IConcertLogSource.h, строка 20 · prototype

```
IConcertLogSource::~IConcertLogSource()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-140841"></a>

## IConcertLogSource::IsBufferFull

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Source/IConcertLogSource.h, строка 23 · prototype

```
bool IConcertLogSource::IsBufferFull() const
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-140842"></a>

## IConcertLogSource::GetNumLogs

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Source/IConcertLogSource.h, строка 26 · prototype

```
size_t IConcertLogSource::GetNumLogs() const
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-140843"></a>

## IConcertLogSource::GetElement_Unchecked

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Source/IConcertLogSource.h, строка 31 · prototype

```
const TSharedPtr<FConcertLogEntry> & IConcertLogSource::GetElement_Unchecked(size_t Index) const
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-140844"></a>

## IConcertLogSource::ForEachLog

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Source/IConcertLogSource.h, строка 33 · function

```
void IConcertLogSource::ForEachLog(TFunctionRef<void (const TSharedPtr<FConcertLogEntry> & Log)> ConsumerFunc) const
```

AST · строки 33–39

```
35 Цикл — for (size_t i = 0; i < GetNumLogs(); ++i)
37   Вызывает ConsumerFunc(GetElement_Unchecked(i))
```

<a id="sym-140845"></a>

## IConcertLogSource::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Source/IConcertLogSource.h, строка 41 · prototype

```
IConcertLogSource::DECLARE_MULTICAST_DELEGATE_OneParam(FLogEntryIdEvent,FConcertLogID)
```

Явное объявление · строки 41–41

```
Объявляет многоадресный делегат. Аргументы объявления — (FLogEntryIdEvent,FConcertLogID). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-140846"></a>

## IConcertLogSource::OnLowestLogEntryChanged

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Source/IConcertLogSource.h, строка 48 · prototype

```
FLogEntryIdEvent & IConcertLogSource::OnLowestLogEntryChanged()
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-140847"></a>

## IConcertLogSource::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Source/IConcertLogSource.h, строка 50 · prototype

```
IConcertLogSource::DECLARE_MULTICAST_DELEGATE_OneParam(FLogEntryEvent,const TSharedRef<FConcertLogEntry> &)
```

Явное объявление · строки 50–50

```
Объявляет многоадресный делегат. Аргументы объявления — (FLogEntryEvent,const TSharedRef<FConcertLogEntry> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-140848"></a>

## IConcertLogSource::OnLogEntryAdded

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Source/IConcertLogSource.h, строка 52 · prototype

```
FLogEntryEvent & IConcertLogSource::OnLogEntryAdded()
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-140849"></a>

## UE::MultiUserServer::FConcertLogTokenizer::FConcertLogTokenizer

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Util/ConcertLogTokenizer.cpp, строка 13 · function

```
UE::MultiUserServer::FConcertLogTokenizer::FConcertLogTokenizer(TSharedRef<FEndpointToUserNameCache> EndpointInfoGetter)
```

AST · строки 13–24

```
14 Инициализирует — : EndpointInfoGetter(EndpointInfoGetter)
16 Записывает в TokenizerFunctions значение { { FConcertLog::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FConcertLog, MessageId)), [this](const FConcertLog& Log) { return TokenizeMessageId(Log); } }, { FConcertLog::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FConcertLog, Timestamp)), [this](const FConcertLog& Log) { return TokenizeTimestamp(Log); } }, { FConcertLog::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FConcertLog, MessageTypeName)), [this](const FConcertLog& Log) { return TokenizeMessageTypeName(Log); } }, { FConcertLog::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FConcertLog, CustomPayloadUncompressedByteSize)), [this](const FConcertLog& Log) { return TokenizeCustomPayloadUncompressedByteSize(Log); } }, { FConcertLog::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FConcertLog, OriginEndpointId)), [this](const FConcertLog& Log) { return TokenizeOriginEndpointId(Log); } }, { FConcertLog::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FConcertLog, DestinationEndpointId)), [this](const FConcertLog& Log) { return TokenizeDestinationEndpointId(Log); } } }
```

<a id="sym-140850"></a>

## UE::MultiUserServer::FConcertLogTokenizer::FConcertLogTokenizer::__anon704308360102

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Util/ConcertLogTokenizer.cpp, строка 17 · function

```
UE::MultiUserServer::FConcertLogTokenizer::FConcertLogTokenizer::__anon704308360102()
```

Лямбда AST · строки 17–17

```
17 Захват лямбды — [this]
17 Возвращает TokenizeMessageId(Log)
```

<a id="sym-140851"></a>

## UE::MultiUserServer::FConcertLogTokenizer::FConcertLogTokenizer::__anon704308360202

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Util/ConcertLogTokenizer.cpp, строка 18 · function

```
UE::MultiUserServer::FConcertLogTokenizer::FConcertLogTokenizer::__anon704308360202()
```

Лямбда AST · строки 18–18

```
18 Захват лямбды — [this]
18 Возвращает TokenizeTimestamp(Log)
```

<a id="sym-140852"></a>

## UE::MultiUserServer::FConcertLogTokenizer::FConcertLogTokenizer::__anon704308360302

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Util/ConcertLogTokenizer.cpp, строка 19 · function

```
UE::MultiUserServer::FConcertLogTokenizer::FConcertLogTokenizer::__anon704308360302()
```

Лямбда AST · строки 19–19

```
19 Захват лямбды — [this]
19 Возвращает TokenizeMessageTypeName(Log)
```

<a id="sym-140853"></a>

## UE::MultiUserServer::FConcertLogTokenizer::FConcertLogTokenizer::__anon704308360402

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Util/ConcertLogTokenizer.cpp, строка 20 · function

```
UE::MultiUserServer::FConcertLogTokenizer::FConcertLogTokenizer::__anon704308360402()
```

Лямбда AST · строки 20–20

```
20 Захват лямбды — [this]
20 Возвращает TokenizeCustomPayloadUncompressedByteSize(Log)
```

<a id="sym-140854"></a>

## UE::MultiUserServer::FConcertLogTokenizer::FConcertLogTokenizer::__anon704308360502

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Util/ConcertLogTokenizer.cpp, строка 21 · function

```
UE::MultiUserServer::FConcertLogTokenizer::FConcertLogTokenizer::__anon704308360502()
```

Лямбда AST · строки 21–21

```
21 Захват лямбды — [this]
21 Возвращает TokenizeOriginEndpointId(Log)
```

<a id="sym-140855"></a>

## UE::MultiUserServer::FConcertLogTokenizer::FConcertLogTokenizer::__anon704308360602

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Util/ConcertLogTokenizer.cpp, строка 22 · function

```
UE::MultiUserServer::FConcertLogTokenizer::FConcertLogTokenizer::__anon704308360602()
```

Лямбда AST · строки 22–22

```
22 Захват лямбды — [this]
22 Возвращает TokenizeDestinationEndpointId(Log)
```

<a id="sym-140856"></a>

## UE::MultiUserServer::FConcertLogTokenizer::Tokenize

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Util/ConcertLogTokenizer.cpp, строка 26 · function

```
FString UE::MultiUserServer::FConcertLogTokenizer::Tokenize(const FConcertLog & Data,const FProperty & ConcertLogProperty) const
```

AST · строки 26–33

```
28 Если (const FTokenizeFunc* CustomTokenizer = TokenizerFunctions.Find(&ConcertLogProperty))
30   Возвращает (*CustomTokenizer)(Data)
32 Возвращает TokenizeUsingPropertyExport(&Data, ConcertLogProperty)
```

<a id="sym-140857"></a>

## UE::MultiUserServer::FConcertLogTokenizer::Tokenize

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Util/ConcertLogTokenizer.cpp, строка 35 · function

```
FString UE::MultiUserServer::FConcertLogTokenizer::Tokenize(const FConcertLogMetadata & Data,const FProperty & ConcertLogMetadataProperty) const
```

Возвращает результат TokenizeUsingPropertyExport с аргументами &Data, ConcertLogMetadataProperty. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–38

```
37 Возвращает TokenizeUsingPropertyExport(&Data, ConcertLogMetadataProperty)
```

<a id="sym-140858"></a>

## UE::MultiUserServer::FConcertLogTokenizer::TokenizeMessageId

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Util/ConcertLogTokenizer.cpp, строка 40 · function

```
FString UE::MultiUserServer::FConcertLogTokenizer::TokenizeMessageId(const FConcertLog & Data) const
```

Возвращает результат Data.MessageId.ToString с аргументами EGuidFormats::DigitsWithHyphens. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–43

```
42 Возвращает Data.MessageId.ToString(EGuidFormats::DigitsWithHyphens)
```

<a id="sym-140859"></a>

## UE::MultiUserServer::FConcertLogTokenizer::TokenizeTimestamp

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Util/ConcertLogTokenizer.cpp, строка 45 · function

```
FString UE::MultiUserServer::FConcertLogTokenizer::TokenizeTimestamp(const FConcertLog & Data) const
```

AST · строки 45–48

```
47 Возвращает ConcertFrontendUtils::FormatTime(Data.Timestamp, UConcertTransportLogSettings::GetSettings()->TimestampTimeFormat).ToString()
```

<a id="sym-140860"></a>

## UE::MultiUserServer::FConcertLogTokenizer::TokenizeMessageTypeName

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Util/ConcertLogTokenizer.cpp, строка 50 · function

```
FString UE::MultiUserServer::FConcertLogTokenizer::TokenizeMessageTypeName(const FConcertLog & Data) const
```

Возвращает результат UE::MultiUserServer::MessageTypeUtils::SanitizeMessageTypeName с аргументами Data.MessageTypeName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–53

```
52 Возвращает UE::MultiUserServer::MessageTypeUtils::SanitizeMessageTypeName(Data.MessageTypeName)
```

<a id="sym-140861"></a>

## UE::MultiUserServer::FConcertLogTokenizer::TokenizeCustomPayloadUncompressedByteSize

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Util/ConcertLogTokenizer.cpp, строка 55 · function

```
FString UE::MultiUserServer::FConcertLogTokenizer::TokenizeCustomPayloadUncompressedByteSize(const FConcertLog & Data) const
```

AST · строки 55–60

```
58 Объявляет — const FNumericUnit<int32> DisplayUnit = FUnitConversion::QuantizeUnitsToBestFit(Data.CustomPayloadUncompressedByteSize, EUnit::Bytes);
59 Возвращает FString::Printf(TEXT("%d %s"), DisplayUnit.Value, FUnitConversion::GetUnitDisplayString(DisplayUnit.Units))
```

<a id="sym-140862"></a>

## UE::MultiUserServer::FConcertLogTokenizer::TokenizeOriginEndpointId

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Util/ConcertLogTokenizer.cpp, строка 62 · function

```
FString UE::MultiUserServer::FConcertLogTokenizer::TokenizeOriginEndpointId(const FConcertLog & Data) const
```

Возвращает результат EndpointInfoGetter->GetEndpointDisplayString с аргументами Data.OriginEndpointId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–65

```
64 Возвращает EndpointInfoGetter->GetEndpointDisplayString(Data.OriginEndpointId)
```

<a id="sym-140863"></a>

## UE::MultiUserServer::FConcertLogTokenizer::TokenizeDestinationEndpointId

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Util/ConcertLogTokenizer.cpp, строка 67 · function

```
FString UE::MultiUserServer::FConcertLogTokenizer::TokenizeDestinationEndpointId(const FConcertLog & Data) const
```

Возвращает результат EndpointInfoGetter->GetEndpointDisplayString с аргументами Data.DestinationEndpointId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–70

```
69 Возвращает EndpointInfoGetter->GetEndpointDisplayString(Data.DestinationEndpointId)
```

<a id="sym-140864"></a>

## UE::MultiUserServer::FConcertLogTokenizer::TokenizeUsingPropertyExport

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Util/ConcertLogTokenizer.cpp, строка 72 · function

```
FString UE::MultiUserServer::FConcertLogTokenizer::TokenizeUsingPropertyExport(const void * ContainerPtr,const FProperty & ConcertLogProperty) const
```

AST · строки 72–80

```
74 Объявляет — FString Exported;
75 Объявляет — const void* ValuePtr = ConcertLogProperty.ContainerPtrToValuePtr<void>(ContainerPtr);
76 Объявляет — const void* DeltaPtr = ValuePtr;
77 Объявляет — const bool bSuccess = ConcertLogProperty.ExportText_Direct(Exported, ValuePtr, DeltaPtr, nullptr, PPF_ExternalEditor);
78 Вызывает check(bSuccess)
79 Возвращает Exported
```

<a id="sym-140865"></a>

## UE::MultiUserServer::FConcertLogTokenizer::FConcertLogTokenizer

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Util/ConcertLogTokenizer.h, строка 18 · prototype

```
UE::MultiUserServer::FConcertLogTokenizer::FConcertLogTokenizer(TSharedRef<FEndpointToUserNameCache> EndpointInfoGetter)
```

[Разбор связанной реализации](symbols-0141.md#sym-140849)

<a id="sym-140866"></a>

## UE::MultiUserServer::FConcertLogTokenizer::Tokenize

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Util/ConcertLogTokenizer.h, строка 21 · prototype

```
FString UE::MultiUserServer::FConcertLogTokenizer::Tokenize(const FConcertLog & Data,const FProperty & ConcertLogProperty) const
```

[Разбор связанной реализации](symbols-0141.md#sym-140856)

Комментарий исходника

```
Tokenizes a property of FConcertLog into a string
```

<a id="sym-140867"></a>

## UE::MultiUserServer::FConcertLogTokenizer::Tokenize

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Util/ConcertLogTokenizer.h, строка 23 · prototype

```
FString UE::MultiUserServer::FConcertLogTokenizer::Tokenize(const FConcertLogMetadata & Data,const FProperty & ConcertLogMetadataProperty) const
```

[Разбор связанной реализации](symbols-0141.md#sym-140857)

Комментарий исходника

```
Tokenizes a property of FConcertLogMetadata into a string
```

<a id="sym-140868"></a>

## UE::MultiUserServer::FConcertLogTokenizer::TokenizeMessageId

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Util/ConcertLogTokenizer.h, строка 26 · prototype

```
FString UE::MultiUserServer::FConcertLogTokenizer::TokenizeMessageId(const FConcertLog & Data) const
```

[Разбор связанной реализации](symbols-0141.md#sym-140858)

Комментарий исходника

```
ContainerPtr Tokenizers
```

<a id="sym-140869"></a>

## UE::MultiUserServer::FConcertLogTokenizer::TokenizeTimestamp

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Util/ConcertLogTokenizer.h, строка 27 · prototype

```
FString UE::MultiUserServer::FConcertLogTokenizer::TokenizeTimestamp(const FConcertLog & Data) const
```

[Разбор связанной реализации](symbols-0141.md#sym-140859)

<a id="sym-140870"></a>

## UE::MultiUserServer::FConcertLogTokenizer::TokenizeMessageTypeName

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Util/ConcertLogTokenizer.h, строка 28 · prototype

```
FString UE::MultiUserServer::FConcertLogTokenizer::TokenizeMessageTypeName(const FConcertLog & Data) const
```

[Разбор связанной реализации](symbols-0141.md#sym-140860)

<a id="sym-140871"></a>

## UE::MultiUserServer::FConcertLogTokenizer::TokenizeCustomPayloadUncompressedByteSize

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Util/ConcertLogTokenizer.h, строка 29 · prototype

```
FString UE::MultiUserServer::FConcertLogTokenizer::TokenizeCustomPayloadUncompressedByteSize(const FConcertLog & Data) const
```

[Разбор связанной реализации](symbols-0141.md#sym-140861)

<a id="sym-140872"></a>

## UE::MultiUserServer::FConcertLogTokenizer::TokenizeOriginEndpointId

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Util/ConcertLogTokenizer.h, строка 30 · prototype

```
FString UE::MultiUserServer::FConcertLogTokenizer::TokenizeOriginEndpointId(const FConcertLog & Data) const
```

[Разбор связанной реализации](symbols-0141.md#sym-140862)

<a id="sym-140873"></a>

## UE::MultiUserServer::FConcertLogTokenizer::TokenizeDestinationEndpointId

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Util/ConcertLogTokenizer.h, строка 31 · prototype

```
FString UE::MultiUserServer::FConcertLogTokenizer::TokenizeDestinationEndpointId(const FConcertLog & Data) const
```

[Разбор связанной реализации](symbols-0141.md#sym-140863)

<a id="sym-140874"></a>

## UE::MultiUserServer::FConcertLogTokenizer::TokenizeUsingPropertyExport

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Util/ConcertLogTokenizer.h, строка 43 · prototype

```
FString UE::MultiUserServer::FConcertLogTokenizer::TokenizeUsingPropertyExport(const void * ContainerPtr,const FProperty & ConcertLogProperty) const
```

[Разбор связанной реализации](symbols-0141.md#sym-140864)

<a id="sym-140875"></a>

## FLogAckTracker::FLogAckTracker

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Util/LogAckTracker.cpp, строка 9 · function

```
FLogAckTracker::FLogAckTracker(TSharedRef<IConcertLogSource> InLogSource,TSharedRef<IConcertServer> InServer)
```

AST · строки 9–15

```
10 Инициализирует — : LogSource(MoveTemp(InLogSource)) , Server(MoveTemp(InServer))
13 Вызывает LogSource->OnLogEntryAdded().AddRaw(this, &FLogAckTracker::OnLogEntryProduced)
14 Вызывает Server->OnConcertMessageAcknowledgementReceived().AddRaw(this, &FLogAckTracker::OnAckProcessed)
```

<a id="sym-140876"></a>

## FLogAckTracker::~FLogAckTracker

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Util/LogAckTracker.cpp, строка 17 · function

```
FLogAckTracker::~FLogAckTracker()
```

AST · строки 17–21

```
19 Вызывает LogSource->OnLogEntryAdded().RemoveAll(this)
20 Вызывает Server->OnConcertMessageAcknowledgementReceived().RemoveAll(this)
```

<a id="sym-140877"></a>

## FLogAckTracker::OnLogEntryProduced

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Util/LogAckTracker.cpp, строка 23 · function

```
void FLogAckTracker::OnLogEntryProduced(const TSharedRef<FConcertLogEntry> & LogEntry)
```

AST · строки 23–62

```
25 Объявляет — const bool bIsAck = LogEntry->Log.MessageTypeName == FConcertAckData::StaticStruct()->GetFName();
26 Если (bIsAck)
28   Если (LogEntry->Log.MessageAction == EConcertLogMessageAction::Process)
30     Записывает в LogEntry->LogMetaData.AckState значение EConcertLogAckState::Ack
31     Объявляет — TSet<FGuid> AckedMessageIds;
32     Вызывает AckingMessageToAckedMessages.RemoveAndCopyValue(LogEntry->Log.MessageId, AckedMessageIds)
33     Записывает в LogEntry->LogMetaData.AckedMessageId значение AckedMessageIds
35   Завершает вызов без значения
38 Если (LogEntry->Log.MessageAction == EConcertLogMessageAction::TimeOut)
40   Если (const FPendingAckInfo* TimedOutPending = PendingAckLogs.Find(LogEntry->Log.MessageId); TimedOutPending )
42     Перебор — for (const TWeakPtr<FConcertLogEntry>& TimedOut : TimedOutPending->LogEntries)
44       Записывает в TimedOut.Pin()->LogMetaData.AckState значение EConcertLogAckState::AckFailure
47   Вызывает PendingAckLogs.Remove(LogEntry->Log.MessageId)
48   Завершает вызов без значения
51 Объявляет — const TSet<EConcertLogMessageAction> AckNeeded = { EConcertLogMessageAction::Send };
52 Объявляет — const bool bIsReliable = LogEntry->Log.ChannelId != FConcertMessageData::UnreliableChannelId;
53 Если (bIsReliable && AckNeeded.Contains(LogEntry->Log.MessageAction))
55   Записывает в LogEntry->LogMetaData.AckState значение EConcertLogAckState::InProgress
56   Вызывает PendingAckLogs.FindOrAdd(LogEntry->Log.MessageId).LogEntries.Add(LogEntry)
58 Иначе
60   Записывает в LogEntry->LogMetaData.AckState значение EConcertLogAckState::NotNeeded
```

<a id="sym-140878"></a>

## FLogAckTracker::OnAckProcessed

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Util/LogAckTracker.cpp, строка 64 · function

```
void FLogAckTracker::OnAckProcessed(const FConcertEndpointContext & LocalEndpointId,const FConcertEndpointContext & RemoteEndpointId,const TSharedRef<IConcertMessage> & AckedMessage,const FConcertMessageContext & MessageContext)
```

AST · строки 64–82

```
70 Если (const FPendingAckInfo* Pending = PendingAckLogs.Find(AckedMessage->GetMessageId()); Pending)
72   Вызывает AckingMessageToAckedMessages.FindOrAdd(MessageContext.Message->MessageId).Add(AckedMessage->GetMessageId())
73   Перебор — for (const TWeakPtr<FConcertLogEntry>& LogEntry : Pending->LogEntries)
75     Объявляет — TSharedPtr<FConcertLogEntry> Pinned = LogEntry.Pin();
76     Записывает в Pinned->LogMetaData.AckState значение EConcertLogAckState::AckReceived
77     Записывает в Pinned->LogMetaData.AckingMessageId значение MessageContext.Message->MessageId
80   Вызывает PendingAckLogs.Remove(AckedMessage->GetMessageId())
```

<a id="sym-140879"></a>

## FLogAckTracker::FLogAckTracker

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Util/LogAckTracker.h, строка 22 · prototype

```
FLogAckTracker::FLogAckTracker(TSharedRef<IConcertLogSource> LogSource,TSharedRef<IConcertServer> Server)
```

[Разбор связанной реализации](symbols-0141.md#sym-140875)

<a id="sym-140880"></a>

## FLogAckTracker::~FLogAckTracker

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Util/LogAckTracker.h, строка 23 · prototype

```
FLogAckTracker::~FLogAckTracker()
```

[Разбор связанной реализации](symbols-0141.md#sym-140876)

<a id="sym-140881"></a>

## FLogAckTracker::OnLogEntryProduced

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Util/LogAckTracker.h, строка 44 · prototype

```
void FLogAckTracker::OnLogEntryProduced(const TSharedRef<FConcertLogEntry> & LogEntry)
```

[Разбор связанной реализации](symbols-0141.md#sym-140877)

<a id="sym-140882"></a>

## FLogAckTracker::OnAckProcessed

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Util/LogAckTracker.h, строка 45 · prototype

```
void FLogAckTracker::OnAckProcessed(const FConcertEndpointContext & LocalEndpointId,const FConcertEndpointContext & RemoteEndpointId,const TSharedRef<IConcertMessage> & AckedMessage,const FConcertMessageContext & MessageContext)
```

[Разбор связанной реализации](symbols-0141.md#sym-140878)

<a id="sym-140883"></a>

## UE::MultiUserServer::MessageActionUtils::GetAllMessageActionNames

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Util/MessageActionUtils.cpp, строка 9 · function

```
TSet<FName> UE::MultiUserServer::MessageActionUtils::GetAllMessageActionNames()
```

AST · строки 9–22

```
11 Объявляет — static const TSet<FName> CachedResult = []() { const TSet<EConcertLogMessageAction> Actions = GetAllMessageActions(); TSet<FName> Result; Algo::Transform(Actions, Result, [](EConcertLogMessageAction Action) { return ConvertActionToName(Action); }); return Result; }();
21 Возвращает CachedResult
```

<a id="sym-140884"></a>

## UE::MultiUserServer::MessageActionUtils::GetAllMessageActionNames::__anon6b192f5f0102

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Util/MessageActionUtils.cpp, строка 12 · function

```
UE::MultiUserServer::MessageActionUtils::GetAllMessageActionNames::__anon6b192f5f0102()
```

Лямбда AST · строки 12–20

```
11 Захват лямбды — []
13 Объявляет — const TSet<EConcertLogMessageAction> Actions = GetAllMessageActions();
14 Объявляет — TSet<FName> Result;
15 Вызывает Algo::Transform(Actions, Result, [](EConcertLogMessageAction Action) { return ConvertActionToName(Action); })
19 Возвращает Result
```

<a id="sym-140885"></a>

## UE::MultiUserServer::MessageActionUtils::GetAllMessageActionNames::__anon6b192f5f0102::__anon6b192f5f0202

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Util/MessageActionUtils.cpp, строка 16 · function

```
UE::MultiUserServer::MessageActionUtils::GetAllMessageActionNames::__anon6b192f5f0102::__anon6b192f5f0202(EConcertLogMessageAction Action)
```

Лямбда AST · строки 16–18

```
15 Захват лямбды — []
17 Возвращает ConvertActionToName(Action)
```

<a id="sym-140886"></a>

## UE::MultiUserServer::MessageActionUtils::GetAllMessageActions

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Util/MessageActionUtils.cpp, строка 24 · function

```
TSet<EConcertLogMessageAction> UE::MultiUserServer::MessageActionUtils::GetAllMessageActions()
```

AST · строки 24–37

```
26 Объявляет — constexpr int32 NumActions = 12;
27 Операция — static_assert(static_cast<int32>(EConcertLogMessageAction::EndpointClosure) == NumActions - 1, "Update this function when you change EConcertLogMessageAction");
28 Операция — static_assert(static_cast<int32>(EConcertLogMessageAction::None) == 0, "Fix the below loop when you change EConcertLogMessageAction");
30 Объявляет — TSet<EConcertLogMessageAction> Result;
31 Цикл — for (int32 i = 0; i < NumActions; ++i)
33   Вызывает Result.Add(static_cast<EConcertLogMessageAction>(i))
36 Возвращает Result
```

<a id="sym-140887"></a>

## UE::MultiUserServer::MessageActionUtils::ConvertActionToName

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Util/MessageActionUtils.cpp, строка 39 · function

```
FName UE::MultiUserServer::MessageActionUtils::ConvertActionToName(EConcertLogMessageAction MessageAction)
```

Возвращает результат UEnum::GetValueAsName с аргументами MessageAction. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–42

```
41 Возвращает UEnum::GetValueAsName(MessageAction)
```

<a id="sym-140888"></a>

## UE::MultiUserServer::MessageActionUtils::GetActionDisplayString

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Util/MessageActionUtils.cpp, строка 44 · function

```
FString UE::MultiUserServer::MessageActionUtils::GetActionDisplayString(EConcertLogMessageAction MessageAction)
```

AST · строки 44–48

```
46 Объявляет — const FName Name = ConvertActionToName(MessageAction);
47 Возвращает GetActionDisplayString(Name)
```

<a id="sym-140889"></a>

## UE::MultiUserServer::MessageActionUtils::GetActionDisplayString

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Util/MessageActionUtils.cpp, строка 50 · function

```
FString UE::MultiUserServer::MessageActionUtils::GetActionDisplayString(FName MessageActionName)
```

AST · строки 50–55

```
52 Объявляет — FString AsString = MessageActionName.ToString();
53 Вызывает AsString.RemoveFromStart(TEXT("EConcertLogMessageAction::"))
54 Возвращает AsString
```

<a id="sym-140890"></a>

## UE::MultiUserServer::MessageActionUtils::GetAllMessageActionNames

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Util/MessageActionUtils.h, строка 12 · prototype

```
TSet<FName> UE::MultiUserServer::MessageActionUtils::GetAllMessageActionNames()
```

[Разбор связанной реализации](symbols-0141.md#sym-140883)

Комментарий исходника

```
Gets all message action names
```

<a id="sym-140891"></a>

## UE::MultiUserServer::MessageActionUtils::GetAllMessageActions

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Util/MessageActionUtils.h, строка 13 · prototype

```
TSet<EConcertLogMessageAction> UE::MultiUserServer::MessageActionUtils::GetAllMessageActions()
```

[Разбор связанной реализации](symbols-0141.md#sym-140886)

<a id="sym-140892"></a>

## UE::MultiUserServer::MessageActionUtils::ConvertActionToName

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Util/MessageActionUtils.h, строка 15 · prototype

```
FName UE::MultiUserServer::MessageActionUtils::ConvertActionToName(EConcertLogMessageAction MessageAction)
```

[Разбор связанной реализации](symbols-0141.md#sym-140887)

<a id="sym-140893"></a>

## UE::MultiUserServer::MessageActionUtils::GetActionDisplayString

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Util/MessageActionUtils.h, строка 16 · prototype

```
FString UE::MultiUserServer::MessageActionUtils::GetActionDisplayString(EConcertLogMessageAction MessageAction)
```

[Разбор связанной реализации](symbols-0141.md#sym-140888)

<a id="sym-140894"></a>

## UE::MultiUserServer::MessageActionUtils::GetActionDisplayString

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Util/MessageActionUtils.h, строка 17 · prototype

```
FString UE::MultiUserServer::MessageActionUtils::GetActionDisplayString(FName MessageActionName)
```

[Разбор связанной реализации](symbols-0141.md#sym-140889)

<a id="sym-140895"></a>

## UE::MultiUserServer::MessageTypeUtils::FilterAllMessageTypes

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Util/MessageTypeUtils.cpp, строка 10 · prototype

```
TSet<FName> UE::MultiUserServer::MessageTypeUtils::FilterAllMessageTypes(TFunctionRef<bool (UStruct *)> ConsumerFunc)
```

[Разбор связанной реализации](symbols-0141.md#sym-140907)

<a id="sym-140896"></a>

## UE::MultiUserServer::MessageTypeUtils::GetAllMessageTypeNames

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Util/MessageTypeUtils.cpp, строка 12 · function

```
TSet<FName> UE::MultiUserServer::MessageTypeUtils::GetAllMessageTypeNames()
```

AST · строки 12–27

```
14 Объявляет — static TSet<FName> CachedSubStructs = FilterAllMessageTypes([](UStruct* MessageType) { const TSet<UStruct*> Excluded = { FConcertMessageData::StaticStruct(), FConcertEventData::StaticStruct(), FConcertRequestData::StaticStruct(), FConcertResponseData::StaticStruct() }; return !Excluded.Contains(MessageType); });
26 Возвращает CachedSubStructs
```

<a id="sym-140897"></a>

## UE::MultiUserServer::MessageTypeUtils::GetAllMessageTypeNames::__anon9ec14d630102

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Util/MessageTypeUtils.cpp, строка 15 · function

```
UE::MultiUserServer::MessageTypeUtils::GetAllMessageTypeNames::__anon9ec14d630102(UStruct* MessageType)
```

Лямбда AST · строки 15–24

```
14 Захват лямбды — []
16 Объявляет — const TSet<UStruct*> Excluded = { FConcertMessageData::StaticStruct(), FConcertEventData::StaticStruct(), FConcertRequestData::StaticStruct(), FConcertResponseData::StaticStruct() };
23 Возвращает !Excluded.Contains(MessageType)
```

<a id="sym-140898"></a>

## UE::MultiUserServer::MessageTypeUtils::GetAllMessageTypeNames_EventsOnly

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Util/MessageTypeUtils.cpp, строка 29 · function

```
TSet<FName> UE::MultiUserServer::MessageTypeUtils::GetAllMessageTypeNames_EventsOnly()
```

AST · строки 29–37

```
31 Объявляет — static TSet<FName> CachedSubStructs = FilterAllMessageTypes([](UStruct* MessageType) { return MessageType->IsChildOf(FConcertEventData::StaticStruct()); });
36 Возвращает CachedSubStructs
```

<a id="sym-140899"></a>

## UE::MultiUserServer::MessageTypeUtils::GetAllMessageTypeNames_EventsOnly::__anon9ec14d630202

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Util/MessageTypeUtils.cpp, строка 32 · function

```
UE::MultiUserServer::MessageTypeUtils::GetAllMessageTypeNames_EventsOnly::__anon9ec14d630202(UStruct* MessageType)
```

Лямбда AST · строки 32–34

```
31 Захват лямбды — []
33 Возвращает MessageType->IsChildOf(FConcertEventData::StaticStruct())
```

<a id="sym-140900"></a>

## UE::MultiUserServer::MessageTypeUtils::GetAllMessageTypeNames_RequestsOnly

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Util/MessageTypeUtils.cpp, строка 39 · function

```
TSet<FName> UE::MultiUserServer::MessageTypeUtils::GetAllMessageTypeNames_RequestsOnly()
```

AST · строки 39–47

```
41 Объявляет — static TSet<FName> CachedSubStructs = FilterAllMessageTypes([](UStruct* MessageType) { return MessageType->IsChildOf(FConcertRequestData::StaticStruct()); });
46 Возвращает CachedSubStructs
```

<a id="sym-140901"></a>

## UE::MultiUserServer::MessageTypeUtils::GetAllMessageTypeNames_RequestsOnly::__anon9ec14d630302

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Util/MessageTypeUtils.cpp, строка 42 · function

```
UE::MultiUserServer::MessageTypeUtils::GetAllMessageTypeNames_RequestsOnly::__anon9ec14d630302(UStruct* MessageType)
```

Лямбда AST · строки 42–44

```
41 Захват лямбды — []
43 Возвращает MessageType->IsChildOf(FConcertRequestData::StaticStruct())
```

<a id="sym-140902"></a>

## UE::MultiUserServer::MessageTypeUtils::GetAllMessageTypeNames_ResponseOnlyOnly

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Util/MessageTypeUtils.cpp, строка 49 · function

```
TSet<FName> UE::MultiUserServer::MessageTypeUtils::GetAllMessageTypeNames_ResponseOnlyOnly()
```

AST · строки 49–57

```
51 Объявляет — static TSet<FName> CachedSubStructs = FilterAllMessageTypes([](UStruct* MessageType) { return MessageType->IsChildOf(FConcertResponseData::StaticStruct()); });
56 Возвращает CachedSubStructs
```

<a id="sym-140903"></a>

## UE::MultiUserServer::MessageTypeUtils::GetAllMessageTypeNames_ResponseOnlyOnly::__anon9ec14d630402

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Util/MessageTypeUtils.cpp, строка 52 · function

```
UE::MultiUserServer::MessageTypeUtils::GetAllMessageTypeNames_ResponseOnlyOnly::__anon9ec14d630402(UStruct* MessageType)
```

Лямбда AST · строки 52–54

```
51 Захват лямбды — []
53 Возвращает MessageType->IsChildOf(FConcertResponseData::StaticStruct())
```

<a id="sym-140904"></a>

## UE::MultiUserServer::MessageTypeUtils::GetAllMessageTypeNames_AcksOnlyOnly

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Util/MessageTypeUtils.cpp, строка 59 · function

```
TSet<FName> UE::MultiUserServer::MessageTypeUtils::GetAllMessageTypeNames_AcksOnlyOnly()
```

AST · строки 59–62

```
61 Возвращает { FConcertAckData::StaticStruct()->GetFName() }
```

<a id="sym-140905"></a>

## UE::MultiUserServer::MessageTypeUtils::SanitizeMessageTypeName

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Util/MessageTypeUtils.cpp, строка 64 · function

```
FString UE::MultiUserServer::MessageTypeUtils::SanitizeMessageTypeName(FName MessageTypeName)
```

AST · строки 64–90

```
66 Объявляет — static TMap<FName, FString> CachedSanitizedNames = []() { TMap<FName, FString> Result; const TSet<UStruct*> Excluded = { FConcertMessageData::StaticStruct(), FConcertEventData::StaticStruct(), FConcertRequestData::StaticStruct(), FConcertResponseData::StaticStruct() }; for (TObjectIterator<UStruct> ClassIt; ClassIt; ++ClassIt) { if (ClassIt->IsChildOf(FConcertMessageData::StaticStruct()) && !Excluded.Contains(*ClassIt)) { FString ClassName = ClassIt->GetName(); ClassName.RemoveFromStart("ConcertAdmin_"); ClassName.RemoveFromStart("ConcertSession_"); Result.Add(ClassIt->GetFName(), ClassName); } } return Result; }();
88 Объявляет — const FString* SanitizedName = CachedSanitizedNames.Find(MessageTypeName);
89 Возвращает SanitizedName ? *SanitizedName : "UNKNOWN"
```

<a id="sym-140906"></a>

## UE::MultiUserServer::MessageTypeUtils::SanitizeMessageTypeName::__anon9ec14d630502

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Util/MessageTypeUtils.cpp, строка 67 · function

```
UE::MultiUserServer::MessageTypeUtils::SanitizeMessageTypeName::__anon9ec14d630502()
```

Лямбда AST · строки 67–87

```
66 Захват лямбды — []
68 Объявляет — TMap<FName, FString> Result;
69 Объявляет — const TSet<UStruct*> Excluded = { FConcertMessageData::StaticStruct(), FConcertEventData::StaticStruct(), FConcertRequestData::StaticStruct(), FConcertResponseData::StaticStruct() };
75 Цикл — for (TObjectIterator<UStruct> ClassIt; ClassIt; ++ClassIt)
77   Если (ClassIt->IsChildOf(FConcertMessageData::StaticStruct()) && !Excluded.Contains(*ClassIt))
80     Объявляет — FString ClassName = ClassIt->GetName();
81     Вызывает ClassName.RemoveFromStart("ConcertAdmin_")
82     Вызывает ClassName.RemoveFromStart("ConcertSession_")
83     Вызывает Result.Add(ClassIt->GetFName(), ClassName)
86 Возвращает Result
```

<a id="sym-140907"></a>

## UE::MultiUserServer::MessageTypeUtils::FilterAllMessageTypes

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Util/MessageTypeUtils.cpp, строка 92 · function

```
TSet<FName> UE::MultiUserServer::MessageTypeUtils::FilterAllMessageTypes(TFunctionRef<bool (UStruct *)> ConsumerFunc)
```

AST · строки 92–104

```
94 Объявляет — TSet<FName> Result;
95 Цикл — for (TObjectIterator<UStruct> ClassIt; ClassIt; ++ClassIt)
97   Если (ClassIt->IsChildOf(FConcertMessageData::StaticStruct()) && ConsumerFunc(*ClassIt))
100     Вызывает Result.Add(ClassIt->GetFName())
103 Возвращает Result
```

<a id="sym-140908"></a>

## UE::MultiUserServer::MessageTypeUtils::GetAllMessageTypeNames

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Util/MessageTypeUtils.h, строка 10 · prototype

```
TSet<FName> UE::MultiUserServer::MessageTypeUtils::GetAllMessageTypeNames()
```

[Разбор связанной реализации](symbols-0141.md#sym-140896)

Комментарий исходника

```
Gets all message type names (sub-structs of FConcertMessageData - see FConcertLog::MessageTypeName)
```

<a id="sym-140909"></a>

## UE::MultiUserServer::MessageTypeUtils::GetAllMessageTypeNames_EventsOnly

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Util/MessageTypeUtils.h, строка 12 · prototype

```
TSet<FName> UE::MultiUserServer::MessageTypeUtils::GetAllMessageTypeNames_EventsOnly()
```

[Разбор связанной реализации](symbols-0141.md#sym-140898)

<a id="sym-140910"></a>

## UE::MultiUserServer::MessageTypeUtils::GetAllMessageTypeNames_RequestsOnly

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Util/MessageTypeUtils.h, строка 13 · prototype

```
TSet<FName> UE::MultiUserServer::MessageTypeUtils::GetAllMessageTypeNames_RequestsOnly()
```

[Разбор связанной реализации](symbols-0141.md#sym-140900)

<a id="sym-140911"></a>

## UE::MultiUserServer::MessageTypeUtils::GetAllMessageTypeNames_ResponseOnlyOnly

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Util/MessageTypeUtils.h, строка 14 · prototype

```
TSet<FName> UE::MultiUserServer::MessageTypeUtils::GetAllMessageTypeNames_ResponseOnlyOnly()
```

[Разбор связанной реализации](symbols-0141.md#sym-140902)

<a id="sym-140912"></a>

## UE::MultiUserServer::MessageTypeUtils::GetAllMessageTypeNames_AcksOnlyOnly

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Util/MessageTypeUtils.h, строка 15 · prototype

```
TSet<FName> UE::MultiUserServer::MessageTypeUtils::GetAllMessageTypeNames_AcksOnlyOnly()
```

[Разбор связанной реализации](symbols-0141.md#sym-140904)

<a id="sym-140913"></a>

## UE::MultiUserServer::MessageTypeUtils::SanitizeMessageTypeName

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Logging/Util/MessageTypeUtils.h, строка 18 · prototype

```
FString UE::MultiUserServer::MessageTypeUtils::SanitizeMessageTypeName(FName MessageTypeName)
```

[Разбор связанной реализации](symbols-0141.md#sym-140905)

Комментарий исходника

```
Gets a readable version of a message type name
```

<a id="sym-140914"></a>

## UE::MultiUserServer::MakeFilter

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/Filter/PackageTransmissionFilter_FrontendRoot.cpp, строка 10 · function

```
TSharedRef<FPackageTransmissionFilter_FrontendRoot> UE::MultiUserServer::MakeFilter(TSharedRef<FPackageTransmissionEntryTokenizer> Tokenizer)
```

AST · строки 10–14

```
12 Объявляет — TArray<TSharedRef<TConcertFrontendFilter<const FPackageTransmissionEntry&>>> FrontendFilters;
13 Возвращает MakeShared<FPackageTransmissionFilter_FrontendRoot>(MoveTemp(Tokenizer), FrontendFilters)
```

<a id="sym-140915"></a>

## UE::MultiUserServer::FPackageTransmissionFilter_FrontendRoot::FPackageTransmissionFilter_FrontendRoot

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/Filter/PackageTransmissionFilter_FrontendRoot.h, строка 23 · function

```
UE::MultiUserServer::FPackageTransmissionFilter_FrontendRoot::FPackageTransmissionFilter_FrontendRoot(TSharedRef<FPackageTransmissionEntryTokenizer> Tokenizer,TArray<TSharedRef<TConcertFrontendFilter<const FPackageTransmissionEntry &>>> FrontendFilters,const TArray<TSharedRef<IFilter<const FPackageTransmissionEntry &>>> & NonVisualFilters={},TSharedRef<FFilterCategory> DefaultCategory=MakeShared<FFilterCategory> (NSLOCTEXT ("UnrealMultiUserServer.TConcertFrontendRootFilter","DefaultCategoryLabel","Default"),FText::GetEmpty ()))
```

AST · строки 23–30

```
29 Инициализирует — : Super(MakeShared<FPackageTransmissionFrontendFilter_TextSearch>(DefaultCategory, MoveTemp(Tokenizer)), MoveTemp(FrontendFilters), NonVisualFilters, DefaultCategory)
30 Пустое тело функции.
```

<a id="sym-140916"></a>

## UE::MultiUserServer::MakeFilter

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/Filter/PackageTransmissionFilter_FrontendRoot.h, строка 34 · prototype

```
TSharedRef<FPackageTransmissionFilter_FrontendRoot> UE::MultiUserServer::MakeFilter(TSharedRef<FPackageTransmissionEntryTokenizer> Tokenizer)
```

[Разбор связанной реализации](symbols-0141.md#sym-140914)

Комментарий исходника

```
Creates a filter for the global filter log window
```

<a id="sym-140917"></a>

## UE::MultiUserServer::FPackageTransmissionFilter_TextSearch::FPackageTransmissionFilter_TextSearch

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/Filter/PackageTransmissionFrontendFilter_TextSearch.h, строка 15 · function

```
UE::MultiUserServer::FPackageTransmissionFilter_TextSearch::FPackageTransmissionFilter_TextSearch(TSharedRef<FPackageTransmissionEntryTokenizer> Tokenizer)
```

AST · строки 15–17

```
16 Инициализирует — : Tokenizer(MoveTemp(Tokenizer))
17 Пустое тело функции.
```

<a id="sym-140918"></a>

## UE::MultiUserServer::FPackageTransmissionFilter_TextSearch::GenerateSearchTerms

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/Filter/PackageTransmissionFrontendFilter_TextSearch.h, строка 21 · function

```
void UE::MultiUserServer::FPackageTransmissionFilter_TextSearch::GenerateSearchTerms(const FPackageTransmissionEntry & InItem,TArray<FString> & OutTerms) const
```

AST · строки 21–30

```
23 Вызывает OutTerms.Add(Tokenizer->TokenizeTime(InItem))
24 Вызывает OutTerms.Add(Tokenizer->TokenizeOrigin(InItem))
25 Вызывает OutTerms.Add(Tokenizer->TokenizeDestination(InItem))
26 Вызывает OutTerms.Add(Tokenizer->TokenizeSize(InItem))
27 Вызывает OutTerms.Add(Tokenizer->TokenizeRevision(InItem))
28 Вызывает OutTerms.Add(Tokenizer->TokenizePackagePath(InItem))
29 Вызывает OutTerms.Add(Tokenizer->TokenizePackageName(InItem))
```

<a id="sym-140919"></a>

## UE::MultiUserServer::FPackageTransmissionFrontendFilter_TextSearch::FPackageTransmissionFrontendFilter_TextSearch

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/Filter/PackageTransmissionFrontendFilter_TextSearch.h, строка 43 · function

```
UE::MultiUserServer::FPackageTransmissionFrontendFilter_TextSearch::FPackageTransmissionFrontendFilter_TextSearch(TSharedPtr<FFilterCategory> InCategory,TSharedRef<FPackageTransmissionEntryTokenizer> Tokenizer)
```

AST · строки 43–45

```
44 Инициализирует — : Super(MoveTemp(InCategory), MoveTemp(Tokenizer))
45 Пустое тело функции.
```

<a id="sym-140920"></a>

## UE::MultiUserServer::FFilteredPackageTransmissionModel::FFilteredPackageTransmissionModel

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/Model/FilteredPackageTransmissionModel.cpp, строка 8 · function

```
UE::MultiUserServer::FFilteredPackageTransmissionModel::FFilteredPackageTransmissionModel(TSharedRef<IPackageTransmissionEntrySource> InRealSource,TSharedRef<IFilter<const FPackageTransmissionEntry &>> InFilter)
```

AST · строки 8–16

```
9 Инициализирует — : RealSource(MoveTemp(InRealSource)) , Filter(MoveTemp(InFilter))
12 Вызывает RealSource->OnPackageEntriesAdded().AddRaw(this, &FFilteredPackageTransmissionModel::OnSourceEntriesAdded)
13 Вызывает RealSource->OnPackageEntriesModified().AddRaw(this, &FFilteredPackageTransmissionModel::OnSourceEntriesModified)
15 Вызывает Filter->OnChanged().AddRaw(this, &FFilteredPackageTransmissionModel::ReapplyFilter, false)
```

<a id="sym-140921"></a>

## UE::MultiUserServer::FFilteredPackageTransmissionModel::~FFilteredPackageTransmissionModel

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/Model/FilteredPackageTransmissionModel.cpp, строка 18 · function

```
UE::MultiUserServer::FFilteredPackageTransmissionModel::~FFilteredPackageTransmissionModel()
```

AST · строки 18–24

```
20 Вызывает RealSource->OnPackageEntriesAdded().RemoveAll(this)
21 Вызывает RealSource->OnPackageEntriesModified().RemoveAll(this)
23 Вызывает Filter->OnChanged().RemoveAll(this)
```

<a id="sym-140922"></a>

## UE::MultiUserServer::FFilteredPackageTransmissionModel::GetEntryById

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/Model/FilteredPackageTransmissionModel.cpp, строка 26 · function

```
TSharedPtr<FPackageTransmissionEntry> UE::MultiUserServer::FFilteredPackageTransmissionModel::GetEntryById(FPackageTransmissionId ID)
```

AST · строки 26–32

```
28 Объявляет — const TOptional<FPackageTransmissionId> Index = TranslatedSourceIndexToFilteredIndex(ID);
29 Возвращает Index ? FilteredEntries[*Index] : TSharedPtr<FPackageTransmissionEntry>{}
```

<a id="sym-140923"></a>

## UE::MultiUserServer::FFilteredPackageTransmissionModel::OnSourceEntriesAdded

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/Model/FilteredPackageTransmissionModel.cpp, строка 34 · function

```
void UE::MultiUserServer::FFilteredPackageTransmissionModel::OnSourceEntriesAdded(uint32 NumAdded)
```

AST · строки 34–37

```
36 Вызывает ApplyFilter(false, RealSource->GetEntries().Num() - NumAdded)
```

<a id="sym-140924"></a>

## UE::MultiUserServer::FFilteredPackageTransmissionModel::OnSourceEntriesModified

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/Model/FilteredPackageTransmissionModel.cpp, строка 39 · function

```
void UE::MultiUserServer::FFilteredPackageTransmissionModel::OnSourceEntriesModified(const TSet<FPackageTransmissionId> & ModifiedEntries)
```

AST · строки 39–58

```
42 Вызывает ReapplyFilter(true)
44 Объявляет — TSet<FPackageTransmissionId> FilteredModified;
45 Вызывает FilteredModified.Reserve(ModifiedEntries.Num())
46 Перебор — for (FPackageTransmissionId Id : ModifiedEntries)
48   Если (Filter->PassesFilter(*RealSource->GetEntryById(Id)))
50     Вызывает FilteredModified.Add(Id)
54 Если (FilteredModified.Num() > 0)
56   Вызывает OnPackageEntriesModified().Broadcast(FilteredModified)
```

<a id="sym-140925"></a>

## UE::MultiUserServer::FFilteredPackageTransmissionModel::TranslatedSourceIndexToFilteredIndex

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/Model/FilteredPackageTransmissionModel.cpp, строка 60 · function

```
TOptional<FPackageTransmissionId> UE::MultiUserServer::FFilteredPackageTransmissionModel::TranslatedSourceIndexToFilteredIndex(const FPackageTransmissionId OriginalId) const
```

AST · строки 60–66

```
62 Объявляет — const FPackageTransmissionId* ReboundIndex = RebindRealSourceToFilteredIndex.Find(OriginalId);
63 Возвращает ensure(ReboundIndex && FilteredEntries.IsValidIndex(*ReboundIndex)) ? *ReboundIndex : TOptional<FPackageTransmissionId>{}
```

<a id="sym-140926"></a>

## UE::MultiUserServer::FFilteredPackageTransmissionModel::ReapplyFilter

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/Model/FilteredPackageTransmissionModel.cpp, строка 68 · function

```
void UE::MultiUserServer::FFilteredPackageTransmissionModel::ReapplyFilter(bool bSilent)
```

AST · строки 68–73

```
70 Вызывает FilteredEntries.Empty(FilteredEntries.Num())
71 Вызывает RebindRealSourceToFilteredIndex.Empty(RebindRealSourceToFilteredIndex.Num())
72 Вызывает ApplyFilter(bSilent)
```

<a id="sym-140927"></a>

## UE::MultiUserServer::FFilteredPackageTransmissionModel::ApplyFilter

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/Model/FilteredPackageTransmissionModel.cpp, строка 75 · function

```
void UE::MultiUserServer::FFilteredPackageTransmissionModel::ApplyFilter(bool bSilent,int32 StartIndex)
```

AST · строки 75–94

```
77 Объявляет — uint32 NumAdded = 0;
79 Объявляет — const TArray<TSharedPtr<FPackageTransmissionEntry>>& Entries = RealSource->GetEntries();
80 Цикл — for (int32 i = StartIndex; i < Entries.Num(); ++i)
82   Если (Filter->PassesFilter(*Entries[i]))
84     Объявляет — FPackageTransmissionId Index = FilteredEntries.Add(Entries[i]);
85     Вызывает RebindRealSourceToFilteredIndex.Add(Entries[i]->TransmissionId, Index)
86     Операция — ++NumAdded
90 Если (!bSilent && NumAdded > 0)
92   Вызывает OnPackageEntriesAdded().Broadcast(NumAdded)
```

<a id="sym-140928"></a>

## UE::MultiUserServer::FFilteredPackageTransmissionModel::FFilteredPackageTransmissionModel

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/Model/FilteredPackageTransmissionModel.h, строка 17 · prototype

```
UE::MultiUserServer::FFilteredPackageTransmissionModel::FFilteredPackageTransmissionModel(TSharedRef<IPackageTransmissionEntrySource> RealSource,TSharedRef<IFilter<const FPackageTransmissionEntry &>> Filter)
```

[Разбор связанной реализации](symbols-0141.md#sym-140920)

<a id="sym-140929"></a>

## UE::MultiUserServer::FFilteredPackageTransmissionModel::GetEntries

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/Model/FilteredPackageTransmissionModel.h, строка 21 · function

```
const TArray<TSharedPtr<FPackageTransmissionEntry>> & UE::MultiUserServer::FFilteredPackageTransmissionModel::GetEntries()
```

Границы Ctags · строки 21–21

```
21 Возвращает FilteredEntries
```

<a id="sym-140930"></a>

## UE::MultiUserServer::FFilteredPackageTransmissionModel::GetEntryById

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/Model/FilteredPackageTransmissionModel.h, строка 22 · prototype

```
TSharedPtr<FPackageTransmissionEntry> UE::MultiUserServer::FFilteredPackageTransmissionModel::GetEntryById(FPackageTransmissionId ID)
```

[Разбор связанной реализации](symbols-0141.md#sym-140922)

<a id="sym-140931"></a>

## UE::MultiUserServer::FFilteredPackageTransmissionModel::OnPackageEntriesAdded

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/Model/FilteredPackageTransmissionModel.h, строка 23 · function

```
FOnPackageEntriesAdded & UE::MultiUserServer::FFilteredPackageTransmissionModel::OnPackageEntriesAdded()
```

Границы Ctags · строки 23–23

```
23 Возвращает OnPackageEntriesAddedDelegate
```

<a id="sym-140932"></a>

## UE::MultiUserServer::FFilteredPackageTransmissionModel::OnPackageEntriesModified

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/Model/FilteredPackageTransmissionModel.h, строка 24 · function

```
FOnPackageEntriesModified & UE::MultiUserServer::FFilteredPackageTransmissionModel::OnPackageEntriesModified()
```

Границы Ctags · строки 24–24

```
24 Возвращает OnPackageEntriesModifiedDelegate
```

<a id="sym-140933"></a>

## UE::MultiUserServer::FFilteredPackageTransmissionModel::OnSourceEntriesAdded

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/Model/FilteredPackageTransmissionModel.h, строка 38 · prototype

```
void UE::MultiUserServer::FFilteredPackageTransmissionModel::OnSourceEntriesAdded(uint32 NumAdded)
```

[Разбор связанной реализации](symbols-0141.md#sym-140923)

<a id="sym-140934"></a>

## UE::MultiUserServer::FFilteredPackageTransmissionModel::OnSourceEntriesModified

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/Model/FilteredPackageTransmissionModel.h, строка 39 · prototype

```
void UE::MultiUserServer::FFilteredPackageTransmissionModel::OnSourceEntriesModified(const TSet<FPackageTransmissionId> & ModifiedEntries)
```

[Разбор связанной реализации](symbols-0141.md#sym-140924)

<a id="sym-140935"></a>

## UE::MultiUserServer::FFilteredPackageTransmissionModel::TranslatedSourceIndexToFilteredIndex

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/Model/FilteredPackageTransmissionModel.h, строка 41 · prototype

```
TOptional<FPackageTransmissionId> UE::MultiUserServer::FFilteredPackageTransmissionModel::TranslatedSourceIndexToFilteredIndex(const FPackageTransmissionId OriginalId) const
```

[Разбор связанной реализации](symbols-0141.md#sym-140925)

<a id="sym-140936"></a>

## UE::MultiUserServer::FFilteredPackageTransmissionModel::ReapplyFilter

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/Model/FilteredPackageTransmissionModel.h, строка 43 · prototype

```
void UE::MultiUserServer::FFilteredPackageTransmissionModel::ReapplyFilter(bool bSilent)
```

[Разбор связанной реализации](symbols-0141.md#sym-140926)

<a id="sym-140937"></a>

## UE::MultiUserServer::FFilteredPackageTransmissionModel::ApplyFilter

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/Model/FilteredPackageTransmissionModel.h, строка 44 · prototype

```
void UE::MultiUserServer::FFilteredPackageTransmissionModel::ApplyFilter(bool bSilent=false,int32 StartIndex=0)
```

[Разбор связанной реализации](symbols-0141.md#sym-140927)

<a id="sym-140938"></a>

## UE::MultiUserServer::IPackageTransmissionEntrySource::GetEntries

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/Model/IPackageTransmissionEntrySource.h, строка 14 · prototype

```
const TArray<TSharedPtr<FPackageTransmissionEntry>> & UE::MultiUserServer::IPackageTransmissionEntrySource::GetEntries()
```

Явное объявление · строки 14–14

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-140939"></a>

## UE::MultiUserServer::IPackageTransmissionEntrySource::GetEntryById

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/Model/IPackageTransmissionEntrySource.h, строка 17 · prototype

```
TSharedPtr<FPackageTransmissionEntry> UE::MultiUserServer::IPackageTransmissionEntrySource::GetEntryById(FPackageTransmissionId ID)
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-140940"></a>

## UE::MultiUserServer::IPackageTransmissionEntrySource::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/Model/IPackageTransmissionEntrySource.h, строка 20 · prototype

```
UE::MultiUserServer::IPackageTransmissionEntrySource::DECLARE_MULTICAST_DELEGATE_OneParam(FOnPackageEntriesAdded,uint32)
```

Явное объявление · строки 20–20

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPackageEntriesAdded,uint32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-140941"></a>

## UE::MultiUserServer::IPackageTransmissionEntrySource::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/Model/IPackageTransmissionEntrySource.h, строка 24 · prototype

```
UE::MultiUserServer::IPackageTransmissionEntrySource::DECLARE_MULTICAST_DELEGATE_OneParam(FOnPackageEntriesModified,const TSet<FPackageTransmissionId> &)
```

Явное объявление · строки 24–24

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPackageEntriesModified,const TSet<FPackageTransmissionId> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-140942"></a>

## UE::MultiUserServer::IPackageTransmissionEntrySource::OnPackageEntriesModified

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/Model/IPackageTransmissionEntrySource.h, строка 25 · prototype

```
FOnPackageEntriesModified & UE::MultiUserServer::IPackageTransmissionEntrySource::OnPackageEntriesModified()
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-140943"></a>

## UE::MultiUserServer::IPackageTransmissionEntrySource::~IPackageTransmissionEntrySource

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/Model/IPackageTransmissionEntrySource.h, строка 27 · prototype

```
UE::MultiUserServer::IPackageTransmissionEntrySource::~IPackageTransmissionEntrySource()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-140944"></a>

## UE::MultiUserServer::FPackageTransmissionEntry::FPackageTransmissionEntry

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/Model/PackageTransmissionEntry.h, строка 66 · function

```
UE::MultiUserServer::FPackageTransmissionEntry::FPackageTransmissionEntry(FPackageTransmissionId TransmissionId,EPackageSendDirection SendDirection,const FConcertPackageInfo & PackageInfo,uint64 Revision,uint64 PackageNumBytes,const FGuid & RemoteEndpointId)
```

AST · строки 66–73

```
67 Инициализирует — : TransmissionId(TransmissionId) , SendDirection(SendDirection) , PackageInfo(PackageInfo) , Revision(Revision) , PackageNumBytes(PackageNumBytes) , ClientEndpointId(RemoteEndpointId)
73 Пустое тело функции.
```

<a id="sym-140945"></a>

## UE::MultiUserServer::FPackageTransmissionModel::FPackageTransmissionModel

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/Model/PackageTransmissionModel.cpp, строка 17 · function

```
UE::MultiUserServer::FPackageTransmissionModel::FPackageTransmissionModel(TSharedRef<IConcertSyncServer> Server)
```

AST · строки 17–29

```
18 Инициализирует — : Server(MoveTemp(Server))
20 Объявляет — using namespace ConcertSyncCore;
22 Вызывает ConcertPackageEvents::OnLocalBeginSendPackage().AddRaw(this, &FPackageTransmissionModel::OnLocalBeginSendPackage)
23 Вызывает ConcertPackageEvents::OnLocalFinishSendPackage().AddRaw(this, &FPackageTransmissionModel::OnLocalFinishSendPackage)
24 Вызывает ConcertPackageEvents::OnRemoteBeginSendPackage().AddRaw(this, &FPackageTransmissionModel::OnRemoteBeginSendPackage)
25 Вызывает ConcertPackageEvents::OnRemoteFinishSendPackage().AddRaw(this, &FPackageTransmissionModel::OnRemoteFinishSendPackage)
26 Вызывает ConcertPackageEvents::OnRejectRemoteSendPackage().AddRaw(this, &FPackageTransmissionModel::OnRejectRemoteSendPackage)
28 Записывает в TickHandle значение FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateRaw(this, &FPackageTransmissionModel::Tick))
```

<a id="sym-140946"></a>

## UE::MultiUserServer::FPackageTransmissionModel::~FPackageTransmissionModel

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/Model/PackageTransmissionModel.cpp, строка 31 · function

```
UE::MultiUserServer::FPackageTransmissionModel::~FPackageTransmissionModel()
```

AST · строки 31–42

```
33 Объявляет — using namespace ConcertSyncCore;
35 Вызывает ConcertPackageEvents::OnLocalBeginSendPackage().RemoveAll(this)
36 Вызывает ConcertPackageEvents::OnLocalFinishSendPackage().RemoveAll(this)
37 Вызывает ConcertPackageEvents::OnRemoteBeginSendPackage().RemoveAll(this)
38 Вызывает ConcertPackageEvents::OnRemoteFinishSendPackage().RemoveAll(this)
39 Вызывает ConcertPackageEvents::OnRejectRemoteSendPackage().RemoveAll(this)
41 Вызывает FTSTicker::RemoveTicker(TickHandle)
```

<a id="sym-140947"></a>

## UE::MultiUserServer::FPackageTransmissionModel::OnLocalBeginSendPackage

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/Model/PackageTransmissionModel.cpp, строка 44 · function

```
void UE::MultiUserServer::FPackageTransmissionModel::OnLocalBeginSendPackage(const ConcertSyncCore::ConcertPackageEvents::FConcertBeginSendPackageParams & Args)
```

Передаёт управление HandleBeginSend с аргументами EPackageSendDirection::ServerToClient, Args. Сам вызов записан как отдельная инструкция.

AST · строки 44–47

```
46 Вызывает HandleBeginSend(EPackageSendDirection::ServerToClient, Args)
```

<a id="sym-140948"></a>

## UE::MultiUserServer::FPackageTransmissionModel::OnLocalFinishSendPackage

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/Model/PackageTransmissionModel.cpp, строка 49 · function

```
void UE::MultiUserServer::FPackageTransmissionModel::OnLocalFinishSendPackage(const ConcertSyncCore::ConcertPackageEvents::FConcertFinishSendPackageParams & Args)
```

Передаёт управление HandleFinishSend с аргументами EPackageTransmissionState::ReceivedAndAccepted, Args. Сам вызов записан как отдельная инструкция.

AST · строки 49–52

```
51 Вызывает HandleFinishSend(EPackageTransmissionState::ReceivedAndAccepted, Args)
```

<a id="sym-140949"></a>

## UE::MultiUserServer::FPackageTransmissionModel::OnRemoteBeginSendPackage

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/Model/PackageTransmissionModel.cpp, строка 54 · function

```
void UE::MultiUserServer::FPackageTransmissionModel::OnRemoteBeginSendPackage(const ConcertSyncCore::ConcertPackageEvents::FConcertBeginSendPackageParams & Args)
```

Передаёт управление HandleBeginSend с аргументами EPackageSendDirection::ClientToServer, Args. Сам вызов записан как отдельная инструкция.

AST · строки 54–57

```
56 Вызывает HandleBeginSend(EPackageSendDirection::ClientToServer, Args)
```

<a id="sym-140950"></a>

## UE::MultiUserServer::FPackageTransmissionModel::OnRemoteFinishSendPackage

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/Model/PackageTransmissionModel.cpp, строка 59 · function

```
void UE::MultiUserServer::FPackageTransmissionModel::OnRemoteFinishSendPackage(const ConcertSyncCore::ConcertPackageEvents::FConcertFinishSendPackageParams & Args)
```

Передаёт управление HandleFinishSend с аргументами EPackageTransmissionState::ReceivedAndAccepted, Args. Сам вызов записан как отдельная инструкция.

AST · строки 59–62

```
61 Вызывает HandleFinishSend(EPackageTransmissionState::ReceivedAndAccepted, Args)
```

<a id="sym-140951"></a>

## UE::MultiUserServer::FPackageTransmissionModel::OnRejectRemoteSendPackage

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/Model/PackageTransmissionModel.cpp, строка 64 · function

```
void UE::MultiUserServer::FPackageTransmissionModel::OnRejectRemoteSendPackage(const ConcertSyncCore::ConcertPackageEvents::FConcertRejectSendPackageParams & Args)
```

Передаёт управление HandleFinishSend с аргументами EPackageTransmissionState::Rejected, Args. Сам вызов записан как отдельная инструкция.

AST · строки 64–67

```
66 Вызывает HandleFinishSend(EPackageTransmissionState::Rejected, Args)
```

<a id="sym-140952"></a>

## UE::MultiUserServer::FPackageTransmissionModel::HandleBeginSend

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/Model/PackageTransmissionModel.cpp, строка 69 · function

```
void UE::MultiUserServer::FPackageTransmissionModel::HandleBeginSend(EPackageSendDirection SendDirection,const ConcertSyncCore::ConcertPackageEvents::FConcertBeginSendPackageParams & Args)
```

AST · строки 69–79

```
71 Вызывает UE_LOGF(LogConcert, Verbose, "OnLocalBeginSendPackage: %ls", *Args.TransmissionId.ToString(EGuidFormats::DigitsWithHyphens))
72 Вызывает check(Args.PackageNumBytes > 0)
74 Объявляет — const FPackageTransmissionId ID = Entries.Num();
75 Вызывает Entries.Add(MakeShared<FPackageTransmissionEntry>(ID, SendDirection, Args.PackageInfo, DeterminePackageRevision(SendDirection, Args), Args.PackageNumBytes, Args.RemoteEndpointId))
76 Вызывает InTransmissionToIndex.Add(Args.TransmissionId, ID)
78 Операция — ++NumAddedSinceLastTick
```

<a id="sym-140953"></a>

## UE::MultiUserServer::FPackageTransmissionModel::HandleFinishSend

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/Model/PackageTransmissionModel.cpp, строка 81 · function

```
void UE::MultiUserServer::FPackageTransmissionModel::HandleFinishSend(EPackageTransmissionState TransmissionState,const ConcertSyncCore::ConcertPackageEvents::FConcertFinishSendPackageParams & Args)
```

AST · строки 81–92

```
83 Объявляет — FPackageTransmissionId Key;
84 Объявляет — const bool bHadBeginSendData = InTransmissionToIndex.RemoveAndCopyValue(Args.TransmissionId, Key);
85 Если (ensure(bHadBeginSendData) && ensure(Entries.IsValidIndex(Key)))
87   Записывает в Entries[Key]->MessageId значение Args.MessageId
88   Записывает в Entries[Key]->TransmissionState значение TransmissionState
90   Вызывает ModifiedSinceLastTick.Add(Key)
```

<a id="sym-140954"></a>

## UE::MultiUserServer::FPackageTransmissionModel::DeterminePackageRevision

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/Model/PackageTransmissionModel.cpp, строка 94 · function

```
uint64 UE::MultiUserServer::FPackageTransmissionModel::DeterminePackageRevision(EPackageSendDirection SendDirection,const ConcertSyncCore::ConcertPackageEvents::FConcertBeginSendPackageParams & Args) const
```

AST · строки 94–123

```
97 Объявляет — constexpr uint64 ErrorResult = static_cast<uint64>(-1);
99 Объявляет — const TSharedPtr<IConcertServerSession> Session = ConcertUtil::GetLiveSessionClientConnectedTo(*Server->GetConcertServer(), Args.RemoteEndpointId);
100 Если (!Session)
102   Вызывает UE_LOGF(LogConcert, Warning, "Processing package event: failed to get head revision because no session was found for client.")
103   Возвращает ErrorResult
105 Объявляет — const TOptional<FConcertSyncSessionDatabaseNonNullPtr> Database = Server->GetLiveSessionDatabase(Session->GetId());
106 Если (!Database)
108   Вызывает UE_LOGF(LogConcert, Warning, "Processing package event: failed to get head revision because session database could not be accessed.")
109   Возвращает ErrorResult
112 Объявляет — int64 PackageRevision;
113 Объявляет — const bool bCouldGetHeadRevision = (*Database)->GetPackageHeadRevision(Args.PackageInfo.PackageName, PackageRevision);
114 Если (ensureMsgf(bCouldGetHeadRevision, TEXT("The activity should have been processed properly before this event was emitted")))
116   Возвращает SendDirection == EPackageSendDirection::ClientToServer ? PackageRevision + 1 // The moment the client sends to server, the revision is not created, yet. We're computing what the next revision will be. : PackageRevision
121 Вызывает UE_LOGF(LogConcert, Error, "Processing package event: failed to get head revision because the package was not saved in the database.")
122 Возвращает ErrorResult
```

<a id="sym-140955"></a>

## UE::MultiUserServer::FPackageTransmissionModel::Tick

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/Model/PackageTransmissionModel.cpp, строка 125 · function

```
bool UE::MultiUserServer::FPackageTransmissionModel::Tick(float)
```

AST · строки 125–142

```
129 Если (NumAddedSinceLastTick > 0)
131   Вызывает OnPackageEntriesAddedDelegate.Broadcast(NumAddedSinceLastTick)
132   Записывает в NumAddedSinceLastTick значение 0
135 Если (ModifiedSinceLastTick.Num() > 0)
137   Вызывает OnPackageEntriesModifiedDelegate.Broadcast(ModifiedSinceLastTick)
138   Вызывает ModifiedSinceLastTick.Empty(ModifiedSinceLastTick.Num())
141 Возвращает true
```

<a id="sym-140956"></a>

## UE::MultiUserServer::FPackageTransmissionModel::FPackageTransmissionModel

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/Model/PackageTransmissionModel.h, строка 24 · prototype

```
UE::MultiUserServer::FPackageTransmissionModel::FPackageTransmissionModel(TSharedRef<IConcertSyncServer> Server)
```

[Разбор связанной реализации](symbols-0141.md#sym-140945)

<a id="sym-140957"></a>

## UE::MultiUserServer::FPackageTransmissionModel::GetEntries

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/Model/PackageTransmissionModel.h, строка 28 · function

```
const TArray<TSharedPtr<FPackageTransmissionEntry>> & UE::MultiUserServer::FPackageTransmissionModel::GetEntries()
```

Границы Ctags · строки 28–28

```
28 Возвращает Entries
```

<a id="sym-140958"></a>

## UE::MultiUserServer::FPackageTransmissionModel::GetEntryById

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/Model/PackageTransmissionModel.h, строка 29 · function

```
TSharedPtr<FPackageTransmissionEntry> UE::MultiUserServer::FPackageTransmissionModel::GetEntryById(FPackageTransmissionId ID)
```

AST · строки 29–29

```
29 Возвращает Entries.IsValidIndex(ID) ? Entries[ID] : TSharedPtr<FPackageTransmissionEntry>{}
```

<a id="sym-140959"></a>

## UE::MultiUserServer::FPackageTransmissionModel::OnPackageEntriesAdded

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/Model/PackageTransmissionModel.h, строка 30 · function

```
FOnPackageEntriesAdded & UE::MultiUserServer::FPackageTransmissionModel::OnPackageEntriesAdded()
```

Границы Ctags · строки 30–30

```
30 Возвращает OnPackageEntriesAddedDelegate
```

<a id="sym-140960"></a>

## UE::MultiUserServer::FPackageTransmissionModel::OnPackageEntriesModified

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/Model/PackageTransmissionModel.h, строка 31 · function

```
FOnPackageEntriesModified & UE::MultiUserServer::FPackageTransmissionModel::OnPackageEntriesModified()
```

Границы Ctags · строки 31–31

```
31 Возвращает OnPackageEntriesModifiedDelegate
```

<a id="sym-140961"></a>

## UE::MultiUserServer::FPackageTransmissionModel::OnLocalBeginSendPackage

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/Model/PackageTransmissionModel.h, строка 47 · prototype

```
void UE::MultiUserServer::FPackageTransmissionModel::OnLocalBeginSendPackage(const ConcertSyncCore::ConcertPackageEvents::FConcertBeginSendPackageParams & Args)
```

[Разбор связанной реализации](symbols-0141.md#sym-140947)

<a id="sym-140962"></a>

## UE::MultiUserServer::FPackageTransmissionModel::OnLocalFinishSendPackage

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/Model/PackageTransmissionModel.h, строка 48 · prototype

```
void UE::MultiUserServer::FPackageTransmissionModel::OnLocalFinishSendPackage(const ConcertSyncCore::ConcertPackageEvents::FConcertFinishSendPackageParams & Args)
```

[Разбор связанной реализации](symbols-0141.md#sym-140948)

<a id="sym-140963"></a>

## UE::MultiUserServer::FPackageTransmissionModel::OnRemoteBeginSendPackage

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/Model/PackageTransmissionModel.h, строка 49 · prototype

```
void UE::MultiUserServer::FPackageTransmissionModel::OnRemoteBeginSendPackage(const ConcertSyncCore::ConcertPackageEvents::FConcertBeginSendPackageParams & Args)
```

[Разбор связанной реализации](symbols-0141.md#sym-140949)

<a id="sym-140964"></a>

## UE::MultiUserServer::FPackageTransmissionModel::OnRemoteFinishSendPackage

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/Model/PackageTransmissionModel.h, строка 50 · prototype

```
void UE::MultiUserServer::FPackageTransmissionModel::OnRemoteFinishSendPackage(const ConcertSyncCore::ConcertPackageEvents::FConcertFinishSendPackageParams & Args)
```

[Разбор связанной реализации](symbols-0141.md#sym-140950)

<a id="sym-140965"></a>

## UE::MultiUserServer::FPackageTransmissionModel::OnRejectRemoteSendPackage

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/Model/PackageTransmissionModel.h, строка 51 · prototype

```
void UE::MultiUserServer::FPackageTransmissionModel::OnRejectRemoteSendPackage(const ConcertSyncCore::ConcertPackageEvents::FConcertRejectSendPackageParams & Args)
```

[Разбор связанной реализации](symbols-0141.md#sym-140951)

<a id="sym-140966"></a>

## UE::MultiUserServer::FPackageTransmissionModel::HandleBeginSend

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/Model/PackageTransmissionModel.h, строка 53 · prototype

```
void UE::MultiUserServer::FPackageTransmissionModel::HandleBeginSend(EPackageSendDirection SendDirection,const ConcertSyncCore::ConcertPackageEvents::FConcertBeginSendPackageParams & Args)
```

[Разбор связанной реализации](symbols-0141.md#sym-140952)

<a id="sym-140967"></a>

## UE::MultiUserServer::FPackageTransmissionModel::HandleFinishSend

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/Model/PackageTransmissionModel.h, строка 54 · prototype

```
void UE::MultiUserServer::FPackageTransmissionModel::HandleFinishSend(EPackageTransmissionState TransmissionState,const ConcertSyncCore::ConcertPackageEvents::FConcertFinishSendPackageParams & Args)
```

[Разбор связанной реализации](symbols-0141.md#sym-140953)

<a id="sym-140968"></a>

## UE::MultiUserServer::FPackageTransmissionModel::DeterminePackageRevision

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/Model/PackageTransmissionModel.h, строка 56 · prototype

```
uint64 UE::MultiUserServer::FPackageTransmissionModel::DeterminePackageRevision(EPackageSendDirection SendDirection,const ConcertSyncCore::ConcertPackageEvents::FConcertBeginSendPackageParams & Args) const
```

[Разбор связанной реализации](symbols-0141.md#sym-140954)

<a id="sym-140969"></a>

## UE::MultiUserServer::FPackageTransmissionModel::Tick

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/Model/PackageTransmissionModel.h, строка 58 · prototype

```
bool UE::MultiUserServer::FPackageTransmissionModel::Tick(float)
```

[Разбор связанной реализации](symbols-0141.md#sym-140955)

<a id="sym-140970"></a>

## UE::MultiUserServer::FPackageTransmissionTabController::FPackageTransmissionTabController

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/PackageTransmissionTabController.cpp, строка 16 · function

```
UE::MultiUserServer::FPackageTransmissionTabController::FPackageTransmissionTabController(FName InTabId,TSharedRef<FTabManager> InOwningTabManager,TSharedRef<FWorkspaceItem> InWorkspaceItem,TSharedRef<FPackageTransmissionModel> InTransmissionModel,TSharedRef<FEndpointToUserNameCache> InEndpointToUserNameCache,FCanScrollToLog InCanScrollToLogDelegate,FScrollToLog InScrollToLogDelegate)
```

AST · строки 16–37

```
25 Инициализирует — : TabId(InTabId) , OwningTabManager(MoveTemp(InOwningTabManager)) , TransmissionModel(MoveTemp(InTransmissionModel)) , CanScrollToLogDelegate(MoveTemp(InCanScrollToLogDelegate)) , ScrollToLogDelegate(MoveTemp(InScrollToLogDelegate)) , Tokenizer(MakeShared<FPackageTransmissionEntryTokenizer>(MoveTemp(InEndpointToUserNameCache)))
32 Вызывает OwningTabManager->RegisterTabSpawner(TabId, FOnSpawnTab::CreateRaw(this, &FPackageTransmissionTabController::SpawnTab)) // In the future we may create multiple FPackageTransmissionTabController and may want to change this name to depend on some parameter .SetDisplayName(LOCTEXT("PackageTabLabel", "Packages")) .SetGroup(InWorkspaceItem) .SetIcon(FSlateIcon(FConcertServerStyle::GetStyleSetName(), TEXT("Concert.Icon.Package")))
```

<a id="sym-140971"></a>

## UE::MultiUserServer::FPackageTransmissionTabController::~FPackageTransmissionTabController

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/PackageTransmissionTabController.cpp, строка 39 · function

```
UE::MultiUserServer::FPackageTransmissionTabController::~FPackageTransmissionTabController()
```

Передаёт управление OwningTabManager->UnregisterTabSpawner с аргументами TabId. Сам вызов записан как отдельная инструкция.

AST · строки 39–43

```
42 Вызывает OwningTabManager->UnregisterTabSpawner(TabId)
```

<a id="sym-140972"></a>

## UE::MultiUserServer::FPackageTransmissionTabController::SpawnTab

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/PackageTransmissionTabController.cpp, строка 45 · function

```
TSharedRef<SDockTab> UE::MultiUserServer::FPackageTransmissionTabController::SpawnTab(const FSpawnTabArgs & SpawnTabArgs)
```

AST · строки 45–55

```
47 Возвращает SNew(SDockTab) .Label(LOCTEXT("PackageTabLabel", "Packages")) .TabRole(PanelTab) [ SNew(SPackageTransmissionView, TransmissionModel, Tokenizer) .CanScrollToLog(CanScrollToLogDelegate) .ScrollToLog(ScrollToLogDelegate) ]
```

<a id="sym-140973"></a>

## UE::MultiUserServer::FPackageTransmissionTabController::FPackageTransmissionTabController

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/PackageTransmissionTabController.h, строка 24 · prototype

```
UE::MultiUserServer::FPackageTransmissionTabController::FPackageTransmissionTabController(FName TabId,TSharedRef<FTabManager> OwningTabManager,TSharedRef<FWorkspaceItem> WorkspaceItem,TSharedRef<FPackageTransmissionModel> TransmissionModel,TSharedRef<FEndpointToUserNameCache> EndpointToUserNameCache,FCanScrollToLog CanScrollToLogDelegate,FScrollToLog ScrollToLogDelegate)
```

[Разбор связанной реализации](symbols-0141.md#sym-140970)

<a id="sym-140974"></a>

## UE::MultiUserServer::FPackageTransmissionTabController::~FPackageTransmissionTabController

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/PackageTransmissionTabController.h, строка 33 · prototype

```
UE::MultiUserServer::FPackageTransmissionTabController::~FPackageTransmissionTabController()
```

[Разбор связанной реализации](symbols-0141.md#sym-140971)

<a id="sym-140975"></a>

## UE::MultiUserServer::FPackageTransmissionTabController::SpawnTab

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/PackageTransmissionTabController.h, строка 46 · prototype

```
TSharedRef<SDockTab> UE::MultiUserServer::FPackageTransmissionTabController::SpawnTab(const FSpawnTabArgs & SpawnTabArgs)
```

[Разбор связанной реализации](symbols-0141.md#sym-140972)

<a id="sym-140976"></a>

## UE::MultiUserServer::SPackageTransmissionTable::Construct

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/SPackageTransmissionTable.cpp, строка 20 · function

```
void UE::MultiUserServer::SPackageTransmissionTable::Construct(const FArguments & InArgs,TSharedRef<IPackageTransmissionEntrySource> InPackageEntrySource,TSharedRef<FPackageTransmissionEntryTokenizer> InTokenizer)
```

AST · строки 20–53

```
22 Записывает в PackageEntrySource значение MoveTemp(InPackageEntrySource)
23 Записывает в Tokenizer значение MoveTemp(InTokenizer)
25 Записывает в HighlightText значение InArgs._HighlightText
26 Записывает в CanScrollToLogDelegate значение InArgs._CanScrollToLog
27 Записывает в ScrollToLogDelegate значение InArgs._ScrollToLog
29 Операция — ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .FillHeight(1.f) .Padding(0, 5, 0, 0) [ CreateTableView() ] +SVerticalBox::Slot() .AutoHeight() [ SNew(SPackageTransmissionTableFooter, PackageEntrySource.ToSharedRef()) .TotalUnfilteredNum(InArgs._TotalUnfilteredNum) ] ]
48 Вызывает UMultiUserServerColumnVisibilitySettings::GetSettings()->OnOnPackageTransmissionColumnVisibilityChanged().AddSP(this, &SPackageTransmissionTable::OnColumnVisibilitySettingsChanged)
49 Вызывает ConcertSharedSlate::RestoreColumnVisibilityState(HeaderRow.ToSharedRef(), UMultiUserServerColumnVisibilitySettings::GetSettings()->GetPackageTransmissionColumnVisibility())
51 Вызывает PackageEntrySource->OnPackageEntriesModified().AddSP(this, &SPackageTransmissionTable::OnPackageEntriesModified)
52 Вызывает PackageEntrySource->OnPackageEntriesAdded().AddSP(this, &SPackageTransmissionTable::OnPackageArrayChanged)
```

<a id="sym-140977"></a>

## UE::MultiUserServer::SPackageTransmissionTable::~SPackageTransmissionTable

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/SPackageTransmissionTable.cpp, строка 55 · function

```
UE::MultiUserServer::SPackageTransmissionTable::~SPackageTransmissionTable()
```

AST · строки 55–60

```
57 Вызывает UMultiUserServerColumnVisibilitySettings::GetSettings()->OnOnPackageTransmissionColumnVisibilityChanged().RemoveAll(this)
58 Вызывает PackageEntrySource->OnPackageEntriesModified().RemoveAll(this)
59 Вызывает PackageEntrySource->OnPackageEntriesAdded().RemoveAll(this)
```

<a id="sym-140978"></a>

## UE::MultiUserServer::SPackageTransmissionTable::CreateViewOptionsButton

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/SPackageTransmissionTable.cpp, строка 62 · function

```
TSharedRef<SWidget> UE::MultiUserServer::SPackageTransmissionTable::CreateViewOptionsButton()
```

AST · строки 62–107

```
64 Возвращает ConcertFrontendUtils::CreateViewOptionsComboButton( FOnGetContent::CreateLambda([this]() { FMenuBuilder MenuBuilder(true, nullptr); MenuBuilder.AddMenuEntry( LOCTEXT("DisplayTimestampInRelativeTime", "Display Relative Time"), TAttribute<FText>::CreateLambda([this]() { const bool bIsVisible = HeaderRow->IsColumnVisible(SPackageTransmissionTableRow::TimeColumn); return bIsVisible ? LOCTEXT("DisplayTimestampInRelativeTime.Tooltip.Visible", "Display the Last Modified column in relative time?") : LOCTEXT("DisplayTimestampInRelativeTime.Tooltip.Hidden", "Disabled because the Timestamp column is hidden."); }), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([]() { UMultiUserServerPackageTransmissionSettings* Settings = UMultiUserServerPackageTransmissionSettings::GetSettings(); switch (Settings->TimestampTimeFormat) { case ETimeFormat::Relative: Settings->TimestampTimeFormat = ETimeFormat::Absolute; break; case ETimeFormat::Absolute: Settings->TimestampTimeFormat = ETimeFormat::Relative; break; default: checkNoEntry(); } Settings->SaveConfig(); }), FCanExecuteAction::CreateLambda([this] { return HeaderRow->IsColumnVisible(SPackageTransmissionTableRow::TimeColumn); }), FIsActionChecked::CreateLambda([this] { return UMultiUserServerPackageTransmissionSettings::GetSettings()->TimestampTimeFormat == ETimeFormat::Relative; }) ), NAME_None, EUserInterfaceActionType::ToggleButton ); return MenuBuilder.MakeWidget(); }))
```

<a id="sym-140979"></a>

## UE::MultiUserServer::SPackageTransmissionTable::CreateViewOptionsButton::__anon0d2aed9e0102

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/SPackageTransmissionTable.cpp, строка 66 · function

```
UE::MultiUserServer::SPackageTransmissionTable::CreateViewOptionsButton::__anon0d2aed9e0102()
```

Лямбда AST · строки 66–106

```
65 Захват лямбды — [this]
67 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
69 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("DisplayTimestampInRelativeTime", "Display Relative Time"), TAttribute<FText>::CreateLambda([this]() { const bool bIsVisible = HeaderRow->IsColumnVisible(SPackageTransmissionTableRow::TimeColumn); return bIsVisible ? LOCTEXT("DisplayTimestampInRelativeTime.Tooltip.Visible", "Display the Last Modified column in relative time?") : LOCTEXT("DisplayTimestampInRelativeTime.Tooltip.Hidden", "Disabled because the Timestamp column is hidden."); }), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([]() { UMultiUserServerPackageTransmissionSettings* Settings = UMultiUserServerPackageTransmissionSettings::GetSettings(); switch (Settings->TimestampTimeFormat) { case ETimeFormat::Relative: Settings->TimestampTimeFormat = ETimeFormat::Absolute; break; case ETimeFormat::Absolute: Settings->TimestampTimeFormat = ETimeFormat::Relative; break; default: checkNoEntry(); } Settings->SaveConfig(); }), FCanExecuteAction::CreateLambda([this] { return HeaderRow->IsColumnVisible(SPackageTransmissionTableRow::TimeColumn); }), FIsActionChecked::CreateLambda([this] { return UMultiUserServerPackageTransmissionSettings::GetSettings()->TimestampTimeFormat == ETimeFormat::Relative; }) ), NAME_None, EUserInterfaceActionType::ToggleButton )
105 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-140980"></a>

## UE::MultiUserServer::SPackageTransmissionTable::CreateViewOptionsButton::__anon0d2aed9e0102::__anon0d2aed9e0202

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/SPackageTransmissionTable.cpp, строка 72 · function

```
UE::MultiUserServer::SPackageTransmissionTable::CreateViewOptionsButton::__anon0d2aed9e0102::__anon0d2aed9e0202()
```

Лямбда AST · строки 72–77

```
71 Захват лямбды — [this]
73 Объявляет — const bool bIsVisible = HeaderRow->IsColumnVisible(SPackageTransmissionTableRow::TimeColumn);
74 Возвращает bIsVisible ? LOCTEXT("DisplayTimestampInRelativeTime.Tooltip.Visible", "Display the Last Modified column in relative time?") : LOCTEXT("DisplayTimestampInRelativeTime.Tooltip.Hidden", "Disabled because the Timestamp column is hidden.")
```

<a id="sym-140981"></a>

## UE::MultiUserServer::SPackageTransmissionTable::CreateViewOptionsButton::__anon0d2aed9e0102::__anon0d2aed9e0302

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/SPackageTransmissionTable.cpp, строка 81 · function

```
UE::MultiUserServer::SPackageTransmissionTable::CreateViewOptionsButton::__anon0d2aed9e0102::__anon0d2aed9e0302()
```

Лямбда AST · строки 81–97

```
80 Захват лямбды — []
82 Объявляет — UMultiUserServerPackageTransmissionSettings* Settings = UMultiUserServerPackageTransmissionSettings::GetSettings();
84 Выбор ветви — switch (Settings->TimestampTimeFormat)
86   Ветка ETimeFormat::Relative
87     Записывает в Settings->TimestampTimeFormat значение ETimeFormat::Absolute
88     Выходит из ближайшего цикла или switch — break;
89   Ветка ETimeFormat::Absolute
90     Записывает в Settings->TimestampTimeFormat значение ETimeFormat::Relative
91     Выходит из ближайшего цикла или switch — break;
92   Ветка default
93     Вызывает checkNoEntry()
96 Вызывает Settings->SaveConfig()
```

<a id="sym-140982"></a>

## UE::MultiUserServer::SPackageTransmissionTable::CreateViewOptionsButton::__anon0d2aed9e0102::__anon0d2aed9e0402

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/SPackageTransmissionTable.cpp, строка 98 · function

```
UE::MultiUserServer::SPackageTransmissionTable::CreateViewOptionsButton::__anon0d2aed9e0102::__anon0d2aed9e0402
```

Лямбда AST · строки 98–98

```
98 Захват лямбды — [this]
98 Возвращает HeaderRow->IsColumnVisible(SPackageTransmissionTableRow::TimeColumn)
```

<a id="sym-140983"></a>

## UE::MultiUserServer::SPackageTransmissionTable::CreateViewOptionsButton::__anon0d2aed9e0102::__anon0d2aed9e0502

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/SPackageTransmissionTable.cpp, строка 99 · function

```
UE::MultiUserServer::SPackageTransmissionTable::CreateViewOptionsButton::__anon0d2aed9e0102::__anon0d2aed9e0502
```

Лямбда AST · строки 99–99

```
99 Захват лямбды — [this]
99 Возвращает UMultiUserServerPackageTransmissionSettings::GetSettings()->TimestampTimeFormat == ETimeFormat::Relative
```

<a id="sym-140984"></a>

## UE::MultiUserServer::SPackageTransmissionTable::CreateTableView

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/SPackageTransmissionTable.cpp, строка 109 · function

```
TSharedRef<SWidget> UE::MultiUserServer::SPackageTransmissionTable::CreateTableView()
```

AST · строки 109–118

```
111 Вызывает CreateHeaderRow()
112 Возвращает SAssignNew(TableView, SListView<TSharedPtr<FPackageTransmissionEntry>>) .ListItemsSource(&PackageEntrySource->GetEntries()) .OnContextMenuOpening_Lambda([this]() { return ConcertSharedSlate::MakeTableContextMenu(HeaderRow.ToSharedRef(), GetDefaultColumnVisibilities()); }) .OnGenerateRow(this, &SPackageTransmissionTable::OnGenerateActivityRowWidget) .SelectionMode(ESelectionMode::Multi) .HeaderRow(HeaderRow)
```

<a id="sym-140985"></a>

## UE::MultiUserServer::SPackageTransmissionTable::CreateTableView::__anon0d2aed9e0602

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/SPackageTransmissionTable.cpp, строка 114 · function

```
UE::MultiUserServer::SPackageTransmissionTable::CreateTableView::__anon0d2aed9e0602()
```

Лямбда AST · строки 114–114

```
114 Захват лямбды — [this]
114 Возвращает ConcertSharedSlate::MakeTableContextMenu(HeaderRow.ToSharedRef(), GetDefaultColumnVisibilities())
```

<a id="sym-140986"></a>

## UE::MultiUserServer::SPackageTransmissionTable::CreateHeaderRow

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/SPackageTransmissionTable.cpp, строка 120 · function

```
TSharedRef<SHeaderRow> UE::MultiUserServer::SPackageTransmissionTable::CreateHeaderRow()
```

AST · строки 120–154

```
122 Записывает в HeaderRow значение SNew(SHeaderRow) .OnHiddenColumnsListChanged_Lambda([this]() { if (!bIsUpdatingColumnVisibility) { UMultiUserServerColumnVisibilitySettings::GetSettings()->SetPackageTransmissionColumnVisibility( ConcertSharedSlate::SnapshotColumnVisibilityState(HeaderRow.ToSharedRef()) ); } })
133 Объявляет — const TSet<FName> CannotHideColumns = { SPackageTransmissionTableRow::TransmissionStateColumn };
134 Перебор — for (FName ColumnName : SPackageTransmissionTableRow::AllColumns)
136   Объявляет — const bool bCannotHide = CannotHideColumns.Contains(ColumnName);
137   Объявляет — SHeaderRow::FColumn::FArguments Args = SHeaderRow::FColumn::FArguments() .ColumnId(ColumnName) .HAlignCell(HAlign_Center) .DefaultLabel(SPackageTransmissionTableRow::ColumnsDisplayText[ColumnName]);
142   Если (bCannotHide)
144     Вызывает Args.ShouldGenerateWidget(bCannotHide)
147   Вызывает HeaderRow->AddColumn(Args)
150 Объявляет — TGuardValue<bool> DoNotSave(bIsUpdatingColumnVisibility, true);
151 Вызывает RestoreDefaultColumnVisibilities()
153 Возвращает HeaderRow.ToSharedRef()
```

<a id="sym-140987"></a>

## UE::MultiUserServer::SPackageTransmissionTable::CreateHeaderRow::__anon0d2aed9e0702

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/SPackageTransmissionTable.cpp, строка 124 · function

```
UE::MultiUserServer::SPackageTransmissionTable::CreateHeaderRow::__anon0d2aed9e0702()
```

Лямбда AST · строки 124–131

```
123 Захват лямбды — [this]
125 Если (!bIsUpdatingColumnVisibility)
127   Вызывает UMultiUserServerColumnVisibilitySettings::GetSettings()->SetPackageTransmissionColumnVisibility( ConcertSharedSlate::SnapshotColumnVisibilityState(HeaderRow.ToSharedRef()) )
```

<a id="sym-140988"></a>

## UE::MultiUserServer::SPackageTransmissionTable::OnGenerateActivityRowWidget

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/SPackageTransmissionTable.cpp, строка 156 · function

```
TSharedRef<ITableRow> UE::MultiUserServer::SPackageTransmissionTable::OnGenerateActivityRowWidget(TSharedPtr<FPackageTransmissionEntry> Item,const TSharedRef<STableViewBase> & OwnerTable) const
```

AST · строки 156–162

```
158 Возвращает SNew(SPackageTransmissionTableRow, Item, OwnerTable, Tokenizer.ToSharedRef()) .HighlightText(HighlightText) .CanScrollToLog(CanScrollToLogDelegate) .ScrollToLog(ScrollToLogDelegate)
```

<a id="sym-140989"></a>

## UE::MultiUserServer::SPackageTransmissionTable::OnColumnVisibilitySettingsChanged

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/SPackageTransmissionTable.cpp, строка 164 · function

```
void UE::MultiUserServer::SPackageTransmissionTable::OnColumnVisibilitySettingsChanged(const FColumnVisibilitySnapshot & ColumnSnapshot)
```

AST · строки 164–168

```
166 Объявляет — TGuardValue<bool> GuardValue(bIsUpdatingColumnVisibility, true);
167 Вызывает ConcertSharedSlate::RestoreColumnVisibilityState(HeaderRow.ToSharedRef(), ColumnSnapshot)
```

<a id="sym-140990"></a>

## UE::MultiUserServer::SPackageTransmissionTable::RestoreDefaultColumnVisibilities

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/SPackageTransmissionTable.cpp, строка 170 · function

```
void UE::MultiUserServer::SPackageTransmissionTable::RestoreDefaultColumnVisibilities() const
```

AST · строки 170–177

```
172 Объявляет — const TMap<FName, bool> DefaultVisibilities = GetDefaultColumnVisibilities();
173 Цикл — for (auto DefaultVisibilitiesIt = DefaultVisibilities.CreateConstIterator(); DefaultVisibilitiesIt; ++DefaultVisibilitiesIt)
175   Вызывает HeaderRow->SetShowGeneratedColumn(DefaultVisibilitiesIt->Key, DefaultVisibilitiesIt->Value)
```

<a id="sym-140991"></a>

## UE::MultiUserServer::SPackageTransmissionTable::GetDefaultColumnVisibilities

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/SPackageTransmissionTable.cpp, строка 179 · function

```
TMap<FName,bool> UE::MultiUserServer::SPackageTransmissionTable::GetDefaultColumnVisibilities() const
```

AST · строки 179–193

```
181 Объявляет — TMap<FName, bool> Result;
182 Объявляет — const TSet<FName> HiddenByDefault = { SPackageTransmissionTableRow::OriginColumn, SPackageTransmissionTableRow::DestinationColumn, SPackageTransmissionTableRow::PackagePathColumn };
188 Перебор — for (FName ColumnName : SPackageTransmissionTableRow::AllColumns)
190   Вызывает Result.Add(ColumnName, !HiddenByDefault.Contains(ColumnName))
192 Возвращает Result
```

<a id="sym-140992"></a>

## UE::MultiUserServer::SPackageTransmissionTable::OnPackageEntriesModified

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/SPackageTransmissionTable.cpp, строка 195 · function

```
void UE::MultiUserServer::SPackageTransmissionTable::OnPackageEntriesModified(const TSet<FPackageTransmissionId> & Set) const
```

Передаёт управление TableView->RequestListRefresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 195–198

```
197 Вызывает TableView->RequestListRefresh()
```

<a id="sym-140993"></a>

## UE::MultiUserServer::SPackageTransmissionTable::OnPackageArrayChanged

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/SPackageTransmissionTable.cpp, строка 200 · function

```
void UE::MultiUserServer::SPackageTransmissionTable::OnPackageArrayChanged(uint32 NumAdded) const
```

Передаёт управление TableView->RequestListRefresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 200–203

```
202 Вызывает TableView->RequestListRefresh()
```

<a id="sym-140994"></a>

## UE::MultiUserServer::SPackageTransmissionTable::SLATE_BEGIN_ARGS

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/SPackageTransmissionTable.h, строка 27 · function

```
UE::MultiUserServer::SPackageTransmissionTable::SLATE_BEGIN_ARGS(SPackageTransmissionTable)
```

AST · строки 27–28

```
28 Пустое тело функции.
```

<a id="sym-140995"></a>

## UE::MultiUserServer::SPackageTransmissionTable::SLATE_ATTRIBUTE

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/SPackageTransmissionTable.h, строка 29 · prototype

```
UE::MultiUserServer::SPackageTransmissionTable::SLATE_ATTRIBUTE(uint32,TotalUnfilteredNum)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-140996"></a>

## UE::MultiUserServer::SPackageTransmissionTable::CreateViewOptionsButton

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/SPackageTransmissionTable.h, строка 38 · prototype

```
TSharedRef<SWidget> UE::MultiUserServer::SPackageTransmissionTable::CreateViewOptionsButton()
```

[Разбор связанной реализации](symbols-0141.md#sym-140978)

<a id="sym-140997"></a>

## UE::MultiUserServer::SPackageTransmissionTable::CreateTableView

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/SPackageTransmissionTable.h, строка 55 · prototype

```
TSharedRef<SWidget> UE::MultiUserServer::SPackageTransmissionTable::CreateTableView()
```

[Разбор связанной реализации](symbols-0141.md#sym-140984)

Комментарий исходника

```
Table view creation
```

<a id="sym-140998"></a>

## UE::MultiUserServer::SPackageTransmissionTable::CreateHeaderRow

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/SPackageTransmissionTable.h, строка 56 · prototype

```
TSharedRef<SHeaderRow> UE::MultiUserServer::SPackageTransmissionTable::CreateHeaderRow()
```

[Разбор связанной реализации](symbols-0141.md#sym-140986)

<a id="sym-140999"></a>

## UE::MultiUserServer::SPackageTransmissionTable::OnGenerateActivityRowWidget

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/SPackageTransmissionTable.h, строка 57 · prototype

```
TSharedRef<ITableRow> UE::MultiUserServer::SPackageTransmissionTable::OnGenerateActivityRowWidget(TSharedPtr<FPackageTransmissionEntry> Item,const TSharedRef<STableViewBase> & OwnerTable) const
```

[Разбор связанной реализации](symbols-0141.md#sym-140988)

<a id="sym-141000"></a>

## UE::MultiUserServer::SPackageTransmissionTable::OnColumnVisibilitySettingsChanged

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/SPackageTransmissionTable.h, строка 59 · prototype

```
void UE::MultiUserServer::SPackageTransmissionTable::OnColumnVisibilitySettingsChanged(const FColumnVisibilitySnapshot & ColumnSnapshot)
```

[Разбор связанной реализации](symbols-0141.md#sym-140989)

