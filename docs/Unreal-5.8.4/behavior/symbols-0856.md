# Записи 855001–856000

[По модулям](README.md) · [Предыдущий том](symbols-0855.md) · [Следующий том](symbols-0857.md)

<a id="sym-855001"></a>

## FCaptureManagerPanelController::OnReachableEvent

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/CaptureManagerPanelController.h, строка 67 · prototype

```
void FCaptureManagerPanelController::OnReachableEvent(ELiveLinkDeviceConnectionStatus InStatus,FGuid InDeviceId)
```

[Разбор связанной реализации](symbols-0855.md#sym-854976)

<a id="sym-855002"></a>

## FCaptureManagerPanelController::CreateViews

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/CaptureManagerPanelController.h, строка 69 · prototype

```
void FCaptureManagerPanelController::CreateViews()
```

[Разбор связанной реализации](symbols-0855.md#sym-854961)

<a id="sym-855003"></a>

## FCaptureManagerPanelController::CreateIngestManagementViews

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/CaptureManagerPanelController.h, строка 70 · prototype

```
void FCaptureManagerPanelController::CreateIngestManagementViews()
```

[Разбор связанной реализации](symbols-0855.md#sym-854962)

<a id="sym-855004"></a>

## FCaptureManagerPanelController::CreateIngestJobDetailsView

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/CaptureManagerPanelController.h, строка 71 · prototype

```
TSharedRef<IDetailsView> FCaptureManagerPanelController::CreateIngestJobDetailsView()
```

[Разбор связанной реализации](symbols-0855.md#sym-854967)

<a id="sym-855005"></a>

## FCaptureManagerPanelController::OnJobsAdded

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/CaptureManagerPanelController.h, строка 73 · prototype

```
void FCaptureManagerPanelController::OnJobsAdded(TArray<TSharedRef<UE::CaptureManager::FIngestJob>> IngestJobs)
```

[Разбор связанной реализации](symbols-0855.md#sym-854977)

<a id="sym-855006"></a>

## FCaptureManagerPanelController::OnJobsRemoved

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/CaptureManagerPanelController.h, строка 74 · prototype

```
void FCaptureManagerPanelController::OnJobsRemoved(const TArray<FGuid> JobGuids)
```

[Разбор связанной реализации](symbols-0855.md#sym-854978)

<a id="sym-855007"></a>

## FCaptureManagerPanelController::OnProcessingStateChanged

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/CaptureManagerPanelController.h, строка 75 · prototype

```
void FCaptureManagerPanelController::OnProcessingStateChanged(UE::CaptureManager::FIngestJobProcessor::EProcessingState ProcessingState)
```

[Разбор связанной реализации](symbols-0855.md#sym-854979)

<a id="sym-855008"></a>

## FCaptureManagerPanelController::OnFinishedEditingJobProperties

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/CaptureManagerPanelController.h, строка 76 · prototype

```
void FCaptureManagerPanelController::OnFinishedEditingJobProperties(const FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0855.md#sym-854982)

<a id="sym-855009"></a>

## FCaptureManagerPanelController::OnIngestJobSelectionChanged

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/CaptureManagerPanelController.h, строка 77 · prototype

```
void FCaptureManagerPanelController::OnIngestJobSelectionChanged(const TArray<FGuid> & InJobGuids)
```

[Разбор связанной реализации](symbols-0855.md#sym-854983)

<a id="sym-855010"></a>

## FIngestJobSettingsCustomization::FIngestJobSettingsCustomization

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/IngestJobSettingsCustomization.cpp, строка 10 · prototype

```
FIngestJobSettingsCustomization::FIngestJobSettingsCustomization()
```

Явное объявление · строки 10–10

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-855011"></a>

## FIngestJobSettingsCustomization::~FIngestJobSettingsCustomization

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/IngestJobSettingsCustomization.cpp, строка 11 · prototype

```
FIngestJobSettingsCustomization::~FIngestJobSettingsCustomization()
```

Явное объявление · строки 11–11

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-855012"></a>

## FIngestJobSettingsCustomization::MakeInstance

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/IngestJobSettingsCustomization.cpp, строка 13 · function

```
TSharedRef<IDetailCustomization> FIngestJobSettingsCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FIngestJobSettingsCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13–16

```
15 Возвращает MakeShareable(new FIngestJobSettingsCustomization)
```

<a id="sym-855013"></a>

## FIngestJobSettingsCustomization::CustomizeDetails

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/IngestJobSettingsCustomization.cpp, строка 18 · function

```
void FIngestJobSettingsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

AST · строки 18–37

```
20 Объявляет — TSharedRef<IPropertyHandle> PropertyHandle = DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UIngestJobSettings, UploadHostName));
21 Объявляет — IDetailPropertyRow* PropertyRow = DetailLayout.EditDefaultProperty(PropertyHandle);
22 Вызывает check(PropertyRow)
24 Если (PropertyRow)
26   Операция — PropertyRow->CustomWidget() .NameContent() [ PropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SIngestSelectableUnrealEndpoint) .PropertyHandle(PropertyHandle.ToSharedPtr()) ]
```

<a id="sym-855014"></a>

## FIngestJobSettingsCustomization::~FIngestJobSettingsCustomization

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/IngestJobSettingsCustomization.h, строка 11 · prototype

```
FIngestJobSettingsCustomization::~FIngestJobSettingsCustomization()
```

[Разбор связанной реализации](symbols-0856.md#sym-855011)

<a id="sym-855015"></a>

## FIngestJobSettingsCustomization::MakeInstance

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/IngestJobSettingsCustomization.h, строка 13 · prototype

```
TSharedRef<IDetailCustomization> FIngestJobSettingsCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0856.md#sym-855012)

<a id="sym-855016"></a>

## FIngestJobSettingsCustomization::CustomizeDetails

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/IngestJobSettingsCustomization.h, строка 15 · prototype

```
void FIngestJobSettingsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-0856.md#sym-855013)

<a id="sym-855017"></a>

## FIngestJobSettingsCustomization::FIngestJobSettingsCustomization

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/IngestJobSettingsCustomization.h, строка 18 · prototype

```
FIngestJobSettingsCustomization::FIngestJobSettingsCustomization()
```

[Разбор связанной реализации](symbols-0856.md#sym-855010)

<a id="sym-855018"></a>

## FTakeBrowserTabSummoner::FTakeBrowserTabSummoner

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/LiveLinkHubCaptureManagerMode.cpp, строка 33 · function

```
FTakeBrowserTabSummoner::FTakeBrowserTabSummoner(TSharedPtr<FLiveLinkHubApplicationBase> InHostingApp,TSharedPtr<FCaptureManagerPanelController> InPanelController)
```

AST · строки 33–41

```
34 Инициализирует — : FWorkflowTabFactory(UE::CaptureManager::TakeBrowserTabId, MoveTemp(InHostingApp)) , PanelController(MoveTemp(InPanelController))
37 Записывает в TabLabel значение LOCTEXT("TakeBrowserTabLabel", "Take Browser")
38 Записывает в TabIcon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Details")
40 Записывает в bIsSingleton значение true
```

<a id="sym-855019"></a>

## FTakeBrowserTabSummoner::CreateTabBody

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/LiveLinkHubCaptureManagerMode.cpp, строка 43 · function

```
TSharedRef<SWidget> FTakeBrowserTabSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 43–46

```
45 Возвращает PanelController->GetTakesView().ToSharedRef()
```

<a id="sym-855020"></a>

## FJobsListTabSummoner::FJobsListTabSummoner

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/LiveLinkHubCaptureManagerMode.cpp, строка 55 · function

```
FJobsListTabSummoner::FJobsListTabSummoner(TSharedPtr<FLiveLinkHubApplicationBase> InHostingApp,TSharedPtr<FCaptureManagerPanelController> InPanelController)
```

AST · строки 55–63

```
56 Инициализирует — : FWorkflowTabFactory(UE::CaptureManager::JobsListTabId, MoveTemp(InHostingApp)) , PanelController(MoveTemp(InPanelController))
59 Записывает в TabLabel значение LOCTEXT("JobsListTabLabel", "Jobs List")
60 Записывает в TabIcon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Details")
62 Записывает в bIsSingleton значение true
```

<a id="sym-855021"></a>

## FJobsListTabSummoner::~FJobsListTabSummoner

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/LiveLinkHubCaptureManagerMode.cpp, строка 65 · function

```
FJobsListTabSummoner::~FJobsListTabSummoner()
```

AST · строки 65–67

```
66 Пустое тело функции.
```

<a id="sym-855022"></a>

## FJobsListTabSummoner::CreateTabBody

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/LiveLinkHubCaptureManagerMode.cpp, строка 69 · function

```
TSharedRef<SWidget> FJobsListTabSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

Возвращает результат PanelController->GetIngestJobProcessorWidget без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–72

```
71 Возвращает PanelController->GetIngestJobProcessorWidget()
```

<a id="sym-855023"></a>

## FJobsDetailsTabSummoner::FJobsDetailsTabSummoner

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/LiveLinkHubCaptureManagerMode.cpp, строка 81 · function

```
FJobsDetailsTabSummoner::FJobsDetailsTabSummoner(TSharedPtr<FLiveLinkHubApplicationBase> InHostingApp,TSharedPtr<FCaptureManagerPanelController> InPanelController)
```

AST · строки 81–89

```
82 Инициализирует — : FWorkflowTabFactory(UE::CaptureManager::JobDetailsTabId, MoveTemp(InHostingApp)) , CaptureManagerPanelController(MoveTemp(InPanelController))
85 Записывает в TabLabel значение LOCTEXT("JobDetailsTabLabel", "Job Details")
86 Записывает в TabIcon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Details")
88 Записывает в bIsSingleton значение true
```

<a id="sym-855024"></a>

## FJobsDetailsTabSummoner::~FJobsDetailsTabSummoner

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/LiveLinkHubCaptureManagerMode.cpp, строка 91 · function

```
FJobsDetailsTabSummoner::~FJobsDetailsTabSummoner()
```

AST · строки 91–91

```
91 Пустое тело функции.
```

<a id="sym-855025"></a>

## FJobsDetailsTabSummoner::CreateTabBody

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/LiveLinkHubCaptureManagerMode.cpp, строка 93 · function

```
TSharedRef<SWidget> FJobsDetailsTabSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

Возвращает результат CaptureManagerPanelController->GetIngestJobDetailsWidget без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–96

```
95 Возвращает CaptureManagerPanelController->GetIngestJobDetailsWidget()
```

<a id="sym-855026"></a>

## FLiveLinkHubCaptureManagerMode::FLiveLinkHubCaptureManagerMode

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/LiveLinkHubCaptureManagerMode.cpp, строка 103 · function

```
FLiveLinkHubCaptureManagerMode::FLiveLinkHubCaptureManagerMode(TSharedPtr<FLiveLinkHubApplicationBase> App)
```

AST · строки 103–176

```
104 Инициализирует — : FLiveLinkHubApplicationMode("CaptureManager", LOCTEXT("CaptureManagerModeLabel", "Capture Manager"), App), UnrealEndpointManager(FModuleManager::LoadModuleChecked<FCaptureManagerUnrealEndpointModule>("CaptureManagerUnrealEndpoint").GetEndpointManager())
107 Объявляет — using namespace UE::CaptureManager;
109 Записывает в TabLayout значение FTabManager::NewLayout("LiveLinkCaptureManagerMode_v1.3")
111 Вызывает TabLayout->AddArea ( FTabManager::NewPrimaryArea() ->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewSplitter() ->SetSizeCoefficient(1.f) ->SetOrientation(Orient_Horizontal) ->Split ( FTabManager::NewSplitter() ->SetSizeCoefficient(0.25f) ->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.5f) ->AddTab(UE::LiveLinkHub::SubjectsTabId, ETabState::OpenedTab) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.5f) ->AddTab(UE::LiveLinkHub::SourceDetailsTabId, ETabState::OpenedTab) ) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.5f) ->AddTab(TakeBrowserTabId, ETabState::OpenedTab) ) ->Split ( FTabManager::NewSplitter() ->SetSizeCoefficient(0.25f) ->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.5f) ->AddTab(JobsListTabId, ETabState::OpenedTab) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.5f) ->AddTab(JobDetailsTabId, ETabState::OpenedTab) ) ) ) ->Split ( FTabManager::NewStack() ->SetHideTabWell(true) ->AddTab(UE::LiveLinkHub::PlaybackTabId, ETabState::ClosedTab) ) )
171 Записывает в CaptureManagerPanelController значение FCaptureManagerPanelController::MakeInstance()
173 Вызывает TabFactories.RegisterFactory(MakeShared<FTakeBrowserTabSummoner>(App, CaptureManagerPanelController))
174 Вызывает TabFactories.RegisterFactory(MakeShared<FJobsListTabSummoner>(App, CaptureManagerPanelController))
175 Вызывает TabFactories.RegisterFactory(MakeShared<FJobsDetailsTabSummoner>(App, CaptureManagerPanelController))
```

<a id="sym-855027"></a>

## FLiveLinkHubCaptureManagerMode::~FLiveLinkHubCaptureManagerMode

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/LiveLinkHubCaptureManagerMode.cpp, строка 178 · prototype

```
FLiveLinkHubCaptureManagerMode::~FLiveLinkHubCaptureManagerMode()
```

Явное объявление · строки 178–178

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-855028"></a>

## FLiveLinkHubCaptureManagerMode::GetStatusBarWidgets_Impl

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/LiveLinkHubCaptureManagerMode.cpp, строка 180 · function

```
TArray<TSharedRef<SWidget>> FLiveLinkHubCaptureManagerMode::GetStatusBarWidgets_Impl()
```

AST · строки 180–186

```
182 Возвращает { SNew(STextBlock) .Text(this, &FLiveLinkHubCaptureManagerMode::GetDiscoveredClientsText) }
```

<a id="sym-855029"></a>

## FLiveLinkHubCaptureManagerMode::GetDiscoveredClientsText

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/LiveLinkHubCaptureManagerMode.cpp, строка 188 · function

```
FText FLiveLinkHubCaptureManagerMode::GetDiscoveredClientsText() const
```

AST · строки 188–192

```
190 Объявляет — const int32 NumUnrealEndpoints = UnrealEndpointManager->GetNumEndpoints();
191 Возвращает FText::Format(LOCTEXT("DiscoveredClientsLabel", "Unreal Clients: {0}"), NumUnrealEndpoints)
```

<a id="sym-855030"></a>

## FLiveLinkHubCaptureManagerMode::FLiveLinkHubCaptureManagerMode

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/LiveLinkHubCaptureManagerMode.h, строка 27 · prototype

```
FLiveLinkHubCaptureManagerMode::FLiveLinkHubCaptureManagerMode(TSharedPtr<FLiveLinkHubApplicationBase> App)
```

[Разбор связанной реализации](symbols-0856.md#sym-855026)

<a id="sym-855031"></a>

## FLiveLinkHubCaptureManagerMode::~FLiveLinkHubCaptureManagerMode

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/LiveLinkHubCaptureManagerMode.h, строка 28 · prototype

```
FLiveLinkHubCaptureManagerMode::~FLiveLinkHubCaptureManagerMode()
```

[Разбор связанной реализации](symbols-0856.md#sym-855027)

<a id="sym-855032"></a>

## FLiveLinkHubCaptureManagerMode::GetModeIcon

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/LiveLinkHubCaptureManagerMode.h, строка 31 · function

```
FSlateIcon FLiveLinkHubCaptureManagerMode::GetModeIcon() const
```

AST · строки 31–34

```
33 Возвращает FSlateIcon(FCaptureManagerStyle::Get().GetStyleSetName(), TEXT("CaptureManagerIcon"))
```

<a id="sym-855033"></a>

## FLiveLinkHubCaptureManagerMode::GetStatusBarWidgets_Impl

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/LiveLinkHubCaptureManagerMode.h, строка 36 · prototype

```
TArray<TSharedRef<SWidget>> FLiveLinkHubCaptureManagerMode::GetStatusBarWidgets_Impl()
```

[Разбор связанной реализации](symbols-0856.md#sym-855028)

<a id="sym-855034"></a>

## FLiveLinkHubCaptureManagerMode::GetDiscoveredClientsText

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/LiveLinkHubCaptureManagerMode.h, строка 39 · prototype

```
FText FLiveLinkHubCaptureManagerMode::GetDiscoveredClientsText() const
```

[Разбор связанной реализации](symbols-0856.md#sym-855029)

<a id="sym-855035"></a>

## UE::CaptureManager::Private::GetFilteredJobs

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/SIngestJobProcessor.cpp, строка 40 · function

```
TArray<TSharedRef<FIngestJob>> UE::CaptureManager::Private::GetFilteredJobs(const TArray<TSharedRef<FIngestJob>> & InIngestJobs,const TArray<FGuid> & InFilteredJobGuids)
```

AST · строки 40–58

```
42 Объявляет — TArray<TSharedRef<FIngestJob>> FilteredJob;
43 Перебор — for (const TSharedRef<FIngestJob>& IngestJob : InIngestJobs)
45   Если (InFilteredJobGuids.Contains(IngestJob->GetGuid()))
47     Вызывает FilteredJob.Add(MakeShared<FIngestJob>( IngestJob->GetCaptureDeviceId(), IngestJob->GetTakeId(), IngestJob->GetTakeMetadata(), IngestJob->GetPipelineConfig(), IngestJob->GetSettings() ))
57 Возвращает FilteredJob
```

<a id="sym-855036"></a>

## UE::CaptureManager::Private::ResetJobs

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/SIngestJobProcessor.cpp, строка 60 · function

```
void UE::CaptureManager::Private::ResetJobs(TArray<TSharedRef<FIngestJob>> InIngestJobs,TSharedPtr<FIngestJobProcessor> InIngestJobProcessor)
```

AST · строки 60–91

```
62 Объявляет — TArray<FGuid> AbortedJobs;
63 Вызывает Algo::TransformIf(InIngestJobs, AbortedJobs, [](const TSharedRef<FIngestJob>& Input) -> bool { return Input->GetProcessingState().State == FIngestJob::EProcessingState::Aborted; }, [](const TSharedRef<FIngestJob>& Input) -> FGuid { return Input->GetGuid(); })
73 Если (AbortedJobs.IsEmpty())
75   Завершает вызов без значения
78 Если (!InIngestJobProcessor->RemoveJobs(AbortedJobs))
80   Вызывает UE_LOGF(LogSIngestJobProcessor, Warning, "Failed to remove some jobs from the queue")
83 Объявляет — TArray<TSharedRef<FIngestJob>> FilteredJobs = GetFilteredJobs(InIngestJobs, AbortedJobs);
85 Вызывает check(!FilteredJobs.IsEmpty())
87 Если (!InIngestJobProcessor->AddJobs(MoveTemp(FilteredJobs)))
89   Вызывает UE_LOGF(LogSIngestJobProcessor, Warning, "Failed to add some jobs to the queue")
```

<a id="sym-855037"></a>

## UE::CaptureManager::Private::ResetJobs::__anon6ad1f3b50102

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/SIngestJobProcessor.cpp, строка 65 · function

```
bool UE::CaptureManager::Private::ResetJobs::__anon6ad1f3b50102(const TSharedRef<FIngestJob>& Input)
```

Лямбда AST · строки 65–67

```
64 Захват лямбды — []
66 Возвращает Input->GetProcessingState().State == FIngestJob::EProcessingState::Aborted
```

<a id="sym-855038"></a>

## UE::CaptureManager::Private::ResetJobs::__anon6ad1f3b50202

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/SIngestJobProcessor.cpp, строка 69 · function

```
FGuid UE::CaptureManager::Private::ResetJobs::__anon6ad1f3b50202(const TSharedRef<FIngestJob>& Input)
```

Лямбда AST · строки 69–71

```
68 Захват лямбды — []
70 Возвращает Input->GetGuid()
```

<a id="sym-855039"></a>

## UE::CaptureManager::SIngestJobRow::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/SIngestJobProcessor.cpp, строка 97 · function

```
UE::CaptureManager::SIngestJobRow::SLATE_BEGIN_ARGS(SIngestJobRow)
```

AST · строки 97–97

```
97 Пустое тело функции.
```

<a id="sym-855040"></a>

## UE::CaptureManager::SIngestJobRow::SLATE_END_ARGS

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/SIngestJobProcessor.cpp, строка 98 · prototype

```
UE::CaptureManager::SIngestJobRow::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-855041"></a>

## UE::CaptureManager::SIngestJobRow::GenerateWidgetForColumn

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/SIngestJobProcessor.cpp, строка 108 · prototype

```
TSharedRef<SWidget> UE::CaptureManager::SIngestJobRow::GenerateWidgetForColumn(const FName & ColumnName)
```

[Разбор связанной реализации](symbols-0856.md#sym-855071)

<a id="sym-855042"></a>

## UE::CaptureManager::SIngestJobRow::CreateSlateNameWidget

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/SIngestJobProcessor.cpp, строка 110 · prototype

```
TSharedRef<SWidget> UE::CaptureManager::SIngestJobRow::CreateSlateNameWidget()
```

[Разбор связанной реализации](symbols-0856.md#sym-855072)

<a id="sym-855043"></a>

## UE::CaptureManager::SIngestJobRow::CreateTakeNumberWidget

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/SIngestJobProcessor.cpp, строка 111 · prototype

```
TSharedRef<SWidget> UE::CaptureManager::SIngestJobRow::CreateTakeNumberWidget()
```

[Разбор связанной реализации](symbols-0856.md#sym-855073)

<a id="sym-855044"></a>

## UE::CaptureManager::SIngestJobRow::CreateProgressWidget

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/SIngestJobProcessor.cpp, строка 112 · prototype

```
TSharedRef<SWidget> UE::CaptureManager::SIngestJobRow::CreateProgressWidget()
```

[Разбор связанной реализации](symbols-0856.md#sym-855074)

<a id="sym-855045"></a>

## UE::CaptureManager::SIngestJobRow::CreateStatusWidget

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/SIngestJobProcessor.cpp, строка 113 · prototype

```
TSharedRef<SWidget> UE::CaptureManager::SIngestJobRow::CreateStatusWidget()
```

[Разбор связанной реализации](symbols-0856.md#sym-855077)

<a id="sym-855046"></a>

## UE::CaptureManager::SIngestJobRow::CreateActionWidget

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/SIngestJobProcessor.cpp, строка 114 · prototype

```
TSharedRef<SWidget> UE::CaptureManager::SIngestJobRow::CreateActionWidget()
```

[Разбор связанной реализации](symbols-0856.md#sym-855078)

<a id="sym-855047"></a>

## UE::CaptureManager::SIngestJobRow::RetryButtonClicked

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/SIngestJobProcessor.cpp, строка 116 · prototype

```
FReply UE::CaptureManager::SIngestJobRow::RetryButtonClicked()
```

[Разбор связанной реализации](symbols-0856.md#sym-855079)

<a id="sym-855048"></a>

## UE::CaptureManager::SIngestJobProcessor::Construct

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/SIngestJobProcessor.cpp, строка 122 · function

```
void UE::CaptureManager::SIngestJobProcessor::Construct(const FArguments & Args)
```

AST · строки 122–258

```
124 Записывает в IngestJobProcessor значение UE::CaptureManager::FIngestJobProcessor::MakeInstance(Args._NumExecutors)
126 Вызывает IngestJobProcessor->OnJobsAdded().BindRaw(this, &SIngestJobProcessor::HandleJobsAdded)
127 Вызывает IngestJobProcessor->OnJobsRemoved().BindRaw(this, &SIngestJobProcessor::HandleJobsRemoved)
128 Вызывает IngestJobProcessor->OnJobProcessingStateChanged().BindRaw(this, &SIngestJobProcessor::HandleJobProcessingStateChanged)
129 Вызывает IngestJobProcessor->OnProcessingStateChanged().BindRaw(this, &SIngestJobProcessor::HandleProcessingStateChanged)
131 Записывает в IngestJobsView значение SNew(SListView<TSharedRef<FIngestJob>>) .ListItemsSource(&IngestJobs) .OnGenerateRow(this, &SIngestJobProcessor::OnGenerateWidgetForList) .SelectionMode(ESelectionMode::Multi) .OnSelectionChanged(this, &SIngestJobProcessor::HandleSelectionChanged) .HeaderRow ( SNew(SHeaderRow) + SHeaderRow::Column(SlateHeaderId) .VAlignCell(VAlign_Center) .HAlignCell(HAlign_Left) .FillWidth(0.4) [ SNew(STextBlock) .Text(SlateText) ] + SHeaderRow::Column(TakeHeaderId) .FillWidth(0.1) .VAlignCell(VAlign_Center) .HAlignCell(HAlign_Right) [ SNew(STextBlock) .Text(TakeText) ] + SHeaderRow::Column(ProgressHeaderId) .VAlignCell(VAlign_Center) .FillWidth(0.25) [ SNew(STextBlock) .Text(ProgressText) ] + SHeaderRow::Column(StatusHeaderId) .FillWidth(0.15) .VAlignCell(VAlign_Center) .HAlignCell(HAlign_Center) [ SNew(STextBlock) .Text(StatusText) ] + SHeaderRow::Column(ActionHeaderId) .FillWidth(0.1) .VAlignCell(VAlign_Center) .HAlignCell(HAlign_Center) [ SNew(STextBlock) ] )
179 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(2.0f) [ IngestJobsView.ToSharedRef() ] + SVerticalBox::Slot() .Padding(2.0f) .AutoHeight() .VAlign(EVerticalAlignment::VAlign_Bottom) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) [ SNew(SButton) .IsEnabled_Raw(this, &SIngestJobProcessor::ClearButtonIsEnabled) .Text(ClearText) .OnClicked_Raw(this, &SIngestJobProcessor::OnClearButtonClicked) ] + SHorizontalBox::Slot() .HAlign(HAlign_Right) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .IsEnabled_Raw(this, &SIngestJobProcessor::StartButtonIsEnabled) .Text(StartText) .ToolTipText_Lambda([] { #if !PLATFORM_WINDOWS if (!SIngestJobProcessor::IsThirdPartyEncoderConfigured()) { return LOCTEXT("StartButton_DisabledTooltip", "Cannot start until Third Party Encoder is configured"); } #endif return LOCTEXT("StartButton_Tooltip", "Start ingest of the queued jobs."); }) .OnClicked_Raw(this, &SIngestJobProcessor::OnStartButtonClicked) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .IsEnabled_Raw(this, &SIngestJobProcessor::StopButtonIsEnabled) .Text(StopText) .OnClicked_Raw(this, &SIngestJobProcessor::OnStopButtonClicked) ] ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(2.0f, 4.0f) [ SNew(SWarningOrErrorBox) .Visibility(this, &SIngestJobProcessor::GetThirdPartyEncoderWarningVisibility) .MessageStyle(EMessageStyle::Warning) .Message(LOCTEXT("ThirdPartyEncoderNotConfigured", "Third Party Encoder is required to start processing")) [ SNew(SButton) .TextStyle(FAppStyle::Get(), "DialogButtonText") .Text(LOCTEXT("ConfigureThirdPartyEncoderButton", "Configure")) .OnClicked_Lambda([] { FModuleManager::LoadModuleChecked<ISettingsModule>("Settings") .ShowViewer("Project", "Plugins", "Capture Manager"); return FReply::Handled(); }) ] ] ]
```

<a id="sym-855049"></a>

## UE::CaptureManager::SIngestJobProcessor::Construct::__anon6ad1f3b50302

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/SIngestJobProcessor.cpp, строка 212 · function

```
UE::CaptureManager::SIngestJobProcessor::Construct::__anon6ad1f3b50302
```

Лямбда AST · строки 212–221

```
211 Захват лямбды — []
213 Ветка препроцессора — #if !PLATFORM_WINDOWS
214   Если (!SIngestJobProcessor::IsThirdPartyEncoderConfigured())
216     Возвращает LOCTEXT("StartButton_DisabledTooltip", "Cannot start until Third Party Encoder is configured")
220 Возвращает LOCTEXT("StartButton_Tooltip", "Start ingest of the queued jobs.")
```

<a id="sym-855050"></a>

## UE::CaptureManager::SIngestJobProcessor::Construct::__anon6ad1f3b50402

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/SIngestJobProcessor.cpp, строка 250 · function

```
UE::CaptureManager::SIngestJobProcessor::Construct::__anon6ad1f3b50402
```

Лямбда AST · строки 250–254

```
249 Захват лямбды — []
251 Вызывает FModuleManager::LoadModuleChecked<ISettingsModule>("Settings") .ShowViewer("Project", "Plugins", "Capture Manager")
253 Возвращает FReply::Handled()
```

<a id="sym-855051"></a>

## UE::CaptureManager::SIngestJobProcessor::OnGenerateWidgetForList

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/SIngestJobProcessor.cpp, строка 260 · function

```
TSharedRef<ITableRow> UE::CaptureManager::SIngestJobProcessor::OnGenerateWidgetForList(TSharedRef<FIngestJob> InIngestJob,const TSharedRef<STableViewBase> & InOwnerTable)
```

AST · строки 260–263

```
262 Возвращает SNew(SIngestJobRow, InOwnerTable, MoveTemp(InIngestJob), IngestJobProcessor.ToSharedRef())
```

<a id="sym-855052"></a>

## UE::CaptureManager::SIngestJobProcessor::OnSelectionChanged

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/SIngestJobProcessor.cpp, строка 265 · function

```
SIngestJobProcessor::FSelectionChanged & UE::CaptureManager::SIngestJobProcessor::OnSelectionChanged()
```

Границы Ctags · строки 265–268

```
267 Возвращает SelectionChanged
```

<a id="sym-855053"></a>

## UE::CaptureManager::SIngestJobProcessor::HandleJobsAdded

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/SIngestJobProcessor.cpp, строка 270 · function

```
void UE::CaptureManager::SIngestJobProcessor::HandleJobsAdded(TArray<TSharedRef<FIngestJob>> InIngestJobs)
```

AST · строки 270–290

```
273 Объявляет — FScopeLock Lock(&CriticalSection);
275 Перебор — for (const TSharedRef<FIngestJob>& IngestJob : InIngestJobs)
277   Вызывает IngestJobs.Emplace(IngestJob)
281 Вызывает AsyncTask( ENamedThreads::GameThread, [View = IngestJobsView]() { View->RebuildList(); } )
289 Вызывает JobsAdded.ExecuteIfBound(InIngestJobs)
```

<a id="sym-855054"></a>

## UE::CaptureManager::SIngestJobProcessor::HandleJobsAdded::__anon6ad1f3b50502

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/SIngestJobProcessor.cpp, строка 284 · function

```
UE::CaptureManager::SIngestJobProcessor::HandleJobsAdded::__anon6ad1f3b50502()
```

Лямбда AST · строки 284–286

```
283 Захват лямбды — [View = IngestJobsView]
285 Вызывает View->RebuildList()
```

<a id="sym-855055"></a>

## UE::CaptureManager::SIngestJobProcessor::HandleJobsRemoved

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/SIngestJobProcessor.cpp, строка 292 · function

```
void UE::CaptureManager::SIngestJobProcessor::HandleJobsRemoved(const TArray<FGuid> RemovedGuids)
```

AST · строки 292–314

```
295 Объявляет — FScopeLock Lock(&CriticalSection);
297 Вызывает IngestJobs.RemoveAll( [&RemovedGuids](const TSharedRef<FIngestJob>& Job) { return RemovedGuids.Contains(Job->GetGuid()); } )
305 Вызывает AsyncTask( ENamedThreads::GameThread, [View = IngestJobsView]() { View->RebuildList(); } )
313 Вызывает JobsRemoved.ExecuteIfBound(RemovedGuids)
```

<a id="sym-855056"></a>

## UE::CaptureManager::SIngestJobProcessor::HandleJobsRemoved::__anon6ad1f3b50602

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/SIngestJobProcessor.cpp, строка 299 · function

```
UE::CaptureManager::SIngestJobProcessor::HandleJobsRemoved::__anon6ad1f3b50602(const TSharedRef<FIngestJob>& Job)
```

Лямбда AST · строки 299–301

```
298 Захват лямбды — [&RemovedGuids]
300 Возвращает RemovedGuids.Contains(Job->GetGuid())
```

<a id="sym-855057"></a>

## UE::CaptureManager::SIngestJobProcessor::HandleJobsRemoved::__anon6ad1f3b50702

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/SIngestJobProcessor.cpp, строка 308 · function

```
UE::CaptureManager::SIngestJobProcessor::HandleJobsRemoved::__anon6ad1f3b50702()
```

Лямбда AST · строки 308–310

```
307 Захват лямбды — [View = IngestJobsView]
309 Вызывает View->RebuildList()
```

<a id="sym-855058"></a>

## UE::CaptureManager::SIngestJobProcessor::HandleJobProcessingStateChanged

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/SIngestJobProcessor.cpp, строка 316 · function

```
void UE::CaptureManager::SIngestJobProcessor::HandleJobProcessingStateChanged(const FGuid JobGuid,FIngestJob::EProcessingState ProcessingState)
```

AST · строки 316–330

```
321 Вызывает AsyncTask( ENamedThreads::GameThread, [View = IngestJobsView]() { View->RebuildList(); } )
329 Вызывает JobProcessingStateChanged.ExecuteIfBound(JobGuid, ProcessingState)
```

<a id="sym-855059"></a>

## UE::CaptureManager::SIngestJobProcessor::HandleJobProcessingStateChanged::__anon6ad1f3b50802

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/SIngestJobProcessor.cpp, строка 324 · function

```
UE::CaptureManager::SIngestJobProcessor::HandleJobProcessingStateChanged::__anon6ad1f3b50802()
```

Лямбда AST · строки 324–326

```
323 Захват лямбды — [View = IngestJobsView]
325 Вызывает View->RebuildList()
```

<a id="sym-855060"></a>

## UE::CaptureManager::SIngestJobProcessor::HandleProcessingStateChanged

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/SIngestJobProcessor.cpp, строка 332 · function

```
void UE::CaptureManager::SIngestJobProcessor::HandleProcessingStateChanged(FIngestJobProcessor::EProcessingState ProcessingState)
```

Передаёт управление ProcessingStateChanged.ExecuteIfBound с аргументами ProcessingState. Сам вызов записан как отдельная инструкция.

AST · строки 332–335

```
334 Вызывает ProcessingStateChanged.ExecuteIfBound(ProcessingState)
```

<a id="sym-855061"></a>

## UE::CaptureManager::SIngestJobProcessor::HandleSelectionChanged

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/SIngestJobProcessor.cpp, строка 337 · function

```
void UE::CaptureManager::SIngestJobProcessor::HandleSelectionChanged(TSharedPtr<FIngestJob> InJobEntry,ESelectInfo::Type InSelectInfo)
```

AST · строки 337–353

```
342 Объявляет — TArray<TSharedRef<FIngestJob>> SelectedJobs = IngestJobsView->GetSelectedItems();
344 Объявляет — TArray<FGuid> SelectedJobGuids;
345 Вызывает SelectedJobGuids.Reserve(SelectedJobs.Num())
347 Перебор — for (const TSharedRef<FIngestJob>& SelectedJob : SelectedJobs)
349   Вызывает SelectedJobGuids.Emplace(SelectedJob->GetGuid())
352 Вызывает SelectionChanged.ExecuteIfBound(SelectedJobGuids)
```

<a id="sym-855062"></a>

## UE::CaptureManager::SIngestJobProcessor::ClearButtonIsEnabled

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/SIngestJobProcessor.cpp, строка 355 · function

```
bool UE::CaptureManager::SIngestJobProcessor::ClearButtonIsEnabled() const
```

AST · строки 355–358

```
357 Возвращает !IngestJobProcessor->IsProcessing()
```

<a id="sym-855063"></a>

## UE::CaptureManager::SIngestJobProcessor::OnClearButtonClicked

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/SIngestJobProcessor.cpp, строка 360 · function

```
FReply UE::CaptureManager::SIngestJobProcessor::OnClearButtonClicked()
```

AST · строки 360–368

```
362 Если (!IngestJobProcessor->IsProcessing())
364   Вызывает IngestJobProcessor->RemoveAllJobs()
367 Возвращает FReply::Handled()
```

<a id="sym-855064"></a>

## UE::CaptureManager::SIngestJobProcessor::StartButtonIsEnabled

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/SIngestJobProcessor.cpp, строка 370 · function

```
bool UE::CaptureManager::SIngestJobProcessor::StartButtonIsEnabled() const
```

AST · строки 370–383

```
372 Если (IngestJobProcessor->IsProcessing())
374   Возвращает false
376 Ветка препроцессора — #if !PLATFORM_WINDOWS
377   Если (!IsThirdPartyEncoderConfigured())
379     Возвращает false
382 Возвращает true
```

<a id="sym-855065"></a>

## UE::CaptureManager::SIngestJobProcessor::IsThirdPartyEncoderConfigured

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/SIngestJobProcessor.cpp, строка 385 · function

```
bool UE::CaptureManager::SIngestJobProcessor::IsThirdPartyEncoderConfigured()
```

AST · строки 385–389

```
387 Объявляет — const UCaptureManagerSettings* Settings = GetDefault<UCaptureManagerSettings>();
388 Возвращает Settings->bEnableThirdPartyEncoder && !Settings->ThirdPartyEncoder.FilePath.IsEmpty()
```

<a id="sym-855066"></a>

## UE::CaptureManager::SIngestJobProcessor::GetThirdPartyEncoderWarningVisibility

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/SIngestJobProcessor.cpp, строка 391 · function

```
EVisibility UE::CaptureManager::SIngestJobProcessor::GetThirdPartyEncoderWarningVisibility() const
```

AST · строки 391–398

```
393 Ветка препроцессора — #if PLATFORM_WINDOWS
394   Возвращает EVisibility::Collapsed
395   Ветка препроцессора — #else
396     Возвращает IsThirdPartyEncoderConfigured() ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-855067"></a>

## UE::CaptureManager::SIngestJobProcessor::OnStartButtonClicked

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/SIngestJobProcessor.cpp, строка 400 · function

```
FReply UE::CaptureManager::SIngestJobProcessor::OnStartButtonClicked()
```

AST · строки 400–416

```
402 Объявляет — FScopeLock Lock(&CriticalSection);
404 Вызывает Private::ResetJobs(IngestJobs, IngestJobProcessor)
406 Объявляет — bool bShouldStartProcessing = !IngestJobs.IsEmpty();
408 Вызывает Lock.Unlock()
410 Если (bShouldStartProcessing)
412   Вызывает IngestJobProcessor->StartProcessing()
415 Возвращает FReply::Handled()
```

<a id="sym-855068"></a>

## UE::CaptureManager::SIngestJobProcessor::StopButtonIsEnabled

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/SIngestJobProcessor.cpp, строка 418 · function

```
bool UE::CaptureManager::SIngestJobProcessor::StopButtonIsEnabled() const
```

AST · строки 418–421

```
420 Возвращает IngestJobProcessor->IsProcessing() && !IngestJobProcessor->IsStopping()
```

<a id="sym-855069"></a>

## UE::CaptureManager::SIngestJobProcessor::OnStopButtonClicked

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/SIngestJobProcessor.cpp, строка 423 · function

```
FReply UE::CaptureManager::SIngestJobProcessor::OnStopButtonClicked()
```

AST · строки 423–427

```
425 Вызывает IngestJobProcessor->StopProcessing()
426 Возвращает FReply::Handled()
```

<a id="sym-855070"></a>

## UE::CaptureManager::SIngestJobRow::Construct

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/SIngestJobProcessor.cpp, строка 429 · function

```
void UE::CaptureManager::SIngestJobRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & OwnerTable,TSharedRef<FIngestJob> InIngestJob,TSharedRef<FIngestJobProcessor> InIngestJobProcessor)
```

AST · строки 429–441

```
436 Записывает в IngestJob значение InIngestJob.ToSharedPtr()
437 Записывает в IngestJobProcessor значение InIngestJobProcessor.ToSharedPtr()
439 Объявляет — FSuperRowType::FArguments SuperArgs = FSuperRowType::FArguments();
440 Вызывает FSuperRowType::Construct(SuperArgs, OwnerTable)
```

<a id="sym-855071"></a>

## UE::CaptureManager::SIngestJobRow::GenerateWidgetForColumn

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/SIngestJobProcessor.cpp, строка 443 · function

```
TSharedRef<SWidget> UE::CaptureManager::SIngestJobRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 443–471

```
445 Если (ColumnName == SlateHeaderId)
447   Возвращает CreateSlateNameWidget()
450 Если (ColumnName == TakeHeaderId)
452   Возвращает CreateTakeNumberWidget()
455 Если (ColumnName == ProgressHeaderId)
457   Возвращает CreateProgressWidget()
460 Если (ColumnName == StatusHeaderId)
462   Возвращает CreateStatusWidget()
465 Если (ColumnName == ActionHeaderId)
467   Возвращает CreateActionWidget()
470 Возвращает SNullWidget::NullWidget
```

<a id="sym-855072"></a>

## UE::CaptureManager::SIngestJobRow::CreateSlateNameWidget

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/SIngestJobProcessor.cpp, строка 473 · function

```
TSharedRef<SWidget> UE::CaptureManager::SIngestJobRow::CreateSlateNameWidget()
```

AST · строки 473–480

```
475 Возвращает SNew(SBox) .Padding(2.0f) [ SNew(STextBlock).Text(FText::FromString(IngestJob->GetTakeMetadata().Slate)) ]
```

<a id="sym-855073"></a>

## UE::CaptureManager::SIngestJobRow::CreateTakeNumberWidget

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/SIngestJobProcessor.cpp, строка 482 · function

```
TSharedRef<SWidget> UE::CaptureManager::SIngestJobRow::CreateTakeNumberWidget()
```

AST · строки 482–490

```
484 Возвращает SNew(SBox) .Padding(2.0f) [ SNew(STextBlock) .Text(FText::FromString(FString::FromInt(IngestJob->GetTakeMetadata().TakeNumber))) ]
```

<a id="sym-855074"></a>

## UE::CaptureManager::SIngestJobRow::CreateProgressWidget

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/SIngestJobProcessor.cpp, строка 492 · function

```
TSharedRef<SWidget> UE::CaptureManager::SIngestJobRow::CreateProgressWidget()
```

AST · строки 492–531

```
494 Возвращает SNew(SBox) .Padding(2.0f, 5.0f) [ SNew(SOverlay) + SOverlay::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Fill) [ SNew(SProgressBar) .BarFillType(EProgressBarFillType::LeftToRight) .Percent_Lambda( [this]() { return IngestJob->GetProgress(); } ) ] // Downloading/ingesting caption + SOverlay::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Fill) [ SNew(STextBlock) .Margin(FMargin(0, 0)) .OverflowPolicy(ETextOverflowPolicy::Ellipsis) .TextStyle(FAppStyle::Get(), "ButtonText") .Justification(ETextJustify::Center) .Font(FAppStyle::Get().GetFontStyle("SmallFont")) .ColorAndOpacity(FSlateColor(FLinearColor::White)) .Text_Lambda( [this]() { return FText::FromString(FString::Printf(TEXT("%.1f %%"), 100. * IngestJob->GetProgress())); } ) ] ]
```

<a id="sym-855075"></a>

## UE::CaptureManager::SIngestJobRow::CreateProgressWidget::__anon6ad1f3b50902

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/SIngestJobProcessor.cpp, строка 506 · function

```
UE::CaptureManager::SIngestJobRow::CreateProgressWidget::__anon6ad1f3b50902()
```

Лямбда AST · строки 506–508

```
505 Захват лямбды — [this]
507 Возвращает IngestJob->GetProgress()
```

<a id="sym-855076"></a>

## UE::CaptureManager::SIngestJobRow::CreateProgressWidget::__anon6ad1f3b50a02

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/SIngestJobProcessor.cpp, строка 525 · function

```
UE::CaptureManager::SIngestJobRow::CreateProgressWidget::__anon6ad1f3b50a02()
```

Лямбда AST · строки 525–527

```
524 Захват лямбды — [this]
526 Возвращает FText::FromString(FString::Printf(TEXT("%.1f %%"), 100. * IngestJob->GetProgress()))
```

<a id="sym-855077"></a>

## UE::CaptureManager::SIngestJobRow::CreateStatusWidget

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/SIngestJobProcessor.cpp, строка 533 · function

```
TSharedRef<SWidget> UE::CaptureManager::SIngestJobRow::CreateStatusWidget()
```

AST · строки 533–574

```
535 Объявляет — TSharedPtr<SWidget> StateWidget;
537 Объявляет — FIngestJob::EProcessingState State = IngestJob->GetProcessingState().State;
538 Выбор ветви — switch (State)
540   Ветка FIngestJob::EProcessingState::Running
541     Записывает в StateWidget значение SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.ArrowRight")) .ColorAndOpacity(FStyleColors::Success) .ToolTipText(IngestJob->GetProcessingState().Message)
545     Выходит из ближайшего цикла или switch — break;
547   Ветка FIngestJob::EProcessingState::Complete
548     Записывает в StateWidget значение SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Success")) .ColorAndOpacity(FStyleColors::Success) .ToolTipText(IngestJob->GetProcessingState().Message)
552     Выходит из ближайшего цикла или switch — break;
554   Ветка FIngestJob::EProcessingState::Aborted
555     Записывает в StateWidget значение SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Alert")) .ColorAndOpacity(FStyleColors::Error) .ToolTipText(IngestJob->GetProcessingState().Message)
559     Выходит из ближайшего цикла или switch — break;
561   Ветка default
562     Записывает в StateWidget значение SNullWidget::NullWidget
563     Выходит из ближайшего цикла или switch — break;
567 Возвращает SNew(SScaleBox) .Stretch(EStretch::ScaleToFit) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ StateWidget.ToSharedRef() ]
```

<a id="sym-855078"></a>

## UE::CaptureManager::SIngestJobRow::CreateActionWidget

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/SIngestJobProcessor.cpp, строка 576 · function

```
TSharedRef<SWidget> UE::CaptureManager::SIngestJobRow::CreateActionWidget()
```

AST · строки 576–595

```
578 Если (IngestJob->GetProcessingState().State == FIngestJob::EProcessingState::Aborted)
580   Возвращает SNew(SScaleBox) .Stretch(EStretch::ScaleToFit) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SButton) .OnClicked(this, &SIngestJobRow::RetryButtonClicked) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Refresh")) ] ]
594 Возвращает SNullWidget::NullWidget
```

<a id="sym-855079"></a>

## UE::CaptureManager::SIngestJobRow::RetryButtonClicked

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/SIngestJobProcessor.cpp, строка 597 · function

```
FReply UE::CaptureManager::SIngestJobRow::RetryButtonClicked()
```

AST · строки 597–602

```
599 Вызывает Private::ResetJobs({ IngestJob.ToSharedRef()}, IngestJobProcessor)
601 Возвращает FReply::Handled()
```

<a id="sym-855080"></a>

## UE::CaptureManager::SIngestJobProcessor::OnJobsAdded

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/SIngestJobProcessor.cpp, строка 604 · function

```
SIngestJobProcessor::FJobsAdded & UE::CaptureManager::SIngestJobProcessor::OnJobsAdded()
```

Границы Ctags · строки 604–607

```
606 Возвращает JobsAdded
```

<a id="sym-855081"></a>

## UE::CaptureManager::SIngestJobProcessor::OnJobsRemoved

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/SIngestJobProcessor.cpp, строка 609 · function

```
SIngestJobProcessor::FJobsRemoved & UE::CaptureManager::SIngestJobProcessor::OnJobsRemoved()
```

Границы Ctags · строки 609–612

```
611 Возвращает JobsRemoved
```

<a id="sym-855082"></a>

## UE::CaptureManager::SIngestJobProcessor::OnJobProcessingStateChanged

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/SIngestJobProcessor.cpp, строка 614 · function

```
SIngestJobProcessor::FJobProcessingStateChanged & UE::CaptureManager::SIngestJobProcessor::OnJobProcessingStateChanged()
```

Границы Ctags · строки 614–617

```
616 Возвращает JobProcessingStateChanged
```

<a id="sym-855083"></a>

## UE::CaptureManager::SIngestJobProcessor::OnProcessingStateChanged

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/SIngestJobProcessor.cpp, строка 619 · function

```
SIngestJobProcessor::FProcessingStateChanged & UE::CaptureManager::SIngestJobProcessor::OnProcessingStateChanged()
```

Границы Ctags · строки 619–622

```
621 Возвращает ProcessingStateChanged
```

<a id="sym-855084"></a>

## UE::CaptureManager::SIngestJobProcessor::IsProcessing

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/SIngestJobProcessor.cpp, строка 624 · function

```
bool UE::CaptureManager::SIngestJobProcessor::IsProcessing() const
```

Возвращает результат IngestJobProcessor->IsProcessing без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 624–627

```
626 Возвращает IngestJobProcessor->IsProcessing()
```

<a id="sym-855085"></a>

## UE::CaptureManager::SIngestJobProcessor::AddJobs

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/SIngestJobProcessor.cpp, строка 629 · function

```
int32 UE::CaptureManager::SIngestJobProcessor::AddJobs(TArray<TSharedRef<FIngestJob>> Jobs)
```

AST · строки 629–632

```
631 Возвращает IngestJobProcessor->AddJobs(MoveTemp(Jobs))
```

<a id="sym-855086"></a>

## UE::CaptureManager::SIngestJobProcessor::SetJobSettings

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/SIngestJobProcessor.cpp, строка 634 · function

```
bool UE::CaptureManager::SIngestJobProcessor::SetJobSettings(const FGuid & JobGuid,FIngestJob::FSettings JobSettings)
```

AST · строки 634–637

```
636 Возвращает IngestJobProcessor->SetJobSettings(JobGuid, MoveTemp(JobSettings))
```

<a id="sym-855087"></a>

## UE::CaptureManager::SIngestJobProcessor::CountQueuedDeviceJobs

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/SIngestJobProcessor.cpp, строка 639 · function

```
uint32 UE::CaptureManager::SIngestJobProcessor::CountQueuedDeviceJobs(const FGuid InDeviceId,const uint32 InJobsToCountFlags)
```

Возвращает результат IngestJobProcessor->CountQueuedDeviceJobs с аргументами InDeviceId, InJobsToCountFlags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 639–642

```
641 Возвращает IngestJobProcessor->CountQueuedDeviceJobs(InDeviceId, InJobsToCountFlags)
```

<a id="sym-855088"></a>

## UE::CaptureManager::SIngestJobProcessor::RemoveJobsForDevice

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/SIngestJobProcessor.cpp, строка 644 · function

```
int32 UE::CaptureManager::SIngestJobProcessor::RemoveJobsForDevice(const FGuid InDeviceId)
```

Возвращает результат IngestJobProcessor->RemoveJobsForDevice с аргументами InDeviceId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 644–647

```
646 Возвращает IngestJobProcessor->RemoveJobsForDevice(InDeviceId)
```

<a id="sym-855089"></a>

## UE::CaptureManager::SIngestJobProcessor::Stop

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/SIngestJobProcessor.cpp, строка 649 · function

```
void UE::CaptureManager::SIngestJobProcessor::Stop(const FGuid InDeviceId)
```

Передаёт управление IngestJobProcessor->StopProcessingForDevice с аргументами InDeviceId. Сам вызов записан как отдельная инструкция.

AST · строки 649–652

```
651 Вызывает IngestJobProcessor->StopProcessingForDevice(InDeviceId)
```

<a id="sym-855090"></a>

## UE::CaptureManager::SIngestJobProcessor::DECLARE_DELEGATE_OneParam

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/SIngestJobProcessor.h, строка 18 · prototype

```
UE::CaptureManager::SIngestJobProcessor::DECLARE_DELEGATE_OneParam(FSelectionChanged,const TArray<FGuid> &)
```

Явное объявление · строки 18–18

```
Объявляет одноадресный делегат. Аргументы объявления — (FSelectionChanged,const TArray<FGuid> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-855091"></a>

## UE::CaptureManager::SIngestJobProcessor::DECLARE_DELEGATE_OneParam

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/SIngestJobProcessor.h, строка 19 · prototype

```
UE::CaptureManager::SIngestJobProcessor::DECLARE_DELEGATE_OneParam(FJobsAdded,TArray<TSharedRef<FIngestJob>>)
```

Явное объявление · строки 19–19

```
Объявляет одноадресный делегат. Аргументы объявления — (FJobsAdded,TArray<TSharedRef<FIngestJob>>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-855092"></a>

## UE::CaptureManager::SIngestJobProcessor::DECLARE_DELEGATE_OneParam

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/SIngestJobProcessor.h, строка 20 · prototype

```
UE::CaptureManager::SIngestJobProcessor::DECLARE_DELEGATE_OneParam(FJobsRemoved,TArray<FGuid>)
```

Явное объявление · строки 20–20

```
Объявляет одноадресный делегат. Аргументы объявления — (FJobsRemoved,TArray<FGuid>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-855093"></a>

## UE::CaptureManager::SIngestJobProcessor::DECLARE_DELEGATE_TwoParams

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/SIngestJobProcessor.h, строка 21 · prototype

```
UE::CaptureManager::SIngestJobProcessor::DECLARE_DELEGATE_TwoParams(FJobProcessingStateChanged,FGuid,FIngestJob::EProcessingState)
```

Явное объявление · строки 21–21

```
Объявляет одноадресный делегат. Аргументы объявления — (FJobProcessingStateChanged,FGuid,FIngestJob::EProcessingState). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-855094"></a>

## UE::CaptureManager::SIngestJobProcessor::DECLARE_DELEGATE_OneParam

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/SIngestJobProcessor.h, строка 22 · prototype

```
UE::CaptureManager::SIngestJobProcessor::DECLARE_DELEGATE_OneParam(FProcessingStateChanged,FIngestJobProcessor::EProcessingState)
```

Явное объявление · строки 22–22

```
Объявляет одноадресный делегат. Аргументы объявления — (FProcessingStateChanged,FIngestJobProcessor::EProcessingState). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-855095"></a>

## UE::CaptureManager::SIngestJobProcessor::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/SIngestJobProcessor.h, строка 24 · function

```
UE::CaptureManager::SIngestJobProcessor::SLATE_BEGIN_ARGS(SIngestJobProcessor)
```

AST · строки 24–24

```
24 Пустое тело функции.
```

<a id="sym-855096"></a>

## UE::CaptureManager::SIngestJobProcessor::SLATE_ARGUMENT_DEFAULT

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/SIngestJobProcessor.h, строка 25 · function

```
UE::CaptureManager::SIngestJobProcessor::SLATE_ARGUMENT_DEFAULT(int32,NumExecutors)
```

AST с фрагментами · строки 25–25

```
25 Фрагмент с неоднозначным синтаксисом — 1
```

<a id="sym-855097"></a>

## UE::CaptureManager::SIngestJobProcessor::SLATE_END_ARGS

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/SIngestJobProcessor.h, строка 26 · prototype

```
UE::CaptureManager::SIngestJobProcessor::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-855098"></a>

## UE::CaptureManager::SIngestJobProcessor::IsProcessing

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/SIngestJobProcessor.h, строка 30 · prototype

```
bool UE::CaptureManager::SIngestJobProcessor::IsProcessing() const
```

[Разбор связанной реализации](symbols-0856.md#sym-855084)

<a id="sym-855099"></a>

## UE::CaptureManager::SIngestJobProcessor::AddJobs

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/SIngestJobProcessor.h, строка 31 · prototype

```
int32 UE::CaptureManager::SIngestJobProcessor::AddJobs(TArray<TSharedRef<FIngestJob>> Jobs)
```

[Разбор связанной реализации](symbols-0856.md#sym-855085)

<a id="sym-855100"></a>

## UE::CaptureManager::SIngestJobProcessor::SetJobSettings

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/SIngestJobProcessor.h, строка 32 · prototype

```
bool UE::CaptureManager::SIngestJobProcessor::SetJobSettings(const FGuid & JobGuid,FIngestJob::FSettings JobSettings)
```

[Разбор связанной реализации](symbols-0856.md#sym-855086)

<a id="sym-855101"></a>

## UE::CaptureManager::SIngestJobProcessor::CountQueuedDeviceJobs

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/SIngestJobProcessor.h, строка 33 · prototype

```
uint32 UE::CaptureManager::SIngestJobProcessor::CountQueuedDeviceJobs(const FGuid InDeviceId,const uint32 InJobsToCountFlags)
```

[Разбор связанной реализации](symbols-0856.md#sym-855087)

<a id="sym-855102"></a>

## UE::CaptureManager::SIngestJobProcessor::RemoveJobsForDevice

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/SIngestJobProcessor.h, строка 34 · prototype

```
int32 UE::CaptureManager::SIngestJobProcessor::RemoveJobsForDevice(const FGuid InDeviceId)
```

[Разбор связанной реализации](symbols-0856.md#sym-855088)

<a id="sym-855103"></a>

## UE::CaptureManager::SIngestJobProcessor::Stop

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/SIngestJobProcessor.h, строка 35 · prototype

```
void UE::CaptureManager::SIngestJobProcessor::Stop(const FGuid InDeviceId)
```

[Разбор связанной реализации](symbols-0856.md#sym-855089)

<a id="sym-855104"></a>

## UE::CaptureManager::SIngestJobProcessor::OnSelectionChanged

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/SIngestJobProcessor.h, строка 37 · prototype

```
FSelectionChanged & UE::CaptureManager::SIngestJobProcessor::OnSelectionChanged()
```

[Разбор связанной реализации](symbols-0856.md#sym-855052)

<a id="sym-855105"></a>

## UE::CaptureManager::SIngestJobProcessor::OnJobsAdded

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/SIngestJobProcessor.h, строка 38 · prototype

```
FJobsAdded & UE::CaptureManager::SIngestJobProcessor::OnJobsAdded()
```

[Разбор связанной реализации](symbols-0856.md#sym-855080)

<a id="sym-855106"></a>

## UE::CaptureManager::SIngestJobProcessor::OnJobsRemoved

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/SIngestJobProcessor.h, строка 39 · prototype

```
FJobsRemoved & UE::CaptureManager::SIngestJobProcessor::OnJobsRemoved()
```

[Разбор связанной реализации](symbols-0856.md#sym-855081)

<a id="sym-855107"></a>

## UE::CaptureManager::SIngestJobProcessor::OnJobProcessingStateChanged

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/SIngestJobProcessor.h, строка 40 · prototype

```
FJobProcessingStateChanged & UE::CaptureManager::SIngestJobProcessor::OnJobProcessingStateChanged()
```

[Разбор связанной реализации](symbols-0856.md#sym-855082)

<a id="sym-855108"></a>

## UE::CaptureManager::SIngestJobProcessor::OnProcessingStateChanged

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/SIngestJobProcessor.h, строка 41 · prototype

```
FProcessingStateChanged & UE::CaptureManager::SIngestJobProcessor::OnProcessingStateChanged()
```

[Разбор связанной реализации](symbols-0856.md#sym-855083)

<a id="sym-855109"></a>

## UE::CaptureManager::SIngestJobProcessor::OnGenerateWidgetForList

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/SIngestJobProcessor.h, строка 44 · prototype

```
TSharedRef<ITableRow> UE::CaptureManager::SIngestJobProcessor::OnGenerateWidgetForList(TSharedRef<FIngestJob> InJob,const TSharedRef<STableViewBase> & InOwnerTable)
```

[Разбор связанной реализации](symbols-0856.md#sym-855051)

<a id="sym-855110"></a>

## UE::CaptureManager::SIngestJobProcessor::HandleJobsAdded

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/SIngestJobProcessor.h, строка 46 · prototype

```
void UE::CaptureManager::SIngestJobProcessor::HandleJobsAdded(TArray<TSharedRef<FIngestJob>> IngestJobs)
```

[Разбор связанной реализации](symbols-0856.md#sym-855053)

<a id="sym-855111"></a>

## UE::CaptureManager::SIngestJobProcessor::HandleJobsRemoved

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/SIngestJobProcessor.h, строка 47 · prototype

```
void UE::CaptureManager::SIngestJobProcessor::HandleJobsRemoved(TArray<FGuid> RemovedGuids)
```

[Разбор связанной реализации](symbols-0856.md#sym-855055)

<a id="sym-855112"></a>

## UE::CaptureManager::SIngestJobProcessor::HandleJobProcessingStateChanged

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/SIngestJobProcessor.h, строка 48 · prototype

```
void UE::CaptureManager::SIngestJobProcessor::HandleJobProcessingStateChanged(const FGuid JobGuid,FIngestJob::EProcessingState ProcessingState)
```

[Разбор связанной реализации](symbols-0856.md#sym-855058)

<a id="sym-855113"></a>

## UE::CaptureManager::SIngestJobProcessor::HandleProcessingStateChanged

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/SIngestJobProcessor.h, строка 49 · prototype

```
void UE::CaptureManager::SIngestJobProcessor::HandleProcessingStateChanged(FIngestJobProcessor::EProcessingState ProcessingState)
```

[Разбор связанной реализации](symbols-0856.md#sym-855060)

<a id="sym-855114"></a>

## UE::CaptureManager::SIngestJobProcessor::HandleSelectionChanged

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/SIngestJobProcessor.h, строка 50 · prototype

```
void UE::CaptureManager::SIngestJobProcessor::HandleSelectionChanged(TSharedPtr<FIngestJob> InJobEntry,ESelectInfo::Type InSelectInfo)
```

[Разбор связанной реализации](symbols-0856.md#sym-855061)

<a id="sym-855115"></a>

## UE::CaptureManager::SIngestJobProcessor::ClearButtonIsEnabled

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/SIngestJobProcessor.h, строка 52 · prototype

```
bool UE::CaptureManager::SIngestJobProcessor::ClearButtonIsEnabled() const
```

[Разбор связанной реализации](symbols-0856.md#sym-855062)

<a id="sym-855116"></a>

## UE::CaptureManager::SIngestJobProcessor::StartButtonIsEnabled

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/SIngestJobProcessor.h, строка 53 · prototype

```
bool UE::CaptureManager::SIngestJobProcessor::StartButtonIsEnabled() const
```

[Разбор связанной реализации](symbols-0856.md#sym-855064)

<a id="sym-855117"></a>

## UE::CaptureManager::SIngestJobProcessor::StopButtonIsEnabled

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/SIngestJobProcessor.h, строка 54 · prototype

```
bool UE::CaptureManager::SIngestJobProcessor::StopButtonIsEnabled() const
```

[Разбор связанной реализации](symbols-0856.md#sym-855068)

<a id="sym-855118"></a>

## UE::CaptureManager::SIngestJobProcessor::IsThirdPartyEncoderConfigured

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/SIngestJobProcessor.h, строка 56 · prototype

```
bool UE::CaptureManager::SIngestJobProcessor::IsThirdPartyEncoderConfigured()
```

[Разбор связанной реализации](symbols-0856.md#sym-855065)

<a id="sym-855119"></a>

## UE::CaptureManager::SIngestJobProcessor::GetThirdPartyEncoderWarningVisibility

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/SIngestJobProcessor.h, строка 57 · prototype

```
EVisibility UE::CaptureManager::SIngestJobProcessor::GetThirdPartyEncoderWarningVisibility() const
```

[Разбор связанной реализации](symbols-0856.md#sym-855066)

<a id="sym-855120"></a>

## UE::CaptureManager::SIngestJobProcessor::OnClearButtonClicked

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/SIngestJobProcessor.h, строка 59 · prototype

```
FReply UE::CaptureManager::SIngestJobProcessor::OnClearButtonClicked()
```

[Разбор связанной реализации](symbols-0856.md#sym-855063)

<a id="sym-855121"></a>

## UE::CaptureManager::SIngestJobProcessor::OnStartButtonClicked

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/SIngestJobProcessor.h, строка 60 · prototype

```
FReply UE::CaptureManager::SIngestJobProcessor::OnStartButtonClicked()
```

[Разбор связанной реализации](symbols-0856.md#sym-855067)

<a id="sym-855122"></a>

## UE::CaptureManager::SIngestJobProcessor::OnStopButtonClicked

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/SIngestJobProcessor.h, строка 61 · prototype

```
FReply UE::CaptureManager::SIngestJobProcessor::OnStopButtonClicked()
```

[Разбор связанной реализации](symbols-0856.md#sym-855069)

<a id="sym-855123"></a>

## UE::CaptureManager::Private::FUnrealEndpointInfoComparator::operator ()

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/SIngestSelectableUnrealEndpoint.cpp, строка 22 · function

```
bool UE::CaptureManager::Private::FUnrealEndpointInfoComparator::operator ()(const FUnrealEndpointInfo & Lhs,const FUnrealEndpointInfo & Rhs) const
```

AST · строки 22–46

```
25 Если (Lhs.HostName < Rhs.HostName)
27   Возвращает true
29 Если (Rhs.HostName < Lhs.HostName)
31   Возвращает false
35 Если (Lhs.IPAddress < Rhs.IPAddress)
37   Возвращает true
39 Если (Rhs.IPAddress < Lhs.IPAddress)
41   Возвращает false
45 Возвращает Lhs.ImportServicePort < Rhs.ImportServicePort
```

<a id="sym-855124"></a>

## UE::CaptureManager::Private::GetUnrealEndpointTooltip

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/SIngestSelectableUnrealEndpoint.cpp, строка 49 · function

```
FText UE::CaptureManager::Private::GetUnrealEndpointTooltip(TSharedRef<FUnrealEndpointInfo> EndpointInfo)
```

AST · строки 49–53

```
51 Объявляет — FString ToolTip = FString::Printf(TEXT("IPAddress=%s, Port=%d"), *EndpointInfo->IPAddress, EndpointInfo->ImportServicePort);
52 Возвращает FText::FromString(ToolTip)
```

<a id="sym-855125"></a>

## SIngestSelectableUnrealEndpoint::SIngestSelectableUnrealEndpoint

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/SIngestSelectableUnrealEndpoint.cpp, строка 56 · function

```
SIngestSelectableUnrealEndpoint::SIngestSelectableUnrealEndpoint()
```

AST · строки 56–59

```
56 Инициализирует — : UnrealEndpointManager(FModuleManager::LoadModuleChecked<FCaptureManagerUnrealEndpointModule>("CaptureManagerUnrealEndpoint").GetEndpointManager())
58 Пустое тело функции.
```

<a id="sym-855126"></a>

## SIngestSelectableUnrealEndpoint::~SIngestSelectableUnrealEndpoint

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/SIngestSelectableUnrealEndpoint.cpp, строка 61 · function

```
SIngestSelectableUnrealEndpoint::~SIngestSelectableUnrealEndpoint()
```

AST · строки 61–64

```
63 Вызывает UnrealEndpointManager->EndpointsChanged().Remove(EndpointsChangedDelegateHandle)
```

<a id="sym-855127"></a>

## SIngestSelectableUnrealEndpoint::Construct

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/SIngestSelectableUnrealEndpoint.cpp, строка 66 · function

```
void SIngestSelectableUnrealEndpoint::Construct(const FArguments & InArgs)
```

AST · строки 66–193

```
68 Объявляет — using namespace UE::CaptureManager;
69 Объявляет — using namespace UE::CaptureManager::Private;
71 Записывает в PropertyHandle значение InArgs._PropertyHandle
72 Записывает в LocalHostName значение GetLocalHostNameChecked()
74 Объявляет — FSimpleDelegate PropertyChanged = FSimpleDelegate::CreateSP(this, &SIngestSelectableUnrealEndpoint::OnPropertyChanged);
75 Вызывает PropertyHandle->SetOnPropertyValueChanged(PropertyChanged)
78 Объявляет — TArray<TSharedRef<FUnrealEndpointInfo>> LatestEndpointInfos = GetLatestEndpointInfos();
79 Вызывает SetEndpointInfos(MoveTemp(LatestEndpointInfos))
81 Записывает в EndpointsChangedDelegateHandle значение UnrealEndpointManager->EndpointsChanged().AddLambda( [this]() { // Keep the internal infos up to date. We do sorting etc. off the game thread. TArray<TSharedRef<FUnrealEndpointInfo>> LatestEndpointInfos = GetLatestEndpointInfos(); // Make sure member variable updates happen on the game thread. The combobox refresh needs to happen there anyway // and this avoids the need for a mutex AsyncTask( ENamedThreads::GameThread, [This = SharedThis(this), LatestEndpointInfos = MoveTemp(LatestEndpointInfos)]() mutable { This->SetEndpointInfos(MoveTemp(LatestEndpointInfos)); } ); } )
100 Вызывает PropertyHandle->NotifyPostChange(EPropertyChangeType::Unspecified)
102 Операция — ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .FillWidth(1.0) .HAlign(HAlign_Fill) .VAlign(VAlign_Center) [ SAssignNew(ComboBox, SComboBox<TSharedRef<FUnrealEndpointInfo>>) .InitiallySelectedItem(TargetEndpointInfo) .OptionsSource(&EndpointInfos) .OnGenerateWidget_Lambda( [this](TSharedRef<FUnrealEndpointInfo> InEndpointInfo) { return SNew(STextBlock) .Text_Lambda( [EndpointInfo = InEndpointInfo, LocalHostName = LocalHostName]() { if (EndpointInfo->HostName == LocalHostName) { // Highlight that this is a locally running endpoint return FText::FromString(FString::Printf(TEXT("%s (Local)"), *EndpointInfo->HostName)); } return FText::FromString(EndpointInfo->HostName); } ) .ToolTipText_Lambda( [EndpointInfo = InEndpointInfo]() { FText ToolTip = GetUnrealEndpointTooltip(EndpointInfo); return ToolTip; } ) .Font(IPropertyTypeCustomizationUtils::GetRegularFont()); } ) .OnSelectionChanged_Lambda( [this](TSharedPtr<FUnrealEndpointInfo> InEndpointInfo, ESelectInfo::Type InSelectType) { if (InEndpointInfo) { PropertyHandle->SetValue(InEndpointInfo->HostName); } } ) .Content() [ SNew(STextBlock) .MinDesiredWidth(100) .Font(IPropertyTypeCustomizationUtils::GetRegularFont()) .Text_Lambda( [this]() -> FText { if (TargetHostName) { return FText::FromString(*TargetHostName); } return {}; } ) .ColorAndOpacity_Lambda( [this]() -> FSlateColor { if (!TargetEndpointInfo) { // Target endpoint has not been discovered return FStyleColors::Warning; } return FStyleColors::Foreground; } ) .ToolTipText_Lambda( [this]() { if (!TargetEndpointInfo) { // Target endpoint has not been discovered return FText::FromString(TEXT("Host is currently unavailable")); } FText ToolTip = GetUnrealEndpointTooltip(TargetEndpointInfo.ToSharedRef()); return ToolTip; } ) ] ] ]
```

<a id="sym-855128"></a>

## SIngestSelectableUnrealEndpoint::Construct::__anon655816b60102

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/SIngestSelectableUnrealEndpoint.cpp, строка 83 · function

```
SIngestSelectableUnrealEndpoint::Construct::__anon655816b60102()
```

Лямбда AST · строки 83–96

```
82 Захват лямбды — [this]
85 Объявляет — TArray<TSharedRef<FUnrealEndpointInfo>> LatestEndpointInfos = GetLatestEndpointInfos();
89 Вызывает AsyncTask( ENamedThreads::GameThread, [This = SharedThis(this), LatestEndpointInfos = MoveTemp(LatestEndpointInfos)]() mutable { This->SetEndpointInfos(MoveTemp(LatestEndpointInfos)); } )
```

<a id="sym-855129"></a>

## SIngestSelectableUnrealEndpoint::Construct::__anon655816b60102::__anon655816b60202

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/SIngestSelectableUnrealEndpoint.cpp, строка 92 · function

```
SIngestSelectableUnrealEndpoint::Construct::__anon655816b60102::__anon655816b60202()
```

Лямбда AST · строки 92–94

```
91 Захват лямбды — [This = SharedThis(this), LatestEndpointInfos = MoveTemp(LatestEndpointInfos)]
93 Вызывает This->SetEndpointInfos(MoveTemp(LatestEndpointInfos))
```

<a id="sym-855130"></a>

## SIngestSelectableUnrealEndpoint::Construct::__anon655816b60302

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/SIngestSelectableUnrealEndpoint.cpp, строка 116 · function

```
SIngestSelectableUnrealEndpoint::Construct::__anon655816b60302(TSharedRef<FUnrealEndpointInfo> InEndpointInfo)
```

Лямбда AST · строки 116–138

```
115 Захват лямбды — [this]
117 Возвращает SNew(STextBlock) .Text_Lambda( [EndpointInfo = InEndpointInfo, LocalHostName = LocalHostName]() { if (EndpointInfo->HostName == LocalHostName) { // Highlight that this is a locally running endpoint return FText::FromString(FString::Printf(TEXT("%s (Local)"), *EndpointInfo->HostName)); } return FText::FromString(EndpointInfo->HostName); } ) .ToolTipText_Lambda( [EndpointInfo = InEndpointInfo]() { FText ToolTip = GetUnrealEndpointTooltip(EndpointInfo); return ToolTip; } ) .Font(IPropertyTypeCustomizationUtils::GetRegularFont())
```

<a id="sym-855131"></a>

## SIngestSelectableUnrealEndpoint::Construct::__anon655816b60302::__anon655816b60402

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/SIngestSelectableUnrealEndpoint.cpp, строка 120 · function

```
SIngestSelectableUnrealEndpoint::Construct::__anon655816b60302::__anon655816b60402()
```

Лямбда AST · строки 120–128

```
119 Захват лямбды — [EndpointInfo = InEndpointInfo, LocalHostName = LocalHostName]
121 Если (EndpointInfo->HostName == LocalHostName)
124   Возвращает FText::FromString(FString::Printf(TEXT("%s (Local)"), *EndpointInfo->HostName))
127 Возвращает FText::FromString(EndpointInfo->HostName)
```

<a id="sym-855132"></a>

## SIngestSelectableUnrealEndpoint::Construct::__anon655816b60302::__anon655816b60502

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/SIngestSelectableUnrealEndpoint.cpp, строка 132 · function

```
SIngestSelectableUnrealEndpoint::Construct::__anon655816b60302::__anon655816b60502()
```

Лямбда AST · строки 132–135

```
131 Захват лямбды — [EndpointInfo = InEndpointInfo]
133 Объявляет — FText ToolTip = GetUnrealEndpointTooltip(EndpointInfo);
134 Возвращает ToolTip
```

<a id="sym-855133"></a>

## SIngestSelectableUnrealEndpoint::Construct::__anon655816b60602

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/SIngestSelectableUnrealEndpoint.cpp, строка 142 · function

```
SIngestSelectableUnrealEndpoint::Construct::__anon655816b60602(TSharedPtr<FUnrealEndpointInfo> InEndpointInfo, ESelectInfo::Type InSelectType)
```

Лямбда AST · строки 142–147

```
141 Захват лямбды — [this]
143 Если (InEndpointInfo)
145   Вызывает PropertyHandle->SetValue(InEndpointInfo->HostName)
```

<a id="sym-855134"></a>

## SIngestSelectableUnrealEndpoint::Construct::__anon655816b60702

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/SIngestSelectableUnrealEndpoint.cpp, строка 156 · function

```
FText SIngestSelectableUnrealEndpoint::Construct::__anon655816b60702()
```

Лямбда AST · строки 156–163

```
155 Захват лямбды — [this]
157 Если (TargetHostName)
159   Возвращает FText::FromString(*TargetHostName)
162 Возвращает {}
```

<a id="sym-855135"></a>

## SIngestSelectableUnrealEndpoint::Construct::__anon655816b60802

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/SIngestSelectableUnrealEndpoint.cpp, строка 166 · function

```
FSlateColor SIngestSelectableUnrealEndpoint::Construct::__anon655816b60802()
```

Лямбда AST · строки 166–175

```
166 Захват лямбды — [this]
168 Если (!TargetEndpointInfo)
171   Возвращает FStyleColors::Warning
174 Возвращает FStyleColors::Foreground
```

<a id="sym-855136"></a>

## SIngestSelectableUnrealEndpoint::Construct::__anon655816b60902

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/SIngestSelectableUnrealEndpoint.cpp, строка 179 · function

```
SIngestSelectableUnrealEndpoint::Construct::__anon655816b60902()
```

Лямбда AST · строки 179–188

```
178 Захват лямбды — [this]
180 Если (!TargetEndpointInfo)
183   Возвращает FText::FromString(TEXT("Host is currently unavailable"))
186 Объявляет — FText ToolTip = GetUnrealEndpointTooltip(TargetEndpointInfo.ToSharedRef());
187 Возвращает ToolTip
```

<a id="sym-855137"></a>

## SIngestSelectableUnrealEndpoint::GetLatestEndpointInfos

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/SIngestSelectableUnrealEndpoint.cpp, строка 197 · function

```
TArray<TSharedRef<UE::CaptureManager::FUnrealEndpointInfo>> SIngestSelectableUnrealEndpoint::GetLatestEndpointInfos()
```

AST · строки 197–229

```
199 Объявляет — using namespace UE::CaptureManager;
200 Объявляет — using namespace UE::CaptureManager::Private;
202 Объявляет — TArray<TWeakPtr<FUnrealEndpoint>> WeakEndpoints = UnrealEndpointManager->GetEndpoints();
204 Объявляет — TArray<FUnrealEndpointInfo> SortedEndpointInfos;
205 Вызывает SortedEndpointInfos.Reserve(WeakEndpoints.Num())
207 Перебор — for (const TWeakPtr<FUnrealEndpoint>& WeakEndpoint : WeakEndpoints)
209   Если (const TSharedPtr<FUnrealEndpoint> Endpoint = WeakEndpoint.Pin())
211     Объявляет — FUnrealEndpointInfo EndpointInfo = Endpoint->GetInfo();
212     Вызывает SortedEndpointInfos.Emplace(EndpointInfo)
217 Вызывает SortedEndpointInfos.Sort(FUnrealEndpointInfoComparator())
220 Объявляет — TArray<TSharedRef<FUnrealEndpointInfo>> SharedEndpointInfos;
221 Вызывает SharedEndpointInfos.Reserve(SortedEndpointInfos.Num())
223 Перебор — for (const FUnrealEndpointInfo& EndpointInfo : SortedEndpointInfos)
225   Вызывает SharedEndpointInfos.Emplace(MakeShared<FUnrealEndpointInfo>(EndpointInfo))
228 Возвращает SharedEndpointInfos
```

<a id="sym-855138"></a>

## SIngestSelectableUnrealEndpoint::SetEndpointInfos

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/SIngestSelectableUnrealEndpoint.cpp, строка 231 · function

```
void SIngestSelectableUnrealEndpoint::SetEndpointInfos(TArray<TSharedRef<UE::CaptureManager::FUnrealEndpointInfo>> InEndpointInfos)
```

AST · строки 231–240

```
233 Записывает в EndpointInfos значение MoveTemp(InEndpointInfos)
234 Вызывает UpdateTargetEndpointInfo()
236 Если (ComboBox)
238   Вызывает ComboBox->RefreshOptions()
```

<a id="sym-855139"></a>

## SIngestSelectableUnrealEndpoint::UpdateTargetEndpointInfo

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/SIngestSelectableUnrealEndpoint.cpp, строка 242 · function

```
void SIngestSelectableUnrealEndpoint::UpdateTargetEndpointInfo()
```

AST · строки 242–264

```
244 Объявляет — using namespace UE::CaptureManager;
246 Записывает в TargetEndpointInfo значение nullptr
248 Если (!TargetHostName)
250   Завершает вызов без значения
253 Объявляет — const TSharedRef<FUnrealEndpointInfo>* Found = EndpointInfos.FindByPredicate( [this](const TSharedRef<FUnrealEndpointInfo>& InEndpointInfo) { return InEndpointInfo->HostName == *TargetHostName; } );
260 Если (Found)
262   Записывает в TargetEndpointInfo значение Found->ToSharedPtr()
```

<a id="sym-855140"></a>

## SIngestSelectableUnrealEndpoint::UpdateTargetEndpointInfo::__anon655816b60a02

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/SIngestSelectableUnrealEndpoint.cpp, строка 255 · function

```
SIngestSelectableUnrealEndpoint::UpdateTargetEndpointInfo::__anon655816b60a02(const TSharedRef<FUnrealEndpointInfo>& InEndpointInfo)
```

Лямбда AST · строки 255–257

```
254 Захват лямбды — [this]
256 Возвращает InEndpointInfo->HostName == *TargetHostName
```

<a id="sym-855141"></a>

## SIngestSelectableUnrealEndpoint::OnPropertyChanged

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/SIngestSelectableUnrealEndpoint.cpp, строка 266 · function

```
void SIngestSelectableUnrealEndpoint::OnPropertyChanged()
```

AST · строки 266–283

```
268 Объявляет — using namespace UE::CaptureManager;
270 Объявляет — FString HostName;
271 Объявляет — FPropertyAccess::Result GetValueResult = PropertyHandle->GetValue(HostName);
273 Если (GetValueResult == FPropertyAccess::Result::Success)
275   Записывает в TargetHostName значение MakeShared<FString>(HostName)
277 Иначе
279   Записывает в TargetHostName значение nullptr
282 Вызывает UpdateTargetEndpointInfo()
```

<a id="sym-855142"></a>

## SIngestSelectableUnrealEndpoint::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/SIngestSelectableUnrealEndpoint.h, строка 13 · function

```
SIngestSelectableUnrealEndpoint::SLATE_BEGIN_ARGS(SIngestSelectableUnrealEndpoint)
```

AST · строки 13–13

```
13 Пустое тело функции.
```

<a id="sym-855143"></a>

## SIngestSelectableUnrealEndpoint::SLATE_ARGUMENT

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/SIngestSelectableUnrealEndpoint.h, строка 14 · prototype

```
SIngestSelectableUnrealEndpoint::SLATE_ARGUMENT(TSharedPtr<IPropertyHandle>,PropertyHandle)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-855144"></a>

## SIngestSelectableUnrealEndpoint::~SIngestSelectableUnrealEndpoint

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/SIngestSelectableUnrealEndpoint.h, строка 18 · prototype

```
SIngestSelectableUnrealEndpoint::~SIngestSelectableUnrealEndpoint()
```

[Разбор связанной реализации](symbols-0856.md#sym-855126)

<a id="sym-855145"></a>

## SIngestSelectableUnrealEndpoint::Construct

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/SIngestSelectableUnrealEndpoint.h, строка 20 · prototype

```
void SIngestSelectableUnrealEndpoint::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0856.md#sym-855127)

<a id="sym-855146"></a>

## SIngestSelectableUnrealEndpoint::GetLatestEndpointInfos

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/SIngestSelectableUnrealEndpoint.h, строка 23 · prototype

```
TArray<TSharedRef<UE::CaptureManager::FUnrealEndpointInfo>> SIngestSelectableUnrealEndpoint::GetLatestEndpointInfos()
```

[Разбор связанной реализации](symbols-0856.md#sym-855137)

<a id="sym-855147"></a>

## SIngestSelectableUnrealEndpoint::SetEndpointInfos

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/SIngestSelectableUnrealEndpoint.h, строка 24 · prototype

```
void SIngestSelectableUnrealEndpoint::SetEndpointInfos(TArray<TSharedRef<UE::CaptureManager::FUnrealEndpointInfo>> InEndpointInfos)
```

[Разбор связанной реализации](symbols-0856.md#sym-855138)

<a id="sym-855148"></a>

## SIngestSelectableUnrealEndpoint::UpdateTargetEndpointInfo

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/SIngestSelectableUnrealEndpoint.h, строка 25 · prototype

```
void SIngestSelectableUnrealEndpoint::UpdateTargetEndpointInfo()
```

[Разбор связанной реализации](symbols-0856.md#sym-855139)

<a id="sym-855149"></a>

## SIngestSelectableUnrealEndpoint::OnPropertyChanged

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/SIngestSelectableUnrealEndpoint.h, строка 26 · prototype

```
void SIngestSelectableUnrealEndpoint::OnPropertyChanged()
```

[Разбор связанной реализации](symbols-0856.md#sym-855141)

<a id="sym-855150"></a>

## FStatusBarSingleton::OnGetOutputLog

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/SStatusBarView.cpp, строка 24 · function

```
TSharedRef<SWidget> FStatusBarSingleton::OnGetOutputLog()
```

AST · строки 24–37

```
26 Если (!StatusBarOutputLog)
28   Объявляет — FOutputLogCreationParams Params;
29   Записывает в Params.bCreateDockInLayoutButton значение true
30   Записывает в Params.SettingsMenuCreationFlags значение EOutputLogSettingsMenuFlags::SkipClearOnPie | EOutputLogSettingsMenuFlags::SkipOpenSourceButton | EOutputLogSettingsMenuFlags::SkipEnableWordWrapping
33   Записывает в StatusBarOutputLog значение FOutputLogModule::Get().MakeOutputLogWidget(Params)
36 Возвращает StatusBarOutputLog.ToSharedRef()
```

<a id="sym-855151"></a>

## FStatusBarSingleton::OnOutputLogOpened

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/SStatusBarView.cpp, строка 39 · function

```
void FStatusBarSingleton::OnOutputLogOpened(FName StatusBarWithDrawerName)
```

AST · строки 39–55

```
42 Перебор — for (const TWeakPtr<SWidgetDrawer>& WidgetDrawer : StatusBars)
44   Если (WidgetDrawer.IsValid())
46     Объявляет — TSharedPtr<SWidgetDrawer> PinnedDrawer = WidgetDrawer.Pin();
47     Если (StatusBarWithDrawerName != PinnedDrawer->GetDrawerName() || PinnedDrawer->IsAnyOtherDrawerOpened(OutputLogId))
49       Вызывает PinnedDrawer->CloseDrawerImmediately()
54 Вызывает FOutputLogModule::Get().FocusOutputLogConsoleBox(StatusBarOutputLog.ToSharedRef())
```

<a id="sym-855152"></a>

## FStatusBarSingleton::OnOutputLogDismissed

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/SStatusBarView.cpp, строка 57 · function

```
void FStatusBarSingleton::OnOutputLogDismissed(const TSharedPtr<SWidget> & NewlyFocusedWidget)
```

AST · строки 57–58

```
58 Пустое тело функции.
```

<a id="sym-855153"></a>

## FStatusBarSingleton::PreShutdownSlate

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/SStatusBarView.cpp, строка 60 · function

```
void FStatusBarSingleton::PreShutdownSlate()
```

Передаёт управление StatusBarOutputLog.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 60–63

```
62 Вызывает StatusBarOutputLog.Reset()
```

<a id="sym-855154"></a>

## FStatusBarSingleton::Init

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/SStatusBarView.cpp, строка 67 · function

```
void FStatusBarSingleton::Init(TSharedRef<SWidgetDrawer> WidgetDrawer,FWidgetDrawerConfig & OutputLogDrawer)
```

AST · строки 67–87

```
69 Если (!FSlateApplication::Get().OnPreShutdown().IsBoundToObject(this))
72   Вызывает FSlateApplication::Get().OnPreShutdown().AddRaw(this, &FStatusBarSingleton::PreShutdownSlate)
75 Объявляет — const bool bIsDrawerNameUnique = !StatusBars.ContainsByPredicate([&WidgetDrawer](TWeakPtr<SWidgetDrawer> WeakDrawer) { return ensure(WeakDrawer.IsValid()) && WeakDrawer.Pin()->GetDrawerName() == WidgetDrawer->GetDrawerName(); });
80 Вызывает checkf(bIsDrawerNameUnique, TEXT("Every widget drawer is expected to have an unique ID"))
82 Вызывает StatusBars.Add(MoveTemp(WidgetDrawer))
84 Вызывает OutputLogDrawer.GetDrawerContentDelegate.BindRaw(this, &FStatusBarSingleton::OnGetOutputLog)
85 Вызывает OutputLogDrawer.OnDrawerOpenedDelegate.BindRaw(this, &FStatusBarSingleton::OnOutputLogOpened)
86 Вызывает OutputLogDrawer.OnDrawerDismissedDelegate.BindRaw(this, &FStatusBarSingleton::OnOutputLogDismissed)
```

<a id="sym-855155"></a>

## FStatusBarSingleton::Init::__anon4263c3a40102

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/SStatusBarView.cpp, строка 76 · function

```
FStatusBarSingleton::Init::__anon4263c3a40102(TWeakPtr<SWidgetDrawer> WeakDrawer)
```

Лямбда AST · строки 76–79

```
75 Захват лямбды — [&WidgetDrawer]
77 Возвращает ensure(WeakDrawer.IsValid()) && WeakDrawer.Pin()->GetDrawerName() == WidgetDrawer->GetDrawerName()
```

<a id="sym-855156"></a>

## FStatusBarSingleton::Remove

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/SStatusBarView.cpp, строка 89 · function

```
void FStatusBarSingleton::Remove(TSharedRef<SWidgetDrawer> WidgetDrawer)
```

Передаёт управление StatusBars.RemoveSingle с аргументами WidgetDrawer. Сам вызов записан как отдельная инструкция.

AST · строки 89–92

```
91 Вызывает StatusBars.RemoveSingle(WidgetDrawer)
```

<a id="sym-855157"></a>

## SStatusBarView::~SStatusBarView

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/SStatusBarView.cpp, строка 96 · function

```
SStatusBarView::~SStatusBarView()
```

AST · строки 96–99

```
98 Вызывает GStatusBarManager.Remove(WidgetDrawer.ToSharedRef())
```

<a id="sym-855158"></a>

## SStatusBarView::UpdateConnectionState

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/SStatusBarView.cpp, строка 101 · function

```
void SStatusBarView::UpdateConnectionState(bool InIsConnected)
```

Выполняет присваивание IsConnected из InIsConnected. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 101–104

```
103 Записывает в IsConnected значение InIsConnected
```

<a id="sym-855159"></a>

## SStatusBarView::Construct

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/SStatusBarView.cpp, строка 106 · function

```
void SStatusBarView::Construct(const FArguments & InArgs,FName InStatusBarId)
```

AST · строки 106–150

```
108 Операция — ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SBox) .VAlign(VAlign_Center) .HeightOverride(FAppStyle::Get().GetFloat("StatusBar.Height")) [ MakeWidgetDrawer(InStatusBarId) ] ] + SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .Padding(FMargin(4.f, 0.f)) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0, 0, 3, 0) [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("FontAwesome.8")) .ColorAndOpacity(this, &SStatusBarView::GetStatusColor) .Text(FEditorFontGlyphs::Circle) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(2, 0, 10, 0) [ SNew(STextBlock) .Text(this, &SStatusBarView::GetConnectionStateText) .ToolTipText(this, &SStatusBarView::GetStatusToolTip) ] ] ]
```

<a id="sym-855160"></a>

## SStatusBarView::MakeWidgetDrawer

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/SStatusBarView.cpp, строка 152 · function

```
TSharedRef<SWidgetDrawer> SStatusBarView::MakeWidgetDrawer(FName StatusBarId)
```

AST · строки 152–181

```
154 Записывает в WidgetDrawer значение SNew(SWidgetDrawer, StatusBarId)
156 Объявляет — TSharedPtr<SMultiLineEditableTextBox> ConsoleEditBox;
157 Объявляет — FSimpleDelegate OnConsoleClosed;
158 Объявляет — FSimpleDelegate OnConsoleCommandExecuted;
159 Объявляет — const TSharedRef<SWidget> OutputLog = SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Panel")) .VAlign(VAlign_Center) .Padding(FMargin(6.0f, 0.0f)) [ SNew(SBox) .WidthOverride(350.f) [ FOutputLogModule::Get().MakeConsoleInputBox(ConsoleEditBox, OnConsoleClosed, OnConsoleCommandExecuted) ] ];
172 Объявляет — FWidgetDrawerConfig OutputLogDrawer(OutputLogId);
173 Вызывает GStatusBarManager.Init(WidgetDrawer.ToSharedRef(), OutputLogDrawer)
174 Записывает в OutputLogDrawer.CustomWidget значение OutputLog
176 Записывает в OutputLogDrawer.ButtonText значение LOCTEXT("StatusBar_OutputLogButton", "Output Log")
177 Записывает в OutputLogDrawer.Icon значение FAppStyle::Get().GetBrush("Log.TabIcon")
178 Вызывает WidgetDrawer->RegisterDrawer(MoveTemp(OutputLogDrawer))
180 Возвращает WidgetDrawer.ToSharedRef()
```

<a id="sym-855161"></a>

## SStatusBarView::GetConnectionStateText

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/SStatusBarView.cpp, строка 183 · function

```
FText SStatusBarView::GetConnectionStateText() const
```

AST · строки 183–186

```
185 Возвращает IsConnected ? LOCTEXT("SStatusBarView_Connected", "Connected") : LOCTEXT("SStatusBarView_Disconnected", "Disconnected")
```

<a id="sym-855162"></a>

## SStatusBarView::GetStatusToolTip

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/SStatusBarView.cpp, строка 188 · function

```
FText SStatusBarView::GetStatusToolTip() const
```

AST · строки 188–192

```
190 Возвращает IsConnected ? LOCTEXT("SStatusBarView_ConnectedToolTip", "Connected to local UE client") : LOCTEXT("SStatusBarView_DisconnectedToolTip", "Disconnected. Ensure the Capture Manager Editor plugin is enabled in a local UE client")
```

<a id="sym-855163"></a>

## SStatusBarView::GetStatusColor

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/SStatusBarView.cpp, строка 194 · function

```
FSlateColor SStatusBarView::GetStatusColor() const
```

AST · строки 194–197

```
196 Возвращает IsConnected ? FSlateColor(FColor::Green) : FSlateColor(FColor::Red)
```

<a id="sym-855164"></a>

## SStatusBarView::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/SStatusBarView.h, строка 10 · function

```
SStatusBarView::SLATE_BEGIN_ARGS(SStatusBarView)
```

AST · строки 10–10

```
10 Пустое тело функции.
```

<a id="sym-855165"></a>

## SStatusBarView::~SStatusBarView

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/SStatusBarView.h, строка 13 · prototype

```
SLATE_END_ARGS () SStatusBarView::~SStatusBarView()
```

Реализация для этой записи пока не установлена.

<a id="sym-855166"></a>

## SStatusBarView::Construct

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/SStatusBarView.h, строка 15 · prototype

```
void SStatusBarView::Construct(const FArguments & InArgs,FName InStatusBarId)
```

[Разбор связанной реализации](symbols-0856.md#sym-855159)

<a id="sym-855167"></a>

## SStatusBarView::UpdateConnectionState

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/SStatusBarView.h, строка 17 · prototype

```
void SStatusBarView::UpdateConnectionState(bool InState)
```

[Разбор связанной реализации](symbols-0856.md#sym-855158)

<a id="sym-855168"></a>

## SStatusBarView::MakeWidgetDrawer

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/SStatusBarView.h, строка 20 · prototype

```
TSharedRef<SWidgetDrawer> SStatusBarView::MakeWidgetDrawer(FName StatusBarId)
```

[Разбор связанной реализации](symbols-0856.md#sym-855160)

<a id="sym-855169"></a>

## SStatusBarView::GetConnectionStateText

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/SStatusBarView.h, строка 22 · prototype

```
FText SStatusBarView::GetConnectionStateText() const
```

[Разбор связанной реализации](symbols-0856.md#sym-855161)

<a id="sym-855170"></a>

## SStatusBarView::GetStatusToolTip

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/SStatusBarView.h, строка 23 · prototype

```
FText SStatusBarView::GetStatusToolTip() const
```

[Разбор связанной реализации](symbols-0856.md#sym-855162)

<a id="sym-855171"></a>

## SStatusBarView::GetStatusColor

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/SStatusBarView.h, строка 24 · prototype

```
FSlateColor SStatusBarView::GetStatusColor() const
```

[Разбор связанной реализации](symbols-0856.md#sym-855163)

<a id="sym-855172"></a>

## TUniqueObjectPtr::TUniqueObjectPtr

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/TUniqueObjectPtr.h, строка 17 · function

```
TUniqueObjectPtr::TUniqueObjectPtr()
```

AST · строки 17–20

```
18 Инициализирует — : Object(nullptr)
19 Пустое тело функции.
```

<a id="sym-855173"></a>

## TUniqueObjectPtr::TUniqueObjectPtr

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/TUniqueObjectPtr.h, строка 22 · function

```
TUniqueObjectPtr::TUniqueObjectPtr(T * InObject)
```

AST · строки 22–25

```
23 Инициализирует — : Object(InObject)
24 Пустое тело функции.
```

<a id="sym-855174"></a>

## TUniqueObjectPtr::~TUniqueObjectPtr

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/TUniqueObjectPtr.h, строка 27 · function

```
TUniqueObjectPtr::~TUniqueObjectPtr()
```

AST · строки 27–35

```
29 Если (IsValid() && Object.IsValid())
31   Вызывает Object->MarkAsGarbage()
33   Записывает в Object значение nullptr
```

<a id="sym-855175"></a>

## TUniqueObjectPtr::TUniqueObjectPtr

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/TUniqueObjectPtr.h, строка 37 · prototype

```
TUniqueObjectPtr::TUniqueObjectPtr(const TUniqueObjectPtr<T> & InOther)
```

Явное объявление · строки 37–37

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-855176"></a>

## TUniqueObjectPtr::operator =

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/TUniqueObjectPtr.h, строка 38 · prototype

```
TUniqueObjectPtr<T> & TUniqueObjectPtr::operator =(const TUniqueObjectPtr<T> & InOther)
```

Явное объявление · строки 38–38

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-855177"></a>

## TUniqueObjectPtr::TUniqueObjectPtr

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/TUniqueObjectPtr.h, строка 40 · prototype

```
TUniqueObjectPtr::TUniqueObjectPtr(TUniqueObjectPtr<T> && InOther)
```

Явное объявление · строки 40–40

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-855178"></a>

## TUniqueObjectPtr::operator =

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/TUniqueObjectPtr.h, строка 41 · prototype

```
TUniqueObjectPtr<T> & TUniqueObjectPtr::operator =(TUniqueObjectPtr<T> && InOther)
```

Явное объявление · строки 41–41

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-855179"></a>

## TUniqueObjectPtr::operator *

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/TUniqueObjectPtr.h, строка 43 · function

```
const T & TUniqueObjectPtr::operator *() const
```

Границы Ctags · строки 43–46

```
45 Возвращает *Object.Get()
```

<a id="sym-855180"></a>

## TUniqueObjectPtr::operator *

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/TUniqueObjectPtr.h, строка 48 · function

```
T & TUniqueObjectPtr::operator *()
```

Границы Ctags · строки 48–51

```
50 Возвращает *Object.Get()
```

<a id="sym-855181"></a>

## TUniqueObjectPtr::operator ->

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/TUniqueObjectPtr.h, строка 53 · function

```
const T * TUniqueObjectPtr::operator ->() const
```

Возвращает результат Object.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–56

```
55 Возвращает Object.Get()
```

<a id="sym-855182"></a>

## TUniqueObjectPtr::operator ->

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/TUniqueObjectPtr.h, строка 58 · function

```
T * TUniqueObjectPtr::operator ->()
```

Возвращает результат Object.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–61

```
60 Возвращает Object.Get()
```

<a id="sym-855183"></a>

## TUniqueObjectPtr::Get

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/TUniqueObjectPtr.h, строка 63 · function

```
T * TUniqueObjectPtr::Get()
```

Возвращает результат Object.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–66

```
65 Возвращает Object.Get()
```

<a id="sym-855184"></a>

## TUniqueObjectPtr::Get

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/TUniqueObjectPtr.h, строка 68 · function

```
const T * TUniqueObjectPtr::Get() const
```

Возвращает результат Object.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–71

```
70 Возвращает Object.Get()
```

<a id="sym-855185"></a>

## TUniqueObjectPtr::IsValid

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/TUniqueObjectPtr.h, строка 73 · function

```
bool TUniqueObjectPtr::IsValid() const
```

Результат определяет оператор != для левого операнда Object и правого операнда nullptr.

AST · строки 73–76

```
75 Возвращает Object != nullptr
```

<a id="sym-855186"></a>

## FTakeThumbnail::FTakeThumbnail

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/TakeThumbnail.h, строка 17 · function

```
FTakeThumbnail::FTakeThumbnail()
```

AST · строки 17–22

```
19 Записывает в ThumbnailPath значение ""
20 Записывает в Texture значение nullptr
21 Записывает в IsLoaded значение false
```

<a id="sym-855187"></a>

## FTakeThumbnail::FTakeThumbnail

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/TakeThumbnail.h, строка 24 · function

```
FTakeThumbnail::FTakeThumbnail(UTexture2D * InTexture)
```

AST · строки 24–29

```
26 Записывает в Texture значение InTexture
27 Записывает в SlateBrush значение MakeShared<FSlateImageBrush>((UObject*)Texture, FVector2D(Texture->GetSizeX(), Texture->GetSizeY()))
28 Записывает в IsLoaded значение true
```

<a id="sym-855188"></a>

## FTakeThumbnail::~FTakeThumbnail

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/TakeThumbnail.h, строка 31 · function

```
FTakeThumbnail::~FTakeThumbnail()
```

AST · строки 31–35

```
33 Записывает в SlateBrush значение nullptr
34 Записывает в Texture значение nullptr
```

<a id="sym-855189"></a>

## FTakeThumbnail::AddReferencedObjects

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/TakeThumbnail.h, строка 37 · function

```
void FTakeThumbnail::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами Texture. Сам вызов записан как отдельная инструкция.

AST · строки 37–40

```
39 Вызывает Collector.AddReferencedObject(Texture)
```

<a id="sym-855190"></a>

## FTakeThumbnail::GetReferencerName

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/TakeThumbnail.h, строка 42 · function

```
FString FTakeThumbnail::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FTakeThumbnail". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–45

```
44 Возвращает TEXT("FTakeThumbnail")
```

<a id="sym-855191"></a>

## UTakeThumbnailRenderer::CanVisualizeAsset

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/TakeThumbnailRenderer.cpp, строка 19 · function

```
bool UTakeThumbnailRenderer::CanVisualizeAsset(UObject * InObject)
```

AST · строки 19–27

```
21 Если (UTakeVirtualAsset* Take = Cast<UTakeVirtualAsset>(InObject))
23   Возвращает Take->Thumbnail.IsLoaded
26 Возвращает false
```

<a id="sym-855192"></a>

## UTakeThumbnailRenderer::Draw

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/TakeThumbnailRenderer.cpp, строка 29 · function

```
void UTakeThumbnailRenderer::Draw(UObject * InObject,int32 InX,int32 InY,uint32 InWidth,uint32 InHeight,FRenderTarget * InRenderTarget,FCanvas * InCanvas,bool bInAdditionalViewFamily)
```

AST · строки 29–49

```
31 Если (UTakeVirtualAsset* Take = Cast<UTakeVirtualAsset>(InObject))
33   Объявляет — uint32 Width = Take->Thumbnail.Texture->GetSizeX();
34   Объявляет — uint32 Height = Take->Thumbnail.Texture->GetSizeY();
36   Объявляет — float WRatio = (float)Width / InWidth;
37   Объявляет — float HRatio = (float)Height / InHeight;
39   Объявляет — bool WidthFit = WRatio > HRatio;
41   Записывает в Width значение WidthFit ? InWidth : Width / HRatio
42   Записывает в Height значение WidthFit ? Height / WRatio : InHeight
44   Объявляет — int32 Y = (InHeight - Height) / 2;
45   Объявляет — int32 X = (InWidth - Width) / 2;
47   Вызывает InCanvas->DrawTile(X, Y, Width, Height, 0, 0, 1, 1, FLinearColor::White, Take->Thumbnail.Texture->GetResource())
```

<a id="sym-855193"></a>

## UTakeThumbnailRenderer::BeginDestroy

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/TakeThumbnailRenderer.cpp, строка 51 · function

```
void UTakeThumbnailRenderer::BeginDestroy()
```

Передаёт управление Super::BeginDestroy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 51–54

```
53 Вызывает Super::BeginDestroy()
```

<a id="sym-855194"></a>

## UTakeThumbnailRenderer::CanVisualizeAsset

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/TakeThumbnailRenderer.h, строка 18 · prototype

```
bool UTakeThumbnailRenderer::CanVisualizeAsset(UObject * InObject)
```

[Разбор связанной реализации](symbols-0856.md#sym-855191)

<a id="sym-855195"></a>

## UTakeThumbnailRenderer::Draw

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/TakeThumbnailRenderer.h, строка 19 · prototype

```
void UTakeThumbnailRenderer::Draw(UObject * InObject,int32 InX,int32 InY,uint32 InWidth,uint32 InHeight,FRenderTarget * InRenderTarget,FCanvas * InCanvas,bool bInAdditionalViewFamily)
```

[Разбор связанной реализации](symbols-0856.md#sym-855192)

<a id="sym-855196"></a>

## UTakeThumbnailRenderer::BeginDestroy

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/TakeThumbnailRenderer.h, строка 20 · prototype

```
void UTakeThumbnailRenderer::BeginDestroy()
```

[Разбор связанной реализации](symbols-0856.md#sym-855193)

<a id="sym-855197"></a>

## UTakeVirtualAsset::UTakeVirtualAsset

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/TakeVirtualAsset.h, строка 16 · function

```
UTakeVirtualAsset::UTakeVirtualAsset()
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-855198"></a>

## UTakeVirtualAsset::UTakeVirtualAsset

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/TakeVirtualAsset.h, строка 18 · function

```
UTakeVirtualAsset::UTakeVirtualAsset(FGuid InCaptureDeviceId,UE::CaptureManager::FTakeId InTakeId,FTakeMetadata InMetadata)
```

AST · строки 18–23

```
19 Инициализирует — : CaptureDeviceId(InCaptureDeviceId) , TakeId(InTakeId) , Metadata(MoveTemp(InMetadata))
22 Пустое тело функции.
```

<a id="sym-855199"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/TakesView.cpp, строка 28 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogTakesView,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-855200"></a>

## UE::CaptureManager::EqualTo

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/TakesView.cpp, строка 33 · function

```
bool UE::CaptureManager::EqualTo(const TArray<ElementType> & InFirstArray,const TArray<OtherElementType> & InSecondArray,Predicate InPredicate)
```

AST · строки 33–59

```
35 Если (InFirstArray.Num() != InSecondArray.Num())
37   Возвращает false
40 Цикл — for (int64 Index = 0; Index < InFirstArray.Num(); ++Index)
42   Объявляет — bool bMatchFound = false;
43   Цикл — for (int64 OtherIndex = 0; OtherIndex < InSecondArray.Num(); ++OtherIndex)
45     Если (InPredicate(InFirstArray[Index], InSecondArray[OtherIndex]))
47       Записывает в bMatchFound значение true
48       Выходит из ближайшего цикла или switch — break;
52   Если (!bMatchFound)
54     Возвращает false
58 Возвращает true
```

<a id="sym-855201"></a>

## UE::CaptureManager::ToImageRotation

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/TakesView.cpp, строка 61 · function

```
EImageRotation UE::CaptureManager::ToImageRotation(EMediaOrientation InOrientation)
```

AST · строки 61–70

```
63 Выбор ветви — switch (InOrientation)
65   Ветка EMediaOrientation::CW90
65     Возвращает EImageRotation::CW_90
66   Ветка EMediaOrientation::CW180
66     Возвращает EImageRotation::CW_180
67   Ветка EMediaOrientation::CW270
67     Возвращает EImageRotation::CW_270
68   Ветка default
68     Возвращает EImageRotation::None
```

<a id="sym-855202"></a>

## STakesView::STakesView

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/TakesView.cpp, строка 77 · prototype

```
STakesView::STakesView()
```

Явное объявление · строки 77–77

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-855203"></a>

## STakesView::Construct

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/TakesView.cpp, строка 79 · function

```
void STakesView::Construct(const FArguments & InArgs,TSharedRef<UE::CaptureManager::FIngestPipelineManager> InIngestPipelineManager,TSharedRef<UE::CaptureManager::FIngestJobSettingsManager> InIngestJobsSettingsManager,TUniquePtr<FGetCurrentSelectionDelegate> InGetCurrentSelectionDelegate)
```

AST · строки 79–212

```
86 Записывает в GetCurrentSelectionDelegate значение MoveTemp(InGetCurrentSelectionDelegate)
87 Вызывает check(GetCurrentSelectionDelegate)
89 Записывает в IngestPipelineManager значение InIngestPipelineManager.ToSharedPtr()
90 Записывает в IngestJobSettingsManager значение InIngestJobsSettingsManager.ToSharedPtr()
91 Записывает в OnAddTakesToIngestQueue значение InArgs._OnAddTakesToIngestQueue
92 Записывает в OnRefreshTakes значение InArgs._OnRefreshTakes
93 Записывает в CurrentPipeline значение IngestPipelineManager->GetSelectedPipeline()
95 Объявляет — const TArray<UE::CaptureManager::FPipelineDetails>& Pipelines = IngestPipelineManager->GetPipelines();
96 Перебор — for (const UE::CaptureManager::FPipelineDetails& Pipeline : Pipelines)
98   Вызывает PipelineNames.Emplace(MakeShared<FText>(Pipeline.DisplayName))
101 Записывает в RefreshButton значение SNew(SPositiveActionButton) .Icon(FAppStyle::Get().GetBrush("Icons.Refresh")) .ToolTipText(LOCTEXT("RefreshTakes_Tooltip", "Refresh takes for the selected device")) .OnClicked(this, &STakesView::OnRefreshButtonClicked)
106 Записывает в AddToQueueButton значение SNew(SPositiveActionButton) .Icon(FAppStyle::Get().GetBrush("Icons.Plus")) .Text(LOCTEXT("AddToQueueText", "Add to Queue")) .ToolTipText(LOCTEXT("AddToQueue_Tooltip", "Add selected takes to the ingest jobs list")) .OnClicked(this, &STakesView::OnAddToQueueButtonClicked)
112 Объявляет — IContentBrowserSingleton& ContentBrowser = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser").Get();
113 Объявляет — static const FSlateBrush* CachedImage = FAppStyle::Get().GetBrush("UnrealCircle.Thick");
115 Объявляет — FAssetPickerConfig TakesPickerConfig = InArgs._TakesPickerConfig;
117 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .VAlign(EVerticalAlignment::VAlign_Bottom) .AutoHeight() .Padding(2.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(2.0f) .AutoWidth() .VAlign(EVerticalAlignment::VAlign_Center) [ RefreshButton.ToSharedRef() ] + SHorizontalBox::Slot() .Padding(2.0f) .AutoWidth() .VAlign(EVerticalAlignment::VAlign_Center) [ SNew(STextBlock) .Text(JobPipelineText) ] + SHorizontalBox::Slot() .Padding(2.0f) .HAlign(EHorizontalAlignment::HAlign_Fill) .VAlign(EVerticalAlignment::VAlign_Center) [ SNew(SComboBox<TSharedRef<FText>>) .OptionsSource(&PipelineNames) .OnGenerateWidget(this, &STakesView::OnGeneratePipelineNameWidget) .OnSelectionChanged(this, &STakesView::OnPipelineSelectionChanged) .Content() [ SNew(STextBlock) .MinDesiredWidth(200) .Text_Lambda( [this]() { return CurrentPipeline.DisplayName; } ) .ToolTipText_Lambda( [this]() { return CurrentPipeline.ToolTip; } ) ] ] + SHorizontalBox::Slot() .Padding(2.0f) .AutoWidth() .VAlign(EVerticalAlignment::VAlign_Center) [ AddToQueueButton.ToSharedRef() ] ] + SVerticalBox::Slot() [ SNew(SOverlay) +SOverlay::Slot() [ ContentBrowser.CreateAssetPicker(TakesPickerConfig) ] +SOverlay::Slot() .VAlign(EVerticalAlignment::VAlign_Bottom) .HAlign(EHorizontalAlignment::HAlign_Right) [ SAssignNew(LoadingBox, SHorizontalBox) .Visibility(EVisibility::Hidden) + SHorizontalBox::Slot() .AutoWidth() .VAlign(EVerticalAlignment::VAlign_Center) .HAlign(EHorizontalAlignment::HAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("LoadingTakesText", "Detecting takes...")) ] + SHorizontalBox::Slot() .Padding(4.0) .AutoWidth() .VAlign(EVerticalAlignment::VAlign_Center) .HAlign(EHorizontalAlignment::HAlign_Center) [ SNew(SCircularThrobber) .Period(0.3f) .Radius(10) .PieceImage(FCoreStyle::Get().GetBrush("Throbber.CircleChunk.Small")) ] ] ] ]
```

<a id="sym-855204"></a>

## STakesView::Construct::__anon71cc26900102

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/TakesView.cpp, строка 156 · function

```
STakesView::Construct::__anon71cc26900102()
```

Лямбда AST · строки 156–158

```
155 Захват лямбды — [this]
157 Возвращает CurrentPipeline.DisplayName
```

<a id="sym-855205"></a>

## STakesView::Construct::__anon71cc26900202

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/TakesView.cpp, строка 162 · function

```
STakesView::Construct::__anon71cc26900202()
```

Лямбда AST · строки 162–164

```
161 Захват лямбды — [this]
163 Возвращает CurrentPipeline.ToolTip
```

<a id="sym-855206"></a>

## STakesView::SetAddToQueueButtonEnabled

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/TakesView.cpp, строка 214 · function

```
void STakesView::SetAddToQueueButtonEnabled(const bool bIsEnabled)
```

AST · строки 214–222

```
216 Вызывает check(AddToQueueButton)
218 Если (AddToQueueButton)
220   Вызывает AddToQueueButton->SetEnabled(bIsEnabled)
```

<a id="sym-855207"></a>

## STakesView::UpdateTakeListStarted

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/TakesView.cpp, строка 224 · function

```
void STakesView::UpdateTakeListStarted()
```

AST · строки 224–228

```
226 Вызывает LoadingBox->SetVisibility(EVisibility::Visible)
227 Вызывает RefreshButton->SetEnabled(false)
```

<a id="sym-855208"></a>

## STakesView::UpdateTakeListFinished

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/TakesView.cpp, строка 230 · function

```
void STakesView::UpdateTakeListFinished()
```

AST · строки 230–234

```
232 Вызывает LoadingBox->SetVisibility(EVisibility::Hidden)
233 Вызывает RefreshButton->SetEnabled(true)
```

<a id="sym-855209"></a>

## STakesView::GetSelectedTakeAssets

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/TakesView.cpp, строка 236 · function

```
TArray<TObjectPtr<UTakeVirtualAsset>> STakesView::GetSelectedTakeAssets() const
```

AST · строки 236–261

```
238 Вызывает check(GetCurrentSelectionDelegate)
240 Если (!GetCurrentSelectionDelegate)
242   Возвращает {}
245 Объявляет — const TArray<FAssetData> SelectedAssetDatas = GetCurrentSelectionDelegate->Execute();
247 Объявляет — TArray<TObjectPtr<UTakeVirtualAsset>> TakeAssets;
248 Вызывает TakeAssets.Reserve(SelectedAssetDatas.Num())
250 Перебор — for (const FAssetData& AssetData : SelectedAssetDatas)
252   Объявляет — TObjectPtr<UTakeVirtualAsset> TakeAsset(Cast<UTakeVirtualAsset>(AssetData.GetAsset()));
254   Если (TakeAsset)
256     Вызывает TakeAssets.Emplace(MoveTemp(TakeAsset))
260 Возвращает TakeAssets
```

<a id="sym-855210"></a>

## STakesView::OnRefreshButtonClicked

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/TakesView.cpp, строка 263 · function

```
FReply STakesView::OnRefreshButtonClicked()
```

AST · строки 263–268

```
265 Вызывает OnRefreshTakes.ExecuteIfBound()
267 Возвращает FReply::Handled()
```

<a id="sym-855211"></a>

## STakesView::OnAddToQueueButtonClicked

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/TakesView.cpp, строка 270 · function

```
FReply STakesView::OnAddToQueueButtonClicked()
```

AST · строки 270–296

```
272 Вызывает check(IngestJobSettingsManager)
274 Если (IngestJobSettingsManager)
276   Объявляет — TArray<TObjectPtr<UTakeVirtualAsset>> SelectedTakeAssets = GetSelectedTakeAssets();
280   Вызывает SelectedTakeAssets.Sort( [](const UTakeVirtualAsset& LeftItem, const UTakeVirtualAsset& RightItem) { return LeftItem.Metadata.DateTime.Get(FDateTime()) < RightItem.Metadata.DateTime.Get(FDateTime()); } )
287   Объявляет — const TStrongObjectPtr<const UIngestJobSettings> DefaultSettings(NewObject<UIngestJobSettings>());
289   Если (DefaultSettings)
291     Вызывает OnAddTakesToIngestQueue.ExecuteIfBound(MoveTemp(SelectedTakeAssets), *DefaultSettings)
295 Возвращает FReply::Handled()
```

<a id="sym-855212"></a>

## STakesView::OnAddToQueueButtonClicked::__anon71cc26900302

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/TakesView.cpp, строка 282 · function

```
STakesView::OnAddToQueueButtonClicked::__anon71cc26900302(const UTakeVirtualAsset& LeftItem, const UTakeVirtualAsset& RightItem)
```

Лямбда AST · строки 282–284

```
281 Захват лямбды — []
283 Возвращает LeftItem.Metadata.DateTime.Get(FDateTime()) < RightItem.Metadata.DateTime.Get(FDateTime())
```

<a id="sym-855213"></a>

## STakesView::OnGeneratePipelineNameWidget

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/TakesView.cpp, строка 298 · function

```
TSharedRef<SWidget> STakesView::OnGeneratePipelineNameWidget(TSharedRef<FText> InText)
```

AST · строки 298–315

```
300 Вызывает check(IngestPipelineManager)
302 Если (TOptional<UE::CaptureManager::FPipelineDetails> MaybePipeline = IngestPipelineManager->GetPipelineByDisplayName(*InText))
304   Объявляет — UE::CaptureManager::FPipelineDetails Pipeline = MoveTemp(MaybePipeline.GetValue());
305   Объявляет — FText Tooltip = Pipeline.ToolTip;
306   Объявляет — FText DisplayName = Pipeline.DisplayName;
308   Возвращает SNew(STextBlock) .Text(DisplayName) .ToolTipText(Tooltip)
313 Вызывает check(false)
314 Возвращает SNullWidget::NullWidget
```

<a id="sym-855214"></a>

## STakesView::OnPipelineSelectionChanged

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/TakesView.cpp, строка 317 · function

```
void STakesView::OnPipelineSelectionChanged(TSharedPtr<FText> InText,ESelectInfo::Type InSelectType)
```

AST · строки 317–325

```
319 Вызывает check(IngestPipelineManager)
321 Если (TOptional<UE::CaptureManager::FPipelineDetails> SelectedPipeline = IngestPipelineManager->SelectPipelineByDisplayName(*InText))
323   Записывает в CurrentPipeline значение SelectedPipeline.GetValue()
```

<a id="sym-855215"></a>

## FTakesView::CreateTakeAssetsDataForCaptureDevice

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/TakesView.cpp, строка 327 · function

```
TArray<FAssetData> FTakesView::CreateTakeAssetsDataForCaptureDevice(TOptional<FString> InCaptureDeviceName)
```

AST · строки 327–356

```
329 Объявляет — using namespace UE::CaptureManager;
331 Объявляет — TArray<TObjectPtr<UTakeVirtualAsset>> SelectedDevicesTakesArray;
333 Объявляет — TSharedPtr<FCaptureManagerPanelController> Controller = PanelController.Pin();
334 Если (Controller)
336   Перебор — for (TPair<FGuid, TArray<TUniqueObjectPtr<UTakeVirtualAsset>>>& DeviceIdTakeTuple : CaptureDeviceTakesMap)
338     Объявляет — FGuid CaptureDeviceId = DeviceIdTakeTuple.Key;
339     Объявляет — TObjectPtr<ULiveLinkDevice> Device = Controller->GetCaptureDevice(CaptureDeviceId);
341     Если (!InCaptureDeviceName.IsSet() || Device.GetName() == InCaptureDeviceName.GetValue())
343       Объявляет — TArray<TObjectPtr<UTakeVirtualAsset>> Takes;
345       Перебор — for (TUniqueObjectPtr<UTakeVirtualAsset>& Take : DeviceIdTakeTuple.Value)
347         Вызывает Takes.Add(TObjectPtr<UTakeVirtualAsset>(Take.Get()))
350       Вызывает SelectedDevicesTakesArray.Append(MoveTemp(Takes))
355 Возвращает CreateTakeAssetsData(SelectedDevicesTakesArray)
```

<a id="sym-855216"></a>

## FTakesView::CreateTakeAssetsData

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/TakesView.cpp, строка 358 · function

```
TArray<FAssetData> FTakesView::CreateTakeAssetsData(const TArray<TObjectPtr<UTakeVirtualAsset>> & InSelectedCaptureDevicesTakesArray)
```

AST · строки 358–370

```
360 Объявляет — TArray<FAssetData> TakeAssetsData;
361 Перебор — for (const TObjectPtr<UTakeVirtualAsset>& TakeItem : InSelectedCaptureDevicesTakesArray)
363   Объявляет — FAssetData TakeAssetData(TakeItem.Get());
364   Записывает в TakeAssetData.AssetClassPath значение FTopLevelAssetPath(*(TakeItem->GetPackage()->GetName()), *TakeItem->GetName())
366   Вызывает TakeAssetsData.Add(TakeAssetData)
369 Возвращает TakeAssetsData
```

<a id="sym-855217"></a>

## FTakesView::FTakesView

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/TakesView.cpp, строка 372 · function

```
FTakesView::FTakesView(TWeakPtr<FCaptureManagerPanelController> InController)
```

AST · строки 372–376

```
372 Инициализирует — : PanelController(InController)
375 Вызывает CreateTakesView()
```

<a id="sym-855218"></a>

## FTakesView::AddTakesToIngestQueue

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/TakesView.cpp, строка 379 · function

```
void FTakesView::AddTakesToIngestQueue(const TArray<TObjectPtr<UTakeVirtualAsset>> & InTakeAssets,const UIngestJobSettings & InJobSettings)
```

AST · строки 379–435

```
381 Объявляет — using namespace UE::CaptureManager;
383 Объявляет — TSharedPtr<FCaptureManagerPanelController> Controller = PanelController.Pin();
385 Если (!Controller)
387   Вызывает UE_LOGF(LogTakesView, Error, "Failed to add takes to the ingest queue, controller is not available")
388   Завершает вызов без значения
391 Объявляет — TArray<TSharedRef<FIngestJob>> IngestJobs;
392 Вызывает IngestJobs.Reserve(InTakeAssets.Num())
394 Объявляет — const FPipelineDetails Pipeline = Controller->GetIngestPipelineManager()->GetSelectedPipeline();
395 Перебор — for (const TObjectPtr<UTakeVirtualAsset>& TakeAsset : InTakeAssets)
397   Объявляет — EImageRotation ImageRotationToApply = InJobSettings.ImageRotation;
398   Если (!TakeAsset->Metadata.Video.IsEmpty() && TakeAsset->Metadata.Video[0].Orientation.IsSet())
400     Записывает в ImageRotationToApply значение ToImageRotation(UE::CaptureManager::ToUprightRotation(TakeAsset->Metadata.Video[0].Orientation.GetValue()))
404   Объявляет — FIngestJob::FSettings IngestJobSettings = { .WorkingDirectory = InJobSettings.WorkingDirectory.Path, .DownloadFolder = InJobSettings.DownloadFolder.Path, .VideoSettings = { .Format = InJobSettings.ImageFormat, .FileNamePrefix = InJobSettings.ImageFileNamePrefix, .ImagePixelFormat = InJobSettings.ImagePixelFormat, .ImageRotation = ImageRotationToApply }, .AudioSettings = { .Format = InJobSettings.AudioFormat, .FileNamePrefix = InJobSettings.AudioFileNamePrefix }, .UploadHostName = InJobSettings.UploadHostName };
423   Вызывает IngestJobs.Emplace(MakeShared<FIngestJob>(TakeAsset->CaptureDeviceId, TakeAsset->TakeId, TakeAsset->Metadata, Pipeline.PipelineConfig, MoveTemp(IngestJobSettings)))
426 Объявляет — const int32 ExpectedNumAdded = IngestJobs.Num();
428 Объявляет — TSharedRef<SIngestJobProcessor> IngestJobProcessor = Controller->GetIngestJobProcessorWidget();
429 Объявляет — const int32 NumAdded = IngestJobProcessor->AddJobs(MoveTemp(IngestJobs));
431 Если (NumAdded != ExpectedNumAdded)
433   Вызывает UE_LOGF(LogTakesView, Error, "Some ingest jobs were not added to the queue (%d out of %d added)", NumAdded, ExpectedNumAdded)
```

<a id="sym-855219"></a>

## FTakesView::Refresh

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/TakesView.cpp, строка 437 · function

```
void FTakesView::Refresh()
```

AST · строки 437–488

```
439 Объявляет — using namespace UE::CaptureManager;
441 Объявляет — TSharedPtr<FCaptureManagerPanelController> Controller = PanelController.Pin();
442 Если (Controller)
444   Объявляет — bool bHasQueuedJobs = false;
445   Объявляет — const uint32 JobsToCount = static_cast<uint32>(UE::CaptureManager::FIngestJob::EProcessingState::Pending) | static_cast<uint32>(UE::CaptureManager::FIngestJob::EProcessingState::Running);
448   Объявляет — TSharedRef<UE::CaptureManager::SIngestJobProcessor> IngestJobProcessor = Controller->GetIngestJobProcessorWidget();
449   Если (SelectedItem.IsValid() && SelectedItem->Implements<ULiveLinkDeviceCapability_Ingest>())
451     Объявляет — const FGuid DeviceId = SelectedItem->GetDeviceId();
452     Записывает в bHasQueuedJobs значение IngestJobProcessor->CountQueuedDeviceJobs(DeviceId, JobsToCount) > 0
454   Иначе
457     Перебор — for (const TObjectPtr<ULiveLinkDevice>& Device : Controller->GetCaptureDevices())
459       Если (IngestJobProcessor->CountQueuedDeviceJobs(Device->GetDeviceId(), JobsToCount) > 0)
461         Записывает в bHasQueuedJobs значение true
462         Выходит из ближайшего цикла или switch — break;
467   Если (bHasQueuedJobs)
469     Объявляет — const FText ConfirmationTitle = LOCTEXT("ClearAffectedDeviceJobsTitle", "Remove queued takes?");
470     Объявляет — const FText ConfirmationMessage = LOCTEXT("ClearAffectedDeviceJobsMessage", "Refreshing will remove takes queued for ingest and cancel in progress ingest jobs. Do you wish to proceed with the refresh?");
471     Объявляет — EAppReturnType::Type Answer = FMessageDialog::Open(EAppMsgType::YesNo, ConfirmationMessage, ConfirmationTitle);
472     Если (Answer == EAppReturnType::No)
475       Завершает вызов без значения
480 Если (SelectedItem.IsValid() && SelectedItem->Implements<ULiveLinkDeviceCapability_Ingest>())
482   Вызывает RefreshSingleDevice(SelectedItem.Get())
484 Иначе
486   Вызывает RefreshAllDevices()
```

<a id="sym-855220"></a>

## FTakesView::RefreshSingleDevice

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/TakesView.cpp, строка 490 · function

```
void FTakesView::RefreshSingleDevice(TObjectPtr<ULiveLinkDevice> InDevice)
```

AST · строки 490–508

```
492 Вызывает ResetTakesCache(InDevice->GetDeviceId())
494 Объявляет — TSharedPtr<FCaptureManagerPanelController> Controller = PanelController.Pin();
496 Если (!Controller)
498   Завершает вызов без значения
501 Вызывает TakesTileView->UpdateTakeListStarted()
503 Объявляет — FIngestUpdateTakeListCallback Callback = FIngestUpdateTakeListCallback::Type::CreateRaw(this, &FTakesView::UpdateTakeListCallback, InDevice->GetDeviceId());
506 Объявляет — TSharedRef<FUpdateTakeListManager> UpdateTakeListManager = Controller->GetUpdateTakeListManager();
507 Вызывает UpdateTakeListManager->UpdateTakeListForDevice(InDevice->GetDeviceId(), MoveTemp(Callback))
```

<a id="sym-855221"></a>

## FTakesView::RefreshAllDevices

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/TakesView.cpp, строка 510 · function

```
void FTakesView::RefreshAllDevices()
```

AST · строки 510–523

```
512 Объявляет — TSharedPtr<FCaptureManagerPanelController> Controller = PanelController.Pin();
514 Если (!Controller)
516   Завершает вызов без значения
519 Перебор — for (const TObjectPtr<ULiveLinkDevice>& Device : Controller->GetCaptureDevices())
521   Вызывает RefreshSingleDevice(Device)
```

<a id="sym-855222"></a>

## FTakesView::UpdateTakeListCallback

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/TakesView.cpp, строка 525 · function

```
void FTakesView::UpdateTakeListCallback(TArray<UE::CaptureManager::FTakeId> InTakeIds,FGuid InCaptureDeviceId)
```

AST · строки 525–550

```
527 Объявляет — using namespace UE::CaptureManager;
529 Вызывает check(IsInGameThread())
531 Вызывает TakesTileView->UpdateTakeListFinished()
533 Объявляет — TArray<TUniqueObjectPtr<UTakeVirtualAsset>>* Found = CaptureDeviceTakesMap.Find(InCaptureDeviceId);
534 Если (!Found)
536   Завершает вызов без значения
539 Объявляет — const TArray<TUniqueObjectPtr<UTakeVirtualAsset>>& TakeAssets = *Found;
541 Если (TakeAssets.IsEmpty() && !InTakeIds.IsEmpty())
543   Объявляет — TArray<TUniqueObjectPtr<UTakeVirtualAsset>> TakeObjects = MakeTakeObjects(InCaptureDeviceId, InTakeIds);
545   Вызывает CaptureDeviceTakesMap.Add(InCaptureDeviceId, MoveTemp(TakeObjects))
547   Вызывает RefreshTakesViewDelegate.ExecuteIfBound(true)
548   Завершает вызов без значения
```

<a id="sym-855223"></a>

## FTakesView::ResetTakesCache

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/TakesView.cpp, строка 552 · function

```
void FTakesView::ResetTakesCache(FGuid InCaptureDeviceId)
```

AST · строки 552–568

```
554 Если (CaptureDeviceTakesMap.Contains(InCaptureDeviceId))
556   Объявляет — TSharedPtr<FCaptureManagerPanelController> Controller = PanelController.Pin();
557   Если (Controller)
559     Объявляет — TSharedRef<UE::CaptureManager::SIngestJobProcessor> IngestJobProcessor = Controller->GetIngestJobProcessorWidget();
560     Вызывает IngestJobProcessor->RemoveJobsForDevice(InCaptureDeviceId)
562   Вызывает CaptureDeviceTakesMap[InCaptureDeviceId].Empty()
564 Иначе
566   Вызывает CaptureDeviceTakesMap.Add(InCaptureDeviceId)
```

<a id="sym-855224"></a>

## FTakesView::CreateTakesView

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/TakesView.cpp, строка 570 · function

```
void FTakesView::CreateTakesView()
```

AST · строки 570–622

```
572 Объявляет — TSharedPtr<FCaptureManagerPanelController> Controller = PanelController.Pin();
574 Если (!Controller)
576   Завершает вызов без значения
579 Объявляет — TSharedRef<UE::CaptureManager::FIngestPipelineManager> IngestPipelineManager = Controller->GetIngestPipelineManager();
580 Объявляет — TSharedRef<UE::CaptureManager::FIngestJobSettingsManager> IngestJobSettingsManager = Controller->GetIngestJobSettingsManager();
582 Объявляет — TUniquePtr<FGetCurrentSelectionDelegate> GetCurrentSelectionDelegate = MakeUnique<FGetCurrentSelectionDelegate>();
584 Объявляет — FAssetPickerConfig TakesPickerConfig;
586 Записывает в TakesPickerConfig.SelectionMode значение ESelectionMode::Multi
587 Записывает в TakesPickerConfig.InitialAssetViewType значение EAssetViewType::Tile
588 Записывает в TakesPickerConfig.bFocusSearchBoxWhenOpened значение true
589 Записывает в TakesPickerConfig.bAllowNullSelection значение false
590 Записывает в TakesPickerConfig.bShowBottomToolbar значение true
591 Записывает в TakesPickerConfig.bAutohideSearchBar значение false
592 Записывает в TakesPickerConfig.bAllowDragging значение false
593 Записывает в TakesPickerConfig.bCanShowClasses значение false
594 Записывает в TakesPickerConfig.bShowPathInColumnView значение false
595 Записывает в TakesPickerConfig.bSortByPathInColumnView значение false
596 Записывает в TakesPickerConfig.bShowTypeInColumnView значение false
597 Записывает в TakesPickerConfig.bForceShowEngineContent значение true
598 Записывает в TakesPickerConfig.bForceShowPluginContent значение true
599 Вызывает TakesPickerConfig.RefreshAssetViewDelegates.Add(&RefreshTakesViewDelegate)
600 Вызывает TakesPickerConfig.Filter.ClassPaths.Add(UTakeVirtualAsset::StaticClass()->GetClassPathName())
601 Записывает в TakesPickerConfig.Filter.bRecursiveClasses значение true
602 Записывает в TakesPickerConfig.Filter.bRecursivePaths значение true
603 Вызывает TakesPickerConfig.GetCurrentSelectionDelegates.Add(GetCurrentSelectionDelegate.Get())
605 Записывает в TakesPickerConfig.OnGetCustomSourceAssets значение FOnGetCustomSourceAssets::CreateLambda([this](const FARFilter& SourceFilter, TArray<FAssetData>& OutAssets) { TOptional<FString> CaptureDeviceName; if (SelectedItem.IsValid()) { CaptureDeviceName = SelectedItem->GetName(); } OutAssets = CreateTakeAssetsDataForCaptureDevice(CaptureDeviceName); })
618 Вызывает SAssignNew(TakesTileView, STakesView, MoveTemp(IngestPipelineManager), MoveTemp(IngestJobSettingsManager), MoveTemp(GetCurrentSelectionDelegate)) .OnAddTakesToIngestQueue_Raw(this, &FTakesView::AddTakesToIngestQueue) .OnRefreshTakes_Raw(this, &FTakesView::Refresh) .TakesPickerConfig(TakesPickerConfig)
```

<a id="sym-855225"></a>

## FTakesView::CreateTakesView::__anon71cc26900402

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/TakesView.cpp, строка 607 · function

```
FTakesView::CreateTakesView::__anon71cc26900402(const FARFilter& SourceFilter, TArray<FAssetData>& OutAssets)
```

Лямбда AST · строки 607–615

```
606 Захват лямбды — [this]
608 Объявляет — TOptional<FString> CaptureDeviceName;
609 Если (SelectedItem.IsValid())
611   Записывает в CaptureDeviceName значение SelectedItem->GetName()
614 Записывает в OutAssets значение CreateTakeAssetsDataForCaptureDevice(CaptureDeviceName)
```

<a id="sym-855226"></a>

## FTakesView::CaptureDeviceStarted

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/TakesView.cpp, строка 624 · function

```
void FTakesView::CaptureDeviceStarted(FGuid InCaptureDeviceId)
```

AST · строки 624–649

```
626 Вызывает AsyncTask(ENamedThreads::GameThread, [this, Controller = PanelController.Pin(), InCaptureDeviceId]() { if (!Controller) { return; } using namespace UE::CaptureManager; TObjectPtr<ULiveLinkDevice> Device = Controller->GetCaptureDevice(InCaptureDeviceId); if (!Device) { return; } if (!Device->Implements<ULiveLinkDeviceCapability_Ingest>()) { return; } RefreshSingleDevice(Device); })
```

<a id="sym-855227"></a>

## FTakesView::CaptureDeviceStarted::__anon71cc26900502

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/TakesView.cpp, строка 627 · function

```
FTakesView::CaptureDeviceStarted::__anon71cc26900502()
```

Лямбда AST · строки 627–648

```
626 Захват лямбды — [this, Controller = PanelController.Pin(), InCaptureDeviceId]
628 Если (!Controller)
630   Завершает вызов без значения
633 Объявляет — using namespace UE::CaptureManager;
635 Объявляет — TObjectPtr<ULiveLinkDevice> Device = Controller->GetCaptureDevice(InCaptureDeviceId);
637 Если (!Device)
639   Завершает вызов без значения
642 Если (!Device->Implements<ULiveLinkDeviceCapability_Ingest>())
644   Завершает вызов без значения
647 Вызывает RefreshSingleDevice(Device)
```

<a id="sym-855228"></a>

## FTakesView::CaptureDeviceStopped

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/TakesView.cpp, строка 651 · function

```
void FTakesView::CaptureDeviceStopped(FGuid InCaptureDeviceId)
```

AST · строки 651–672

```
653 Вызывает AsyncTask(ENamedThreads::GameThread, [this, Controller = PanelController.Pin(), InCaptureDeviceId]() { if (!Controller) { return; } using namespace UE::CaptureManager; TObjectPtr<ULiveLinkDevice> Device = Controller->GetCaptureDevice(InCaptureDeviceId); if (!Device) { return; } CaptureDeviceTakesMap.Remove(InCaptureDeviceId); RefreshTakesViewDelegate.ExecuteIfBound(true); })
```

<a id="sym-855229"></a>

## FTakesView::CaptureDeviceStopped::__anon71cc26900602

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/TakesView.cpp, строка 654 · function

```
FTakesView::CaptureDeviceStopped::__anon71cc26900602()
```

Лямбда AST · строки 654–671

```
653 Захват лямбды — [this, Controller = PanelController.Pin(), InCaptureDeviceId]
655 Если (!Controller)
657   Завершает вызов без значения
660 Объявляет — using namespace UE::CaptureManager;
662 Объявляет — TObjectPtr<ULiveLinkDevice> Device = Controller->GetCaptureDevice(InCaptureDeviceId);
664 Если (!Device)
666   Завершает вызов без значения
669 Вызывает CaptureDeviceTakesMap.Remove(InCaptureDeviceId)
670 Вызывает RefreshTakesViewDelegate.ExecuteIfBound(true)
```

<a id="sym-855230"></a>

## FTakesView::CaptureDeviceAdded

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/TakesView.cpp, строка 674 · function

```
void FTakesView::CaptureDeviceAdded(ULiveLinkDevice * InDevice)
```

AST · строки 674–802

```
676 Вызывает AsyncTask(ENamedThreads::GameThread, [this, Controller = PanelController.Pin(), Device = TStrongObjectPtr<ULiveLinkDevice>(InDevice)]() { if (!Controller) { return; } using namespace UE::CaptureManager; if (!Device) { return; } if (!Device->Implements<ULiveLinkDeviceCapability_Ingest>()) { return; } FString PackageName = GetTransientPackage()->GetPathName() / OuterPackageName; UPackage* Package = FindPackage(nullptr, *PackageName); if (!Package) { Package = CreatePackage(*PackageName); } TScriptInterface<ILiveLinkDeviceCapability_Ingest> CapabilityInterface(Device.Get()); FGuid CaptureDeviceId = Device->GetDeviceId(); CapabilityInterface->SubscribeToEvent(FString(FIngestCapability_TakeAddedEvent::Name), FCaptureEventHandler([this, CaptureDeviceId](TSharedPtr<const FCaptureEvent> InTakeAddedEvent) { check(IsInGameThread()); TSharedPtr<const FIngestCapability_TakeAddedEvent> Event = StaticCastSharedPtr<const FIngestCapability_TakeAddedEvent>(InTakeAddedEvent); TArray<FTakeId> TakeIds = { Event->TakeId }; TArray<TUniqueObjectPtr<UTakeVirtualAsset>> NewTakeObject = MakeTakeObjects(CaptureDeviceId, { TakeIds }); if (NewTakeObject.IsEmpty()) { return; } if (TArray<TUniqueObjectPtr<UTakeVirtualAsset>>* TakeObjects = CaptureDeviceTakesMap.Find(CaptureDeviceId)) { TakeObjects->Append(MoveTemp(NewTakeObject)); RefreshTakesViewDelegate.ExecuteIfBound(true); } })); CapabilityInterface->SubscribeToEvent(FString(FIngestCapability_TakeUpdatedEvent::Name), FCaptureEventHandler([this, CaptureDeviceId, CapabilityInterface](TSharedPtr<const FCaptureEvent> InTakeUpdatedEvent) { check(IsInGameThread()); TSharedPtr<const FIngestCapability_TakeUpdatedEvent> Event = StaticCastSharedPtr<const FIngestCapability_TakeUpdatedEvent>(InTakeUpdatedEvent); auto FindPredicate = [TakeId = Event->TakeId](const TUniqueObjectPtr<UTakeVirtualAsset>& InTakeObject) { return InTakeObject->TakeId == TakeId; }; TArray<TUniqueObjectPtr<UTakeVirtualAsset>>* MaybeTakeObjects = CaptureDeviceTakesMap.Find(CaptureDeviceId); if (!MaybeTakeObjects) { return; } TUniqueObjectPtr<UTakeVirtualAsset>* MaybeTakeObject = MaybeTakeObjects->FindByPredicate(FindPredicate); if (!MaybeTakeObject) { return; } TUniqueObjectPtr<UTakeVirtualAsset>& TakeObject = *MaybeTakeObject; TOptional<FTakeMetadata> TakeInfoOpt = CapabilityInterface->GetTakeMetadata(Event->TakeId); if (!TakeInfoOpt.IsSet()) { return; } FTakeMetadata TakeInfo = TakeInfoOpt.GetValue(); TakeObject->CaptureDeviceId = CaptureDeviceId; TakeObject->TakeId = Event->TakeId; TakeObject->Metadata = MoveTemp(TakeInfo); TOptional<FTakeThumbnail> TakeThumbnail = CreateThumbnail(TakeObject->Metadata.Thumbnail); if (TakeThumbnail.IsSet()) { TakeObject->Thumbnail = MoveTemp(TakeThumbnail.GetValue()); } RefreshTakesViewDelegate.ExecuteIfBound(true); })); CapabilityInterface->SubscribeToEvent(FString(FIngestCapability_TakeRemovedEvent::Name), FCaptureEventHandler([this, CaptureDeviceId](TSharedPtr<const FCaptureEvent> InTakeRemovedEvent) { check(IsInGameThread()); TSharedPtr<const FIngestCapability_TakeRemovedEvent> Event = StaticCastSharedPtr<const FIngestCapability_TakeRemovedEvent>(InTakeRemovedEvent); if (TArray<TUniqueObjectPtr<UTakeVirtualAsset>>* TakeObjects = CaptureDeviceTakesMap.Find(CaptureDeviceId)) { int32 NumRemoved = TakeObjects->RemoveAll([this, TakeId = Event->TakeId](const TUniqueObjectPtr<UTakeVirtualAsset>& InObject) { return InObject->TakeId == TakeId; }); if (NumRemoved > 0) { RefreshTakesViewDelegate.ExecuteIfBound(true); } } })); })
```

<a id="sym-855231"></a>

## FTakesView::CaptureDeviceAdded::__anon71cc26900702

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/TakesView.cpp, строка 677 · function

```
FTakesView::CaptureDeviceAdded::__anon71cc26900702()
```

Лямбда AST · строки 677–801

```
676 Захват лямбды — [this, Controller = PanelController.Pin(), Device = TStrongObjectPtr<ULiveLinkDevice>(InDevice)]
678 Если (!Controller)
680   Завершает вызов без значения
683 Объявляет — using namespace UE::CaptureManager;
685 Если (!Device)
687   Завершает вызов без значения
690 Если (!Device->Implements<ULiveLinkDeviceCapability_Ingest>())
692   Завершает вызов без значения
695 Объявляет — FString PackageName = GetTransientPackage()->GetPathName() / OuterPackageName;
696 Объявляет — UPackage* Package = FindPackage(nullptr, *PackageName);
697 Если (!Package)
699   Записывает в Package значение CreatePackage(*PackageName)
702 Объявляет — TScriptInterface<ILiveLinkDeviceCapability_Ingest> CapabilityInterface(Device.Get());
704 Объявляет — FGuid CaptureDeviceId = Device->GetDeviceId();
706 Вызывает CapabilityInterface->SubscribeToEvent(FString(FIngestCapability_TakeAddedEvent::Name), FCaptureEventHandler([this, CaptureDeviceId](TSharedPtr<const FCaptureEvent> InTakeAddedEvent) { check(IsInGameThread()); TSharedPtr<const FIngestCapability_TakeAddedEvent> Event = StaticCastSharedPtr<const FIngestCapability_TakeAddedEvent>(InTakeAddedEvent); TArray<FTakeId> TakeIds = { Event->TakeId }; TArray<TUniqueObjectPtr<UTakeVirtualAsset>> NewTakeObject = MakeTakeObjects(CaptureDeviceId, { TakeIds }); if (NewTakeObject.IsEmpty()) { return; } if (TArray<TUniqueObjectPtr<UTakeVirtualAsset>>* TakeObjects = CaptureDeviceTakesMap.Find(CaptureDeviceId)) { TakeObjects->Append(MoveTemp(NewTakeObject)); RefreshTakesViewDelegate.ExecuteIfBound(true); } }))
730 Вызывает CapabilityInterface->SubscribeToEvent(FString(FIngestCapability_TakeUpdatedEvent::Name), FCaptureEventHandler([this, CaptureDeviceId, CapabilityInterface](TSharedPtr<const FCaptureEvent> InTakeUpdatedEvent) { check(IsInGameThread()); TSharedPtr<const FIngestCapability_TakeUpdatedEvent> Event = StaticCastSharedPtr<const FIngestCapability_TakeUpdatedEvent>(InTakeUpdatedEvent); auto FindPredicate = [TakeId = Event->TakeId](const TUniqueObjectPtr<UTakeVirtualAsset>& InTakeObject) { return InTakeObject->TakeId == TakeId; }; TArray<TUniqueObjectPtr<UTakeVirtualAsset>>* MaybeTakeObjects = CaptureDeviceTakesMap.Find(CaptureDeviceId); if (!MaybeTakeObjects) { return; } TUniqueObjectPtr<UTakeVirtualAsset>* MaybeTakeObject = MaybeTakeObjects->FindByPredicate(FindPredicate); if (!MaybeTakeObject) { return; } TUniqueObjectPtr<UTakeVirtualAsset>& TakeObject = *MaybeTakeObject; TOptional<FTakeMetadata> TakeInfoOpt = CapabilityInterface->GetTakeMetadata(Event->TakeId); if (!TakeInfoOpt.IsSet()) { return; } FTakeMetadata TakeInfo = TakeInfoOpt.GetValue(); TakeObject->CaptureDeviceId = CaptureDeviceId; TakeObject->TakeId = Event->TakeId; TakeObject->Metadata = MoveTemp(TakeInfo); TOptional<FTakeThumbnail> TakeThumbnail = CreateThumbnail(TakeObject->Metadata.Thumbnail); if (TakeThumbnail.IsSet()) { TakeObject->Thumbnail = MoveTemp(TakeThumbnail.GetValue()); } RefreshTakesViewDelegate.ExecuteIfBound(true); }))
780 Вызывает CapabilityInterface->SubscribeToEvent(FString(FIngestCapability_TakeRemovedEvent::Name), FCaptureEventHandler([this, CaptureDeviceId](TSharedPtr<const FCaptureEvent> InTakeRemovedEvent) { check(IsInGameThread()); TSharedPtr<const FIngestCapability_TakeRemovedEvent> Event = StaticCastSharedPtr<const FIngestCapability_TakeRemovedEvent>(InTakeRemovedEvent); if (TArray<TUniqueObjectPtr<UTakeVirtualAsset>>* TakeObjects = CaptureDeviceTakesMap.Find(CaptureDeviceId)) { int32 NumRemoved = TakeObjects->RemoveAll([this, TakeId = Event->TakeId](const TUniqueObjectPtr<UTakeVirtualAsset>& InObject) { return InObject->TakeId == TakeId; }); if (NumRemoved > 0) { RefreshTakesViewDelegate.ExecuteIfBound(true); } } }))
```

<a id="sym-855232"></a>

## FTakesView::CaptureDeviceAdded::__anon71cc26900702::__anon71cc26900802

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/TakesView.cpp, строка 708 · function

```
FTakesView::CaptureDeviceAdded::__anon71cc26900702::__anon71cc26900802(TSharedPtr<const FCaptureEvent> InTakeAddedEvent)
```

Лямбда AST · строки 708–728

```
707 Захват лямбды — [this, CaptureDeviceId]
709 Вызывает check(IsInGameThread())
711 Объявляет — TSharedPtr<const FIngestCapability_TakeAddedEvent> Event = StaticCastSharedPtr<const FIngestCapability_TakeAddedEvent>(InTakeAddedEvent);
714 Объявляет — TArray<FTakeId> TakeIds = { Event->TakeId };
715 Объявляет — TArray<TUniqueObjectPtr<UTakeVirtualAsset>> NewTakeObject = MakeTakeObjects(CaptureDeviceId, { TakeIds });
717 Если (NewTakeObject.IsEmpty())
719   Завершает вызов без значения
722 Если (TArray<TUniqueObjectPtr<UTakeVirtualAsset>>* TakeObjects = CaptureDeviceTakesMap.Find(CaptureDeviceId))
724   Вызывает TakeObjects->Append(MoveTemp(NewTakeObject))
726   Вызывает RefreshTakesViewDelegate.ExecuteIfBound(true)
```

<a id="sym-855233"></a>

## FTakesView::CaptureDeviceAdded::__anon71cc26900702::__anon71cc26900902

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/TakesView.cpp, строка 732 · function

```
FTakesView::CaptureDeviceAdded::__anon71cc26900702::__anon71cc26900902(TSharedPtr<const FCaptureEvent> InTakeUpdatedEvent)
```

Лямбда AST · строки 732–778

```
731 Захват лямбды — [this, CaptureDeviceId, CapabilityInterface]
733 Вызывает check(IsInGameThread())
735 Объявляет — TSharedPtr<const FIngestCapability_TakeUpdatedEvent> Event = StaticCastSharedPtr<const FIngestCapability_TakeUpdatedEvent>(InTakeUpdatedEvent);
738 Объявляет — auto FindPredicate = [TakeId = Event->TakeId](const TUniqueObjectPtr<UTakeVirtualAsset>& InTakeObject) { return InTakeObject->TakeId == TakeId; };
744 Объявляет — TArray<TUniqueObjectPtr<UTakeVirtualAsset>>* MaybeTakeObjects = CaptureDeviceTakesMap.Find(CaptureDeviceId);
745 Если (!MaybeTakeObjects)
747   Завершает вызов без значения
750 Объявляет — TUniqueObjectPtr<UTakeVirtualAsset>* MaybeTakeObject = MaybeTakeObjects->FindByPredicate(FindPredicate);
751 Если (!MaybeTakeObject)
753   Завершает вызов без значения
756 Объявляет — TUniqueObjectPtr<UTakeVirtualAsset>& TakeObject = *MaybeTakeObject;
758 Объявляет — TOptional<FTakeMetadata> TakeInfoOpt = CapabilityInterface->GetTakeMetadata(Event->TakeId);
759 Если (!TakeInfoOpt.IsSet())
761   Завершает вызов без значения
764 Объявляет — FTakeMetadata TakeInfo = TakeInfoOpt.GetValue();
766 Записывает в TakeObject->CaptureDeviceId значение CaptureDeviceId
767 Записывает в TakeObject->TakeId значение Event->TakeId
768 Записывает в TakeObject->Metadata значение MoveTemp(TakeInfo)
770 Объявляет — TOptional<FTakeThumbnail> TakeThumbnail = CreateThumbnail(TakeObject->Metadata.Thumbnail);
772 Если (TakeThumbnail.IsSet())
774   Записывает в TakeObject->Thumbnail значение MoveTemp(TakeThumbnail.GetValue())
777 Вызывает RefreshTakesViewDelegate.ExecuteIfBound(true)
```

<a id="sym-855234"></a>

## FTakesView::CaptureDeviceAdded::__anon71cc26900702::__anon71cc26900902::__anon71cc26900a02

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/TakesView.cpp, строка 740 · function

```
FTakesView::CaptureDeviceAdded::__anon71cc26900702::__anon71cc26900902::__anon71cc26900a02(const TUniqueObjectPtr<UTakeVirtualAsset>& InTakeObject)
```

Лямбда AST · строки 740–742

```
739 Захват лямбды — [TakeId = Event->TakeId]
741 Возвращает InTakeObject->TakeId == TakeId
```

<a id="sym-855235"></a>

## FTakesView::CaptureDeviceAdded::__anon71cc26900702::__anon71cc26900b02

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/TakesView.cpp, строка 782 · function

```
FTakesView::CaptureDeviceAdded::__anon71cc26900702::__anon71cc26900b02(TSharedPtr<const FCaptureEvent> InTakeRemovedEvent)
```

Лямбда AST · строки 782–800

```
781 Захват лямбды — [this, CaptureDeviceId]
783 Вызывает check(IsInGameThread())
785 Объявляет — TSharedPtr<const FIngestCapability_TakeRemovedEvent> Event = StaticCastSharedPtr<const FIngestCapability_TakeRemovedEvent>(InTakeRemovedEvent);
788 Если (TArray<TUniqueObjectPtr<UTakeVirtualAsset>>* TakeObjects = CaptureDeviceTakesMap.Find(CaptureDeviceId))
790   Объявляет — int32 NumRemoved = TakeObjects->RemoveAll([this, TakeId = Event->TakeId](const TUniqueObjectPtr<UTakeVirtualAsset>& InObject) { return InObject->TakeId == TakeId; });
795   Если (NumRemoved > 0)
797     Вызывает RefreshTakesViewDelegate.ExecuteIfBound(true)
```

<a id="sym-855236"></a>

## FTakesView::CaptureDeviceAdded::__anon71cc26900702::__anon71cc26900b02::__anon71cc26900c02

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/TakesView.cpp, строка 791 · function

```
FTakesView::CaptureDeviceAdded::__anon71cc26900702::__anon71cc26900b02::__anon71cc26900c02(const TUniqueObjectPtr<UTakeVirtualAsset>& InObject)
```

Лямбда AST · строки 791–793

```
790 Захват лямбды — [this, TakeId = Event->TakeId]
792 Возвращает InObject->TakeId == TakeId
```

<a id="sym-855237"></a>

## FTakesView::CaptureDeviceRemoved

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/TakesView.cpp, строка 804 · function

```
void FTakesView::CaptureDeviceRemoved(ULiveLinkDevice * InDevice)
```

AST · строки 804–829

```
807 Вызывает AsyncTask(ENamedThreads::GameThread, [this, Controller = PanelController.Pin(), Device = TStrongObjectPtr<ULiveLinkDevice>(InDevice)]() { TScriptInterface<ILiveLinkDeviceCapability_Ingest> CapabilityInterface(Device.Get()); CapabilityInterface->UnsubscribeAll(); TSharedRef<UE::CaptureManager::SIngestJobProcessor> IngestJobProcessor = Controller->GetIngestJobProcessorWidget(); // There's a period between RunIngest and the assignment of the member context, during which Stop() may have
			// been called. If so, immediately terminate (as Cancel() will not be called otherwise).
			IngestJobProcessor->Stop(Device->GetDeviceId());
			

			int32 NumJobsRemoved = IngestJobProcessor->RemoveJobsForDevice(Device->GetDeviceId());
			if (NumJobsRemoved > 0)
			{
				UE_LOGF(LogTakesView, Display, "Device '%ls' removed. Removed %d corresponding ingest jobs from the queue.", *Device->GetDisplayName().ToString(), NumJobsRemoved); } CaptureDeviceTakesMap.Remove(Device->GetDeviceId()); RefreshTakesViewDelegate.ExecuteIfBound(true); })
```

<a id="sym-855238"></a>

## FTakesView::CaptureDeviceRemoved::__anon71cc26900d02

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/TakesView.cpp, строка 808 · function

```
FTakesView::CaptureDeviceRemoved::__anon71cc26900d02()
```

Лямбда AST · строки 808–828

```
807 Захват лямбды — [this, Controller = PanelController.Pin(), Device = TStrongObjectPtr<ULiveLinkDevice>(InDevice)]
809 Объявляет — TScriptInterface<ILiveLinkDeviceCapability_Ingest> CapabilityInterface(Device.Get());
811 Вызывает CapabilityInterface->UnsubscribeAll()
813 Объявляет — TSharedRef<UE::CaptureManager::SIngestJobProcessor> IngestJobProcessor = Controller->GetIngestJobProcessorWidget();
817 Вызывает IngestJobProcessor->Stop(Device->GetDeviceId())
820 Объявляет — int32 NumJobsRemoved = IngestJobProcessor->RemoveJobsForDevice(Device->GetDeviceId());
821 Если (NumJobsRemoved > 0)
823   Вызывает UE_LOGF(LogTakesView, Display, "Device '%ls' removed. Removed %d corresponding ingest jobs from the queue.", *Device->GetDisplayName().ToString(), NumJobsRemoved)
826 Вызывает CaptureDeviceTakesMap.Remove(Device->GetDeviceId())
827 Вызывает RefreshTakesViewDelegate.ExecuteIfBound(true)
```

<a id="sym-855239"></a>

## FTakesView::DeviceSelectionChanged

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/TakesView.cpp, строка 831 · function

```
void FTakesView::DeviceSelectionChanged(ULiveLinkDevice * InDevice)
```

AST · строки 831–835

```
833 Записывает в SelectedItem значение InDevice
834 Вызывает RefreshTakesViewDelegate.ExecuteIfBound(true)
```

<a id="sym-855240"></a>

## FTakesView::MakeTakeObjects

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/TakesView.cpp, строка 837 · function

```
TArray<TUniqueObjectPtr<UTakeVirtualAsset>> FTakesView::MakeTakeObjects(FGuid InCaptureDeviceId,TOptional<TArray<UE::CaptureManager::FTakeId>> InTakeIds)
```

AST · строки 837–910

```
839 Объявляет — TArray<TUniqueObjectPtr<UTakeVirtualAsset>> TakeObjects;
841 Объявляет — TSharedPtr<FCaptureManagerPanelController> Controller = PanelController.Pin();
842 Если (!Controller)
844   Возвращает TakeObjects
847 Объявляет — using namespace UE::CaptureManager;
849 Объявляет — TObjectPtr<ULiveLinkDevice> Device = Controller->GetCaptureDevice(InCaptureDeviceId);
851 Если (!Device)
853   Возвращает TakeObjects
856 Если (!Device->Implements<ULiveLinkDeviceCapability_Ingest>())
858   Возвращает TakeObjects
861 Объявляет — const FString& CaptureDeviceName = Device.GetName();
863 Объявляет — TScriptInterface<ILiveLinkDeviceCapability_Ingest> IngestInterface(Device);
865 Объявляет — TArray<FTakeId> TakeIds;
866 Если (InTakeIds.IsSet())
868   Записывает в TakeIds значение InTakeIds.GetValue()
870 Иначе
872   Записывает в TakeIds значение IngestInterface->GetTakeIdentifiers()
875 Объявляет — FString PackageName = GetTransientPackage()->GetPathName() / OuterPackageName / CaptureDeviceName;
876 Объявляет — UPackage* Package = FindPackage(nullptr, *PackageName);
877 Если (!Package)
879   Записывает в Package значение CreatePackage(*PackageName)
882 Перебор — for (const FTakeId& TakeId : TakeIds)
884   Объявляет — TOptional<FTakeMetadata> TakeInfoOpt = IngestInterface->GetTakeMetadata(TakeId);
885   Если (!TakeInfoOpt.IsSet())
887     Переходит к следующей итерации — continue;
890   Объявляет — FTakeMetadata TakeInfo = TakeInfoOpt.GetValue();
892   Объявляет — FName Name = MakeUniqueTakeName(TakeInfo, Package);
893   Объявляет — TUniqueObjectPtr<UTakeVirtualAsset> TakeObject(NewObject<UTakeVirtualAsset>(Package, Name));
895   Записывает в TakeObject->CaptureDeviceId значение InCaptureDeviceId
896   Записывает в TakeObject->TakeId значение TakeId
897   Записывает в TakeObject->Metadata значение MoveTemp(TakeInfo)
899   Объявляет — TOptional<FTakeThumbnail> TakeThumbnail = CreateThumbnail(TakeObject->Metadata.Thumbnail);
901   Если (TakeThumbnail.IsSet())
903     Записывает в TakeObject->Thumbnail значение MoveTemp(TakeThumbnail.GetValue())
906   Вызывает TakeObjects.Add(MoveTemp(TakeObject))
909 Возвращает TakeObjects
```

<a id="sym-855241"></a>

## FTakesView::CreateThumbnail

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/TakesView.cpp, строка 912 · function

```
TOptional<FTakeThumbnail> FTakesView::CreateThumbnail(const FTakeThumbnailData & InThumbnailData)
```

AST · строки 912–942

```
914 Объявляет — TOptional<TArray<uint8>> ThumbnailRawDataOpt = InThumbnailData.GetThumbnailData();
915 Объявляет — TOptional<FTakeThumbnailData::FRawImage> ThumbnailRawImageOpt = InThumbnailData.GetRawImage();
917 Объявляет — UTexture2D* PreviewImageTexture = nullptr;
918 Если (ThumbnailRawDataOpt.IsSet())
920   Объявляет — FImage Image;
921   Объявляет — TArray<uint8> ThumbnailRawData = MoveTemp(ThumbnailRawDataOpt.GetValue());
922   Вызывает FImageUtils::DecompressImage(ThumbnailRawData.GetData(), ThumbnailRawData.Num(), Image)
923   Вызывает Image.ChangeFormat(ERawImageFormat::BGRA8, EGammaSpace::sRGB)
925   Записывает в PreviewImageTexture значение FImageUtils::CreateTexture2DFromImage(Image)
927 Иначе
927   Если (ThumbnailRawImageOpt.IsSet())
929     Объявляет — FTakeThumbnailData::FRawImage RawImage = MoveTemp(ThumbnailRawImageOpt.GetValue());
931     Объявляет — FImageView ImageView(RawImage.DecompressedImageData.GetData(), RawImage.Width, RawImage.Height);
933     Записывает в PreviewImageTexture значение FImageUtils::CreateTexture2DFromImage(ImageView)
936 Если (!PreviewImageTexture)
938   Возвращает {}
941 Возвращает FTakeThumbnail(PreviewImageTexture)
```

<a id="sym-855242"></a>

## FTakesView::MakeUniqueTakeName

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/TakesView.cpp, строка 944 · function

```
FName FTakesView::MakeUniqueTakeName(FTakeMetadata TakeInfo,UPackage * Package)
```

AST · строки 944–957

```
946 Объявляет — FName UniqueName(FString::Format(TEXT("{0}_{1}"), { TakeInfo.Slate, TakeInfo.TakeNumber }));
947 Объявляет — UObject* FoundObject = StaticFindObjectFastInternal(nullptr, Package, UniqueName);
949 Объявляет — int32 UniquePartIncrement = 0;
950 Цикл с условием — while (IsValid(FoundObject))
952   Объявляет — FName MaybeUniqueName(FString::Format(TEXT("{0}_{1}_{2}"), { TakeInfo.Slate, TakeInfo.TakeNumber, ++UniquePartIncrement }));
953   Записывает в FoundObject значение StaticFindObjectFastInternal(nullptr, Package, MaybeUniqueName)
954   Записывает в UniqueName значение MaybeUniqueName
956 Возвращает UniqueName
```

<a id="sym-855243"></a>

## STakesView::DECLARE_DELEGATE_TwoParams

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/TakesView.h, строка 38 · prototype

```
STakesView::DECLARE_DELEGATE_TwoParams(FOnAddTakesToIngestQueue,const TArray<TObjectPtr<UTakeVirtualAsset>> &,const UIngestJobSettings &)
```

Явное объявление · строки 38–38

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnAddTakesToIngestQueue,const TArray<TObjectPtr<UTakeVirtualAsset>> &,const UIngestJobSettings &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-855244"></a>

## STakesView::DECLARE_DELEGATE

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/TakesView.h, строка 39 · prototype

```
STakesView::DECLARE_DELEGATE(FOnRefreshTakes)
```

Явное объявление · строки 39–39

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnRefreshTakes). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-855245"></a>

## STakesView::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/TakesView.h, строка 41 · function

```
STakesView::SLATE_BEGIN_ARGS(STakesView)
```

AST · строки 41–41

```
41 Пустое тело функции.
```

<a id="sym-855246"></a>

## STakesView::SLATE_ARGUMENT

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/TakesView.h, строка 42 · prototype

```
STakesView::SLATE_ARGUMENT(FAssetPickerConfig,TakesPickerConfig)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-855247"></a>

## STakesView::~STakesView

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/TakesView.h, строка 48 · prototype

```
STakesView::~STakesView()
```

Явное объявление · строки 48–48

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-855248"></a>

## STakesView::Construct

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/TakesView.h, строка 50 · prototype

```
void STakesView::Construct(const FArguments & InArgs,TSharedRef<UE::CaptureManager::FIngestPipelineManager> InIngestPipelineManager,TSharedRef<UE::CaptureManager::FIngestJobSettingsManager> IngestJobsSettingsManager,TUniquePtr<FGetCurrentSelectionDelegate> GetCurrentSelectionDelegate)
```

[Разбор связанной реализации](symbols-0856.md#sym-855203)

<a id="sym-855249"></a>

## STakesView::SetAddToQueueButtonEnabled

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/TakesView.h, строка 56 · prototype

```
void STakesView::SetAddToQueueButtonEnabled(bool bIsEnabled)
```

[Разбор связанной реализации](symbols-0856.md#sym-855206)

<a id="sym-855250"></a>

## STakesView::UpdateTakeListStarted

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/TakesView.h, строка 57 · prototype

```
void STakesView::UpdateTakeListStarted()
```

[Разбор связанной реализации](symbols-0856.md#sym-855207)

<a id="sym-855251"></a>

## STakesView::UpdateTakeListFinished

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/TakesView.h, строка 58 · prototype

```
void STakesView::UpdateTakeListFinished()
```

[Разбор связанной реализации](symbols-0856.md#sym-855208)

<a id="sym-855252"></a>

## STakesView::OnRefreshButtonClicked

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/TakesView.h, строка 61 · prototype

```
FReply STakesView::OnRefreshButtonClicked()
```

[Разбор связанной реализации](symbols-0856.md#sym-855210)

<a id="sym-855253"></a>

## STakesView::OnAddToQueueButtonClicked

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/TakesView.h, строка 62 · prototype

```
FReply STakesView::OnAddToQueueButtonClicked()
```

[Разбор связанной реализации](symbols-0856.md#sym-855211)

<a id="sym-855254"></a>

## STakesView::OnGeneratePipelineNameWidget

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/TakesView.h, строка 63 · prototype

```
TSharedRef<SWidget> STakesView::OnGeneratePipelineNameWidget(TSharedRef<FText> InText)
```

[Разбор связанной реализации](symbols-0856.md#sym-855213)

<a id="sym-855255"></a>

## STakesView::OnPipelineSelectionChanged

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/TakesView.h, строка 64 · prototype

```
void STakesView::OnPipelineSelectionChanged(TSharedPtr<FText> InText,ESelectInfo::Type InSelectType)
```

[Разбор связанной реализации](symbols-0856.md#sym-855214)

<a id="sym-855256"></a>

## STakesView::GetSelectedTakeAssets

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/TakesView.h, строка 65 · prototype

```
TArray<TObjectPtr<UTakeVirtualAsset>> STakesView::GetSelectedTakeAssets() const
```

[Разбор связанной реализации](symbols-0856.md#sym-855209)

<a id="sym-855257"></a>

## FTakesView::FTakesView

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/TakesView.h, строка 83 · prototype

```
FTakesView::FTakesView(TWeakPtr<FCaptureManagerPanelController> InController)
```

[Разбор связанной реализации](symbols-0856.md#sym-855217)

<a id="sym-855258"></a>

## FTakesView::CaptureDeviceStarted

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/TakesView.h, строка 85 · prototype

```
void FTakesView::CaptureDeviceStarted(FGuid InCaptureDeviceId)
```

[Разбор связанной реализации](symbols-0856.md#sym-855226)

<a id="sym-855259"></a>

## FTakesView::CaptureDeviceStopped

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/TakesView.h, строка 86 · prototype

```
void FTakesView::CaptureDeviceStopped(FGuid InCaptureDeviceId)
```

[Разбор связанной реализации](symbols-0856.md#sym-855228)

<a id="sym-855260"></a>

## FTakesView::CaptureDeviceAdded

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/TakesView.h, строка 87 · prototype

```
void FTakesView::CaptureDeviceAdded(ULiveLinkDevice * InDevice)
```

[Разбор связанной реализации](symbols-0856.md#sym-855230)

<a id="sym-855261"></a>

## FTakesView::CaptureDeviceRemoved

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/TakesView.h, строка 88 · prototype

```
void FTakesView::CaptureDeviceRemoved(ULiveLinkDevice * InDevice)
```

[Разбор связанной реализации](symbols-0856.md#sym-855237)

<a id="sym-855262"></a>

## FTakesView::DeviceSelectionChanged

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/TakesView.h, строка 89 · prototype

```
void FTakesView::DeviceSelectionChanged(ULiveLinkDevice * InDevice)
```

[Разбор связанной реализации](symbols-0856.md#sym-855239)

<a id="sym-855263"></a>

## FTakesView::CreateTakesView

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/TakesView.h, строка 93 · prototype

```
void FTakesView::CreateTakesView()
```

[Разбор связанной реализации](symbols-0856.md#sym-855224)

<a id="sym-855264"></a>

## FTakesView::CreateTakeAssetsDataForCaptureDevice

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/TakesView.h, строка 102 · prototype

```
TArray<FAssetData> FTakesView::CreateTakeAssetsDataForCaptureDevice(TOptional<FString> InCaptureDeviceName=TOptional<FString> ())
```

[Разбор связанной реализации](symbols-0856.md#sym-855215)

<a id="sym-855265"></a>

## FTakesView::CreateTakeAssetsData

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/TakesView.h, строка 103 · prototype

```
TArray<FAssetData> FTakesView::CreateTakeAssetsData(const TArray<TObjectPtr<UTakeVirtualAsset>> & InSelectedCaptureDevicesTakesArray)
```

[Разбор связанной реализации](symbols-0856.md#sym-855216)

<a id="sym-855266"></a>

## FTakesView::AddTakesToIngestQueue

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/TakesView.h, строка 105 · prototype

```
void FTakesView::AddTakesToIngestQueue(const TArray<TObjectPtr<UTakeVirtualAsset>> & InTakeAssets,const UIngestJobSettings & InJobPreset)
```

[Разбор связанной реализации](symbols-0856.md#sym-855218)

<a id="sym-855267"></a>

## FTakesView::Refresh

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/TakesView.h, строка 106 · prototype

```
void FTakesView::Refresh()
```

[Разбор связанной реализации](symbols-0856.md#sym-855219)

<a id="sym-855268"></a>

## FTakesView::RefreshSingleDevice

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/TakesView.h, строка 107 · prototype

```
void FTakesView::RefreshSingleDevice(TObjectPtr<ULiveLinkDevice> InDevice)
```

[Разбор связанной реализации](symbols-0856.md#sym-855220)

<a id="sym-855269"></a>

## FTakesView::RefreshAllDevices

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/TakesView.h, строка 108 · prototype

```
void FTakesView::RefreshAllDevices()
```

[Разбор связанной реализации](symbols-0856.md#sym-855221)

<a id="sym-855270"></a>

## FTakesView::UpdateTakeListCallback

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/TakesView.h, строка 109 · prototype

```
void FTakesView::UpdateTakeListCallback(TArray<UE::CaptureManager::FTakeId> InTakeIds,FGuid InCaptureDeviceId)
```

[Разбор связанной реализации](symbols-0856.md#sym-855222)

<a id="sym-855271"></a>

## FTakesView::ResetTakesCache

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/TakesView.h, строка 110 · prototype

```
void FTakesView::ResetTakesCache(FGuid InCaptureDeviceId)
```

[Разбор связанной реализации](symbols-0856.md#sym-855223)

<a id="sym-855272"></a>

## FTakesView::MakeTakeObjects

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/TakesView.h, строка 112 · prototype

```
TArray<TUniqueObjectPtr<UTakeVirtualAsset>> FTakesView::MakeTakeObjects(FGuid InCaptureDeviceId,TOptional<TArray<UE::CaptureManager::FTakeId>> InTakeIds=TOptional<TArray<UE::CaptureManager::FTakeId>> ())
```

[Разбор связанной реализации](symbols-0856.md#sym-855240)

<a id="sym-855273"></a>

## FTakesView::CreateThumbnail

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/TakesView.h, строка 114 · prototype

```
TOptional<FTakeThumbnail> FTakesView::CreateThumbnail(const FTakeThumbnailData & InThumbnailData)
```

[Разбор связанной реализации](symbols-0856.md#sym-855241)

<a id="sym-855274"></a>

## FTakesView::MakeUniqueTakeName

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/TakesView.h, строка 116 · prototype

```
FName FTakesView::MakeUniqueTakeName(FTakeMetadata TakeInfo,UPackage * Package)
```

[Разбор связанной реализации](symbols-0856.md#sym-855242)

<a id="sym-855275"></a>

## FUpdateTakeListManager::Create

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/UpdateTakeListManager.cpp, строка 11 · function

```
TSharedPtr<FUpdateTakeListManager> FUpdateTakeListManager::Create()
```

AST · строки 11–17

```
13 Объявляет — TSharedPtr<FUpdateTakeListManager> Manager = MakeShared<FUpdateTakeListManager>(FPrivate());
16 Возвращает Manager
```

<a id="sym-855276"></a>

## FUpdateTakeListManager::FUpdateTakeListManager

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/UpdateTakeListManager.cpp, строка 19 · function

```
FUpdateTakeListManager::FUpdateTakeListManager(FPrivate)
```

AST · строки 19–22

```
20 Инициализирует — : QueueRunner(UE::CaptureManager::TQueueRunner<FQueueRunnerContext>::FOnProcess::CreateStatic(&FUpdateTakeListManager::UpdateTakeListForDevice_Private))
21 Пустое тело функции.
```

<a id="sym-855277"></a>

## FUpdateTakeListManager::~FUpdateTakeListManager

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/UpdateTakeListManager.cpp, строка 24 · function

```
FUpdateTakeListManager::~FUpdateTakeListManager()
```

Передаёт управление QueueRunner.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 24–27

```
26 Вызывает QueueRunner.Empty()
```

<a id="sym-855278"></a>

## FUpdateTakeListManager::UpdateTakeListForDevice

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/UpdateTakeListManager.cpp, строка 30 · function

```
void FUpdateTakeListManager::UpdateTakeListForDevice(FGuid InDeviceId,FIngestUpdateTakeListCallback InCallback)
```

AST · строки 30–37

```
32 Объявляет — FQueueRunnerContext Context;
33 Записывает в Context.DeviceId значение MoveTemp(InDeviceId)
34 Записывает в Context.Callback значение MoveTemp(InCallback)
36 Вызывает QueueRunner.Add(MoveTemp(Context))
```

<a id="sym-855279"></a>

## FUpdateTakeListManager::UpdateTakeListForDevice_Private

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/UpdateTakeListManager.cpp, строка 39 · function

```
void FUpdateTakeListManager::UpdateTakeListForDevice_Private(FQueueRunnerContext InContext)
```

AST · строки 39–81

```
42 Объявляет — const FGuid& DeviceId = InContext.DeviceId;
44 Если (!DeviceId.IsValid())
46   Завершает вызов без значения
49 Если (!GEngine)
51   Завершает вызов без значения
54 Объявляет — ULiveLinkDeviceSubsystem* Subsystem = GEngine->GetEngineSubsystem<ULiveLinkDeviceSubsystem>();
55 Если (!Subsystem)
57   Завершает вызов без значения
60 Объявляет — const TObjectPtr<ULiveLinkDevice>* DevicePtr = Subsystem->GetDeviceMap().Find(DeviceId);
61 Если (!DevicePtr)
63   Завершает вызов без значения
66 Объявляет — TObjectPtr<ULiveLinkDevice> Device = *DevicePtr;
67 Если (!Device)
69   Завершает вызов без значения
72 Если (!Device->Implements<ULiveLinkDeviceCapability_Ingest>())
74   Завершает вызов без значения
77 Объявляет — UIngestCapability_UpdateTakeListCallback* UpdateTakeListCallback = NewObject<UIngestCapability_UpdateTakeListCallback>();
78 Записывает в UpdateTakeListCallback->Callback значение MoveTemp(InContext.Callback)
80 Вызывает ILiveLinkDeviceCapability_Ingest::Execute_UpdateTakeList(Device, UpdateTakeListCallback)
```

<a id="sym-855280"></a>

## FUpdateTakeListManager::FPrivate::FPrivate

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/UpdateTakeListManager.h, строка 17 · prototype

```
FUpdateTakeListManager::FPrivate::FPrivate()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-855281"></a>

## FUpdateTakeListManager::Create

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/UpdateTakeListManager.h, строка 21 · prototype

```
TSharedPtr<FUpdateTakeListManager> FUpdateTakeListManager::Create()
```

[Разбор связанной реализации](symbols-0856.md#sym-855275)

<a id="sym-855282"></a>

## FUpdateTakeListManager::FUpdateTakeListManager

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/UpdateTakeListManager.h, строка 23 · prototype

```
FUpdateTakeListManager::FUpdateTakeListManager(FPrivate InToken)
```

[Разбор связанной реализации](symbols-0856.md#sym-855276)

<a id="sym-855283"></a>

## FUpdateTakeListManager::~FUpdateTakeListManager

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/UpdateTakeListManager.h, строка 24 · prototype

```
FUpdateTakeListManager::~FUpdateTakeListManager()
```

[Разбор связанной реализации](symbols-0856.md#sym-855277)

<a id="sym-855284"></a>

## FUpdateTakeListManager::UpdateTakeListForDevice

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/UpdateTakeListManager.h, строка 26 · prototype

```
void FUpdateTakeListManager::UpdateTakeListForDevice(FGuid InDeviceId,FIngestUpdateTakeListCallback InCallback)
```

[Разбор связанной реализации](symbols-0856.md#sym-855278)

<a id="sym-855285"></a>

## FUpdateTakeListManager::UpdateTakeListForDevice_Private

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Private/UI/UpdateTakeListManager.h, строка 36 · prototype

```
void FUpdateTakeListManager::UpdateTakeListForDevice_Private(FQueueRunnerContext InContext)
```

[Разбор связанной реализации](symbols-0856.md#sym-855279)

<a id="sym-855286"></a>

## FCaptureManagerEditorModule::StartupModule

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Public/CaptureManagerEditorModule.h, строка 13 · prototype

```
void FCaptureManagerEditorModule::StartupModule()
```

Реализация для этой записи пока не установлена.

<a id="sym-855287"></a>

## FCaptureManagerEditorModule::ShutdownModule

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Public/CaptureManagerEditorModule.h, строка 14 · prototype

```
void FCaptureManagerEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0855.md#sym-854765)

<a id="sym-855288"></a>

## FCaptureManagerEditorModule::CreateLiveLinkHubAppMode

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/Public/CaptureManagerEditorModule.h, строка 17 · prototype

```
TSharedRef<FLiveLinkHubApplicationMode> FCaptureManagerEditorModule::CreateLiveLinkHubAppMode(TSharedPtr<class FLiveLinkHubApplicationBase> InApp)
```

[Разбор связанной реализации](symbols-0855.md#sym-854766)

Комментарий исходника

```
~ Begin ILiveLinkHubApplicationModeFactory
```

<a id="sym-855289"></a>

## UE::CaptureManager::Private::InitializeEncoderCommandDefaults

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerSettings/Private/CaptureManagerSettingsModule.cpp, строка 19 · function

```
void UE::CaptureManager::Private::InitializeEncoderCommandDefaults(UCaptureManagerSettings * InSettings)
```

AST · строки 19–50

```
21 Если (InSettings->CustomVideoCommandArguments.IsEmpty())
23   Записывает в InSettings->CustomVideoCommandArguments значение FString(EncoderDefaults::VideoCommandArgs)
26 Если (InSettings->CustomAudioCommandArguments.IsEmpty())
28   Записывает в InSettings->CustomAudioCommandArguments значение FString(EncoderDefaults::AudioCommandArgs)
33 Вызывает InSettings->CustomVideoCommandArguments.ReplaceInline(TEXT("{InputFileName}"), TEXT("{input}"))
34 Вызывает InSettings->CustomVideoCommandArguments.ReplaceInline(TEXT("{OutputFileName}"), TEXT("{output}"))
35 Вызывает InSettings->CustomVideoCommandArguments.ReplaceInline(TEXT("{ConversionFilters}"), TEXT("{params}"))
37 Вызывает InSettings->CustomAudioCommandArguments.ReplaceInline(TEXT("{InputFileName}"), TEXT("{input}"))
38 Вызывает InSettings->CustomAudioCommandArguments.ReplaceInline(TEXT("{OutputFileName}"), TEXT("{output}"))
43 Если (InSettings->CustomVideoCommandArguments == EncoderDefaults::LegacyVideoCommandArgs_NoFpsMode)
45   Записывает в InSettings->CustomVideoCommandArguments значение FString(EncoderDefaults::VideoCommandArgs)
46   Вызывает InSettings->UpdateSinglePropertyInConfigFile( InSettings->GetClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UCaptureManagerSettings, CustomVideoCommandArguments)), InSettings->GetDefaultConfigFilename())
```

<a id="sym-855290"></a>

## FCaptureManagerSettingsModule::StartupModule

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerSettings/Private/CaptureManagerSettingsModule.cpp, строка 54 · function

```
void FCaptureManagerSettingsModule::StartupModule()
```

AST · строки 54–63

```
56 Вызывает FCoreDelegates::GetOnPostEngineInit().AddRaw(this, &FCaptureManagerSettingsModule::PostEngineInit)
57 Вызывает FCoreDelegates::OnEnginePreExit.AddRaw(this, &FCaptureManagerSettingsModule::EnginePreExit)
59 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
60 Вызывает PropertyModule.RegisterCustomClassLayout(UCaptureManagerSettings::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateStatic(&FCaptureManagerSettingsCustomization::MakeInstance))
62 Вызывает UE::CaptureManager::Private::InitializeEncoderCommandDefaults(GetMutableDefault<UCaptureManagerSettings>())
```

<a id="sym-855291"></a>

## FCaptureManagerSettingsModule::ShutdownModule

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerSettings/Private/CaptureManagerSettingsModule.cpp, строка 65 · function

```
void FCaptureManagerSettingsModule::ShutdownModule()
```

AST · строки 65–69

```
67 Вызывает FCoreDelegates::GetOnPostEngineInit().RemoveAll(this)
68 Вызывает FCoreDelegates::OnEnginePreExit.RemoveAll(this)
```

<a id="sym-855292"></a>

## FCaptureManagerSettingsModule::PostEngineInit

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerSettings/Private/CaptureManagerSettingsModule.cpp, строка 71 · function

```
void FCaptureManagerSettingsModule::PostEngineInit()
```

AST · строки 71–87

```
73 Если (ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings"))
75   Объявляет — UCaptureManagerSettings* Settings = GetMutableDefault<UCaptureManagerSettings>();
76   Вызывает check(Settings)
79   Вызывает check(!Settings->DefaultUploadHostName.IsEmpty())
81   Вызывает SettingsModule->RegisterSettings("Project", "Plugins", "Capture Manager", LOCTEXT("CaptureManagerSettingsName", "Capture Manager"), LOCTEXT("CaptureManagerDescription", "Configure Capture Manager."), Settings )
```

<a id="sym-855293"></a>

## FCaptureManagerSettingsModule::EnginePreExit

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerSettings/Private/CaptureManagerSettingsModule.cpp, строка 89 · function

```
void FCaptureManagerSettingsModule::EnginePreExit()
```

AST · строки 89–95

```
91 Если (ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings"))
93   Вызывает SettingsModule->UnregisterSettings("Project", "Plugins", "Capture Manager")
```

<a id="sym-855294"></a>

## FCaptureManagerSettingsModule::StartupModule

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerSettings/Private/CaptureManagerSettingsModule.h, строка 10 · prototype

```
void FCaptureManagerSettingsModule::StartupModule()
```

[Разбор связанной реализации](symbols-0856.md#sym-855290)

<a id="sym-855295"></a>

## FCaptureManagerSettingsModule::ShutdownModule

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerSettings/Private/CaptureManagerSettingsModule.h, строка 11 · prototype

```
void FCaptureManagerSettingsModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0856.md#sym-855291)

<a id="sym-855296"></a>

## FCaptureManagerSettingsModule::PostEngineInit

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerSettings/Private/CaptureManagerSettingsModule.h, строка 15 · prototype

```
void FCaptureManagerSettingsModule::PostEngineInit()
```

[Разбор связанной реализации](symbols-0856.md#sym-855292)

<a id="sym-855297"></a>

## FCaptureManagerSettingsModule::EnginePreExit

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerSettings/Private/CaptureManagerSettingsModule.h, строка 16 · prototype

```
void FCaptureManagerSettingsModule::EnginePreExit()
```

[Разбор связанной реализации](symbols-0856.md#sym-855293)

<a id="sym-855298"></a>

## UCaptureManagerSettings::UCaptureManagerSettings

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerSettings/Private/Settings/CaptureManagerSettings.cpp, строка 17 · function

```
UCaptureManagerSettings::UCaptureManagerSettings(const FObjectInitializer & InObjectInitializer)
```

AST · строки 17–32

```
17 Инициализирует — : Super(InObjectInitializer)
20 Записывает в LocalHostName значение UE::CaptureManager::GetLocalHostNameChecked()
22 Вызывает InitializeValuesIfNotSet()
24 Записывает в GeneralNamingTokens значение InObjectInitializer.CreateDefaultSubobject<UCaptureManagerGeneralTokens>(this, TEXT("GeneralNamingTokens"))
25 Вызывает GeneralNamingTokens->CreateDefaultTokens()
27 Записывает в VideoEncoderNamingTokens значение InObjectInitializer.CreateDefaultSubobject<UCaptureManagerVideoEncoderTokens>(this, TEXT("VideoEncoderNamingTokens"))
28 Вызывает VideoEncoderNamingTokens->CreateDefaultTokens()
30 Записывает в AudioEncoderNamingTokens значение InObjectInitializer.CreateDefaultSubobject<UCaptureManagerAudioEncoderTokens>(this, TEXT("AudioEncoderNamingTokens"))
31 Вызывает AudioEncoderNamingTokens->CreateDefaultTokens()
```

<a id="sym-855299"></a>

## UCaptureManagerSettings::GetGeneralNamingTokens

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerSettings/Private/Settings/CaptureManagerSettings.cpp, строка 34 · function

```
TObjectPtr<UCaptureManagerGeneralTokens> UCaptureManagerSettings::GetGeneralNamingTokens() const
```

AST · строки 34–37

```
36 Возвращает GeneralNamingTokens
```

<a id="sym-855300"></a>

## UCaptureManagerSettings::GetVideoEncoderNamingTokens

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerSettings/Private/Settings/CaptureManagerSettings.cpp, строка 39 · function

```
TObjectPtr<UCaptureManagerVideoEncoderTokens> UCaptureManagerSettings::GetVideoEncoderNamingTokens() const
```

AST · строки 39–42

```
41 Возвращает VideoEncoderNamingTokens
```

<a id="sym-855301"></a>

## UCaptureManagerSettings::GetAudioEncoderNamingTokens

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerSettings/Private/Settings/CaptureManagerSettings.cpp, строка 44 · function

```
TObjectPtr<UCaptureManagerAudioEncoderTokens> UCaptureManagerSettings::GetAudioEncoderNamingTokens() const
```

AST · строки 44–47

```
46 Возвращает AudioEncoderNamingTokens
```

<a id="sym-855302"></a>

## UCaptureManagerSettings::PostEditChangeProperty

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerSettings/Private/Settings/CaptureManagerSettings.cpp, строка 49 · function

```
void UCaptureManagerSettings::PostEditChangeProperty(struct FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 49–54

```
51 Вызывает Super::PostEditChangeProperty(InPropertyChangedEvent)
53 Вызывает InitializeValuesIfNotSet()
```

<a id="sym-855303"></a>

## UCaptureManagerSettings::PostInitProperties

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerSettings/Private/Settings/CaptureManagerSettings.cpp, строка 56 · function

```
void UCaptureManagerSettings::PostInitProperties()
```

AST · строки 56–68

```
58 Вызывает Super::PostInitProperties()
60 Объявляет — FProperty* Property = GetClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UCaptureManagerSettings, NumIngestExecutors));
61 Вызывает check(Property)
63 Объявляет — FString MaxNumberOfExecutorsString = Property->GetMetaData(TEXT("ClampMax"));
64 Объявляет — int32 MaxNumberOfExecutors;
65 Вызывает TTypeFromString<int32>::FromString(MaxNumberOfExecutors, *MaxNumberOfExecutorsString)
67 Записывает в NumIngestExecutors значение FMath::Min(NumIngestExecutors, MaxNumberOfExecutors)
```

<a id="sym-855304"></a>

## UCaptureManagerSettings::InitializeValuesIfNotSet

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerSettings/Private/Settings/CaptureManagerSettings.cpp, строка 70 · function

```
void UCaptureManagerSettings::InitializeValuesIfNotSet()
```

AST · строки 70–88

```
72 Объявляет — using namespace UE::CaptureManager;
74 Если (DefaultWorkingDirectory.Path.IsEmpty())
76   Записывает в DefaultWorkingDirectory.Path значение FPaths::Combine(FPlatformProcess::UserSettingsDir(), Private::DefaultWorkingDirectory)
79 Если (DownloadDirectory.Path.IsEmpty())
81   Записывает в DownloadDirectory.Path значение FPaths::Combine(FPlatformProcess::UserSettingsDir(), Private::DefaultDownloadDirectory)
84 Если (DefaultUploadHostName.IsEmpty())
86   Записывает в DefaultUploadHostName значение LocalHostName
```

<a id="sym-855305"></a>

## FCaptureManagerSettingsCustomization::MakeInstance

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerSettings/Private/Settings/CaptureManagerSettingsCustomization.cpp, строка 17 · function

```
TSharedRef<IDetailCustomization> FCaptureManagerSettingsCustomization::MakeInstance()
```

AST · строки 17–20

```
19 Возвращает MakeShared<FCaptureManagerSettingsCustomization>()
```

<a id="sym-855306"></a>

## FCaptureManagerSettingsCustomization::CustomizeDetails

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerSettings/Private/Settings/CaptureManagerSettingsCustomization.cpp, строка 22 · function

```
void FCaptureManagerSettingsCustomization::CustomizeDetails(IDetailLayoutBuilder & InDetailBuilder)
```

AST · строки 22–93

```
28 Объявляет — auto BuildSlate = [this](const TSharedRef<IPropertyHandle> InHandle, IDetailPropertyRow* InPropertyRow, const FNamingTokenFilterArgs& InTokenArgs) { InPropertyRow->CustomWidget() .WholeRowContent() [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(0.f, 4.f) .AutoHeight() [ SNew(STextBlock) .Text(InHandle->GetPropertyDisplayName()) .Font(IDetailLayoutBuilder::GetDetailFontBold()) ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SEditableText) .IsReadOnly(true) .Text_Raw(this, &FCaptureManagerSettingsCustomization::GetDisplayTokenText, InTokenArgs) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ]; };
52 Объявляет — FNamingTokenFilterArgs BaseArgs = { .AdditionalNamespacesToInclude = {}, .bIncludeGlobal = false };
59 Объявляет — const TSharedRef<IPropertyHandle> GeneralTokensHandle = InDetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UCaptureManagerSettings, GeneralTokens));
60 Объявляет — IDetailPropertyRow* GeneralTokensRow = InDetailBuilder.EditDefaultProperty(GeneralTokensHandle);
61 Вызывает check(GeneralTokensRow)
63 Объявляет — FNamingTokenFilterArgs GeneralArgs = BaseArgs;
64 Если (const TObjectPtr<const UCaptureManagerGeneralTokens> Tokens = GetDefault<UCaptureManagerSettings>()->GetGeneralNamingTokens())
66   Вызывает GeneralArgs.AdditionalNamespacesToInclude.Add(Tokens->GetNamespace())
68 Вызывает BuildSlate(GeneralTokensHandle, GeneralTokensRow, GeneralArgs)
71 Объявляет — const TSharedRef<IPropertyHandle> VideoTokensHandle = InDetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UCaptureManagerSettings, VideoCommandTokens));
72 Объявляет — IDetailPropertyRow* VideoTokensRow = InDetailBuilder.EditDefaultProperty(VideoTokensHandle);
73 Вызывает check(VideoTokensRow)
75 Объявляет — FNamingTokenFilterArgs VideoArgs = BaseArgs;
76 Если (const TObjectPtr<const UCaptureManagerVideoEncoderTokens> VideoTokens = GetDefault<UCaptureManagerSettings>()->GetVideoEncoderNamingTokens())
78   Вызывает VideoArgs.AdditionalNamespacesToInclude.Add(VideoTokens->GetNamespace())
80 Вызывает BuildSlate(VideoTokensHandle, VideoTokensRow, VideoArgs)
83 Объявляет — const TSharedRef<IPropertyHandle> AudioTokensHandle = InDetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UCaptureManagerSettings, AudioCommandTokens));
84 Объявляет — IDetailPropertyRow* AudioTokensRow = InDetailBuilder.EditDefaultProperty(AudioTokensHandle);
85 Вызывает check(AudioTokensRow)
87 Объявляет — FNamingTokenFilterArgs AudioArgs = BaseArgs;
88 Если (const TObjectPtr<const UCaptureManagerAudioEncoderTokens> AudioTokens = GetDefault<UCaptureManagerSettings>()->GetAudioEncoderNamingTokens())
90   Вызывает AudioArgs.AdditionalNamespacesToInclude.Add(AudioTokens->GetNamespace())
92 Вызывает BuildSlate(AudioTokensHandle, AudioTokensRow, AudioArgs)
```

<a id="sym-855307"></a>

## FCaptureManagerSettingsCustomization::CustomizeDetails::__anon8f67bcd30102

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerSettings/Private/Settings/CaptureManagerSettingsCustomization.cpp, строка 28 · function

```
FCaptureManagerSettingsCustomization::CustomizeDetails::__anon8f67bcd30102(const TSharedRef<IPropertyHandle> InHandle, IDetailPropertyRow* InPropertyRow, const FNamingTokenFilterArgs& InTokenArgs)
```

Лямбда AST · строки 28–50

```
28 Захват лямбды — [this]
29 Операция — InPropertyRow->CustomWidget() .WholeRowContent() [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(0.f, 4.f) .AutoHeight() [ SNew(STextBlock) .Text(InHandle->GetPropertyDisplayName()) .Font(IDetailLayoutBuilder::GetDetailFontBold()) ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SEditableText) .IsReadOnly(true) .Text_Raw(this, &FCaptureManagerSettingsCustomization::GetDisplayTokenText, InTokenArgs) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ]
```

<a id="sym-855308"></a>

## FCaptureManagerSettingsCustomization::GetDisplayTokenText

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerSettings/Private/Settings/CaptureManagerSettingsCustomization.cpp, строка 95 · function

```
FText FCaptureManagerSettingsCustomization::GetDisplayTokenText(FNamingTokenFilterArgs InArgs) const
```

AST · строки 95–103

```
97 Объявляет — FString FormattedTokensString = TEXT("None");
98 Если (GEngine)
100   Записывает в FormattedTokensString значение GEngine->GetEngineSubsystem<UNamingTokensEngineSubsystem>()->GetFormattedTokensStringForDisplay(MoveTemp(InArgs))
102 Возвращает FText::FromString(FormattedTokensString)
```

<a id="sym-855309"></a>

## FCaptureManagerSettingsCustomization::MakeInstance

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerSettings/Private/Settings/CaptureManagerSettingsCustomization.h, строка 16 · prototype

```
TSharedRef<IDetailCustomization> FCaptureManagerSettingsCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0856.md#sym-855305)

<a id="sym-855310"></a>

## FCaptureManagerSettingsCustomization::CustomizeDetails

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerSettings/Private/Settings/CaptureManagerSettingsCustomization.h, строка 17 · prototype

```
void FCaptureManagerSettingsCustomization::CustomizeDetails(IDetailLayoutBuilder & InDetailBuilder)
```

[Разбор связанной реализации](symbols-0856.md#sym-855306)

<a id="sym-855311"></a>

## FCaptureManagerSettingsCustomization::GetDisplayTokenText

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerSettings/Private/Settings/CaptureManagerSettingsCustomization.h, строка 20 · prototype

```
FText FCaptureManagerSettingsCustomization::GetDisplayTokenText(FNamingTokenFilterArgs InArgs) const
```

[Разбор связанной реализации](symbols-0856.md#sym-855308)

<a id="sym-855312"></a>

## UCaptureManagerGeneralTokens::UCaptureManagerGeneralTokens

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerSettings/Private/Settings/CaptureManagerTemplateTokens.cpp, строка 8 · function

```
UCaptureManagerGeneralTokens::UCaptureManagerGeneralTokens()
```

AST · строки 8–16

```
10 Записывает в Namespace значение TEXT("cpman")
12 Вызывает GeneralTokens.Emplace(FString(UE::CaptureManager::GeneralTokens::IdKey), { FString(UE::CaptureManager::GeneralTokens::IdKey), LOCTEXT("ArchiveId", "Archive Unique Id") })
13 Вызывает GeneralTokens.Emplace(FString(UE::CaptureManager::GeneralTokens::DeviceKey), { FString(UE::CaptureManager::GeneralTokens::DeviceKey), LOCTEXT("ArchiveDeviceId", "Archive Device User Id") })
14 Вызывает GeneralTokens.Emplace(FString(UE::CaptureManager::GeneralTokens::SlateKey), { FString(UE::CaptureManager::GeneralTokens::SlateKey), LOCTEXT("ArchiveSlate", "Archive Slate") })
15 Вызывает GeneralTokens.Emplace(FString(UE::CaptureManager::GeneralTokens::TakeKey), { FString(UE::CaptureManager::GeneralTokens::TakeKey), LOCTEXT("ArchiveTake", "Archive Take") })
```

<a id="sym-855313"></a>

## UCaptureManagerGeneralTokens::GetToken

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerSettings/Private/Settings/CaptureManagerTemplateTokens.cpp, строка 18 · function

```
UE::CaptureManager::FArchiveToken UCaptureManagerGeneralTokens::GetToken(const FString & InKey) const
```

AST · строки 18–22

```
20 Вызывает check(GeneralTokens.Contains(InKey))
21 Возвращает GeneralTokens[InKey]
```

<a id="sym-855314"></a>

## UCaptureManagerGeneralTokens::OnCreateDefaultTokens

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerSettings/Private/Settings/CaptureManagerTemplateTokens.cpp, строка 24 · function

```
void UCaptureManagerGeneralTokens::OnCreateDefaultTokens(TArray<FNamingTokenData> & OutTokens)
```

AST · строки 24–39

```
26 Вызывает Super::OnCreateDefaultTokens(OutTokens)
28 Перебор — for (const TPair<FString, UE::CaptureManager::FArchiveToken>& Token : GeneralTokens)
30   Вызывает OutTokens.Add({ Token.Value.Name, Token.Value.Description, FNamingTokenData::FTokenProcessorDelegateNative::CreateLambda([Name = Token.Value.Name] { return FText::FromString(Name); }) })
```

<a id="sym-855315"></a>

## UCaptureManagerGeneralTokens::OnCreateDefaultTokens::__anon7d88c1190102

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerSettings/Private/Settings/CaptureManagerTemplateTokens.cpp, строка 33 · function

```
UCaptureManagerGeneralTokens::OnCreateDefaultTokens::__anon7d88c1190102
```

Лямбда AST · строки 33–35

```
33 Захват лямбды — [Name = Token.Value.Name]
34 Возвращает FText::FromString(Name)
```

<a id="sym-855316"></a>

## UCaptureManagerGeneralTokens::OnPreEvaluate_Implementation

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerSettings/Private/Settings/CaptureManagerTemplateTokens.cpp, строка 41 · function

```
void UCaptureManagerGeneralTokens::OnPreEvaluate_Implementation(const FNamingTokensEvaluationData & InEvaluationData)
```

Передаёт управление Super::OnPreEvaluate_Implementation с аргументами InEvaluationData. Сам вызов записан как отдельная инструкция.

AST · строки 41–44

```
43 Вызывает Super::OnPreEvaluate_Implementation(InEvaluationData)
```

<a id="sym-855317"></a>

## UCaptureManagerGeneralTokens::OnPostEvaluate_Implementation

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerSettings/Private/Settings/CaptureManagerTemplateTokens.cpp, строка 46 · function

```
void UCaptureManagerGeneralTokens::OnPostEvaluate_Implementation()
```

Передаёт управление Super::OnPostEvaluate_Implementation без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 46–49

```
48 Вызывает Super::OnPostEvaluate_Implementation()
```

<a id="sym-855318"></a>

## UCaptureManagerSettings::UCaptureManagerSettings

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerSettings/Public/Settings/CaptureManagerSettings.h, строка 22 · prototype

```
UCaptureManagerSettings::UCaptureManagerSettings(const FObjectInitializer & InObjectInitializer)
```

[Разбор связанной реализации](symbols-0856.md#sym-855298)

<a id="sym-855319"></a>

## UCaptureManagerSettings::GetGeneralNamingTokens

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerSettings/Public/Settings/CaptureManagerSettings.h, строка 25 · prototype

```
TObjectPtr<UCaptureManagerGeneralTokens> UCaptureManagerSettings::GetGeneralNamingTokens() const
```

[Разбор связанной реализации](symbols-0856.md#sym-855299)

Комментарий исходника

```
Get the general naming tokens for Capture Manager.
```

<a id="sym-855320"></a>

## UCaptureManagerSettings::GetVideoEncoderNamingTokens

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerSettings/Public/Settings/CaptureManagerSettings.h, строка 28 · prototype

```
TObjectPtr<UCaptureManagerVideoEncoderTokens> UCaptureManagerSettings::GetVideoEncoderNamingTokens() const
```

[Разбор связанной реализации](symbols-0856.md#sym-855300)

Комментарий исходника

```
Get the video encoder naming tokens for Capture Manager.
```

<a id="sym-855321"></a>

## UCaptureManagerSettings::GetAudioEncoderNamingTokens

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerSettings/Public/Settings/CaptureManagerSettings.h, строка 31 · prototype

```
TObjectPtr<UCaptureManagerAudioEncoderTokens> UCaptureManagerSettings::GetAudioEncoderNamingTokens() const
```

[Разбор связанной реализации](symbols-0856.md#sym-855301)

Комментарий исходника

```
Get the audio encoder naming tokens for Capture Manager.
```

<a id="sym-855322"></a>

## UCaptureManagerSettings::PostEditChangeProperty

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerSettings/Public/Settings/CaptureManagerSettings.h, строка 92 · prototype

```
void UCaptureManagerSettings::PostEditChangeProperty(struct FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0856.md#sym-855302)

<a id="sym-855323"></a>

## UCaptureManagerSettings::PostInitProperties

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerSettings/Public/Settings/CaptureManagerSettings.h, строка 93 · prototype

```
void UCaptureManagerSettings::PostInitProperties()
```

[Разбор связанной реализации](symbols-0856.md#sym-855303)

<a id="sym-855324"></a>

## UCaptureManagerSettings::InitializeValuesIfNotSet

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerSettings/Public/Settings/CaptureManagerSettings.h, строка 95 · prototype

```
void UCaptureManagerSettings::InitializeValuesIfNotSet()
```

[Разбор связанной реализации](symbols-0856.md#sym-855304)

<a id="sym-855325"></a>

## UCaptureManagerGeneralTokens::UCaptureManagerGeneralTokens

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerSettings/Public/Settings/CaptureManagerTemplateTokens.h, строка 33 · prototype

```
UCaptureManagerGeneralTokens::UCaptureManagerGeneralTokens()
```

[Разбор связанной реализации](symbols-0856.md#sym-855312)

<a id="sym-855326"></a>

## UCaptureManagerGeneralTokens::GetToken

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerSettings/Public/Settings/CaptureManagerTemplateTokens.h, строка 35 · prototype

```
UE::CaptureManager::FArchiveToken UCaptureManagerGeneralTokens::GetToken(const FString & InKey) const
```

[Разбор связанной реализации](symbols-0856.md#sym-855313)

<a id="sym-855327"></a>

## UCaptureManagerGeneralTokens::OnCreateDefaultTokens

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerSettings/Public/Settings/CaptureManagerTemplateTokens.h, строка 39 · prototype

```
void UCaptureManagerGeneralTokens::OnCreateDefaultTokens(TArray<FNamingTokenData> & OutTokens)
```

[Разбор связанной реализации](symbols-0856.md#sym-855314)

Комментарий исходника

```
~Begin UNamingTokens
```

<a id="sym-855328"></a>

## UCaptureManagerGeneralTokens::OnPreEvaluate_Implementation

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerSettings/Public/Settings/CaptureManagerTemplateTokens.h, строка 40 · prototype

```
void UCaptureManagerGeneralTokens::OnPreEvaluate_Implementation(const FNamingTokensEvaluationData & InEvaluationData)
```

[Разбор связанной реализации](symbols-0856.md#sym-855316)

<a id="sym-855329"></a>

## UCaptureManagerGeneralTokens::OnPostEvaluate_Implementation

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerSettings/Public/Settings/CaptureManagerTemplateTokens.h, строка 41 · prototype

```
void UCaptureManagerGeneralTokens::OnPostEvaluate_Implementation()
```

[Разбор связанной реализации](symbols-0856.md#sym-855317)

<a id="sym-855330"></a>

## UE::CaptureManager::FAugmentedTakeUploadTask::FAugmentedTakeUploadTask

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/CaptureManagerUnrealEndpoint.cpp, строка 25 · prototype

```
UE::CaptureManager::FAugmentedTakeUploadTask::FAugmentedTakeUploadTask(TUniquePtr<FTakeUploadTask> InTakeUploadTask,TWeakPtr<FLiveLinkHubExportManager> InExportManager)
```

[Разбор связанной реализации](symbols-0856.md#sym-855336)

<a id="sym-855331"></a>

## UE::CaptureManager::FAugmentedTakeUploadTask::Start

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/CaptureManagerUnrealEndpoint.cpp, строка 27 · prototype

```
bool UE::CaptureManager::FAugmentedTakeUploadTask::Start(FLiveLinkHubExportClient::FTakeUploadParams InUploadParams)
```

[Разбор связанной реализации](symbols-0856.md#sym-855337)

<a id="sym-855332"></a>

## UE::CaptureManager::FAugmentedTakeUploadTask::Abort

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/CaptureManagerUnrealEndpoint.cpp, строка 28 · prototype

```
bool UE::CaptureManager::FAugmentedTakeUploadTask::Abort()
```

[Разбор связанной реализации](symbols-0856.md#sym-855338)

<a id="sym-855333"></a>

## UE::CaptureManager::FAugmentedTakeUploadTask::GetTaskID

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/CaptureManagerUnrealEndpoint.cpp, строка 29 · prototype

```
FGuid UE::CaptureManager::FAugmentedTakeUploadTask::GetTaskID() const
```

[Разбор связанной реализации](symbols-0856.md#sym-855339)

<a id="sym-855334"></a>

## UE::CaptureManager::FAugmentedTakeUploadTask::GetUserTask

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/CaptureManagerUnrealEndpoint.cpp, строка 33 · prototype

```
TWeakPtr<FTakeUploadTask> UE::CaptureManager::FAugmentedTakeUploadTask::GetUserTask() const
```

[Разбор связанной реализации](symbols-0856.md#sym-855340)

Комментарий исходника

```
Return a weak ptr, just to indicate that the lifetime of the upload task itself should be governed by this object,
users should just Pin() temporarily to use it but not hold onto the reference forever.
```

<a id="sym-855335"></a>

## UE::CaptureManager::operator ==

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/CaptureManagerUnrealEndpoint.cpp, строка 46 · function

```
bool UE::CaptureManager::operator ==(const FAugmentedTakeUploadTask & InLhs,const FAugmentedTakeUploadTask & InRhs)
```

AST · строки 46–49

```
48 Возвращает InLhs.GetTaskID() == InRhs.GetTaskID()
```

<a id="sym-855336"></a>

## UE::CaptureManager::FAugmentedTakeUploadTask::FAugmentedTakeUploadTask

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/CaptureManagerUnrealEndpoint.cpp, строка 51 · function

```
UE::CaptureManager::FAugmentedTakeUploadTask::FAugmentedTakeUploadTask(TUniquePtr<FTakeUploadTask> InTakeUploadTask,TWeakPtr<FLiveLinkHubExportManager> InExportManager)
```

AST · строки 51–60

```
54 Инициализирует — : // Convert the task into a shared ref, so we can share it in callbacks SharedTask(MakeShareable<FTakeUploadTask>(InTakeUploadTask.Release())), ExportManager(MoveTemp(InExportManager)), LogPrefix(FString::Printf(TEXT("[Upload Task %s]"), *SharedTask->GetTaskID().ToString()))
59 Пустое тело функции.
```

<a id="sym-855337"></a>

## UE::CaptureManager::FAugmentedTakeUploadTask::Start

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/CaptureManagerUnrealEndpoint.cpp, строка 62 · function

```
bool UE::CaptureManager::FAugmentedTakeUploadTask::Start(FLiveLinkHubExportClient::FTakeUploadParams InUploadParams)
```

AST · строки 62–112

```
64 Объявляет — FScopeLock Lock(&CriticalSection);
66 Если (ExportManagerWorkerID != UnsetWorkerID)
68   Вызывает UE_LOGF( LogCaptureManagerUnrealEndpoint, Error, "%ls Failed to start upload. An upload with this ID is already in progress", *LogPrefix )
74   Возвращает false
77 Объявляет — TSharedPtr<FLiveLinkHubExportManager> SharedExportManager = ExportManager.Pin();
79 Если (SharedExportManager)
81   Объявляет — const int32 WorkerID = SharedExportManager->ExportTake( InUploadParams, SharedTask->GetDataDirectory(), SharedTask->GetTakeMetadata() );
87   Если (WorkerID == INDEX_NONE)
89     Вызывает UE_LOGF( LogCaptureManagerUnrealEndpoint, Error, "%ls Failed to start upload. The export manager returned %d for the worker ID", *LogPrefix, WorkerID )
96     Возвращает false
99   Записывает в ExportManagerWorkerID значение WorkerID
100   Возвращает true
102 Иначе
104   Вызывает UE_LOGF( LogCaptureManagerUnrealEndpoint, Error, "%ls Failed to start upload. The export manager for this task has been destroyed", *LogPrefix )
110   Возвращает false
```

<a id="sym-855338"></a>

## UE::CaptureManager::FAugmentedTakeUploadTask::Abort

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/CaptureManagerUnrealEndpoint.cpp, строка 114 · function

```
bool UE::CaptureManager::FAugmentedTakeUploadTask::Abort()
```

AST · строки 114–167

```
116 Объявляет — TSharedPtr<FLiveLinkHubExportManager> SharedExportManager;
117 Объявляет — int32 WorkerID = UnsetWorkerID;
122 Объявляет — FScopeLock Lock(&CriticalSection);
124 Если (ExportManagerWorkerID == UnsetWorkerID)
128   Возвращает true
131 Записывает в SharedExportManager значение ExportManager.Pin()
132 Записывает в WorkerID значение ExportManagerWorkerID
135 Если (SharedExportManager)
137   Объявляет — const bool bIsAborted = SharedExportManager->AbortExport(WorkerID);
139   Если (bIsAborted)
142     Объявляет — FScopeLock Lock(&CriticalSection);
143     Записывает в ExportManagerWorkerID значение UnsetWorkerID
144     Возвращает true
146   Иначе
148     Вызывает UE_LOGF( LogCaptureManagerUnrealEndpoint, Error, "%ls Failed to abort upload. The export manager could not find a worker with this ID", *LogPrefix )
154     Возвращает false
157 Иначе
159   Вызывает UE_LOGF( LogCaptureManagerUnrealEndpoint, Error, "%ls Failed to abort upload. The export manager for this take has been destroyed", *LogPrefix )
165   Возвращает false
```

<a id="sym-855339"></a>

## UE::CaptureManager::FAugmentedTakeUploadTask::GetTaskID

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/CaptureManagerUnrealEndpoint.cpp, строка 169 · function

```
FGuid UE::CaptureManager::FAugmentedTakeUploadTask::GetTaskID() const
```

Возвращает результат SharedTask->GetTaskID без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 169–172

```
171 Возвращает SharedTask->GetTaskID()
```

<a id="sym-855340"></a>

## UE::CaptureManager::FAugmentedTakeUploadTask::GetUserTask

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/CaptureManagerUnrealEndpoint.cpp, строка 174 · function

```
TWeakPtr<FTakeUploadTask> UE::CaptureManager::FAugmentedTakeUploadTask::GetUserTask() const
```

Возвращает результат SharedTask.ToWeakPtr без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 174–177

```
176 Возвращает SharedTask.ToWeakPtr()
```

<a id="sym-855341"></a>

## UE::CaptureManager::FUnrealEndpoint::FImpl::FImpl

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/CaptureManagerUnrealEndpoint.cpp, строка 183 · prototype

```
UE::CaptureManager::FUnrealEndpoint::FImpl::FImpl(FUnrealEndpointInfo EndpointInfo)
```

[Разбор связанной реализации](symbols-0856.md#sym-855366)

<a id="sym-855342"></a>

## UE::CaptureManager::FUnrealEndpoint::FImpl::~FImpl

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/CaptureManagerUnrealEndpoint.cpp, строка 184 · prototype

```
UE::CaptureManager::FUnrealEndpoint::FImpl::~FImpl()
```

[Разбор связанной реализации](symbols-0856.md#sym-855367)

<a id="sym-855343"></a>

## UE::CaptureManager::FUnrealEndpoint::FImpl::BuildMessenger

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/CaptureManagerUnrealEndpoint.cpp, строка 186 · prototype

```
void UE::CaptureManager::FUnrealEndpoint::FImpl::BuildMessenger()
```

[Разбор связанной реализации](symbols-0856.md#sym-855368)

<a id="sym-855344"></a>

## UE::CaptureManager::FUnrealEndpoint::FImpl::StartConnection

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/CaptureManagerUnrealEndpoint.cpp, строка 188 · prototype

```
void UE::CaptureManager::FUnrealEndpoint::FImpl::StartConnection()
```

[Разбор связанной реализации](symbols-0856.md#sym-855373)

<a id="sym-855345"></a>

## UE::CaptureManager::FUnrealEndpoint::FImpl::StopConnection

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/CaptureManagerUnrealEndpoint.cpp, строка 189 · prototype

```
void UE::CaptureManager::FUnrealEndpoint::FImpl::StopConnection()
```

[Разбор связанной реализации](symbols-0856.md#sym-855374)

<a id="sym-855346"></a>

## UE::CaptureManager::FUnrealEndpoint::FImpl::Retire

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/CaptureManagerUnrealEndpoint.cpp, строка 190 · prototype

```
void UE::CaptureManager::FUnrealEndpoint::FImpl::Retire()
```

[Разбор связанной реализации](symbols-0856.md#sym-855375)

<a id="sym-855347"></a>

## UE::CaptureManager::FUnrealEndpoint::FImpl::WaitForConnectionState

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/CaptureManagerUnrealEndpoint.cpp, строка 192 · prototype

```
bool UE::CaptureManager::FUnrealEndpoint::FImpl::WaitForConnectionState(const FUnrealEndpoint::EConnectionState InConnectionState,int32 InTimeoutMs) const
```

[Разбор связанной реализации](symbols-0856.md#sym-855376)

<a id="sym-855348"></a>

## UE::CaptureManager::FUnrealEndpoint::FImpl::GetOrCreateExportManager

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/CaptureManagerUnrealEndpoint.cpp, строка 193 · prototype

```
TSharedRef<FLiveLinkHubExportManager> UE::CaptureManager::FUnrealEndpoint::FImpl::GetOrCreateExportManager(const FGuid & InClientID,const FGuid & InCaptureSourceID)
```

[Разбор связанной реализации](symbols-0856.md#sym-855378)

<a id="sym-855349"></a>

## UE::CaptureManager::FUnrealEndpoint::FImpl::AddTakeUploadTask

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/CaptureManagerUnrealEndpoint.cpp, строка 194 · prototype

```
bool UE::CaptureManager::FUnrealEndpoint::FImpl::AddTakeUploadTask(TUniquePtr<FTakeUploadTask> InTakeUploadTask)
```

[Разбор связанной реализации](symbols-0856.md#sym-855380)

<a id="sym-855350"></a>

## UE::CaptureManager::FUnrealEndpoint::FImpl::TaskIDNotTracked

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/CaptureManagerUnrealEndpoint.cpp, строка 195 · prototype

```
bool UE::CaptureManager::FUnrealEndpoint::FImpl::TaskIDNotTracked(const FGuid & TaskID)
```

[Разбор связанной реализации](symbols-0856.md#sym-855381)

<a id="sym-855351"></a>

## UE::CaptureManager::FUnrealEndpoint::FImpl::CancelTakeUploadTask

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/CaptureManagerUnrealEndpoint.cpp, строка 196 · prototype

```
void UE::CaptureManager::FUnrealEndpoint::FImpl::CancelTakeUploadTask(FGuid InTakeUploadTask)
```

[Разбор связанной реализации](symbols-0856.md#sym-855383)

<a id="sym-855352"></a>

## UE::CaptureManager::FUnrealEndpoint::FImpl::GetInfo

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/CaptureManagerUnrealEndpoint.cpp, строка 197 · prototype

```
FUnrealEndpointInfo UE::CaptureManager::FUnrealEndpoint::FImpl::GetInfo() const
```

[Разбор связанной реализации](symbols-0856.md#sym-855391)

<a id="sym-855353"></a>

## UE::CaptureManager::FUnrealEndpoint::FImpl::OnMessengerUploadCompleted

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/CaptureManagerUnrealEndpoint.cpp, строка 199 · prototype

```
void UE::CaptureManager::FUnrealEndpoint::FImpl::OnMessengerUploadCompleted(const FGuid & InCaptureSourceID,const FGuid & InTakeUploadID,FString InMessage,int32 InCode)
```

[Разбор связанной реализации](symbols-0856.md#sym-855385)

<a id="sym-855354"></a>

## UE::CaptureManager::FUnrealEndpoint::FImpl::OnMessengerUploadProgressed

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/CaptureManagerUnrealEndpoint.cpp, строка 200 · prototype

```
void UE::CaptureManager::FUnrealEndpoint::FImpl::OnMessengerUploadProgressed(const FGuid & InCaptureSourceID,const FGuid & InTakeUploadID,double InProgress)
```

[Разбор связанной реализации](symbols-0856.md#sym-855387)

<a id="sym-855355"></a>

## UE::CaptureManager::FUnrealEndpoint::FImpl::OnMessengerDisconnect

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/CaptureManagerUnrealEndpoint.cpp, строка 201 · prototype

```
void UE::CaptureManager::FUnrealEndpoint::FImpl::OnMessengerDisconnect()
```

[Разбор связанной реализации](symbols-0856.md#sym-855389)

<a id="sym-855356"></a>

## UE::CaptureManager::FUnrealEndpoint::FImpl::OnMessengerConnectResponse

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/CaptureManagerUnrealEndpoint.cpp, строка 202 · prototype

```
void UE::CaptureManager::FUnrealEndpoint::FImpl::OnMessengerConnectResponse(const FConnectResponse & InResponse)
```

[Разбор связанной реализации](symbols-0856.md#sym-855390)

<a id="sym-855357"></a>

## UE::CaptureManager::FUnrealEndpoint::FUnrealEndpoint

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/CaptureManagerUnrealEndpoint.cpp, строка 221 · function

```
UE::CaptureManager::FUnrealEndpoint::FUnrealEndpoint(FUnrealEndpointInfo EndpointInfo)
```

AST · строки 221–224

```
221 Инициализирует — : Impl(MakeShared<FImpl>(EndpointInfo))
223 Пустое тело функции.
```

<a id="sym-855358"></a>

## UE::CaptureManager::FUnrealEndpoint::~FUnrealEndpoint

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/CaptureManagerUnrealEndpoint.cpp, строка 226 · prototype

```
UE::CaptureManager::FUnrealEndpoint::~FUnrealEndpoint()
```

Явное объявление · строки 226–226

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-855359"></a>

## UE::CaptureManager::FUnrealEndpoint::StartConnection

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/CaptureManagerUnrealEndpoint.cpp, строка 228 · function

```
void UE::CaptureManager::FUnrealEndpoint::StartConnection()
```

Передаёт управление Impl->StartConnection без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 228–231

```
230 Вызывает Impl->StartConnection()
```

<a id="sym-855360"></a>

## UE::CaptureManager::FUnrealEndpoint::StopConnection

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/CaptureManagerUnrealEndpoint.cpp, строка 233 · function

```
void UE::CaptureManager::FUnrealEndpoint::StopConnection()
```

Передаёт управление Impl->StopConnection без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 233–236

```
235 Вызывает Impl->StopConnection()
```

<a id="sym-855361"></a>

## UE::CaptureManager::FUnrealEndpoint::Retire

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/CaptureManagerUnrealEndpoint.cpp, строка 238 · function

```
void UE::CaptureManager::FUnrealEndpoint::Retire()
```

Передаёт управление Impl->Retire без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 238–241

```
240 Вызывает Impl->Retire()
```

<a id="sym-855362"></a>

## UE::CaptureManager::FUnrealEndpoint::WaitForConnectionState

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/CaptureManagerUnrealEndpoint.cpp, строка 243 · function

```
bool UE::CaptureManager::FUnrealEndpoint::WaitForConnectionState(const FUnrealEndpoint::EConnectionState InConnectionState,int32 InTimeoutMs) const
```

Возвращает результат Impl->WaitForConnectionState с аргументами InConnectionState, InTimeoutMs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 243–246

```
245 Возвращает Impl->WaitForConnectionState(InConnectionState, InTimeoutMs)
```

<a id="sym-855363"></a>

## UE::CaptureManager::FUnrealEndpoint::AddTakeUploadTask

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/CaptureManagerUnrealEndpoint.cpp, строка 248 · function

```
bool UE::CaptureManager::FUnrealEndpoint::AddTakeUploadTask(TUniquePtr<FTakeUploadTask> InTakeUploadTask)
```

AST · строки 248–251

```
250 Возвращает Impl->AddTakeUploadTask(MoveTemp(InTakeUploadTask))
```

<a id="sym-855364"></a>

## UE::CaptureManager::FUnrealEndpoint::CancelTakeUploadTask

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/CaptureManagerUnrealEndpoint.cpp, строка 253 · function

```
void UE::CaptureManager::FUnrealEndpoint::CancelTakeUploadTask(FGuid InTakeUploadTask)
```

AST · строки 253–256

```
255 Вызывает Impl->CancelTakeUploadTask(MoveTemp(InTakeUploadTask))
```

<a id="sym-855365"></a>

## UE::CaptureManager::FUnrealEndpoint::GetInfo

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/CaptureManagerUnrealEndpoint.cpp, строка 258 · function

```
FUnrealEndpointInfo UE::CaptureManager::FUnrealEndpoint::GetInfo() const
```

Возвращает результат Impl->GetInfo без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 258–261

```
260 Возвращает Impl->GetInfo()
```

<a id="sym-855366"></a>

## UE::CaptureManager::FUnrealEndpoint::FImpl::FImpl

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/CaptureManagerUnrealEndpoint.cpp, строка 263 · function

```
UE::CaptureManager::FUnrealEndpoint::FImpl::FImpl(FUnrealEndpointInfo InEndpointInfo)
```

Границы Ctags · строки 263–270

```
269 Пустое тело функции.
```

<a id="sym-855367"></a>

## UE::CaptureManager::FUnrealEndpoint::FImpl::~FImpl

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/CaptureManagerUnrealEndpoint.cpp, строка 272 · function

```
UE::CaptureManager::FUnrealEndpoint::FImpl::~FImpl()
```

Границы Ctags · строки 272–277

```
276 Вызывает checkf(!bConnectionIsStarted, TEXT("The user is expected to have called StopConnection before destruction"))
```

<a id="sym-855368"></a>

## UE::CaptureManager::FUnrealEndpoint::FImpl::BuildMessenger

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/CaptureManagerUnrealEndpoint.cpp, строка 279 · function

```
void UE::CaptureManager::FUnrealEndpoint::FImpl::BuildMessenger()
```

Границы Ctags · строки 279–335

```
281 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FUnrealEndpoint_BuildMessenger)
283 Объявляет — TSharedPtr<FMessengerType> TheMessenger = MakeShared<FMessengerType>();
285 Вызывает TheMessenger->SetDisconnectHandler(FConnectStarter::FDisconnectHandler::CreateRaw(this, &FImpl::OnMessengerDisconnect))
286 Вызывает TheMessenger->SetUploadCallbacks( FUploadStateHandler::FUploadStateCallback::CreateLambda( [WeakThis = AsWeak()](const FGuid& InCaptureSourceID, const FGuid& InTakeUploadID, double InProgress) { using namespace UE::Tasks; auto Task = [WeakThis, InCaptureSourceID, InTakeUploadID, InProgress]() { TSharedPtr<FUnrealEndpoint::FImpl> This = WeakThis.Pin(); if (This) { This->OnMessengerUploadProgressed(InCaptureSourceID, InTakeUploadID, InProgress); } }; // Offload the task onto a background thread (i.e. never on a foreground thread, unlike AsyncTask/AnyThread). Launch(UE_SOURCE_LOCATION, MoveTemp(Task), ETaskPriority::BackgroundNormal); } ), FUploadStateHandler::FUploadFinishedCallback::CreateLambda( [WeakThis = AsWeak()](const FGuid& InCaptureSourceID, const FGuid& InTakeUploadID, FString InMessage, const int32 InCode) { using namespace UE::Tasks; auto Task = [WeakThis, InCaptureSourceID, InTakeUploadID, Message = MoveTemp(InMessage), InCode]() mutable { TSharedPtr<FUnrealEndpoint::FImpl> This = WeakThis.Pin(); if (This) { This->OnMessengerUploadCompleted(InCaptureSourceID, InTakeUploadID, MoveTemp(Message), InCode); } }; // Offload the task onto a background thread (i.e. never on a foreground thread, unlike AsyncTask/AnyThread). // Basically so we don't block the message bus by doing things like directory traversal/removal. Launch(UE_SOURCE_LOCATION, MoveTemp(Task), ETaskPriority::BackgroundNormal); } ) )
329 Вызывает TheMessenger->SetAddress(EndpointInfo.MessageAddress)
330 Вызывает TheMessenger->Connect(FConnectStarter::FConnectHandler::CreateRaw(this, &FUnrealEndpoint::FImpl::OnMessengerConnectResponse))
333 Объявляет — std::lock_guard<std::mutex> Lock(Mutex);
334 Записывает в Messenger значение MoveTemp(TheMessenger)
```

<a id="sym-855369"></a>

## UE::CaptureManager::FUnrealEndpoint::FImpl::BuildMessenger::__anon004f57480102

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/CaptureManagerUnrealEndpoint.cpp, строка 289 · function

```
UE::CaptureManager::FUnrealEndpoint::FImpl::BuildMessenger::__anon004f57480102(const FGuid& InCaptureSourceID, const FGuid& InTakeUploadID, double InProgress)
```

Лямбда AST · строки 289–304

```
288 Захват лямбды — [WeakThis = AsWeak()]
290 Объявляет — using namespace UE::Tasks;
292 Объявляет — auto Task = [WeakThis, InCaptureSourceID, InTakeUploadID, InProgress]() { TSharedPtr<FUnrealEndpoint::FImpl> This = WeakThis.Pin(); if (This) { This->OnMessengerUploadProgressed(InCaptureSourceID, InTakeUploadID, InProgress); } };
303 Вызывает Launch(UE_SOURCE_LOCATION, MoveTemp(Task), ETaskPriority::BackgroundNormal)
```

<a id="sym-855370"></a>

## UE::CaptureManager::FUnrealEndpoint::FImpl::BuildMessenger::__anon004f57480102::__anon004f57480202

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/CaptureManagerUnrealEndpoint.cpp, строка 293 · function

```
UE::CaptureManager::FUnrealEndpoint::FImpl::BuildMessenger::__anon004f57480102::__anon004f57480202()
```

Лямбда AST · строки 293–300

```
292 Захват лямбды — [WeakThis, InCaptureSourceID, InTakeUploadID, InProgress]
294 Объявляет — TSharedPtr<FUnrealEndpoint::FImpl> This = WeakThis.Pin();
296 Если (This)
298   Вызывает This->OnMessengerUploadProgressed(InCaptureSourceID, InTakeUploadID, InProgress)
```

<a id="sym-855371"></a>

## UE::CaptureManager::FUnrealEndpoint::FImpl::BuildMessenger::__anon004f57480302

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/CaptureManagerUnrealEndpoint.cpp, строка 308 · function

```
UE::CaptureManager::FUnrealEndpoint::FImpl::BuildMessenger::__anon004f57480302(const FGuid& InCaptureSourceID, const FGuid& InTakeUploadID, FString InMessage, const int32 InCode)
```

Лямбда AST · строки 308–324

```
307 Захват лямбды — [WeakThis = AsWeak()]
309 Объявляет — using namespace UE::Tasks;
311 Объявляет — auto Task = [WeakThis, InCaptureSourceID, InTakeUploadID, Message = MoveTemp(InMessage), InCode]() mutable { TSharedPtr<FUnrealEndpoint::FImpl> This = WeakThis.Pin(); if (This) { This->OnMessengerUploadCompleted(InCaptureSourceID, InTakeUploadID, MoveTemp(Message), InCode); } };
323 Вызывает Launch(UE_SOURCE_LOCATION, MoveTemp(Task), ETaskPriority::BackgroundNormal)
```

<a id="sym-855372"></a>

## UE::CaptureManager::FUnrealEndpoint::FImpl::BuildMessenger::__anon004f57480302::__anon004f57480402

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/CaptureManagerUnrealEndpoint.cpp, строка 312 · function

```
UE::CaptureManager::FUnrealEndpoint::FImpl::BuildMessenger::__anon004f57480302::__anon004f57480402()
```

Лямбда AST · строки 312–319

```
311 Захват лямбды — [WeakThis, InCaptureSourceID, InTakeUploadID, Message = MoveTemp(InMessage), InCode]
313 Объявляет — TSharedPtr<FUnrealEndpoint::FImpl> This = WeakThis.Pin();
315 Если (This)
317   Вызывает This->OnMessengerUploadCompleted(InCaptureSourceID, InTakeUploadID, MoveTemp(Message), InCode)
```

<a id="sym-855373"></a>

## UE::CaptureManager::FUnrealEndpoint::FImpl::StartConnection

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/CaptureManagerUnrealEndpoint.cpp, строка 337 · function

```
void UE::CaptureManager::FUnrealEndpoint::FImpl::StartConnection()
```

Границы Ctags · строки 337–360

```
339 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FUnrealEndpoint_StartConnection)
341 Если (bIsRetired)
343   Вызывает UE_LOGF( LogCaptureManagerUnrealEndpoint, Warning, "%ls Ignoring request to start connection, this endpoint has been retired", *LogPrefix )
349   Завершает вызов без значения
352 Если (bConnectionIsStarted)
355   Завершает вызов без значения
358 Записывает в bConnectionIsStarted значение true
359 Вызывает BuildMessenger()
```

<a id="sym-855374"></a>

## UE::CaptureManager::FUnrealEndpoint::FImpl::StopConnection

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/CaptureManagerUnrealEndpoint.cpp, строка 362 · function

```
void UE::CaptureManager::FUnrealEndpoint::FImpl::StopConnection()
```

Границы Ctags · строки 362–415

```
364 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FUnrealEndpoint_StopConnection)
366 Если (!bConnectionIsStarted)
369   Вызывает check(!bIsConnected)
370   Завершает вызов без значения
375 Объявляет — TSharedPtr<FMessengerType> TheMessenger;
376 Объявляет — TArray<TSharedRef<FAugmentedTakeUploadTask>> TasksToAbort;
379 Объявляет — std::lock_guard<std::mutex> Lock(Mutex);
380 Записывает в TheMessenger значение Messenger
381 Вызывает Messenger.Reset()
383 Записывает в TasksToAbort значение MoveTemp(TakeUploadTasks)
384 Вызывает TakeUploadTasks.Empty()
387 Перебор — for (TSharedRef<FAugmentedTakeUploadTask>& TaskToAbort : TasksToAbort)
389   Объявляет — const bool bIsAborted = TaskToAbort->Abort();
391   Если (!bIsAborted)
393     Вызывает UE_LOGF( LogCaptureManagerUnrealEndpoint, Warning, "%ls Failed to abort take upload task %ls while stopping the connection", *LogPrefix, *TaskToAbort->GetTaskID().ToString() )
403 Если (TheMessenger)
405   Вызывает TheMessenger->Disconnect()
406   Вызывает TheMessenger->SetDisconnectHandler(nullptr)
407   Вызывает TheMessenger->SetUploadCallbacks(nullptr, nullptr)
410   Вызывает TheMessenger.Reset()
413 Вызывает check(!bIsConnected)
414 Записывает в bConnectionIsStarted значение false
```

<a id="sym-855375"></a>

## UE::CaptureManager::FUnrealEndpoint::FImpl::Retire

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/CaptureManagerUnrealEndpoint.cpp, строка 417 · function

```
void UE::CaptureManager::FUnrealEndpoint::FImpl::Retire()
```

Границы Ctags · строки 417–430

```
419 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FUnrealEndpoint_Retire)
427 Записывает в bIsRetired значение true
429 Вызывает StopConnection()
```

<a id="sym-855376"></a>

## UE::CaptureManager::FUnrealEndpoint::FImpl::WaitForConnectionState

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/CaptureManagerUnrealEndpoint.cpp, строка 432 · function

```
bool UE::CaptureManager::FUnrealEndpoint::FImpl::WaitForConnectionState(const FUnrealEndpoint::EConnectionState InConnectionState,const int32 TimeoutMs) const
```

Границы Ctags · строки 432–459

```
434 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FUnrealEndpoint_WaitForConnectionState)
436 Объявляет — std::unique_lock<std::mutex> Lock(Mutex);
438 Объявляет — bool bWaitSuccess = ConditionVariable.wait_for( Lock, std::chrono::milliseconds(TimeoutMs), [this, InConnectionState]() -> bool { switch (InConnectionState) { case EConnectionState::Connected: return bIsConnected; case EConnectionState::Disconnected: return !bIsConnected; default: check(false); return false; } } );
458 Возвращает bWaitSuccess
```

<a id="sym-855377"></a>

## UE::CaptureManager::FUnrealEndpoint::FImpl::WaitForConnectionState::__anon004f57480502

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/CaptureManagerUnrealEndpoint.cpp, строка 442 · function

```
bool UE::CaptureManager::FUnrealEndpoint::FImpl::WaitForConnectionState::__anon004f57480502()
```

Лямбда AST · строки 442–455

```
441 Захват лямбды — [this, InConnectionState]
443 Выбор ветви — switch (InConnectionState)
445   Ветка EConnectionState::Connected
446     Возвращает bIsConnected
448   Ветка EConnectionState::Disconnected
449     Возвращает !bIsConnected
451   Ветка default
452     Вызывает check(false)
453     Возвращает false
```

<a id="sym-855378"></a>

## UE::CaptureManager::FUnrealEndpoint::FImpl::GetOrCreateExportManager

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/CaptureManagerUnrealEndpoint.cpp, строка 461 · function

```
TSharedRef<FLiveLinkHubExportManager> UE::CaptureManager::FUnrealEndpoint::FImpl::GetOrCreateExportManager(const FGuid & InClientID,const FGuid & InCaptureSourceID)
```

Границы Ctags · строки 461–505

```
468 Объявляет — TSharedRef<FLiveLinkHubExportManager>* FoundExportManager = ExportManagersByCaptureSourceID.Find(InCaptureSourceID);
470 Если (FoundExportManager)
472   Возвращает *FoundExportManager
475 Объявляет — auto OnDataUploaded = [WeakThis = AsWeak(), CaptureSourceID = InCaptureSourceID](const FGuid& InTakeUploadID, FUploadVoidResult InResult) { if (InResult.HasError()) { TSharedPtr<FUnrealEndpoint::FImpl> This = WeakThis.Pin(); if (This) { This->OnMessengerUploadCompleted(CaptureSourceID, InTakeUploadID, InResult.GetError().GetText().ToString(), InResult.GetError().GetCode()); } else { UE_LOGF( LogCaptureManagerUnrealEndpoint, Error, "Failed to report export manager error to the endpoint, the endpoint has been destroyed: ErrorMessage=%ls, ErrorCode=%d", *InResult.GetError().GetText().ToString(), InResult.GetError().GetCode() ); } } };
498 Возвращает ExportManagersByCaptureSourceID.Emplace( InCaptureSourceID, MakeShared<FLiveLinkHubExportManager>( InClientID, FLiveLinkHubExportClient::FOnDataUploaded::CreateLambda(MoveTemp(OnDataUploaded)) ) )
```

<a id="sym-855379"></a>

## UE::CaptureManager::FUnrealEndpoint::FImpl::GetOrCreateExportManager::__anon004f57480602

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/CaptureManagerUnrealEndpoint.cpp, строка 476 · function

```
UE::CaptureManager::FUnrealEndpoint::FImpl::GetOrCreateExportManager::__anon004f57480602(const FGuid& InTakeUploadID, FUploadVoidResult InResult)
```

Лямбда AST · строки 476–496

```
475 Захват лямбды — [WeakThis = AsWeak(), CaptureSourceID = InCaptureSourceID]
477 Если (InResult.HasError())
479   Объявляет — TSharedPtr<FUnrealEndpoint::FImpl> This = WeakThis.Pin();
481   Если (This)
483     Вызывает This->OnMessengerUploadCompleted(CaptureSourceID, InTakeUploadID, InResult.GetError().GetText().ToString(), InResult.GetError().GetCode())
485   Иначе
487     Вызывает UE_LOGF( LogCaptureManagerUnrealEndpoint, Error, "Failed to report export manager error to the endpoint, the endpoint has been destroyed: ErrorMessage=%ls, ErrorCode=%d", *InResult.GetError().GetText().ToString(), InResult.GetError().GetCode() )
```

<a id="sym-855380"></a>

## UE::CaptureManager::FUnrealEndpoint::FImpl::AddTakeUploadTask

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/CaptureManagerUnrealEndpoint.cpp, строка 507 · function

```
bool UE::CaptureManager::FUnrealEndpoint::FImpl::AddTakeUploadTask(TUniquePtr<FTakeUploadTask> InTakeUploadTask)
```

Границы Ctags · строки 507–584

```
509 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FUnrealEndpoint_AddTakeUploadTask)
511 Если (!ensure(InTakeUploadTask))
513   Вызывает UE_LOGF( LogCaptureManagerUnrealEndpoint, Error, "%ls Failed to upload take, the supplied task was invalid (nullptr)", *LogPrefix )
519   Возвращает false
522 Если (bIsRetired)
524   Вызывает UE_LOGF( LogCaptureManagerUnrealEndpoint, Error, "%ls Failed to upload take, the endpoint has been retired", *LogPrefix )
530   Возвращает false
533 Объявляет — std::lock_guard<std::mutex> Lock(Mutex);
535 Если (!ensure(Messenger))
537   Вызывает UE_LOGF( LogCaptureManagerUnrealEndpoint, Error, "%ls, Failed to upload take, the underlying messenger has not been initialized", *LogPrefix )
543   Возвращает false
546 Объявляет — FGuid ClientID;
547 Объявляет — const bool bParseOk = FGuid::Parse(Messenger->GetOwnAddress().ToString(), ClientID);
549 Если (!ensure(bParseOk))
551   Вызывает UE_LOGF( LogCaptureManagerUnrealEndpoint, Error, "%ls Failed to upload take, we failed to parse the address of the messenger", *LogPrefix )
557   Возвращает false
560 Объявляет — TSharedRef<FLiveLinkHubExportManager> ExportManager = GetOrCreateExportManager(ClientID, InTakeUploadTask->GetCaptureSourceID());
562 Объявляет — const FGuid TaskID = InTakeUploadTask->GetTaskID();
564 Объявляет — FLiveLinkHubExportClient::FTakeUploadParams UploadParams;
565 Записывает в UploadParams.CaptureSourceId значение InTakeUploadTask->GetCaptureSourceID()
566 Записывает в UploadParams.CaptureSourceName значение InTakeUploadTask->GetCaptureSourceName()
567 Записывает в UploadParams.TakeUploadId значение TaskID
568 Записывает в UploadParams.IpAddress значение EndpointInfo.IPAddress
569 Записывает в UploadParams.Port значение EndpointInfo.ImportServicePort
571 Вызывает checkf(TaskIDNotTracked(TaskID), TEXT("Task ID is already being tracked, it must be unique for each task"))
573 Объявляет — TSharedRef<FAugmentedTakeUploadTask> TakeUploadTask = MakeShared<FAugmentedTakeUploadTask>(MoveTemp(InTakeUploadTask), ExportManager.ToWeakPtr());
575 Объявляет — const bool bUploadIsStarted = TakeUploadTask->Start(MoveTemp(UploadParams));
577 Если (bUploadIsStarted)
579   Вызывает TakeUploadTasks.Emplace(MoveTemp(TakeUploadTask))
583 Возвращает bUploadIsStarted
```

<a id="sym-855381"></a>

## UE::CaptureManager::FUnrealEndpoint::FImpl::TaskIDNotTracked

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/CaptureManagerUnrealEndpoint.cpp, строка 586 · function

```
bool UE::CaptureManager::FUnrealEndpoint::FImpl::TaskIDNotTracked(const FGuid & TaskID)
```

Границы Ctags · строки 586–598

```
590 Объявляет — const TSharedRef<FAugmentedTakeUploadTask>* TaskWithThisID = TakeUploadTasks.FindByPredicate( [&TaskID](const TSharedRef<FAugmentedTakeUploadTask>& InTask) { return InTask->GetTaskID() == TaskID; } );
597 Возвращает TaskWithThisID == nullptr
```

<a id="sym-855382"></a>

## UE::CaptureManager::FUnrealEndpoint::FImpl::TaskIDNotTracked::__anon004f57480702

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/CaptureManagerUnrealEndpoint.cpp, строка 592 · function

```
UE::CaptureManager::FUnrealEndpoint::FImpl::TaskIDNotTracked::__anon004f57480702(const TSharedRef<FAugmentedTakeUploadTask>& InTask)
```

Лямбда AST · строки 592–594

```
591 Захват лямбды — [&TaskID]
593 Возвращает InTask->GetTaskID() == TaskID
```

<a id="sym-855383"></a>

## UE::CaptureManager::FUnrealEndpoint::FImpl::CancelTakeUploadTask

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/CaptureManagerUnrealEndpoint.cpp, строка 600 · function

```
void UE::CaptureManager::FUnrealEndpoint::FImpl::CancelTakeUploadTask(const FGuid InTakeUploadTaskID)
```

Границы Ctags · строки 600–643

```
602 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FUnrealEndpoint_CancelTakeUploadTask)
604 Если (bIsRetired)
606   Вызывает UE_LOGF( LogCaptureManagerUnrealEndpoint, Error, "%ls Failed to cancel task %ls. This endpoint has been retired", *LogPrefix, *InTakeUploadTaskID.ToString() )
613   Завершает вызов без значения
616 Объявляет — std::lock_guard<std::mutex> Lock(Mutex);
618 Объявляет — TSharedRef<FAugmentedTakeUploadTask>* TakeUploadTask = TakeUploadTasks.FindByPredicate( [&InTakeUploadTaskID](const TSharedRef<FAugmentedTakeUploadTask>& InTask) { return InTask->GetTaskID() == InTakeUploadTaskID; } );
625 Если (TakeUploadTask)
627   Объявляет — const bool bUploadIsAborted = (*TakeUploadTask)->Abort();
629   Если (!bUploadIsAborted)
631     Вызывает UE_LOGF( LogCaptureManagerUnrealEndpoint, Error, "%ls Failed to abort task %ls", *LogPrefix, *(*TakeUploadTask)->GetTaskID().ToString() )
```

<a id="sym-855384"></a>

## UE::CaptureManager::FUnrealEndpoint::FImpl::CancelTakeUploadTask::__anon004f57480802

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/CaptureManagerUnrealEndpoint.cpp, строка 620 · function

```
UE::CaptureManager::FUnrealEndpoint::FImpl::CancelTakeUploadTask::__anon004f57480802(const TSharedRef<FAugmentedTakeUploadTask>& InTask)
```

Лямбда AST · строки 620–622

```
619 Захват лямбды — [&InTakeUploadTaskID]
621 Возвращает InTask->GetTaskID() == InTakeUploadTaskID
```

<a id="sym-855385"></a>

## UE::CaptureManager::FUnrealEndpoint::FImpl::OnMessengerUploadCompleted

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/CaptureManagerUnrealEndpoint.cpp, строка 645 · function

```
void UE::CaptureManager::FUnrealEndpoint::FImpl::OnMessengerUploadCompleted(const FGuid & InCaptureSourceID,const FGuid & InTakeUploadID,const FString InMessage,const int32 InCode)
```

Границы Ctags · строки 645–696

```
652 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FUnrealEndpoint_OnMessengerUploadCompleted)
654 Объявляет — std::unique_lock<std::mutex> Lock(Mutex);
656 Объявляет — const TSharedRef<FAugmentedTakeUploadTask>* FoundTask = TakeUploadTasks.FindByPredicate( [&InTakeUploadID](const TSharedRef<FAugmentedTakeUploadTask>& InTask) { return InTask->GetTaskID() == InTakeUploadID; } );
663 Если (FoundTask)
665   Объявляет — TSharedPtr<FTakeUploadTask> TakeUploadTask = (*FoundTask)->GetUserTask().Pin();
668   Объявляет — const int32 Index = static_cast<int32>(FoundTask - TakeUploadTasks.GetData());
669   Вызывает TakeUploadTasks.RemoveAt(Index)
671   Вызывает Lock.unlock()
673   Если (TakeUploadTask)
675     Вызывает TakeUploadTask->Complete().ExecuteIfBound(InMessage, InCode)
677   Иначе
679     Вызывает UE_LOGF( LogCaptureManagerUnrealEndpoint, Error, "%ls Failed to update completion state for task %ls (task has already been destroyed). " "Completion state was (Message=%ls, Code=%d)", *LogPrefix, *InTakeUploadID.ToString(), *InMessage, InCode )
```

<a id="sym-855386"></a>

## UE::CaptureManager::FUnrealEndpoint::FImpl::OnMessengerUploadCompleted::__anon004f57480902

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/CaptureManagerUnrealEndpoint.cpp, строка 658 · function

```
UE::CaptureManager::FUnrealEndpoint::FImpl::OnMessengerUploadCompleted::__anon004f57480902(const TSharedRef<FAugmentedTakeUploadTask>& InTask)
```

Лямбда AST · строки 658–660

```
657 Захват лямбды — [&InTakeUploadID]
659 Возвращает InTask->GetTaskID() == InTakeUploadID
```

<a id="sym-855387"></a>

## UE::CaptureManager::FUnrealEndpoint::FImpl::OnMessengerUploadProgressed

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/CaptureManagerUnrealEndpoint.cpp, строка 698 · function

```
void UE::CaptureManager::FUnrealEndpoint::FImpl::OnMessengerUploadProgressed(const FGuid & InCaptureSourceID,const FGuid & InTakeUploadID,double InProgress)
```

Границы Ctags · строки 698–747

```
704 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FUnrealEndpoint_OnMessengerUploadProgressed)
706 Объявляет — std::unique_lock<std::mutex> Lock(Mutex);
708 Объявляет — const TSharedRef<FAugmentedTakeUploadTask>* TakeUploadTask = TakeUploadTasks.FindByPredicate( [&InTakeUploadID](const TSharedRef<FAugmentedTakeUploadTask>& InTask) { return InTask->GetTaskID() == InTakeUploadID; } );
715 Если (TakeUploadTask)
717   Объявляет — TSharedPtr<FTakeUploadTask> TheTakeUploadTask = (*TakeUploadTask)->GetUserTask().Pin();
718   Вызывает Lock.unlock()
720   Если (TheTakeUploadTask)
722     Вызывает TheTakeUploadTask->Progressed().ExecuteIfBound(InProgress)
724   Иначе
726     Вызывает UE_LOGF( LogCaptureManagerUnrealEndpoint, Error, "%ls Failed to update progress for task %ls (task has already been destroyed). Progress was %.4f", *LogPrefix, *InTakeUploadID.ToString(), InProgress )
736 Иначе
738   Вызывает UE_LOGF( LogCaptureManagerUnrealEndpoint, Error, "%ls Failed to update progress for task %ls (task not found). Progress was %.4f", *LogPrefix, *InTakeUploadID.ToString(), InProgress )
```

<a id="sym-855388"></a>

## UE::CaptureManager::FUnrealEndpoint::FImpl::OnMessengerUploadProgressed::__anon004f57480a02

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/CaptureManagerUnrealEndpoint.cpp, строка 710 · function

```
UE::CaptureManager::FUnrealEndpoint::FImpl::OnMessengerUploadProgressed::__anon004f57480a02(const TSharedRef<FAugmentedTakeUploadTask>& InTask)
```

Лямбда AST · строки 710–712

```
709 Захват лямбды — [&InTakeUploadID]
711 Возвращает InTask->GetTaskID() == InTakeUploadID
```

<a id="sym-855389"></a>

## UE::CaptureManager::FUnrealEndpoint::FImpl::OnMessengerDisconnect

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/CaptureManagerUnrealEndpoint.cpp, строка 749 · function

```
void UE::CaptureManager::FUnrealEndpoint::FImpl::OnMessengerDisconnect()
```

Границы Ctags · строки 749–764

```
751 Объявляет — TMap<FGuid, TSharedRef<FLiveLinkHubExportManager>> LocalExportManagersByCaptureSourceID;
754 Объявляет — std::lock_guard<std::mutex> Lock(Mutex);
755 Записывает в LocalExportManagersByCaptureSourceID значение ExportManagersByCaptureSourceID
756 Вызывает ExportManagersByCaptureSourceID.Empty()
758 Записывает в bIsConnected значение false
761 Вызывает LocalExportManagersByCaptureSourceID.Empty()
763 Вызывает ConditionVariable.notify_one()
```

<a id="sym-855390"></a>

## UE::CaptureManager::FUnrealEndpoint::FImpl::OnMessengerConnectResponse

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/CaptureManagerUnrealEndpoint.cpp, строка 766 · function

```
void UE::CaptureManager::FUnrealEndpoint::FImpl::OnMessengerConnectResponse(const FConnectResponse & InResponse)
```

Границы Ctags · строки 766–780

```
768 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FUnrealEndpoint_OnMessengerConnectResponse)
771 Объявляет — std::lock_guard<std::mutex> Lock(Mutex);
772 Записывает в bIsConnected значение InResponse.Status == EStatus::Ok
774 Вызывает ConditionVariable.notify_one()
776 Если (!bIsConnected)
778   Вызывает UE_LOGF(LogCaptureManagerUnrealEndpoint, Error, "%ls Failed to connect to the client", *LogPrefix)
```

<a id="sym-855391"></a>

## UE::CaptureManager::FUnrealEndpoint::FImpl::GetInfo

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/CaptureManagerUnrealEndpoint.cpp, строка 782 · function

```
FUnrealEndpointInfo UE::CaptureManager::FUnrealEndpoint::FImpl::GetInfo() const
```

Границы Ctags · строки 782–785

```
784 Возвращает EndpointInfo
```

<a id="sym-855392"></a>

## UE::CaptureManager::FTakeUploadTask::Progressed

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/CaptureManagerUnrealEndpoint.cpp, строка 787 · function

```
FTakeUploadTask::FUploadProgressed & UE::CaptureManager::FTakeUploadTask::Progressed()
```

Границы Ctags · строки 787–790

```
789 Возвращает ProgressedDelegate
```

<a id="sym-855393"></a>

## UE::CaptureManager::FTakeUploadTask::Complete

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/CaptureManagerUnrealEndpoint.cpp, строка 792 · function

```
FTakeUploadTask::FUploadComplete & UE::CaptureManager::FTakeUploadTask::Complete()
```

Границы Ctags · строки 792–795

```
794 Возвращает CompleteDelegate
```

<a id="sym-855394"></a>

## UE::CaptureManager::FTakeUploadTask::FTakeUploadTask

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/CaptureManagerUnrealEndpoint.cpp, строка 797 · function

```
UE::CaptureManager::FTakeUploadTask::FTakeUploadTask(FGuid InTaskID,FGuid InCaptureSourceID,FString InCaptureSourceName,FString InDataDirectory,FTakeMetadata InTakeMetadata)
```

AST · строки 797–810

```
803 Инициализирует — : TaskID(MoveTemp(InTaskID)), CaptureSourceID(MoveTemp(InCaptureSourceID)), CaptureSourceName(MoveTemp(InCaptureSourceName)), DataDirectory(MoveTemp(InDataDirectory)), TakeMetadata(MoveTemp(InTakeMetadata))
809 Пустое тело функции.
```

<a id="sym-855395"></a>

## UE::CaptureManager::FTakeUploadTask::GetTaskID

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/CaptureManagerUnrealEndpoint.cpp, строка 812 · function

```
const FGuid & UE::CaptureManager::FTakeUploadTask::GetTaskID() const
```

Границы Ctags · строки 812–815

```
814 Возвращает TaskID
```

<a id="sym-855396"></a>

## UE::CaptureManager::FTakeUploadTask::GetCaptureSourceID

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/CaptureManagerUnrealEndpoint.cpp, строка 817 · function

```
const FGuid & UE::CaptureManager::FTakeUploadTask::GetCaptureSourceID() const
```

Границы Ctags · строки 817–820

```
819 Возвращает CaptureSourceID
```

<a id="sym-855397"></a>

## UE::CaptureManager::FTakeUploadTask::GetCaptureSourceName

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/CaptureManagerUnrealEndpoint.cpp, строка 822 · function

```
const FString & UE::CaptureManager::FTakeUploadTask::GetCaptureSourceName() const
```

Границы Ctags · строки 822–825

```
824 Возвращает CaptureSourceName
```

<a id="sym-855398"></a>

## UE::CaptureManager::FTakeUploadTask::GetDataDirectory

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/CaptureManagerUnrealEndpoint.cpp, строка 827 · function

```
const FString & UE::CaptureManager::FTakeUploadTask::GetDataDirectory() const
```

Границы Ctags · строки 827–830

```
829 Возвращает DataDirectory
```

<a id="sym-855399"></a>

## UE::CaptureManager::FTakeUploadTask::GetTakeMetadata

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/CaptureManagerUnrealEndpoint.cpp, строка 832 · function

```
const FTakeMetadata & UE::CaptureManager::FTakeUploadTask::GetTakeMetadata() const
```

Границы Ctags · строки 832–835

```
834 Возвращает TakeMetadata
```

<a id="sym-855400"></a>

## UE::CaptureManager::UnrealEndpointInfoToString

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/CaptureManagerUnrealEndpoint.cpp, строка 837 · function

```
FString UE::CaptureManager::UnrealEndpointInfoToString(const FUnrealEndpointInfo & InEndpointInfo)
```

AST · строки 837–846

```
839 Возвращает FString::Printf( TEXT("%s:%d (%s) - %s"), *InEndpointInfo.IPAddress, InEndpointInfo.ImportServicePort, *InEndpointInfo.HostName, *InEndpointInfo.EndpointID.ToString(EGuidFormats::DigitsWithHyphens) )
```

<a id="sym-855401"></a>

## DEFINE_LOG_CATEGORY

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/CaptureManagerUnrealEndpointLog.cpp, строка 5 · prototype

```
DEFINE_LOG_CATEGORY(LogCaptureManagerUnrealEndpoint)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-855402"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/CaptureManagerUnrealEndpointLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogCaptureManagerUnrealEndpoint,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-855403"></a>

## UE::CaptureManager::FUnrealEndpointManager::FImpl::FImpl

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/CaptureManagerUnrealEndpointManager.cpp, строка 15 · prototype

```
UE::CaptureManager::FUnrealEndpointManager::FImpl::FImpl()
```

[Разбор связанной реализации](symbols-0856.md#sym-855422)

<a id="sym-855404"></a>

## UE::CaptureManager::FUnrealEndpointManager::FImpl::~FImpl

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/CaptureManagerUnrealEndpointManager.cpp, строка 16 · prototype

```
UE::CaptureManager::FUnrealEndpointManager::FImpl::~FImpl()
```

[Разбор связанной реализации](symbols-0856.md#sym-855423)

<a id="sym-855405"></a>

## UE::CaptureManager::FUnrealEndpointManager::FImpl::Start

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/CaptureManagerUnrealEndpointManager.cpp, строка 18 · prototype

```
void UE::CaptureManager::FUnrealEndpointManager::FImpl::Start()
```

[Разбор связанной реализации](symbols-0856.md#sym-855424)

<a id="sym-855406"></a>

## UE::CaptureManager::FUnrealEndpointManager::FImpl::Stop

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/CaptureManagerUnrealEndpointManager.cpp, строка 19 · prototype

```
void UE::CaptureManager::FUnrealEndpointManager::FImpl::Stop()
```

[Разбор связанной реализации](symbols-0856.md#sym-855428)

<a id="sym-855407"></a>

## UE::CaptureManager::FUnrealEndpointManager::FImpl::WaitForEndpoint

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/CaptureManagerUnrealEndpointManager.cpp, строка 21 · prototype

```
TOptional<TWeakPtr<FUnrealEndpoint>> UE::CaptureManager::FUnrealEndpointManager::FImpl::WaitForEndpoint(TFunction<bool (const FUnrealEndpoint &)> InPredicate,int32 InTimeoutMS)
```

[Разбор связанной реализации](symbols-0856.md#sym-855429)

<a id="sym-855408"></a>

## UE::CaptureManager::FUnrealEndpointManager::FImpl::FindEndpointByPredicate

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/CaptureManagerUnrealEndpointManager.cpp, строка 22 · prototype

```
TOptional<TWeakPtr<FUnrealEndpoint>> UE::CaptureManager::FUnrealEndpointManager::FImpl::FindEndpointByPredicate(TFunction<bool (const FUnrealEndpoint &)> InPredicate)
```

[Разбор связанной реализации](symbols-0856.md#sym-855432)

<a id="sym-855409"></a>

## UE::CaptureManager::FUnrealEndpointManager::FImpl::GetEndpoints

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/CaptureManagerUnrealEndpointManager.cpp, строка 23 · prototype

```
TArray<TWeakPtr<FUnrealEndpoint>> UE::CaptureManager::FUnrealEndpointManager::FImpl::GetEndpoints()
```

[Разбор связанной реализации](symbols-0856.md#sym-855434)

<a id="sym-855410"></a>

## UE::CaptureManager::FUnrealEndpointManager::FImpl::FindEndpointsByPredicate

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/CaptureManagerUnrealEndpointManager.cpp, строка 24 · prototype

```
TArray<TWeakPtr<FUnrealEndpoint>> UE::CaptureManager::FUnrealEndpointManager::FImpl::FindEndpointsByPredicate(TFunction<bool (const FUnrealEndpoint &)> InPredicate)
```

[Разбор связанной реализации](symbols-0856.md#sym-855435)

<a id="sym-855411"></a>

## UE::CaptureManager::FUnrealEndpointManager::FImpl::GetNumEndpoints

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/CaptureManagerUnrealEndpointManager.cpp, строка 25 · prototype

```
int32 UE::CaptureManager::FUnrealEndpointManager::FImpl::GetNumEndpoints() const
```

[Разбор связанной реализации](symbols-0856.md#sym-855436)

<a id="sym-855412"></a>

## UE::CaptureManager::FUnrealEndpointManager::FUnrealEndpointManager

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/CaptureManagerUnrealEndpointManager.cpp, строка 40 · function

```
UE::CaptureManager::FUnrealEndpointManager::FUnrealEndpointManager()
```

AST · строки 40–43

```
40 Инициализирует — : Impl(MakePimpl<FImpl>())
42 Пустое тело функции.
```

<a id="sym-855413"></a>

## UE::CaptureManager::FUnrealEndpointManager::~FUnrealEndpointManager

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/CaptureManagerUnrealEndpointManager.cpp, строка 45 · prototype

```
UE::CaptureManager::FUnrealEndpointManager::~FUnrealEndpointManager()
```

Явное объявление · строки 45–45

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-855414"></a>

## UE::CaptureManager::FUnrealEndpointManager::Start

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/CaptureManagerUnrealEndpointManager.cpp, строка 47 · function

```
void UE::CaptureManager::FUnrealEndpointManager::Start()
```

Передаёт управление Impl->Start без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 47–50

```
49 Вызывает Impl->Start()
```

<a id="sym-855415"></a>

## UE::CaptureManager::FUnrealEndpointManager::Stop

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/CaptureManagerUnrealEndpointManager.cpp, строка 52 · function

```
void UE::CaptureManager::FUnrealEndpointManager::Stop()
```

Передаёт управление Impl->Stop без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 52–55

```
54 Вызывает Impl->Stop()
```

<a id="sym-855416"></a>

## UE::CaptureManager::FUnrealEndpointManager::WaitForEndpoint

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/CaptureManagerUnrealEndpointManager.cpp, строка 57 · function

```
TOptional<TWeakPtr<FUnrealEndpoint>> UE::CaptureManager::FUnrealEndpointManager::WaitForEndpoint(TFunction<bool (const FUnrealEndpoint &)> InPredicate,int32 InTimeoutMS)
```

AST · строки 57–60

```
59 Возвращает Impl->WaitForEndpoint(MoveTemp(InPredicate), InTimeoutMS)
```

<a id="sym-855417"></a>

## UE::CaptureManager::FUnrealEndpointManager::FindEndpointByPredicate

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/CaptureManagerUnrealEndpointManager.cpp, строка 62 · function

```
TOptional<TWeakPtr<FUnrealEndpoint>> UE::CaptureManager::FUnrealEndpointManager::FindEndpointByPredicate(TFunction<bool (const FUnrealEndpoint &)> InPredicate)
```

AST · строки 62–65

```
64 Возвращает Impl->FindEndpointByPredicate(MoveTemp(InPredicate))
```

<a id="sym-855418"></a>

## UE::CaptureManager::FUnrealEndpointManager::FindEndpointsByPredicate

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/CaptureManagerUnrealEndpointManager.cpp, строка 67 · function

```
TArray<TWeakPtr<FUnrealEndpoint>> UE::CaptureManager::FUnrealEndpointManager::FindEndpointsByPredicate(TFunction<bool (const FUnrealEndpoint &)> InPredicate)
```

AST · строки 67–70

```
69 Возвращает Impl->FindEndpointsByPredicate(MoveTemp(InPredicate))
```

<a id="sym-855419"></a>

## UE::CaptureManager::FUnrealEndpointManager::GetEndpoints

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/CaptureManagerUnrealEndpointManager.cpp, строка 72 · function

```
TArray<TWeakPtr<FUnrealEndpoint>> UE::CaptureManager::FUnrealEndpointManager::GetEndpoints()
```

Возвращает результат Impl->GetEndpoints без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–75

```
74 Возвращает Impl->GetEndpoints()
```

<a id="sym-855420"></a>

## UE::CaptureManager::FUnrealEndpointManager::GetNumEndpoints

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/CaptureManagerUnrealEndpointManager.cpp, строка 77 · function

```
int32 UE::CaptureManager::FUnrealEndpointManager::GetNumEndpoints() const
```

Возвращает результат Impl->GetNumEndpoints без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–80

```
79 Возвращает Impl->GetNumEndpoints()
```

<a id="sym-855421"></a>

## UE::CaptureManager::FUnrealEndpointManager::EndpointsChanged

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/CaptureManagerUnrealEndpointManager.cpp, строка 82 · function

```
FUnrealEndpointManager::FEndpointsChanged & UE::CaptureManager::FUnrealEndpointManager::EndpointsChanged()
```

Границы Ctags · строки 82–85

```
84 Возвращает Impl->EndpointsChangedDelegate
```

<a id="sym-855422"></a>

## UE::CaptureManager::FUnrealEndpointManager::FImpl::FImpl

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/CaptureManagerUnrealEndpointManager.cpp, строка 87 · function

```
UE::CaptureManager::FUnrealEndpointManager::FImpl::FImpl()
```

Границы Ctags · строки 87–90

```
89 Пустое тело функции.
```

<a id="sym-855423"></a>

## UE::CaptureManager::FUnrealEndpointManager::FImpl::~FImpl

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/CaptureManagerUnrealEndpointManager.cpp, строка 92 · function

```
UE::CaptureManager::FUnrealEndpointManager::FImpl::~FImpl()
```

Передаёт управление check с аргументами !bIsRunning. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 92–96

```
95 Вызывает check(!bIsRunning)
```

<a id="sym-855424"></a>

## UE::CaptureManager::FUnrealEndpointManager::FImpl::Start

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/CaptureManagerUnrealEndpointManager.cpp, строка 98 · function

```
void UE::CaptureManager::FUnrealEndpointManager::FImpl::Start()
```

Границы Ctags · строки 98–172

```
100 Если (bIsRunning)
102   Завершает вызов без значения
105 Объявляет — TUniquePtr<FDiscoveryRequester> NewRequester = FDiscoveryRequester::Create();
107 Объявляет — std::lock_guard<std::mutex> LockGuard(Mutex);
109 Записывает в DiscoveryRequester значение MoveTemp(NewRequester)
111 Если (!DiscoveryRequester)
113   Вызывает UE_LOGF(LogCaptureManagerUnrealEndpoint, Warning, "Endpoint manager failed to start (Discovery is disabled)")
114   Завершает вызов без значения
117 Записывает в bIsRunning значение true
119 Записывает в EndpointFoundDelegateHandle значение DiscoveryRequester->ClientFound().AddLambda( [this](const FDiscoveredClient& InDiscoveredClient) { FUnrealEndpointInfo EndpointInfo = { .EndpointID = InDiscoveredClient.GetClientID(), .MessageAddress = InDiscoveredClient.GetMessageAddress(), .IPAddress = InDiscoveredClient.GetIPAddress(), .HostName = InDiscoveredClient.GetHostName(), .ImportServicePort = InDiscoveredClient.GetExportPort() }; TSharedRef<FUnrealEndpoint> Endpoint = MakeShared<FUnrealEndpoint>(EndpointInfo); { std::lock_guard<std::mutex> LockGuard(Mutex); Endpoints.Emplace(MoveTemp(Endpoint)); } CondVar.notify_one(); EndpointsChangedDelegate.Broadcast(); } )
143 Записывает в EndpointLostDelegateHandle значение DiscoveryRequester->ClientLost().AddLambda( [this](const FGuid& InEndpointId) { std::unique_lock<std::mutex> LockGuard(Mutex); const TSharedRef<FUnrealEndpoint>* FoundEndpoint = Endpoints.FindByPredicate( [&InEndpointId](const TSharedRef<FUnrealEndpoint>& InEndpoint) { return InEndpoint->GetInfo().EndpointID == InEndpointId; } ); if (FoundEndpoint) { const int32 IndexToRemove = static_cast<int32>(FoundEndpoint - Endpoints.GetData()); // Retire the endpoint and prevent others from using/restarting it. The manager is no longer tracking // this endpoint so we don't want the user to hold onto it or to start it back up. (*FoundEndpoint)->Retire(); Endpoints.RemoveAt(IndexToRemove); } LockGuard.unlock(); EndpointsChangedDelegate.Broadcast(); } )
171 Вызывает DiscoveryRequester->Start()
```

<a id="sym-855425"></a>

## UE::CaptureManager::FUnrealEndpointManager::FImpl::Start::__anoncd0d1bc30102

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/CaptureManagerUnrealEndpointManager.cpp, строка 121 · function

```
UE::CaptureManager::FUnrealEndpointManager::FImpl::Start::__anoncd0d1bc30102(const FDiscoveredClient& InDiscoveredClient)
```

Лямбда AST · строки 121–140

```
120 Захват лямбды — [this]
122 Объявляет — FUnrealEndpointInfo EndpointInfo = { .EndpointID = InDiscoveredClient.GetClientID(), .MessageAddress = InDiscoveredClient.GetMessageAddress(), .IPAddress = InDiscoveredClient.GetIPAddress(), .HostName = InDiscoveredClient.GetHostName(), .ImportServicePort = InDiscoveredClient.GetExportPort() };
131 Объявляет — TSharedRef<FUnrealEndpoint> Endpoint = MakeShared<FUnrealEndpoint>(EndpointInfo);
134 Объявляет — std::lock_guard<std::mutex> LockGuard(Mutex);
135 Вызывает Endpoints.Emplace(MoveTemp(Endpoint))
137 Вызывает CondVar.notify_one()
139 Вызывает EndpointsChangedDelegate.Broadcast()
```

<a id="sym-855426"></a>

## UE::CaptureManager::FUnrealEndpointManager::FImpl::Start::__anoncd0d1bc30202

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/CaptureManagerUnrealEndpointManager.cpp, строка 145 · function

```
UE::CaptureManager::FUnrealEndpointManager::FImpl::Start::__anoncd0d1bc30202(const FGuid& InEndpointId)
```

Лямбда AST · строки 145–168

```
144 Захват лямбды — [this]
146 Объявляет — std::unique_lock<std::mutex> LockGuard(Mutex);
148 Объявляет — const TSharedRef<FUnrealEndpoint>* FoundEndpoint = Endpoints.FindByPredicate( [&InEndpointId](const TSharedRef<FUnrealEndpoint>& InEndpoint) { return InEndpoint->GetInfo().EndpointID == InEndpointId; } );
155 Если (FoundEndpoint)
157   Объявляет — const int32 IndexToRemove = static_cast<int32>(FoundEndpoint - Endpoints.GetData());
161   Вызывает (*FoundEndpoint)->Retire()
162   Вызывает Endpoints.RemoveAt(IndexToRemove)
165 Вызывает LockGuard.unlock()
166 Вызывает EndpointsChangedDelegate.Broadcast()
```

<a id="sym-855427"></a>

## UE::CaptureManager::FUnrealEndpointManager::FImpl::Start::__anoncd0d1bc30202::__anoncd0d1bc30302

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/CaptureManagerUnrealEndpointManager.cpp, строка 150 · function

```
UE::CaptureManager::FUnrealEndpointManager::FImpl::Start::__anoncd0d1bc30202::__anoncd0d1bc30302(const TSharedRef<FUnrealEndpoint>& InEndpoint)
```

Лямбда AST · строки 150–152

```
149 Захват лямбды — [&InEndpointId]
151 Возвращает InEndpoint->GetInfo().EndpointID == InEndpointId
```

<a id="sym-855428"></a>

## UE::CaptureManager::FUnrealEndpointManager::FImpl::Stop

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/CaptureManagerUnrealEndpointManager.cpp, строка 174 · function

```
void UE::CaptureManager::FUnrealEndpointManager::FImpl::Stop()
```

Границы Ctags · строки 174–192

```
176 Объявляет — std::lock_guard<std::mutex> LockGuard(Mutex);
178 Если (DiscoveryRequester)
180   Вызывает DiscoveryRequester->ClientFound().Remove(EndpointFoundDelegateHandle)
181   Вызывает DiscoveryRequester->ClientLost().Remove(EndpointLostDelegateHandle)
182   Вызывает DiscoveryRequester.Reset()
185 Перебор — for (const TSharedRef<FUnrealEndpoint>& Endpoint : Endpoints)
187   Вызывает Endpoint->StopConnection()
190 Вызывает Endpoints.Empty()
191 Записывает в bIsRunning значение false
```

<a id="sym-855429"></a>

## UE::CaptureManager::FUnrealEndpointManager::FImpl::WaitForEndpoint

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/CaptureManagerUnrealEndpointManager.cpp, строка 194 · function

```
TOptional<TWeakPtr<FUnrealEndpoint>> UE::CaptureManager::FUnrealEndpointManager::FImpl::WaitForEndpoint(TFunction<bool (const FUnrealEndpoint &)> InPredicate,const int32 InTimeoutMS)
```

Границы Ctags · строки 194–223

```
196 Объявляет — TOptional<TWeakPtr<FUnrealEndpoint>> Endpoint;
198 Объявляет — std::unique_lock<std::mutex> Lock(Mutex);
200 Объявляет — [[maybe_unused]] bool bWaitSuccess = CondVar.wait_for( Lock, std::chrono::milliseconds(InTimeoutMS), [this, &InPredicate, &Endpoint]() -> bool { TSharedRef<FUnrealEndpoint>* FoundEndpoint = Endpoints.FindByPredicate( [&InPredicate](const TSharedRef<FUnrealEndpoint>& InEndpoint) { // We convert the internal shared ref into a simple reference, just to make the caller's life a bit easier return InPredicate(*InEndpoint); } ); if (FoundEndpoint) { Endpoint = FoundEndpoint->ToWeakPtr(); } return Endpoint.IsSet(); } );
222 Возвращает Endpoint
```

<a id="sym-855430"></a>

## UE::CaptureManager::FUnrealEndpointManager::FImpl::WaitForEndpoint::__anoncd0d1bc30402

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/CaptureManagerUnrealEndpointManager.cpp, строка 204 · function

```
bool UE::CaptureManager::FUnrealEndpointManager::FImpl::WaitForEndpoint::__anoncd0d1bc30402()
```

Лямбда AST · строки 204–219

```
203 Захват лямбды — [this, &InPredicate, &Endpoint]
205 Объявляет — TSharedRef<FUnrealEndpoint>* FoundEndpoint = Endpoints.FindByPredicate( [&InPredicate](const TSharedRef<FUnrealEndpoint>& InEndpoint) { // We convert the internal shared ref into a simple reference, just to make the caller's life a bit easier return InPredicate(*InEndpoint); } );
213 Если (FoundEndpoint)
215   Записывает в Endpoint значение FoundEndpoint->ToWeakPtr()
218 Возвращает Endpoint.IsSet()
```

<a id="sym-855431"></a>

## UE::CaptureManager::FUnrealEndpointManager::FImpl::WaitForEndpoint::__anoncd0d1bc30402::__anoncd0d1bc30502

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/CaptureManagerUnrealEndpointManager.cpp, строка 207 · function

```
UE::CaptureManager::FUnrealEndpointManager::FImpl::WaitForEndpoint::__anoncd0d1bc30402::__anoncd0d1bc30502(const TSharedRef<FUnrealEndpoint>& InEndpoint)
```

Лямбда AST · строки 207–210

```
206 Захват лямбды — [&InPredicate]
209 Возвращает InPredicate(*InEndpoint)
```

<a id="sym-855432"></a>

## UE::CaptureManager::FUnrealEndpointManager::FImpl::FindEndpointByPredicate

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/CaptureManagerUnrealEndpointManager.cpp, строка 225 · function

```
TOptional<TWeakPtr<FUnrealEndpoint>> UE::CaptureManager::FUnrealEndpointManager::FImpl::FindEndpointByPredicate(TFunction<bool (const FUnrealEndpoint &)> InPredicate)
```

Границы Ctags · строки 225–244

```
227 Объявляет — TOptional<TWeakPtr<FUnrealEndpoint>> Endpoint;
229 Объявляет — std::lock_guard<std::mutex> LockGuard(Mutex);
231 Объявляет — TSharedRef<FUnrealEndpoint>* FoundEndpoint = Endpoints.FindByPredicate( [&InPredicate](const TSharedRef<FUnrealEndpoint>& InEndpoint) { return InPredicate(*InEndpoint); } );
238 Если (FoundEndpoint)
240   Записывает в Endpoint значение FoundEndpoint->ToWeakPtr()
243 Возвращает Endpoint
```

<a id="sym-855433"></a>

## UE::CaptureManager::FUnrealEndpointManager::FImpl::FindEndpointByPredicate::__anoncd0d1bc30602

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/CaptureManagerUnrealEndpointManager.cpp, строка 233 · function

```
UE::CaptureManager::FUnrealEndpointManager::FImpl::FindEndpointByPredicate::__anoncd0d1bc30602(const TSharedRef<FUnrealEndpoint>& InEndpoint)
```

Лямбда AST · строки 233–235

```
232 Захват лямбды — [&InPredicate]
234 Возвращает InPredicate(*InEndpoint)
```

<a id="sym-855434"></a>

## UE::CaptureManager::FUnrealEndpointManager::FImpl::GetEndpoints

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/CaptureManagerUnrealEndpointManager.cpp, строка 246 · function

```
TArray<TWeakPtr<FUnrealEndpoint>> UE::CaptureManager::FUnrealEndpointManager::FImpl::GetEndpoints()
```

Границы Ctags · строки 246–259

```
248 Объявляет — TArray<TWeakPtr<FUnrealEndpoint>> WeakEndpoints;
250 Объявляет — std::lock_guard<std::mutex> LockGuard(Mutex);
251 Вызывает WeakEndpoints.Reserve(Endpoints.Num())
253 Перебор — for (const TSharedRef<FUnrealEndpoint>& Endpoint : Endpoints)
255   Вызывает WeakEndpoints.Emplace(Endpoint.ToWeakPtr())
258 Возвращает WeakEndpoints
```

<a id="sym-855435"></a>

## UE::CaptureManager::FUnrealEndpointManager::FImpl::FindEndpointsByPredicate

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/CaptureManagerUnrealEndpointManager.cpp, строка 261 · function

```
TArray<TWeakPtr<FUnrealEndpoint>> UE::CaptureManager::FUnrealEndpointManager::FImpl::FindEndpointsByPredicate(TFunction<bool (const FUnrealEndpoint &)> InPredicate)
```

Границы Ctags · строки 261–276

```
263 Объявляет — TArray<TWeakPtr<FUnrealEndpoint>> FilteredEndpoints;
265 Объявляет — std::lock_guard<std::mutex> LockGuard(Mutex);
267 Перебор — for (const TSharedRef<FUnrealEndpoint>& Endpoint : Endpoints)
269   Если (InPredicate(*Endpoint))
271     Вызывает FilteredEndpoints.Emplace(Endpoint.ToWeakPtr())
275 Возвращает FilteredEndpoints
```

<a id="sym-855436"></a>

## UE::CaptureManager::FUnrealEndpointManager::FImpl::GetNumEndpoints

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/CaptureManagerUnrealEndpointManager.cpp, строка 278 · function

```
int32 UE::CaptureManager::FUnrealEndpointManager::FImpl::GetNumEndpoints() const
```

Границы Ctags · строки 278–282

```
280 Объявляет — std::lock_guard<std::mutex> LockGuard(Mutex);
281 Возвращает Endpoints.Num()
```

<a id="sym-855437"></a>

## FCaptureManagerUnrealEndpointModule::StartupModule

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/CaptureManagerUnrealEndpointModule.cpp, строка 5 · function

```
void FCaptureManagerUnrealEndpointModule::StartupModule()
```

AST · строки 5–8

```
7 Записывает в EndpointManager значение MakeShared<UE::CaptureManager::FUnrealEndpointManager>()
```

<a id="sym-855438"></a>

## FCaptureManagerUnrealEndpointModule::ShutdownModule

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/CaptureManagerUnrealEndpointModule.cpp, строка 10 · function

```
void FCaptureManagerUnrealEndpointModule::ShutdownModule()
```

Передаёт управление EndpointManager.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 10–13

```
12 Вызывает EndpointManager.Reset()
```

<a id="sym-855439"></a>

## FCaptureManagerUnrealEndpointModule::GetEndpointManager

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/CaptureManagerUnrealEndpointModule.cpp, строка 15 · function

```
TSharedRef<UE::CaptureManager::FUnrealEndpointManager> FCaptureManagerUnrealEndpointModule::GetEndpointManager() const
```

Возвращает результат EndpointManager.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–18

```
17 Возвращает EndpointManager.ToSharedRef()
```

<a id="sym-855440"></a>

## FCaptureManagerUnrealEndpointModule::GetEndpointManagerIfValid

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/CaptureManagerUnrealEndpointModule.cpp, строка 20 · function

```
TOptional<TSharedRef<UE::CaptureManager::FUnrealEndpointManager>> FCaptureManagerUnrealEndpointModule::GetEndpointManagerIfValid() const
```

AST · строки 20–28

```
22 Если (EndpointManager.IsValid())
24   Возвращает EndpointManager.ToSharedRef()
27 Возвращает {}
```

<a id="sym-855441"></a>

## IMPLEMENT_MODULE

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/CaptureManagerUnrealEndpointModule.cpp, строка 30 · prototype

```
IMPLEMENT_MODULE(FCaptureManagerUnrealEndpointModule,CaptureManagerUnrealEndpoint)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-855442"></a>

## DEFINE_LOG_CATEGORY

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/DiscoveryRequester.cpp, строка 15 · prototype

```
DEFINE_LOG_CATEGORY(LogLiveLinkHubDiscovery)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-855443"></a>

## UE::CaptureManager::FDiscoveredClient::FDiscoveredClient

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/DiscoveryRequester.cpp, строка 20 · function

```
UE::CaptureManager::FDiscoveredClient::FDiscoveredClient(FGuid InClientID,FString InHostName,FString InIPAddress,uint16 InExportPort,FMessageAddress InMessageAddress)
```

AST · строки 20–31

```
25 Инициализирует — : ClientID(MoveTemp(InClientID)) , HostName(MoveTemp(InHostName)) , IPAddress(MoveTemp(InIPAddress)) , ExportPort(InExportPort) , MessageAddress(MoveTemp(InMessageAddress))
30 Пустое тело функции.
```

<a id="sym-855444"></a>

## UE::CaptureManager::FDiscoveredClient::FDiscoveredClient

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/DiscoveryRequester.cpp, строка 33 · function

```
UE::CaptureManager::FDiscoveredClient::FDiscoveredClient(const FDiscoveredClient & InOther)
```

AST · строки 33–41

```
34 Инициализирует — : ClientID(InOther.ClientID) , HostName(InOther.HostName) , IPAddress(InOther.IPAddress) , ExportPort(InOther.ExportPort) , MessageAddress(InOther.MessageAddress) , LastDiscoveryResponse(InOther.LastDiscoveryResponse.load())
40 Пустое тело функции.
```

<a id="sym-855445"></a>

## UE::CaptureManager::FDiscoveredClient::FDiscoveredClient

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/DiscoveryRequester.cpp, строка 43 · function

```
UE::CaptureManager::FDiscoveredClient::FDiscoveredClient(FDiscoveredClient && InOther)
```

AST · строки 43–51

```
44 Инициализирует — : ClientID(MoveTemp(InOther.ClientID)) , HostName(MoveTemp(InOther.HostName)) , IPAddress(MoveTemp(InOther.IPAddress)) , ExportPort(InOther.ExportPort) , MessageAddress(MoveTemp(InOther.MessageAddress)) , LastDiscoveryResponse(InOther.LastDiscoveryResponse.load())
50 Пустое тело функции.
```

<a id="sym-855446"></a>

## UE::CaptureManager::FDiscoveredClient::IsActive

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/DiscoveryRequester.cpp, строка 53 · function

```
bool UE::CaptureManager::FDiscoveredClient::IsActive() const
```

AST · строки 53–59

```
55 Объявляет — const double CurrentLastDiscoveryResponse = LastDiscoveryResponse.load();
56 Объявляет — const double CurrentTime = FPlatformTime::Seconds();
58 Возвращает CurrentTime - CurrentLastDiscoveryResponse < InactiveTimeout
```

<a id="sym-855447"></a>

## UE::CaptureManager::FDiscoveredClient::GetClientID

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/DiscoveryRequester.cpp, строка 61 · function

```
FGuid UE::CaptureManager::FDiscoveredClient::GetClientID() const
```

AST · строки 61–64

```
63 Возвращает ClientID
```

<a id="sym-855448"></a>

## UE::CaptureManager::FDiscoveredClient::GetHostName

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/DiscoveryRequester.cpp, строка 66 · function

```
FString UE::CaptureManager::FDiscoveredClient::GetHostName() const
```

AST · строки 66–69

```
68 Возвращает HostName
```

<a id="sym-855449"></a>

## UE::CaptureManager::FDiscoveredClient::GetIPAddress

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/DiscoveryRequester.cpp, строка 71 · function

```
FString UE::CaptureManager::FDiscoveredClient::GetIPAddress() const
```

AST · строки 71–74

```
73 Возвращает IPAddress
```

<a id="sym-855450"></a>

## UE::CaptureManager::FDiscoveredClient::GetExportPort

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/DiscoveryRequester.cpp, строка 76 · function

```
uint16 UE::CaptureManager::FDiscoveredClient::GetExportPort() const
```

AST · строки 76–79

```
78 Возвращает ExportPort
```

<a id="sym-855451"></a>

## UE::CaptureManager::FDiscoveredClient::GetMessageAddress

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/DiscoveryRequester.cpp, строка 81 · function

```
FMessageAddress UE::CaptureManager::FDiscoveredClient::GetMessageAddress() const
```

AST · строки 81–84

```
83 Возвращает MessageAddress
```

<a id="sym-855452"></a>

## UE::CaptureManager::FDiscoveredClient::SetLastDiscoveryResponse

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/DiscoveryRequester.cpp, строка 86 · function

```
void UE::CaptureManager::FDiscoveredClient::SetLastDiscoveryResponse(double InLastDiscoveryResponse)
```

Передаёт управление LastDiscoveryResponse.store с аргументами InLastDiscoveryResponse. Сам вызов записан как отдельная инструкция.

AST · строки 86–89

```
88 Вызывает LastDiscoveryResponse.store(InLastDiscoveryResponse)
```

<a id="sym-855453"></a>

## UE::CaptureManager::operator ==

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/DiscoveryRequester.cpp, строка 91 · function

```
bool UE::CaptureManager::operator ==(const FDiscoveredClient & InLeft,const FDiscoveredClient & InRight)
```

Результат определяет оператор == для левого операнда InLeft.MessageAddress и правого операнда InRight.MessageAddress.

AST · строки 91–94

```
93 Возвращает InLeft.MessageAddress == InRight.MessageAddress
```

<a id="sym-855454"></a>

## UE::CaptureManager::FDiscoveryRequester::FImpl::GetTimerManager

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/DiscoveryRequester.cpp, строка 98 · prototype

```
TSharedRef<FCaptureTimerManager> UE::CaptureManager::FDiscoveryRequester::FImpl::GetTimerManager()
```

[Разбор связанной реализации](symbols-0856.md#sym-855463)

<a id="sym-855455"></a>

## UE::CaptureManager::FDiscoveryRequester::FImpl::Create

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/DiscoveryRequester.cpp, строка 100 · prototype

```
TUniquePtr<FImpl> UE::CaptureManager::FDiscoveryRequester::FImpl::Create(FString InLocalHostName)
```

Реализация для этой записи пока не установлена.

<a id="sym-855456"></a>

## UE::CaptureManager::FDiscoveryRequester::FImpl::~FImpl

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/DiscoveryRequester.cpp, строка 101 · prototype

```
UE::CaptureManager::FDiscoveryRequester::FImpl::~FImpl()
```

[Разбор связанной реализации](symbols-0856.md#sym-855466)

<a id="sym-855457"></a>

## UE::CaptureManager::FDiscoveryRequester::FImpl::OnTick

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/DiscoveryRequester.cpp, строка 103 · prototype

```
void UE::CaptureManager::FDiscoveryRequester::FImpl::OnTick()
```

[Разбор связанной реализации](symbols-0856.md#sym-855472)

<a id="sym-855458"></a>

## UE::CaptureManager::FDiscoveryRequester::FImpl::HandleDiscoveryResponse

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/DiscoveryRequester.cpp, строка 104 · prototype

```
void UE::CaptureManager::FDiscoveryRequester::FImpl::HandleDiscoveryResponse(const FDiscoveryResponse & InResponse,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

[Разбор связанной реализации](symbols-0856.md#sym-855473)

<a id="sym-855459"></a>

## UE::CaptureManager::FDiscoveryRequester::FImpl::StartDiscoveryRequester

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/DiscoveryRequester.cpp, строка 109 · prototype

```
void UE::CaptureManager::FDiscoveryRequester::FImpl::StartDiscoveryRequester()
```

[Разбор связанной реализации](symbols-0856.md#sym-855475)

<a id="sym-855460"></a>

## UE::CaptureManager::FDiscoveryRequester::FImpl::GetDiscoveredClients

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/DiscoveryRequester.cpp, строка 110 · prototype

```
TArray<FDiscoveredClient> UE::CaptureManager::FDiscoveryRequester::FImpl::GetDiscoveredClients() const
```

[Разбор связанной реализации](symbols-0856.md#sym-855467)

<a id="sym-855461"></a>

## UE::CaptureManager::FDiscoveryRequester::FImpl::FImpl

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/DiscoveryRequester.cpp, строка 123 · prototype

```
UE::CaptureManager::FDiscoveryRequester::FImpl::FImpl(FString InLocalHostName)
```

[Разбор связанной реализации](symbols-0856.md#sym-855465)

<a id="sym-855462"></a>

## UE::CaptureManager::FDiscoveryRequester::FImpl::RemoveStaleClients

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/DiscoveryRequester.cpp, строка 125 · prototype

```
void UE::CaptureManager::FDiscoveryRequester::FImpl::RemoveStaleClients()
```

[Разбор связанной реализации](symbols-0856.md#sym-855468)

<a id="sym-855463"></a>

## UE::CaptureManager::FDiscoveryRequester::FImpl::GetTimerManager

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/DiscoveryRequester.cpp, строка 132 · function

```
TSharedRef<FCaptureTimerManager> UE::CaptureManager::FDiscoveryRequester::FImpl::GetTimerManager()
```

Границы Ctags · строки 132–137

```
134 Объявляет — FCaptureUtilsModule& CaptureUtils = FModuleManager::LoadModuleChecked<FCaptureUtilsModule>("CaptureUtils");
136 Возвращает CaptureUtils.GetTimerManager()
```

<a id="sym-855464"></a>

## UE::CaptureManager::FDiscoveryRequester::FImpl::Create

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/DiscoveryRequester.cpp, строка 139 · function

```
TUniquePtr<FDiscoveryRequester::FImpl> UE::CaptureManager::FDiscoveryRequester::FImpl::Create(FString InLocalHostName)
```

Границы Ctags · строки 139–164

```
141 Объявляет — TUniquePtr<FImpl> Impl = TUniquePtr<FImpl>(new FImpl(MoveTemp(InLocalHostName)));
144 Вызывает check(IsInGameThread())
146 Объявляет — TSharedPtr<FMessageEndpoint> MessageEndpoint = FMessageEndpoint::Builder("DiscoveryRequester") .Handling<FDiscoveryResponse>(Impl.Get(), &FImpl::HandleDiscoveryResponse) .ReceivingOnAnyThread() ;
151 Если (!MessageEndpoint)
153   Вызывает UE_LOGF( LogLiveLinkHubDiscovery, Warning, "Failed to create message endpoint, discovery will be disabled" )
159   Возвращает nullptr
162 Записывает в Impl->MessageEndpoint значение MoveTemp(MessageEndpoint)
163 Возвращает Impl
```

<a id="sym-855465"></a>

## UE::CaptureManager::FDiscoveryRequester::FImpl::FImpl

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/DiscoveryRequester.cpp, строка 166 · function

```
UE::CaptureManager::FDiscoveryRequester::FImpl::FImpl(FString InLocalHostName)
```

Границы Ctags · строки 166–170

```
169 Пустое тело функции.
```

<a id="sym-855466"></a>

## UE::CaptureManager::FDiscoveryRequester::FImpl::~FImpl

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/DiscoveryRequester.cpp, строка 172 · function

```
UE::CaptureManager::FDiscoveryRequester::FImpl::~FImpl()
```

Границы Ctags · строки 172–177

```
174 Вызывает FMessageEndpoint::SafeRelease(MessageEndpoint)
176 Вызывает TimerManager->RemoveTimer(TickerHandle)
```

<a id="sym-855467"></a>

## UE::CaptureManager::FDiscoveryRequester::FImpl::GetDiscoveredClients

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/DiscoveryRequester.cpp, строка 179 · function

```
TArray<FDiscoveredClient> UE::CaptureManager::FDiscoveryRequester::FImpl::GetDiscoveredClients() const
```

Границы Ctags · строки 179–183

```
181 Объявляет — FScopeLock Lock(&Mutex);
182 Возвращает KnownClients
```

<a id="sym-855468"></a>

## UE::CaptureManager::FDiscoveryRequester::FImpl::RemoveStaleClients

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/DiscoveryRequester.cpp, строка 185 · function

```
void UE::CaptureManager::FDiscoveryRequester::FImpl::RemoveStaleClients()
```

Границы Ctags · строки 185–217

```
188 Объявляет — TArray<FDiscoveredClient> InactiveClients;
191 Объявляет — TArray<FGuid> LostClientIDs;
193 Объявляет — FScopeLock Lock(&Mutex);
195 Перебор — for (const FDiscoveredClient& KnownClient : KnownClients)
197   Если (!KnownClient.IsActive())
199     Вызывает InactiveClients.Emplace(KnownClient)
203 Перебор — for (const FDiscoveredClient& InActiveClient : InactiveClients)
205   Объявляет — FGuid ClientID = InActiveClient.GetClientID();
206   Вызывает LostClientIDs.Emplace(MoveTemp(ClientID))
207   Вызывает KnownClients.Remove(InActiveClient)
210 Вызывает Lock.Unlock()
213 Перебор — for (const FGuid& LostClientId : LostClientIDs)
215   Вызывает ClientLostDelegate.Broadcast(LostClientId)
```

<a id="sym-855469"></a>

## UE::CaptureManager::FDiscoveryRequester::GetDiscoveredClients

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/DiscoveryRequester.cpp, строка 219 · function

```
TArray<FDiscoveredClient> UE::CaptureManager::FDiscoveryRequester::GetDiscoveredClients() const
```

Возвращает результат Impl->GetDiscoveredClients без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 219–222

```
221 Возвращает Impl->GetDiscoveredClients()
```

<a id="sym-855470"></a>

## UE::CaptureManager::FDiscoveryRequester::ClientFound

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/DiscoveryRequester.cpp, строка 224 · function

```
FDiscoveryRequester::FClientFound & UE::CaptureManager::FDiscoveryRequester::ClientFound()
```

Границы Ctags · строки 224–227

```
226 Возвращает Impl->ClientFoundDelegate
```

<a id="sym-855471"></a>

## UE::CaptureManager::FDiscoveryRequester::ClientLost

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/DiscoveryRequester.cpp, строка 229 · function

```
FDiscoveryRequester::FClientLost & UE::CaptureManager::FDiscoveryRequester::ClientLost()
```

Границы Ctags · строки 229–232

```
231 Возвращает Impl->ClientLostDelegate
```

<a id="sym-855472"></a>

## UE::CaptureManager::FDiscoveryRequester::FImpl::OnTick

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/DiscoveryRequester.cpp, строка 234 · function

```
void UE::CaptureManager::FDiscoveryRequester::FImpl::OnTick()
```

Границы Ctags · строки 234–245

```
236 Вызывает check(!IsInGameThread())
238 Объявляет — FDiscoveryRequest* Message = FMessageEndpoint::MakeMessage<FDiscoveryRequest>();
239 Записывает в Message->HostName значение HostName
241 Вызывает check(MessageEndpoint)
242 Вызывает MessageEndpoint->Publish(Message)
244 Вызывает RemoveStaleClients()
```

<a id="sym-855473"></a>

## UE::CaptureManager::FDiscoveryRequester::FImpl::HandleDiscoveryResponse

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/DiscoveryRequester.cpp, строка 247 · function

```
void UE::CaptureManager::FDiscoveryRequester::FImpl::HandleDiscoveryResponse(const FDiscoveryResponse & InResponse,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

Границы Ctags · строки 247–287

```
252 Вызывает check(!IsInGameThread())
254 Вызывает UE_LOGF(LogLiveLinkHubDiscovery, Verbose, "Getting discovery response from client: %ls, (%ls)", *InContext->GetSender().ToString(), *InResponse.HostName)
256 Объявляет — FScopeLock Lock(&Mutex);
258 Объявляет — FDiscoveredClient* KnownClient = KnownClients.FindByPredicate([MessageAddress = InContext->GetSender()](const FDiscoveredClient& InDiscoveredClient) { return InDiscoveredClient.GetMessageAddress() == MessageAddress; });
264 Если (KnownClient)
266   Вызывает KnownClient->SetLastDiscoveryResponse(FPlatformTime::Seconds())
267   Завершает вызов без значения
271 Объявляет — FGuid ClientID;
272 Объявляет — bool bParseOK = FGuid::Parse(InContext->GetSender().ToString(), ClientID);
274 Вызывает check(bParseOK)
276 Если (bParseOK)
278   Объявляет — FDiscoveredClient Client(MoveTemp(ClientID), InResponse.HostName, InResponse.IPAddress, InResponse.ExportPort, InContext->GetSender());
279   Вызывает Client.SetLastDiscoveryResponse(FPlatformTime::Seconds())
281   Вызывает KnownClients.Emplace(Client)
282   Вызывает Lock.Unlock()
284   Вызывает UE_LOGF(LogLiveLinkHubDiscovery, Display, "New client discovered %ls with IP address %ls and endpoint ID: %ls", *Client.GetHostName(), *Client.GetIPAddress(), *Client.GetClientID().ToString())
285   Вызывает ClientFoundDelegate.Broadcast(Client)
```

<a id="sym-855474"></a>

## UE::CaptureManager::FDiscoveryRequester::FImpl::HandleDiscoveryResponse::__anon9331b1c90102

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/DiscoveryRequester.cpp, строка 260 · function

```
UE::CaptureManager::FDiscoveryRequester::FImpl::HandleDiscoveryResponse::__anon9331b1c90102(const FDiscoveredClient& InDiscoveredClient)
```

Лямбда AST · строки 260–262

```
259 Захват лямбды — [MessageAddress = InContext->GetSender()]
261 Возвращает InDiscoveredClient.GetMessageAddress() == MessageAddress
```

<a id="sym-855475"></a>

## UE::CaptureManager::FDiscoveryRequester::FImpl::StartDiscoveryRequester

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/DiscoveryRequester.cpp, строка 289 · function

```
void UE::CaptureManager::FDiscoveryRequester::FImpl::StartDiscoveryRequester()
```

Границы Ctags · строки 289–292

```
291 Записывает в TickerHandle значение TimerManager->AddTimer(FTimerDelegate::CreateRaw(this, &FImpl::OnTick), DiscoveryRequestPeriod, true)
```

<a id="sym-855476"></a>

## UE::CaptureManager::FDiscoveryRequester::Create

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/DiscoveryRequester.cpp, строка 294 · function

```
TUniquePtr<FDiscoveryRequester> UE::CaptureManager::FDiscoveryRequester::Create()
```

AST · строки 294–327

```
296 Объявляет — TOptional<FString> LocalHostName = GetLocalHostName();
298 Если (!LocalHostName.IsSet())
300   Вызывает UE_LOGF( LogLiveLinkHubDiscovery, Warning, "Failed to determine local host name, discovery will be disabled" )
305   Возвращает nullptr
308 Если (LocalHostName.GetValue().IsEmpty())
310   Вызывает UE_LOGF( LogLiveLinkHubDiscovery, Warning, "The local host name was invalid (empty), discovery will be disabled" )
315   Возвращает nullptr
319 Объявляет — TUniquePtr<FImpl> Impl = FImpl::Create(MoveTemp(*LocalHostName));
321 Если (!Impl)
323   Возвращает nullptr
326 Возвращает TUniquePtr<FDiscoveryRequester>(new FDiscoveryRequester(MoveTemp(Impl)))
```

<a id="sym-855477"></a>

## UE::CaptureManager::FDiscoveryRequester::FDiscoveryRequester

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/DiscoveryRequester.cpp, строка 329 · function

```
UE::CaptureManager::FDiscoveryRequester::FDiscoveryRequester(TUniquePtr<FImpl> InImpl)
```

AST · строки 329–332

```
330 Инициализирует — : Impl(MoveTemp(InImpl))
331 Пустое тело функции.
```

<a id="sym-855478"></a>

## UE::CaptureManager::FDiscoveryRequester::~FDiscoveryRequester

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/DiscoveryRequester.cpp, строка 334 · prototype

```
UE::CaptureManager::FDiscoveryRequester::~FDiscoveryRequester()
```

Явное объявление · строки 334–334

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-855479"></a>

## UE::CaptureManager::FDiscoveryRequester::Start

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/DiscoveryRequester.cpp, строка 336 · function

```
void UE::CaptureManager::FDiscoveryRequester::Start()
```

Передаёт управление Impl->StartDiscoveryRequester без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 336–339

```
338 Вызывает Impl->StartDiscoveryRequester()
```

<a id="sym-855480"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/DiscoveryRequester.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogLiveLinkHubDiscovery,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-855481"></a>

## UE::CaptureManager::FDiscoveredClient::FDiscoveredClient

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/DiscoveryRequester.h, строка 16 · prototype

```
UE::CaptureManager::FDiscoveredClient::FDiscoveredClient(FGuid InClientID,FString InHostName,FString InIPAddress,uint16 InPort,FMessageAddress InMessageAddress)
```

[Разбор связанной реализации](symbols-0856.md#sym-855443)

<a id="sym-855482"></a>

## UE::CaptureManager::FDiscoveredClient::FDiscoveredClient

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/DiscoveryRequester.h, строка 22 · prototype

```
UE::CaptureManager::FDiscoveredClient::FDiscoveredClient(const FDiscoveredClient & InOther)
```

[Разбор связанной реализации](symbols-0856.md#sym-855444)

<a id="sym-855483"></a>

## UE::CaptureManager::FDiscoveredClient::FDiscoveredClient

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/DiscoveryRequester.h, строка 23 · prototype

```
UE::CaptureManager::FDiscoveredClient::FDiscoveredClient(FDiscoveredClient && InOther)
```

[Разбор связанной реализации](symbols-0856.md#sym-855445)

<a id="sym-855484"></a>

## UE::CaptureManager::FDiscoveredClient::IsActive

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/DiscoveryRequester.h, строка 25 · prototype

```
bool UE::CaptureManager::FDiscoveredClient::IsActive() const
```

[Разбор связанной реализации](symbols-0856.md#sym-855446)

<a id="sym-855485"></a>

## UE::CaptureManager::FDiscoveredClient::GetClientID

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/DiscoveryRequester.h, строка 27 · prototype

```
FGuid UE::CaptureManager::FDiscoveredClient::GetClientID() const
```

[Разбор связанной реализации](symbols-0856.md#sym-855447)

<a id="sym-855486"></a>

## UE::CaptureManager::FDiscoveredClient::GetHostName

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/DiscoveryRequester.h, строка 28 · prototype

```
FString UE::CaptureManager::FDiscoveredClient::GetHostName() const
```

[Разбор связанной реализации](symbols-0856.md#sym-855448)

<a id="sym-855487"></a>

## UE::CaptureManager::FDiscoveredClient::GetIPAddress

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/DiscoveryRequester.h, строка 29 · prototype

```
FString UE::CaptureManager::FDiscoveredClient::GetIPAddress() const
```

[Разбор связанной реализации](symbols-0856.md#sym-855449)

<a id="sym-855488"></a>

## UE::CaptureManager::FDiscoveredClient::GetExportPort

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/DiscoveryRequester.h, строка 30 · prototype

```
uint16 UE::CaptureManager::FDiscoveredClient::GetExportPort() const
```

[Разбор связанной реализации](symbols-0856.md#sym-855450)

<a id="sym-855489"></a>

## UE::CaptureManager::FDiscoveredClient::GetMessageAddress

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/DiscoveryRequester.h, строка 31 · prototype

```
FMessageAddress UE::CaptureManager::FDiscoveredClient::GetMessageAddress() const
```

[Разбор связанной реализации](symbols-0856.md#sym-855451)

<a id="sym-855490"></a>

## UE::CaptureManager::FDiscoveredClient::SetLastDiscoveryResponse

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/DiscoveryRequester.h, строка 33 · prototype

```
void UE::CaptureManager::FDiscoveredClient::SetLastDiscoveryResponse(double InLastDiscoveryResponse)
```

[Разбор связанной реализации](symbols-0856.md#sym-855452)

<a id="sym-855491"></a>

## UE::CaptureManager::FDiscoveryRequester::DECLARE_TS_MULTICAST_DELEGATE_OneParam

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/DiscoveryRequester.h, строка 54 · prototype

```
UE::CaptureManager::FDiscoveryRequester::DECLARE_TS_MULTICAST_DELEGATE_OneParam(FClientFound,const FDiscoveredClient & InClient)
```

[Одноимённые определения макроса](macros.md#macro-377)

<a id="sym-855492"></a>

## UE::CaptureManager::FDiscoveryRequester::DECLARE_TS_MULTICAST_DELEGATE_OneParam

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/DiscoveryRequester.h, строка 55 · prototype

```
UE::CaptureManager::FDiscoveryRequester::DECLARE_TS_MULTICAST_DELEGATE_OneParam(FClientLost,const FGuid & InClientId)
```

[Одноимённые определения макроса](macros.md#macro-377)

<a id="sym-855493"></a>

## UE::CaptureManager::FDiscoveryRequester::Create

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/DiscoveryRequester.h, строка 57 · prototype

```
TUniquePtr<FDiscoveryRequester> UE::CaptureManager::FDiscoveryRequester::Create()
```

[Разбор связанной реализации](symbols-0856.md#sym-855476)

<a id="sym-855494"></a>

## UE::CaptureManager::FDiscoveryRequester::~FDiscoveryRequester

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/DiscoveryRequester.h, строка 58 · prototype

```
UE::CaptureManager::FDiscoveryRequester::~FDiscoveryRequester()
```

[Разбор связанной реализации](symbols-0856.md#sym-855478)

<a id="sym-855495"></a>

## UE::CaptureManager::FDiscoveryRequester::Start

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/DiscoveryRequester.h, строка 60 · prototype

```
void UE::CaptureManager::FDiscoveryRequester::Start()
```

[Разбор связанной реализации](symbols-0856.md#sym-855479)

<a id="sym-855496"></a>

## UE::CaptureManager::FDiscoveryRequester::GetDiscoveredClients

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/DiscoveryRequester.h, строка 61 · prototype

```
TArray<FDiscoveredClient> UE::CaptureManager::FDiscoveryRequester::GetDiscoveredClients() const
```

[Разбор связанной реализации](symbols-0856.md#sym-855469)

<a id="sym-855497"></a>

## UE::CaptureManager::FDiscoveryRequester::ClientFound

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/DiscoveryRequester.h, строка 63 · prototype

```
FClientFound & UE::CaptureManager::FDiscoveryRequester::ClientFound()
```

[Разбор связанной реализации](symbols-0856.md#sym-855470)

<a id="sym-855498"></a>

## UE::CaptureManager::FDiscoveryRequester::ClientLost

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/DiscoveryRequester.h, строка 64 · prototype

```
FClientLost & UE::CaptureManager::FDiscoveryRequester::ClientLost()
```

[Разбор связанной реализации](symbols-0856.md#sym-855471)

<a id="sym-855499"></a>

## UE::CaptureManager::FDiscoveryRequester::FDiscoveryRequester

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/DiscoveryRequester.h, строка 69 · prototype

```
UE::CaptureManager::FDiscoveryRequester::FDiscoveryRequester(TUniquePtr<FImpl> InImpl)
```

[Разбор связанной реализации](symbols-0856.md#sym-855477)

<a id="sym-855500"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/LiveLinkHubExportClient.cpp, строка 15 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogLiveLinkHubExportClient,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-855501"></a>

## FLiveLinkHubExportClient::FLiveLinkHubExportClient

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/LiveLinkHubExportClient.cpp, строка 17 · function

```
FLiveLinkHubExportClient::FLiveLinkHubExportClient(FGuid InClientId,FOnDataUploaded InOnDataUploaded)
```

AST · строки 17–24

```
18 Инициализирует — : ClientId(InClientId) , OnDataUploaded(MoveTemp(InOnDataUploaded)) , TcpClient(MakeUnique<UE::CaptureManager::FTcpClient>()) , UploadQueueRunner(UE::CaptureManager::TQueueRunner<TUniquePtr<FTransferContext>>::FOnProcess::CreateRaw(this, &FLiveLinkHubExportClient::OnUploadTake)) , FileManager(IFileManager::Get())
23 Пустое тело функции.
```

<a id="sym-855502"></a>

## FLiveLinkHubExportClient::~FLiveLinkHubExportClient

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/LiveLinkHubExportClient.cpp, строка 26 · function

```
FLiveLinkHubExportClient::~FLiveLinkHubExportClient()
```

AST · строки 26–31

```
28 Вызывает UploadQueueRunner.Empty()
30 Вызывает StopRequester.RequestStop()
```

<a id="sym-855503"></a>

## FLiveLinkHubExportClient::AddTakeForUpload

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/LiveLinkHubExportClient.cpp, строка 33 · function

```
void FLiveLinkHubExportClient::AddTakeForUpload(const FTakeUploadParams & InTakeUploadParams,const FString & InTakeDirectory,const FTakeMetadata & InTakeMetadata)
```

AST · строки 33–44

```
37 Объявляет — using namespace UE::CaptureManager;
39 Объявляет — uint64 TotalSizeBytes = GetTotalSizeBytes(InTakeDirectory);
41 Вызывает UploadQueueRunner.Add(MakeUnique<FTransferContext>(InTakeUploadParams, InTakeDirectory, InTakeMetadata, TotalSizeBytes))
43 Операция — ++TaskCounter
```

<a id="sym-855504"></a>

## FLiveLinkHubExportClient::AbortCurrentTakeUpload

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/LiveLinkHubExportClient.cpp, строка 46 · function

```
void FLiveLinkHubExportClient::AbortCurrentTakeUpload()
```

Передаёт управление StopRequester.RequestStop без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 46–49

```
48 Вызывает StopRequester.RequestStop()
```

<a id="sym-855505"></a>

## FLiveLinkHubExportClient::GetTaskCount

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/LiveLinkHubExportClient.cpp, строка 51 · function

```
int32 FLiveLinkHubExportClient::GetTaskCount() const
```

AST · строки 51–54

```
53 Возвращает TaskCounter
```

<a id="sym-855506"></a>

## FLiveLinkHubExportClient::HasTasks

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/LiveLinkHubExportClient.cpp, строка 56 · function

```
bool FLiveLinkHubExportClient::HasTasks() const
```

Результат определяет оператор == для левого операнда TaskCounter и правого операнда 0.

AST · строки 56–59

```
58 Возвращает TaskCounter == 0
```

<a id="sym-855507"></a>

## FLiveLinkHubExportClient::SendTakeHeader

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/LiveLinkHubExportClient.cpp, строка 61 · function

```
FUploadVoidResult FLiveLinkHubExportClient::SendTakeHeader(const FTakeUploadParams & InTakeUploadParams,const FTakeMetadata & InTake,const uint64 InTakeTotalLength)
```

AST · строки 61–75

```
63 Объявляет — using namespace UE::CaptureManager;
65 Объявляет — FTcpClientWriter Writer(*TcpClient);
67 Объявляет — FUploadVoidResult Result = FUploadDataMessage::SerializeHeader({ ClientId, InTakeUploadParams.CaptureSourceId, InTakeUploadParams.TakeUploadId, InTakeUploadParams.CaptureSourceName, InTake.Slate, InTake.TakeNumber, InTakeTotalLength }, Writer);
69 Если (Result.HasError())
71   Возвращает Result
74 Возвращает MakeValue()
```

<a id="sym-855508"></a>

## FLiveLinkHubExportClient::SendFile

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/LiveLinkHubExportClient.cpp, строка 77 · function

```
FUploadVoidResult FLiveLinkHubExportClient::SendFile(const FString & InFileName,const FString & InFilePath,const UE::CaptureManager::FStopToken & InStopToken)
```

AST · строки 77–92

```
79 Объявляет — FUploadVoidResult FileHeaderResult = SendFileHeader(InFileName, InFilePath);
80 Если (FileHeaderResult.HasError())
82   Возвращает FileHeaderResult
85 Объявляет — FUploadVoidResult FileDataResult = SendFileData(InFilePath, InStopToken);
86 Если (FileDataResult.HasError())
88   Возвращает FileDataResult
91 Возвращает MakeValue()
```

<a id="sym-855509"></a>

## FLiveLinkHubExportClient::SendFileHeader

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/LiveLinkHubExportClient.cpp, строка 94 · function

```
FUploadVoidResult FLiveLinkHubExportClient::SendFileHeader(const FString & InFileName,const FString & InFilePath)
```

AST · строки 94–105

```
96 Объявляет — using namespace UE::CaptureManager;
98 Объявляет — FTcpClientWriter Writer(*TcpClient);
100 Объявляет — const uint64 FileSize = FileManager.FileSize(*InFilePath);
102 Объявляет — FUploadVoidResult Result = FUploadDataMessage::SerializeFileHeader({ InFileName, FileSize }, Writer);
104 Возвращает Result
```

<a id="sym-855510"></a>

## FLiveLinkHubExportClient::SendFileData

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/LiveLinkHubExportClient.cpp, строка 107 · function

```
FUploadVoidResult FLiveLinkHubExportClient::SendFileData(const FString & InFilePath,const UE::CaptureManager::FStopToken & InStopToken)
```

AST с фрагментами · строки 107–165

```
109 Объявляет — using namespace UE::CaptureManager;
111 Объявляет — FTcpClientWriter Writer(*TcpClient);
113 Объявляет — TUniquePtr<FArchive> Reader(FileManager.CreateFileReader(*InFilePath));
115 Если (!Reader.IsValid())
117   Объявляет — FText Message = FText::Format(LOCTEXT("SendFileData_ReaderError", "Failed to read the file requested for sending: {0}"), FText::FromString(InFilePath));
119   Возвращает MakeError(MoveTemp(Message))
122 Операция — ON_SCOPE_EXIT { Reader->Close(); }
127 Объявляет — FMD5 MD5Generator;
129 Объявляет — constexpr int64 NumChunkBytes = 64 * 1024;
130 Объявляет — int64 NumRemainingBytes = Reader->TotalSize();
132 Цикл с условием — while (NumRemainingBytes != 0)
134   Если (InStopToken.IsStopRequested())
136     Объявляет — static const int32 AbortedByUser = -20;
137     Возвращает MakeError(LOCTEXT("SendFileData_StopRequested", "Sending file is canceled by the user"), AbortedByUser)
140   Объявляет — TArray<uint8> Data;
142   Объявляет — uint64 NumBytesToWrite = FMath::Min(NumRemainingBytes, NumChunkBytes);
144   Вызывает Data.SetNum(NumBytesToWrite)
146   Вызывает Reader->Serialize(Data.GetData(), NumBytesToWrite)
148   Вызывает MD5Generator.Update(Data.GetData(), Data.Num())
150   Объявляет — FUploadVoidResult Result = FUploadDataMessage::SerializeData(Data, Writer);
152   Если (Result.HasError())
154     Объявляет — FUploadError Error = Result.StealError();
155     Возвращает MakeError(MoveTemp(Error))
158   Обновляет NumRemainingBytes операцией -= с Data.Num()
161 Объявляет — TStaticArray<uint8, FUploadDataMessage::HashSize> Hash;
162 Вызывает MD5Generator.Final(Hash.GetData())
164 Возвращает FUploadDataMessage::SerializeHash(Hash, Writer)
```

<a id="sym-855511"></a>

## FLiveLinkHubExportClient::GetTotalSizeBytes

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/LiveLinkHubExportClient.cpp, строка 167 · function

```
uint64 FLiveLinkHubExportClient::GetTotalSizeBytes(const FString & InTakeStorage) const
```

AST · строки 167–183

```
169 Объявляет — uint64 TotalSizeBytes = 0;
171 Вызывает FileManager.IterateDirectoryRecursively(*InTakeStorage, [this, &TotalSizeBytes](const TCHAR* PathName, bool bIsDirectory) { if (!bIsDirectory) { uint64 Size = FileManager.FileSize(PathName); TotalSizeBytes += Size; } return true; })
182 Возвращает TotalSizeBytes
```

<a id="sym-855512"></a>

## FLiveLinkHubExportClient::GetTotalSizeBytes::__anon7ec624ef0102

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/LiveLinkHubExportClient.cpp, строка 172 · function

```
FLiveLinkHubExportClient::GetTotalSizeBytes::__anon7ec624ef0102(const TCHAR* PathName, bool bIsDirectory)
```

Лямбда AST · строки 172–180

```
171 Захват лямбды — [this, &TotalSizeBytes]
173 Если (!bIsDirectory)
175   Объявляет — uint64 Size = FileManager.FileSize(PathName);
176   Обновляет TotalSizeBytes операцией += с Size
179 Возвращает true
```

<a id="sym-855513"></a>

## FLiveLinkHubExportClient::OnUploadTake

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/LiveLinkHubExportClient.cpp, строка 185 · function

```
void FLiveLinkHubExportClient::OnUploadTake(TUniquePtr<FTransferContext> InTransferContext)
```

AST с фрагментами · строки 185–292

```
187 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FLiveLinkHubExportClient_OnUploadTake)
189 Если (!InTransferContext)
191   Завершает вызов без значения
194 Объявляет — FTransferContext& Context = *InTransferContext;
195 Объявляет — const FTakeUploadParams& TakeUploadParams = Context.TakeUploadParams;
197 Операция — ON_SCOPE_EXIT { --TaskCounter; }
204 Объявляет — const bool bIsStopRequested = StopRequester.IsStopRequested();
206 Если (bIsStopRequested)
208   Вызывает OnDataUploaded.ExecuteIfBound(TakeUploadParams.TakeUploadId, MakeError(LOCTEXT("UploadTcpClient_TakeHeaderAborted", "Aborted by the user")))
209   Вызывает Disconnect()
210   Завершает вызов без значения
213 Объявляет — UE::CaptureManager::FStopToken Token = StopRequester.CreateToken();
215 Вызывает FPaths::NormalizeDirectoryName(Context.TakeStorage)
217 Объявляет — const FTakeMetadata& TakeMetadata = Context.TakeMetadata;
219 Объявляет — FUploadVoidResult TakeHeaderResult = MakeValue();
220 Объявляет — constexpr int32 NumberOfRetries = 3;
221 Цикл — for (int32 Retry = 0; Retry < NumberOfRetries; ++Retry)
223   Объявляет — bool bConnected = RestartConnection(TakeUploadParams.IpAddress, TakeUploadParams.Port);
225   Если (bConnected)
227     Записывает в TakeHeaderResult значение SendTakeHeader(TakeUploadParams, Context.TakeMetadata, Context.TotalSizeBytes)
229     Если (!TakeHeaderResult.HasError())
231       Если (Token.IsStopRequested())
233         Записывает в TakeHeaderResult значение MakeError(LOCTEXT("UploadTcpClient_TakeHeaderAborted", "Aborted by the user"))
236       Выходит из ближайшего цикла или switch — break;
239   Иначе
241     Записывает в TakeHeaderResult значение MakeError(LOCTEXT("UploadTcpClient_TakeHeaderFailedToConnect", "Failed to connect to the server"))
245 Если (TakeHeaderResult.HasError())
247   Объявляет — FUploadError UploadError = TakeHeaderResult.StealError();
249   Объявляет — FString TakeName = TakeMetadata.Slate + TEXT("_") + FString::FromInt(TakeMetadata.TakeNumber);
251   Вызывает UE_LOGF(LogLiveLinkHubExportClient, Error, "Serialize header for take: %ls %ls %d", *TakeName, *UploadError.GetText().ToString(), UploadError.GetCode())
253   Вызывает AbortCurrentTakeUpload()
254   Вызывает OnDataUploaded.ExecuteIfBound(TakeUploadParams.TakeUploadId, MakeError(MoveTemp(UploadError)))
256   Вызывает Disconnect()
258   Завершает вызов без значения
261 Объявляет — TArray<FString> FilesToSend;
263 Объявляет — FUploadVoidResult FileUploadResult = MakeValue();
264 Вызывает FileManager.IterateDirectoryRecursively(*Context.TakeStorage, [this, &Token, &FilesToSend](const TCHAR* PathName, bool bIsDirectory) { if (!bIsDirectory) { FilesToSend.Add(PathName); } // Returns false to exit the loop if user canceled or there is an error while sending a file return !(Token.IsStopRequested()); })
275 Перебор — for (const FString& FilePath : FilesToSend)
277   Если (Token.IsStopRequested())
279     Записывает в FileUploadResult значение MakeError(LOCTEXT("UploadTcpClient_Aborted", "Aborted by the user"))
280     Выходит из ближайшего цикла или switch — break;
283   Объявляет — FString FileName(FilePath);
284   Записывает в FileName значение FileName.Mid(Context.TakeStorage.Len() + 1)
286   Записывает в FileUploadResult значение SendFile(FileName, FilePath, Token)
289 Вызывает OnDataUploaded.ExecuteIfBound(TakeUploadParams.TakeUploadId, MoveTemp(FileUploadResult))
291 Вызывает Disconnect()
```

<a id="sym-855514"></a>

## FLiveLinkHubExportClient::OnUploadTake::__anon7ec624ef0202

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/LiveLinkHubExportClient.cpp, строка 265 · function

```
FLiveLinkHubExportClient::OnUploadTake::__anon7ec624ef0202(const TCHAR* PathName, bool bIsDirectory)
```

Лямбда AST · строки 265–273

```
264 Захват лямбды — [this, &Token, &FilesToSend]
266 Если (!bIsDirectory)
268   Вызывает FilesToSend.Add(PathName)
272 Возвращает !(Token.IsStopRequested())
```

<a id="sym-855515"></a>

## FLiveLinkHubExportClient::RestartConnection

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/LiveLinkHubExportClient.cpp, строка 294 · function

```
bool FLiveLinkHubExportClient::RestartConnection(const FString & InIpAddress,uint16 InPort)
```

AST · строки 294–306

```
296 Объявляет — using namespace UE::CaptureManager;
298 Вызывает TcpClient->Stop()
300 Вызывает TcpClient->Init()
302 Объявляет — FString IpAddress = FString::Format(TEXT("{0}:{1}"), { InIpAddress, FString::FromInt(InPort) });
303 Объявляет — TProtocolResult<void> ConnectError = TcpClient->Start(IpAddress);
305 Возвращает ConnectError.HasValue()
```

<a id="sym-855516"></a>

## FLiveLinkHubExportClient::Disconnect

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/LiveLinkHubExportClient.cpp, строка 308 · function

```
bool FLiveLinkHubExportClient::Disconnect()
```

AST · строки 308–311

```
310 Возвращает TcpClient->Stop().HasValue()
```

<a id="sym-855517"></a>

## FLiveLinkHubExportClient::DECLARE_DELEGATE_TwoParams

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/LiveLinkHubExportClient.h, строка 28 · prototype

```
FLiveLinkHubExportClient::DECLARE_DELEGATE_TwoParams(FOnDataUploaded,const FGuid & InTakeUploadId,FUploadVoidResult InResult)
```

Явное объявление · строки 28–28

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnDataUploaded,const FGuid & InTakeUploadId,FUploadVoidResult InResult). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-855518"></a>

## FLiveLinkHubExportClient::FLiveLinkHubExportClient

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/LiveLinkHubExportClient.h, строка 39 · prototype

```
FLiveLinkHubExportClient::FLiveLinkHubExportClient(FGuid InClientId,FOnDataUploaded InOnDataUploaded)
```

[Разбор связанной реализации](symbols-0856.md#sym-855501)

<a id="sym-855519"></a>

## FLiveLinkHubExportClient::~FLiveLinkHubExportClient

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/LiveLinkHubExportClient.h, строка 40 · prototype

```
FLiveLinkHubExportClient::~FLiveLinkHubExportClient()
```

[Разбор связанной реализации](symbols-0856.md#sym-855502)

<a id="sym-855520"></a>

## FLiveLinkHubExportClient::AddTakeForUpload

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/LiveLinkHubExportClient.h, строка 42 · prototype

```
void FLiveLinkHubExportClient::AddTakeForUpload(const FTakeUploadParams & TakeUploadParams,const FString & InTakeDirectory,const FTakeMetadata & InTakeMetadata)
```

[Разбор связанной реализации](symbols-0856.md#sym-855503)

<a id="sym-855521"></a>

## FLiveLinkHubExportClient::AbortCurrentTakeUpload

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/LiveLinkHubExportClient.h, строка 46 · prototype

```
void FLiveLinkHubExportClient::AbortCurrentTakeUpload()
```

[Разбор связанной реализации](symbols-0856.md#sym-855504)

<a id="sym-855522"></a>

## FLiveLinkHubExportClient::GetTaskCount

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/LiveLinkHubExportClient.h, строка 48 · prototype

```
int32 FLiveLinkHubExportClient::GetTaskCount() const
```

[Разбор связанной реализации](symbols-0856.md#sym-855505)

<a id="sym-855523"></a>

## FLiveLinkHubExportClient::HasTasks

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/LiveLinkHubExportClient.h, строка 49 · prototype

```
bool FLiveLinkHubExportClient::HasTasks() const
```

[Разбор связанной реализации](symbols-0856.md#sym-855506)

<a id="sym-855524"></a>

## FLiveLinkHubExportClient::FTransferContext::FTransferContext

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/LiveLinkHubExportClient.h, строка 55 · function

```
FLiveLinkHubExportClient::FTransferContext::FTransferContext(const FTakeUploadParams & InTakeUploadParams,FString InTakeStorage,FTakeMetadata InTakeMetadata,uint64 InTotalSizeBytes)
```

AST · строки 55–64

```
59 Инициализирует — : TakeUploadParams(InTakeUploadParams) , TakeStorage(MoveTemp(InTakeStorage)) , TakeMetadata(MoveTemp(InTakeMetadata)) , TotalSizeBytes(InTotalSizeBytes)
63 Пустое тело функции.
```

<a id="sym-855525"></a>

## FLiveLinkHubExportClient::SendTakeHeader

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/LiveLinkHubExportClient.h, строка 73 · prototype

```
FUploadVoidResult FLiveLinkHubExportClient::SendTakeHeader(const FTakeUploadParams & InTakeUploadParams,const FTakeMetadata & InTake,const uint64 InTotalLength)
```

[Разбор связанной реализации](symbols-0856.md#sym-855507)

<a id="sym-855526"></a>

## FLiveLinkHubExportClient::SendFile

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/LiveLinkHubExportClient.h, строка 74 · prototype

```
FUploadVoidResult FLiveLinkHubExportClient::SendFile(const FString & InFileName,const FString & InFilePath,const UE::CaptureManager::FStopToken & InStopToken)
```

[Разбор связанной реализации](symbols-0856.md#sym-855508)

<a id="sym-855527"></a>

## FLiveLinkHubExportClient::SendFileHeader

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/LiveLinkHubExportClient.h, строка 75 · prototype

```
FUploadVoidResult FLiveLinkHubExportClient::SendFileHeader(const FString & InFileName,const FString & InFilePath)
```

[Разбор связанной реализации](symbols-0856.md#sym-855509)

<a id="sym-855528"></a>

## FLiveLinkHubExportClient::SendFileData

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/LiveLinkHubExportClient.h, строка 76 · prototype

```
FUploadVoidResult FLiveLinkHubExportClient::SendFileData(const FString & InFilePath,const UE::CaptureManager::FStopToken & InStopToken)
```

[Разбор связанной реализации](symbols-0856.md#sym-855510)

<a id="sym-855529"></a>

## FLiveLinkHubExportClient::GetTotalSizeBytes

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/LiveLinkHubExportClient.h, строка 78 · prototype

```
uint64 FLiveLinkHubExportClient::GetTotalSizeBytes(const FString & InTakeStorage) const
```

[Разбор связанной реализации](symbols-0856.md#sym-855511)

<a id="sym-855530"></a>

## FLiveLinkHubExportClient::OnUploadTake

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/LiveLinkHubExportClient.h, строка 80 · prototype

```
void FLiveLinkHubExportClient::OnUploadTake(TUniquePtr<FTransferContext> InTransferContext)
```

[Разбор связанной реализации](symbols-0856.md#sym-855513)

<a id="sym-855531"></a>

## FLiveLinkHubExportClient::RestartConnection

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/LiveLinkHubExportClient.h, строка 81 · prototype

```
bool FLiveLinkHubExportClient::RestartConnection(const FString & InIpAddress,uint16 InPort)
```

[Разбор связанной реализации](symbols-0856.md#sym-855515)

<a id="sym-855532"></a>

## FLiveLinkHubExportClient::Disconnect

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/LiveLinkHubExportClient.h, строка 82 · prototype

```
bool FLiveLinkHubExportClient::Disconnect()
```

[Разбор связанной реализации](symbols-0856.md#sym-855516)

<a id="sym-855533"></a>

## FLiveLinkHubExportManager::FLiveLinkHubExportManager

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/LiveLinkHubExportManager.cpp, строка 5 · function

```
FLiveLinkHubExportManager::FLiveLinkHubExportManager(FGuid InClientId,FLiveLinkHubExportClient::FOnDataUploaded InDataUploaded,uint64 InDefaultNumberOfWorkers)
```

AST · строки 5–15

```
8 Инициализирует — : ClientId(InClientId)
10 Цикл — for (int32 WorkerIndex = 0; WorkerIndex < InDefaultNumberOfWorkers; ++WorkerIndex)
12   Объявляет — TSharedPtr<FLiveLinkHubExportClient> Worker = MakeShared<FLiveLinkHubExportClient>(ClientId, InDataUploaded);
13   Вызывает Workers.Add(MoveTemp(Worker))
```

<a id="sym-855534"></a>

## FLiveLinkHubExportManager::~FLiveLinkHubExportManager

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/LiveLinkHubExportManager.cpp, строка 17 · function

```
FLiveLinkHubExportManager::~FLiveLinkHubExportManager()
```

AST · строки 17–27

```
19 Объявляет — FScopeLock Lock(&Mutex);
21 Перебор — for (TSharedPtr<FLiveLinkHubExportClient>& Worker : Workers)
23   Вызывает Worker->AbortCurrentTakeUpload()
26 Вызывает Workers.Empty()
```

<a id="sym-855535"></a>

## FLiveLinkHubExportManager::ExportTake

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/LiveLinkHubExportManager.cpp, строка 29 · function

```
int32 FLiveLinkHubExportManager::ExportTake(const FLiveLinkHubExportClient::FTakeUploadParams & InTakeUploadParams,const FString & InTakeDirectory,const FTakeMetadata & InTakeMetadata)
```

AST · строки 29–46

```
33 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FLiveLinkHubExportManager_ExportTake)
35 Объявляет — FScopeLock Lock(&Mutex);
37 Если (Workers.IsEmpty())
39   Возвращает INDEX_NONE
42 Объявляет — int32 PreferredWorkerIndex = GetPreferredWorkerIndex();
43 Вызывает Workers[PreferredWorkerIndex]->AddTakeForUpload(InTakeUploadParams, InTakeDirectory, InTakeMetadata)
45 Возвращает PreferredWorkerIndex
```

<a id="sym-855536"></a>

## FLiveLinkHubExportManager::AbortExport

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/LiveLinkHubExportManager.cpp, строка 48 · function

```
bool FLiveLinkHubExportManager::AbortExport(int32 InWorkerIndex)
```

AST · строки 48–61

```
50 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FLiveLinkHubExportManager_AbortExport)
52 Объявляет — FScopeLock Lock(&Mutex);
54 Если (Workers.IsValidIndex(InWorkerIndex))
56   Вызывает Workers[InWorkerIndex]->AbortCurrentTakeUpload()
57   Возвращает true
60 Возвращает false
```

<a id="sym-855537"></a>

## FLiveLinkHubExportManager::GetClientId

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/LiveLinkHubExportManager.cpp, строка 63 · function

```
FGuid FLiveLinkHubExportManager::GetClientId() const
```

AST · строки 63–66

```
65 Возвращает ClientId
```

<a id="sym-855538"></a>

## FLiveLinkHubExportManager::GetPreferredWorkerIndex

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/LiveLinkHubExportManager.cpp, строка 68 · function

```
int32 FLiveLinkHubExportManager::GetPreferredWorkerIndex() const
```

AST · строки 68–85

```
70 Объявляет — int32 MinimalTaskCounter = INT32_MAX;
71 Объявляет — int32 WorkerIdWithMinimalCounter = 0;
73 Цикл — for (int32 WorkerId = 0; WorkerId < Workers.Num(); ++WorkerId)
75   Объявляет — int32 WorkerTaskCounter = Workers[WorkerId]->GetTaskCount();
77   Если (MinimalTaskCounter > WorkerTaskCounter)
79     Записывает в MinimalTaskCounter значение WorkerTaskCounter
80     Записывает в WorkerIdWithMinimalCounter значение WorkerId
84 Возвращает WorkerIdWithMinimalCounter
```

<a id="sym-855539"></a>

## FLiveLinkHubExportManager::FLiveLinkHubExportManager

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/LiveLinkHubExportManager.h, строка 11 · prototype

```
FLiveLinkHubExportManager::FLiveLinkHubExportManager(FGuid InClientId,FLiveLinkHubExportClient::FOnDataUploaded InDataUploaded,uint64 InDefaultNumberOfWorkers=DefaultNumberOfWorkers)
```

[Разбор связанной реализации](symbols-0856.md#sym-855533)

<a id="sym-855540"></a>

## FLiveLinkHubExportManager::~FLiveLinkHubExportManager

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/LiveLinkHubExportManager.h, строка 15 · prototype

```
FLiveLinkHubExportManager::~FLiveLinkHubExportManager()
```

[Разбор связанной реализации](symbols-0856.md#sym-855534)

<a id="sym-855541"></a>

## FLiveLinkHubExportManager::ExportTake

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/LiveLinkHubExportManager.h, строка 17 · prototype

```
int32 FLiveLinkHubExportManager::ExportTake(const FLiveLinkHubExportClient::FTakeUploadParams & InTakeUploadParams,const FString & InTakeDirectory,const FTakeMetadata & InTakeMetadata)
```

[Разбор связанной реализации](symbols-0856.md#sym-855535)

<a id="sym-855542"></a>

## FLiveLinkHubExportManager::AbortExport

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/LiveLinkHubExportManager.h, строка 21 · prototype

```
bool FLiveLinkHubExportManager::AbortExport(int32 InWorkerId)
```

[Разбор связанной реализации](symbols-0856.md#sym-855536)

<a id="sym-855543"></a>

## FLiveLinkHubExportManager::GetClientId

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/LiveLinkHubExportManager.h, строка 23 · prototype

```
FGuid FLiveLinkHubExportManager::GetClientId() const
```

[Разбор связанной реализации](symbols-0856.md#sym-855537)

<a id="sym-855544"></a>

## FLiveLinkHubExportManager::GetPreferredWorkerIndex

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/LiveLinkHubExportManager.h, строка 29 · prototype

```
int32 FLiveLinkHubExportManager::GetPreferredWorkerIndex() const
```

[Разбор связанной реализации](symbols-0856.md#sym-855538)

<a id="sym-855545"></a>

## UCaptureManagerUnrealEndpointManager::FImpl::FImpl

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/UCaptureManagerUnrealEndpointManager.cpp, строка 9 · prototype

```
UCaptureManagerUnrealEndpointManager::FImpl::FImpl()
```

[Разбор связанной реализации](symbols-0856.md#sym-855554)

<a id="sym-855546"></a>

## UCaptureManagerUnrealEndpointManager::FImpl::Start

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/UCaptureManagerUnrealEndpointManager.cpp, строка 11 · prototype

```
void UCaptureManagerUnrealEndpointManager::FImpl::Start()
```

[Разбор связанной реализации](symbols-0856.md#sym-855555)

<a id="sym-855547"></a>

## UCaptureManagerUnrealEndpointManager::FImpl::Stop

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/UCaptureManagerUnrealEndpointManager.cpp, строка 12 · prototype

```
void UCaptureManagerUnrealEndpointManager::FImpl::Stop()
```

[Разбор связанной реализации](symbols-0856.md#sym-855556)

<a id="sym-855548"></a>

## UCaptureManagerUnrealEndpointManager::UCaptureManagerUnrealEndpointManager

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/UCaptureManagerUnrealEndpointManager.cpp, строка 17 · function

```
UCaptureManagerUnrealEndpointManager::UCaptureManagerUnrealEndpointManager()
```

AST · строки 17–20

```
17 Инициализирует — : Impl(MakePimpl<FImpl>())
19 Пустое тело функции.
```

<a id="sym-855549"></a>

## UCaptureManagerUnrealEndpointManager::~UCaptureManagerUnrealEndpointManager

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/UCaptureManagerUnrealEndpointManager.cpp, строка 22 · prototype

```
UCaptureManagerUnrealEndpointManager::~UCaptureManagerUnrealEndpointManager()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-855550"></a>

## UCaptureManagerUnrealEndpointManager::Start

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/UCaptureManagerUnrealEndpointManager.cpp, строка 24 · function

```
void UCaptureManagerUnrealEndpointManager::Start()
```

Передаёт управление Impl->Start без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 24–27

```
26 Вызывает Impl->Start()
```

<a id="sym-855551"></a>

## UCaptureManagerUnrealEndpointManager::Stop

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/UCaptureManagerUnrealEndpointManager.cpp, строка 29 · function

```
void UCaptureManagerUnrealEndpointManager::Stop()
```

Передаёт управление Impl->Stop без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 29–32

```
31 Вызывает Impl->Stop()
```

<a id="sym-855552"></a>

## UCaptureManagerUnrealEndpointManager::WaitForEndpointByHostName

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/UCaptureManagerUnrealEndpointManager.cpp, строка 34 · function

```
bool UCaptureManagerUnrealEndpointManager::WaitForEndpointByHostName(const FString & InHostName,const int32 InTimeoutMS)
```

AST · строки 34–47

```
36 Объявляет — using namespace UE::CaptureManager;
38 Объявляет — TOptional<TWeakPtr<FUnrealEndpoint>> NativeEndpoint = Impl->EndpointManager->WaitForEndpoint( [&InHostName](const FUnrealEndpoint& InEndpoint) { return InEndpoint.GetInfo().HostName == InHostName; }, InTimeoutMS );
46 Возвращает NativeEndpoint.IsSet()
```

<a id="sym-855553"></a>

## UCaptureManagerUnrealEndpointManager::WaitForEndpointByHostName::__anonc6df42780102

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/UCaptureManagerUnrealEndpointManager.cpp, строка 40 · function

```
UCaptureManagerUnrealEndpointManager::WaitForEndpointByHostName::__anonc6df42780102(const FUnrealEndpoint& InEndpoint)
```

Лямбда AST · строки 40–42

```
39 Захват лямбды — [&InHostName]
41 Возвращает InEndpoint.GetInfo().HostName == InHostName
```

<a id="sym-855554"></a>

## UCaptureManagerUnrealEndpointManager::FImpl::FImpl

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/UCaptureManagerUnrealEndpointManager.cpp, строка 49 · function

```
UCaptureManagerUnrealEndpointManager::FImpl::FImpl()
```

Границы Ctags · строки 49–52

```
51 Пустое тело функции.
```

<a id="sym-855555"></a>

## UCaptureManagerUnrealEndpointManager::FImpl::Start

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/UCaptureManagerUnrealEndpointManager.cpp, строка 54 · function

```
void UCaptureManagerUnrealEndpointManager::FImpl::Start()
```

Передаёт управление EndpointManager->Start без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 54–57

```
56 Вызывает EndpointManager->Start()
```

<a id="sym-855556"></a>

## UCaptureManagerUnrealEndpointManager::FImpl::Stop

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/UCaptureManagerUnrealEndpointManager.cpp, строка 59 · function

```
void UCaptureManagerUnrealEndpointManager::FImpl::Stop()
```

Передаёт управление EndpointManager->Stop без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 59–62

```
61 Вызывает EndpointManager->Stop()
```

<a id="sym-855557"></a>

## UCaptureManagerUnrealEndpointManager::UCaptureManagerUnrealEndpointManager

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/UCaptureManagerUnrealEndpointManager.h, строка 16 · prototype

```
UCaptureManagerUnrealEndpointManager::UCaptureManagerUnrealEndpointManager()
```

[Разбор связанной реализации](symbols-0856.md#sym-855548)

<a id="sym-855558"></a>

## UCaptureManagerUnrealEndpointManager::~UCaptureManagerUnrealEndpointManager

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/UCaptureManagerUnrealEndpointManager.h, строка 17 · prototype

```
UCaptureManagerUnrealEndpointManager::~UCaptureManagerUnrealEndpointManager()
```

[Разбор связанной реализации](symbols-0856.md#sym-855549)

<a id="sym-855559"></a>

## UCaptureManagerUnrealEndpointManager::Start

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/UCaptureManagerUnrealEndpointManager.h, строка 21 · prototype

```
void UCaptureManagerUnrealEndpointManager::Start()
```

[Разбор связанной реализации](symbols-0856.md#sym-855550)

Комментарий исходника

```
Starts the endpoint manager and the discovery of unreal endpoints.
```

<a id="sym-855560"></a>

## UCaptureManagerUnrealEndpointManager::Stop

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/UCaptureManagerUnrealEndpointManager.h, строка 25 · prototype

```
void UCaptureManagerUnrealEndpointManager::Stop()
```

[Разбор связанной реализации](symbols-0856.md#sym-855551)

Комментарий исходника

```
Stops the endpoint manager.
```

<a id="sym-855561"></a>

## UCaptureManagerUnrealEndpointManager::WaitForEndpointByHostName

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Private/UCaptureManagerUnrealEndpointManager.h, строка 30 · prototype

```
bool UCaptureManagerUnrealEndpointManager::WaitForEndpointByHostName(const FString & InHostName,int32 InTimeoutMS)
```

[Разбор связанной реализации](symbols-0856.md#sym-855552)

Комментарий исходника

```
Waits for an endpoint with a particular host name to be discovered or a timeout is reached.
returns true if the host was found, false if the timeout was exceeded
```

<a id="sym-855562"></a>

## UE::CaptureManager::FTakeUploadTask::DECLARE_DELEGATE_OneParam

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Public/CaptureManagerUnrealEndpoint.h, строка 19 · prototype

```
UE::CaptureManager::FTakeUploadTask::DECLARE_DELEGATE_OneParam(FUploadProgressed,double)
```

Явное объявление · строки 19–19

```
Объявляет одноадресный делегат. Аргументы объявления — (FUploadProgressed,double). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-855563"></a>

## UE::CaptureManager::FTakeUploadTask::DECLARE_DELEGATE_TwoParams

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Public/CaptureManagerUnrealEndpoint.h, строка 20 · prototype

```
UE::CaptureManager::FTakeUploadTask::DECLARE_DELEGATE_TwoParams(FUploadComplete,const FString & InMessage,int32 InStatusCode)
```

Явное объявление · строки 20–20

```
Объявляет одноадресный делегат. Аргументы объявления — (FUploadComplete,const FString & InMessage,int32 InStatusCode). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-855564"></a>

## UE::CaptureManager::FTakeUploadTask::FTakeUploadTask

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Public/CaptureManagerUnrealEndpoint.h, строка 22 · prototype

```
UE::CaptureManager::FTakeUploadTask::FTakeUploadTask(FGuid InTaskID,FGuid InCaptureSourceID,FString InCaptureSourceName,FString InDataDirectory,FTakeMetadata InMetadata)
```

[Разбор связанной реализации](symbols-0856.md#sym-855394)

<a id="sym-855565"></a>

## UE::CaptureManager::FTakeUploadTask::GetTaskID

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Public/CaptureManagerUnrealEndpoint.h, строка 30 · prototype

```
const FGuid & UE::CaptureManager::FTakeUploadTask::GetTaskID() const
```

[Разбор связанной реализации](symbols-0856.md#sym-855395)

<a id="sym-855566"></a>

## UE::CaptureManager::FTakeUploadTask::GetCaptureSourceID

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Public/CaptureManagerUnrealEndpoint.h, строка 31 · prototype

```
const FGuid & UE::CaptureManager::FTakeUploadTask::GetCaptureSourceID() const
```

[Разбор связанной реализации](symbols-0856.md#sym-855396)

<a id="sym-855567"></a>

## UE::CaptureManager::FTakeUploadTask::GetCaptureSourceName

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Public/CaptureManagerUnrealEndpoint.h, строка 32 · prototype

```
const FString & UE::CaptureManager::FTakeUploadTask::GetCaptureSourceName() const
```

[Разбор связанной реализации](symbols-0856.md#sym-855397)

<a id="sym-855568"></a>

## UE::CaptureManager::FTakeUploadTask::GetDataDirectory

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Public/CaptureManagerUnrealEndpoint.h, строка 33 · prototype

```
const FString & UE::CaptureManager::FTakeUploadTask::GetDataDirectory() const
```

[Разбор связанной реализации](symbols-0856.md#sym-855398)

<a id="sym-855569"></a>

## UE::CaptureManager::FTakeUploadTask::GetTakeMetadata

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Public/CaptureManagerUnrealEndpoint.h, строка 34 · prototype

```
const FTakeMetadata & UE::CaptureManager::FTakeUploadTask::GetTakeMetadata() const
```

[Разбор связанной реализации](symbols-0856.md#sym-855399)

<a id="sym-855570"></a>

## UE::CaptureManager::FTakeUploadTask::Progressed

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Public/CaptureManagerUnrealEndpoint.h, строка 36 · prototype

```
FUploadProgressed & UE::CaptureManager::FTakeUploadTask::Progressed()
```

[Разбор связанной реализации](symbols-0856.md#sym-855392)

<a id="sym-855571"></a>

## UE::CaptureManager::FTakeUploadTask::Complete

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Public/CaptureManagerUnrealEndpoint.h, строка 37 · prototype

```
FUploadComplete & UE::CaptureManager::FTakeUploadTask::Complete()
```

[Разбор связанной реализации](symbols-0856.md#sym-855393)

<a id="sym-855572"></a>

## UE::CaptureManager::UnrealEndpointInfoToString

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Public/CaptureManagerUnrealEndpoint.h, строка 62 · prototype

```
UE_INTERNAL FString UE::CaptureManager::UnrealEndpointInfoToString(const FUnrealEndpointInfo & InEndpointInfo)
```

Комментарий исходника

```
@brief Converts an endpoint info object into a string, useful for logging
```

<a id="sym-855573"></a>

## UE::CaptureManager::FUnrealEndpoint::FUnrealEndpoint

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Public/CaptureManagerUnrealEndpoint.h, строка 76 · prototype

```
UE::CaptureManager::FUnrealEndpoint::FUnrealEndpoint(FUnrealEndpointInfo InEndpointInfo)
```

[Разбор связанной реализации](symbols-0856.md#sym-855357)

<a id="sym-855574"></a>

## UE::CaptureManager::FUnrealEndpoint::~FUnrealEndpoint

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Public/CaptureManagerUnrealEndpoint.h, строка 77 · prototype

```
UE::CaptureManager::FUnrealEndpoint::~FUnrealEndpoint()
```

[Разбор связанной реализации](symbols-0856.md#sym-855358)

<a id="sym-855575"></a>

## UE::CaptureManager::FUnrealEndpoint::StartConnection

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Public/CaptureManagerUnrealEndpoint.h, строка 84 · prototype

```
void UE::CaptureManager::FUnrealEndpoint::StartConnection()
```

[Разбор связанной реализации](symbols-0856.md#sym-855359)

Комментарий исходника

```
@brief Starts the connection to the endpoint (if not already started).

This function returns before the connection is made, use WaitForConnectionState to block until the connection is established.
```

<a id="sym-855576"></a>

## UE::CaptureManager::FUnrealEndpoint::StopConnection

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Public/CaptureManagerUnrealEndpoint.h, строка 91 · prototype

```
void UE::CaptureManager::FUnrealEndpoint::StopConnection()
```

[Разбор связанной реализации](symbols-0856.md#sym-855360)

Комментарий исходника

```
@brief Stops the connection to the endpoint (if not already stopped).

This function returns before the connection is stopped, use WaitForConnectionState to block until the connection is terminated.
```

<a id="sym-855577"></a>

## UE::CaptureManager::FUnrealEndpoint::Retire

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Public/CaptureManagerUnrealEndpoint.h, строка 96 · prototype

```
void UE::CaptureManager::FUnrealEndpoint::Retire()
```

[Разбор связанной реализации](symbols-0856.md#sym-855361)

Комментарий исходника

```
@brief Permanently retires the endpoint and stops the connection. This prevents further API calls from functioning.
```

<a id="sym-855578"></a>

## UE::CaptureManager::FUnrealEndpoint::WaitForConnectionState

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Public/CaptureManagerUnrealEndpoint.h, строка 103 · prototype

```
bool UE::CaptureManager::FUnrealEndpoint::WaitForConnectionState(EConnectionState InConnectionState,int32 InTimeoutMs) const
```

Комментарий исходника

```
@brief Blocks until either the connection is made or the timeout is exceeded.

@returns true if the connection is ready, false if the timeout was exceeded.
```

<a id="sym-855579"></a>

## UE::CaptureManager::FUnrealEndpoint::AddTakeUploadTask

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Public/CaptureManagerUnrealEndpoint.h, строка 110 · prototype

```
bool UE::CaptureManager::FUnrealEndpoint::AddTakeUploadTask(TUniquePtr<FTakeUploadTask> InTakeUploadTask)
```

[Разбор связанной реализации](symbols-0856.md#sym-855363)

Комментарий исходника

```
@brief Adds a take upload task to the queue for this endpoint.

@returns true if successful, false if errors occurred.
```

<a id="sym-855580"></a>

## UE::CaptureManager::FUnrealEndpoint::CancelTakeUploadTask

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Public/CaptureManagerUnrealEndpoint.h, строка 115 · prototype

```
void UE::CaptureManager::FUnrealEndpoint::CancelTakeUploadTask(FGuid InTakeUploadTask)
```

[Разбор связанной реализации](symbols-0856.md#sym-855364)

Комментарий исходника

```
@brief Cancels the upload task with the supplied task ID.
```

<a id="sym-855581"></a>

## UE::CaptureManager::FUnrealEndpoint::GetInfo

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Public/CaptureManagerUnrealEndpoint.h, строка 120 · prototype

```
FUnrealEndpointInfo UE::CaptureManager::FUnrealEndpoint::GetInfo() const
```

[Разбор связанной реализации](symbols-0856.md#sym-855365)

Комментарий исходника

```
@returns Information about the unreal endpoint.
```

<a id="sym-855582"></a>

## UE::CaptureManager::FUnrealEndpointManager::DECLARE_TS_MULTICAST_DELEGATE

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Public/CaptureManagerUnrealEndpointManager.h, строка 20 · prototype

```
UE::CaptureManager::FUnrealEndpointManager::DECLARE_TS_MULTICAST_DELEGATE(FEndpointsChanged)
```

[Одноимённые определения макроса](macros.md#macro-374)

<a id="sym-855583"></a>

## UE::CaptureManager::FUnrealEndpointManager::FUnrealEndpointManager

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Public/CaptureManagerUnrealEndpointManager.h, строка 22 · prototype

```
UE::CaptureManager::FUnrealEndpointManager::FUnrealEndpointManager()
```

[Разбор связанной реализации](symbols-0856.md#sym-855412)

<a id="sym-855584"></a>

## UE::CaptureManager::FUnrealEndpointManager::~FUnrealEndpointManager

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Public/CaptureManagerUnrealEndpointManager.h, строка 23 · prototype

```
UE::CaptureManager::FUnrealEndpointManager::~FUnrealEndpointManager()
```

[Разбор связанной реализации](symbols-0856.md#sym-855413)

<a id="sym-855585"></a>

## UE::CaptureManager::FUnrealEndpointManager::Start

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Public/CaptureManagerUnrealEndpointManager.h, строка 28 · prototype

```
void UE::CaptureManager::FUnrealEndpointManager::Start()
```

[Разбор связанной реализации](symbols-0856.md#sym-855414)

Комментарий исходника

```
@brief Start discovering endpoints.
```

<a id="sym-855586"></a>

## UE::CaptureManager::FUnrealEndpointManager::Stop

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Public/CaptureManagerUnrealEndpointManager.h, строка 33 · prototype

```
void UE::CaptureManager::FUnrealEndpointManager::Stop()
```

[Разбор связанной реализации](symbols-0856.md#sym-855415)

Комментарий исходника

```
@brief Stop discovering endpoints.
```

<a id="sym-855587"></a>

## UE::CaptureManager::FUnrealEndpointManager::WaitForEndpoint

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Public/CaptureManagerUnrealEndpointManager.h, строка 40 · prototype

```
TOptional<TWeakPtr<FUnrealEndpoint>> UE::CaptureManager::FUnrealEndpointManager::WaitForEndpoint(TFunction<bool (const FUnrealEndpoint &)> InPredicate,int32 InTimeoutMS)
```

[Разбор связанной реализации](symbols-0856.md#sym-855416)

Комментарий исходника

```
@brief Blocks until an endpoint matching the given predicate is discovered or the timeout (in milliseconds) is reached.

@returns An optional containing a weak pointer to the endpoint if it was discovered else the optional will be empty.
```

<a id="sym-855588"></a>

## UE::CaptureManager::FUnrealEndpointManager::FindEndpointByPredicate

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Public/CaptureManagerUnrealEndpointManager.h, строка 47 · prototype

```
TOptional<TWeakPtr<FUnrealEndpoint>> UE::CaptureManager::FUnrealEndpointManager::FindEndpointByPredicate(TFunction<bool (const FUnrealEndpoint &)> InPredicate)
```

[Разбор связанной реализации](symbols-0856.md#sym-855417)

Комментарий исходника

```
@brief Finds a discovered endpoint matching the given predicate.

@returns An optional containing a weak pointer to the endpoint if it is found else the optional will be empty.
```

<a id="sym-855589"></a>

## UE::CaptureManager::FUnrealEndpointManager::FindEndpointsByPredicate

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Public/CaptureManagerUnrealEndpointManager.h, строка 52 · prototype

```
TArray<TWeakPtr<FUnrealEndpoint>> UE::CaptureManager::FUnrealEndpointManager::FindEndpointsByPredicate(TFunction<bool (const FUnrealEndpoint &)> InPredicate)
```

[Разбор связанной реализации](symbols-0856.md#sym-855418)

Комментарий исходника

```
@returns A list of weak pointers to the discovered endpoints which match the predicate.
```

<a id="sym-855590"></a>

## UE::CaptureManager::FUnrealEndpointManager::GetEndpoints

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Public/CaptureManagerUnrealEndpointManager.h, строка 57 · prototype

```
TArray<TWeakPtr<FUnrealEndpoint>> UE::CaptureManager::FUnrealEndpointManager::GetEndpoints()
```

[Разбор связанной реализации](symbols-0856.md#sym-855419)

Комментарий исходника

```
@returns A list of weak pointers to the discovered endpoints.
```

<a id="sym-855591"></a>

## UE::CaptureManager::FUnrealEndpointManager::GetNumEndpoints

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Public/CaptureManagerUnrealEndpointManager.h, строка 62 · prototype

```
int32 UE::CaptureManager::FUnrealEndpointManager::GetNumEndpoints() const
```

[Разбор связанной реализации](symbols-0856.md#sym-855420)

Комментарий исходника

```
@returns The number of discovered endpoints
```

<a id="sym-855592"></a>

## UE::CaptureManager::FUnrealEndpointManager::EndpointsChanged

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Public/CaptureManagerUnrealEndpointManager.h, строка 67 · prototype

```
FEndpointsChanged & UE::CaptureManager::FUnrealEndpointManager::EndpointsChanged()
```

[Разбор связанной реализации](symbols-0856.md#sym-855421)

Комментарий исходника

```
@returns A delegate which fires whenever the discovered endpoints have changed.
```

<a id="sym-855593"></a>

## FCaptureManagerUnrealEndpointModule::StartupModule

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Public/CaptureManagerUnrealEndpointModule.h, строка 13 · prototype

```
void FCaptureManagerUnrealEndpointModule::StartupModule()
```

[Разбор связанной реализации](symbols-0856.md#sym-855437)

<a id="sym-855594"></a>

## FCaptureManagerUnrealEndpointModule::ShutdownModule

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Public/CaptureManagerUnrealEndpointModule.h, строка 14 · prototype

```
void FCaptureManagerUnrealEndpointModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0856.md#sym-855438)

<a id="sym-855595"></a>

## FCaptureManagerUnrealEndpointModule::GetEndpointManager

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Public/CaptureManagerUnrealEndpointModule.h, строка 16 · prototype

```
TSharedRef<UE::CaptureManager::FUnrealEndpointManager> FCaptureManagerUnrealEndpointModule::GetEndpointManager() const
```

[Разбор связанной реализации](symbols-0856.md#sym-855439)

<a id="sym-855596"></a>

## FCaptureManagerUnrealEndpointModule::GetEndpointManagerIfValid

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/Public/CaptureManagerUnrealEndpointModule.h, строка 17 · prototype

```
TOptional<TSharedRef<UE::CaptureManager::FUnrealEndpointManager>> FCaptureManagerUnrealEndpointModule::GetEndpointManagerIfValid() const
```

[Разбор связанной реализации](symbols-0856.md#sym-855440)

<a id="sym-855597"></a>

## IMPLEMENT_MODULE

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/ExampleLiveLinkDevices/Private/ExampleLiveLinkDevicesModule.cpp, строка 5 · prototype

```
IMPLEMENT_MODULE(FDefaultModuleImpl,ExampleLiveLinkDevices)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-855598"></a>

## UExampleNetworkIngestDevice::GetSettings

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/ExampleLiveLinkDevices/Private/NetworkIngest/ExampleNetworkIngestDevice.cpp, строка 7 · function

```
const UExampleNetworkIngestDeviceSettings * UExampleNetworkIngestDevice::GetSettings() const
```

AST · строки 7–10

```
9 Возвращает GetDeviceSettings<UExampleNetworkIngestDeviceSettings>()
```

<a id="sym-855599"></a>

## UExampleNetworkIngestDevice::GetSettingsClass

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/ExampleLiveLinkDevices/Private/NetworkIngest/ExampleNetworkIngestDevice.cpp, строка 12 · function

```
TSubclassOf<ULiveLinkDeviceSettings> UExampleNetworkIngestDevice::GetSettingsClass() const
```

Возвращает результат UExampleNetworkIngestDeviceSettings::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 12–15

```
14 Возвращает UExampleNetworkIngestDeviceSettings::StaticClass()
```

<a id="sym-855600"></a>

## UExampleNetworkIngestDevice::GetDisplayName

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/ExampleLiveLinkDevices/Private/NetworkIngest/ExampleNetworkIngestDevice.cpp, строка 17 · function

```
FText UExampleNetworkIngestDevice::GetDisplayName() const
```

AST · строки 17–20

```
19 Возвращает FText::FromString(GetSettings()->DisplayName)
```

<a id="sym-855601"></a>

## UExampleNetworkIngestDevice::GetDeviceHealth

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/ExampleLiveLinkDevices/Private/NetworkIngest/ExampleNetworkIngestDevice.cpp, строка 22 · function

```
EDeviceHealth UExampleNetworkIngestDevice::GetDeviceHealth() const
```

AST · строки 22–25

```
24 Возвращает EDeviceHealth::Nominal
```

<a id="sym-855602"></a>

## UExampleNetworkIngestDevice::GetHealthText

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/ExampleLiveLinkDevices/Private/NetworkIngest/ExampleNetworkIngestDevice.cpp, строка 27 · function

```
FText UExampleNetworkIngestDevice::GetHealthText() const
```

Возвращает результат FText::FromString с аргументами "Example Health". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает FText::FromString("Example Health")
```

<a id="sym-855603"></a>

## UExampleNetworkIngestDevice::OnDeviceAdded

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/ExampleLiveLinkDevices/Private/NetworkIngest/ExampleNetworkIngestDevice.cpp, строка 32 · function

```
void UExampleNetworkIngestDevice::OnDeviceAdded()
```

Передаёт управление Super::OnDeviceAdded без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 32–37

```
36 Вызывает Super::OnDeviceAdded()
```

<a id="sym-855604"></a>

## UExampleNetworkIngestDevice::OnDeviceRemoved

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/ExampleLiveLinkDevices/Private/NetworkIngest/ExampleNetworkIngestDevice.cpp, строка 39 · function

```
void UExampleNetworkIngestDevice::OnDeviceRemoved()
```

Передаёт управление Super::OnDeviceRemoved без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 39–48

```
47 Вызывает Super::OnDeviceRemoved()
```

<a id="sym-855605"></a>

## UExampleNetworkIngestDevice::OnSettingChanged

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/ExampleLiveLinkDevices/Private/NetworkIngest/ExampleNetworkIngestDevice.cpp, строка 50 · function

```
void UExampleNetworkIngestDevice::OnSettingChanged(const FPropertyChangedEvent & InPropertyChangedEvent)
```

Передаёт управление Super::OnSettingChanged с аргументами InPropertyChangedEvent. Сам вызов записан как отдельная инструкция.

AST · строки 50–55

```
54 Вызывает Super::OnSettingChanged(InPropertyChangedEvent)
```

<a id="sym-855606"></a>

## UExampleNetworkIngestDevice::GetFullTakePath

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/ExampleLiveLinkDevices/Private/NetworkIngest/ExampleNetworkIngestDevice.cpp, строка 57 · function

```
FString UExampleNetworkIngestDevice::GetFullTakePath(UE::CaptureManager::FTakeId InTakeId) const
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–63

```
62 Возвращает FString()
```

<a id="sym-855607"></a>

## UExampleNetworkIngestDevice::RunUpdateTakeList

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/ExampleLiveLinkDevices/Private/NetworkIngest/ExampleNetworkIngestDevice.cpp, строка 65 · function

```
void UExampleNetworkIngestDevice::RunUpdateTakeList(UIngestCapability_UpdateTakeListCallback * InCallback)
```

AST · строки 65–81

```
66 Пустое тело функции.
```

<a id="sym-855608"></a>

## UExampleNetworkIngestDevice::RunConvertAndUploadTake

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/ExampleLiveLinkDevices/Private/NetworkIngest/ExampleNetworkIngestDevice.cpp, строка 83 · function

```
void UExampleNetworkIngestDevice::RunConvertAndUploadTake(const UIngestCapability_ProcessHandle * InProcessHandle,const UIngestCapability_Options * InIngestOptions)
```

AST · строки 83–102

```
88 Объявляет — static constexpr uint32 NumberOfTasks = 3;
92 Объявляет — using namespace UE::CaptureManager;
93 Объявляет — TSharedPtr<FTaskProgress> TaskProgress = MakeShared<FTaskProgress> (NumberOfTasks, FTaskProgress::FProgressReporter::CreateLambda([this, InProcessHandle](double InProgress) { ExecuteProcessProgressReporter(InProcessHandle, InProgress); }));
101 Вызывает Super::IngestTake(InProcessHandle, InIngestOptions, MoveTemp(TaskProgress))
```

<a id="sym-855609"></a>

## UExampleNetworkIngestDevice::RunConvertAndUploadTake::__anond2638dfa0102

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/ExampleLiveLinkDevices/Private/NetworkIngest/ExampleNetworkIngestDevice.cpp, строка 95 · function

```
UExampleNetworkIngestDevice::RunConvertAndUploadTake::__anond2638dfa0102(double InProgress)
```

Лямбда AST · строки 95–97

```
94 Захват лямбды — [this, InProcessHandle]
96 Вызывает ExecuteProcessProgressReporter(InProcessHandle, InProgress)
```

<a id="sym-855610"></a>

## UExampleNetworkIngestDevice::CancelIngestProcess_Implementation

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/ExampleLiveLinkDevices/Private/NetworkIngest/ExampleNetworkIngestDevice.cpp, строка 104 · function

```
void UExampleNetworkIngestDevice::CancelIngestProcess_Implementation(const UIngestCapability_ProcessHandle * InProcessHandle)
```

AST · строки 104–109

```
108 Вызывает Super::CancelIngest(InProcessHandle->GetTakeId())
```

<a id="sym-855611"></a>

## UExampleNetworkIngestDevice::GetConnectionStatus_Implementation

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/ExampleLiveLinkDevices/Private/NetworkIngest/ExampleNetworkIngestDevice.cpp, строка 111 · function

```
ELiveLinkDeviceConnectionStatus UExampleNetworkIngestDevice::GetConnectionStatus_Implementation() const
```

AST · строки 111–116

```
115 Возвращает ELiveLinkDeviceConnectionStatus::Disconnected
```

<a id="sym-855612"></a>

## UExampleNetworkIngestDevice::GetHardwareId_Implementation

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/ExampleLiveLinkDevices/Private/NetworkIngest/ExampleNetworkIngestDevice.cpp, строка 118 · function

```
FString UExampleNetworkIngestDevice::GetHardwareId_Implementation() const
```

Возвращает результат TEXT с аргументами "Example Device ID". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 118–121

```
120 Возвращает TEXT("Example Device ID")
```

<a id="sym-855613"></a>

## UExampleNetworkIngestDevice::SetHardwareId_Implementation

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/ExampleLiveLinkDevices/Private/NetworkIngest/ExampleNetworkIngestDevice.cpp, строка 123 · function

```
bool UExampleNetworkIngestDevice::SetHardwareId_Implementation(const FString & HardwareID)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 123–126

```
125 Возвращает false
```

<a id="sym-855614"></a>

## UExampleNetworkIngestDevice::Connect_Implementation

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/ExampleLiveLinkDevices/Private/NetworkIngest/ExampleNetworkIngestDevice.cpp, строка 128 · function

```
bool UExampleNetworkIngestDevice::Connect_Implementation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 128–133

```
132 Возвращает true
```

<a id="sym-855615"></a>

## UExampleNetworkIngestDevice::Disconnect_Implementation

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/ExampleLiveLinkDevices/Private/NetworkIngest/ExampleNetworkIngestDevice.cpp, строка 135 · function

```
bool UExampleNetworkIngestDevice::Disconnect_Implementation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 135–140

```
139 Возвращает true
```

<a id="sym-855616"></a>

## UExampleNetworkIngestDevice::StartRecording_Implementation

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/ExampleLiveLinkDevices/Private/NetworkIngest/ExampleNetworkIngestDevice.cpp, строка 142 · function

```
bool UExampleNetworkIngestDevice::StartRecording_Implementation()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 142–154

```
153 Возвращает false
```

<a id="sym-855617"></a>

## UExampleNetworkIngestDevice::StopRecording_Implementation

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/ExampleLiveLinkDevices/Private/NetworkIngest/ExampleNetworkIngestDevice.cpp, строка 156 · function

```
bool UExampleNetworkIngestDevice::StopRecording_Implementation()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 156–161

```
160 Возвращает false
```

<a id="sym-855618"></a>

## UExampleNetworkIngestDevice::IsRecording_Implementation

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/ExampleLiveLinkDevices/Private/NetworkIngest/ExampleNetworkIngestDevice.cpp, строка 163 · function

```
bool UExampleNetworkIngestDevice::IsRecording_Implementation() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 163–168

```
167 Возвращает false
```

<a id="sym-855619"></a>

## UExampleNetworkIngestDeviceSettings::UExampleNetworkIngestDeviceSettings

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/ExampleLiveLinkDevices/Private/NetworkIngest/ExampleNetworkIngestDevice.h, строка 24 · function

```
UExampleNetworkIngestDeviceSettings::UExampleNetworkIngestDeviceSettings()
```

AST · строки 24–27

```
26 Записывает в DisplayName значение TEXT("Example Network Ingest Device")
```

<a id="sym-855620"></a>

## UExampleNetworkIngestDevice::GetSettings

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/ExampleLiveLinkDevices/Private/NetworkIngest/ExampleNetworkIngestDevice.h, строка 45 · prototype

```
const UExampleNetworkIngestDeviceSettings * UExampleNetworkIngestDevice::GetSettings() const
```

[Разбор связанной реализации](symbols-0856.md#sym-855598)

<a id="sym-855621"></a>

## UExampleNetworkIngestDevice::GetSettingsClass

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/ExampleLiveLinkDevices/Private/NetworkIngest/ExampleNetworkIngestDevice.h, строка 48 · prototype

```
TSubclassOf<ULiveLinkDeviceSettings> UExampleNetworkIngestDevice::GetSettingsClass() const
```

[Разбор связанной реализации](symbols-0856.md#sym-855599)

Комментарий исходника

```
~ Begin ULiveLinkDevice interface
```

<a id="sym-855622"></a>

## UExampleNetworkIngestDevice::GetDisplayName

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/ExampleLiveLinkDevices/Private/NetworkIngest/ExampleNetworkIngestDevice.h, строка 49 · prototype

```
FText UExampleNetworkIngestDevice::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0856.md#sym-855600)

<a id="sym-855623"></a>

## UExampleNetworkIngestDevice::GetDeviceHealth

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/ExampleLiveLinkDevices/Private/NetworkIngest/ExampleNetworkIngestDevice.h, строка 50 · prototype

```
EDeviceHealth UExampleNetworkIngestDevice::GetDeviceHealth() const
```

[Разбор связанной реализации](symbols-0856.md#sym-855601)

<a id="sym-855624"></a>

## UExampleNetworkIngestDevice::GetHealthText

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/ExampleLiveLinkDevices/Private/NetworkIngest/ExampleNetworkIngestDevice.h, строка 51 · prototype

```
FText UExampleNetworkIngestDevice::GetHealthText() const
```

[Разбор связанной реализации](symbols-0856.md#sym-855602)

<a id="sym-855625"></a>

## UExampleNetworkIngestDevice::OnDeviceAdded

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/ExampleLiveLinkDevices/Private/NetworkIngest/ExampleNetworkIngestDevice.h, строка 53 · prototype

```
void UExampleNetworkIngestDevice::OnDeviceAdded()
```

[Разбор связанной реализации](symbols-0856.md#sym-855603)

<a id="sym-855626"></a>

## UExampleNetworkIngestDevice::OnDeviceRemoved

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/ExampleLiveLinkDevices/Private/NetworkIngest/ExampleNetworkIngestDevice.h, строка 54 · prototype

```
void UExampleNetworkIngestDevice::OnDeviceRemoved()
```

[Разбор связанной реализации](symbols-0856.md#sym-855604)

<a id="sym-855627"></a>

## UExampleNetworkIngestDevice::OnSettingChanged

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/ExampleLiveLinkDevices/Private/NetworkIngest/ExampleNetworkIngestDevice.h, строка 55 · prototype

```
void UExampleNetworkIngestDevice::OnSettingChanged(const FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0856.md#sym-855605)

<a id="sym-855628"></a>

## UExampleNetworkIngestDevice::GetFullTakePath

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/ExampleLiveLinkDevices/Private/NetworkIngest/ExampleNetworkIngestDevice.h, строка 59 · prototype

```
FString UExampleNetworkIngestDevice::GetFullTakePath(UE::CaptureManager::FTakeId InTakeId) const
```

[Разбор связанной реализации](symbols-0856.md#sym-855606)

<a id="sym-855629"></a>

## UExampleNetworkIngestDevice::RunUpdateTakeList

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/ExampleLiveLinkDevices/Private/NetworkIngest/ExampleNetworkIngestDevice.h, строка 62 · prototype

```
void UExampleNetworkIngestDevice::RunUpdateTakeList(UIngestCapability_UpdateTakeListCallback * InCallback)
```

[Разбор связанной реализации](symbols-0856.md#sym-855607)

Комментарий исходника

```
~ Begin ULiveLinkDeviceCapability_Ingest interface
```

<a id="sym-855630"></a>

## UExampleNetworkIngestDevice::RunConvertAndUploadTake

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/ExampleLiveLinkDevices/Private/NetworkIngest/ExampleNetworkIngestDevice.h, строка 63 · prototype

```
void UExampleNetworkIngestDevice::RunConvertAndUploadTake(const UIngestCapability_ProcessHandle * InProcessHandle,const UIngestCapability_Options * InIngestOptions)
```

[Разбор связанной реализации](symbols-0856.md#sym-855608)

<a id="sym-855631"></a>

## UExampleNetworkIngestDevice::CancelIngestProcess_Implementation

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/ExampleLiveLinkDevices/Private/NetworkIngest/ExampleNetworkIngestDevice.h, строка 65 · prototype

```
void UExampleNetworkIngestDevice::CancelIngestProcess_Implementation(const UIngestCapability_ProcessHandle * InProcessHandle)
```

[Разбор связанной реализации](symbols-0856.md#sym-855610)

<a id="sym-855632"></a>

## UExampleNetworkIngestDevice::GetConnectionStatus_Implementation

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/ExampleLiveLinkDevices/Private/NetworkIngest/ExampleNetworkIngestDevice.h, строка 69 · prototype

```
ELiveLinkDeviceConnectionStatus UExampleNetworkIngestDevice::GetConnectionStatus_Implementation() const
```

[Разбор связанной реализации](symbols-0856.md#sym-855611)

Комментарий исходника

```
~ Begin ILiveLinkDeviceCapability_Connection interface
```

<a id="sym-855633"></a>

## UExampleNetworkIngestDevice::GetHardwareId_Implementation

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/ExampleLiveLinkDevices/Private/NetworkIngest/ExampleNetworkIngestDevice.h, строка 70 · prototype

```
FString UExampleNetworkIngestDevice::GetHardwareId_Implementation() const
```

[Разбор связанной реализации](symbols-0856.md#sym-855612)

<a id="sym-855634"></a>

## UExampleNetworkIngestDevice::SetHardwareId_Implementation

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/ExampleLiveLinkDevices/Private/NetworkIngest/ExampleNetworkIngestDevice.h, строка 71 · prototype

```
bool UExampleNetworkIngestDevice::SetHardwareId_Implementation(const FString & HardwareID)
```

[Разбор связанной реализации](symbols-0856.md#sym-855613)

<a id="sym-855635"></a>

## UExampleNetworkIngestDevice::Connect_Implementation

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/ExampleLiveLinkDevices/Private/NetworkIngest/ExampleNetworkIngestDevice.h, строка 72 · prototype

```
bool UExampleNetworkIngestDevice::Connect_Implementation()
```

[Разбор связанной реализации](symbols-0856.md#sym-855614)

<a id="sym-855636"></a>

## UExampleNetworkIngestDevice::Disconnect_Implementation

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/ExampleLiveLinkDevices/Private/NetworkIngest/ExampleNetworkIngestDevice.h, строка 73 · prototype

```
bool UExampleNetworkIngestDevice::Disconnect_Implementation()
```

[Разбор связанной реализации](symbols-0856.md#sym-855615)

<a id="sym-855637"></a>

## UExampleNetworkIngestDevice::StartRecording_Implementation

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/ExampleLiveLinkDevices/Private/NetworkIngest/ExampleNetworkIngestDevice.h, строка 77 · prototype

```
bool UExampleNetworkIngestDevice::StartRecording_Implementation()
```

[Разбор связанной реализации](symbols-0856.md#sym-855616)

Комментарий исходника

```
~ Begin ILiveLinkDeviceCapability_Recording interface
```

<a id="sym-855638"></a>

## UExampleNetworkIngestDevice::StopRecording_Implementation

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/ExampleLiveLinkDevices/Private/NetworkIngest/ExampleNetworkIngestDevice.h, строка 78 · prototype

```
bool UExampleNetworkIngestDevice::StopRecording_Implementation()
```

[Разбор связанной реализации](symbols-0856.md#sym-855617)

<a id="sym-855639"></a>

## UExampleNetworkIngestDevice::IsRecording_Implementation

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/ExampleLiveLinkDevices/Private/NetworkIngest/ExampleNetworkIngestDevice.h, строка 79 · prototype

```
bool UExampleNetworkIngestDevice::IsRecording_Implementation() const
```

[Разбор связанной реализации](symbols-0856.md#sym-855618)

<a id="sym-855640"></a>

## DEFINE_LOG_CATEGORY

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/IngestLiveLinkDevice/Private/BaseIngestLiveLinkDevice.cpp, строка 20 · prototype

```
DEFINE_LOG_CATEGORY(LogIngestLiveLinkDevice)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-855641"></a>

## UE::CaptureManager::Private::ResolveCommandArgs

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/IngestLiveLinkDevice/Private/BaseIngestLiveLinkDevice.cpp, строка 25 · function

```
FString UE::CaptureManager::Private::ResolveCommandArgs(const FStringView InDefaultArgs,const FString & InCustomArgs,const FString & InTokenNamespace)
```

AST · строки 25–50

```
27 Объявляет — FString CommandArgs = InCustomArgs.IsEmpty() ? FString(InDefaultArgs) : InCustomArgs;
29 Если (!GEngine)
31   Вызывает UE_LOGF(LogIngestLiveLinkDevice, Warning, "Cannot resolve encoder command tokens: GEngine is unavailable")
32   Возвращает CommandArgs
35 Объявляет — UNamingTokensEngineSubsystem* NamingTokensSubsystem = GEngine->GetEngineSubsystem<UNamingTokensEngineSubsystem>();
37 Если (!NamingTokensSubsystem)
39   Вызывает UE_LOGF(LogIngestLiveLinkDevice, Warning, "Cannot resolve encoder command tokens: NamingTokensSubsystem is unavailable")
40   Возвращает CommandArgs
43 Объявляет — FNamingTokenFilterArgs FilterArgs;
44 Вызывает FilterArgs.AdditionalNamespacesToInclude.Add(InTokenNamespace)
45 Записывает в FilterArgs.bNativeOnly значение true
47 Записывает в CommandArgs значение NamingTokensSubsystem->EvaluateTokenString(CommandArgs, FilterArgs).EvaluatedText.ToString()
49 Возвращает CommandArgs
```

<a id="sym-855642"></a>

## UE::CaptureManager::Private::ApplyThirdPartyEncoderSettings

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/IngestLiveLinkDevice/Private/BaseIngestLiveLinkDevice.cpp, строка 52 · function

```
void UE::CaptureManager::Private::ApplyThirdPartyEncoderSettings(const UCaptureManagerSettings * InSettings,FCaptureDataConverterParams & OutParams)
```

AST · строки 52–76

```
54 Если (!InSettings || !InSettings->bEnableThirdPartyEncoder || InSettings->ThirdPartyEncoder.FilePath.IsEmpty())
56   Завершает вызов без значения
59 Объявляет — const bool bThirdPartyEncoderIsAvailable = FPlatformProcess::ExecProcess(*InSettings->ThirdPartyEncoder.FilePath, TEXT("-version"), nullptr, nullptr, nullptr);
61 Если (bThirdPartyEncoderIsAvailable)
64   Если (const UCaptureManagerAudioEncoderTokens* AudioTokens = InSettings->GetAudioEncoderNamingTokens())
66     Объявляет — const FString CommandArgs = ResolveCommandArgs(UE::CaptureManager::EncoderDefaults::AudioCommandArgs, InSettings->CustomAudioCommandArguments, AudioTokens->GetNamespace());
67     Записывает в OutParams.AudioEncoderConfig значение FCaptureManagerEncoderConfig{InSettings->ThirdPartyEncoder.FilePath, CommandArgs}
70   Если (const UCaptureManagerVideoEncoderTokens* VideoTokens = InSettings->GetVideoEncoderNamingTokens())
72     Объявляет — const FString CommandArgs = ResolveCommandArgs(UE::CaptureManager::EncoderDefaults::VideoCommandArgs, InSettings->CustomVideoCommandArguments, VideoTokens->GetNamespace());
73     Записывает в OutParams.VideoEncoderConfig значение FCaptureManagerEncoderConfig{InSettings->ThirdPartyEncoder.FilePath, CommandArgs}
```

<a id="sym-855643"></a>

## UE::CaptureManager::Private::TryCleanUpWorkingDirectory

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/IngestLiveLinkDevice/Private/BaseIngestLiveLinkDevice.cpp, строка 78 · function

```
void UE::CaptureManager::Private::TryCleanUpWorkingDirectory(const FString & InWorkingDirectory)
```

AST · строки 78–122

```
80 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FBaseIngestDevice_CleanUpWorkingDirectory)
82 Объявляет — FString NormalizedFullPath = FPaths::ConvertRelativePathToFull(InWorkingDirectory);
83 Вызывает FPaths::NormalizeFilename(NormalizedFullPath)
88 Если (InWorkingDirectory.IsEmpty())
90   Вызывает UE_LOGF( LogIngestLiveLinkDevice, Error, "Refused to clean up the ingest working directory. The supplied path was an empty string, which could " "have resulted in the unintended removal of the current working directory: %ls", *NormalizedFullPath )
98   Завершает вызов без значения
101 Объявляет — const UCaptureManagerSettings* CaptureManagerSettings = GetDefault<UCaptureManagerSettings>();
102 Вызывает check(CaptureManagerSettings)
104 Если (CaptureManagerSettings->bShouldCleanWorkingDirectory)
106   Вызывает UE_LOGF(LogIngestLiveLinkDevice, Display, "Deleting directory: %ls", *NormalizedFullPath)
108   Объявляет — constexpr bool bRequireExists = false;
109   Объявляет — constexpr bool bIsRecursive = true;
110   Объявляет — const bool bIsDeleted = IFileManager::Get().DeleteDirectory(*NormalizedFullPath, bRequireExists, bIsRecursive);
112   Если (bIsDeleted)
114     Вызывает UE_LOGF(LogIngestLiveLinkDevice, Display, "Directory deleted: %ls", *NormalizedFullPath)
116   Иначе
118     Объявляет — const uint32 ErrorCode = FPlatformMisc::GetLastError();
119     Вызывает UE_LOGF(LogIngestLiveLinkDevice, Error, "Failed to delete directory (Error code: %u): %ls", ErrorCode, *NormalizedFullPath)
```

<a id="sym-855644"></a>

## UE::CaptureManager::Private::FScopedWorkingArea::FScopedWorkingArea

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/IngestLiveLinkDevice/Private/BaseIngestLiveLinkDevice.cpp, строка 128 · function

```
UE::CaptureManager::Private::FScopedWorkingArea::FScopedWorkingArea(FString InDirectoryPath)
```

AST · строки 128–131

```
128 Инициализирует — : DirectoryPath(MoveTemp(InDirectoryPath))
130 Пустое тело функции.
```

<a id="sym-855645"></a>

## UE::CaptureManager::Private::FScopedWorkingArea::~FScopedWorkingArea

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/IngestLiveLinkDevice/Private/BaseIngestLiveLinkDevice.cpp, строка 133 · function

```
UE::CaptureManager::Private::FScopedWorkingArea::~FScopedWorkingArea()
```

Передаёт управление TryCleanUpWorkingDirectory с аргументами DirectoryPath. Сам вызов записан как отдельная инструкция.

AST · строки 133–136

```
135 Вызывает TryCleanUpWorkingDirectory(DirectoryPath)
```

<a id="sym-855646"></a>

## UBaseIngestLiveLinkDevice::FImpl::FImpl

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/IngestLiveLinkDevice/Private/BaseIngestLiveLinkDevice.cpp, строка 148 · prototype

```
UBaseIngestLiveLinkDevice::FImpl::FImpl(UBaseIngestLiveLinkDevice * InOwner)
```

[Разбор связанной реализации](symbols-0856.md#sym-855651)

<a id="sym-855647"></a>

## UBaseIngestLiveLinkDevice::FImpl::IngestTake

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/IngestLiveLinkDevice/Private/BaseIngestLiveLinkDevice.cpp, строка 150 · prototype

```
void UBaseIngestLiveLinkDevice::FImpl::IngestTake(const UIngestCapability_ProcessHandle * InProcessHandle,const UIngestCapability_Options * InIngestOptions,TSharedPtr<UE::CaptureManager::FTaskProgress> InTaskProgress)
```

[Разбор связанной реализации](symbols-0856.md#sym-855653)

<a id="sym-855648"></a>

## UBaseIngestLiveLinkDevice::FImpl::CancelIngest

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/IngestLiveLinkDevice/Private/BaseIngestLiveLinkDevice.cpp, строка 153 · prototype

```
void UBaseIngestLiveLinkDevice::FImpl::CancelIngest(int32 InTakeId)
```

[Разбор связанной реализации](symbols-0856.md#sym-855657)

<a id="sym-855649"></a>

## UBaseIngestLiveLinkDevice::FImpl::OnDeviceRemoved

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/IngestLiveLinkDevice/Private/BaseIngestLiveLinkDevice.cpp, строка 154 · prototype

```
void UBaseIngestLiveLinkDevice::FImpl::OnDeviceRemoved(TArray<int32> TakeIdentifiers)
```

[Разбор связанной реализации](symbols-0856.md#sym-855652)

<a id="sym-855650"></a>

## UBaseIngestLiveLinkDevice::FImpl::RunConversion

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/IngestLiveLinkDevice/Private/BaseIngestLiveLinkDevice.cpp, строка 158 · prototype

```
FCaptureDataConverterResult<void> UBaseIngestLiveLinkDevice::FImpl::RunConversion(int32 InTakeId,TStrongObjectPtr<const UIngestCapability_Options> InIngestOptions,TSharedPtr<UE::CaptureManager::FTaskProgress> InTaskProgress,FCaptureDataConverterParams & InParams)
```

[Разбор связанной реализации](symbols-0856.md#sym-855659)

<a id="sym-855651"></a>

## UBaseIngestLiveLinkDevice::FImpl::FImpl

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/IngestLiveLinkDevice/Private/BaseIngestLiveLinkDevice.cpp, строка 183 · function

```
UBaseIngestLiveLinkDevice::FImpl::FImpl(UBaseIngestLiveLinkDevice * InOwner)
```

Границы Ctags · строки 183–186

```
185 Пустое тело функции.
```

<a id="sym-855652"></a>

## UBaseIngestLiveLinkDevice::FImpl::OnDeviceRemoved

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/IngestLiveLinkDevice/Private/BaseIngestLiveLinkDevice.cpp, строка 188 · function

```
void UBaseIngestLiveLinkDevice::FImpl::OnDeviceRemoved(TArray<int32> TakeIdentifiers)
```

Границы Ctags · строки 188–209

```
190 Перебор — for (const int32 TakeIdentifier : TakeIdentifiers)
192   Вызывает CancelIngest(TakeIdentifier)
195 Цикл с условием — while (true)
197   Объявляет — FScopeLock TakeUploadsRemoveLock(&Mutex);
198   Объявляет — int32 TakesInProgressCount = TakeUploads.Num();
199   Вызывает TakeUploadsRemoveLock.Unlock()
201   Если (TakesInProgressCount == 0)
203     Выходит из ближайшего цикла или switch — break;
205   Вызывает FPlatformProcess::Sleep(0.1f)
208 Вызывает TaskWaiter.WaitForAll()
```

<a id="sym-855653"></a>

## UBaseIngestLiveLinkDevice::FImpl::IngestTake

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/IngestLiveLinkDevice/Private/BaseIngestLiveLinkDevice.cpp, строка 211 · function

```
void UBaseIngestLiveLinkDevice::FImpl::IngestTake(const UIngestCapability_ProcessHandle * InProcessHandle,const UIngestCapability_Options * InIngestOptions,TSharedPtr<UE::CaptureManager::FTaskProgress> InTaskProgress)
```

Границы Ctags с фрагментами · строки 211–393

```
213 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FBaseIngestLiveLinkDevice_IngestTake)
215 Если (!TaskWaiter.CreateTask())
217   Вызывает Owner->ExecuteProcessFinishedReporter(InProcessHandle, MakeError(FIngestCapability_Error::InternalError, TEXT("Failed to create task waiter")))
218   Завершает вызов без значения
221 Операция — ON_SCOPE_EXIT { TaskWaiter.FinishTask(); }
226 Объявляет — TStrongObjectPtr<const UIngestCapability_Options> IngestOptions(InIngestOptions);
228 Объявляет — using namespace UE::CaptureManager;
229 Объявляет — using namespace UE::CaptureManager::Private;
231 Объявляет — int32 TakeId = InProcessHandle->GetTakeId();
232 Объявляет — FString TakeFullPath = Owner->GetFullTakePath(TakeId);
234 Если (TakeFullPath.IsEmpty())
236   Объявляет — FString Message = FString::Printf(TEXT("Failed to lookup take directory for take id %d"), TakeId);
237   Вызывает ensureMsgf(false, TEXT("%s"), *Message)
238   Вызывает Owner->ExecuteProcessFinishedReporter(InProcessHandle, MakeError(FIngestCapability_Error::InvalidArgument, MoveTemp(Message)))
239   Завершает вызов без значения
242 Объявляет — TOptional<FTakeMetadata> MaybeTakeMetadata = Owner->GetTakeMetadata(TakeId);
243 Если (!MaybeTakeMetadata.IsSet())
245   Объявляет — FString Message = FString::Printf(TEXT("Failed to lookup take metadata for take id %d (TakePath=%s)"), TakeId, *TakeFullPath);
246   Вызывает UE_LOGF(LogIngestLiveLinkDevice, Error, "%ls", *Message)
247   Вызывает Owner->ExecuteProcessFinishedReporter(InProcessHandle, MakeError(FIngestCapability_Error::InvalidArgument, MoveTemp(Message)))
248   Завершает вызов без значения
251 Объявляет — FTakeMetadata TakeMetadata = MoveTemp(MaybeTakeMetadata.GetValue());
253 Объявляет — FString TakeName = TakeMetadata.Slate + TEXT("_") + FString::FromInt(TakeMetadata.TakeNumber);
255 Объявляет — const FString TakeConversionDirectory = IngestOptions->WorkingDirectory;
257 Объявляет — FGuid TakeUploadId = FGuid::NewGuid();
259 Объявляет — FCaptureDataConverterParams Params;
260 Записывает в Params.TakeName значение TakeName
261 Записывает в Params.TakeMetadata значение TakeMetadata
262 Записывает в Params.TakeOriginDirectory значение MoveTemp(TakeFullPath)
263 Записывает в Params.TakeOutputDirectory значение FPaths::Combine(TakeConversionDirectory, TakeName + TEXT("_") + TakeUploadId.ToString())
265 Объявляет — FCaptureDataConverterResult<void> Result = RunConversion(TakeId, IngestOptions, InTaskProgress, Params);
268 Объявляет — FScopeLock ConvertersRemoveLock(&Mutex);
269 Вызывает Converters.Remove(TakeId)
273 Объявляет — TSharedRef<FScopedWorkingArea> ScopedWorkingArea = MakeShared<FScopedWorkingArea>(Params.TakeOutputDirectory);
275 Если (Result.HasValue())
277   Если (IngestOptions->UploadHostName.IsEmpty())
279     Объявляет — FString Message = TEXT("The upload endpoint was not specified (it was an empty string), try setting a default in the hub settings");
280     Вызывает Owner->ExecuteProcessFinishedReporter(InProcessHandle, MakeError(FIngestCapability_Error::UnrealEndpointNotFound, MoveTemp(Message)))
281     Завершает вызов без значения
284   Объявляет — TSharedRef<FUnrealEndpointManager> UnrealEndpointManager = FModuleManager::LoadModuleChecked<FCaptureManagerUnrealEndpointModule>("CaptureManagerUnrealEndpoint").GetEndpointManager();
286   Объявляет — TOptional<TWeakPtr<FUnrealEndpoint>> WeakUnrealEndpoint = UnrealEndpointManager->FindEndpointByPredicate( [&IngestOptions](const FUnrealEndpoint& InEndpoint) { return InEndpoint.GetInfo().HostName == IngestOptions->UploadHostName; } );
294   Если (!WeakUnrealEndpoint)
296     Объявляет — FString Message = FString::Printf( TEXT("Upload failed because the requested endpoint was not found (check the ingest server is running in UE): %s"), *IngestOptions->UploadHostName );
300     Вызывает Owner->ExecuteProcessFinishedReporter(InProcessHandle, MakeError(FIngestCapability_Error::UnrealEndpointNotFound, MoveTemp(Message)))
301     Завершает вызов без значения
304   Объявляет — TSharedPtr<FUnrealEndpoint> UnrealEndpoint = WeakUnrealEndpoint->Pin();
307   Если (!UnrealEndpoint)
309     Объявляет — FString Message = FString::Printf(TEXT("Upload failed because the requested endpoint has expired: %s"), *IngestOptions->UploadHostName);
310     Вызывает Owner->ExecuteProcessFinishedReporter(InProcessHandle, MakeError(FIngestCapability_Error::UnrealEndpointNotFound, MoveTemp(Message)))
311     Завершает вызов без значения
317   Вызывает UnrealEndpoint->StartConnection()
321   Вызывает check(!IsInGameThread())
322   Объявляет — const bool bIsConnected = UnrealEndpoint->WaitForConnectionState(FUnrealEndpoint::EConnectionState::Connected, 3'000);
324   Если (!bIsConnected)
326     Объявляет — FString EndpointInfoString = UnrealEndpointInfoToString(UnrealEndpoint->GetInfo());
327     Объявляет — FString Message = FString::Printf(TEXT("Upload failed because we timed out connecting to the endpoint: %s"), *EndpointInfoString);
328     Вызывает Owner->ExecuteProcessFinishedReporter(InProcessHandle, MakeError(FIngestCapability_Error::UnrealEndpointConnectionTimedOut, MoveTemp(Message)))
329     Завершает вызов без значения
332   Объявляет — TUniquePtr<FTakeUploadTask> TakeUploadTask = MakeUnique<FTakeUploadTask>( TakeUploadId, Owner->GetDeviceId(), Owner->GetDisplayName().ToString(), Params.TakeOutputDirectory, TakeMetadata );
340   Вызывает TakeUploadTask->Progressed().BindLambda( // We need to keep a link back to the task progress object, as the upload task refers to it internally [TaskProgress = InTaskProgress, UploadTask = InTaskProgress->StartTask()](const double InProgressed) mutable { UploadTask.Update(InProgressed); } )
348   Вызывает TakeUploadTask->Complete().BindLambda( // We need to keep the Impl alive until the task is complete, as we need to use it [Impl = SharedThis(this), ProcessHandle = InProcessHandle, TakeOutputDirectory = Params.TakeOutputDirectory, ScopedWorkingArea = ScopedWorkingArea](const FString& InMessage, const int32 InStatusCode) { FScopeLock TakeUploadsRemoveLock(&Impl->Mutex); Impl->TakeUploads.Remove(ProcessHandle->GetTakeId()); TakeUploadsRemoveLock.Unlock(); if (InStatusCode != 0 || !InMessage.IsEmpty()) { TValueOrError<void, FIngestCapability_Error> Err = MakeError(FIngestCapability_Error::UnrealEndpointUploadError, InMessage); Impl->Owner->ExecuteProcessFinishedReporter(ProcessHandle, MoveTemp(Err)); return; } Impl->Owner->ExecuteProcessFinishedReporter(ProcessHandle, MakeValue<>()); } )
367   Объявляет — FGuid TaskID = TakeUploadTask->GetTaskID();
368   Объявляет — const bool bAddOk = UnrealEndpoint->AddTakeUploadTask(MoveTemp(TakeUploadTask));
370   Если (bAddOk)
373     Объявляет — FTakeUploadInfo TakeUploadInfo;
374     Записывает в TakeUploadInfo.TaskId значение MoveTemp(TaskID)
375     Записывает в TakeUploadInfo.EndpointID значение UnrealEndpoint->GetInfo().EndpointID
377     Объявляет — FScopeLock TakeUploadsEmplaceLock(&Mutex);
378     Вызывает TakeUploads.Emplace(InProcessHandle->GetTakeId(), MoveTemp(TakeUploadInfo))
380   Иначе
382     Объявляет — FString Message = FString::Printf(TEXT("Failed to add upload task: %s"), *TaskID.ToString());
383     Вызывает Owner->ExecuteProcessFinishedReporter(InProcessHandle, MakeError(FIngestCapability_Error::InternalError, MoveTemp(Message)))
386 Иначе
388   Объявляет — FCaptureDataConverterError Error = Result.StealError();
390   Объявляет — FText Message = FText::Join(FText::FromString(TEXT("\n\r")), Error.GetErrors());
391   Вызывает Owner->ExecuteProcessFinishedReporter(InProcessHandle, MakeError(FIngestCapability_Error::ConversionError, Message.ToString()))
```

<a id="sym-855654"></a>

## UBaseIngestLiveLinkDevice::FImpl::IngestTake::__anondcf691050102

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/IngestLiveLinkDevice/Private/BaseIngestLiveLinkDevice.cpp, строка 288 · function

```
UBaseIngestLiveLinkDevice::FImpl::IngestTake::__anondcf691050102(const FUnrealEndpoint& InEndpoint)
```

Лямбда AST · строки 288–290

```
287 Захват лямбды — [&IngestOptions]
289 Возвращает InEndpoint.GetInfo().HostName == IngestOptions->UploadHostName
```

<a id="sym-855655"></a>

## UBaseIngestLiveLinkDevice::FImpl::IngestTake::__anondcf691050202

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/IngestLiveLinkDevice/Private/BaseIngestLiveLinkDevice.cpp, строка 343 · function

```
UBaseIngestLiveLinkDevice::FImpl::IngestTake::__anondcf691050202(const double InProgressed)
```

Лямбда AST · строки 343–345

```
342 Захват лямбды — [TaskProgress = InTaskProgress, UploadTask = InTaskProgress->StartTask()]
344 Вызывает UploadTask.Update(InProgressed)
```

<a id="sym-855656"></a>

## UBaseIngestLiveLinkDevice::FImpl::IngestTake::__anondcf691050302

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/IngestLiveLinkDevice/Private/BaseIngestLiveLinkDevice.cpp, строка 351 · function

```
UBaseIngestLiveLinkDevice::FImpl::IngestTake::__anondcf691050302(const FString& InMessage, const int32 InStatusCode)
```

Лямбда AST · строки 351–364

```
350 Захват лямбды — [Impl = SharedThis(this), ProcessHandle = InProcessHandle, TakeOutputDirectory = Params.TakeOutputDirectory, ScopedWorkingArea = ScopedWorkingArea]
352 Объявляет — FScopeLock TakeUploadsRemoveLock(&Impl->Mutex);
353 Вызывает Impl->TakeUploads.Remove(ProcessHandle->GetTakeId())
354 Вызывает TakeUploadsRemoveLock.Unlock()
356 Если (InStatusCode != 0 || !InMessage.IsEmpty())
358   Объявляет — TValueOrError<void, FIngestCapability_Error> Err = MakeError(FIngestCapability_Error::UnrealEndpointUploadError, InMessage);
359   Вызывает Impl->Owner->ExecuteProcessFinishedReporter(ProcessHandle, MoveTemp(Err))
360   Завершает вызов без значения
363 Вызывает Impl->Owner->ExecuteProcessFinishedReporter(ProcessHandle, MakeValue<>())
```

<a id="sym-855657"></a>

## UBaseIngestLiveLinkDevice::FImpl::CancelIngest

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/IngestLiveLinkDevice/Private/BaseIngestLiveLinkDevice.cpp, строка 395 · function

```
void UBaseIngestLiveLinkDevice::FImpl::CancelIngest(int32 InTakeId)
```

Границы Ctags · строки 395–430

```
397 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FBaseIngestLiveLinkDevice_CancelIngest)
399 Объявляет — using namespace UE::CaptureManager;
401 Объявляет — FScopeLock ScopeLock(&Mutex);
403 Если (TSharedRef<FCaptureDataConverter>* Converter = Converters.Find(InTakeId))
405   Вызывает (*Converter)->Cancel()
408 Объявляет — const FTakeUploadInfo* TakeUploadInfo = TakeUploads.Find(InTakeId);
410 Если (TakeUploadInfo)
413   Объявляет — TSharedRef<FUnrealEndpointManager> UnrealEndpointManager = FModuleManager::LoadModuleChecked<FCaptureManagerUnrealEndpointModule>("CaptureManagerUnrealEndpoint").GetEndpointManager();
415   Объявляет — TOptional<TWeakPtr<FUnrealEndpoint>> WeakUnrealEndpoint = UnrealEndpointManager->FindEndpointByPredicate( [TakeUploadInfo](const FUnrealEndpoint& InEndpoint) -> bool { return InEndpoint.GetInfo().EndpointID == TakeUploadInfo->EndpointID; } );
422   Если (WeakUnrealEndpoint)
424     Если (const TSharedPtr<FUnrealEndpoint> UnrealEndpoint = WeakUnrealEndpoint->Pin())
426       Вызывает UnrealEndpoint->CancelTakeUploadTask(TakeUploadInfo->TaskId)
```

<a id="sym-855658"></a>

## UBaseIngestLiveLinkDevice::FImpl::CancelIngest::__anondcf691050402

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/IngestLiveLinkDevice/Private/BaseIngestLiveLinkDevice.cpp, строка 417 · function

```
bool UBaseIngestLiveLinkDevice::FImpl::CancelIngest::__anondcf691050402(const FUnrealEndpoint& InEndpoint)
```

Лямбда AST · строки 417–419

```
416 Захват лямбды — [TakeUploadInfo]
418 Возвращает InEndpoint.GetInfo().EndpointID == TakeUploadInfo->EndpointID
```

<a id="sym-855659"></a>

## UBaseIngestLiveLinkDevice::FImpl::RunConversion

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/IngestLiveLinkDevice/Private/BaseIngestLiveLinkDevice.cpp, строка 432 · function

```
FCaptureDataConverterResult<void> UBaseIngestLiveLinkDevice::FImpl::RunConversion(int32 InTakeId,TStrongObjectPtr<const UIngestCapability_Options> InIngestOptions,TSharedPtr<UE::CaptureManager::FTaskProgress> InTaskProgress,FCaptureDataConverterParams & InParams)
```

Границы Ctags · строки 432–485

```
437 Объявляет — using namespace UE::CaptureManager;
439 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FBaseIngestLiveLinkDevice_RunConversion)
441 Объявляет — FTaskProgress::FTask ConvertTask = InTaskProgress->StartTask();
443 Объявляет — FCaptureConvertVideoOutputParams VideoParams;
444 Записывает в VideoParams.Format значение InIngestOptions->Video.Format
445 Записывает в VideoParams.ImageFileName значение InIngestOptions->Video.FileNamePrefix
446 Записывает в VideoParams.OutputPixelFormat значение ToMediaPixelFormat(InIngestOptions->Video.PixelFormat)
447 Записывает в VideoParams.Rotation значение ToMediaOrientation(InIngestOptions->Video.Rotation)
449 Записывает в InParams.VideoOutputParams значение MoveTemp(VideoParams)
451 Объявляет — FCaptureConvertAudioOutputParams AudioParams;
452 Записывает в AudioParams.Format значение InIngestOptions->Audio.Format
453 Записывает в AudioParams.AudioFileName значение InIngestOptions->Audio.FileNamePrefix
455 Записывает в InParams.AudioOutputParams значение MoveTemp(AudioParams)
457 Объявляет — FCaptureConvertDepthOutputParams DepthParams;
458 Записывает в DepthParams.ImageFileName значение TEXT("depth")
459 Записывает в DepthParams.Rotation значение ToMediaOrientation(InIngestOptions->Video.Rotation)
461 Записывает в InParams.DepthOutputParams значение MoveTemp(DepthParams)
463 Объявляет — FCaptureConvertCalibrationOutputParams CalibrationParams;
464 Записывает в CalibrationParams.FileName значение TEXT("calibration")
466 Записывает в InParams.CalibrationOutputParams значение MoveTemp(CalibrationParams)
468 Если (const UCaptureManagerSettings* CaptureManagerSettings = GetDefault<UCaptureManagerSettings>())
470   Вызывает Private::ApplyThirdPartyEncoderSettings(CaptureManagerSettings, InParams)
473 Объявляет — FCaptureDataConverter::FProgressReporter ProgressReporter = FCaptureDataConverter::FProgressReporter::CreateLambda([ConvertTask](const double InProgress) mutable { ConvertTask.Update(InProgress); });
479 Объявляет — FScopeLock ScopeLock(&Mutex);
480 Объявляет — TSharedRef<FCaptureDataConverter> Converter = Converters.FindOrAdd(InTakeId, MakeShared<FCaptureDataConverter>());
481 Вызывает ScopeLock.Unlock()
484 Возвращает Converter->Run(InParams, MoveTemp(ProgressReporter))
```

<a id="sym-855660"></a>

## UBaseIngestLiveLinkDevice::FImpl::RunConversion::__anondcf691050502

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/IngestLiveLinkDevice/Private/BaseIngestLiveLinkDevice.cpp, строка 475 · function

```
UBaseIngestLiveLinkDevice::FImpl::RunConversion::__anondcf691050502(const double InProgress)
```

Лямбда AST · строки 475–477

```
474 Захват лямбды — [ConvertTask]
476 Вызывает ConvertTask.Update(InProgress)
```

<a id="sym-855661"></a>

## UBaseIngestLiveLinkDevice::OnDeviceAdded

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/IngestLiveLinkDevice/Private/BaseIngestLiveLinkDevice.cpp, строка 487 · function

```
void UBaseIngestLiveLinkDevice::OnDeviceAdded()
```

AST · строки 487–490

```
489 Записывает в Impl значение MakeShared<FImpl>(this)
```

<a id="sym-855662"></a>

## UBaseIngestLiveLinkDevice::OnDeviceRemoved

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/IngestLiveLinkDevice/Private/BaseIngestLiveLinkDevice.cpp, строка 492 · function

```
void UBaseIngestLiveLinkDevice::OnDeviceRemoved()
```

AST · строки 492–501

```
494 Вызывает Execute_RequestAbortUpdateTakeList(this)
496 Вызывает Impl->OnDeviceRemoved(Execute_GetTakeIdentifiers(this))
498 Вызывает RemoveAllTakes()
500 Вызывает Super::OnDeviceRemoved()
```

<a id="sym-855663"></a>

## UBaseIngestLiveLinkDevice::IngestTake

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/IngestLiveLinkDevice/Private/BaseIngestLiveLinkDevice.cpp, строка 503 · function

```
void UBaseIngestLiveLinkDevice::IngestTake(const UIngestCapability_ProcessHandle * InProcessHandle,const UIngestCapability_Options * InIngestOptions,TSharedPtr<UE::CaptureManager::FTaskProgress> InTaskProgress)
```

AST · строки 503–508

```
507 Вызывает Impl->IngestTake(InProcessHandle, InIngestOptions, MoveTemp(InTaskProgress))
```

<a id="sym-855664"></a>

## UBaseIngestLiveLinkDevice::RunDownloadTake

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/IngestLiveLinkDevice/Private/BaseIngestLiveLinkDevice.cpp, строка 510 · function

```
void UBaseIngestLiveLinkDevice::RunDownloadTake(const UIngestCapability_ProcessHandle * InProcessHandle,const UIngestCapability_Options * InIngestOptions)
```

AST · строки 510–515

```
513 Вызывает ExecuteProcessProgressReporter(InProcessHandle, 1.f)
514 Вызывает ExecuteProcessFinishedReporter(InProcessHandle, MakeValue())
```

<a id="sym-855665"></a>

## UBaseIngestLiveLinkDevice::CancelIngest

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/IngestLiveLinkDevice/Private/BaseIngestLiveLinkDevice.cpp, строка 517 · function

```
void UBaseIngestLiveLinkDevice::CancelIngest(int32 InTakeId)
```

Передаёт управление Impl->CancelIngest с аргументами InTakeId. Сам вызов записан как отдельная инструкция.

AST · строки 517–520

```
519 Вызывает Impl->CancelIngest(InTakeId)
```

<a id="sym-855666"></a>

## UBaseIngestLiveLinkDevice::CancelIngestProcess_Implementation

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/IngestLiveLinkDevice/Private/BaseIngestLiveLinkDevice.cpp, строка 522 · function

```
void UBaseIngestLiveLinkDevice::CancelIngestProcess_Implementation(const UIngestCapability_ProcessHandle * InProcessHandle)
```

AST · строки 522–525

```
524 Вызывает Impl->CancelIngest(InProcessHandle->GetTakeId())
```

<a id="sym-855667"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/IngestLiveLinkDevice/Private/Utils/IngestLiveLinkDeviceLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogIngestLiveLinkDevice,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-855668"></a>

## UE::CaptureManager::ErrorOriginToString

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/IngestLiveLinkDevice/Private/Utils/IngestLiveLinkDeviceUtils.cpp, строка 8 · function

```
FString UE::CaptureManager::ErrorOriginToString(FTakeMetadataParserError::EOrigin InOrigin)
```

AST · строки 8–20

```
10 Выбор ветви — switch (InOrigin)
12   Ветка FTakeMetadataParserError::Reader
13     Возвращает TEXT("Reader")
14   Ветка FTakeMetadataParserError::Validator
15     Возвращает TEXT("Validator")
16   Ветка FTakeMetadataParserError::Parser
17   Ветка default
18     Возвращает TEXT("Parser")
```

<a id="sym-855669"></a>

## UBaseIngestLiveLinkDevice::OnDeviceAdded

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/IngestLiveLinkDevice/Public/BaseIngestLiveLinkDevice.h, строка 31 · prototype

```
void UBaseIngestLiveLinkDevice::OnDeviceAdded()
```

[Разбор связанной реализации](symbols-0856.md#sym-855661)

Комментарий исходника

```
Inherited function from the ULiveLinkDevice that is called when device is added
@note Users are required to invoke this function if it is inherited in the users code.
```

<a id="sym-855670"></a>

## UBaseIngestLiveLinkDevice::OnDeviceRemoved

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/IngestLiveLinkDevice/Public/BaseIngestLiveLinkDevice.h, строка 37 · prototype

```
void UBaseIngestLiveLinkDevice::OnDeviceRemoved()
```

[Разбор связанной реализации](symbols-0856.md#sym-855662)

Комментарий исходника

```
Inherited function from the ULiveLinkDevice that is called when device is removed
@note Users are required to invoke this function if it is inherited in the users code.
```

<a id="sym-855671"></a>

## UBaseIngestLiveLinkDevice::IngestTake

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/IngestLiveLinkDevice/Public/BaseIngestLiveLinkDevice.h, строка 49 · prototype

```
void UBaseIngestLiveLinkDevice::IngestTake(const UIngestCapability_ProcessHandle * InProcessHandle,const UIngestCapability_Options * InIngestOptions,TSharedPtr<UE::CaptureManager::FTaskProgress> InTaskProgress)
```

[Разбор связанной реализации](symbols-0856.md#sym-855663)

Комментарий исходника

```
Function implements the default behavior for conversion and upload to the UE of the take data
@params ProcessHandle Pointer to the process handle created for this process
@params IngestOptions Ingest options used for conversion process
@params TaskProgress Helper class that accumulates progress and reports the progress to the user
```

<a id="sym-855672"></a>

## UBaseIngestLiveLinkDevice::GetFullTakePath

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/IngestLiveLinkDevice/Public/BaseIngestLiveLinkDevice.h, строка 56 · prototype

```
FString UBaseIngestLiveLinkDevice::GetFullTakePath(UE::CaptureManager::FTakeId InTakeId) const
```

Явное объявление · строки 56–56

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-855673"></a>

## UBaseIngestLiveLinkDevice::RunDownloadTake

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/IngestLiveLinkDevice/Public/BaseIngestLiveLinkDevice.h, строка 66 · prototype

```
void UBaseIngestLiveLinkDevice::RunDownloadTake(const UIngestCapability_ProcessHandle * InProcessHandle,const UIngestCapability_Options * InIngestOptions)
```

[Разбор связанной реализации](symbols-0856.md#sym-855664)

Комментарий исходника

```
Inherited function from the ILiveLinkDeviceCapability_Ingest. The function is required to be implemented.
@note In it's implementation, user may choose to call IngestTake function or to implement custom download step
@params ProcessHandle Pointer to the process handle created for this process
@params IngestOptions Ingest options used for conversion process
```

<a id="sym-855674"></a>

## UBaseIngestLiveLinkDevice::RunConvertAndUploadTake

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/IngestLiveLinkDevice/Public/BaseIngestLiveLinkDevice.h, строка 74 · prototype

```
void UBaseIngestLiveLinkDevice::RunConvertAndUploadTake(const UIngestCapability_ProcessHandle * InProcessHandle,const UIngestCapability_Options * InIngestOptions)
```

Комментарий исходника

```
Inherited function from the ILiveLinkDeviceCapability_Ingest. The function is required to be implemented.
@note In it's implementation, user may choose to call IngestTake function or to implement custom conversion and upload step
@params ProcessHandle Pointer to the process handle created for this process
@params IngestOptions Ingest options used for conversion process
```

<a id="sym-855675"></a>

## UBaseIngestLiveLinkDevice::RunUpdateTakeList

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/IngestLiveLinkDevice/Public/BaseIngestLiveLinkDevice.h, строка 81 · prototype

```
void UBaseIngestLiveLinkDevice::RunUpdateTakeList(UIngestCapability_UpdateTakeListCallback * InCallback)
```

Комментарий исходника

```
Inherited function from the ILiveLinkDeviceCapability_Ingest. The function is required to be implemented.
@note Runs update take list in the current thread
@param Callback to be run
```

<a id="sym-855676"></a>

## UBaseIngestLiveLinkDevice::CancelIngest

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/IngestLiveLinkDevice/Public/BaseIngestLiveLinkDevice.h, строка 90 · prototype

```
void UBaseIngestLiveLinkDevice::CancelIngest(int32 InTakeId)
```

[Разбор связанной реализации](symbols-0856.md#sym-855665)

Комментарий исходника

```
Inherited function from the ILiveLinkDeviceCapability_Ingest. The function is required to be implemented.
@note In it's default implementation, it will abort the default ingest process.
@params TakeId Take identifier
```

<a id="sym-855677"></a>

## UBaseIngestLiveLinkDevice::CancelIngestProcess_Implementation

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/IngestLiveLinkDevice/Public/BaseIngestLiveLinkDevice.h, строка 95 · prototype

```
void UBaseIngestLiveLinkDevice::CancelIngestProcess_Implementation(const UIngestCapability_ProcessHandle * InProcessHandle)
```

[Разбор связанной реализации](symbols-0856.md#sym-855666)

<a id="sym-855678"></a>

## UE::CaptureManager::ErrorOriginToString

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/IngestLiveLinkDevice/Public/Utils/IngestLiveLinkDeviceUtils.h, строка 10 · prototype

```
FString UE::CaptureManager::ErrorOriginToString(FTakeMetadataParserError::EOrigin InOrigin)
```

[Разбор связанной реализации](symbols-0856.md#sym-855668)

<a id="sym-855679"></a>

## UE::CaptureManager::GetNumberOfProcessTasks

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Private/Ingest/IngestCapability_ProcessHandle.cpp, строка 9 · function

```
int32 UE::CaptureManager::GetNumberOfProcessTasks(EIngestCapability_ProcessConfig InProcessConfig)
```

AST · строки 9–22

```
11 Выбор ветви — switch (InProcessConfig)
13   Ветка EIngestCapability_ProcessConfig::Ingest
14     Возвращает 2
15   Ветка EIngestCapability_ProcessConfig::Download
16     Возвращает 1
17   Ветка EIngestCapability_ProcessConfig::None
18   Ветка default
19     Вызывает check(false)
20     Возвращает 0
```

<a id="sym-855680"></a>

## FIngestCapability_Error::FIngestCapability_Error

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Private/Ingest/IngestCapability_ProcessHandle.cpp, строка 25 · function

```
FIngestCapability_Error::FIngestCapability_Error(ECode InCode,FString InMessage)
```

AST · строки 25–29

```
26 Инициализирует — : Code(InCode) , Message(MoveTemp(InMessage))
28 Пустое тело функции.
```

<a id="sym-855681"></a>

## FIngestCapability_Error::GetCode

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Private/Ingest/IngestCapability_ProcessHandle.cpp, строка 31 · function

```
FIngestCapability_Error::ECode FIngestCapability_Error::GetCode() const
```

AST · строки 31–34

```
33 Возвращает Code
```

<a id="sym-855682"></a>

## FIngestCapability_Error::GetMessage

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Private/Ingest/IngestCapability_ProcessHandle.cpp, строка 36 · function

```
const FString & FIngestCapability_Error::GetMessage() const
```

Границы Ctags · строки 36–39

```
38 Возвращает Message
```

<a id="sym-855683"></a>

## FIngestCapability_ProcessContext::FIngestCapability_ProcessContext

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Private/Ingest/IngestCapability_ProcessHandle.cpp, строка 41 · function

```
FIngestCapability_ProcessContext::FIngestCapability_ProcessContext(int32 InTakeId,EIngestCapability_ProcessConfig InProcessConfig,ILiveLinkDeviceCapability_Ingest * InOwner,FPrivateToken)
```

AST · строки 41–51

```
46 Записывает в TakeId значение InTakeId
47 Записывает в ProcessConfig значение InProcessConfig
48 Записывает в Owner значение InOwner
50 Записывает в NumberOfSteps значение UE::CaptureManager::GetNumberOfProcessTasks(ProcessConfig)
```

<a id="sym-855684"></a>

## FIngestCapability_ProcessContext::IsDone

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Private/Ingest/IngestCapability_ProcessHandle.cpp, строка 53 · function

```
bool FIngestCapability_ProcessContext::IsDone() const
```

Результат определяет оператор == для левого операнда ProcessConfig и правого операнда EIngestCapability_ProcessConfig::None.

AST · строки 53–56

```
55 Возвращает ProcessConfig == EIngestCapability_ProcessConfig::None
```

<a id="sym-855685"></a>

## UIngestCapability_ProcessHandle::UIngestCapability_ProcessHandle

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Private/Ingest/IngestCapability_ProcessHandle.cpp, строка 58 · function

```
UIngestCapability_ProcessHandle::UIngestCapability_ProcessHandle()
```

AST · строки 58–61

```
59 Инициализирует — : Context(nullptr)
60 Пустое тело функции.
```

<a id="sym-855686"></a>

## UIngestCapability_ProcessHandle::Initialize

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Private/Ingest/IngestCapability_ProcessHandle.cpp, строка 63 · function

```
void UIngestCapability_ProcessHandle::Initialize(TUniquePtr<FIngestCapability_ProcessContext> InContext)
```

AST · строки 63–66

```
65 Записывает в Context значение MoveTemp(InContext)
```

<a id="sym-855687"></a>

## UIngestCapability_ProcessHandle::GetTakeId

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Private/Ingest/IngestCapability_ProcessHandle.cpp, строка 68 · function

```
int32 UIngestCapability_ProcessHandle::GetTakeId() const
```

AST · строки 68–73

```
70 Вызывает check(Context)
72 Возвращает Context->TakeId
```

<a id="sym-855688"></a>

## UIngestCapability_ProcessHandle::IsDone

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Private/Ingest/IngestCapability_ProcessHandle.cpp, строка 75 · function

```
bool UIngestCapability_ProcessHandle::IsDone() const
```

AST · строки 75–80

```
77 Вызывает check(Context)
79 Возвращает Context->IsDone()
```

<a id="sym-855689"></a>

## UIngestCapability_ProcessHandle::OnProcessFinishReporterDynamic

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Private/Ingest/IngestCapability_ProcessHandle.cpp, строка 82 · function

```
FProcessFinishReporter & UIngestCapability_ProcessHandle::OnProcessFinishReporterDynamic()
```

Границы Ctags · строки 82–87

```
84 Вызывает check(Context)
86 Возвращает Context->ProcessFinishedReporterDynamic
```

<a id="sym-855690"></a>

## UIngestCapability_ProcessHandle::OnProcessFinishReporter

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Private/Ingest/IngestCapability_ProcessHandle.cpp, строка 89 · function

```
FIngestProcessFinishReporter & UIngestCapability_ProcessHandle::OnProcessFinishReporter()
```

Границы Ctags · строки 89–94

```
91 Вызывает check(Context)
93 Возвращает Context->ProcessFinishedReporter
```

<a id="sym-855691"></a>

## UIngestCapability_ProcessHandle::OnProcessProgressReporterDynamic

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Private/Ingest/IngestCapability_ProcessHandle.cpp, строка 96 · function

```
FProcessProgressReporter & UIngestCapability_ProcessHandle::OnProcessProgressReporterDynamic()
```

Границы Ctags · строки 96–101

```
98 Вызывает check(Context)
100 Возвращает Context->ProcessProgressReporterDynamic
```

<a id="sym-855692"></a>

## UIngestCapability_ProcessHandle::OnProcessProgressReporter

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Private/Ingest/IngestCapability_ProcessHandle.cpp, строка 103 · function

```
FIngestProcessProgressReporter & UIngestCapability_ProcessHandle::OnProcessProgressReporter()
```

Границы Ctags · строки 103–108

```
105 Вызывает check(Context)
107 Возвращает Context->ProcessProgressReporter
```

<a id="sym-855693"></a>

## UIngestCapability_ProcessResult::IsValid

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Private/Ingest/IngestCapability_ProcessHandle.cpp, строка 110 · function

```
bool UIngestCapability_ProcessResult::IsValid() const
```

Результат определяет оператор == для левого операнда Code и правого операнда 0.

AST · строки 110–113

```
112 Возвращает Code == 0
```

<a id="sym-855694"></a>

## UIngestCapability_ProcessResult::IsError

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Private/Ingest/IngestCapability_ProcessHandle.cpp, строка 115 · function

```
bool UIngestCapability_ProcessResult::IsError() const
```

AST · строки 115–118

```
117 Возвращает !IsValid()
```

<a id="sym-855695"></a>

## UIngestCapability_ProcessResult::Success

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Private/Ingest/IngestCapability_ProcessHandle.cpp, строка 120 · function

```
UIngestCapability_ProcessResult * UIngestCapability_ProcessResult::Success()
```

AST · строки 120–123

```
122 Возвращает NewObject<UIngestCapability_ProcessResult>()
```

<a id="sym-855696"></a>

## UIngestCapability_ProcessResult::Error

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Private/Ingest/IngestCapability_ProcessHandle.cpp, строка 125 · function

```
UIngestCapability_ProcessResult * UIngestCapability_ProcessResult::Error(FText InMessage,int32 InCode)
```

AST · строки 125–133

```
127 Объявляет — UIngestCapability_ProcessResult* Result = NewObject<UIngestCapability_ProcessResult>();
129 Записывает в Result->Message значение InMessage
130 Записывает в Result->Code значение InCode
132 Возвращает Result
```

<a id="sym-855697"></a>

## ULiveLinkDeviceCapability_Ingest::GenerateHeaderForColumn

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Private/Ingest/LiveLinkDeviceCapability_Ingest.cpp, строка 8 · function

```
SHeaderRow::FColumn::FArguments & ULiveLinkDeviceCapability_Ingest::GenerateHeaderForColumn(const FName InColumnId,SHeaderRow::FColumn::FArguments & InArgs)
```

Границы Ctags · строки 8–18

```
10 Если (InColumnId == Column_IngestSupport)
12   Возвращает InArgs.DefaultLabel(FText::FromString("Ingest")) .DefaultTooltip(FText::FromString("Device supports ingest")) .FillSized(30.0f)
17 Возвращает Super::GenerateHeaderForColumn(InColumnId, InArgs)
```

<a id="sym-855698"></a>

## ULiveLinkDeviceCapability_Ingest::GenerateWidgetForColumn

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Private/Ingest/LiveLinkDeviceCapability_Ingest.cpp, строка 20 · function

```
TSharedPtr<SWidget> ULiveLinkDeviceCapability_Ingest::GenerateWidgetForColumn(const FName InColumnId,const FLiveLinkDeviceWidgetArguments & InArgs,ULiveLinkDevice * InDevice)
```

AST · строки 20–39

```
22 Возвращает SNew(STextBlock) .Text_Lambda( [WeakDevice = TWeakObjectPtr<ULiveLinkDevice>(InDevice)] () { if (ULiveLinkDevice* Device = WeakDevice.Get()) { const bool bDeviceSupportsIngest = Device->Implements<ULiveLinkDeviceCapability_Ingest>(); if (bDeviceSupportsIngest) { return FText::FromString(TEXT("Y")); } } return FText::FromString(TEXT("N")); } )
```

<a id="sym-855699"></a>

## ULiveLinkDeviceCapability_Ingest::GenerateWidgetForColumn::__anoneaea48d40102

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Private/Ingest/LiveLinkDeviceCapability_Ingest.cpp, строка 26 · function

```
ULiveLinkDeviceCapability_Ingest::GenerateWidgetForColumn::__anoneaea48d40102()
```

Лямбда AST · строки 26–37

```
24 Захват лямбды — [WeakDevice = TWeakObjectPtr<ULiveLinkDevice>(InDevice)]
27 Если (ULiveLinkDevice* Device = WeakDevice.Get())
29   Объявляет — const bool bDeviceSupportsIngest = Device->Implements<ULiveLinkDeviceCapability_Ingest>();
30   Если (bDeviceSupportsIngest)
32     Возвращает FText::FromString(TEXT("Y"))
36 Возвращает FText::FromString(TEXT("N"))
```

<a id="sym-855700"></a>

## ILiveLinkDeviceCapability_Ingest::ILiveLinkDeviceCapability_Ingest

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Private/Ingest/LiveLinkDeviceCapability_Ingest.cpp, строка 41 · function

```
ILiveLinkDeviceCapability_Ingest::ILiveLinkDeviceCapability_Ingest()
```

AST · строки 41–46

```
43 Вызывает RegisterEvent(FString(FIngestCapability_TakeAddedEvent::Name))
44 Вызывает RegisterEvent(FString(FIngestCapability_TakeUpdatedEvent::Name))
45 Вызывает RegisterEvent(FString(FIngestCapability_TakeRemovedEvent::Name))
```

<a id="sym-855701"></a>

## ILiveLinkDeviceCapability_Ingest::CreateIngestProcess_Implementation

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Private/Ingest/LiveLinkDeviceCapability_Ingest.cpp, строка 48 · function

```
UIngestCapability_ProcessHandle * ILiveLinkDeviceCapability_Ingest::CreateIngestProcess_Implementation(int32 InTakeId,EIngestCapability_ProcessConfig InProcessConfig)
```

AST · строки 48–57

```
50 Объявляет — TUniquePtr<FIngestCapability_ProcessContext> Context = MakeUnique<FIngestCapability_ProcessContext>(InTakeId, InProcessConfig, this, FIngestCapability_ProcessContext::FPrivateToken());
53 Объявляет — TStrongObjectPtr<UIngestCapability_ProcessHandle> IngestProcessHandle(NewObject<UIngestCapability_ProcessHandle>());
54 Вызывает IngestProcessHandle->Initialize(MoveTemp(Context))
56 Возвращает IngestProcessHandle.Get()
```

<a id="sym-855702"></a>

## ILiveLinkDeviceCapability_Ingest::RunIngestProcess_Implementation

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Private/Ingest/LiveLinkDeviceCapability_Ingest.cpp, строка 59 · function

```
void ILiveLinkDeviceCapability_Ingest::RunIngestProcess_Implementation(UIngestCapability_ProcessHandle * InProcessHandle,const UIngestCapability_Options * InOptions)
```

AST · строки 59–83

```
61 Объявляет — using namespace UE::CaptureManager;
63 Вызывает check(InProcessHandle->Context)
65 Объявляет — FIngestCapability_ProcessContext* Context = InProcessHandle->Context.Get();
67 Если (!Context->IngestOptions)
69   Записывает в Context->IngestOptions значение TStrongObjectPtr<const UIngestCapability_Options>(InOptions)
72 Если (!Context->TaskProgress)
74   Записывает в Context->TaskProgress значение MakeShared<FTaskProgress>(Context->NumberOfSteps, FTaskProgress::FProgressReporter::CreateLambda([this, InProcessHandle](double InProgress) { ExecuteProcessTotalProgressReporter(InProcessHandle, InProgress); }))
82 Вызывает RunIngestProcess(InProcessHandle)
```

<a id="sym-855703"></a>

## ILiveLinkDeviceCapability_Ingest::RunIngestProcess_Implementation::__anoneaea48d40202

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Private/Ingest/LiveLinkDeviceCapability_Ingest.cpp, строка 77 · function

```
ILiveLinkDeviceCapability_Ingest::RunIngestProcess_Implementation::__anoneaea48d40202(double InProgress)
```

Лямбда AST · строки 77–79

```
76 Захват лямбды — [this, InProcessHandle]
78 Вызывает ExecuteProcessTotalProgressReporter(InProcessHandle, InProgress)
```

<a id="sym-855704"></a>

## ILiveLinkDeviceCapability_Ingest::UpdateTakeList_Implementation

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Private/Ingest/LiveLinkDeviceCapability_Ingest.cpp, строка 85 · function

```
void ILiveLinkDeviceCapability_Ingest::UpdateTakeList_Implementation(UIngestCapability_UpdateTakeListCallback * InCallback)
```

AST · строки 85–90

```
87 Записывает в StopToken значение StopRequester.CreateToken()
89 Вызывает RunUpdateTakeList(InCallback)
```

<a id="sym-855705"></a>

## ILiveLinkDeviceCapability_Ingest::RequestAbortUpdateTakeList_Implementation

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Private/Ingest/LiveLinkDeviceCapability_Ingest.cpp, строка 92 · function

```
void ILiveLinkDeviceCapability_Ingest::RequestAbortUpdateTakeList_Implementation()
```

Передаёт управление StopRequester.RequestStop без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 92–95

```
94 Вызывает StopRequester.RequestStop()
```

<a id="sym-855706"></a>

## ILiveLinkDeviceCapability_Ingest::GetTakeInformation_Implementation

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Private/Ingest/LiveLinkDeviceCapability_Ingest.cpp, строка 97 · function

```
UIngestCapability_TakeInformation * ILiveLinkDeviceCapability_Ingest::GetTakeInformation_Implementation(int32 InTakeId) const
```

AST · строки 97–120

```
99 Объявляет — TOptional<FTakeMetadata> TakeMetadataOpt = GetTakeMetadata(InTakeId);
101 Если (!TakeMetadataOpt.IsSet())
103   Возвращает nullptr
106 Объявляет — FTakeMetadata TakeMetadata = TakeMetadataOpt.GetValue();
108 Объявляет — UIngestCapability_TakeInformation* TakeInformation = NewObject<UIngestCapability_TakeInformation>();
111 Записывает в TakeInformation->SlateName значение TakeMetadata.Slate
112 Записывает в TakeInformation->TakeNumber значение TakeMetadata.TakeNumber
114 Если (TakeMetadata.DateTime.IsSet())
116   Записывает в TakeInformation->DateTime значение TakeMetadata.DateTime.GetValue()
119 Возвращает TakeInformation
```

<a id="sym-855707"></a>

## ILiveLinkDeviceCapability_Ingest::GetTakeIdentifiers_Implementation

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Private/Ingest/LiveLinkDeviceCapability_Ingest.cpp, строка 122 · function

```
TArray<int32> ILiveLinkDeviceCapability_Ingest::GetTakeIdentifiers_Implementation() const
```

AST · строки 122–130

```
124 Объявляет — TArray<int32> TakeIdentifiers;
126 Объявляет — FScopeLock Lock(&TakeMetadataMutex);
127 Вызывает TakeMetadataMap.GetKeys(TakeIdentifiers)
129 Возвращает TakeIdentifiers
```

<a id="sym-855708"></a>

## ILiveLinkDeviceCapability_Ingest::GetTakeMetadata

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Private/Ingest/LiveLinkDeviceCapability_Ingest.cpp, строка 132 · function

```
TOptional<FTakeMetadata> ILiveLinkDeviceCapability_Ingest::GetTakeMetadata(int32 InTakeId) const
```

AST · строки 132–141

```
134 Объявляет — FScopeLock Lock(&TakeMetadataMutex);
135 Если (const FTakeMetadata* TakeMetadata = TakeMetadataMap.Find(InTakeId))
137   Возвращает *TakeMetadata
140 Возвращает {}
```

<a id="sym-855709"></a>

## ILiveLinkDeviceCapability_Ingest::ExecuteProcessFinishedReporter

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Private/Ingest/LiveLinkDeviceCapability_Ingest.cpp, строка 143 · function

```
void ILiveLinkDeviceCapability_Ingest::ExecuteProcessFinishedReporter(const UIngestCapability_ProcessHandle * InProcessHandle,TValueOrError<void,FIngestCapability_Error> InMaybeError)
```

AST · строки 143–174

```
145 Объявляет — UIngestCapability_ProcessResult* Result = UIngestCapability_ProcessResult::Success();
148 Вызывает check(InProcessHandle->Context)
150 Объявляет — FIngestCapability_ProcessContext* Context = InProcessHandle->Context.Get();
152 Объявляет — bool bShouldContinue = true;
153 Если (InMaybeError.HasError())
155   Объявляет — FIngestCapability_Error Error = InMaybeError.GetError();
156   Записывает в Result->Code значение static_cast<int32>(Error.GetCode())
157   Записывает в Result->Message значение FText::FromString(Error.GetMessage())
159   Записывает в bShouldContinue значение false
161 Иначе
163   Записывает в Context->ProcessConfig значение Context->ProcessConfig & ~Context->CurrentStep
164   Записывает в bShouldContinue значение !Context->IsDone()
167 Вызывает Context->ProcessFinishedReporterDynamic.ExecuteIfBound(InProcessHandle, Result)
168 Вызывает Context->ProcessFinishedReporter(InProcessHandle, MoveTemp(InMaybeError))
170 Если (bShouldContinue)
172   Вызывает RunIngestProcess(InProcessHandle)
```

<a id="sym-855710"></a>

## ILiveLinkDeviceCapability_Ingest::ExecuteProcessProgressReporter

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Private/Ingest/LiveLinkDeviceCapability_Ingest.cpp, строка 176 · function

```
void ILiveLinkDeviceCapability_Ingest::ExecuteProcessProgressReporter(const UIngestCapability_ProcessHandle * InProcessHandle,double InProgress)
```

AST · строки 176–183

```
178 Вызывает check(InProcessHandle->Context)
180 Объявляет — FIngestCapability_ProcessContext* Context = InProcessHandle->Context.Get();
182 Вызывает Context->CurrentTask.Update(InProgress)
```

<a id="sym-855711"></a>

## ILiveLinkDeviceCapability_Ingest::ExecuteProcessTotalProgressReporter

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Private/Ingest/LiveLinkDeviceCapability_Ingest.cpp, строка 185 · function

```
void ILiveLinkDeviceCapability_Ingest::ExecuteProcessTotalProgressReporter(const UIngestCapability_ProcessHandle * InProcessHandle,double InProgress)
```

AST · строки 185–193

```
187 Вызывает check(InProcessHandle->Context)
189 Объявляет — FIngestCapability_ProcessContext* Context = InProcessHandle->Context.Get();
191 Вызывает Context->ProcessProgressReporter(InProcessHandle, InProgress)
192 Вызывает Context->ProcessProgressReporterDynamic.ExecuteIfBound(InProcessHandle, InProgress)
```

<a id="sym-855712"></a>

## ILiveLinkDeviceCapability_Ingest::ExecuteUpdateTakeListCallback

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Private/Ingest/LiveLinkDeviceCapability_Ingest.cpp, строка 195 · function

```
void ILiveLinkDeviceCapability_Ingest::ExecuteUpdateTakeListCallback(UIngestCapability_UpdateTakeListCallback * InCallback,const TArray<int32> & InTakeIdentifiers)
```

AST · строки 195–202

```
197 Если (ensure(InCallback))
199   Вызывает InCallback->DynamicCallback.ExecuteIfBound(InTakeIdentifiers)
200   Вызывает InCallback->Callback(InTakeIdentifiers)
```

<a id="sym-855713"></a>

## ILiveLinkDeviceCapability_Ingest::AddTake

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Private/Ingest/LiveLinkDeviceCapability_Ingest.cpp, строка 204 · function

```
int32 ILiveLinkDeviceCapability_Ingest::AddTake(FTakeMetadata InTakeMetadata)
```

AST · строки 204–212

```
206 Объявляет — int32 NewTakeId = CurrentTakeId.fetch_add(1);
208 Объявляет — FScopeLock Lock(&TakeMetadataMutex);
209 Вызывает TakeMetadataMap.Add(NewTakeId, MoveTemp(InTakeMetadata))
211 Возвращает NewTakeId
```

<a id="sym-855714"></a>

## ILiveLinkDeviceCapability_Ingest::RemoveTake

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Private/Ingest/LiveLinkDeviceCapability_Ingest.cpp, строка 214 · function

```
void ILiveLinkDeviceCapability_Ingest::RemoveTake(int32 InTakeId)
```

AST · строки 214–218

```
216 Объявляет — FScopeLock Lock(&TakeMetadataMutex);
217 Вызывает TakeMetadataMap.Remove(InTakeId)
```

<a id="sym-855715"></a>

## ILiveLinkDeviceCapability_Ingest::RemoveAllTakes

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Private/Ingest/LiveLinkDeviceCapability_Ingest.cpp, строка 220 · function

```
void ILiveLinkDeviceCapability_Ingest::RemoveAllTakes()
```

AST · строки 220–224

```
222 Объявляет — FScopeLock Lock(&TakeMetadataMutex);
223 Вызывает TakeMetadataMap.Empty()
```

<a id="sym-855716"></a>

## ILiveLinkDeviceCapability_Ingest::UpdateTake

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Private/Ingest/LiveLinkDeviceCapability_Ingest.cpp, строка 226 · function

```
bool ILiveLinkDeviceCapability_Ingest::UpdateTake(int32 InTakeId,FTakeMetadata InTakeMetadata)
```

AST · строки 226–236

```
228 Объявляет — FScopeLock Lock(&TakeMetadataMutex);
229 Если (FTakeMetadata* TakeMetadata = TakeMetadataMap.Find(InTakeId))
231   Записывает в *TakeMetadata значение MoveTemp(InTakeMetadata)
232   Возвращает true
235 Возвращает false
```

<a id="sym-855717"></a>

## ILiveLinkDeviceCapability_Ingest::IsUpdateTakeListAbortRequested

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Private/Ingest/LiveLinkDeviceCapability_Ingest.cpp, строка 238 · function

```
bool ILiveLinkDeviceCapability_Ingest::IsUpdateTakeListAbortRequested() const
```

Возвращает результат StopToken.IsStopRequested без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 238–241

```
240 Возвращает StopToken.IsStopRequested()
```

<a id="sym-855718"></a>

## ILiveLinkDeviceCapability_Ingest::RunIngestProcess

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Private/Ingest/LiveLinkDeviceCapability_Ingest.cpp, строка 243 · function

```
void ILiveLinkDeviceCapability_Ingest::RunIngestProcess(const UIngestCapability_ProcessHandle * InProcessHandle)
```

AST · строки 243–261

```
245 Вызывает check(InProcessHandle->Context)
247 Объявляет — FIngestCapability_ProcessContext* Context = InProcessHandle->Context.Get();
249 Записывает в Context->CurrentTask значение Context->TaskProgress->StartTask()
251 Если (EnumHasAnyFlags(Context->ProcessConfig, EIngestCapability_ProcessConfig::DownloadStep))
253   Записывает в Context->CurrentStep значение EIngestCapability_ProcessConfig::DownloadStep
254   Вызывает RunDownloadTake(InProcessHandle, Context->IngestOptions.Get())
256 Иначе
256   Если (EnumHasAnyFlags(Context->ProcessConfig, EIngestCapability_ProcessConfig::ConvertAndUploadStep))
258     Записывает в Context->CurrentStep значение EIngestCapability_ProcessConfig::ConvertAndUploadStep
259     Вызывает RunConvertAndUploadTake(InProcessHandle, Context->IngestOptions.Get())
```

<a id="sym-855719"></a>

## IMPLEMENT_MODULE

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Private/LiveLinkDeviceCapabilitiesModule.cpp, строка 5 · prototype

```
IMPLEMENT_MODULE(FDefaultModuleImpl,LiveLinkCapabilities)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-855720"></a>

## ULiveLinkDeviceCapability_Streaming::OnDeviceSubsystemInitialized

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Private/Streaming/LiveLinkDeviceCapability_Streaming.cpp, строка 22 · function

```
void ULiveLinkDeviceCapability_Streaming::OnDeviceSubsystemInitialized()
```

AST · строки 22–31

```
24 Объявляет — ULiveLinkDeviceSubsystem* Subsystem = GEngine->GetEngineSubsystem<ULiveLinkDeviceSubsystem>();
26 Если (Subsystem)
28   Вызывает Subsystem->OnDeviceAdded().AddUObject(this, &ULiveLinkDeviceCapability_Streaming::OnDeviceAdded)
29   Вызывает Subsystem->OnDeviceRemoved().AddUObject(this, &ULiveLinkDeviceCapability_Streaming::OnDeviceRemoved)
```

<a id="sym-855721"></a>

## ULiveLinkDeviceCapability_Streaming::OnDeviceSubsystemDeinitializing

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Private/Streaming/LiveLinkDeviceCapability_Streaming.cpp, строка 33 · function

```
void ULiveLinkDeviceCapability_Streaming::OnDeviceSubsystemDeinitializing()
```

AST · строки 33–42

```
35 Объявляет — ULiveLinkDeviceSubsystem* Subsystem = GEngine->GetEngineSubsystem<ULiveLinkDeviceSubsystem>();
37 Если (Subsystem)
39   Вызывает Subsystem->OnDeviceAdded().RemoveAll(this)
40   Вызывает Subsystem->OnDeviceRemoved().RemoveAll(this)
```

<a id="sym-855722"></a>

## ULiveLinkDeviceCapability_Streaming::GenerateHeaderForColumn

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Private/Streaming/LiveLinkDeviceCapability_Streaming.cpp, строка 44 · function

```
SHeaderRow::FColumn::FArguments & ULiveLinkDeviceCapability_Streaming::GenerateHeaderForColumn(const FName InColumnId,SHeaderRow::FColumn::FArguments & InArgs)
```

Возвращает результат Super::GenerateHeaderForColumn с аргументами InColumnId, InArgs. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 44–47

```
46 Возвращает Super::GenerateHeaderForColumn(InColumnId, InArgs)
```

<a id="sym-855723"></a>

## ULiveLinkDeviceCapability_Streaming::GenerateWidgetForColumn

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Private/Streaming/LiveLinkDeviceCapability_Streaming.cpp, строка 49 · function

```
TSharedPtr<SWidget> ULiveLinkDeviceCapability_Streaming::GenerateWidgetForColumn(const FName InColumnId,const FLiveLinkDeviceWidgetArguments & InArgs,ULiveLinkDevice * InDevice)
```

Возвращает результат Super::GenerateWidgetForColumn с аргументами InColumnId, InArgs, InDevice. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–52

```
51 Возвращает Super::GenerateWidgetForColumn(InColumnId, InArgs, InDevice)
```

<a id="sym-855724"></a>

## ULiveLinkDeviceCapability_Streaming::OnDeviceAdded

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Private/Streaming/LiveLinkDeviceCapability_Streaming.cpp, строка 54 · function

```
void ULiveLinkDeviceCapability_Streaming::OnDeviceAdded(FGuid InGuid,ULiveLinkDevice * InDevice)
```

AST · строки 54–61

```
56 Если (InDevice->Implements<ULiveLinkDeviceCapability_Streaming>())
58   Объявляет — TScriptInterface<ILiveLinkDeviceCapability_Streaming> Device(InDevice);
59   Вызывает Device->Init()
```

<a id="sym-855725"></a>

## ULiveLinkDeviceCapability_Streaming::OnDeviceRemoved

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Private/Streaming/LiveLinkDeviceCapability_Streaming.cpp, строка 63 · function

```
void ULiveLinkDeviceCapability_Streaming::OnDeviceRemoved(FGuid InGuid,ULiveLinkDevice * InDevice)
```

AST · строки 63–70

```
65 Если (InDevice->Implements<ULiveLinkDeviceCapability_Streaming>())
67   Объявляет — TScriptInterface<ILiveLinkDeviceCapability_Streaming> Device(InDevice);
68   Вызывает Device->Deinit()
```

<a id="sym-855726"></a>

## ILiveLinkDeviceCapability_Streaming::FImpl::FImpl

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Private/Streaming/LiveLinkDeviceCapability_Streaming.cpp, строка 76 · prototype

```
ILiveLinkDeviceCapability_Streaming::FImpl::FImpl()
```

Явное объявление · строки 76–76

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-855727"></a>

## ILiveLinkDeviceCapability_Streaming::FImpl::Init

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Private/Streaming/LiveLinkDeviceCapability_Streaming.cpp, строка 78 · prototype

```
void ILiveLinkDeviceCapability_Streaming::FImpl::Init()
```

[Разбор связанной реализации](symbols-0856.md#sym-855740)

<a id="sym-855728"></a>

## ILiveLinkDeviceCapability_Streaming::FImpl::Deinit

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Private/Streaming/LiveLinkDeviceCapability_Streaming.cpp, строка 79 · prototype

```
void ILiveLinkDeviceCapability_Streaming::FImpl::Deinit()
```

[Разбор связанной реализации](symbols-0856.md#sym-855741)

<a id="sym-855729"></a>

## ILiveLinkDeviceCapability_Streaming::FImpl::GetMediaSource

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Private/Streaming/LiveLinkDeviceCapability_Streaming.cpp, строка 81 · prototype

```
UMediaSource * ILiveLinkDeviceCapability_Streaming::FImpl::GetMediaSource() const
```

[Разбор связанной реализации](symbols-0856.md#sym-855742)

<a id="sym-855730"></a>

## ILiveLinkDeviceCapability_Streaming::FImpl::SetMediaSource

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Private/Streaming/LiveLinkDeviceCapability_Streaming.cpp, строка 82 · prototype

```
void ILiveLinkDeviceCapability_Streaming::FImpl::SetMediaSource(UMediaSource * InSource)
```

[Разбор связанной реализации](symbols-0856.md#sym-855743)

<a id="sym-855731"></a>

## ILiveLinkDeviceCapability_Streaming::FImpl::SetMediaSourceName

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Private/Streaming/LiveLinkDeviceCapability_Streaming.cpp, строка 83 · prototype

```
void ILiveLinkDeviceCapability_Streaming::FImpl::SetMediaSourceName(const FString & InName)
```

[Разбор связанной реализации](symbols-0856.md#sym-855744)

<a id="sym-855732"></a>

## ILiveLinkDeviceCapability_Streaming::FImpl::RegisterMediaSource

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Private/Streaming/LiveLinkDeviceCapability_Streaming.cpp, строка 84 · prototype

```
void ILiveLinkDeviceCapability_Streaming::FImpl::RegisterMediaSource(UMediaSource * InMediaSource)
```

[Разбор связанной реализации](symbols-0856.md#sym-855746)

<a id="sym-855733"></a>

## ILiveLinkDeviceCapability_Streaming::FImpl::UnregisterMediaSource

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Private/Streaming/LiveLinkDeviceCapability_Streaming.cpp, строка 85 · prototype

```
void ILiveLinkDeviceCapability_Streaming::FImpl::UnregisterMediaSource()
```

[Разбор связанной реализации](symbols-0856.md#sym-855748)

<a id="sym-855734"></a>

## ILiveLinkDeviceCapability_Streaming::FImpl::IsStarted

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Private/Streaming/LiveLinkDeviceCapability_Streaming.cpp, строка 86 · function

```
bool ILiveLinkDeviceCapability_Streaming::FImpl::IsStarted() const
```

AST · строки 86–86

```
86 Возвращает bIsStarted
```

<a id="sym-855735"></a>

## ILiveLinkDeviceCapability_Streaming::FImpl::OnMediaProfileChanged

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Private/Streaming/LiveLinkDeviceCapability_Streaming.cpp, строка 90 · prototype

```
void ILiveLinkDeviceCapability_Streaming::FImpl::OnMediaProfileChanged(UMediaProfile * InPrevious,UMediaProfile * InNew)
```

[Разбор связанной реализации](symbols-0856.md#sym-855750)

<a id="sym-855736"></a>

## ILiveLinkDeviceCapability_Streaming::FImpl::UpdateLabelForMediaSource_GameThread

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Private/Streaming/LiveLinkDeviceCapability_Streaming.cpp, строка 92 · prototype

```
void ILiveLinkDeviceCapability_Streaming::FImpl::UpdateLabelForMediaSource_GameThread(const FString & InName,UMediaProfile * InMediaProfile)
```

[Разбор связанной реализации](symbols-0856.md#sym-855751)

<a id="sym-855737"></a>

## ILiveLinkDeviceCapability_Streaming::FImpl::RegisterMediaSource_GameThread

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Private/Streaming/LiveLinkDeviceCapability_Streaming.cpp, строка 93 · prototype

```
void ILiveLinkDeviceCapability_Streaming::FImpl::RegisterMediaSource_GameThread(UMediaSource * InMediaSource,UMediaProfile * InMediaProfile)
```

[Разбор связанной реализации](symbols-0856.md#sym-855752)

<a id="sym-855738"></a>

## ILiveLinkDeviceCapability_Streaming::FImpl::UnregisterMediaSource_GameThread

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Private/Streaming/LiveLinkDeviceCapability_Streaming.cpp, строка 94 · prototype

```
void ILiveLinkDeviceCapability_Streaming::FImpl::UnregisterMediaSource_GameThread(UMediaProfile * InMediaProfile)
```

[Разбор связанной реализации](symbols-0856.md#sym-855753)

<a id="sym-855739"></a>

## ILiveLinkDeviceCapability_Streaming::FImpl::RemoveCurrentMediaSource

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Private/Streaming/LiveLinkDeviceCapability_Streaming.cpp, строка 96 · prototype

```
void ILiveLinkDeviceCapability_Streaming::FImpl::RemoveCurrentMediaSource(UMediaProfile * InMediaProfile)
```

[Разбор связанной реализации](symbols-0856.md#sym-855754)

<a id="sym-855740"></a>

## ILiveLinkDeviceCapability_Streaming::FImpl::Init

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Private/Streaming/LiveLinkDeviceCapability_Streaming.cpp, строка 108 · function

```
void ILiveLinkDeviceCapability_Streaming::FImpl::Init()
```

Границы Ctags · строки 108–112

```
110 Объявляет — IMediaProfileManager& MediaProfileManager = IMediaProfileManager::Get();
111 Записывает в DelegateHandle значение MediaProfileManager.OnMediaProfileChanged().AddSP(this, &ILiveLinkDeviceCapability_Streaming::FImpl::OnMediaProfileChanged)
```

<a id="sym-855741"></a>

## ILiveLinkDeviceCapability_Streaming::FImpl::Deinit

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Private/Streaming/LiveLinkDeviceCapability_Streaming.cpp, строка 114 · function

```
void ILiveLinkDeviceCapability_Streaming::FImpl::Deinit()
```

Границы Ctags · строки 114–118

```
116 Объявляет — IMediaProfileManager& MediaProfileManager = IMediaProfileManager::Get();
117 Вызывает MediaProfileManager.OnMediaProfileChanged().Remove(DelegateHandle)
```

<a id="sym-855742"></a>

## ILiveLinkDeviceCapability_Streaming::FImpl::GetMediaSource

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Private/Streaming/LiveLinkDeviceCapability_Streaming.cpp, строка 120 · function

```
UMediaSource * ILiveLinkDeviceCapability_Streaming::FImpl::GetMediaSource() const
```

Границы Ctags · строки 120–124

```
122 Объявляет — FScopeLock Lock(&Mutex);
123 Возвращает CurrentMediaSource.Get()
```

<a id="sym-855743"></a>

## ILiveLinkDeviceCapability_Streaming::FImpl::SetMediaSource

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Private/Streaming/LiveLinkDeviceCapability_Streaming.cpp, строка 126 · function

```
void ILiveLinkDeviceCapability_Streaming::FImpl::SetMediaSource(UMediaSource * InSource)
```

Границы Ctags · строки 126–130

```
128 Объявляет — FScopeLock Lock(&Mutex);
129 Вызывает CurrentMediaSource.Reset(InSource)
```

<a id="sym-855744"></a>

## ILiveLinkDeviceCapability_Streaming::FImpl::SetMediaSourceName

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Private/Streaming/LiveLinkDeviceCapability_Streaming.cpp, строка 132 · function

```
void ILiveLinkDeviceCapability_Streaming::FImpl::SetMediaSourceName(const FString & InName)
```

Границы Ctags · строки 132–164

```
134 Если (IsInGameThread())
136   Записывает в MediaSourceName значение InName
138   Если (IsStarted())
140     Объявляет — IMediaProfileManager& MediaProfileManager = IMediaProfileManager::Get();
141     Объявляет — UMediaProfile* MediaProfile = MediaProfileManager.GetCurrentMediaProfile();
143     Вызывает UpdateLabelForMediaSource_GameThread(MediaSourceName, MediaProfile)
146 Иначе
148   Вызывает ExecuteOnGameThread(TEXT("Updating Media Profile"), [This = AsWeak(), Name = InName]() mutable { if (TSharedPtr<FImpl> SharedThis = This.Pin()) { SharedThis->MediaSourceName = MoveTemp(Name); if (SharedThis->IsStarted()) { IMediaProfileManager& MediaProfileManager = IMediaProfileManager::Get(); UMediaProfile* MediaProfile = MediaProfileManager.GetCurrentMediaProfile(); SharedThis->UpdateLabelForMediaSource_GameThread(SharedThis->MediaSourceName, MediaProfile); } } })
```

<a id="sym-855745"></a>

## ILiveLinkDeviceCapability_Streaming::FImpl::SetMediaSourceName::__anon4aec96540102

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Private/Streaming/LiveLinkDeviceCapability_Streaming.cpp, строка 149 · function

```
ILiveLinkDeviceCapability_Streaming::FImpl::SetMediaSourceName::__anon4aec96540102()
```

Лямбда AST · строки 149–162

```
148 Захват лямбды — [This = AsWeak(), Name = InName]
150 Если (TSharedPtr<FImpl> SharedThis = This.Pin())
152   Записывает в SharedThis->MediaSourceName значение MoveTemp(Name)
154   Если (SharedThis->IsStarted())
156     Объявляет — IMediaProfileManager& MediaProfileManager = IMediaProfileManager::Get();
157     Объявляет — UMediaProfile* MediaProfile = MediaProfileManager.GetCurrentMediaProfile();
159     Вызывает SharedThis->UpdateLabelForMediaSource_GameThread(SharedThis->MediaSourceName, MediaProfile)
```

<a id="sym-855746"></a>

## ILiveLinkDeviceCapability_Streaming::FImpl::RegisterMediaSource

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Private/Streaming/LiveLinkDeviceCapability_Streaming.cpp, строка 166 · function

```
void ILiveLinkDeviceCapability_Streaming::FImpl::RegisterMediaSource(UMediaSource * InMediaSource)
```

Границы Ctags · строки 166–194

```
168 Объявляет — TStrongObjectPtr<UMediaSource> MediaSource(InMediaSource);
170 Если (IsInGameThread())
172   Объявляет — IMediaProfileManager& MediaProfileManager = IMediaProfileManager::Get();
173   Объявляет — UMediaProfile* MediaProfile = MediaProfileManager.GetCurrentMediaProfile();
175   Вызывает RegisterMediaSource_GameThread(MediaSource.Get(), MediaProfile)
176   Вызывает UpdateLabelForMediaSource_GameThread(MediaSourceName, MediaProfile)
177   Записывает в bIsStarted значение true
179 Иначе
181   Вызывает ExecuteOnGameThread(TEXT("Updating Media Profile"), [This = AsWeak(), MediaSource = MoveTemp(MediaSource)]() mutable { if (TSharedPtr<FImpl> SharedThis = This.Pin()) { IMediaProfileManager& MediaProfileManager = IMediaProfileManager::Get(); UMediaProfile* MediaProfile = MediaProfileManager.GetCurrentMediaProfile(); SharedThis->RegisterMediaSource_GameThread(MediaSource.Get(), MediaProfile); SharedThis->UpdateLabelForMediaSource_GameThread(SharedThis->MediaSourceName, MediaProfile); SharedThis->bIsStarted = true; } })
```

<a id="sym-855747"></a>

## ILiveLinkDeviceCapability_Streaming::FImpl::RegisterMediaSource::__anon4aec96540202

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Private/Streaming/LiveLinkDeviceCapability_Streaming.cpp, строка 182 · function

```
ILiveLinkDeviceCapability_Streaming::FImpl::RegisterMediaSource::__anon4aec96540202()
```

Лямбда AST · строки 182–192

```
181 Захват лямбды — [This = AsWeak(), MediaSource = MoveTemp(MediaSource)]
183 Если (TSharedPtr<FImpl> SharedThis = This.Pin())
185   Объявляет — IMediaProfileManager& MediaProfileManager = IMediaProfileManager::Get();
186   Объявляет — UMediaProfile* MediaProfile = MediaProfileManager.GetCurrentMediaProfile();
188   Вызывает SharedThis->RegisterMediaSource_GameThread(MediaSource.Get(), MediaProfile)
189   Вызывает SharedThis->UpdateLabelForMediaSource_GameThread(SharedThis->MediaSourceName, MediaProfile)
190   Записывает в SharedThis->bIsStarted значение true
```

<a id="sym-855748"></a>

## ILiveLinkDeviceCapability_Streaming::FImpl::UnregisterMediaSource

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Private/Streaming/LiveLinkDeviceCapability_Streaming.cpp, строка 196 · function

```
void ILiveLinkDeviceCapability_Streaming::FImpl::UnregisterMediaSource()
```

Границы Ctags · строки 196–220

```
198 Если (IsInGameThread())
200   Объявляет — IMediaProfileManager& MediaProfileManager = IMediaProfileManager::Get();
201   Объявляет — UMediaProfile* MediaProfile = MediaProfileManager.GetCurrentMediaProfile();
203   Вызывает UnregisterMediaSource_GameThread(MediaProfile)
204   Записывает в bIsStarted значение false
206 Иначе
208   Вызывает ExecuteOnGameThread(TEXT("Updating Media Profile"), [This = AsWeak()]() mutable { if (TSharedPtr<FImpl> SharedThis = This.Pin()) { IMediaProfileManager& MediaProfileManager = IMediaProfileManager::Get(); UMediaProfile* MediaProfile = MediaProfileManager.GetCurrentMediaProfile(); SharedThis->UnregisterMediaSource_GameThread(MediaProfile); SharedThis->bIsStarted = false; } })
```

<a id="sym-855749"></a>

## ILiveLinkDeviceCapability_Streaming::FImpl::UnregisterMediaSource::__anon4aec96540302

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Private/Streaming/LiveLinkDeviceCapability_Streaming.cpp, строка 209 · function

```
ILiveLinkDeviceCapability_Streaming::FImpl::UnregisterMediaSource::__anon4aec96540302()
```

Лямбда AST · строки 209–218

```
208 Захват лямбды — [This = AsWeak()]
210 Если (TSharedPtr<FImpl> SharedThis = This.Pin())
212   Объявляет — IMediaProfileManager& MediaProfileManager = IMediaProfileManager::Get();
213   Объявляет — UMediaProfile* MediaProfile = MediaProfileManager.GetCurrentMediaProfile();
215   Вызывает SharedThis->UnregisterMediaSource_GameThread(MediaProfile)
216   Записывает в SharedThis->bIsStarted значение false
```

<a id="sym-855750"></a>

## ILiveLinkDeviceCapability_Streaming::FImpl::OnMediaProfileChanged

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Private/Streaming/LiveLinkDeviceCapability_Streaming.cpp, строка 222 · function

```
void ILiveLinkDeviceCapability_Streaming::FImpl::OnMediaProfileChanged(UMediaProfile * InPrevious,UMediaProfile * InNew)
```

Границы Ctags · строки 222–246

```
224 Объявляет — FScopeLock Lock(&Mutex);
226 Если (!CurrentMediaSource.Get())
228   Завершает вызов без значения
231 Если (!IsStarted())
233   Завершает вызов без значения
236 Если (InPrevious)
238   Вызывает UnregisterMediaSource_GameThread(InPrevious)
241 Если (InNew)
243   Вызывает RegisterMediaSource_GameThread(CurrentMediaSource.Get(), InNew)
244   Вызывает UpdateLabelForMediaSource_GameThread(MediaSourceName, InNew)
```

<a id="sym-855751"></a>

## ILiveLinkDeviceCapability_Streaming::FImpl::UpdateLabelForMediaSource_GameThread

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Private/Streaming/LiveLinkDeviceCapability_Streaming.cpp, строка 248 · function

```
void ILiveLinkDeviceCapability_Streaming::FImpl::UpdateLabelForMediaSource_GameThread(const FString & InName,UMediaProfile * InMediaProfile)
```

Границы Ctags · строки 248–275

```
250 Если (!InMediaProfile)
252   Завершает вызов без значения
255 Ветка препроцессора — #if WITH_EDITOR
256   Объявляет — int32 Index = InMediaProfile->FindMediaSourceIndex(GetMediaSource());
257   Если (Index == INDEX_NONE)
259     Завершает вызов без значения
262   Если (InMediaProfile->GetLabelForMediaSource(Index) == InName)
264     Завершает вызов без значения
267   Объявляет — FScopedTransaction UpdateMediaProfileTransaction(LOCTEXT("UpdateMediaProfileTransaction", "Update Media Profile"));
268   Вызывает InMediaProfile->Modify()
271   Вызывает InMediaProfile->SetLabelForMediaSource(Index, InName)
273   Вызывает InMediaProfile->MarkPackageDirty()
```

<a id="sym-855752"></a>

## ILiveLinkDeviceCapability_Streaming::FImpl::RegisterMediaSource_GameThread

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Private/Streaming/LiveLinkDeviceCapability_Streaming.cpp, строка 277 · function

```
void ILiveLinkDeviceCapability_Streaming::FImpl::RegisterMediaSource_GameThread(UMediaSource * InMediaSource,UMediaProfile * InMediaProfile)
```

Границы Ctags · строки 277–308

```
279 Если (!InMediaProfile)
281   Завершает вызов без значения
284 Объявляет — FScopedTransaction UpdateMediaProfileTransaction(LOCTEXT("UpdateMediaProfileTransaction", "Update Media Profile"));
285 Вызывает InMediaProfile->Modify()
287 Вызывает RemoveCurrentMediaSource(InMediaProfile)
289 Если (InMediaSource)
291   Вызывает InMediaProfile->AddMediaSource(InMediaSource)
294 Объявляет — int32 NumOfSources = InMediaProfile->NumMediaSources();
295 Вызывает GetMutableDefault<UMediaProfileSettings>()->FillDefaultMediaSourceProxies(NumOfSources, true)
297 Ветка препроцессора — #if WITH_EDITOR
298   Объявляет — FProperty* Property = FindFProperty<FProperty>(UMediaProfile::StaticClass(), "MediaSources");
300   Если (Property)
302     Объявляет — FPropertyChangedEvent PropertyChangedEvent(Property, EPropertyChangeType::ArrayAdd);
303     Вызывает InMediaProfile->PostEditChangeProperty(PropertyChangedEvent)
307 Вызывает InMediaProfile->MarkPackageDirty()
```

<a id="sym-855753"></a>

## ILiveLinkDeviceCapability_Streaming::FImpl::UnregisterMediaSource_GameThread

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Private/Streaming/LiveLinkDeviceCapability_Streaming.cpp, строка 310 · function

```
void ILiveLinkDeviceCapability_Streaming::FImpl::UnregisterMediaSource_GameThread(UMediaProfile * InMediaProfile)
```

Границы Ctags · строки 310–345

```
312 Если (!InMediaProfile)
314   Завершает вызов без значения
317 Объявляет — FScopedTransaction RemoveSourceMediaProfileTransaction(LOCTEXT("RemoveSourceMediaProfileTransaction", "Remove Media Source"));
318 Вызывает InMediaProfile->Modify()
322 Объявляет — FScopeLock Lock(&Mutex);
324 Объявляет — UMediaProfilePlaybackManager::FCloseSourceArgs Args;
325 Записывает в Args.bForceClose значение true
326 Вызывает InMediaProfile->GetPlaybackManager()->CloseSource(CurrentMediaSource.Get(), Args)
329 Вызывает RemoveCurrentMediaSource(InMediaProfile)
331 Объявляет — int32 NumOfSources = InMediaProfile->NumMediaSources();
332 Вызывает GetMutableDefault<UMediaProfileSettings>()->FillDefaultMediaSourceProxies(NumOfSources, true)
334 Ветка препроцессора — #if WITH_EDITOR
335   Объявляет — FProperty* Property = FindFProperty<FProperty>(UMediaProfile::StaticClass(), "MediaSources");
337   Если (Property)
339     Объявляет — FPropertyChangedEvent PropertyChangedEvent(Property, EPropertyChangeType::ArrayRemove);
340     Вызывает InMediaProfile->PostEditChangeProperty(PropertyChangedEvent)
344 Вызывает InMediaProfile->MarkPackageDirty()
```

<a id="sym-855754"></a>

## ILiveLinkDeviceCapability_Streaming::FImpl::RemoveCurrentMediaSource

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Private/Streaming/LiveLinkDeviceCapability_Streaming.cpp, строка 347 · function

```
void ILiveLinkDeviceCapability_Streaming::FImpl::RemoveCurrentMediaSource(UMediaProfile * InMediaProfile)
```

Границы Ctags · строки 347–356

```
349 Объявляет — FScopeLock Lock(&Mutex);
351 Объявляет — int32 Index = InMediaProfile->FindMediaSourceIndex(CurrentMediaSource.Get());
352 Если (Index != INDEX_NONE)
354   Вызывает InMediaProfile->RemoveMediaSource(Index)
```

<a id="sym-855755"></a>

## ILiveLinkDeviceCapability_Streaming::ILiveLinkDeviceCapability_Streaming

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Private/Streaming/LiveLinkDeviceCapability_Streaming.cpp, строка 358 · function

```
ILiveLinkDeviceCapability_Streaming::ILiveLinkDeviceCapability_Streaming()
```

AST · строки 358–361

```
359 Инициализирует — : Impl(MakeShared<FImpl>())
360 Пустое тело функции.
```

<a id="sym-855756"></a>

## ILiveLinkDeviceCapability_Streaming::StartStreaming_Implementation

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Private/Streaming/LiveLinkDeviceCapability_Streaming.cpp, строка 363 · function

```
void ILiveLinkDeviceCapability_Streaming::StartStreaming_Implementation()
```

AST · строки 363–366

```
365 Вызывает Impl->RegisterMediaSource(Impl->GetMediaSource())
```

<a id="sym-855757"></a>

## ILiveLinkDeviceCapability_Streaming::StopStreaming_Implementation

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Private/Streaming/LiveLinkDeviceCapability_Streaming.cpp, строка 368 · function

```
void ILiveLinkDeviceCapability_Streaming::StopStreaming_Implementation()
```

Передаёт управление Impl->UnregisterMediaSource без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 368–371

```
370 Вызывает Impl->UnregisterMediaSource()
```

<a id="sym-855758"></a>

## ILiveLinkDeviceCapability_Streaming::IsStreaming_Implementation

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Private/Streaming/LiveLinkDeviceCapability_Streaming.cpp, строка 373 · function

```
bool ILiveLinkDeviceCapability_Streaming::IsStreaming_Implementation() const
```

Возвращает результат Impl->IsStarted без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 373–376

```
375 Возвращает Impl->IsStarted()
```

<a id="sym-855759"></a>

## ILiveLinkDeviceCapability_Streaming::GetMediaSource_Implementation

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Private/Streaming/LiveLinkDeviceCapability_Streaming.cpp, строка 378 · function

```
UMediaSource * ILiveLinkDeviceCapability_Streaming::GetMediaSource_Implementation() const
```

Возвращает результат Impl->GetMediaSource без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 378–381

```
380 Возвращает Impl->GetMediaSource()
```

<a id="sym-855760"></a>

## ILiveLinkDeviceCapability_Streaming::SetMediaSourceName

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Private/Streaming/LiveLinkDeviceCapability_Streaming.cpp, строка 383 · function

```
void ILiveLinkDeviceCapability_Streaming::SetMediaSourceName(const FString & InName)
```

Передаёт управление Impl->SetMediaSourceName с аргументами InName. Сам вызов записан как отдельная инструкция.

AST · строки 383–386

```
385 Вызывает Impl->SetMediaSourceName(InName)
```

<a id="sym-855761"></a>

## ILiveLinkDeviceCapability_Streaming::SetMediaSource

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Private/Streaming/LiveLinkDeviceCapability_Streaming.cpp, строка 388 · function

```
void ILiveLinkDeviceCapability_Streaming::SetMediaSource(UMediaSource * InMediaSource)
```

Передаёт управление Impl->SetMediaSource с аргументами InMediaSource. Сам вызов записан как отдельная инструкция.

AST · строки 388–391

```
390 Вызывает Impl->SetMediaSource(InMediaSource)
```

<a id="sym-855762"></a>

## ILiveLinkDeviceCapability_Streaming::DeleteMediaSource

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Private/Streaming/LiveLinkDeviceCapability_Streaming.cpp, строка 393 · function

```
void ILiveLinkDeviceCapability_Streaming::DeleteMediaSource()
```

Передаёт управление Impl->SetMediaSource с аргументами nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 393–396

```
395 Вызывает Impl->SetMediaSource(nullptr)
```

<a id="sym-855763"></a>

## ILiveLinkDeviceCapability_Streaming::Init

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Private/Streaming/LiveLinkDeviceCapability_Streaming.cpp, строка 398 · function

```
void ILiveLinkDeviceCapability_Streaming::Init()
```

Передаёт управление Impl->Init без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 398–401

```
400 Вызывает Impl->Init()
```

<a id="sym-855764"></a>

## ILiveLinkDeviceCapability_Streaming::Deinit

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Private/Streaming/LiveLinkDeviceCapability_Streaming.cpp, строка 403 · function

```
void ILiveLinkDeviceCapability_Streaming::Deinit()
```

Передаёт управление Impl->Deinit без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 403–406

```
405 Вызывает Impl->Deinit()
```

<a id="sym-855765"></a>

## FIngestCapability_TakeBaseEvent::FIngestCapability_TakeBaseEvent

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Public/Ingest/IngestCapability_Events.h, строка 12 · function

```
FIngestCapability_TakeBaseEvent::FIngestCapability_TakeBaseEvent(int32 InTakeId,FString InName)
```

AST · строки 12–16

```
13 Инициализирует — : FCaptureEvent(MoveTemp(InName)) , TakeId(InTakeId)
15 Пустое тело функции.
```

<a id="sym-855766"></a>

## FIngestCapability_TakeAddedEvent::FIngestCapability_TakeAddedEvent

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Public/Ingest/IngestCapability_Events.h, строка 25 · function

```
FIngestCapability_TakeAddedEvent::FIngestCapability_TakeAddedEvent(int32 InTakeId)
```

AST · строки 25–28

```
26 Инициализирует — : FIngestCapability_TakeBaseEvent(InTakeId, FString(Name))
27 Пустое тело функции.
```

<a id="sym-855767"></a>

## FIngestCapability_TakeUpdatedEvent::FIngestCapability_TakeUpdatedEvent

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Public/Ingest/IngestCapability_Events.h, строка 35 · function

```
FIngestCapability_TakeUpdatedEvent::FIngestCapability_TakeUpdatedEvent(int32 InTakeId)
```

AST · строки 35–38

```
36 Инициализирует — : FIngestCapability_TakeBaseEvent(InTakeId, FString(Name))
37 Пустое тело функции.
```

<a id="sym-855768"></a>

## FIngestCapability_TakeRemovedEvent::FIngestCapability_TakeRemovedEvent

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Public/Ingest/IngestCapability_Events.h, строка 45 · function

```
FIngestCapability_TakeRemovedEvent::FIngestCapability_TakeRemovedEvent(int32 InTakeId)
```

AST · строки 45–48

```
46 Инициализирует — : FIngestCapability_TakeBaseEvent(InTakeId, FString(Name))
47 Пустое тело функции.
```

<a id="sym-855769"></a>

## FIngestCapability_TakeListResetEvent::FIngestCapability_TakeListResetEvent

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Public/Ingest/IngestCapability_Events.h, строка 55 · function

```
FIngestCapability_TakeListResetEvent::FIngestCapability_TakeListResetEvent(FString InName)
```

AST · строки 55–58

```
56 Инициализирует — : FCaptureEvent(MoveTemp(InName))
57 Пустое тело функции.
```

<a id="sym-855770"></a>

## FIngestCapability_VideoOptions::GENERATED_USTRUCT_BODY

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Public/Ingest/IngestCapability_Options.h, строка 17 · prototype

```
FIngestCapability_VideoOptions::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-855771"></a>

## FIngestCapability_AudioOptions::GENERATED_USTRUCT_BODY

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Public/Ingest/IngestCapability_Options.h, строка 35 · prototype

```
FIngestCapability_AudioOptions::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-855772"></a>

## FIngestCapability_Error::FIngestCapability_Error

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Public/Ingest/IngestCapability_ProcessHandle.h, строка 34 · prototype

```
FIngestCapability_Error::FIngestCapability_Error(ECode InCode,FString InMessage)
```

[Разбор связанной реализации](symbols-0856.md#sym-855680)

<a id="sym-855773"></a>

## FIngestCapability_Error::GetCode

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Public/Ingest/IngestCapability_ProcessHandle.h, строка 36 · prototype

```
ECode FIngestCapability_Error::GetCode() const
```

[Разбор связанной реализации](symbols-0856.md#sym-855681)

<a id="sym-855774"></a>

## FIngestCapability_Error::GetMessage

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Public/Ingest/IngestCapability_ProcessHandle.h, строка 37 · prototype

```
const FString & FIngestCapability_Error::GetMessage() const
```

[Разбор связанной реализации](symbols-0856.md#sym-855682)

<a id="sym-855775"></a>

## ENUM_CLASS_FLAGS

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Public/Ingest/IngestCapability_ProcessHandle.h, строка 56 · prototype

```
ENUM_CLASS_FLAGS(EIngestCapability_ProcessConfig)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-855776"></a>

## DECLARE_DYNAMIC_DELEGATE_TwoParams

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Public/Ingest/IngestCapability_ProcessHandle.h, строка 59 · prototype

```
UDELEGATE () DECLARE_DYNAMIC_DELEGATE_TwoParams(FProcessFinishReporter,const UIngestCapability_ProcessHandle *,ProcessHandle,UIngestCapability_ProcessResult *,IngestProcessResult)
```

Явное объявление · строки 59–59

```
Объявляет одноадресный делегат. Аргументы объявления — (FProcessFinishReporter,const UIngestCapability_ProcessHandle *,ProcessHandle,UIngestCapability_ProcessResult *,IngestProcessResult). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:61  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-855777"></a>

## DECLARE_DYNAMIC_DELEGATE_TwoParams

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Public/Ingest/IngestCapability_ProcessHandle.h, строка 60 · prototype

```
DECLARE_DYNAMIC_DELEGATE_TwoParams(FProcessProgressReporter,const UIngestCapability_ProcessHandle *,ProcessHandle,double,Progress)
```

Явное объявление · строки 60–60

```
Объявляет одноадресный делегат. Аргументы объявления — (FProcessProgressReporter,const UIngestCapability_ProcessHandle *,ProcessHandle,double,Progress). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:61  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-855778"></a>

## UIngestCapability_ProcessResult::IsValid

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Public/Ingest/IngestCapability_ProcessHandle.h, строка 79 · prototype

```
bool UIngestCapability_ProcessResult::IsValid() const
```

[Разбор связанной реализации](symbols-0856.md#sym-855693)

<a id="sym-855779"></a>

## UIngestCapability_ProcessResult::IsError

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Public/Ingest/IngestCapability_ProcessHandle.h, строка 82 · prototype

```
bool UIngestCapability_ProcessResult::IsError() const
```

[Разбор связанной реализации](symbols-0856.md#sym-855694)

<a id="sym-855780"></a>

## UIngestCapability_ProcessResult::Success

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Public/Ingest/IngestCapability_ProcessHandle.h, строка 84 · prototype

```
UIngestCapability_ProcessResult * UIngestCapability_ProcessResult::Success()
```

[Разбор связанной реализации](symbols-0856.md#sym-855695)

<a id="sym-855781"></a>

## UIngestCapability_ProcessResult::Error

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Public/Ingest/IngestCapability_ProcessHandle.h, строка 85 · prototype

```
UIngestCapability_ProcessResult * UIngestCapability_ProcessResult::Error(FText InMessage,int32 InCode=-1)
```

[Разбор связанной реализации](symbols-0856.md#sym-855696)

<a id="sym-855782"></a>

## FIngestCapability_ProcessContext::FPrivateToken::FPrivateToken

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Public/Ingest/IngestCapability_ProcessHandle.h, строка 92 · prototype

```
FIngestCapability_ProcessContext::FPrivateToken::FPrivateToken()
```

Явное объявление · строки 92–92

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-855783"></a>

## FIngestCapability_ProcessContext::FIngestCapability_ProcessContext

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Public/Ingest/IngestCapability_ProcessHandle.h, строка 96 · prototype

```
FIngestCapability_ProcessContext::FIngestCapability_ProcessContext(int32 InTakeId,EIngestCapability_ProcessConfig InProcessConfig,class ILiveLinkDeviceCapability_Ingest * InOwner,FPrivateToken)
```

[Разбор связанной реализации](symbols-0856.md#sym-855683)

<a id="sym-855784"></a>

## FIngestCapability_ProcessContext::IsDone

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Public/Ingest/IngestCapability_ProcessHandle.h, строка 101 · prototype

```
bool FIngestCapability_ProcessContext::IsDone() const
```

[Разбор связанной реализации](symbols-0856.md#sym-855684)

<a id="sym-855785"></a>

## UIngestCapability_ProcessHandle::GetTakeId

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Public/Ingest/IngestCapability_ProcessHandle.h, строка 133 · prototype

```
int32 UIngestCapability_ProcessHandle::GetTakeId() const
```

[Разбор связанной реализации](symbols-0856.md#sym-855687)

<a id="sym-855786"></a>

## UIngestCapability_ProcessHandle::IsDone

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Public/Ingest/IngestCapability_ProcessHandle.h, строка 136 · prototype

```
bool UIngestCapability_ProcessHandle::IsDone() const
```

[Разбор связанной реализации](symbols-0856.md#sym-855688)

<a id="sym-855787"></a>

## UIngestCapability_ProcessHandle::OnProcessFinishReporterDynamic

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Public/Ingest/IngestCapability_ProcessHandle.h, строка 139 · prototype

```
FProcessFinishReporter & UIngestCapability_ProcessHandle::OnProcessFinishReporterDynamic()
```

[Разбор связанной реализации](symbols-0856.md#sym-855689)

<a id="sym-855788"></a>

## UIngestCapability_ProcessHandle::OnProcessFinishReporter

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Public/Ingest/IngestCapability_ProcessHandle.h, строка 141 · prototype

```
FIngestProcessFinishReporter & UIngestCapability_ProcessHandle::OnProcessFinishReporter()
```

[Разбор связанной реализации](symbols-0856.md#sym-855690)

<a id="sym-855789"></a>

## UIngestCapability_ProcessHandle::OnProcessProgressReporterDynamic

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Public/Ingest/IngestCapability_ProcessHandle.h, строка 144 · prototype

```
FProcessProgressReporter & UIngestCapability_ProcessHandle::OnProcessProgressReporterDynamic()
```

[Разбор связанной реализации](symbols-0856.md#sym-855691)

<a id="sym-855790"></a>

## UIngestCapability_ProcessHandle::OnProcessProgressReporter

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Public/Ingest/IngestCapability_ProcessHandle.h, строка 146 · prototype

```
FIngestProcessProgressReporter & UIngestCapability_ProcessHandle::OnProcessProgressReporter()
```

[Разбор связанной реализации](symbols-0856.md#sym-855692)

<a id="sym-855791"></a>

## UIngestCapability_ProcessHandle::UIngestCapability_ProcessHandle

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Public/Ingest/IngestCapability_ProcessHandle.h, строка 150 · prototype

```
UIngestCapability_ProcessHandle::UIngestCapability_ProcessHandle()
```

[Разбор связанной реализации](symbols-0856.md#sym-855685)

<a id="sym-855792"></a>

## UIngestCapability_ProcessHandle::Initialize

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Public/Ingest/IngestCapability_ProcessHandle.h, строка 152 · prototype

```
void UIngestCapability_ProcessHandle::Initialize(TUniquePtr<FIngestCapability_ProcessContext> InContext)
```

[Разбор связанной реализации](symbols-0856.md#sym-855686)

<a id="sym-855793"></a>

## UIngestCapability_TakeInformation::GetDateTimeString

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Public/Ingest/IngestCapability_TakeInformation.h, строка 32 · function

```
FString UIngestCapability_TakeInformation::GetDateTimeString() const
```

Возвращает результат DateTime.ToIso8601 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает DateTime.ToIso8601()
```

<a id="sym-855794"></a>

## DECLARE_DYNAMIC_DELEGATE_OneParam

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Public/Ingest/IngestCapability_UpdateTakeList.h, строка 14 · prototype

```
UDELEGATE () DECLARE_DYNAMIC_DELEGATE_OneParam(FUpdateTakeListCallback,TArray<int32>,TakeIdentifiers)
```

Явное объявление · строки 14–14

```
Объявляет одноадресный делегат. Аргументы объявления — (FUpdateTakeListCallback,TArray<int32>,TakeIdentifiers). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:52  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-855795"></a>

## ULiveLinkDeviceCapability_Ingest::ULiveLinkDeviceCapability_Ingest

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Public/Ingest/LiveLinkDeviceCapability_Ingest.h, строка 29 · function

```
ULiveLinkDeviceCapability_Ingest::ULiveLinkDeviceCapability_Ingest()
```

AST · строки 29–32

```
30 Инициализирует — : Column_IngestSupport(RegisterTableColumn("IngestSupport"))
31 Пустое тело функции.
```

<a id="sym-855796"></a>

## ULiveLinkDeviceCapability_Ingest::GenerateHeaderForColumn

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Public/Ingest/LiveLinkDeviceCapability_Ingest.h, строка 34 · prototype

```
SHeaderRow::FColumn::FArguments & ULiveLinkDeviceCapability_Ingest::GenerateHeaderForColumn(const FName InColumnId,SHeaderRow::FColumn::FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0856.md#sym-855697)

<a id="sym-855797"></a>

## ULiveLinkDeviceCapability_Ingest::GenerateWidgetForColumn

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Public/Ingest/LiveLinkDeviceCapability_Ingest.h, строка 35 · prototype

```
TSharedPtr<SWidget> ULiveLinkDeviceCapability_Ingest::GenerateWidgetForColumn(const FName InColumnId,const FLiveLinkDeviceWidgetArguments & InArgs,ULiveLinkDevice * InDevice)
```

[Разбор связанной реализации](symbols-0856.md#sym-855698)

<a id="sym-855798"></a>

## ILiveLinkDeviceCapability_Ingest::ILiveLinkDeviceCapability_Ingest

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Public/Ingest/LiveLinkDeviceCapability_Ingest.h, строка 48 · prototype

```
ILiveLinkDeviceCapability_Ingest::ILiveLinkDeviceCapability_Ingest()
```

[Разбор связанной реализации](symbols-0856.md#sym-855700)

<a id="sym-855799"></a>

## ILiveLinkDeviceCapability_Ingest::CreateIngestProcess

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Public/Ingest/LiveLinkDeviceCapability_Ingest.h, строка 51 · prototype

```
UIngestCapability_ProcessHandle * ILiveLinkDeviceCapability_Ingest::CreateIngestProcess(int32 InTakeId,EIngestCapability_ProcessConfig InProcessConfig)
```

Явное объявление · строки 51–51

```
51 Событие ILiveLinkDeviceCapability_Ingest::CreateIngestProcess допускает переопределение в Blueprint. Нативная точка реализации — CreateIngestProcess_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0856.md#sym-855701)

<a id="sym-855800"></a>

## ILiveLinkDeviceCapability_Ingest::RunIngestProcess

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Public/Ingest/LiveLinkDeviceCapability_Ingest.h, строка 54 · prototype

```
void ILiveLinkDeviceCapability_Ingest::RunIngestProcess(UIngestCapability_ProcessHandle * InProcessHandle,const UIngestCapability_Options * InOptions)
```

Явное объявление · строки 54–54

```
54 Событие ILiveLinkDeviceCapability_Ingest::RunIngestProcess допускает переопределение в Blueprint. Нативная точка реализации — RunIngestProcess_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0856.md#sym-855702)

<a id="sym-855801"></a>

## ILiveLinkDeviceCapability_Ingest::CancelIngestProcess

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Public/Ingest/LiveLinkDeviceCapability_Ingest.h, строка 57 · prototype

```
void ILiveLinkDeviceCapability_Ingest::CancelIngestProcess(const UIngestCapability_ProcessHandle * InProcessHandle)
```

Явное объявление · строки 57–57

```
57 Событие ILiveLinkDeviceCapability_Ingest::CancelIngestProcess допускает переопределение в Blueprint. Нативная точка реализации — CancelIngestProcess_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

<a id="sym-855802"></a>

## ILiveLinkDeviceCapability_Ingest::UpdateTakeList

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Public/Ingest/LiveLinkDeviceCapability_Ingest.h, строка 60 · prototype

```
void ILiveLinkDeviceCapability_Ingest::UpdateTakeList(UIngestCapability_UpdateTakeListCallback * InCallback)
```

Явное объявление · строки 60–60

```
60 Событие ILiveLinkDeviceCapability_Ingest::UpdateTakeList допускает переопределение в Blueprint. Нативная точка реализации — UpdateTakeList_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0856.md#sym-855704)

<a id="sym-855803"></a>

## ILiveLinkDeviceCapability_Ingest::RequestAbortUpdateTakeList

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Public/Ingest/LiveLinkDeviceCapability_Ingest.h, строка 63 · prototype

```
void ILiveLinkDeviceCapability_Ingest::RequestAbortUpdateTakeList()
```

Явное объявление · строки 63–63

```
63 Событие ILiveLinkDeviceCapability_Ingest::RequestAbortUpdateTakeList допускает переопределение в Blueprint. Нативная точка реализации — RequestAbortUpdateTakeList_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0856.md#sym-855705)

<a id="sym-855804"></a>

## ILiveLinkDeviceCapability_Ingest::GetTakeInformation

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Public/Ingest/LiveLinkDeviceCapability_Ingest.h, строка 66 · prototype

```
UIngestCapability_TakeInformation * ILiveLinkDeviceCapability_Ingest::GetTakeInformation(int32 InTakeId) const
```

Явное объявление · строки 66–66

```
66 Событие ILiveLinkDeviceCapability_Ingest::GetTakeInformation допускает переопределение в Blueprint. Нативная точка реализации — GetTakeInformation_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0856.md#sym-855706)

<a id="sym-855805"></a>

## ILiveLinkDeviceCapability_Ingest::GetTakeIdentifiers

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Public/Ingest/LiveLinkDeviceCapability_Ingest.h, строка 69 · prototype

```
TArray<int32> ILiveLinkDeviceCapability_Ingest::GetTakeIdentifiers() const
```

Явное объявление · строки 69–69

```
69 Событие ILiveLinkDeviceCapability_Ingest::GetTakeIdentifiers допускает переопределение в Blueprint. Нативная точка реализации — GetTakeIdentifiers_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0856.md#sym-855707)

<a id="sym-855806"></a>

## ILiveLinkDeviceCapability_Ingest::CreateIngestProcess_Implementation

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Public/Ingest/LiveLinkDeviceCapability_Ingest.h, строка 71 · prototype

```
UIngestCapability_ProcessHandle * ILiveLinkDeviceCapability_Ingest::CreateIngestProcess_Implementation(int32 InTakeId,EIngestCapability_ProcessConfig InProcessConfig)
```

[Разбор связанной реализации](symbols-0856.md#sym-855701)

<a id="sym-855807"></a>

## ILiveLinkDeviceCapability_Ingest::RunIngestProcess_Implementation

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Public/Ingest/LiveLinkDeviceCapability_Ingest.h, строка 72 · prototype

```
void ILiveLinkDeviceCapability_Ingest::RunIngestProcess_Implementation(UIngestCapability_ProcessHandle * InProcessHandle,const UIngestCapability_Options * InOptions)
```

[Разбор связанной реализации](symbols-0856.md#sym-855702)

<a id="sym-855808"></a>

## ILiveLinkDeviceCapability_Ingest::CancelIngestProcess_Implementation

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Public/Ingest/LiveLinkDeviceCapability_Ingest.h, строка 73 · prototype

```
void ILiveLinkDeviceCapability_Ingest::CancelIngestProcess_Implementation(const UIngestCapability_ProcessHandle * InProcessHandle)
```

Явное объявление · строки 73–73

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-855809"></a>

## ILiveLinkDeviceCapability_Ingest::UpdateTakeList_Implementation

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Public/Ingest/LiveLinkDeviceCapability_Ingest.h, строка 75 · prototype

```
void ILiveLinkDeviceCapability_Ingest::UpdateTakeList_Implementation(UIngestCapability_UpdateTakeListCallback * InCallback)
```

[Разбор связанной реализации](symbols-0856.md#sym-855704)

<a id="sym-855810"></a>

## ILiveLinkDeviceCapability_Ingest::RequestAbortUpdateTakeList_Implementation

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Public/Ingest/LiveLinkDeviceCapability_Ingest.h, строка 76 · prototype

```
void ILiveLinkDeviceCapability_Ingest::RequestAbortUpdateTakeList_Implementation()
```

[Разбор связанной реализации](symbols-0856.md#sym-855705)

<a id="sym-855811"></a>

## ILiveLinkDeviceCapability_Ingest::GetTakeInformation_Implementation

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Public/Ingest/LiveLinkDeviceCapability_Ingest.h, строка 78 · prototype

```
UIngestCapability_TakeInformation * ILiveLinkDeviceCapability_Ingest::GetTakeInformation_Implementation(int32 InTakeId) const
```

[Разбор связанной реализации](symbols-0856.md#sym-855706)

<a id="sym-855812"></a>

## ILiveLinkDeviceCapability_Ingest::GetTakeIdentifiers_Implementation

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Public/Ingest/LiveLinkDeviceCapability_Ingest.h, строка 79 · prototype

```
TArray<int32> ILiveLinkDeviceCapability_Ingest::GetTakeIdentifiers_Implementation() const
```

[Разбор связанной реализации](symbols-0856.md#sym-855707)

<a id="sym-855813"></a>

## ILiveLinkDeviceCapability_Ingest::GetTakeMetadata

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Public/Ingest/LiveLinkDeviceCapability_Ingest.h, строка 81 · prototype

```
TOptional<FTakeMetadata> ILiveLinkDeviceCapability_Ingest::GetTakeMetadata(int32 InTakeId) const
```

[Разбор связанной реализации](symbols-0856.md#sym-855708)

<a id="sym-855814"></a>

## ILiveLinkDeviceCapability_Ingest::ExecuteProcessFinishedReporter

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Public/Ingest/LiveLinkDeviceCapability_Ingest.h, строка 85 · prototype

```
void ILiveLinkDeviceCapability_Ingest::ExecuteProcessFinishedReporter(const UIngestCapability_ProcessHandle * InProcessHandle,TValueOrError<void,FIngestCapability_Error> InMaybeError)
```

[Разбор связанной реализации](symbols-0856.md#sym-855709)

<a id="sym-855815"></a>

## ILiveLinkDeviceCapability_Ingest::ExecuteProcessProgressReporter

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Public/Ingest/LiveLinkDeviceCapability_Ingest.h, строка 86 · prototype

```
void ILiveLinkDeviceCapability_Ingest::ExecuteProcessProgressReporter(const UIngestCapability_ProcessHandle * InProcessHandle,double InProgress)
```

[Разбор связанной реализации](symbols-0856.md#sym-855710)

<a id="sym-855816"></a>

## ILiveLinkDeviceCapability_Ingest::ExecuteUpdateTakeListCallback

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Public/Ingest/LiveLinkDeviceCapability_Ingest.h, строка 87 · prototype

```
void ILiveLinkDeviceCapability_Ingest::ExecuteUpdateTakeListCallback(UIngestCapability_UpdateTakeListCallback * InCallback,const TArray<int32> & InTakeIdentifiers)
```

[Разбор связанной реализации](symbols-0856.md#sym-855712)

<a id="sym-855817"></a>

## ILiveLinkDeviceCapability_Ingest::AddTake

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Public/Ingest/LiveLinkDeviceCapability_Ingest.h, строка 89 · prototype

```
int32 ILiveLinkDeviceCapability_Ingest::AddTake(FTakeMetadata InTakeMetadata)
```

[Разбор связанной реализации](symbols-0856.md#sym-855713)

<a id="sym-855818"></a>

## ILiveLinkDeviceCapability_Ingest::RemoveTake

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Public/Ingest/LiveLinkDeviceCapability_Ingest.h, строка 90 · prototype

```
void ILiveLinkDeviceCapability_Ingest::RemoveTake(int32 InTakeId)
```

[Разбор связанной реализации](symbols-0856.md#sym-855714)

<a id="sym-855819"></a>

## ILiveLinkDeviceCapability_Ingest::RemoveAllTakes

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Public/Ingest/LiveLinkDeviceCapability_Ingest.h, строка 91 · prototype

```
void ILiveLinkDeviceCapability_Ingest::RemoveAllTakes()
```

[Разбор связанной реализации](symbols-0856.md#sym-855715)

<a id="sym-855820"></a>

## ILiveLinkDeviceCapability_Ingest::UpdateTake

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Public/Ingest/LiveLinkDeviceCapability_Ingest.h, строка 92 · prototype

```
bool ILiveLinkDeviceCapability_Ingest::UpdateTake(int32 InTakeId,FTakeMetadata InTakeMetadata)
```

[Разбор связанной реализации](symbols-0856.md#sym-855716)

<a id="sym-855821"></a>

## ILiveLinkDeviceCapability_Ingest::IsUpdateTakeListAbortRequested

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Public/Ingest/LiveLinkDeviceCapability_Ingest.h, строка 93 · prototype

```
bool ILiveLinkDeviceCapability_Ingest::IsUpdateTakeListAbortRequested() const
```

[Разбор связанной реализации](symbols-0856.md#sym-855717)

<a id="sym-855822"></a>

## ILiveLinkDeviceCapability_Ingest::ExecuteProcessTotalProgressReporter

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Public/Ingest/LiveLinkDeviceCapability_Ingest.h, строка 97 · prototype

```
void ILiveLinkDeviceCapability_Ingest::ExecuteProcessTotalProgressReporter(const UIngestCapability_ProcessHandle * InProcessHandle,double InProgress)
```

[Разбор связанной реализации](symbols-0856.md#sym-855711)

<a id="sym-855823"></a>

## ILiveLinkDeviceCapability_Ingest::RunIngestProcess

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Public/Ingest/LiveLinkDeviceCapability_Ingest.h, строка 99 · prototype

```
void ILiveLinkDeviceCapability_Ingest::RunIngestProcess(const UIngestCapability_ProcessHandle * InProcessHandle)
```

[Разбор связанной реализации](symbols-0856.md#sym-855718)

<a id="sym-855824"></a>

## ILiveLinkDeviceCapability_Ingest::RunDownloadTake

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Public/Ingest/LiveLinkDeviceCapability_Ingest.h, строка 101 · prototype

```
void ILiveLinkDeviceCapability_Ingest::RunDownloadTake(const UIngestCapability_ProcessHandle * InProcessHandle,const UIngestCapability_Options * InIngestOptions)
```

Явное объявление · строки 101–101

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-855825"></a>

## ILiveLinkDeviceCapability_Ingest::RunConvertAndUploadTake

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Public/Ingest/LiveLinkDeviceCapability_Ingest.h, строка 102 · prototype

```
void ILiveLinkDeviceCapability_Ingest::RunConvertAndUploadTake(const UIngestCapability_ProcessHandle * InProcessHandle,const UIngestCapability_Options * InIngestOptions)
```

Явное объявление · строки 102–102

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-855826"></a>

## ILiveLinkDeviceCapability_Ingest::RunUpdateTakeList

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Public/Ingest/LiveLinkDeviceCapability_Ingest.h, строка 103 · prototype

```
void ILiveLinkDeviceCapability_Ingest::RunUpdateTakeList(UIngestCapability_UpdateTakeListCallback * InCallback)
```

Явное объявление · строки 103–103

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-855827"></a>

## ULiveLinkDeviceCapability_Streaming::ULiveLinkDeviceCapability_Streaming

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Public/Streaming/LiveLinkDeviceCapability_Streaming.h, строка 19 · prototype

```
ULiveLinkDeviceCapability_Streaming::ULiveLinkDeviceCapability_Streaming()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-855828"></a>

## ULiveLinkDeviceCapability_Streaming::OnDeviceSubsystemInitialized

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Public/Streaming/LiveLinkDeviceCapability_Streaming.h, строка 22 · prototype

```
void ULiveLinkDeviceCapability_Streaming::OnDeviceSubsystemInitialized()
```

[Разбор связанной реализации](symbols-0856.md#sym-855720)

Комментарий исходника

```
Called at completion of Live Link device subsystem initialization.
```

<a id="sym-855829"></a>

## ULiveLinkDeviceCapability_Streaming::OnDeviceSubsystemDeinitializing

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Public/Streaming/LiveLinkDeviceCapability_Streaming.h, строка 25 · prototype

```
void ULiveLinkDeviceCapability_Streaming::OnDeviceSubsystemDeinitializing()
```

[Разбор связанной реализации](symbols-0856.md#sym-855721)

Комментарий исходника

```
Called at the beginning of Live Link device subsystem de-initialization.
```

<a id="sym-855830"></a>

## ULiveLinkDeviceCapability_Streaming::GenerateHeaderForColumn

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Public/Streaming/LiveLinkDeviceCapability_Streaming.h, строка 27 · prototype

```
SHeaderRow::FColumn::FArguments & ULiveLinkDeviceCapability_Streaming::GenerateHeaderForColumn(const FName InColumnId,SHeaderRow::FColumn::FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0856.md#sym-855722)

<a id="sym-855831"></a>

## ULiveLinkDeviceCapability_Streaming::GenerateWidgetForColumn

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Public/Streaming/LiveLinkDeviceCapability_Streaming.h, строка 28 · prototype

```
TSharedPtr<SWidget> ULiveLinkDeviceCapability_Streaming::GenerateWidgetForColumn(const FName InColumnId,const FLiveLinkDeviceWidgetArguments & InArgs,ULiveLinkDevice * InDevice)
```

[Разбор связанной реализации](symbols-0856.md#sym-855723)

<a id="sym-855832"></a>

## ULiveLinkDeviceCapability_Streaming::OnDeviceAdded

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Public/Streaming/LiveLinkDeviceCapability_Streaming.h, строка 32 · prototype

```
void ULiveLinkDeviceCapability_Streaming::OnDeviceAdded(FGuid InGuid,ULiveLinkDevice * InDevice)
```

[Разбор связанной реализации](symbols-0856.md#sym-855724)

<a id="sym-855833"></a>

## ULiveLinkDeviceCapability_Streaming::OnDeviceRemoved

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Public/Streaming/LiveLinkDeviceCapability_Streaming.h, строка 33 · prototype

```
void ULiveLinkDeviceCapability_Streaming::OnDeviceRemoved(FGuid InGuid,ULiveLinkDevice * InDevice)
```

[Разбор связанной реализации](symbols-0856.md#sym-855725)

<a id="sym-855834"></a>

## ILiveLinkDeviceCapability_Streaming::ILiveLinkDeviceCapability_Streaming

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Public/Streaming/LiveLinkDeviceCapability_Streaming.h, строка 43 · prototype

```
ILiveLinkDeviceCapability_Streaming::ILiveLinkDeviceCapability_Streaming()
```

[Разбор связанной реализации](symbols-0856.md#sym-855755)

<a id="sym-855835"></a>

## ILiveLinkDeviceCapability_Streaming::StartStreaming

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Public/Streaming/LiveLinkDeviceCapability_Streaming.h, строка 46 · prototype

```
void ILiveLinkDeviceCapability_Streaming::StartStreaming()
```

Явное объявление · строки 46–46

```
46 Событие ILiveLinkDeviceCapability_Streaming::StartStreaming допускает переопределение в Blueprint. Нативная точка реализации — StartStreaming_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0856.md#sym-855756)

<a id="sym-855836"></a>

## ILiveLinkDeviceCapability_Streaming::StartStreaming_Implementation

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Public/Streaming/LiveLinkDeviceCapability_Streaming.h, строка 47 · prototype

```
void ILiveLinkDeviceCapability_Streaming::StartStreaming_Implementation()
```

[Разбор связанной реализации](symbols-0856.md#sym-855756)

<a id="sym-855837"></a>

## ILiveLinkDeviceCapability_Streaming::StopStreaming

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Public/Streaming/LiveLinkDeviceCapability_Streaming.h, строка 50 · prototype

```
void ILiveLinkDeviceCapability_Streaming::StopStreaming()
```

Явное объявление · строки 50–50

```
50 Событие ILiveLinkDeviceCapability_Streaming::StopStreaming допускает переопределение в Blueprint. Нативная точка реализации — StopStreaming_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0856.md#sym-855757)

<a id="sym-855838"></a>

## ILiveLinkDeviceCapability_Streaming::StopStreaming_Implementation

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Public/Streaming/LiveLinkDeviceCapability_Streaming.h, строка 51 · prototype

```
void ILiveLinkDeviceCapability_Streaming::StopStreaming_Implementation()
```

[Разбор связанной реализации](symbols-0856.md#sym-855757)

<a id="sym-855839"></a>

## ILiveLinkDeviceCapability_Streaming::IsStreaming

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Public/Streaming/LiveLinkDeviceCapability_Streaming.h, строка 54 · prototype

```
bool ILiveLinkDeviceCapability_Streaming::IsStreaming() const
```

Явное объявление · строки 54–54

```
54 Событие ILiveLinkDeviceCapability_Streaming::IsStreaming допускает переопределение в Blueprint. Нативная точка реализации — IsStreaming_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0856.md#sym-855758)

<a id="sym-855840"></a>

## ILiveLinkDeviceCapability_Streaming::IsStreaming_Implementation

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Public/Streaming/LiveLinkDeviceCapability_Streaming.h, строка 55 · prototype

```
bool ILiveLinkDeviceCapability_Streaming::IsStreaming_Implementation() const
```

[Разбор связанной реализации](symbols-0856.md#sym-855758)

<a id="sym-855841"></a>

## ILiveLinkDeviceCapability_Streaming::GetMediaSource

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Public/Streaming/LiveLinkDeviceCapability_Streaming.h, строка 58 · prototype

```
class:UMediaSource * ILiveLinkDeviceCapability_Streaming::GetMediaSource() const
```

Явное объявление · строки 58–58

```
58 Событие ILiveLinkDeviceCapability_Streaming::GetMediaSource допускает переопределение в Blueprint. Нативная точка реализации — GetMediaSource_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0856.md#sym-855759)

<a id="sym-855842"></a>

## ILiveLinkDeviceCapability_Streaming::GetMediaSource_Implementation

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Public/Streaming/LiveLinkDeviceCapability_Streaming.h, строка 59 · prototype

```
class:UMediaSource * ILiveLinkDeviceCapability_Streaming::GetMediaSource_Implementation() const
```

[Разбор связанной реализации](symbols-0856.md#sym-855759)

<a id="sym-855843"></a>

## ILiveLinkDeviceCapability_Streaming::SetMediaSourceName

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Public/Streaming/LiveLinkDeviceCapability_Streaming.h, строка 63 · prototype

```
void ILiveLinkDeviceCapability_Streaming::SetMediaSourceName(const FString & InName)
```

[Разбор связанной реализации](symbols-0856.md#sym-855760)

<a id="sym-855844"></a>

## ILiveLinkDeviceCapability_Streaming::SetMediaSource

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Public/Streaming/LiveLinkDeviceCapability_Streaming.h, строка 64 · prototype

```
void ILiveLinkDeviceCapability_Streaming::SetMediaSource(class UMediaSource * InMediaSource)
```

[Разбор связанной реализации](symbols-0856.md#sym-855761)

<a id="sym-855845"></a>

## ILiveLinkDeviceCapability_Streaming::DeleteMediaSource

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Public/Streaming/LiveLinkDeviceCapability_Streaming.h, строка 65 · prototype

```
void ILiveLinkDeviceCapability_Streaming::DeleteMediaSource()
```

[Разбор связанной реализации](symbols-0856.md#sym-855762)

<a id="sym-855846"></a>

## ILiveLinkDeviceCapability_Streaming::Init

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Public/Streaming/LiveLinkDeviceCapability_Streaming.h, строка 69 · prototype

```
void ILiveLinkDeviceCapability_Streaming::Init()
```

[Разбор связанной реализации](symbols-0856.md#sym-855763)

<a id="sym-855847"></a>

## ILiveLinkDeviceCapability_Streaming::Deinit

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/Public/Streaming/LiveLinkDeviceCapability_Streaming.h, строка 70 · prototype

```
void ILiveLinkDeviceCapability_Streaming::Deinit()
```

[Разбор связанной реализации](symbols-0856.md#sym-855764)

<a id="sym-855848"></a>

## UE::CaptureManager::ToMediaPixelFormat

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Internal/CaptureManagerConversionTypes.cpp, строка 8 · function

```
EMediaTexturePixelFormat UE::CaptureManager::ToMediaPixelFormat(ECaptureManagerPixelFormat InPixelFormat)
```

AST · строки 8–27

```
10 Выбор ветви — switch (InPixelFormat)
12   Ветка ECaptureManagerPixelFormat::U8_RGB
12     Возвращает EMediaTexturePixelFormat::U8_RGB
13   Ветка ECaptureManagerPixelFormat::U8_BGR
13     Возвращает EMediaTexturePixelFormat::U8_BGR
14   Ветка ECaptureManagerPixelFormat::U8_RGBA
14     Возвращает EMediaTexturePixelFormat::U8_RGBA
15   Ветка ECaptureManagerPixelFormat::U8_BGRA
15     Возвращает EMediaTexturePixelFormat::U8_BGRA
16   Ветка ECaptureManagerPixelFormat::U8_I444
16     Возвращает EMediaTexturePixelFormat::U8_I444
17   Ветка ECaptureManagerPixelFormat::U8_I420
17     Возвращает EMediaTexturePixelFormat::U8_I420
18   Ветка ECaptureManagerPixelFormat::U8_NV12
18     Возвращает EMediaTexturePixelFormat::U8_NV12
19   Ветка ECaptureManagerPixelFormat::U8_Mono
19     Возвращает EMediaTexturePixelFormat::U8_Mono
20   Ветка ECaptureManagerPixelFormat::U16_Mono
20     Возвращает EMediaTexturePixelFormat::U16_Mono
21   Ветка ECaptureManagerPixelFormat::F_Mono
21     Возвращает EMediaTexturePixelFormat::F_Mono
22   Ветка ECaptureManagerPixelFormat::Undefined
23   Ветка default
24     Вызывает check(false)
25     Возвращает EMediaTexturePixelFormat::Undefined
```

<a id="sym-855849"></a>

## UE::CaptureManager::ToMediaOrientation

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Internal/CaptureManagerConversionTypes.cpp, строка 29 · function

```
EMediaOrientation UE::CaptureManager::ToMediaOrientation(ECaptureManagerRotation InRotation)
```

AST · строки 29–44

```
31 Выбор ветви — switch (InRotation)
33   Ветка ECaptureManagerRotation::CW_90
33     Возвращает EMediaOrientation::CW90
34   Ветка ECaptureManagerRotation::CW_180
34     Возвращает EMediaOrientation::CW180
35   Ветка ECaptureManagerRotation::CW_270
35     Возвращает EMediaOrientation::CW270
36   Ветка ECaptureManagerRotation::None
36     Возвращает EMediaOrientation::Original
37   Ветка ECaptureManagerRotation::Auto
38     Вызывает ensureMsgf(false, TEXT("ToMediaOrientation does not support Auto"))
39     Возвращает EMediaOrientation::Original
40   Ветка default
41     Вызывает ensureMsgf(false, TEXT("ToMediaOrientation: unhandled rotation value %d"), static_cast<uint8>(InRotation))
42     Возвращает EMediaOrientation::Original
```

<a id="sym-855850"></a>

## UE::CaptureManager::ToUprightRotation

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Internal/CaptureManagerConversionTypes.cpp, строка 46 · function

```
EMediaOrientation UE::CaptureManager::ToUprightRotation(FTakeMetadata::FVideo::EOrientation InOrientation)
```

AST · строки 46–57

```
48 Выбор ветви — switch (InOrientation)
50   Ветка FTakeMetadata::FVideo::EOrientation::CW90
50     Возвращает EMediaOrientation::CW270
51   Ветка FTakeMetadata::FVideo::EOrientation::CW180
51     Возвращает EMediaOrientation::CW180
52   Ветка FTakeMetadata::FVideo::EOrientation::CW270
52     Возвращает EMediaOrientation::CW90
53   Ветка FTakeMetadata::FVideo::EOrientation::Original
54   Ветка default
55     Возвращает EMediaOrientation::Original
```

<a id="sym-855851"></a>

## UE::CaptureManager::ToMediaPixelFormat

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Internal/CaptureManagerConversionTypes.h, строка 49 · prototype

```
UE_API EMediaTexturePixelFormat UE::CaptureManager::ToMediaPixelFormat(ECaptureManagerPixelFormat InPixelFormat)
```

[Разбор связанной реализации](symbols-0856.md#sym-855848)

Комментарий исходника

```
Maps ECaptureManagerPixelFormat to the Core media pipeline type.
```

<a id="sym-855852"></a>

## UE::CaptureManager::ToMediaOrientation

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Internal/CaptureManagerConversionTypes.h, строка 52 · prototype

```
UE_API EMediaOrientation UE::CaptureManager::ToMediaOrientation(ECaptureManagerRotation InRotation)
```

[Разбор связанной реализации](symbols-0856.md#sym-855849)

Комментарий исходника

```
Maps ECaptureManagerRotation to the Core media pipeline type.
```

<a id="sym-855853"></a>

## UE::CaptureManager::ToUprightRotation

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Internal/CaptureManagerConversionTypes.h, строка 55 · prototype

```
UE_API EMediaOrientation UE::CaptureManager::ToUprightRotation(FTakeMetadata::FVideo::EOrientation InOrientation)
```

[Разбор связанной реализации](symbols-0856.md#sym-855850)

Комментарий исходника

```
Converts a sensor capture orientation to the image rotation needed to display it upright.
```

<a id="sym-855854"></a>

## FCaptureDataConverter::FCaptureDataConverter

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Private/CaptureDataConverter.cpp, строка 14 · function

```
FCaptureDataConverter::FCaptureDataConverter()
```

AST · строки 14–17

```
15 Инициализирует — : Pipeline(MakeShared<FCaptureManagerPipeline>(EPipelineExecutionPolicy::Asynchronous))
16 Пустое тело функции.
```

<a id="sym-855855"></a>

## FCaptureDataConverter::~FCaptureDataConverter

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Private/CaptureDataConverter.cpp, строка 19 · function

```
FCaptureDataConverter::~FCaptureDataConverter()
```

Передаёт управление Pipeline->Cancel без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 19–22

```
21 Вызывает Pipeline->Cancel()
```

<a id="sym-855856"></a>

## FCaptureDataConverter::AddCustomNode

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Private/CaptureDataConverter.cpp, строка 24 · function

```
void FCaptureDataConverter::AddCustomNode(TSharedPtr<FCaptureConvertCustomData> InCustomNode)
```

AST · строки 24–27

```
26 Вызывает CustomNodes.Add(MoveTemp(InCustomNode))
```

<a id="sym-855857"></a>

## FCaptureDataConverter::AddSyncNode

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Private/CaptureDataConverter.cpp, строка 29 · function

```
void FCaptureDataConverter::AddSyncNode(TSharedPtr<FCaptureConvertCustomData> InCustomNode)
```

AST · строки 29–32

```
31 Вызывает SyncNodes.Add(MoveTemp(InCustomNode))
```

<a id="sym-855858"></a>

## FCaptureDataConverter::Run

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Private/CaptureDataConverter.cpp, строка 34 · function

```
FCaptureDataConverterResult<void> FCaptureDataConverter::Run(FCaptureDataConverterParams InParams,FProgressReporter InProgressReporter)
```

AST · строки 34–182

```
36 Объявляет — using namespace UE::CaptureManager;
38 Объявляет — const FTakeMetadata& TakeMetadata = InParams.TakeMetadata;
40 Объявляет — FTaskProgress::FProgressReporter ProgressReporter = FTaskProgress::FProgressReporter::CreateLambda([this, ProgressReporter = MoveTemp(InProgressReporter)](float InProgress) { ProgressReporter.ExecuteIfBound(InProgress); });
45 Объявляет — const uint32 NumberOfTasks = TakeMetadata.Video.Num() + TakeMetadata.Audio.Num() + TakeMetadata.Depth.Num() + TakeMetadata.Calibration.Num();
47 Объявляет — TSharedPtr<FTaskProgress> TaskProgress = MakeShared<FTaskProgress>(NumberOfTasks, MoveTemp(ProgressReporter));
50 Объявляет — FCaptureConvertDataNodeParams NodeParams;
51 Записывает в NodeParams.TaskProgress значение TaskProgress
52 Записывает в NodeParams.TakeOriginDirectory значение InParams.TakeOriginDirectory
53 Записывает в NodeParams.StopToken значение InParams.ExternalStopToken.IsSet() ? *InParams.ExternalStopToken : StopRequester.CreateToken()
57 Если (!TakeMetadata.Video.IsEmpty())
60   Вызывает checkf(InParams.VideoOutputParams.IsSet(), TEXT("Parameters for the Video MUST be set"))
62   Объявляет — const TArray<FTakeMetadata::FVideo>& Videos = TakeMetadata.Video;
63   Объявляет — const FCaptureConvertVideoOutputParams& VideoParams = InParams.VideoOutputParams.GetValue();
65   Перебор — for (const FTakeMetadata::FVideo& Video : Videos)
67     Объявляет — TSharedPtr<FConvertVideoNode> Node;
69     Если (InParams.VideoEncoderConfig)
71       Объявляет — const FCaptureManagerEncoderConfig& Cfg = *InParams.VideoEncoderConfig;
72       Записывает в Node значение MakeShared<FCaptureConvertVideoDataThirdParty>(FVideoEncoderCommand(Cfg.EncoderPath, Cfg.EncoderArgs), Video, InParams.TakeOutputDirectory, NodeParams, VideoParams)
74     Иначе
76       Записывает в Node значение MakeShared<FCaptureConvertVideoData>(Video, InParams.TakeOutputDirectory, NodeParams, VideoParams)
79     Вызывает Pipeline->AddConvertVideoNode(MoveTemp(Node))
83 Если (!TakeMetadata.Audio.IsEmpty())
86   Вызывает checkf(InParams.AudioOutputParams.IsSet(), TEXT("Parameters for the Audio MUST be set"))
88   Объявляет — const TArray<FTakeMetadata::FAudio>& Audios = TakeMetadata.Audio;
89   Объявляет — const FCaptureConvertAudioOutputParams& AudioParams = InParams.AudioOutputParams.GetValue();
91   Перебор — for (const FTakeMetadata::FAudio& Audio : Audios)
93     Объявляет — TSharedPtr<FConvertAudioNode> Node;
95     Если (InParams.AudioEncoderConfig)
97       Объявляет — const FCaptureManagerEncoderConfig& Cfg = *InParams.AudioEncoderConfig;
98       Записывает в Node значение MakeShared<FCaptureConvertAudioDataThirdParty>(FAudioEncoderCommand(Cfg.EncoderPath, Cfg.EncoderArgs), Audio, InParams.TakeOutputDirectory, NodeParams, AudioParams)
100     Иначе
102       Записывает в Node значение MakeShared<FCaptureConvertAudioData>(Audio, InParams.TakeOutputDirectory, NodeParams, AudioParams)
105     Вызывает Pipeline->AddConvertAudioNode(MoveTemp(Node))
109 Если (!TakeMetadata.Depth.IsEmpty())
112   Вызывает checkf(InParams.DepthOutputParams.IsSet(), TEXT("Parameters for the Depth MUST be set"))
114   Объявляет — const TArray<FTakeMetadata::FVideo>& Depths = TakeMetadata.Depth;
115   Объявляет — const FCaptureConvertDepthOutputParams& DepthParams = InParams.DepthOutputParams.GetValue();
117   Перебор — for (const FTakeMetadata::FVideo& Depth : Depths)
119     Объявляет — TSharedPtr<FCaptureConvertDepthData> Node = MakeShared<FCaptureConvertDepthData>(Depth, InParams.TakeOutputDirectory, NodeParams, DepthParams);
122     Вызывает Pipeline->AddConvertDepthNode(MoveTemp(Node))
126 Если (!TakeMetadata.Calibration.IsEmpty())
129   Вызывает checkf(InParams.CalibrationOutputParams.IsSet(), TEXT("Parameters for the Calibration MUST be set"))
131   Объявляет — const TArray<FTakeMetadata::FCalibration>& Calibrations = TakeMetadata.Calibration;
132   Объявляет — const FCaptureConvertCalibrationOutputParams& CalibrationParams = InParams.CalibrationOutputParams.GetValue();
134   Перебор — for (const FTakeMetadata::FCalibration& Calibration : Calibrations)
136     Объявляет — TSharedPtr<FCaptureConvertCalibrationData> Node = MakeShared<FCaptureConvertCalibrationData>(Calibration, InParams.TakeOutputDirectory, NodeParams, CalibrationParams);
139     Вызывает Pipeline->AddConvertCalibrationNode(MoveTemp(Node))
143 Перебор — for (TSharedPtr<FCaptureConvertCustomData> CustomNode : CustomNodes)
145   Вызывает CustomNode->SetParams(NodeParams)
147   Вызывает Pipeline->AddGenericNode(MoveTemp(CustomNode))
150 Перебор — for (TSharedPtr<FCaptureConvertCustomData> SyncNode : SyncNodes)
152   Вызывает SyncNode->SetParams(NodeParams)
154   Вызывает Pipeline->AddSyncedNode(MoveTemp(SyncNode))
157 Объявляет — TSharedPtr<FCaptureValidationNode> ValidationNode = MakeShared<FCaptureValidationNode>(InParams, TakeMetadata);
160 Вызывает Pipeline->AddSyncedNode(MoveTemp(ValidationNode))
162 Объявляет — FCaptureManagerPipeline::FResult Result = Pipeline->Run();
164 Объявляет — TArray<FText> Errors;
165 Перебор — for (const TPair<FGuid, FCaptureManagerPipelineNode::FResult>& NodeResult : Result)
167   Если (NodeResult.Value.HasError())
169     Вызывает Errors.Add(NodeResult.Value.GetError().GetMessage())
173 Вызывает CustomNodes.Empty()
174 Вызывает SyncNodes.Empty()
176 Если (!Errors.IsEmpty())
178   Возвращает MakeError(MoveTemp(Errors))
181 Возвращает MakeValue()
```

<a id="sym-855859"></a>

## FCaptureDataConverter::Run::__anonb380eace0102

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Private/CaptureDataConverter.cpp, строка 41 · function

```
FCaptureDataConverter::Run::__anonb380eace0102(float InProgress)
```

Лямбда AST · строки 41–43

```
40 Захват лямбды — [this, ProgressReporter = MoveTemp(InProgressReporter)]
42 Вызывает ProgressReporter.ExecuteIfBound(InProgress)
```

<a id="sym-855860"></a>

## FCaptureDataConverter::Cancel

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Private/CaptureDataConverter.cpp, строка 184 · function

```
void FCaptureDataConverter::Cancel()
```

AST · строки 184–192

```
186 Если (!StopRequester.IsStopRequested())
188   Вызывает StopRequester.RequestStop()
190   Вызывает Pipeline->Cancel()
```

<a id="sym-855861"></a>

## FCaptureDataConverterError::FCaptureDataConverterError

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Private/CaptureDataConverterError.cpp, строка 5 · function

```
FCaptureDataConverterError::FCaptureDataConverterError(TArray<FText> InErrors)
```

AST · строки 5–8

```
6 Инициализирует — : Errors(MoveTemp(InErrors))
7 Пустое тело функции.
```

<a id="sym-855862"></a>

## FCaptureDataConverterError::~FCaptureDataConverterError

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Private/CaptureDataConverterError.cpp, строка 10 · prototype

```
FCaptureDataConverterError::~FCaptureDataConverterError()
```

Явное объявление · строки 10–10

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-855863"></a>

## FCaptureDataConverterError::GetErrors

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Private/CaptureDataConverterError.cpp, строка 12 · function

```
TArray<FText> FCaptureDataConverterError::GetErrors() const
```

AST · строки 12–15

```
14 Возвращает Errors
```

<a id="sym-855864"></a>

## UE::CaptureManager::FAudioEncoderCommand::FAudioEncoderCommand

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Private/CaptureManagerEncoderCommands.cpp, строка 11 · function

```
UE::CaptureManager::FAudioEncoderCommand::FAudioEncoderCommand(FString InEncoderPath,FString InEncoderArgs)
```

AST · строки 11–15

```
11 Инициализирует — : EncoderPath(MoveTemp(InEncoderPath)), EncoderArgs(MoveTemp(InEncoderArgs))
14 Пустое тело функции.
```

<a id="sym-855865"></a>

## UE::CaptureManager::FAudioEncoderCommand::Execute

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Private/CaptureManagerEncoderCommands.cpp, строка 17 · function

```
FProcessRunnerResult UE::CaptureManager::FAudioEncoderCommand::Execute(const FString & InInputPath,const FString & InOutputPath,const FStopToken * InStopToken) const
```

AST · строки 17–26

```
19 Объявляет — const FStringFormatNamedArguments FormatArgs = { {FString(AudioEncoderTokens::InputKey), WrapInQuotes(InInputPath)}, {FString(AudioEncoderTokens::OutputKey), WrapInQuotes(InOutputPath)} };
24 Объявляет — const FString Args = FString::Format(*EncoderArgs, FormatArgs);
25 Возвращает FProcessRunner::Run(EncoderPath, Args, InStopToken)
```

<a id="sym-855866"></a>

## UE::CaptureManager::FVideoEncoderCommand::FVideoEncoderCommand

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Private/CaptureManagerEncoderCommands.cpp, строка 28 · function

```
UE::CaptureManager::FVideoEncoderCommand::FVideoEncoderCommand(FString InEncoderPath,FString InEncoderArgs)
```

AST · строки 28–32

```
28 Инициализирует — : EncoderPath(MoveTemp(InEncoderPath)), EncoderArgs(MoveTemp(InEncoderArgs))
31 Пустое тело функции.
```

<a id="sym-855867"></a>

## UE::CaptureManager::FVideoEncoderCommand::Execute

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Private/CaptureManagerEncoderCommands.cpp, строка 34 · function

```
FProcessRunnerResult UE::CaptureManager::FVideoEncoderCommand::Execute(const FString & InInputPath,const FString & InOutputPath,const FString & InVideoParams,const FStopToken * InStopToken) const
```

AST · строки 34–44

```
36 Объявляет — const FStringFormatNamedArguments FormatArgs = { {FString(VideoEncoderTokens::InputKey), WrapInQuotes(InInputPath)}, {FString(VideoEncoderTokens::OutputKey), WrapInQuotes(InOutputPath)}, {FString(VideoEncoderTokens::ParamsKey), InVideoParams} };
42 Объявляет — const FString Args = FString::Format(*EncoderArgs, FormatArgs);
43 Возвращает FProcessRunner::Run(EncoderPath, Args, InStopToken)
```

<a id="sym-855868"></a>

## UE::CaptureManager::FAudioEncoderCommand::FAudioEncoderCommand

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Private/CaptureManagerEncoderCommands.h, строка 33 · prototype

```
UE::CaptureManager::FAudioEncoderCommand::FAudioEncoderCommand(FString InEncoderPath,FString InEncoderArgs)
```

[Разбор связанной реализации](symbols-0856.md#sym-855864)

<a id="sym-855869"></a>

## UE::CaptureManager::FAudioEncoderCommand::Execute

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Private/CaptureManagerEncoderCommands.h, строка 35 · prototype

```
FProcessRunnerResult UE::CaptureManager::FAudioEncoderCommand::Execute(const FString & InInputPath,const FString & InOutputPath,const FStopToken * InStopToken=nullptr) const
```

[Разбор связанной реализации](symbols-0856.md#sym-855865)

<a id="sym-855870"></a>

## UE::CaptureManager::FVideoEncoderCommand::FVideoEncoderCommand

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Private/CaptureManagerEncoderCommands.h, строка 45 · prototype

```
UE::CaptureManager::FVideoEncoderCommand::FVideoEncoderCommand(FString InEncoderPath,FString InEncoderArgs)
```

[Разбор связанной реализации](symbols-0856.md#sym-855866)

<a id="sym-855871"></a>

## UE::CaptureManager::FVideoEncoderCommand::Execute

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Private/CaptureManagerEncoderCommands.h, строка 47 · prototype

```
FProcessRunnerResult UE::CaptureManager::FVideoEncoderCommand::Execute(const FString & InInputPath,const FString & InOutputPath,const FString & InVideoParams,const FStopToken * InStopToken=nullptr) const
```

[Разбор связанной реализации](symbols-0856.md#sym-855867)

<a id="sym-855872"></a>

## UE::CaptureManager::Private::MakePassthroughToken

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Private/CaptureManagerEncoderNamingTokens.cpp, строка 24 · function

```
FText UE::CaptureManager::Private::MakePassthroughToken(FStringView InKey)
```

AST · строки 24–27

```
26 Возвращает FText::FromString(FString::Printf(TEXT("{%s}"), *FString(InKey)))
```

<a id="sym-855873"></a>

## UCaptureManagerVideoEncoderTokens::UCaptureManagerVideoEncoderTokens

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Private/CaptureManagerEncoderNamingTokens.cpp, строка 30 · function

```
UCaptureManagerVideoEncoderTokens::UCaptureManagerVideoEncoderTokens()
```

AST · строки 30–34

```
32 Объявляет — using namespace UE::CaptureManager;
33 Записывает в Namespace значение FString(VideoEncoderTokens::Namespace)
```

<a id="sym-855874"></a>

## UCaptureManagerVideoEncoderTokens::OnCreateDefaultTokens

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Private/CaptureManagerEncoderNamingTokens.cpp, строка 36 · function

```
void UCaptureManagerVideoEncoderTokens::OnCreateDefaultTokens(TArray<FNamingTokenData> & OutTokens)
```

AST · строки 36–65

```
38 Объявляет — using namespace UE::CaptureManager::Private;
40 Вызывает Super::OnCreateDefaultTokens(OutTokens)
42 Вызывает OutTokens.Add({ FString(UE::CaptureManager::VideoEncoderTokens::InputKey), LOCTEXT("VideoInputPath", "Input File Path"), FNamingTokenData::FTokenProcessorDelegateNative::CreateLambda([] { return MakePassthroughToken(UE::CaptureManager::VideoEncoderTokens::InputKey); }) })
50 Вызывает OutTokens.Add({ FString(UE::CaptureManager::VideoEncoderTokens::OutputKey), LOCTEXT("VideoOutputPath", "Output File Path"), FNamingTokenData::FTokenProcessorDelegateNative::CreateLambda([] { return MakePassthroughToken(UE::CaptureManager::VideoEncoderTokens::OutputKey); }) })
58 Вызывает OutTokens.Add({ FString(UE::CaptureManager::VideoEncoderTokens::ParamsKey), LOCTEXT("VideoParams", "Conversion Parameters (e.g. Pixel Format, Rotation etc)"), FNamingTokenData::FTokenProcessorDelegateNative::CreateLambda([] { return MakePassthroughToken(UE::CaptureManager::VideoEncoderTokens::ParamsKey); }) })
```

<a id="sym-855875"></a>

## UCaptureManagerVideoEncoderTokens::OnCreateDefaultTokens::__anon6b61d2c50102

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Private/CaptureManagerEncoderNamingTokens.cpp, строка 45 · function

```
UCaptureManagerVideoEncoderTokens::OnCreateDefaultTokens::__anon6b61d2c50102
```

Лямбда AST · строки 45–47

```
45 Захват лямбды — []
46 Возвращает MakePassthroughToken(UE::CaptureManager::VideoEncoderTokens::InputKey)
```

<a id="sym-855876"></a>

## UCaptureManagerVideoEncoderTokens::OnCreateDefaultTokens::__anon6b61d2c50202

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Private/CaptureManagerEncoderNamingTokens.cpp, строка 53 · function

```
UCaptureManagerVideoEncoderTokens::OnCreateDefaultTokens::__anon6b61d2c50202
```

Лямбда AST · строки 53–55

```
53 Захват лямбды — []
54 Возвращает MakePassthroughToken(UE::CaptureManager::VideoEncoderTokens::OutputKey)
```

<a id="sym-855877"></a>

## UCaptureManagerVideoEncoderTokens::OnCreateDefaultTokens::__anon6b61d2c50302

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Private/CaptureManagerEncoderNamingTokens.cpp, строка 61 · function

```
UCaptureManagerVideoEncoderTokens::OnCreateDefaultTokens::__anon6b61d2c50302
```

Лямбда AST · строки 61–63

```
61 Захват лямбды — []
62 Возвращает MakePassthroughToken(UE::CaptureManager::VideoEncoderTokens::ParamsKey)
```

<a id="sym-855878"></a>

## UCaptureManagerVideoEncoderTokens::OnPreEvaluate_Implementation

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Private/CaptureManagerEncoderNamingTokens.cpp, строка 67 · function

```
void UCaptureManagerVideoEncoderTokens::OnPreEvaluate_Implementation(const FNamingTokensEvaluationData & InEvaluationData)
```

Передаёт управление Super::OnPreEvaluate_Implementation с аргументами InEvaluationData. Сам вызов записан как отдельная инструкция.

AST · строки 67–70

```
69 Вызывает Super::OnPreEvaluate_Implementation(InEvaluationData)
```

<a id="sym-855879"></a>

## UCaptureManagerVideoEncoderTokens::OnPostEvaluate_Implementation

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Private/CaptureManagerEncoderNamingTokens.cpp, строка 72 · function

```
void UCaptureManagerVideoEncoderTokens::OnPostEvaluate_Implementation()
```

Передаёт управление Super::OnPostEvaluate_Implementation без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 72–75

```
74 Вызывает Super::OnPostEvaluate_Implementation()
```

<a id="sym-855880"></a>

## UCaptureManagerAudioEncoderTokens::UCaptureManagerAudioEncoderTokens

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Private/CaptureManagerEncoderNamingTokens.cpp, строка 78 · function

```
UCaptureManagerAudioEncoderTokens::UCaptureManagerAudioEncoderTokens()
```

AST · строки 78–81

```
80 Записывает в Namespace значение FString(UE::CaptureManager::AudioEncoderTokens::Namespace)
```

<a id="sym-855881"></a>

## UCaptureManagerAudioEncoderTokens::OnCreateDefaultTokens

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Private/CaptureManagerEncoderNamingTokens.cpp, строка 83 · function

```
void UCaptureManagerAudioEncoderTokens::OnCreateDefaultTokens(TArray<FNamingTokenData> & OutTokens)
```

AST · строки 83–104

```
85 Объявляет — using namespace UE::CaptureManager::Private;
87 Вызывает Super::OnCreateDefaultTokens(OutTokens)
89 Вызывает OutTokens.Add({ FString(UE::CaptureManager::AudioEncoderTokens::InputKey), LOCTEXT("AudioInputPath", "Input File Path"), FNamingTokenData::FTokenProcessorDelegateNative::CreateLambda([] { return MakePassthroughToken(UE::CaptureManager::AudioEncoderTokens::InputKey); }) })
97 Вызывает OutTokens.Add({ FString(UE::CaptureManager::AudioEncoderTokens::OutputKey), LOCTEXT("AudioOutputPath", "Output File Path"), FNamingTokenData::FTokenProcessorDelegateNative::CreateLambda([] { return MakePassthroughToken(UE::CaptureManager::AudioEncoderTokens::OutputKey); }) })
```

<a id="sym-855882"></a>

## UCaptureManagerAudioEncoderTokens::OnCreateDefaultTokens::__anon6b61d2c50402

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Private/CaptureManagerEncoderNamingTokens.cpp, строка 92 · function

```
UCaptureManagerAudioEncoderTokens::OnCreateDefaultTokens::__anon6b61d2c50402
```

Лямбда AST · строки 92–94

```
92 Захват лямбды — []
93 Возвращает MakePassthroughToken(UE::CaptureManager::AudioEncoderTokens::InputKey)
```

<a id="sym-855883"></a>

## UCaptureManagerAudioEncoderTokens::OnCreateDefaultTokens::__anon6b61d2c50502

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Private/CaptureManagerEncoderNamingTokens.cpp, строка 100 · function

```
UCaptureManagerAudioEncoderTokens::OnCreateDefaultTokens::__anon6b61d2c50502
```

Лямбда AST · строки 100–102

```
100 Захват лямбды — []
101 Возвращает MakePassthroughToken(UE::CaptureManager::AudioEncoderTokens::OutputKey)
```

<a id="sym-855884"></a>

## UCaptureManagerAudioEncoderTokens::OnPreEvaluate_Implementation

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Private/CaptureManagerEncoderNamingTokens.cpp, строка 106 · function

```
void UCaptureManagerAudioEncoderTokens::OnPreEvaluate_Implementation(const FNamingTokensEvaluationData & InEvaluationData)
```

Передаёт управление Super::OnPreEvaluate_Implementation с аргументами InEvaluationData. Сам вызов записан как отдельная инструкция.

AST · строки 106–109

```
108 Вызывает Super::OnPreEvaluate_Implementation(InEvaluationData)
```

<a id="sym-855885"></a>

## UCaptureManagerAudioEncoderTokens::OnPostEvaluate_Implementation

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Private/CaptureManagerEncoderNamingTokens.cpp, строка 111 · function

```
void UCaptureManagerAudioEncoderTokens::OnPostEvaluate_Implementation()
```

Передаёт управление Super::OnPostEvaluate_Implementation без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 111–114

```
113 Вызывает Super::OnPostEvaluate_Implementation()
```

<a id="sym-855886"></a>

## FCaptureConvertAudioData::FCaptureConvertAudioData

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Private/Nodes/CaptureConvertAudioData.cpp, строка 16 · function

```
FCaptureConvertAudioData::FCaptureConvertAudioData(const FTakeMetadata::FAudio & InAudio,const FString & InOutputDirectory,const FCaptureConvertDataNodeParams & InParams,const FCaptureConvertAudioOutputParams & InAudioParams)
```

AST · строки 16–24

```
20 Инициализирует — : FConvertAudioNode(InAudio, InOutputDirectory) , Params(InParams) , AudioParams(InAudioParams)
23 Пустое тело функции.
```

<a id="sym-855887"></a>

## FCaptureConvertAudioData::Run

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Private/Nodes/CaptureConvertAudioData.cpp, строка 26 · function

```
FCaptureConvertAudioData::FResult FCaptureConvertAudioData::Run()
```

AST · строки 26–42

```
28 Объявляет — using namespace UE::CaptureManager;
30 Если (Params.StopToken.IsStopRequested())
32   Объявляет — FText Message = LOCTEXT("CaptureConvertAudioNode_AbortedByUser", "Aborted by user");
33   Возвращает MakeError(MoveTemp(Message))
36 Если (FPaths::GetExtension(Audio.Path) == AudioParams.Format)
38   Возвращает CopyAudioFile()
41 Возвращает ConvertAudioFile()
```

<a id="sym-855888"></a>

## FCaptureConvertAudioData::CopyAudioFile

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Private/Nodes/CaptureConvertAudioData.cpp, строка 44 · function

```
FCaptureConvertAudioData::FResult FCaptureConvertAudioData::CopyAudioFile()
```

AST · строки 44–70

```
46 Объявляет — using namespace UE::CaptureManager;
48 Объявляет — FTaskProgress::FTask Task = Params.TaskProgress->StartTask();
50 Объявляет — FString DestinationDirectory = OutputDirectory / Audio.Name;
51 Объявляет — const FString AudioFilePath = FPaths::ConvertRelativePathToFull(Params.TakeOriginDirectory, Audio.Path);
53 Объявляет — FCopyProgressReporter ProgressReporter(Task, Params.StopToken);
54 Объявляет — FString Destination = DestinationDirectory / FPaths::SetExtension(AudioParams.AudioFileName, AudioParams.Format);
55 Объявляет — uint32 Result = IFileManager::Get().Copy(*Destination, *AudioFilePath, true, true, false, &ProgressReporter);
57 Если (Result == COPY_Fail)
59   Объявляет — FText Message = LOCTEXT("CaptureConvertAudioNode_CopyFailed", "Failed to copy the audio file");
60   Возвращает MakeError(MoveTemp(Message))
63 Если (Result == COPY_Canceled)
65   Объявляет — FText Message = LOCTEXT("CaptureConvertAudioNode_AbortedByUser", "Aborted by user");
66   Возвращает MakeError(MoveTemp(Message))
69 Возвращает MakeValue()
```

<a id="sym-855889"></a>

## FCaptureConvertAudioData::ConvertAudioFile

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Private/Nodes/CaptureConvertAudioData.cpp, строка 72 · function

```
FCaptureConvertAudioData::FResult FCaptureConvertAudioData::ConvertAudioFile()
```

AST с фрагментами · строки 72–165

```
74 Объявляет — using namespace UE::CaptureManager;
76 Объявляет — FTaskProgress::FTask Task = Params.TaskProgress->StartTask();
78 Объявляет — FString DestinationDirectory = OutputDirectory / Audio.Name;
79 Объявляет — const FString AudioFilePath = FPaths::ConvertRelativePathToFull(Params.TakeOriginDirectory, Audio.Path);
81 Объявляет — FCaptureManagerMediaRWModule& MediaRWModule = FModuleManager::LoadModuleChecked<FCaptureManagerMediaRWModule>("CaptureManagerMediaRW");
84 Объявляет — TValueOrError<TUniquePtr<IAudioReader>, FText> AudioReaderResult = MediaRWModule.Get().CreateAudioReader(AudioFilePath);
86 Если (AudioReaderResult.HasError())
88   Объявляет — FText Message = FText::Format(LOCTEXT("CaptureConvertAudioNode_UnsupportedFile", "Audio file format is unsupported {0}. Consider enabling Third Party Encoder in Capture Manager settings."), FText::FromString(AudioFilePath));
89   Возвращает MakeError(MoveTemp(Message))
92 Объявляет — TUniquePtr<IAudioReader> AudioReader = AudioReaderResult.StealValue();
94 Операция — ON_SCOPE_EXIT { AudioReader->Close(); }
99 Если (AudioReader->GetSampleFormat() != EMediaAudioSampleFormat::Int16)
101   Объявляет — FText Message = FText::Format(LOCTEXT("CaptureConvertAudioNode_InvalidAudioFormat", "Invalid audio format in file {0}. Only 16-bit PCM is currently supported."), FText::FromString(AudioFilePath));
103   Возвращает MakeError(MoveTemp(Message))
106 Объявляет — TValueOrError<TUniquePtr<IAudioWriter>, FText> AudioMediaWriterResult = MediaRWModule.Get().CreateAudioWriter(DestinationDirectory, AudioParams.AudioFileName, AudioParams.Format);
108 Если (AudioMediaWriterResult.HasError())
110   Объявляет — FText Message = LOCTEXT("CaptureConvertAudioNode_UnsupportedOutputFile", "Output audio file format not supported");
111   Возвращает MakeError(MoveTemp(Message))
114 Объявляет — TUniquePtr<IAudioWriter> AudioMediaWriter = AudioMediaWriterResult.StealValue();
116 Вызывает AudioMediaWriter->Configure(AudioReader->GetSampleRate(), AudioReader->GetNumChannels(), EMediaAudioSampleFormat::Int16)
118 Операция — ON_SCOPE_EXIT { AudioMediaWriter->Close(); }
123 Объявляет — const FTimespan Duration = AudioReader->GetDuration();
125 Цикл с условием — while (true)
127   Объявляет — TValueOrError<TUniquePtr<UE::CaptureManager::FMediaAudioSample>, FText> SampleResult = AudioReader->Next();
130   Если (SampleResult.HasError())
132     Возвращает MakeError(SampleResult.StealError())
135   Объявляет — TUniquePtr<UE::CaptureManager::FMediaAudioSample> Sample = SampleResult.StealValue();
138   Если (!Sample)
140     Выходит из ближайшего цикла или switch — break;
143   Объявляет — TOptional<FText> AppendResult = AudioMediaWriter->Append(Sample.Get());
144   Если (AppendResult.IsSet())
146     Объявляет — FText Message = FText::Format(LOCTEXT("CaptureConvertAudioNode_WavFileWriteFailure", "Failed to write to the audio file: {0}"), AppendResult.GetValue());
148     Возвращает MakeError(MoveTemp(Message))
151   Если (Duration.GetTotalSeconds() > 0.0)
153     Объявляет — const float LocalProgress = Sample->Time.GetTotalSeconds() / Duration.GetTotalSeconds();
154     Вызывает Task.Update(LocalProgress)
157   Если (Params.StopToken.IsStopRequested())
159     Объявляет — FText Message = LOCTEXT("CaptureConvertAudioNode_AbortedByUser", "Aborted by user");
160     Возвращает MakeError(MoveTemp(Message))
164 Возвращает MakeValue()
```

<a id="sym-855890"></a>

## FCaptureConvertAudioData::FCaptureConvertAudioData

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Private/Nodes/CaptureConvertAudioData.h, строка 16 · prototype

```
FCaptureConvertAudioData::FCaptureConvertAudioData(const FTakeMetadata::FAudio & InAudio,const FString & InOutputDirectory,const FCaptureConvertDataNodeParams & InParams,const FCaptureConvertAudioOutputParams & InAudioParams)
```

[Разбор связанной реализации](symbols-0856.md#sym-855886)

<a id="sym-855891"></a>

## FCaptureConvertAudioData::Run

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Private/Nodes/CaptureConvertAudioData.h, строка 23 · prototype

```
FResult FCaptureConvertAudioData::Run()
```

[Разбор связанной реализации](symbols-0856.md#sym-855887)

<a id="sym-855892"></a>

## FCaptureConvertAudioData::CopyAudioFile

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Private/Nodes/CaptureConvertAudioData.h, строка 25 · prototype

```
FResult FCaptureConvertAudioData::CopyAudioFile()
```

[Разбор связанной реализации](symbols-0856.md#sym-855888)

<a id="sym-855893"></a>

## FCaptureConvertAudioData::ConvertAudioFile

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Private/Nodes/CaptureConvertAudioData.h, строка 26 · prototype

```
FResult FCaptureConvertAudioData::ConvertAudioFile()
```

[Разбор связанной реализации](symbols-0856.md#sym-855889)

<a id="sym-855894"></a>

## FCaptureConvertCalibrationData::FCaptureConvertCalibrationData

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Private/Nodes/CaptureConvertCalibrationData.cpp, строка 14 · function

```
FCaptureConvertCalibrationData::FCaptureConvertCalibrationData(const FTakeMetadata::FCalibration & InCalibration,const FString & InOutputDirectory,const FCaptureConvertDataNodeParams & InParams,const FCaptureConvertCalibrationOutputParams & InCalibrationParams)
```

AST · строки 14–22

```
18 Инициализирует — : FConvertCalibrationNode(InCalibration, InOutputDirectory) , Params(InParams) , CalibrationParams(InCalibrationParams)
21 Пустое тело функции.
```

<a id="sym-855895"></a>

## FCaptureConvertCalibrationData::Run

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Private/Nodes/CaptureConvertCalibrationData.cpp, строка 24 · function

```
FCaptureConvertCalibrationData::FResult FCaptureConvertCalibrationData::Run()
```

AST · строки 24–40

```
26 Объявляет — using namespace UE::CaptureManager;
28 Если (Params.StopToken.IsStopRequested())
30   Объявляет — FText Message = LOCTEXT("CaptureConvertCalibrationNode_AbortedByUser", "Aborted by user");
31   Возвращает MakeError(MoveTemp(Message))
34 Если (Calibration.Format == TEXT("unreal"))
36   Возвращает CopyCalibrationFile()
39 Возвращает ConvertCalibrationFile()
```

<a id="sym-855896"></a>

## FCaptureConvertCalibrationData::CopyCalibrationFile

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Private/Nodes/CaptureConvertCalibrationData.cpp, строка 42 · function

```
FCaptureConvertCalibrationData::FResult FCaptureConvertCalibrationData::CopyCalibrationFile()
```

AST · строки 42–69

```
44 Объявляет — using namespace UE::CaptureManager;
46 Объявляет — FTaskProgress::FTask Task = Params.TaskProgress->StartTask();
48 Объявляет — FString DestinationDirectory = OutputDirectory / Calibration.Name;
49 Объявляет — const FString CalibrationFilePath = FPaths::ConvertRelativePathToFull(Params.TakeOriginDirectory, Calibration.Path);
51 Объявляет — FCopyProgressReporter ProgressReporter(Task, Params.StopToken);
52 Объявляет — FString Destination = DestinationDirectory / FPaths::SetExtension(CalibrationParams.FileName, FPaths::GetExtension(Calibration.Path));
53 Объявляет — uint32 Result = IFileManager::Get().Copy(*Destination, *CalibrationFilePath, true, true, false, &ProgressReporter);
55 Если (Result == COPY_Fail)
57   Объявляет — FText Message = FText::Format(LOCTEXT("CaptureConvertCalibrationNode_CopyFailed", "Failed to copy the calibration file to {0}"), FText::FromString(Destination));
59   Возвращает MakeError(MoveTemp(Message))
62 Если (Result == COPY_Canceled)
64   Объявляет — FText Message = LOCTEXT("CaptureConvertCalibrationNode_AbortedByUser", "Aborted by user");
65   Возвращает MakeError(MoveTemp(Message))
68 Возвращает MakeValue()
```

<a id="sym-855897"></a>

## FCaptureConvertCalibrationData::ConvertCalibrationFile

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Private/Nodes/CaptureConvertCalibrationData.cpp, строка 71 · function

```
FCaptureConvertCalibrationData::FResult FCaptureConvertCalibrationData::ConvertCalibrationFile()
```

AST с фрагментами · строки 71–167

```
73 Объявляет — using namespace UE::CaptureManager;
75 Если (Params.StopToken.IsStopRequested())
77   Объявляет — FText Message = LOCTEXT("CaptureConvertCalibrationNode_AbortedByUser", "Aborted by user");
78   Возвращает MakeError(MoveTemp(Message))
81 Объявляет — FTaskProgress::FTask Task = Params.TaskProgress->StartTask();
83 Объявляет — const FString CalibrationFilePath = FPaths::ConvertRelativePathToFull(Params.TakeOriginDirectory, Calibration.Path);
84 Объявляет — FString TargetDirectory = OutputDirectory / Calibration.Name;
86 Объявляет — FCaptureManagerMediaRWModule& MediaRWModule = FModuleManager::LoadModuleChecked<FCaptureManagerMediaRWModule>("CaptureManagerMediaRW");
89 Объявляет — TUniquePtr<ICalibrationReader> CalibrationReader = MediaRWModule.Get().CreateCalibrationReaderByFormat(Calibration.Format);
90 Если (!CalibrationReader)
92   Объявляет — FString Format = Calibration.Format;
93   Если (Format.IsEmpty())
95     Записывает в Format значение TEXT("<not specified>")
97   Объявляет — FText Message = FText::Format(LOCTEXT("CaptureConvertCalibrationNode_UnsupportedFormat", "Calibration format is unsupported {0} for file: {1}"), FText::FromString(Format), FText::FromString(CalibrationFilePath));
101   Возвращает MakeError(MoveTemp(Message))
104 Объявляет — TOptional<FText> Error = CalibrationReader->Open(CalibrationFilePath);
105 Если (Error.IsSet())
107   Возвращает MakeError(MoveTemp(Error.GetValue()))
110 Операция — ON_SCOPE_EXIT { CalibrationReader->Close(); }
115 Объявляет — TUniquePtr<ICalibrationWriter> CalibrationWriter = MediaRWModule.Get().CreateCalibrationWriterByFormat(TEXT("unreal"));
116 Если (!CalibrationWriter)
118   Объявляет — FText Message = FText::Format(LOCTEXT("CaptureConvertCalibrationNode_WriterCreationFailed", "Calibration writer creation failed while converting file: {0}"), FText::FromString(CalibrationFilePath));
119   Возвращает MakeError(MoveTemp(Message))
122 Записывает в Error значение CalibrationWriter->Open(TargetDirectory, CalibrationParams.FileName, TEXT("unreal"))
123 Если (Error.IsSet())
125   Возвращает MakeError(MoveTemp(Error.GetValue()))
128 Операция — ON_SCOPE_EXIT { CalibrationWriter->Close(); }
133 Цикл с условием — while (true)
135   Объявляет — TValueOrError<TUniquePtr<UE::CaptureManager::FMediaCalibrationSample>, FText> CalibrationSampleResult = CalibrationReader->Next();
137   Если (CalibrationSampleResult.HasError())
139     Возвращает MakeError(CalibrationSampleResult.StealError())
142   Объявляет — TUniquePtr<UE::CaptureManager::FMediaCalibrationSample> Sample = CalibrationSampleResult.StealValue();
144   Если (!Sample)
146     Выходит из ближайшего цикла или switch — break;
149   Объявляет — TOptional<FText> AppendResult = CalibrationWriter->Append(Sample.Get());
150   Если (AppendResult.IsSet())
152     Объявляет — FText Message = FText::Format(LOCTEXT("CaptureConvertCalibrationNode_CalibFileWriteFailure", "Failed to write to the calibration file: {0}"), AppendResult.GetValue());
154     Возвращает MakeError(MoveTemp(Message))
157   Если (Params.StopToken.IsStopRequested())
159     Объявляет — FText Message = LOCTEXT("CaptureConvertCalibrationNode_AbortedByUser", "Aborted by user");
160     Возвращает MakeError(MoveTemp(Message))
164 Вызывает Task.Update(1.0f)
166 Возвращает MakeValue()
```

<a id="sym-855898"></a>

## FCaptureConvertCalibrationData::FCaptureConvertCalibrationData

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Private/Nodes/CaptureConvertCalibrationData.h, строка 16 · prototype

```
FCaptureConvertCalibrationData::FCaptureConvertCalibrationData(const FTakeMetadata::FCalibration & InCalibration,const FString & InOutputDirectory,const FCaptureConvertDataNodeParams & InParams,const FCaptureConvertCalibrationOutputParams & InCalibrationParams)
```

[Разбор связанной реализации](symbols-0856.md#sym-855894)

<a id="sym-855899"></a>

## FCaptureConvertCalibrationData::Run

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Private/Nodes/CaptureConvertCalibrationData.h, строка 23 · prototype

```
FResult FCaptureConvertCalibrationData::Run()
```

[Разбор связанной реализации](symbols-0856.md#sym-855895)

<a id="sym-855900"></a>

## FCaptureConvertCalibrationData::CopyCalibrationFile

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Private/Nodes/CaptureConvertCalibrationData.h, строка 25 · prototype

```
FResult FCaptureConvertCalibrationData::CopyCalibrationFile()
```

[Разбор связанной реализации](symbols-0856.md#sym-855896)

<a id="sym-855901"></a>

## FCaptureConvertCalibrationData::ConvertCalibrationFile

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Private/Nodes/CaptureConvertCalibrationData.h, строка 26 · prototype

```
FResult FCaptureConvertCalibrationData::ConvertCalibrationFile()
```

[Разбор связанной реализации](symbols-0856.md#sym-855897)

<a id="sym-855902"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Private/Nodes/CaptureConvertDepthData.cpp, строка 17 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogCaptureConvertDepthData,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-855903"></a>

## FCaptureConvertDepthData::FCaptureConvertDepthData

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Private/Nodes/CaptureConvertDepthData.cpp, строка 19 · function

```
FCaptureConvertDepthData::FCaptureConvertDepthData(const FTakeMetadata::FVideo & InDepth,const FString & InOutputDirectory,const FCaptureConvertDataNodeParams & InParams,const FCaptureConvertDepthOutputParams & InDepthParams)
```

AST · строки 19–28

```
24 Инициализирует — : FConvertDepthNode(InDepth, InOutputDirectory) , Params(InParams) , DepthParams(InDepthParams)
27 Пустое тело функции.
```

<a id="sym-855904"></a>

## FCaptureConvertDepthData::~FCaptureConvertDepthData

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Private/Nodes/CaptureConvertDepthData.cpp, строка 30 · prototype

```
FCaptureConvertDepthData::~FCaptureConvertDepthData()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-855905"></a>

## FCaptureConvertDepthData::Run

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Private/Nodes/CaptureConvertDepthData.cpp, строка 32 · function

```
FCaptureConvertDepthData::FResult FCaptureConvertDepthData::Run()
```

AST · строки 32–59

```
34 Объявляет — using namespace UE::CaptureManager;
36 Если (Params.StopToken.IsStopRequested())
38   Объявляет — FText Message = LOCTEXT("CaptureConvertDepth_AbortedByUser", "Aborted by user");
39   Возвращает MakeError(MoveTemp(Message))
42 Если (!Depth.PathType.IsSet())
44   Записывает в Depth.PathType значение FTakeMetadataPathUtils::DetectPathType(Depth.Path)
45   Объявляет — FString PathTypeString = FTakeMetadataPathUtils::PathTypeToString(Depth.PathType.GetValue());
46   Вызывает UE_LOGF(LogCaptureConvertDepthData, Display, "PathType for %ls is unspecified, setting to detected type %ls", *Depth.Path, *PathTypeString)
48 Иначе
50   Вызывает FTakeMetadataPathUtils::ValidatePathType(Depth.Path, Depth.PathType.GetValue())
53 Если (Depth.PathType.IsSet() && Depth.PathType.GetValue() == FTakeMetadata::FVideo::EPathType::File)
55   Возвращает ConvertData()
58 Возвращает CopyData()
```

<a id="sym-855906"></a>

## FCaptureConvertDepthData::ConvertData

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Private/Nodes/CaptureConvertDepthData.cpp, строка 61 · function

```
FCaptureConvertDepthData::FResult FCaptureConvertDepthData::ConvertData()
```

AST с фрагментами · строки 61–139

```
63 Объявляет — using namespace UE::CaptureManager;
65 Если (Params.StopToken.IsStopRequested())
67   Объявляет — FText Message = LOCTEXT("CaptureConvertDepthData_AbortedByUser", "Aborted by user");
68   Возвращает MakeError(MoveTemp(Message))
71 Объявляет — FTaskProgress::FTask Task = Params.TaskProgress->StartTask();
73 Объявляет — const FString DepthFilePath = FPaths::ConvertRelativePathToFull(Params.TakeOriginDirectory, Depth.Path);
74 Объявляет — FString TargetDirectory = OutputDirectory / Depth.Name;
76 Объявляет — FCaptureManagerMediaRWModule& MediaRWModule = FModuleManager::LoadModuleChecked<FCaptureManagerMediaRWModule>("CaptureManagerMediaRW");
79 Объявляет — TUniquePtr<IVideoReader> DepthReader = MediaRWModule.Get().CreateVideoReaderByFormat(Depth.Format);
80 Объявляет — TValueOrError<TUniquePtr<IImageWriter>, FText> ImageWriterResult = MediaRWModule.Get().CreateImageWriter(TargetDirectory, TEXT("depth"), TEXT("exr"));
82 Если (!DepthReader || ImageWriterResult.HasError())
84   Объявляет — FText Message = FText::Format(LOCTEXT("CaptureConvertDepthData_UnsupportedFile", "Depth file format is unsupported {0}"), FText::FromString(DepthFilePath));
85   Возвращает MakeError(MoveTemp(Message))
88 Объявляет — TOptional<FText> DepthReaderOpen = DepthReader->Open(DepthFilePath);
89 Если (DepthReaderOpen.IsSet())
91   Возвращает MakeError(MoveTemp(DepthReaderOpen.GetValue()))
94 Объявляет — TUniquePtr<IImageWriter> ImageWriter = ImageWriterResult.StealValue();
96 Операция — ON_SCOPE_EXIT { DepthReader->Close()
99 Вызывает ImageWriter->Close()
```

<a id="sym-855907"></a>

## FCaptureConvertDepthData::CopyData

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Private/Nodes/CaptureConvertDepthData.cpp, строка 141 · function

```
FCaptureConvertDepthData::FResult FCaptureConvertDepthData::CopyData()
```

AST · строки 141–223

```
143 Объявляет — using namespace UE::CaptureManager;
145 Объявляет — const FString DepthFolderPath = FPaths::ConvertRelativePathToFull(Params.TakeOriginDirectory, Depth.Path);
147 Объявляет — IFileManager& FileManager = IFileManager::Get();
149 Объявляет — TArray<FString> ImagesToCopy;
150 Вызывает FileManager.FindFiles(ImagesToCopy, *DepthFolderPath, Depth.Format.IsEmpty() ? nullptr : *Depth.Format)
152 Объявляет — IImageWrapperModule& ImageWrapperModule = FModuleManager::Get().LoadModuleChecked<IImageWrapperModule>(TEXT("ImageWrapper"));
153 Вызывает ImagesToCopy.RemoveAllSwap([&ImageWrapperModule](const FString& InFilePath) { return ImageWrapperModule.GetImageFormatFromExtension(*InFilePath) != EImageFormat::EXR; })
158 Если (ImagesToCopy.IsEmpty())
160   Объявляет — FText ExtensionPostfix = Depth.Format.IsEmpty() ? FText() : FText::Format(LOCTEXT("CaptureConvertDepth_Extension", " with specified extension .{0}"), FText::FromString(Depth.Format));
161   Объявляет — FText Message = FText::Format(LOCTEXT("CaptureConvertDepth_EmptyData", "Copy depth data failed. No depth data found at {0}{1}"), FText::FromString(DepthFolderPath), ExtensionPostfix);
162   Вызывает UE_LOGF(LogCaptureConvertDepthData, Error, "%ls", *Message.ToString())
164   Возвращает MakeError(MoveTemp(Message))
167 Объявляет — using namespace UE::CaptureData;
169 Объявляет — FRegexPattern Pattern = GetRegexPattern();
170 Вызывает ImagesToCopy.Sort([&Pattern](const FString& InLeft, const FString& InRight) { FString Dummy; FString LeftDigits, RightDigits; bool bSuccess = ExtractInfoFromFileName(Pattern, InLeft, Dummy, LeftDigits, Dummy); bSuccess = bSuccess && ExtractInfoFromFileName(Pattern, InRight, Dummy, RightDigits, Dummy); if (bSuccess) { return FCString::Atoi(*LeftDigits) < FCString::Atoi(*RightDigits); } return InLeft < InRight; })
185 Если (!Depth.FramesCount.IsSet() || Depth.FramesCount.GetValue() == 0)
187   Записывает в Depth.FramesCount значение ImagesToCopy.Num()
190 Объявляет — FTaskProgress::FTask Task = Params.TaskProgress->StartTask();
191 Объявляет — TSharedPtr<FTaskProgress> TaskProgress = MakeShared<FTaskProgress>(Depth.FramesCount.GetValue(), FTaskProgress::FProgressReporter::CreateLambda([&Task](float InProgress) { Task.Update(InProgress); }));
196 Объявляет — FString DestinationDirectory = OutputDirectory / Depth.Name;
198 Перебор — for (const FString& FilePath : ImagesToCopy)
200   Объявляет — FTaskProgress::FTask InnerTask = TaskProgress->StartTask();
202   Объявляет — FCopyProgressReporter ProgressReporter(InnerTask, Params.StopToken);
204   Объявляет — FString Destination = DestinationDirectory / FilePath;
205   Объявляет — FString Source = DepthFolderPath / FilePath;
207   Объявляет — uint32 CopyResult = FileManager.Copy(*Destination, *Source, true, true, false, &ProgressReporter);
209   Если (CopyResult == COPY_Fail)
211     Объявляет — FText Message = LOCTEXT("CaptureConvertDepthData_CopyFailed", "Failed to copy the file");
212     Возвращает MakeError(MoveTemp(Message))
215   Если (CopyResult == COPY_Canceled)
217     Объявляет — FText Message = LOCTEXT("CaptureConvertDepthData_AbortedByUser", "Aborted by user");
218     Возвращает MakeError(MoveTemp(Message))
222 Возвращает MakeValue()
```

<a id="sym-855908"></a>

## FCaptureConvertDepthData::CopyData::__anoneadac2b40102

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Private/Nodes/CaptureConvertDepthData.cpp, строка 154 · function

```
FCaptureConvertDepthData::CopyData::__anoneadac2b40102(const FString& InFilePath)
```

Лямбда AST · строки 154–156

```
153 Захват лямбды — [&ImageWrapperModule]
155 Возвращает ImageWrapperModule.GetImageFormatFromExtension(*InFilePath) != EImageFormat::EXR
```

<a id="sym-855909"></a>

## FCaptureConvertDepthData::CopyData::__anoneadac2b40202

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Private/Nodes/CaptureConvertDepthData.cpp, строка 171 · function

```
FCaptureConvertDepthData::CopyData::__anoneadac2b40202(const FString& InLeft, const FString& InRight)
```

Лямбда AST · строки 171–183

```
170 Захват лямбды — [&Pattern]
172 Объявляет — FString Dummy;
173 Объявляет — FString LeftDigits, RightDigits;
174 Объявляет — bool bSuccess = ExtractInfoFromFileName(Pattern, InLeft, Dummy, LeftDigits, Dummy);
175 Записывает в bSuccess значение bSuccess && ExtractInfoFromFileName(Pattern, InRight, Dummy, RightDigits, Dummy)
177 Если (bSuccess)
179   Возвращает FCString::Atoi(*LeftDigits) < FCString::Atoi(*RightDigits)
182 Возвращает InLeft < InRight
```

<a id="sym-855910"></a>

## FCaptureConvertDepthData::CopyData::__anoneadac2b40302

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Private/Nodes/CaptureConvertDepthData.cpp, строка 192 · function

```
FCaptureConvertDepthData::CopyData::__anoneadac2b40302(float InProgress)
```

Лямбда AST · строки 192–194

```
191 Захват лямбды — [&Task]
193 Вызывает Task.Update(InProgress)
```

<a id="sym-855911"></a>

## FCaptureConvertDepthData::OnWrite

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Private/Nodes/CaptureConvertDepthData.cpp, строка 225 · function

```
FCaptureConvertDepthData::FWriteResult FCaptureConvertDepthData::OnWrite(FWritingContext InContext)
```

AST · строки 225–252

```
227 Объявляет — TUniquePtr<UE::CaptureManager::FMediaTextureSample>& DepthSample = InContext.ReadSample;
228 Записывает в DepthSample->Rotation значение DepthParams.Rotation
230 Объявляет — TOptional<FText> WriterResult = InContext.Writer->Append(DepthSample.Get());
232 Если (WriterResult.IsSet())
234   Возвращает MakeError(MoveTemp(WriterResult.GetValue()))
237 Операция — ++CurrentFrame
239 Если (InContext.TotalDuration.IsSet() && InContext.TotalDuration.GetValue() > 0)
242   Вызывает InContext.Task->Update((float)CurrentFrame / InContext.TotalDuration.GetValue())
245 Если (Params.StopToken.IsStopRequested())
247   Объявляет — FText Message = LOCTEXT("LiveLinkConvertDepthNode_AbortedByUser", "Aborted by user");
248   Возвращает MakeError(MoveTemp(Message))
251 Возвращает MakeValue()
```

<a id="sym-855912"></a>

## FCaptureConvertDepthData::FCaptureConvertDepthData

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Private/Nodes/CaptureConvertDepthData.h, строка 16 · prototype

```
FCaptureConvertDepthData::FCaptureConvertDepthData(const FTakeMetadata::FVideo & InDepth,const FString & InOutputDirectory,const FCaptureConvertDataNodeParams & InParams,const FCaptureConvertDepthOutputParams & InDepthParams)
```

[Разбор связанной реализации](symbols-0856.md#sym-855903)

<a id="sym-855913"></a>

## FCaptureConvertDepthData::Run

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Private/Nodes/CaptureConvertDepthData.h, строка 25 · prototype

```
FResult FCaptureConvertDepthData::Run()
```

[Разбор связанной реализации](symbols-0856.md#sym-855905)

<a id="sym-855914"></a>

## FCaptureConvertDepthData::ConvertData

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Private/Nodes/CaptureConvertDepthData.h, строка 27 · prototype

```
FResult FCaptureConvertDepthData::ConvertData()
```

[Разбор связанной реализации](symbols-0856.md#sym-855906)

<a id="sym-855915"></a>

## FCaptureConvertDepthData::CopyData

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Private/Nodes/CaptureConvertDepthData.h, строка 28 · prototype

```
FResult FCaptureConvertDepthData::CopyData()
```

[Разбор связанной реализации](symbols-0856.md#sym-855907)

<a id="sym-855916"></a>

## FCaptureConvertDepthData::FWritingContext::FWritingContext

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Private/Nodes/CaptureConvertDepthData.h, строка 35 · function

```
FCaptureConvertDepthData::FWritingContext::FWritingContext()
```

AST · строки 35–41

```
36 Инициализирует — : ReadSample(nullptr) , Writer(nullptr) , Task(nullptr) , TotalDuration(0)
40 Пустое тело функции.
```

<a id="sym-855917"></a>

## FCaptureConvertDepthData::OnWrite

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Private/Nodes/CaptureConvertDepthData.h, строка 50 · prototype

```
FWriteResult FCaptureConvertDepthData::OnWrite(FWritingContext InContext)
```

[Разбор связанной реализации](symbols-0856.md#sym-855911)

<a id="sym-855918"></a>

## FCaptureConvertParams::FCaptureConvertParams

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Private/Nodes/CaptureConvertParams.cpp, строка 5 · prototype

```
FCaptureConvertParams::FCaptureConvertParams()
```

Явное объявление · строки 5–5

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-855919"></a>

## FCaptureConvertParams::~FCaptureConvertParams

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Private/Nodes/CaptureConvertParams.cpp, строка 6 · prototype

```
FCaptureConvertParams::~FCaptureConvertParams()
```

Явное объявление · строки 6–6

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-855920"></a>

## FCaptureConvertParams::SetParams

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Private/Nodes/CaptureConvertParams.cpp, строка 8 · function

```
void FCaptureConvertParams::SetParams(const FCaptureConvertDataNodeParams & InParams)
```

Выполняет присваивание Params из InParams. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 8–11

```
10 Записывает в Params значение InParams
```

<a id="sym-855921"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Private/Nodes/CaptureConvertVideoData.cpp, строка 17 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogCaptureConvertVideoData,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-855922"></a>

## FCaptureConvertVideoData::FCaptureConvertVideoData

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Private/Nodes/CaptureConvertVideoData.cpp, строка 19 · function

```
FCaptureConvertVideoData::FCaptureConvertVideoData(const FTakeMetadata::FVideo & InVideo,const FString & InOutputDirectory,const FCaptureConvertDataNodeParams & InParams,const FCaptureConvertVideoOutputParams & InVideoParams)
```

AST · строки 19–28

```
23 Инициализирует — : FConvertVideoNode(InVideo, InOutputDirectory) , Params(InParams) , VideoParams(InVideoParams)
27 Вызывает checkf(!VideoParams.Format.IsEmpty(), TEXT("Output image format must be specified"))
```

<a id="sym-855923"></a>

## FCaptureConvertVideoData::~FCaptureConvertVideoData

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Private/Nodes/CaptureConvertVideoData.cpp, строка 30 · prototype

```
FCaptureConvertVideoData::~FCaptureConvertVideoData()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-855924"></a>

## FCaptureConvertVideoData::Run

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Private/Nodes/CaptureConvertVideoData.cpp, строка 32 · function

```
FCaptureConvertVideoData::FResult FCaptureConvertVideoData::Run()
```

AST · строки 32–59

```
34 Объявляет — using namespace UE::CaptureManager;
36 Если (Params.StopToken.IsStopRequested())
38   Объявляет — FText Message = LOCTEXT("CaptureConvertVideo_AbortedByUser", "Video conversion aborted by user");
39   Возвращает MakeError(MoveTemp(Message))
42 Если (!Video.PathType.IsSet())
44   Записывает в Video.PathType значение FTakeMetadataPathUtils::DetectPathType(Video.Path)
45   Объявляет — FString PathTypeString = FTakeMetadataPathUtils::PathTypeToString(Video.PathType.GetValue());
46   Вызывает UE_LOGF(LogCaptureConvertVideoData, Display, "PathType for %ls is unspecified, setting to detected type %ls", *Video.Path, *PathTypeString)
48 Иначе
50   Вызывает FTakeMetadataPathUtils::ValidatePathType(Video.Path, Video.PathType.GetValue())
53 Если (ShouldCopy())
55   Возвращает CopyData()
58 Возвращает ConvertData()
```

<a id="sym-855925"></a>

## FCaptureConvertVideoData::ConvertData

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Private/Nodes/CaptureConvertVideoData.cpp, строка 61 · function

```
FCaptureConvertVideoData::FResult FCaptureConvertVideoData::ConvertData()
```

AST с фрагментами · строки 61–164

```
63 Объявляет — using namespace UE::CaptureManager;
65 Объявляет — FTaskProgress::FTask Task = Params.TaskProgress->StartTask();
67 Объявляет — const FString VideoFilePath = FPaths::ConvertRelativePathToFull(Params.TakeOriginDirectory, Video.Path);
68 Объявляет — FString DestinationDirectory = OutputDirectory / Video.Name;
70 Объявляет — FCaptureManagerMediaRWModule& MediaRWModule = FModuleManager::LoadModuleChecked<FCaptureManagerMediaRWModule>("CaptureManagerMediaRW");
73 Объявляет — TUniquePtr<IVideoReader> VideoReader = nullptr;
74 Если (Video.PathType.IsSet() && Video.PathType.GetValue() == FTakeMetadata::FVideo::EPathType::Folder)
76   Объявляет — static constexpr FStringView Format = TEXT("image_sequence");
77   Записывает в VideoReader значение MediaRWModule.Get().CreateVideoReaderByFormat(FString(Format))
79   Если (!VideoReader)
81     Объявляет — FText Message = FText::Format( LOCTEXT("CaptureConvertVideo_ReaderIsntRegistered", "Video reader for image sequences isn't registered {0}"), FText::FromStringView(Format));
83     Возвращает MakeError(MoveTemp(Message))
86   Объявляет — TOptional<FText> Error = VideoReader->Open(VideoFilePath);
88   Если (Error.IsSet())
90     Возвращает MakeError(MoveTemp(Error.GetValue()))
93 Иначе
95   Объявляет — TValueOrError<TUniquePtr<IVideoReader>, FText> VideoReaderResult = MediaRWModule.Get().CreateVideoReader(VideoFilePath);
97   Если (VideoReaderResult.HasError())
99     Объявляет — FText Message = FText::Format(LOCTEXT("CaptureConvertVideo_UnsupportedFile", "Video file format is unsupported {0}. Consider enabling Third Party Encoder in Capture Manager settings."), FText::FromString(VideoFilePath));
100     Возвращает MakeError(MoveTemp(Message))
103   Записывает в VideoReader значение VideoReaderResult.StealValue()
106 Вызывает check(VideoReader)
108 Операция — ON_SCOPE_EXIT { VideoReader->Close(); }
113 Объявляет — TValueOrError<TUniquePtr<IImageWriter>, FText> ImageWriterResult = MediaRWModule.Get().CreateImageWriter(DestinationDirectory, VideoParams.ImageFileName, VideoParams.Format);
115 Если (ImageWriterResult.HasError())
117   Объявляет — FText Message = FText::Format(LOCTEXT("CaptureConvertVideo_UnsupportedFile", "Video file format is unsupported {0}. Consider enabling Third Party Encoder in Capture Manager settings."), FText::FromString(VideoFilePath));
118   Возвращает MakeError(MoveTemp(Message))
121 Объявляет — TUniquePtr<IImageWriter> ImageWriter = ImageWriterResult.StealValue();
123 Операция — ON_SCOPE_EXIT { ImageWriter->Close(); }
128 Объявляет — const double TotalDuration = VideoReader->GetDuration().GetTotalSeconds();
130 Объявляет — FResult Result = MakeValue();
132 Цикл с условием — while (true)
134   Объявляет — TValueOrError<TUniquePtr<UE::CaptureManager::FMediaTextureSample>, FText> VideoSampleResult = VideoReader->Next();
136   Если (VideoSampleResult.HasError())
138     Возвращает MakeError(VideoSampleResult.StealError())
141   Объявляет — TUniquePtr<UE::CaptureManager::FMediaTextureSample> VideoSample = VideoSampleResult.StealValue();
144   Если (!VideoSample.IsValid())
146     Выходит из ближайшего цикла или switch — break;
149   Объявляет — FWritingContext Context;
150   Записывает в Context.ReadSample значение MoveTemp(VideoSample)
151   Записывает в Context.Writer значение ImageWriter.Get()
152   Записывает в Context.TotalDuration значение TotalDuration
153   Записывает в Context.Task значение &Task
155   Объявляет — FWriteResult WriteResult = OnWrite(MoveTemp(Context));
157   Если (WriteResult.HasError())
159     Возвращает MakeError(WriteResult.StealError())
163 Возвращает Result
```

<a id="sym-855926"></a>

## FCaptureConvertVideoData::ShouldCopy

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Private/Nodes/CaptureConvertVideoData.cpp, строка 166 · function

```
bool FCaptureConvertVideoData::ShouldCopy() const
```

AST · строки 166–233

```
168 Объявляет — FCaptureManagerMediaRWModule& MediaRWModule = FModuleManager::LoadModuleChecked<FCaptureManagerMediaRWModule>("CaptureManagerMediaRW");
171 Если (!Video.PathType.IsSet() || Video.PathType.GetValue() != FTakeMetadata::FVideo::EPathType::Folder)
173   Возвращает false
176 Объявляет — TUniquePtr<IVideoReader> VideoReader = MediaRWModule.Get().CreateVideoReaderByFormat(TEXT("image_sequence"));
178 Если (!VideoReader)
180   Возвращает false
183 Объявляет — const FString VideoFilePath = FPaths::ConvertRelativePathToFull(Params.TakeOriginDirectory, Video.Path);
184 Объявляет — TOptional<FText> Error = VideoReader->Open(VideoFilePath);
186 Если (Error.IsSet())
188   Возвращает false
191 Объявляет — TValueOrError<TUniquePtr<UE::CaptureManager::FMediaTextureSample>, FText> ReadResult = VideoReader->Next();
192 Если (!ReadResult.IsValid())
194   Возвращает false
197 Объявляет — TUniquePtr<UE::CaptureManager::FMediaTextureSample> Sample = ReadResult.StealValue();
199 Если (!Sample)
201   Возвращает false
204 Объявляет — IFileManager& FileManager = IFileManager::Get();
205 Объявляет — IImageWrapperModule& ImageWrapperModule = FModuleManager::Get().LoadModuleChecked<IImageWrapperModule>(TEXT("ImageWrapper"));
207 Объявляет — FString Extension;
208 Вызывает FileManager.IterateDirectory(*VideoFilePath, [&Extension, &ImageWrapperModule](const TCHAR* InFilenameOrDirectory, bool bInIsDirectory) { if (bInIsDirectory) { return true; } Extension = FPaths::GetExtension(InFilenameOrDirectory, false); if (ImageWrapperModule.GetImageFormatFromExtension(*Extension) != EImageFormat::Invalid) { // Found the correct extension and return false to exit the iteration return false; } return true; })
225 Если (Sample->CurrentFormat == VideoParams.OutputPixelFormat && VideoParams.Rotation == EMediaOrientation::Original && VideoParams.Format == Extension)
229   Возвращает true
232 Возвращает false
```

<a id="sym-855927"></a>

## FCaptureConvertVideoData::ShouldCopy::__anonf5c6fa560102

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Private/Nodes/CaptureConvertVideoData.cpp, строка 209 · function

```
FCaptureConvertVideoData::ShouldCopy::__anonf5c6fa560102(const TCHAR* InFilenameOrDirectory, bool bInIsDirectory)
```

Лямбда AST · строки 209–223

```
208 Захват лямбды — [&Extension, &ImageWrapperModule]
210 Если (bInIsDirectory)
212   Возвращает true
215 Записывает в Extension значение FPaths::GetExtension(InFilenameOrDirectory, false)
216 Если (ImageWrapperModule.GetImageFormatFromExtension(*Extension) != EImageFormat::Invalid)
219   Возвращает false
222 Возвращает true
```

<a id="sym-855928"></a>

## FCaptureConvertVideoData::CopyData

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Private/Nodes/CaptureConvertVideoData.cpp, строка 235 · function

```
FCaptureConvertVideoData::FResult FCaptureConvertVideoData::CopyData()
```

AST · строки 235–321

```
237 Объявляет — using namespace UE::CaptureManager;
239 Объявляет — const FString VideoFolderPath = FPaths::ConvertRelativePathToFull(Params.TakeOriginDirectory, Video.Path);
241 Объявляет — IFileManager& FileManager = IFileManager::Get();
243 Объявляет — TArray<FString> ImagesToCopy;
244 Вызывает FileManager.FindFiles(ImagesToCopy, *VideoFolderPath, Video.Format.IsEmpty() ? nullptr : *Video.Format)
246 Объявляет — IImageWrapperModule& ImageWrapperModule = FModuleManager::Get().LoadModuleChecked<IImageWrapperModule>(TEXT("ImageWrapper"));
247 Вызывает ImagesToCopy.RemoveAllSwap([&ImageWrapperModule](const FString& InFilePath) { return ImageWrapperModule.GetImageFormatFromExtension(*InFilePath) == EImageFormat::Invalid; })
252 Если (ImagesToCopy.IsEmpty())
254   Объявляет — FText ExtensionPostfix = Video.Format.IsEmpty() ? FText() : FText::Format(LOCTEXT("CaptureConvertVideo_Extension", " with specified extension .{0}"), FText::FromString(Video.Format));
255   Объявляет — FText Message = FText::Format(LOCTEXT("CaptureConvertVideo_EmptyData", "Copy image data failed. No image data found at {0}{1}"), FText::FromString(VideoFolderPath), ExtensionPostfix);
256   Вызывает UE_LOGF(LogCaptureConvertVideoData, Error, "%ls", *Message.ToString())
258   Возвращает MakeError(MoveTemp(Message))
261 Объявляет — using namespace UE::CaptureData;
263 Объявляет — FRegexPattern Pattern = GetRegexPattern();
264 Вызывает ImagesToCopy.Sort([&Pattern](const FString& InLeft, const FString& InRight) { FString Dummy; FString LeftDigits, RightDigits; bool bSuccess = ExtractInfoFromFileName(Pattern, InLeft, Dummy, LeftDigits, Dummy); bSuccess = bSuccess && ExtractInfoFromFileName(Pattern, InRight, Dummy, RightDigits, Dummy); if (bSuccess) { return FCString::Atoi(*LeftDigits) < FCString::Atoi(*RightDigits); } return InLeft < InRight; })
279 Если (!Video.FramesCount.IsSet() || Video.FramesCount.GetValue() == 0)
281   Записывает в Video.FramesCount значение ImagesToCopy.Num()
284 Объявляет — FTaskProgress::FTask Task = Params.TaskProgress->StartTask();
285 Объявляет — TSharedPtr<FTaskProgress> TaskProgress = MakeShared<FTaskProgress>(Video.FramesCount.GetValue(), FTaskProgress::FProgressReporter::CreateLambda([&Task](float InProgress) { Task.Update(InProgress); }));
290 Объявляет — FString DestinationDirectory = OutputDirectory / Video.Name;
292 Перебор — for (const FString& FilePath : ImagesToCopy)
294   Объявляет — FTaskProgress::FTask InnerTask = TaskProgress->StartTask();
296   Объявляет — FCopyProgressReporter ProgressReporter(InnerTask, Params.StopToken);
298   Объявляет — FString Destination = DestinationDirectory / FilePath;
299   Объявляет — FString Source = VideoFolderPath / FilePath;
301   Объявляет — constexpr bool bReplace = true;
302   Объявляет — constexpr bool bEvenIfReadOnly = true;
303   Объявляет — constexpr bool bAttributes = false;
304   Объявляет — uint32 CopyResult = FileManager.Copy(*Destination, *Source, bReplace, bEvenIfReadOnly, bAttributes, &ProgressReporter);
306   Если (CopyResult == COPY_Fail)
308     Объявляет — FText Message = FText::Format(LOCTEXT("CaptureConvertVideoData_CopyFailed", "Failed to copy file {0} from {1} to {2}"), FText::FromString(FilePath), FText::FromString(VideoFolderPath), FText::FromString(DestinationDirectory));
310     Возвращает MakeError(MoveTemp(Message))
313   Если (CopyResult == COPY_Canceled)
315     Объявляет — FText Message = LOCTEXT("CaptureConvertVideoData_AbortedByUser", "Image data copy aborted by user");
316     Возвращает MakeError(MoveTemp(Message))
320 Возвращает MakeValue()
```

<a id="sym-855929"></a>

## FCaptureConvertVideoData::CopyData::__anonf5c6fa560202

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Private/Nodes/CaptureConvertVideoData.cpp, строка 248 · function

```
FCaptureConvertVideoData::CopyData::__anonf5c6fa560202(const FString& InFilePath)
```

Лямбда AST · строки 248–250

```
247 Захват лямбды — [&ImageWrapperModule]
249 Возвращает ImageWrapperModule.GetImageFormatFromExtension(*InFilePath) == EImageFormat::Invalid
```

<a id="sym-855930"></a>

## FCaptureConvertVideoData::CopyData::__anonf5c6fa560302

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Private/Nodes/CaptureConvertVideoData.cpp, строка 265 · function

```
FCaptureConvertVideoData::CopyData::__anonf5c6fa560302(const FString& InLeft, const FString& InRight)
```

Лямбда AST · строки 265–277

```
264 Захват лямбды — [&Pattern]
266 Объявляет — FString Dummy;
267 Объявляет — FString LeftDigits, RightDigits;
268 Объявляет — bool bSuccess = ExtractInfoFromFileName(Pattern, InLeft, Dummy, LeftDigits, Dummy);
269 Записывает в bSuccess значение bSuccess && ExtractInfoFromFileName(Pattern, InRight, Dummy, RightDigits, Dummy)
271 Если (bSuccess)
273   Возвращает FCString::Atoi(*LeftDigits) < FCString::Atoi(*RightDigits)
276 Возвращает InLeft < InRight
```

<a id="sym-855931"></a>

## FCaptureConvertVideoData::CopyData::__anonf5c6fa560402

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Private/Nodes/CaptureConvertVideoData.cpp, строка 286 · function

```
FCaptureConvertVideoData::CopyData::__anonf5c6fa560402(float InProgress)
```

Лямбда AST · строки 286–288

```
285 Захват лямбды — [&Task]
287 Вызывает Task.Update(InProgress)
```

<a id="sym-855932"></a>

## FCaptureConvertVideoData::OnWrite

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Private/Nodes/CaptureConvertVideoData.cpp, строка 323 · function

```
FCaptureConvertVideoData::FWriteResult FCaptureConvertVideoData::OnWrite(FWritingContext InContext)
```

AST · строки 323–354

```
325 Объявляет — IImageWriter* Writer = InContext.Writer;
327 Объявляет — TUniquePtr<UE::CaptureManager::FMediaTextureSample>& VideoSample = InContext.ReadSample;
329 Объявляет — EMediaOrientation Orientation = ConvertOrientation(Video.Orientation.Get(FTakeMetadata::FVideo::EOrientation::Original));
330 Записывает в VideoSample->Orientation значение Orientation
331 Записывает в VideoSample->Rotation значение VideoParams.Rotation
332 Записывает в VideoSample->DesiredFormat значение VideoParams.OutputPixelFormat
334 Объявляет — TOptional<FText> WriterResult = Writer->Append(VideoSample.Get());
336 Если (WriterResult.IsSet())
338   Возвращает MakeError(MoveTemp(WriterResult.GetValue()))
341 Объявляет — const double Time = VideoSample->Time.GetTotalSeconds();
342 Если (InContext.TotalDuration > 0.0)
344   Вызывает InContext.Task->Update(Time / InContext.TotalDuration)
347 Если (Params.StopToken.IsStopRequested())
349   Объявляет — FText Message = LOCTEXT("CaptureConvertVideo_AbortedByUser", "Video conversion aborted by user");
350   Возвращает MakeError(MoveTemp(Message))
353 Возвращает MakeValue()
```

<a id="sym-855933"></a>

## FCaptureConvertVideoData::ConvertOrientation

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Private/Nodes/CaptureConvertVideoData.cpp, строка 356 · function

```
EMediaOrientation FCaptureConvertVideoData::ConvertOrientation(FTakeMetadata::FVideo::EOrientation InOrientation) const
```

AST · строки 356–370

```
358 Выбор ветви — switch (InOrientation)
360   Ветка FTakeMetadata::FVideo::EOrientation::CW90
361     Возвращает EMediaOrientation::CW90
362   Ветка FTakeMetadata::FVideo::EOrientation::CW180
363     Возвращает EMediaOrientation::CW180
364   Ветка FTakeMetadata::FVideo::EOrientation::CW270
365     Возвращает EMediaOrientation::CW270
366   Ветка FTakeMetadata::FVideo::EOrientation::Original
367   Ветка default
368     Возвращает EMediaOrientation::Original
```

<a id="sym-855934"></a>

## FCaptureConvertVideoData::FCaptureConvertVideoData

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Private/Nodes/CaptureConvertVideoData.h, строка 19 · prototype

```
FCaptureConvertVideoData::FCaptureConvertVideoData(const FTakeMetadata::FVideo & InVideo,const FString & InOutputDirectory,const FCaptureConvertDataNodeParams & InParams,const FCaptureConvertVideoOutputParams & InVideoParams)
```

[Разбор связанной реализации](symbols-0856.md#sym-855922)

<a id="sym-855935"></a>

## FCaptureConvertVideoData::Run

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Private/Nodes/CaptureConvertVideoData.h, строка 28 · prototype

```
FResult FCaptureConvertVideoData::Run()
```

[Разбор связанной реализации](symbols-0856.md#sym-855924)

<a id="sym-855936"></a>

## FCaptureConvertVideoData::ConvertData

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Private/Nodes/CaptureConvertVideoData.h, строка 30 · prototype

```
FResult FCaptureConvertVideoData::ConvertData()
```

[Разбор связанной реализации](symbols-0856.md#sym-855925)

<a id="sym-855937"></a>

## FCaptureConvertVideoData::ShouldCopy

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Private/Nodes/CaptureConvertVideoData.h, строка 31 · prototype

```
bool FCaptureConvertVideoData::ShouldCopy() const
```

[Разбор связанной реализации](symbols-0856.md#sym-855926)

<a id="sym-855938"></a>

## FCaptureConvertVideoData::CopyData

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Private/Nodes/CaptureConvertVideoData.h, строка 32 · prototype

```
FResult FCaptureConvertVideoData::CopyData()
```

[Разбор связанной реализации](symbols-0856.md#sym-855928)

<a id="sym-855939"></a>

## FCaptureConvertVideoData::ConvertOrientation

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Private/Nodes/CaptureConvertVideoData.h, строка 34 · prototype

```
EMediaOrientation FCaptureConvertVideoData::ConvertOrientation(FTakeMetadata::FVideo::EOrientation InOrientation) const
```

[Разбор связанной реализации](symbols-0856.md#sym-855933)

<a id="sym-855940"></a>

## FCaptureConvertVideoData::FWritingContext::FWritingContext

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Private/Nodes/CaptureConvertVideoData.h, строка 41 · function

```
FCaptureConvertVideoData::FWritingContext::FWritingContext()
```

AST · строки 41–47

```
42 Инициализирует — : ReadSample(nullptr) , Writer(nullptr) , Task(nullptr) , TotalDuration(0.0f)
46 Пустое тело функции.
```

<a id="sym-855941"></a>

## FCaptureConvertVideoData::OnWrite

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Private/Nodes/CaptureConvertVideoData.h, строка 57 · prototype

```
FWriteResult FCaptureConvertVideoData::OnWrite(FWritingContext InContext)
```

[Разбор связанной реализации](symbols-0856.md#sym-855932)

<a id="sym-855942"></a>

## FCopyProgressReporter::FCopyProgressReporter

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Private/Nodes/CaptureCopyProgressReporter.cpp, строка 5 · function

```
FCopyProgressReporter::FCopyProgressReporter(UE::CaptureManager::FTaskProgress::FTask & InTask,UE::CaptureManager::FStopToken InStopToken)
```

AST · строки 5–10

```
7 Инициализирует — : Task(InTask) , StopToken(MoveTemp(InStopToken))
9 Пустое тело функции.
```

<a id="sym-855943"></a>

## FCopyProgressReporter::Poll

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Private/Nodes/CaptureCopyProgressReporter.cpp, строка 12 · function

```
bool FCopyProgressReporter::Poll(float InProgress)
```

AST · строки 12–17

```
14 Вызывает Task.Update(InProgress)
16 Возвращает !StopToken.IsStopRequested()
```

<a id="sym-855944"></a>

## FCopyProgressReporter::FCopyProgressReporter

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Private/Nodes/CaptureCopyProgressReporter.h, строка 14 · prototype

```
FCopyProgressReporter::FCopyProgressReporter(UE::CaptureManager::FTaskProgress::FTask & InTask,UE::CaptureManager::FStopToken InStopToken)
```

[Разбор связанной реализации](symbols-0856.md#sym-855942)

<a id="sym-855945"></a>

## FCopyProgressReporter::Poll

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Private/Nodes/CaptureCopyProgressReporter.h, строка 17 · prototype

```
bool FCopyProgressReporter::Poll(float InProgress)
```

[Разбор связанной реализации](symbols-0856.md#sym-855943)

<a id="sym-855946"></a>

## UE::CaptureManager::Private::ConvertTakeMetadataVideoObject

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Private/Nodes/CaptureValidationNode.cpp, строка 21 · function

```
FIngestCaptureData::FVideo UE::CaptureManager::Private::ConvertTakeMetadataVideoObject(const FString & InVideoDirectory,const FTakeMetadata::FVideo & InVideo)
```

AST · строки 21–34

```
23 Объявляет — FIngestCaptureData::FVideo Video;
25 Записывает в Video.Name значение InVideo.Name
26 Записывает в Video.Path значение InVideoDirectory
27 Записывает в Video.FrameRate значение InVideo.FrameRate
28 Записывает в Video.FrameWidth значение InVideo.FrameWidth
29 Записывает в Video.FrameHeight значение InVideo.FrameHeight
30 Записывает в Video.TimecodeStart значение InVideo.TimecodeStart
31 Записывает в Video.DroppedFrames значение InVideo.DroppedFrames.Get(TArray<uint32>())
33 Возвращает Video
```

<a id="sym-855947"></a>

## UE::CaptureManager::Private::ConvertTakeMetadataAudioObject

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Private/Nodes/CaptureValidationNode.cpp, строка 36 · function

```
FIngestCaptureData::FAudio UE::CaptureManager::Private::ConvertTakeMetadataAudioObject(const FString & InAudioDirectory,const FTakeMetadata::FAudio & InAudio)
```

AST · строки 36–46

```
38 Объявляет — FIngestCaptureData::FAudio Audio;
40 Записывает в Audio.Name значение InAudio.Name
41 Записывает в Audio.Path значение InAudioDirectory
42 Записывает в Audio.TimecodeStart значение InAudio.TimecodeStart
43 Записывает в Audio.TimecodeRate значение InAudio.TimecodeRate
45 Возвращает Audio
```

<a id="sym-855948"></a>

## UE::CaptureManager::Private::ConvertTakeMetadataCalibrationObject

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Private/Nodes/CaptureValidationNode.cpp, строка 48 · function

```
FIngestCaptureData::FCalibration UE::CaptureManager::Private::ConvertTakeMetadataCalibrationObject(const FString & InCalibrationPath,const FTakeMetadata::FCalibration & InCalibration)
```

AST · строки 48–56

```
50 Объявляет — FIngestCaptureData::FCalibration Calibration;
52 Записывает в Calibration.Name значение InCalibration.Name
53 Записывает в Calibration.Path значение InCalibrationPath
55 Возвращает Calibration
```

<a id="sym-855949"></a>

## UE::CaptureManager::Private::ConvertPathToDir

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Private/Nodes/CaptureValidationNode.cpp, строка 58 · function

```
FString UE::CaptureManager::Private::ConvertPathToDir(const FString & InDirectory)
```

AST · строки 58–61

```
60 Возвращает InDirectory + TEXT("/")
```

<a id="sym-855950"></a>

## FCaptureValidationNode::FCaptureValidationNode

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Private/Nodes/CaptureValidationNode.cpp, строка 67 · function

```
FCaptureValidationNode::FCaptureValidationNode(const FCaptureDataConverterParams & InParams,const FTakeMetadata & InTakeMetadata)
```

AST · строки 67–73

```
69 Инициализирует — : FCaptureManagerPipelineNode(TEXT("Validation")) , Params(InParams) , TakeMetadata(InTakeMetadata)
72 Пустое тело функции.
```

<a id="sym-855951"></a>

## FCaptureValidationNode::Prepare

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Private/Nodes/CaptureValidationNode.cpp, строка 75 · function

```
FCaptureValidationNode::FResult FCaptureValidationNode::Prepare()
```

Возвращает результат MakeValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–78

```
77 Возвращает MakeValue()
```

<a id="sym-855952"></a>

## FCaptureValidationNode::Run

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Private/Nodes/CaptureValidationNode.cpp, строка 80 · function

```
FCaptureValidationNode::FResult FCaptureValidationNode::Run()
```

AST · строки 80–176

```
82 Объявляет — using namespace UE::CaptureManager;
84 Объявляет — FString OutputDirectory = Private::ConvertPathToDir(Params.TakeOutputDirectory);
86 Объявляет — FIngestCaptureData IngestData;
88 Перебор — for (const FTakeMetadata::FVideo& Video : TakeMetadata.Video)
90   Объявляет — static const FString VideoDirectory = TEXT("Video");
92   Объявляет — FString OutputVideoDirectory = OutputDirectory / VideoDirectory / Video.Name;
94   Объявляет — FCaptureValidationNode::FResult Result = CheckImages(OutputVideoDirectory, {});
96   Если (Result.HasError())
98     Возвращает Result
102   Вызывает FPaths::MakePathRelativeTo(OutputVideoDirectory, *OutputDirectory)
104   Вызывает IngestData.Video.Add(Private::ConvertTakeMetadataVideoObject(OutputVideoDirectory, Video))
107 Перебор — for (const FTakeMetadata::FVideo& Depth : TakeMetadata.Depth)
109   Объявляет — static const FString DepthDirectory = TEXT("Depth");
111   Объявляет — FString OutputDepthDirectory = OutputDirectory / DepthDirectory / Depth.Name;
113   Объявляет — FCaptureValidationNode::FResult Result = CheckImages(OutputDepthDirectory, EImageFormat::EXR);
115   Если (Result.HasError())
117     Возвращает Result
120   Вызывает FPaths::MakePathRelativeTo(OutputDepthDirectory, *OutputDirectory)
122   Вызывает IngestData.Depth.Add(Private::ConvertTakeMetadataVideoObject(OutputDepthDirectory, Depth))
125 Перебор — for (const FTakeMetadata::FAudio& Audio : TakeMetadata.Audio)
127   Объявляет — static const FString AudioDirectory = TEXT("Audio");
129   Объявляет — FString OutputAudioDirectory = OutputDirectory / AudioDirectory / Audio.Name;
131   Объявляет — FCaptureConvertAudioOutputParams AudioParams = Params.AudioOutputParams.GetValue();
132   Объявляет — FCaptureValidationNode::FResult Result = CheckAudio(AudioParams.AudioFileName, OutputAudioDirectory);
134   Если (Result.HasError())
136     Возвращает Result
139   Записывает в OutputAudioDirectory значение OutputAudioDirectory / FPaths::SetExtension(AudioParams.AudioFileName, AudioParams.Format)
140   Вызывает FPaths::MakePathRelativeTo(OutputAudioDirectory, *OutputDirectory)
142   Вызывает IngestData.Audio.Add(Private::ConvertTakeMetadataAudioObject(OutputAudioDirectory, Audio))
145 Перебор — for (const FTakeMetadata::FCalibration& Calibration : TakeMetadata.Calibration)
147   Объявляет — static const FString CalibrationDirectory = TEXT("Calibration");
149   Объявляет — FCaptureConvertCalibrationOutputParams CalibrationParams = Params.CalibrationOutputParams.GetValue();
150   Объявляет — FString OutputCalibrationFile = OutputDirectory / CalibrationDirectory / Calibration.Name / CalibrationParams.FileName;
151   Записывает в OutputCalibrationFile значение FPaths::SetExtension(OutputCalibrationFile, TEXT("json"))
153   Если (!IFileManager::Get().FileExists(*OutputCalibrationFile))
155     Возвращает MakeError(LOCTEXT("CaptureValidationNode_CalibrationMissing", "The calibration file is missing"))
158   Вызывает FPaths::MakePathRelativeTo(OutputCalibrationFile, *OutputDirectory)
160   Вызывает IngestData.Calibration.Add(Private::ConvertTakeMetadataCalibrationObject(OutputCalibrationFile, Calibration))
163 Записывает в IngestData.Version значение 1
164 Записывает в IngestData.DeviceModel значение Params.TakeMetadata.Device.Model
165 Записывает в IngestData.Slate значение Params.TakeMetadata.Slate
166 Записывает в IngestData.TakeNumber значение Params.TakeMetadata.TakeNumber
168 Объявляет — TOptional<FText> Result = IngestCaptureData::Serialize(OutputDirectory, TakeJsonFileName, IngestData);
170 Если (Result.IsSet())
172   Возвращает MakeError(Result.GetValue())
175 Возвращает MakeValue()
```

<a id="sym-855953"></a>

## FCaptureValidationNode::Validate

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Private/Nodes/CaptureValidationNode.cpp, строка 178 · function

```
FCaptureValidationNode::FResult FCaptureValidationNode::Validate()
```

AST · строки 178–193

```
180 Объявляет — using namespace UE::CaptureManager;
182 Объявляет — FString OutputDirectory = Private::ConvertPathToDir(Params.TakeOutputDirectory);
183 Объявляет — const FString TakeJsonFile = OutputDirectory / FPaths::SetExtension(TakeJsonFileName, FIngestCaptureData::Extension);
185 Объявляет — bool bTakeJsonExists = IFileManager::Get().FileExists(*TakeJsonFile);
187 Если (!bTakeJsonExists)
189   Возвращает MakeError(LOCTEXT("CaptureValidationNode_ValidateTakeJson", "The take.cparch file is missing from the output directory"))
192 Возвращает MakeValue()
```

<a id="sym-855954"></a>

## FCaptureValidationNode::CheckImages

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Private/Nodes/CaptureValidationNode.cpp, строка 195 · function

```
FCaptureValidationNode::FResult FCaptureValidationNode::CheckImages(const FString & InImagesPath,TOptional<EImageFormat> InFormat)
```

AST · строки 195–239

```
197 Объявляет — IFileManager& FileManager = IFileManager::Get();
198 Объявляет — IImageWrapperModule& ImageWrapperModule = FModuleManager::LoadModuleChecked<IImageWrapperModule>(TEXT("ImageWrapper"));
200 Если (!FPaths::DirectoryExists(InImagesPath))
202   Объявляет — FText Message = LOCTEXT("CaptureValidationNode_DirectoryMissing", "The output directory is missing");
203   Возвращает MakeError(MoveTemp(Message))
206 Объявляет — bool bDirectoryIsEmpty = true;
207 Объявляет — bool bFilesAreValid = FileManager.IterateDirectory(*InImagesPath, [&ImageWrapperModule, &bDirectoryIsEmpty, &InFormat](const TCHAR* InFileName, bool bIsDirectory) { bDirectoryIsEmpty = false; if (bIsDirectory) { return false; } EImageFormat Format = ImageWrapperModule.GetImageFormatFromExtension(*FPaths::GetExtension(InFileName)); if (InFormat.IsSet()) { return Format == InFormat.GetValue(); } return Format != EImageFormat::Invalid; });
226 Если (bDirectoryIsEmpty)
228   Объявляет — FText Message = FText::Format(LOCTEXT("CaptureValidationNode_EmptyDirectory", "Folder is empty: {0}"), FText::FromString(InImagesPath));
229   Возвращает MakeError(MoveTemp(Message))
232 Если (!bFilesAreValid)
234   Объявляет — FText Message = LOCTEXT("CaptureValidationNode_InvalidFormat", "The images are in an unsupported format");
235   Возвращает MakeError(MoveTemp(Message))
238 Возвращает MakeValue()
```

<a id="sym-855955"></a>

## FCaptureValidationNode::CheckImages::__anone90351b50102

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Private/Nodes/CaptureValidationNode.cpp, строка 208 · function

```
FCaptureValidationNode::CheckImages::__anone90351b50102(const TCHAR* InFileName, bool bIsDirectory)
```

Лямбда AST · строки 208–224

```
207 Захват лямбды — [&ImageWrapperModule, &bDirectoryIsEmpty, &InFormat]
209 Записывает в bDirectoryIsEmpty значение false
211 Если (bIsDirectory)
213   Возвращает false
216 Объявляет — EImageFormat Format = ImageWrapperModule.GetImageFormatFromExtension(*FPaths::GetExtension(InFileName));
218 Если (InFormat.IsSet())
220   Возвращает Format == InFormat.GetValue()
223 Возвращает Format != EImageFormat::Invalid
```

<a id="sym-855956"></a>

## FCaptureValidationNode::CheckAudio

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Private/Nodes/CaptureValidationNode.cpp, строка 241 · function

```
FCaptureValidationNode::FResult FCaptureValidationNode::CheckAudio(const FString & InExpectedFileName,const FString & InOutputDirectory)
```

AST · строки 241–311

```
243 Объявляет — static const TArray<FString> SupportedFormats = { TEXT("wav") };
248 Объявляет — IFileManager& FileManager = IFileManager::Get();
250 Если (!FPaths::DirectoryExists(InOutputDirectory))
252   Объявляет — FText Message = LOCTEXT("ConvertAudioNode_Validate_DirectoryMissing", "The output directory is missing");
253   Возвращает MakeError(MoveTemp(Message))
256 Объявляет — FText ResultMessage;
257 Объявляет — bool bDirectoryIsEmpty = true;
258 Объявляет — bool bFilesAreValid = FileManager.IterateDirectory(*InOutputDirectory, [&ResultMessage, &bDirectoryIsEmpty, &InExpectedFileName](const TCHAR* InFileName, bool bIsDirectory) { bDirectoryIsEmpty = false; if (bIsDirectory) { ResultMessage = FText::Format( LOCTEXT("ConvertAudioNode_Validate_UnexpectedDirectory", "Unexpected directory found: {0}"), FText::FromString(FPaths::GetPathLeaf(InFileName))); return false; } FString FileName = FPaths::GetBaseFilename(InFileName); if (FileName != InExpectedFileName) { ResultMessage = FText::Format( LOCTEXT("ConvertAudioNode_Validate_InvalidFileName", "Invalid audio file name: {0}, expected {1}"), FText::FromString(FileName), FText::FromString(InExpectedFileName)); return false; } FString Extension = FPaths::GetExtension(InFileName); if (!SupportedFormats.Contains(Extension)) { FString SupportedFormatsString = FString::Join(SupportedFormats, TEXT(", ")); ResultMessage = FText::Format( LOCTEXT("ConvertAudioNode_Validate_InvalidFormat", "Unsupported audio file format: {0}, supported formats: {1}"), FText::FromString(Extension), FText::FromString(SupportedFormatsString)); return false; } return true; });
299 Если (bDirectoryIsEmpty)
301   Объявляет — FText Message = FText::Format(LOCTEXT("ConvertVideoNode_Validate_EmptyDirectory", "Folder is empty: {0}"), FText::FromString(InOutputDirectory));
302   Возвращает MakeError(MoveTemp(Message))
305 Если (!bFilesAreValid)
307   Возвращает MakeError(MoveTemp(ResultMessage))
310 Возвращает MakeValue()
```

<a id="sym-855957"></a>

## FCaptureValidationNode::CheckAudio::__anone90351b50202

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Private/Nodes/CaptureValidationNode.cpp, строка 259 · function

```
FCaptureValidationNode::CheckAudio::__anone90351b50202(const TCHAR* InFileName, bool bIsDirectory)
```

Лямбда AST · строки 259–297

```
258 Захват лямбды — [&ResultMessage, &bDirectoryIsEmpty, &InExpectedFileName]
260 Записывает в bDirectoryIsEmpty значение false
262 Если (bIsDirectory)
264   Записывает в ResultMessage значение FText::Format( LOCTEXT("ConvertAudioNode_Validate_UnexpectedDirectory", "Unexpected directory found: {0}"), FText::FromString(FPaths::GetPathLeaf(InFileName)))
267   Возвращает false
270 Объявляет — FString FileName = FPaths::GetBaseFilename(InFileName);
272 Если (FileName != InExpectedFileName)
274   Записывает в ResultMessage значение FText::Format( LOCTEXT("ConvertAudioNode_Validate_InvalidFileName", "Invalid audio file name: {0}, expected {1}"), FText::FromString(FileName), FText::FromString(InExpectedFileName))
279   Возвращает false
282 Объявляет — FString Extension = FPaths::GetExtension(InFileName);
284 Если (!SupportedFormats.Contains(Extension))
286   Объявляет — FString SupportedFormatsString = FString::Join(SupportedFormats, TEXT(", "));
288   Записывает в ResultMessage значение FText::Format( LOCTEXT("ConvertAudioNode_Validate_InvalidFormat", "Unsupported audio file format: {0}, supported formats: {1}"), FText::FromString(Extension), FText::FromString(SupportedFormatsString))
293   Возвращает false
296 Возвращает true
```

<a id="sym-855958"></a>

## FCaptureValidationNode::FCaptureValidationNode

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Private/Nodes/CaptureValidationNode.h, строка 18 · prototype

```
FCaptureValidationNode::FCaptureValidationNode(const FCaptureDataConverterParams & InParams,const FTakeMetadata & InTakeMetadata)
```

[Разбор связанной реализации](symbols-0856.md#sym-855950)

<a id="sym-855959"></a>

## FCaptureValidationNode::Prepare

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Private/Nodes/CaptureValidationNode.h, строка 25 · prototype

```
FResult FCaptureValidationNode::Prepare()
```

[Разбор связанной реализации](symbols-0856.md#sym-855951)

<a id="sym-855960"></a>

## FCaptureValidationNode::Run

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Private/Nodes/CaptureValidationNode.h, строка 26 · prototype

```
FResult FCaptureValidationNode::Run()
```

[Разбор связанной реализации](symbols-0856.md#sym-855952)

<a id="sym-855961"></a>

## FCaptureValidationNode::Validate

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Private/Nodes/CaptureValidationNode.h, строка 27 · prototype

```
FResult FCaptureValidationNode::Validate()
```

[Разбор связанной реализации](symbols-0856.md#sym-855953)

<a id="sym-855962"></a>

## FCaptureValidationNode::CheckImages

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Private/Nodes/CaptureValidationNode.h, строка 29 · prototype

```
FResult FCaptureValidationNode::CheckImages(const FString & InImagesPath,TOptional<EImageFormat> InFormat)
```

[Разбор связанной реализации](symbols-0856.md#sym-855954)

<a id="sym-855963"></a>

## FCaptureValidationNode::CheckAudio

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Private/Nodes/CaptureValidationNode.h, строка 30 · prototype

```
FResult FCaptureValidationNode::CheckAudio(const FString & InExpectedFileName,const FString & InAudio)
```

[Разбор связанной реализации](symbols-0856.md#sym-855956)

<a id="sym-855964"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Private/Nodes/ThirdPartyEncoder/CaptureConvertAudioDataThirdParty.cpp, строка 24 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogCaptureConvertAudioDataThirdParty,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-855965"></a>

## FCaptureConvertAudioDataThirdParty::FCaptureConvertAudioDataThirdParty

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Private/Nodes/ThirdPartyEncoder/CaptureConvertAudioDataThirdParty.cpp, строка 26 · function

```
FCaptureConvertAudioDataThirdParty::FCaptureConvertAudioDataThirdParty(UE::CaptureManager::FAudioEncoderCommand InThirdPartyCommand,const FTakeMetadata::FAudio & InAudio,const FString & InOutputDirectory,const FCaptureConvertDataNodeParams & InParams,const FCaptureConvertAudioOutputParams & InAudioParams)
```

AST · строки 26–38

```
33 Инициализирует — : FConvertAudioNode(InAudio, InOutputDirectory) , ThirdPartyCommand(MoveTemp(InThirdPartyCommand)) , Params(InParams) , AudioParams(InAudioParams)
37 Пустое тело функции.
```

<a id="sym-855966"></a>

## FCaptureConvertAudioDataThirdParty::Run

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Private/Nodes/ThirdPartyEncoder/CaptureConvertAudioDataThirdParty.cpp, строка 40 · function

```
FCaptureConvertAudioDataThirdParty::FResult FCaptureConvertAudioDataThirdParty::Run()
```

AST · строки 40–56

```
42 Объявляет — using namespace UE::CaptureManager;
44 Если (Params.StopToken.IsStopRequested())
46   Объявляет — FText Message = LOCTEXT("CaptureConvertAudioNodeTP_AbortedByUser", "Aborted by user");
47   Возвращает MakeError(MoveTemp(Message))
50 Если (FPaths::GetExtension(Audio.Path) == AudioParams.Format)
52   Возвращает CopyAudioFile()
55 Возвращает ConvertAudioFile()
```

<a id="sym-855967"></a>

## FCaptureConvertAudioDataThirdParty::CopyAudioFile

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Private/Nodes/ThirdPartyEncoder/CaptureConvertAudioDataThirdParty.cpp, строка 58 · function

```
FCaptureConvertAudioDataThirdParty::FResult FCaptureConvertAudioDataThirdParty::CopyAudioFile()
```

AST · строки 58–89

```
60 Объявляет — using namespace UE::CaptureManager;
62 Объявляет — FTaskProgress::FTask Task = Params.TaskProgress->StartTask();
64 Объявляет — FString DestinationDirectory = OutputDirectory / Audio.Name;
65 Объявляет — const FString AudioFilePath = FPaths::ConvertRelativePathToFull(Params.TakeOriginDirectory, Audio.Path);
67 Объявляет — FCopyProgressReporter ProgressReporter(Task, Params.StopToken);
68 Объявляет — FString Destination = DestinationDirectory / FPaths::SetExtension(AudioParams.AudioFileName, AudioParams.Format);
70 Объявляет — constexpr bool bReplace = true;
71 Объявляет — constexpr bool bEvenIfReadOnly = true;
72 Объявляет — constexpr bool bAttributes = false;
73 Объявляет — uint32 Result = IFileManager::Get().Copy(*Destination, *AudioFilePath, bReplace, bEvenIfReadOnly, bAttributes, &ProgressReporter);
75 Если (Result == COPY_Fail)
77   Объявляет — FText Message = FText::Format(LOCTEXT("CaptureConvertAudioNodeTP_CopyFailed", "Failed to copy the audio file {0}"), FText::FromString(AudioFilePath));
79   Возвращает MakeError(MoveTemp(Message))
82 Если (Result == COPY_Canceled)
84   Объявляет — FText Message = LOCTEXT("CaptureConvertAudioNodeTP_AbortedByUser", "Aborted by user");
85   Возвращает MakeError(MoveTemp(Message))
88 Возвращает MakeValue()
```

<a id="sym-855968"></a>

## FCaptureConvertAudioDataThirdParty::ConvertAudioFile

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Private/Nodes/ThirdPartyEncoder/CaptureConvertAudioDataThirdParty.cpp, строка 91 · function

```
FCaptureConvertAudioDataThirdParty::FResult FCaptureConvertAudioDataThirdParty::ConvertAudioFile()
```

AST · строки 91–125

```
93 Объявляет — using namespace UE::CaptureManager;
95 Объявляет — FTaskProgress::FTask Task = Params.TaskProgress->StartTask();
97 Объявляет — FString DestinationDirectory = OutputDirectory / Audio.Name;
98 Объявляет — const FString AudioFilePath = FPaths::ConvertRelativePathToFull(Params.TakeOriginDirectory, Audio.Path);
100 Объявляет — const FString AudioOutputFile = FPaths::SetExtension(FPaths::Combine(DestinationDirectory, AudioParams.AudioFileName), AudioParams.Format);
101 Объявляет — FProcessRunnerResult RunnerResult = ThirdPartyCommand.Execute(AudioFilePath, AudioOutputFile, &Params.StopToken);
103 Если (RunnerResult.HasError())
105   Объявляет — EProcessRunnerError RunnerError = RunnerResult.StealError();
107   Объявляет — FText Message;
108   Выбор ветви — switch (RunnerError)
110     Ветка EProcessRunnerError::LaunchFailed
111       Записывает в Message значение LOCTEXT("CaptureConvertAudioNodeTP_ProcessNotFound", "Failed to start the process")
112       Выходит из ближайшего цикла или switch — break;
113     Ветка EProcessRunnerError::Cancelled
114       Записывает в Message значение LOCTEXT("CaptureConvertAudioNodeTP_AbortedByUser", "Aborted by user")
115       Выходит из ближайшего цикла или switch — break;
116     Ветка default
117       Записывает в Message значение LOCTEXT("CaptureConvertAudioNodeTP_ErrorRunning", "Error occurred while running the third party encoder")
118       Выходит из ближайшего цикла или switch — break;
120   Возвращает MakeError(MoveTemp(Message))
123 Вызывает Task.Update(1.0f)
124 Возвращает MakeValue()
```

<a id="sym-855969"></a>

## FCaptureConvertAudioDataThirdParty::FCaptureConvertAudioDataThirdParty

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Private/Nodes/ThirdPartyEncoder/CaptureConvertAudioDataThirdParty.h, строка 16 · prototype

```
FCaptureConvertAudioDataThirdParty::FCaptureConvertAudioDataThirdParty(UE::CaptureManager::FAudioEncoderCommand InThirdPartyCommand,const FTakeMetadata::FAudio & InAudio,const FString & InOutputDirectory,const FCaptureConvertDataNodeParams & InParams,const FCaptureConvertAudioOutputParams & InAudioParams)
```

[Разбор связанной реализации](symbols-0856.md#sym-855965)

<a id="sym-855970"></a>

## FCaptureConvertAudioDataThirdParty::Run

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Private/Nodes/ThirdPartyEncoder/CaptureConvertAudioDataThirdParty.h, строка 25 · prototype

```
FResult FCaptureConvertAudioDataThirdParty::Run()
```

[Разбор связанной реализации](symbols-0856.md#sym-855966)

<a id="sym-855971"></a>

## FCaptureConvertAudioDataThirdParty::CopyAudioFile

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Private/Nodes/ThirdPartyEncoder/CaptureConvertAudioDataThirdParty.h, строка 27 · prototype

```
FResult FCaptureConvertAudioDataThirdParty::CopyAudioFile()
```

[Разбор связанной реализации](symbols-0856.md#sym-855967)

<a id="sym-855972"></a>

## FCaptureConvertAudioDataThirdParty::ConvertAudioFile

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Private/Nodes/ThirdPartyEncoder/CaptureConvertAudioDataThirdParty.h, строка 28 · prototype

```
FResult FCaptureConvertAudioDataThirdParty::ConvertAudioFile()
```

[Разбор связанной реализации](symbols-0856.md#sym-855968)

<a id="sym-855973"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Private/Nodes/ThirdPartyEncoder/CaptureConvertVideoDataThirdParty.cpp, строка 29 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogCaptureConvertVideoDataThirdParty,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-855974"></a>

## UE::CaptureManager::Private::ConvertOrientation

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Private/Nodes/ThirdPartyEncoder/CaptureConvertVideoDataThirdParty.cpp, строка 34 · function

```
void UE::CaptureManager::Private::ConvertOrientation(EMediaOrientation InOrientation,TArray<FString> & OutFilterArray)
```

AST · строки 34–48

```
36 Если (InOrientation == EMediaOrientation::CW90)
38   Вызывает OutFilterArray.Add(TEXT("transpose=clock"))
40 Иначе
40   Если (InOrientation == EMediaOrientation::CW180)
42     Вызывает OutFilterArray.Add(TEXT("transpose=clock,transpose=clock"))
44   Иначе
44     Если (InOrientation == EMediaOrientation::CW270)
46       Вызывает OutFilterArray.Add(TEXT("transpose=cclock"))
```

<a id="sym-855975"></a>

## UE::CaptureManager::Private::ConvertPixelFormat

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Private/Nodes/ThirdPartyEncoder/CaptureConvertVideoDataThirdParty.cpp, строка 50 · function

```
void UE::CaptureManager::Private::ConvertPixelFormat(EMediaTexturePixelFormat InPixelFormat,TArray<FString> & OutFilterArray)
```

AST · строки 50–96

```
52 Если (InPixelFormat == EMediaTexturePixelFormat::U8_RGB)
54   Вызывает OutFilterArray.Add(TEXT("format=rgb0"))
56 Иначе
56   Если (InPixelFormat == EMediaTexturePixelFormat::U8_BGR)
58     Вызывает OutFilterArray.Add(TEXT("format=bgr0"))
60   Иначе
60     Если (InPixelFormat == EMediaTexturePixelFormat::U8_RGBA)
62       Вызывает OutFilterArray.Add(TEXT("format=rgba"))
64     Иначе
64       Если (InPixelFormat == EMediaTexturePixelFormat::U8_BGRA)
66         Вызывает OutFilterArray.Add(TEXT("format=bgra"))
68       Иначе
68         Если (InPixelFormat == EMediaTexturePixelFormat::U8_I444)
70           Вызывает OutFilterArray.Add(TEXT("format=yuvj444p"))
72         Иначе
72           Если (InPixelFormat == EMediaTexturePixelFormat::U8_I420)
74             Вызывает OutFilterArray.Add(TEXT("format=yuvj420p"))
76           Иначе
76             Если (InPixelFormat == EMediaTexturePixelFormat::U8_YUY2)
78               Вызывает OutFilterArray.Add(TEXT("format=yuyv422"))
80             Иначе
80               Если (InPixelFormat == EMediaTexturePixelFormat::U8_NV12)
82                 Вызывает OutFilterArray.Add(TEXT("format=nv12"))
84               Иначе
84                 Если (InPixelFormat == EMediaTexturePixelFormat::U8_Mono)
86                   Вызывает OutFilterArray.Add(TEXT("format=gray"))
88                 Иначе
88                   Если (InPixelFormat == EMediaTexturePixelFormat::U16_Mono)
90                     Вызывает OutFilterArray.Add(TEXT("format=gray16be"))
92                   Иначе
92                     Если (InPixelFormat == EMediaTexturePixelFormat::F_Mono)
94                       Вызывает OutFilterArray.Add(TEXT("format=gray32fbe"))
```

<a id="sym-855976"></a>

## UE::CaptureManager::Private::CreateConversionArguments

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Private/Nodes/ThirdPartyEncoder/CaptureConvertVideoDataThirdParty.cpp, строка 98 · function

```
FString UE::CaptureManager::Private::CreateConversionArguments(EMediaTexturePixelFormat InPixelFormat,EMediaOrientation InOrientation)
```

AST · строки 98–113

```
100 Объявляет — TArray<FString> FilterArray;
102 Вызывает ConvertPixelFormat(InPixelFormat, FilterArray)
103 Вызывает ConvertOrientation(InOrientation, FilterArray)
105 Если (FilterArray.IsEmpty())
107   Возвращает FString()
110 Объявляет — FString Filters = FString::Join(FilterArray, TEXT(","));
112 Возвращает FString::Format(TEXT("-vf \"{0}\""), { Filters })
```

<a id="sym-855977"></a>

## FCaptureConvertVideoDataThirdParty::FCaptureConvertVideoDataThirdParty

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Private/Nodes/ThirdPartyEncoder/CaptureConvertVideoDataThirdParty.cpp, строка 117 · function

```
FCaptureConvertVideoDataThirdParty::FCaptureConvertVideoDataThirdParty(UE::CaptureManager::FVideoEncoderCommand InThirdPartyCommand,const FTakeMetadata::FVideo & InVideo,const FString & InOutputDirectory,const FCaptureConvertDataNodeParams & InParams,const FCaptureConvertVideoOutputParams & InVideoParams)
```

AST · строки 117–128

```
122 Инициализирует — : FConvertVideoNode(InVideo, InOutputDirectory) , ThirdPartyCommand(MoveTemp(InThirdPartyCommand)) , Params(InParams) , VideoParams(InVideoParams)
127 Вызывает checkf(!VideoParams.Format.IsEmpty(), TEXT("Video output format MUST be specified"))
```

<a id="sym-855978"></a>

## FCaptureConvertVideoDataThirdParty::Run

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Private/Nodes/ThirdPartyEncoder/CaptureConvertVideoDataThirdParty.cpp, строка 130 · function

```
FCaptureConvertVideoDataThirdParty::FResult FCaptureConvertVideoDataThirdParty::Run()
```

AST · строки 130–157

```
132 Объявляет — using namespace UE::CaptureManager;
134 Если (Params.StopToken.IsStopRequested())
136   Объявляет — FText Message = LOCTEXT("CaptureConvertVideoNodeTP_AbortedByUser", "Aborted by user");
137   Возвращает MakeError(MoveTemp(Message))
140 Если (!Video.PathType.IsSet())
142   Записывает в Video.PathType значение FTakeMetadataPathUtils::DetectPathType(Video.Path)
143   Объявляет — FString PathTypeString = FTakeMetadataPathUtils::PathTypeToString(Video.PathType.GetValue());
144   Вызывает UE_LOGF(LogCaptureConvertVideoDataThirdParty, Display, "PathType for %ls is unspecified, setting to detected type %ls", *Video.Path, *PathTypeString)
146 Иначе
148   Вызывает FTakeMetadataPathUtils::ValidatePathType(Video.Path, Video.PathType.GetValue())
151 Если (ShouldCopy())
153   Возвращает CopyData()
156 Возвращает ConvertData()
```

<a id="sym-855979"></a>

## FCaptureConvertVideoDataThirdParty::ConvertData

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Private/Nodes/ThirdPartyEncoder/CaptureConvertVideoDataThirdParty.cpp, строка 159 · function

```
FCaptureConvertVideoDataThirdParty::FResult FCaptureConvertVideoDataThirdParty::ConvertData()
```

AST · строки 159–231

```
161 Объявляет — using namespace UE::CaptureManager;
163 Объявляет — FTaskProgress::FTask Task = Params.TaskProgress->StartTask();
165 Объявляет — FString VideoFilePath = FPaths::ConvertRelativePathToFull(Params.TakeOriginDirectory, Video.Path);
166 Объявляет — FString DestinationDirectory = OutputDirectory / Video.Name;
168 Если (!FPaths::DirectoryExists(DestinationDirectory))
170   Объявляет — bool bSuccess = IFileManager::Get().MakeDirectory(*DestinationDirectory, true);
171   Если (!bSuccess)
173     Объявляет — FText Message = FText::Format( LOCTEXT("CaptureConvertVideoNodeTP_FailedToCreateDirectory", "Failed to create encoder output directory: {0}"), FText::FromString(DestinationDirectory) );
178     Вызывает UE_LOGF(LogCaptureConvertVideoDataThirdParty, Error, "%ls", *Message.ToString())
179     Возвращает MakeError(MoveTemp(Message))
183 Если (Video.PathType.IsSet() && Video.PathType.GetValue() == FTakeMetadata::FVideo::EPathType::Folder)
185   Объявляет — using namespace UE::CaptureData;
187   Объявляет — FString FilePattern = GetFileNameFormat(VideoFilePath);
188   Если (FilePattern.IsEmpty())
190     Объявляет — FText Message = FText::Format( LOCTEXT("CaptureConvertVideoNodeTP_FailedToDetectFilePattern", "Failed to detect the file pattern for directory: {0}"), FText::FromString(VideoFilePath) );
195     Вызывает UE_LOGF(LogCaptureConvertVideoDataThirdParty, Error, "%ls", *Message.ToString())
197     Возвращает MakeError(MoveTemp(Message))
200   Записывает в VideoFilePath значение FPaths::Combine(VideoFilePath, FilePattern)
203 Объявляет — const FString ImageFileName = FString::Format(TEXT("{0}_%06d.{1}"), { VideoParams.ImageFileName, VideoParams.Format });
204 Объявляет — const FString ImageFilePath = FPaths::Combine(DestinationDirectory, ImageFileName);
206 Объявляет — const FString ConversionArguments = Private::CreateConversionArguments(VideoParams.OutputPixelFormat, VideoParams.Rotation);
207 Объявляет — FProcessRunnerResult RunnerResult = ThirdPartyCommand.Execute(VideoFilePath, ImageFilePath, ConversionArguments, &Params.StopToken);
209 Если (RunnerResult.HasError())
211   Объявляет — EProcessRunnerError RunnerError = RunnerResult.StealError();
213   Объявляет — FText Message;
214   Выбор ветви — switch (RunnerError)
216     Ветка EProcessRunnerError::LaunchFailed
217       Записывает в Message значение LOCTEXT("CaptureConvertVideoNodeTP_ProcessNotFound", "Failed to start the process")
218       Выходит из ближайшего цикла или switch — break;
219     Ветка EProcessRunnerError::Cancelled
220       Записывает в Message значение LOCTEXT("CaptureConvertVideoNodeTP_AbortedByUser", "Aborted by user")
221       Выходит из ближайшего цикла или switch — break;
222     Ветка default
223       Записывает в Message значение LOCTEXT("CaptureConvertVideoNodeTP_ErrorRunning", "Error occurred while running the third party encoder.")
224       Выходит из ближайшего цикла или switch — break;
226   Возвращает MakeError(MoveTemp(Message))
229 Вызывает Task.Update(1.0f)
230 Возвращает MakeValue()
```

<a id="sym-855980"></a>

## FCaptureConvertVideoDataThirdParty::ShouldCopy

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Private/Nodes/ThirdPartyEncoder/CaptureConvertVideoDataThirdParty.cpp, строка 233 · function

```
bool FCaptureConvertVideoDataThirdParty::ShouldCopy() const
```

AST · строки 233–300

```
235 Объявляет — FCaptureManagerMediaRWModule& MediaRWModule = FModuleManager::LoadModuleChecked<FCaptureManagerMediaRWModule>("CaptureManagerMediaRW");
238 Если (!Video.PathType.IsSet() || Video.PathType.GetValue() != FTakeMetadata::FVideo::EPathType::Folder)
240   Возвращает false
243 Объявляет — TUniquePtr<IVideoReader> VideoReader = MediaRWModule.Get().CreateVideoReaderByFormat(TEXT("image_sequence"));
245 Если (!VideoReader)
247   Возвращает false
250 Объявляет — const FString VideoFilePath = FPaths::ConvertRelativePathToFull(Params.TakeOriginDirectory, Video.Path);
251 Объявляет — TOptional<FText> Error = VideoReader->Open(VideoFilePath);
253 Если (Error.IsSet())
255   Возвращает false
258 Объявляет — TValueOrError<TUniquePtr<UE::CaptureManager::FMediaTextureSample>, FText> ReadResult = VideoReader->Next();
259 Если (!ReadResult.IsValid())
261   Возвращает false
264 Объявляет — TUniquePtr<UE::CaptureManager::FMediaTextureSample> Sample = ReadResult.StealValue();
266 Если (!Sample)
268   Возвращает false
271 Объявляет — IFileManager& FileManager = IFileManager::Get();
272 Объявляет — IImageWrapperModule& ImageWrapperModule = FModuleManager::Get().LoadModuleChecked<IImageWrapperModule>(TEXT("ImageWrapper"));
274 Объявляет — FString Extension;
275 Вызывает FileManager.IterateDirectory(*VideoFilePath, [&Extension, &ImageWrapperModule](const TCHAR* InFilenameOrDirectory, bool bInIsDirectory) { if (bInIsDirectory) { return true; } Extension = FPaths::GetExtension(InFilenameOrDirectory, false); if (ImageWrapperModule.GetImageFormatFromExtension(*Extension) != EImageFormat::Invalid) { // Found the correct extension and return false to exit the iteration return false; } return true; })
292 Если (Sample->CurrentFormat == VideoParams.OutputPixelFormat && VideoParams.Rotation == EMediaOrientation::Original && VideoParams.Format == Extension)
296   Возвращает true
299 Возвращает false
```

<a id="sym-855981"></a>

## FCaptureConvertVideoDataThirdParty::ShouldCopy::__anon4fadb2db0102

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Private/Nodes/ThirdPartyEncoder/CaptureConvertVideoDataThirdParty.cpp, строка 276 · function

```
FCaptureConvertVideoDataThirdParty::ShouldCopy::__anon4fadb2db0102(const TCHAR* InFilenameOrDirectory, bool bInIsDirectory)
```

Лямбда AST · строки 276–290

```
275 Захват лямбды — [&Extension, &ImageWrapperModule]
277 Если (bInIsDirectory)
279   Возвращает true
282 Записывает в Extension значение FPaths::GetExtension(InFilenameOrDirectory, false)
283 Если (ImageWrapperModule.GetImageFormatFromExtension(*Extension) != EImageFormat::Invalid)
286   Возвращает false
289 Возвращает true
```

<a id="sym-855982"></a>

## FCaptureConvertVideoDataThirdParty::CopyData

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Private/Nodes/ThirdPartyEncoder/CaptureConvertVideoDataThirdParty.cpp, строка 302 · function

```
FCaptureConvertVideoDataThirdParty::FResult FCaptureConvertVideoDataThirdParty::CopyData()
```

AST · строки 302–388

```
304 Объявляет — using namespace UE::CaptureManager;
306 Объявляет — const FString VideoFolderPath = FPaths::ConvertRelativePathToFull(Params.TakeOriginDirectory, Video.Path);
308 Объявляет — IFileManager& FileManager = IFileManager::Get();
310 Объявляет — TArray<FString> ImagesToCopy;
311 Вызывает FileManager.FindFiles(ImagesToCopy, *VideoFolderPath, Video.Format.IsEmpty() ? nullptr : *Video.Format)
313 Объявляет — IImageWrapperModule& ImageWrapperModule = FModuleManager::Get().LoadModuleChecked<IImageWrapperModule>(TEXT("ImageWrapper"));
314 Вызывает ImagesToCopy.RemoveAllSwap([&ImageWrapperModule](const FString& InFilePath) { return ImageWrapperModule.GetImageFormatFromExtension(*InFilePath) == EImageFormat::Invalid; })
319 Если (ImagesToCopy.IsEmpty())
321   Объявляет — FText ExtensionPostfix = Video.Format.IsEmpty() ? FText() : FText::Format(LOCTEXT("CaptureConvertVideoTP_Extension", " with specified extension .{0}"), FText::FromString(Video.Format));
322   Объявляет — FText Message = FText::Format(LOCTEXT("CaptureConvertVideoNodeTP_EmptyData", "Copy image data failed. No image data found at {0}{1}"), FText::FromString(VideoFolderPath), ExtensionPostfix);
323   Вызывает UE_LOGF(LogCaptureConvertVideoDataThirdParty, Error, "%ls", *Message.ToString())
325   Возвращает MakeError(MoveTemp(Message))
328 Объявляет — using namespace UE::CaptureData;
330 Объявляет — FRegexPattern Pattern = GetRegexPattern();
331 Вызывает ImagesToCopy.Sort([&Pattern](const FString& InLeft, const FString& InRight) { FString Dummy; FString LeftDigits, RightDigits; bool bSuccess = ExtractInfoFromFileName(Pattern, InLeft, Dummy, LeftDigits, Dummy); bSuccess = bSuccess && ExtractInfoFromFileName(Pattern, InRight, Dummy, RightDigits, Dummy); if (bSuccess) { return FCString::Atoi(*LeftDigits) < FCString::Atoi(*RightDigits); } return InLeft < InRight; })
346 Если (!Video.FramesCount.IsSet() || Video.FramesCount.GetValue() == 0)
348   Записывает в Video.FramesCount значение ImagesToCopy.Num()
351 Объявляет — FTaskProgress::FTask Task = Params.TaskProgress->StartTask();
352 Объявляет — TSharedPtr<FTaskProgress> TaskProgress = MakeShared<FTaskProgress>(Video.FramesCount.GetValue(), FTaskProgress::FProgressReporter::CreateLambda([&Task](float InProgress) { Task.Update(InProgress); }));
357 Объявляет — FString DestinationDirectory = OutputDirectory / Video.Name;
359 Перебор — for (const FString& FilePath : ImagesToCopy)
361   Объявляет — FTaskProgress::FTask InnerTask = TaskProgress->StartTask();
363   Объявляет — FCopyProgressReporter ProgressReporter(InnerTask, Params.StopToken);
365   Объявляет — FString Destination = DestinationDirectory / FilePath;
366   Объявляет — FString Source = VideoFolderPath / FilePath;
368   Объявляет — constexpr bool bReplace = true;
369   Объявляет — constexpr bool bEvenIfReadOnly = true;
370   Объявляет — constexpr bool bAttributes = false;
371   Объявляет — uint32 CopyResult = FileManager.Copy(*Destination, *Source, bReplace, bEvenIfReadOnly, bAttributes, &ProgressReporter);
373   Если (CopyResult == COPY_Fail)
375     Объявляет — FText Message = FText::Format(LOCTEXT("CaptureConvertVideoNodeTP_CopyFailed", "Failed to copy file {0} from {1} to {2}"), FText::FromString(FilePath), FText::FromString(VideoFolderPath), FText::FromString(DestinationDirectory));
377     Возвращает MakeError(MoveTemp(Message))
380   Если (CopyResult == COPY_Canceled)
382     Объявляет — FText Message = LOCTEXT("CaptureConvertVideoNodeTP_CopyAbortedByUser", "Image data copy aborted by user");
383     Возвращает MakeError(MoveTemp(Message))
387 Возвращает MakeValue()
```

<a id="sym-855983"></a>

## FCaptureConvertVideoDataThirdParty::CopyData::__anon4fadb2db0202

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Private/Nodes/ThirdPartyEncoder/CaptureConvertVideoDataThirdParty.cpp, строка 315 · function

```
FCaptureConvertVideoDataThirdParty::CopyData::__anon4fadb2db0202(const FString& InFilePath)
```

Лямбда AST · строки 315–317

```
314 Захват лямбды — [&ImageWrapperModule]
316 Возвращает ImageWrapperModule.GetImageFormatFromExtension(*InFilePath) == EImageFormat::Invalid
```

<a id="sym-855984"></a>

## FCaptureConvertVideoDataThirdParty::CopyData::__anon4fadb2db0302

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Private/Nodes/ThirdPartyEncoder/CaptureConvertVideoDataThirdParty.cpp, строка 332 · function

```
FCaptureConvertVideoDataThirdParty::CopyData::__anon4fadb2db0302(const FString& InLeft, const FString& InRight)
```

Лямбда AST · строки 332–344

```
331 Захват лямбды — [&Pattern]
333 Объявляет — FString Dummy;
334 Объявляет — FString LeftDigits, RightDigits;
335 Объявляет — bool bSuccess = ExtractInfoFromFileName(Pattern, InLeft, Dummy, LeftDigits, Dummy);
336 Записывает в bSuccess значение bSuccess && ExtractInfoFromFileName(Pattern, InRight, Dummy, RightDigits, Dummy)
338 Если (bSuccess)
340   Возвращает FCString::Atoi(*LeftDigits) < FCString::Atoi(*RightDigits)
343 Возвращает InLeft < InRight
```

<a id="sym-855985"></a>

## FCaptureConvertVideoDataThirdParty::CopyData::__anon4fadb2db0402

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Private/Nodes/ThirdPartyEncoder/CaptureConvertVideoDataThirdParty.cpp, строка 353 · function

```
FCaptureConvertVideoDataThirdParty::CopyData::__anon4fadb2db0402(float InProgress)
```

Лямбда AST · строки 353–355

```
352 Захват лямбды — [&Task]
354 Вызывает Task.Update(InProgress)
```

<a id="sym-855986"></a>

## FCaptureConvertVideoDataThirdParty::FCaptureConvertVideoDataThirdParty

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Private/Nodes/ThirdPartyEncoder/CaptureConvertVideoDataThirdParty.h, строка 15 · prototype

```
FCaptureConvertVideoDataThirdParty::FCaptureConvertVideoDataThirdParty(UE::CaptureManager::FVideoEncoderCommand InThirdPartyCommand,const FTakeMetadata::FVideo & InVideo,const FString & InOutputDirectory,const FCaptureConvertDataNodeParams & InParams,const FCaptureConvertVideoOutputParams & InVideoParams)
```

[Разбор связанной реализации](symbols-0856.md#sym-855977)

<a id="sym-855987"></a>

## FCaptureConvertVideoDataThirdParty::Run

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Private/Nodes/ThirdPartyEncoder/CaptureConvertVideoDataThirdParty.h, строка 23 · prototype

```
FResult FCaptureConvertVideoDataThirdParty::Run()
```

[Разбор связанной реализации](symbols-0856.md#sym-855978)

<a id="sym-855988"></a>

## FCaptureConvertVideoDataThirdParty::ConvertData

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Private/Nodes/ThirdPartyEncoder/CaptureConvertVideoDataThirdParty.h, строка 25 · prototype

```
FResult FCaptureConvertVideoDataThirdParty::ConvertData()
```

[Разбор связанной реализации](symbols-0856.md#sym-855979)

<a id="sym-855989"></a>

## FCaptureConvertVideoDataThirdParty::ShouldCopy

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Private/Nodes/ThirdPartyEncoder/CaptureConvertVideoDataThirdParty.h, строка 26 · prototype

```
bool FCaptureConvertVideoDataThirdParty::ShouldCopy() const
```

[Разбор связанной реализации](symbols-0856.md#sym-855980)

<a id="sym-855990"></a>

## FCaptureConvertVideoDataThirdParty::CopyData

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Private/Nodes/ThirdPartyEncoder/CaptureConvertVideoDataThirdParty.h, строка 27 · prototype

```
FResult FCaptureConvertVideoDataThirdParty::CopyData()
```

[Разбор связанной реализации](symbols-0856.md#sym-855982)

<a id="sym-855991"></a>

## UE::CaptureManager::WrapInQuotes

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Private/Nodes/ThirdPartyEncoder/CaptureThirdPartyNodeUtils.cpp, строка 10 · function

```
FString UE::CaptureManager::WrapInQuotes(const FString & InString)
```

AST · строки 10–18

```
12 Если (InString.StartsWith(TEXT("\"")) && InString.EndsWith(TEXT("\"")))
14   Возвращает InString
17 Возвращает FString::Format(TEXT("\"{0}\""), { InString })
```

<a id="sym-855992"></a>

## UE::CaptureManager::ReadPipe

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Private/Nodes/ThirdPartyEncoder/CaptureThirdPartyNodeUtils.cpp, строка 20 · function

```
TArray<uint8> UE::CaptureManager::ReadPipe(void * InReadPipe)
```

AST · строки 20–30

```
22 Объявляет — TArray<uint8> CommandOutput;
23 Объявляет — bool Read = FPlatformProcess::ReadPipeToArray(InReadPipe, CommandOutput);
24 Если (!Read)
26   Вызывает CommandOutput.Empty()
29 Возвращает CommandOutput
```

<a id="sym-855993"></a>

## UE::CaptureManager::WrapInQuotes

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Private/Nodes/ThirdPartyEncoder/CaptureThirdPartyNodeUtils.h, строка 10 · prototype

```
FString UE::CaptureManager::WrapInQuotes(const FString & InString)
```

[Разбор связанной реализации](symbols-0856.md#sym-855991)

<a id="sym-855994"></a>

## UE::CaptureManager::ReadPipe

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Private/Nodes/ThirdPartyEncoder/CaptureThirdPartyNodeUtils.h, строка 11 · prototype

```
TArray<uint8> UE::CaptureManager::ReadPipe(void * InReadPipe)
```

[Разбор связанной реализации](symbols-0856.md#sym-855992)

<a id="sym-855995"></a>

## FCaptureDataConverter::DECLARE_DELEGATE_OneParam

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Public/CaptureDataConverter.h, строка 47 · prototype

```
FCaptureDataConverter::DECLARE_DELEGATE_OneParam(FProgressReporter,double InProgress)
```

Явное объявление · строки 47–47

```
Объявляет одноадресный делегат. Аргументы объявления — (FProgressReporter,double InProgress). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-855996"></a>

## FCaptureDataConverter::FCaptureDataConverter

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Public/CaptureDataConverter.h, строка 49 · prototype

```
UE_API FCaptureDataConverter::FCaptureDataConverter()
```

[Разбор связанной реализации](symbols-0856.md#sym-855854)

<a id="sym-855997"></a>

## FCaptureDataConverter::~FCaptureDataConverter

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Public/CaptureDataConverter.h, строка 50 · prototype

```
UE_API FCaptureDataConverter::~FCaptureDataConverter()
```

[Разбор связанной реализации](symbols-0856.md#sym-855855)

<a id="sym-855998"></a>

## FCaptureDataConverter::AddCustomNode

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Public/CaptureDataConverter.h, строка 52 · prototype

```
UE_API void FCaptureDataConverter::AddCustomNode(TSharedPtr<FCaptureConvertCustomData> InCustomNode)
```

[Разбор связанной реализации](symbols-0856.md#sym-855856)

<a id="sym-855999"></a>

## FCaptureDataConverter::AddSyncNode

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Public/CaptureDataConverter.h, строка 53 · prototype

```
UE_API void FCaptureDataConverter::AddSyncNode(TSharedPtr<FCaptureConvertCustomData> InCustomNode)
```

[Разбор связанной реализации](symbols-0856.md#sym-855857)

<a id="sym-856000"></a>

## FCaptureDataConverter::Run

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/Public/CaptureDataConverter.h, строка 55 · prototype

```
UE_API FCaptureDataConverterResult<void> FCaptureDataConverter::Run(FCaptureDataConverterParams InParams,FProgressReporter InProgressReporter)
```

[Разбор связанной реализации](symbols-0856.md#sym-855858)

