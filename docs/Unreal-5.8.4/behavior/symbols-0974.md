# Записи 973001–974000

[По модулям](README.md) · [Предыдущий том](symbols-0973.md) · [Следующий том](symbols-0975.md)

<a id="sym-973001"></a>

## UE::Insights::CookProfiler::FCookProfilerManager::Tick

Source/Developer/TraceInsights/Private/Insights/CookProfiler/CookProfilerManager.cpp, строка 129 · function

```
bool UE::Insights::CookProfiler::FCookProfilerManager::Tick(float DeltaTime)
```

AST · строки 129–166

```
132 Если (!bIsAvailable && AvailabilityCheck.Tick())
134   Объявляет — bool bShouldBeAvailable = false;
136   Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> Session = FInsightsManager::Get()->GetSession();
137   Если (Session.IsValid())
139     Объявляет — const TraceServices::ICookProfilerProvider* CookProvider = TraceServices::ReadCookProfilerProvider(*Session.Get());
140     Если (CookProvider)
142       Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScope(*CookProvider);
144       Объявляет — TSharedPtr<FTabManager> TabManagerShared = TimingTabManager.Pin();
145       Если (CookProvider && CookProvider->GetNumPackages() > 0 && TabManagerShared.IsValid())
147         Записывает в bIsAvailable значение true
148         Вызывает TabManagerShared->TryInvokeTab(FCookProfilerTabs::PackageTableTreeViewTabID, true)
151       Если (Session->IsAnalysisComplete())
154         Вызывает AvailabilityCheck.Disable()
158   Иначе
161     Вызывает AvailabilityCheck.Disable()
165 Возвращает true
```

<a id="sym-973002"></a>

## UE::Insights::CookProfiler::FCookProfilerManager::OnSessionChanged

Source/Developer/TraceInsights/Private/Insights/CookProfiler/CookProfilerManager.cpp, строка 170 · function

```
void UE::Insights::CookProfiler::FCookProfilerManager::OnSessionChanged()
```

AST · строки 170–181

```
172 Записывает в bIsAvailable значение false
173 Если (FInsightsManager::Get()->GetSession().IsValid())
175   Вызывает AvailabilityCheck.Enable(0.5)
177 Иначе
179   Вызывает AvailabilityCheck.Disable()
```

<a id="sym-973003"></a>

## UE::Insights::CookProfiler::FCookProfilerManager::RegisterTimingProfilerLayoutExtensions

Source/Developer/TraceInsights/Private/Insights/CookProfiler/CookProfilerManager.cpp, строка 185 · function

```
void UE::Insights::CookProfiler::FCookProfilerManager::RegisterTimingProfilerLayoutExtensions(FInsightsMajorTabExtender & InOutExtender)
```

AST · строки 185–201

```
187 Записывает в TimingTabManager значение InOutExtender.GetTabManager()
189 Объявляет — FMinorTabConfig& MinorTabConfig = InOutExtender.AddMinorTabConfig();
190 Записывает в MinorTabConfig.TabId значение FCookProfilerTabs::PackageTableTreeViewTabID
191 Записывает в MinorTabConfig.TabLabel значение LOCTEXT("PackageTableTreeViewTabTitle", "Packages")
192 Записывает в MinorTabConfig.TabTooltip значение LOCTEXT("PackageTableTreeViewTabTitleTooltip", "Opens the Packages Tree View tab, that allows cook profiling.")
193 Записывает в MinorTabConfig.TabIcon значение FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.PackagesView")
194 Записывает в MinorTabConfig.OnSpawnTab значение FOnSpawnTab::CreateRaw(this, &FCookProfilerManager::SpawnTab_PackageTableTreeView)
195 Записывает в MinorTabConfig.CanSpawnTab значение FCanSpawnTab::CreateRaw(this, &FCookProfilerManager::CanSpawnTab_PackageTableTreeView)
196 Записывает в MinorTabConfig.WorkspaceGroup значение InOutExtender.GetWorkspaceGroup()
198 Вызывает InOutExtender.GetLayoutExtender().ExtendLayout(FTimingProfilerTabs::StatsCountersID , ELayoutExtensionPosition::After , FTabManager::FTab(FCookProfilerTabs::PackageTableTreeViewTabID, ETabState::ClosedTab))
```

<a id="sym-973004"></a>

## UE::Insights::CookProfiler::FCookProfilerManager::SpawnTab_PackageTableTreeView

Source/Developer/TraceInsights/Private/Insights/CookProfiler/CookProfilerManager.cpp, строка 205 · function

```
TSharedRef<SDockTab> UE::Insights::CookProfiler::FCookProfilerManager::SpawnTab_PackageTableTreeView(const FSpawnTabArgs & Args)
```

AST · строки 205–221

```
207 Объявляет — TSharedRef<FPackageTable> PackageTable = MakeShared<FPackageTable>();
208 Вызывает PackageTable->Reset()
209 Вызывает PackageTable->SetDisplayName(LOCTEXT("PackageTableTreeViewTabTitle", "Packages"))
211 Объявляет — const TSharedRef<SDockTab> DockTab = SNew(SDockTab) .ShouldAutosize(false) .TabRole(ETabRole::PanelTab) [ SAssignNew(PackageTableTreeView, SPackageTableTreeView, PackageTable) ];
218 Вызывает DockTab->SetOnTabClosed(SDockTab::FOnTabClosedCallback::CreateRaw(this, &FCookProfilerManager::OnPackageTableTreeViewTabClosed))
220 Возвращает DockTab
```

<a id="sym-973005"></a>

## UE::Insights::CookProfiler::FCookProfilerManager::CanSpawnTab_PackageTableTreeView

Source/Developer/TraceInsights/Private/Insights/CookProfiler/CookProfilerManager.cpp, строка 225 · function

```
bool UE::Insights::CookProfiler::FCookProfilerManager::CanSpawnTab_PackageTableTreeView(const FSpawnTabArgs & Args)
```

AST · строки 225–228

```
227 Возвращает bIsAvailable
```

<a id="sym-973006"></a>

## UE::Insights::CookProfiler::FCookProfilerManager::OnPackageTableTreeViewTabClosed

Source/Developer/TraceInsights/Private/Insights/CookProfiler/CookProfilerManager.cpp, строка 232 · function

```
void UE::Insights::CookProfiler::FCookProfilerManager::OnPackageTableTreeViewTabClosed(TSharedRef<SDockTab> TabBeingClosed)
```

AST · строки 232–240

```
234 Если (PackageTableTreeView.IsValid())
236   Вызывает PackageTableTreeView->OnClose()
239 Вызывает PackageTableTreeView.Reset()
```

<a id="sym-973007"></a>

## UE::Insights::CookProfiler::FCookProfilerManager::OnWindowClosedEvent

Source/Developer/TraceInsights/Private/Insights/CookProfiler/CookProfilerManager.cpp, строка 244 · function

```
void UE::Insights::CookProfiler::FCookProfilerManager::OnWindowClosedEvent()
```

AST · строки 244–262

```
246 Если (PackageTableTreeView.IsValid())
248   Вызывает PackageTableTreeView->OnClose()
251 Объявляет — TSharedPtr<FTabManager> TimingTabManagerSharedPtr = TimingTabManager.Pin();
253 Если (TimingTabManagerSharedPtr.IsValid())
255   Объявляет — TSharedPtr<SDockTab> Tab = TimingTabManagerSharedPtr->FindExistingLiveTab(FCookProfilerTabs::PackageTableTreeViewTabID);
256   Если (Tab.IsValid())
258     Вызывает Tab->RequestCloseTab()
259     Вызывает Tab->RemoveTabFromParent()
```

<a id="sym-973008"></a>

## UE::Insights::CookProfiler::FCookProfilerManager::FCookProfilerManager

Source/Developer/TraceInsights/Private/Insights/CookProfiler/CookProfilerManager.h, строка 38 · prototype

```
UE::Insights::CookProfiler::FCookProfilerManager::FCookProfilerManager(TSharedRef<FUICommandList> InCommandList)
```

[Разбор связанной реализации](symbols-0973.md#sym-972995)

Комментарий исходника

```
Creates the Cook Profiler manager, only one instance can exist.
```

<a id="sym-973009"></a>

## UE::Insights::CookProfiler::FCookProfilerManager::~FCookProfilerManager

Source/Developer/TraceInsights/Private/Insights/CookProfiler/CookProfilerManager.h, строка 41 · prototype

```
UE::Insights::CookProfiler::FCookProfilerManager::~FCookProfilerManager()
```

[Разбор связанной реализации](symbols-0973.md#sym-972998)

Комментарий исходника

```
Virtual destructor.
```

<a id="sym-973010"></a>

## UE::Insights::CookProfiler::FCookProfilerManager::CreateInstance

Source/Developer/TraceInsights/Private/Insights/CookProfiler/CookProfilerManager.h, строка 44 · prototype

```
TSharedPtr<FCookProfilerManager> UE::Insights::CookProfiler::FCookProfilerManager::CreateInstance()
```

[Разбор связанной реализации](symbols-0973.md#sym-972994)

Комментарий исходника

```
Creates an instance of the CookProfiler manager.
```

<a id="sym-973011"></a>

## UE::Insights::CookProfiler::FCookProfilerManager::Get

Source/Developer/TraceInsights/Private/Insights/CookProfiler/CookProfilerManager.h, строка 53 · prototype

```
TSharedPtr<FCookProfilerManager> UE::Insights::CookProfiler::FCookProfilerManager::Get()
```

[Разбор связанной реализации](symbols-0973.md#sym-972993)

Комментарий исходника

```
@return the global instance of the Cook Profiler manager.
This is an internal singleton and cannot be used outside TraceInsights.
For external use:
    IUnrealInsightsModule& Module = FModuleManager::Get().LoadModuleChecked<IUnrealInsightsModule>("TraceInsights");
    Module.GetCookProfilerManager();
```

<a id="sym-973012"></a>

## UE::Insights::CookProfiler::FCookProfilerManager::Initialize

Source/Developer/TraceInsights/Private/Insights/CookProfiler/CookProfilerManager.h, строка 58 · prototype

```
void UE::Insights::CookProfiler::FCookProfilerManager::Initialize(IUnrealInsightsModule & InsightsModule)
```

[Разбор связанной реализации](symbols-0973.md#sym-972996)

<a id="sym-973013"></a>

## UE::Insights::CookProfiler::FCookProfilerManager::Shutdown

Source/Developer/TraceInsights/Private/Insights/CookProfiler/CookProfilerManager.h, строка 59 · prototype

```
void UE::Insights::CookProfiler::FCookProfilerManager::Shutdown()
```

[Разбор связанной реализации](symbols-0973.md#sym-972997)

<a id="sym-973014"></a>

## UE::Insights::CookProfiler::FCookProfilerManager::RegisterMajorTabs

Source/Developer/TraceInsights/Private/Insights/CookProfiler/CookProfilerManager.h, строка 60 · prototype

```
void UE::Insights::CookProfiler::FCookProfilerManager::RegisterMajorTabs(IUnrealInsightsModule & InsightsModule)
```

[Разбор связанной реализации](symbols-0973.md#sym-972999)

<a id="sym-973015"></a>

## UE::Insights::CookProfiler::FCookProfilerManager::UnregisterMajorTabs

Source/Developer/TraceInsights/Private/Insights/CookProfiler/CookProfilerManager.h, строка 61 · prototype

```
void UE::Insights::CookProfiler::FCookProfilerManager::UnregisterMajorTabs()
```

[Разбор связанной реализации](symbols-0973.md#sym-973000)

<a id="sym-973016"></a>

## UE::Insights::CookProfiler::FCookProfilerManager::OnWindowClosedEvent

Source/Developer/TraceInsights/Private/Insights/CookProfiler/CookProfilerManager.h, строка 62 · prototype

```
void UE::Insights::CookProfiler::FCookProfilerManager::OnWindowClosedEvent()
```

[Разбор связанной реализации](symbols-0974.md#sym-973007)

<a id="sym-973017"></a>

## UE::Insights::CookProfiler::FCookProfilerManager::SpawnTab_PackageTableTreeView

Source/Developer/TraceInsights/Private/Insights/CookProfiler/CookProfilerManager.h, строка 66 · prototype

```
TSharedRef<SDockTab> UE::Insights::CookProfiler::FCookProfilerManager::SpawnTab_PackageTableTreeView(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0974.md#sym-973004)

<a id="sym-973018"></a>

## UE::Insights::CookProfiler::FCookProfilerManager::CanSpawnTab_PackageTableTreeView

Source/Developer/TraceInsights/Private/Insights/CookProfiler/CookProfilerManager.h, строка 67 · prototype

```
bool UE::Insights::CookProfiler::FCookProfilerManager::CanSpawnTab_PackageTableTreeView(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0974.md#sym-973005)

<a id="sym-973019"></a>

## UE::Insights::CookProfiler::FCookProfilerManager::OnPackageTableTreeViewTabClosed

Source/Developer/TraceInsights/Private/Insights/CookProfiler/CookProfilerManager.h, строка 68 · prototype

```
void UE::Insights::CookProfiler::FCookProfilerManager::OnPackageTableTreeViewTabClosed(TSharedRef<SDockTab> TabBeingClosed)
```

[Разбор связанной реализации](symbols-0974.md#sym-973006)

<a id="sym-973020"></a>

## UE::Insights::CookProfiler::FCookProfilerManager::IsAvailable

Source/Developer/TraceInsights/Private/Insights/CookProfiler/CookProfilerManager.h, строка 72 · function

```
bool UE::Insights::CookProfiler::FCookProfilerManager::IsAvailable()
```

AST · строки 72–72

```
72 Возвращает bIsAvailable
```

<a id="sym-973021"></a>

## UE::Insights::CookProfiler::FCookProfilerManager::OnSessionChanged

Source/Developer/TraceInsights/Private/Insights/CookProfiler/CookProfilerManager.h, строка 74 · prototype

```
void UE::Insights::CookProfiler::FCookProfilerManager::OnSessionChanged()
```

[Разбор связанной реализации](symbols-0974.md#sym-973002)

<a id="sym-973022"></a>

## UE::Insights::CookProfiler::FCookProfilerManager::Tick

Source/Developer/TraceInsights/Private/Insights/CookProfiler/CookProfilerManager.h, строка 78 · prototype

```
bool UE::Insights::CookProfiler::FCookProfilerManager::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0974.md#sym-973001)

Комментарий исходника

```
Updates this manager, done through FCoreTicker.
```

<a id="sym-973023"></a>

## UE::Insights::CookProfiler::FCookProfilerManager::RegisterTimingProfilerLayoutExtensions

Source/Developer/TraceInsights/Private/Insights/CookProfiler/CookProfilerManager.h, строка 80 · prototype

```
void UE::Insights::CookProfiler::FCookProfilerManager::RegisterTimingProfilerLayoutExtensions(FInsightsMajorTabExtender & InOutExtender)
```

[Разбор связанной реализации](symbols-0974.md#sym-973003)

<a id="sym-973024"></a>

## UE::Insights::CookProfiler::FPackageEntry::FPackageEntry

Source/Developer/TraceInsights/Private/Insights/CookProfiler/ViewModels/PackageEntry.cpp, строка 13 · function

```
UE::Insights::CookProfiler::FPackageEntry::FPackageEntry(const TraceServices::FPackageData & PackageData)
```

AST · строки 13–26

```
14 Инициализирует — : Id(PackageData.Id) , Name(PackageData.Name) , LoadTimeIncl(PackageData.LoadTimeIncl) , LoadTimeExcl(PackageData.LoadTimeExcl) , SaveTimeIncl(PackageData.SaveTimeIncl) , SaveTimeExcl(PackageData.SaveTimeExcl) , BeginCacheForCookedPlatformDataIncl(PackageData.BeginCacheForCookedPlatformDataIncl) , BeginCacheForCookedPlatformDataExcl(PackageData.BeginCacheForCookedPlatformDataExcl) , IsCachedCookedPlatformDataLoadedIncl(PackageData.IsCachedCookedPlatformDataLoadedIncl) , IsCachedCookedPlatformDataLoadedExcl(PackageData.IsCachedCookedPlatformDataLoadedExcl) , AssetClass(PackageData.AssetClass)
25 Пустое тело функции.
```

<a id="sym-973025"></a>

## UE::Insights::CookProfiler::FPackageEntry::FPackageEntry

Source/Developer/TraceInsights/Private/Insights/CookProfiler/ViewModels/PackageEntry.h, строка 19 · prototype

```
UE::Insights::CookProfiler::FPackageEntry::FPackageEntry(const TraceServices::FPackageData & PackageData)
```

[Разбор связанной реализации](symbols-0974.md#sym-973024)

<a id="sym-973026"></a>

## UE::Insights::CookProfiler::FPackageEntry::~FPackageEntry

Source/Developer/TraceInsights/Private/Insights/CookProfiler/ViewModels/PackageEntry.h, строка 20 · prototype

```
UE::Insights::CookProfiler::FPackageEntry::~FPackageEntry()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-973027"></a>

## UE::Insights::CookProfiler::FPackageEntry::GetId

Source/Developer/TraceInsights/Private/Insights/CookProfiler/ViewModels/PackageEntry.h, строка 22 · function

```
uint64 UE::Insights::CookProfiler::FPackageEntry::GetId() const
```

AST · строки 22–22

```
22 Возвращает Id
```

<a id="sym-973028"></a>

## UE::Insights::CookProfiler::FPackageEntry::GetName

Source/Developer/TraceInsights/Private/Insights/CookProfiler/ViewModels/PackageEntry.h, строка 23 · function

```
const TCHAR * UE::Insights::CookProfiler::FPackageEntry::GetName() const
```

AST · строки 23–23

```
23 Возвращает Name
```

<a id="sym-973029"></a>

## UE::Insights::CookProfiler::FPackageEntry::GetLoadTimeIncl

Source/Developer/TraceInsights/Private/Insights/CookProfiler/ViewModels/PackageEntry.h, строка 25 · function

```
const double UE::Insights::CookProfiler::FPackageEntry::GetLoadTimeIncl() const
```

AST · строки 25–25

```
25 Возвращает LoadTimeIncl
```

<a id="sym-973030"></a>

## UE::Insights::CookProfiler::FPackageEntry::GetLoadTimeExcl

Source/Developer/TraceInsights/Private/Insights/CookProfiler/ViewModels/PackageEntry.h, строка 26 · function

```
const double UE::Insights::CookProfiler::FPackageEntry::GetLoadTimeExcl() const
```

AST · строки 26–26

```
26 Возвращает LoadTimeExcl
```

<a id="sym-973031"></a>

## UE::Insights::CookProfiler::FPackageEntry::GetSaveTimeIncl

Source/Developer/TraceInsights/Private/Insights/CookProfiler/ViewModels/PackageEntry.h, строка 28 · function

```
const double UE::Insights::CookProfiler::FPackageEntry::GetSaveTimeIncl() const
```

AST · строки 28–28

```
28 Возвращает SaveTimeIncl
```

<a id="sym-973032"></a>

## UE::Insights::CookProfiler::FPackageEntry::GetSaveTimeExcl

Source/Developer/TraceInsights/Private/Insights/CookProfiler/ViewModels/PackageEntry.h, строка 29 · function

```
const double UE::Insights::CookProfiler::FPackageEntry::GetSaveTimeExcl() const
```

AST · строки 29–29

```
29 Возвращает SaveTimeExcl
```

<a id="sym-973033"></a>

## UE::Insights::CookProfiler::FPackageEntry::GetBeginCacheForCookedPlatformDataIncl

Source/Developer/TraceInsights/Private/Insights/CookProfiler/ViewModels/PackageEntry.h, строка 31 · function

```
const double UE::Insights::CookProfiler::FPackageEntry::GetBeginCacheForCookedPlatformDataIncl() const
```

AST · строки 31–31

```
31 Возвращает BeginCacheForCookedPlatformDataIncl
```

<a id="sym-973034"></a>

## UE::Insights::CookProfiler::FPackageEntry::GetBeginCacheForCookedPlatformDataExcl

Source/Developer/TraceInsights/Private/Insights/CookProfiler/ViewModels/PackageEntry.h, строка 32 · function

```
const double UE::Insights::CookProfiler::FPackageEntry::GetBeginCacheForCookedPlatformDataExcl() const
```

AST · строки 32–32

```
32 Возвращает BeginCacheForCookedPlatformDataExcl
```

<a id="sym-973035"></a>

## UE::Insights::CookProfiler::FPackageEntry::GetIsCachedCookedPlatformDataLoadedIncl

Source/Developer/TraceInsights/Private/Insights/CookProfiler/ViewModels/PackageEntry.h, строка 34 · function

```
const double UE::Insights::CookProfiler::FPackageEntry::GetIsCachedCookedPlatformDataLoadedIncl() const
```

AST · строки 34–34

```
34 Возвращает IsCachedCookedPlatformDataLoadedIncl
```

<a id="sym-973036"></a>

## UE::Insights::CookProfiler::FPackageEntry::GetIsCachedCookedPlatformDataLoadedExcl

Source/Developer/TraceInsights/Private/Insights/CookProfiler/ViewModels/PackageEntry.h, строка 35 · function

```
const double UE::Insights::CookProfiler::FPackageEntry::GetIsCachedCookedPlatformDataLoadedExcl() const
```

AST · строки 35–35

```
35 Возвращает IsCachedCookedPlatformDataLoadedExcl
```

<a id="sym-973037"></a>

## UE::Insights::CookProfiler::FPackageEntry::GetAssetClass

Source/Developer/TraceInsights/Private/Insights/CookProfiler/ViewModels/PackageEntry.h, строка 37 · function

```
const TCHAR * UE::Insights::CookProfiler::FPackageEntry::GetAssetClass() const
```

AST · строки 37–37

```
37 Возвращает AssetClass
```

<a id="sym-973038"></a>

## UE::Insights::CookProfiler::FPackageNode::FPackageNode

Source/Developer/TraceInsights/Private/Insights/CookProfiler/ViewModels/PackageNode.h, строка 49 · function

```
UE::Insights::CookProfiler::FPackageNode::FPackageNode(TWeakPtr<FPackageTable> InParentTable,int32 InRowIndex,const TCHAR * InPackageName)
```

AST · строки 49–53

```
50 Инициализирует — : FTableTreeNode(InParentTable, InRowIndex) , PackageName(InPackageName)
52 Пустое тело функции.
```

<a id="sym-973039"></a>

## UE::Insights::CookProfiler::FPackageNode::GetDisplayName

Source/Developer/TraceInsights/Private/Insights/CookProfiler/ViewModels/PackageNode.h, строка 55 · function

```
const FText UE::Insights::CookProfiler::FPackageNode::GetDisplayName() const
```

Возвращает результат FText::FromString с аргументами PackageName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–58

```
57 Возвращает FText::FromString(PackageName)
```

<a id="sym-973040"></a>

## UE::Insights::CookProfiler::FPackageNode::GetPackageTableChecked

Source/Developer/TraceInsights/Private/Insights/CookProfiler/ViewModels/PackageNode.h, строка 60 · function

```
FPackageTable & UE::Insights::CookProfiler::FPackageNode::GetPackageTableChecked() const
```

Границы Ctags · строки 60–65

```
62 Объявляет — const TSharedPtr<FTable>& TablePin = GetParentTable().Pin();
63 Вызывает check(TablePin.IsValid())
64 Возвращает *StaticCastSharedPtr<FPackageTable>(TablePin)
```

<a id="sym-973041"></a>

## UE::Insights::CookProfiler::FPackageNode::IsValidPackage

Source/Developer/TraceInsights/Private/Insights/CookProfiler/ViewModels/PackageNode.h, строка 67 · function

```
bool UE::Insights::CookProfiler::FPackageNode::IsValidPackage() const
```

AST · строки 67–67

```
67 Возвращает GetPackageTableChecked().IsValidRowIndex(GetRowIndex())
```

<a id="sym-973042"></a>

## UE::Insights::CookProfiler::FPackageNode::GetPackage

Source/Developer/TraceInsights/Private/Insights/CookProfiler/ViewModels/PackageNode.h, строка 68 · function

```
const FPackageEntry * UE::Insights::CookProfiler::FPackageNode::GetPackage() const
```

AST · строки 68–68

```
68 Возвращает GetPackageTableChecked().GetPackage(GetRowIndex())
```

<a id="sym-973043"></a>

## UE::Insights::CookProfiler::FPackageNode::GetPackageChecked

Source/Developer/TraceInsights/Private/Insights/CookProfiler/ViewModels/PackageNode.h, строка 69 · function

```
const FPackageEntry & UE::Insights::CookProfiler::FPackageNode::GetPackageChecked() const
```

Границы Ctags · строки 69–69

```
69 Возвращает GetPackageTableChecked().GetPackageChecked(GetRowIndex())
```

<a id="sym-973044"></a>

## UE::Insights::CookProfiler::FPackageColumnValueGetter::GetValue

Source/Developer/TraceInsights/Private/Insights/CookProfiler/ViewModels/PackageTable.cpp, строка 48 · function

```
const TOptional<FTableCellValue> UE::Insights::CookProfiler::FPackageColumnValueGetter::GetValue(const FTableColumn & Column,const FBaseTreeNode & Node) const
```

AST · строки 48–69

```
50 Если (Node.IsGroup())
52   Объявляет — const FTableTreeNode& NodePtr = static_cast<const FTableTreeNode&>(Node);
53   Если (NodePtr.HasAggregatedValue(Column.GetId()))
55     Возвращает NodePtr.GetAggregatedValue(Column.GetId())
58 Иначе
60   Объявляет — const FPackageNode& PackageNode = static_cast<const FPackageNode&>(Node);
61   Объявляет — const FPackageEntry* Package = PackageNode.GetPackage();
62   Если (Package)
64     Возвращает Getter(Column, *Package)
68 Возвращает TOptional<FTableCellValue>()
```

<a id="sym-973045"></a>

## UE::Insights::CookProfiler::DefaultPackageFieldGetterFuncts::GetId

Source/Developer/TraceInsights/Private/Insights/CookProfiler/ViewModels/PackageTable.cpp, строка 76 · function

```
FTableCellValue UE::Insights::CookProfiler::DefaultPackageFieldGetterFuncts::GetId(const FTableColumn & Column,const FPackageEntry & Package)
```

AST · строки 76–76

```
76 Возвращает FTableCellValue((int64)Package.GetId())
```

<a id="sym-973046"></a>

## UE::Insights::CookProfiler::DefaultPackageFieldGetterFuncts::GetName

Source/Developer/TraceInsights/Private/Insights/CookProfiler/ViewModels/PackageTable.cpp, строка 77 · function

```
FTableCellValue UE::Insights::CookProfiler::DefaultPackageFieldGetterFuncts::GetName(const FTableColumn & Column,const FPackageEntry & Package)
```

AST · строки 77–77

```
77 Возвращает FTableCellValue((const TCHAR*)Package.GetName())
```

<a id="sym-973047"></a>

## UE::Insights::CookProfiler::DefaultPackageFieldGetterFuncts::GetLoadTimeIncl

Source/Developer/TraceInsights/Private/Insights/CookProfiler/ViewModels/PackageTable.cpp, строка 79 · function

```
FTableCellValue UE::Insights::CookProfiler::DefaultPackageFieldGetterFuncts::GetLoadTimeIncl(const FTableColumn & Column,const FPackageEntry & Package)
```

AST · строки 79–79

```
79 Возвращает FTableCellValue((double)Package.GetLoadTimeIncl())
```

<a id="sym-973048"></a>

## UE::Insights::CookProfiler::DefaultPackageFieldGetterFuncts::GetLoadTimeExcl

Source/Developer/TraceInsights/Private/Insights/CookProfiler/ViewModels/PackageTable.cpp, строка 80 · function

```
FTableCellValue UE::Insights::CookProfiler::DefaultPackageFieldGetterFuncts::GetLoadTimeExcl(const FTableColumn & Column,const FPackageEntry & Package)
```

AST · строки 80–80

```
80 Возвращает FTableCellValue((double)Package.GetLoadTimeExcl())
```

<a id="sym-973049"></a>

## UE::Insights::CookProfiler::DefaultPackageFieldGetterFuncts::GetSaveTimeIncl

Source/Developer/TraceInsights/Private/Insights/CookProfiler/ViewModels/PackageTable.cpp, строка 82 · function

```
FTableCellValue UE::Insights::CookProfiler::DefaultPackageFieldGetterFuncts::GetSaveTimeIncl(const FTableColumn & Column,const FPackageEntry & Package)
```

AST · строки 82–82

```
82 Возвращает FTableCellValue((double)Package.GetSaveTimeIncl())
```

<a id="sym-973050"></a>

## UE::Insights::CookProfiler::DefaultPackageFieldGetterFuncts::GetSaveTimeExcl

Source/Developer/TraceInsights/Private/Insights/CookProfiler/ViewModels/PackageTable.cpp, строка 83 · function

```
FTableCellValue UE::Insights::CookProfiler::DefaultPackageFieldGetterFuncts::GetSaveTimeExcl(const FTableColumn & Column,const FPackageEntry & Package)
```

AST · строки 83–83

```
83 Возвращает FTableCellValue((double)Package.GetSaveTimeExcl())
```

<a id="sym-973051"></a>

## UE::Insights::CookProfiler::DefaultPackageFieldGetterFuncts::GetBeginCacheForCookedPlatformDataIncl

Source/Developer/TraceInsights/Private/Insights/CookProfiler/ViewModels/PackageTable.cpp, строка 85 · function

```
FTableCellValue UE::Insights::CookProfiler::DefaultPackageFieldGetterFuncts::GetBeginCacheForCookedPlatformDataIncl(const FTableColumn & Column,const FPackageEntry & Package)
```

AST · строки 85–85

```
85 Возвращает FTableCellValue((double)Package.GetBeginCacheForCookedPlatformDataIncl())
```

<a id="sym-973052"></a>

## UE::Insights::CookProfiler::DefaultPackageFieldGetterFuncts::GetBeginCacheForCookedPlatformDataExcl

Source/Developer/TraceInsights/Private/Insights/CookProfiler/ViewModels/PackageTable.cpp, строка 86 · function

```
FTableCellValue UE::Insights::CookProfiler::DefaultPackageFieldGetterFuncts::GetBeginCacheForCookedPlatformDataExcl(const FTableColumn & Column,const FPackageEntry & Package)
```

AST · строки 86–86

```
86 Возвращает FTableCellValue((double)Package.GetBeginCacheForCookedPlatformDataExcl())
```

<a id="sym-973053"></a>

## UE::Insights::CookProfiler::DefaultPackageFieldGetterFuncts::GetIsCachedCookedPlatformDataLoadedIncl

Source/Developer/TraceInsights/Private/Insights/CookProfiler/ViewModels/PackageTable.cpp, строка 88 · function

```
FTableCellValue UE::Insights::CookProfiler::DefaultPackageFieldGetterFuncts::GetIsCachedCookedPlatformDataLoadedIncl(const FTableColumn & Column,const FPackageEntry & Package)
```

AST · строки 88–88

```
88 Возвращает FTableCellValue((double)Package.GetIsCachedCookedPlatformDataLoadedIncl())
```

<a id="sym-973054"></a>

## UE::Insights::CookProfiler::DefaultPackageFieldGetterFuncts::GetIsCachedCookedPlatformDataLoadedExcl

Source/Developer/TraceInsights/Private/Insights/CookProfiler/ViewModels/PackageTable.cpp, строка 89 · function

```
FTableCellValue UE::Insights::CookProfiler::DefaultPackageFieldGetterFuncts::GetIsCachedCookedPlatformDataLoadedExcl(const FTableColumn & Column,const FPackageEntry & Package)
```

AST · строки 89–89

```
89 Возвращает FTableCellValue((double)Package.GetIsCachedCookedPlatformDataLoadedExcl())
```

<a id="sym-973055"></a>

## UE::Insights::CookProfiler::DefaultPackageFieldGetterFuncts::GetAssetClass

Source/Developer/TraceInsights/Private/Insights/CookProfiler/ViewModels/PackageTable.cpp, строка 91 · function

```
FTableCellValue UE::Insights::CookProfiler::DefaultPackageFieldGetterFuncts::GetAssetClass(const FTableColumn & Column,const FPackageEntry & Package)
```

AST · строки 91–91

```
91 Возвращает FTableCellValue((const TCHAR*)Package.GetAssetClass())
```

<a id="sym-973056"></a>

## UE::Insights::CookProfiler::FPackageTable::FPackageTable

Source/Developer/TraceInsights/Private/Insights/CookProfiler/ViewModels/PackageTable.cpp, строка 98 · function

```
UE::Insights::CookProfiler::FPackageTable::FPackageTable()
```

AST · строки 98–100

```
99 Пустое тело функции.
```

<a id="sym-973057"></a>

## UE::Insights::CookProfiler::FPackageTable::~FPackageTable

Source/Developer/TraceInsights/Private/Insights/CookProfiler/ViewModels/PackageTable.cpp, строка 104 · function

```
UE::Insights::CookProfiler::FPackageTable::~FPackageTable()
```

AST · строки 104–106

```
105 Пустое тело функции.
```

<a id="sym-973058"></a>

## UE::Insights::CookProfiler::FPackageTable::Reset

Source/Developer/TraceInsights/Private/Insights/CookProfiler/ViewModels/PackageTable.cpp, строка 110 · function

```
void UE::Insights::CookProfiler::FPackageTable::Reset()
```

AST · строки 110–115

```
112 Вызывает FTable::Reset()
114 Вызывает AddDefaultColumns()
```

<a id="sym-973059"></a>

## UE::Insights::CookProfiler::FPackageTable::AddDefaultColumns

Source/Developer/TraceInsights/Private/Insights/CookProfiler/ViewModels/PackageTable.cpp, строка 119 · function

```
void UE::Insights::CookProfiler::FPackageTable::AddDefaultColumns()
```

AST · строки 119–491

```
121 Объявляет — using namespace UE::Insights;
126 Объявляет — const int32 HierarchyColumnIndex = -1;
127 Объявляет — const TCHAR* HierarchyColumnName = nullptr;
128 Вызывает AddHierarchyColumn(HierarchyColumnIndex, HierarchyColumnName)
130 Объявляет — const TSharedRef<FTableColumn>& ColumnRef = GetColumns()[0];
131 Вызывает ColumnRef->SetInitialWidth(200.0f)
132 Вызывает ColumnRef->SetShortName(LOCTEXT("PackageColumnName", "Hierarchy"))
133 Вызывает ColumnRef->SetTitleName(LOCTEXT("PackageColumnTitle", "Package Hierarchy"))
134 Вызывает ColumnRef->SetDescription(LOCTEXT("PackageColumnDesc", "Hierarchy of the package's tree"))
137 Объявляет — int32 ColumnIndex = 0;
142 Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeShared<FTableColumn>(FPackageTableColumns::IdColumnId);
143 Объявляет — FTableColumn& Column = *ColumnRef;
145 Вызывает Column.SetIndex(ColumnIndex++)
147 Вызывает Column.SetShortName(LOCTEXT("CreatedTimestampColumnName", "Id"))
148 Вызывает Column.SetTitleName(LOCTEXT("CreatedTimestampColumnTitle", "Id"))
149 Вызывает Column.SetDescription(LOCTEXT("CreatedTimestampColumnDesc", "The id of the package."))
151 Вызывает Column.SetFlags(ETableColumnFlags::ShouldBeVisible | ETableColumnFlags::CanBeHidden | ETableColumnFlags::CanBeFiltered)
153 Вызывает Column.SetHorizontalAlignment(HAlign_Left)
154 Вызывает Column.SetInitialWidth(80.0f)
156 Вызывает Column.SetDataType(ETableCellDataType::Int64)
158 Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FPackageColumnValueGetter<DefaultPackageFieldGetterFuncts::GetId>>();
159 Вызывает Column.SetValueGetter(Getter)
161 Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FInt64ValueFormatterAsNumber>();
162 Вызывает Column.SetValueFormatter(Formatter)
164 Объявляет — TSharedRef<ITableCellValueSorter> Sorter = MakeShared<FSorterByInt64Value>(ColumnRef);
165 Вызывает Column.SetValueSorter(Sorter)
167 Вызывает Column.SetAggregation(ETableColumnAggregation::SameValue)
169 Вызывает AddColumn(ColumnRef)
174 Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeShared<FTableColumn>(FPackageTableColumns::LoadTimeInclColumnId);
175 Объявляет — FTableColumn& Column = *ColumnRef;
177 Вызывает Column.SetIndex(ColumnIndex++)
179 Вызывает Column.SetShortName(LOCTEXT("LoadTimeInclColumnName", "I. Load Time"))
180 Вызывает Column.SetTitleName(LOCTEXT("LoadTimeInclColumnTitle", "Inclusive Load Time"))
181 Вызывает Column.SetDescription(LOCTEXT("LoadTimeInclColumnDesc", "The inclusive time it took to load the package."))
183 Вызывает Column.SetFlags(ETableColumnFlags::ShouldBeVisible | ETableColumnFlags::CanBeHidden | ETableColumnFlags::CanBeFiltered)
185 Вызывает Column.SetHorizontalAlignment(HAlign_Left)
186 Вызывает Column.SetInitialWidth(100.0f)
188 Вызывает Column.SetDataType(ETableCellDataType::Double)
190 Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FPackageColumnValueGetter<DefaultPackageFieldGetterFuncts::GetLoadTimeIncl>>();
191 Вызывает Column.SetValueGetter(Getter)
193 Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FDoubleValueFormatterAsTimeAuto>();
194 Вызывает Column.SetValueFormatter(Formatter)
196 Объявляет — TSharedRef<ITableCellValueSorter> Sorter = MakeShared<FSorterByDoubleValue>(ColumnRef);
197 Вызывает Column.SetValueSorter(Sorter)
199 Вызывает Column.SetAggregation(ETableColumnAggregation::Sum)
201 Вызывает AddColumn(ColumnRef)
206 Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeShared<FTableColumn>(FPackageTableColumns::LoadTimeExclColumnId);
207 Объявляет — FTableColumn& Column = *ColumnRef;
209 Вызывает Column.SetIndex(ColumnIndex++)
211 Вызывает Column.SetShortName(LOCTEXT("LoadTimeExclColumnName", "E. Load Time"))
212 Вызывает Column.SetTitleName(LOCTEXT("LoadTimeExclColumnTitle", "Exclusive Load Time"))
213 Вызывает Column.SetDescription(LOCTEXT("LoadTimeExclColumnDesc", "The exclusive time it took to load the package."))
215 Вызывает Column.SetFlags(ETableColumnFlags::ShouldBeVisible | ETableColumnFlags::CanBeHidden | ETableColumnFlags::CanBeFiltered)
217 Вызывает Column.SetHorizontalAlignment(HAlign_Left)
218 Вызывает Column.SetInitialWidth(100.0f)
220 Вызывает Column.SetDataType(ETableCellDataType::Double)
222 Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FPackageColumnValueGetter<DefaultPackageFieldGetterFuncts::GetLoadTimeExcl>>();
223 Вызывает Column.SetValueGetter(Getter)
225 Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FDoubleValueFormatterAsTimeAuto>();
226 Вызывает Column.SetValueFormatter(Formatter)
228 Объявляет — TSharedRef<ITableCellValueSorter> Sorter = MakeShared<FSorterByDoubleValue>(ColumnRef);
229 Вызывает Column.SetValueSorter(Sorter)
231 Вызывает Column.SetAggregation(ETableColumnAggregation::Sum)
233 Вызывает AddColumn(ColumnRef)
238 Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeShared<FTableColumn>(FPackageTableColumns::SaveTimeInclColumnId);
239 Объявляет — FTableColumn& Column = *ColumnRef;
241 Вызывает Column.SetIndex(ColumnIndex++)
243 Вызывает Column.SetShortName(LOCTEXT("SaveTimeInclColumnName", "I. Save Time"))
244 Вызывает Column.SetTitleName(LOCTEXT("SaveTimeInclColumnTitle", "Inclusive Save Time"))
245 Вызывает Column.SetDescription(LOCTEXT("SaveTimeInclColumnDesc", "The inclusive time it took to save the package."))
247 Вызывает Column.SetFlags(ETableColumnFlags::ShouldBeVisible | ETableColumnFlags::CanBeHidden | ETableColumnFlags::CanBeFiltered)
249 Вызывает Column.SetHorizontalAlignment(HAlign_Left)
250 Вызывает Column.SetInitialWidth(100.0f)
252 Вызывает Column.SetDataType(ETableCellDataType::Double)
254 Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FPackageColumnValueGetter<DefaultPackageFieldGetterFuncts::GetSaveTimeIncl>>();
255 Вызывает Column.SetValueGetter(Getter)
257 Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FDoubleValueFormatterAsTimeAuto>();
258 Вызывает Column.SetValueFormatter(Formatter)
260 Объявляет — TSharedRef<ITableCellValueSorter> Sorter = MakeShared<FSorterByDoubleValue>(ColumnRef);
261 Вызывает Column.SetValueSorter(Sorter)
263 Вызывает Column.SetAggregation(ETableColumnAggregation::Sum)
265 Вызывает AddColumn(ColumnRef)
270 Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeShared<FTableColumn>(FPackageTableColumns::SaveTimeExclColumnId);
271 Объявляет — FTableColumn& Column = *ColumnRef;
273 Вызывает Column.SetIndex(ColumnIndex++)
275 Вызывает Column.SetShortName(LOCTEXT("SaveTimeExclColumnName", "E. Save Time"))
276 Вызывает Column.SetTitleName(LOCTEXT("SaveTimeExclColumnTitle", "Exclusive Save Time"))
277 Вызывает Column.SetDescription(LOCTEXT("SaveTimeEnclColumnDesc", "The exclusive time it took to save the package."))
279 Вызывает Column.SetFlags(ETableColumnFlags::ShouldBeVisible | ETableColumnFlags::CanBeHidden | ETableColumnFlags::CanBeFiltered)
281 Вызывает Column.SetHorizontalAlignment(HAlign_Left)
282 Вызывает Column.SetInitialWidth(100.0f)
284 Вызывает Column.SetDataType(ETableCellDataType::Double)
286 Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FPackageColumnValueGetter<DefaultPackageFieldGetterFuncts::GetSaveTimeExcl>>();
287 Вызывает Column.SetValueGetter(Getter)
289 Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FDoubleValueFormatterAsTimeAuto>();
290 Вызывает Column.SetValueFormatter(Formatter)
292 Объявляет — TSharedRef<ITableCellValueSorter> Sorter = MakeShared<FSorterByDoubleValue>(ColumnRef);
293 Вызывает Column.SetValueSorter(Sorter)
295 Вызывает Column.SetAggregation(ETableColumnAggregation::Sum)
297 Вызывает AddColumn(ColumnRef)
302 Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeShared<FTableColumn>(FPackageTableColumns::BeginCacheForCookedPlatformDataTimeInclColumnId);
303 Объявляет — FTableColumn& Column = *ColumnRef;
305 Вызывает Column.SetIndex(ColumnIndex++)
307 Вызывает Column.SetShortName(LOCTEXT("BeginCacheForCookedPlatformDataInclColumnName", "I. Begin Cache Time"))
308 Вызывает Column.SetTitleName(LOCTEXT("BeginCacheForCookedPlatformDataInclColumnTitle", "Inclusive BeginCacheForCookedPlatformData"))
309 Вызывает Column.SetDescription(LOCTEXT("BeginCacheForCookedPlatformDataInclColumnDesc", "The total inclusive time spent in the BeginCacheForCookedPlatformData function for the package."))
311 Вызывает Column.SetFlags(ETableColumnFlags::ShouldBeVisible | ETableColumnFlags::CanBeHidden | ETableColumnFlags::CanBeFiltered)
313 Вызывает Column.SetHorizontalAlignment(HAlign_Left)
314 Вызывает Column.SetInitialWidth(100.0f)
316 Вызывает Column.SetDataType(ETableCellDataType::Double)
318 Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FPackageColumnValueGetter<DefaultPackageFieldGetterFuncts::GetBeginCacheForCookedPlatformDataIncl>>();
319 Вызывает Column.SetValueGetter(Getter)
321 Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FDoubleValueFormatterAsTimeAuto>();
322 Вызывает Column.SetValueFormatter(Formatter)
324 Объявляет — TSharedRef<ITableCellValueSorter> Sorter = MakeShared<FSorterByDoubleValue>(ColumnRef);
325 Вызывает Column.SetValueSorter(Sorter)
327 Вызывает Column.SetAggregation(ETableColumnAggregation::Sum)
329 Вызывает AddColumn(ColumnRef)
334 Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeShared<FTableColumn>(FPackageTableColumns::BeginCacheForCookedPlatformDataTimeExclColumnId);
335 Объявляет — FTableColumn& Column = *ColumnRef;
337 Вызывает Column.SetIndex(ColumnIndex++)
339 Вызывает Column.SetShortName(LOCTEXT("BeginCacheForCookedPlatformDataExclColumnName", "E. Begin Cache Time"))
340 Вызывает Column.SetTitleName(LOCTEXT("BeginCacheForCookedPlatformDataExclColumnTitle", "Exclusive BeginCacheForCookedPlatformData"))
341 Вызывает Column.SetDescription(LOCTEXT("BeginCacheForCookedPlatformDataExclColumnDesc", "The total exclusive time spent in the BeginCacheForCookedPlatformData function for the package."))
343 Вызывает Column.SetFlags(ETableColumnFlags::ShouldBeVisible | ETableColumnFlags::CanBeHidden | ETableColumnFlags::CanBeFiltered)
345 Вызывает Column.SetHorizontalAlignment(HAlign_Left)
346 Вызывает Column.SetInitialWidth(100.0f)
348 Вызывает Column.SetDataType(ETableCellDataType::Double)
350 Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FPackageColumnValueGetter<DefaultPackageFieldGetterFuncts::GetBeginCacheForCookedPlatformDataExcl>>();
351 Вызывает Column.SetValueGetter(Getter)
353 Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FDoubleValueFormatterAsTimeAuto>();
354 Вызывает Column.SetValueFormatter(Formatter)
356 Объявляет — TSharedRef<ITableCellValueSorter> Sorter = MakeShared<FSorterByDoubleValue>(ColumnRef);
357 Вызывает Column.SetValueSorter(Sorter)
359 Вызывает Column.SetAggregation(ETableColumnAggregation::Sum)
361 Вызывает AddColumn(ColumnRef)
366 Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeShared<FTableColumn>(FPackageTableColumns::GetIsCachedCookedPlatformDataLoadedInclColumnId);
367 Объявляет — FTableColumn& Column = *ColumnRef;
369 Вызывает Column.SetIndex(ColumnIndex++)
371 Вызывает Column.SetShortName(LOCTEXT("GetIsCachedCookedPlatformDataLoadedInclColumnName", "I. IsCachedCooked"))
372 Вызывает Column.SetTitleName(LOCTEXT("GetIsCachedCookedPlatformDataLoadedInclColumnTitle", "Inclusive IsCachedCookedPlatformDataLoaded"))
373 Вызывает Column.SetDescription(LOCTEXT("GetIsCachedCookedPlatformDataLoadedInclColumnDesc", "The total inclusive time spent in the IsCachedCookedPlatformDataLoaded function for the package."))
375 Вызывает Column.SetFlags(ETableColumnFlags::ShouldBeVisible | ETableColumnFlags::CanBeHidden | ETableColumnFlags::CanBeFiltered)
377 Вызывает Column.SetHorizontalAlignment(HAlign_Left)
378 Вызывает Column.SetInitialWidth(100.0f)
380 Вызывает Column.SetDataType(ETableCellDataType::Double)
382 Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FPackageColumnValueGetter<DefaultPackageFieldGetterFuncts::GetIsCachedCookedPlatformDataLoadedIncl>>();
383 Вызывает Column.SetValueGetter(Getter)
385 Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FDoubleValueFormatterAsTimeAuto>();
386 Вызывает Column.SetValueFormatter(Formatter)
388 Объявляет — TSharedRef<ITableCellValueSorter> Sorter = MakeShared<FSorterByDoubleValue>(ColumnRef);
389 Вызывает Column.SetValueSorter(Sorter)
391 Вызывает Column.SetAggregation(ETableColumnAggregation::Sum)
393 Вызывает AddColumn(ColumnRef)
398 Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeShared<FTableColumn>(FPackageTableColumns::GetIsCachedCookedPlatformDataLoadedExclColumnId);
399 Объявляет — FTableColumn& Column = *ColumnRef;
401 Вызывает Column.SetIndex(ColumnIndex++)
403 Вызывает Column.SetShortName(LOCTEXT("GetIsCachedCookedPlatformDataLoadedExclColumnName", "E. IsCachedCooked"))
404 Вызывает Column.SetTitleName(LOCTEXT("GetIsCachedCookedPlatformDataLoadedExclColumnTitle", "Exclusive IsCachedCookedPlatformDataLoaded"))
405 Вызывает Column.SetDescription(LOCTEXT("GetIsCachedCookedPlatformDataLoadedExclColumnDesc", "The total exclusive time spent in the IsCachedCookedPlatformDataLoaded function for the package."))
407 Вызывает Column.SetFlags(ETableColumnFlags::ShouldBeVisible | ETableColumnFlags::CanBeHidden | ETableColumnFlags::CanBeFiltered)
409 Вызывает Column.SetHorizontalAlignment(HAlign_Left)
410 Вызывает Column.SetInitialWidth(100.0f)
412 Вызывает Column.SetDataType(ETableCellDataType::Double)
414 Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FPackageColumnValueGetter<DefaultPackageFieldGetterFuncts::GetIsCachedCookedPlatformDataLoadedExcl>>();
415 Вызывает Column.SetValueGetter(Getter)
417 Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FDoubleValueFormatterAsTimeAuto>();
418 Вызывает Column.SetValueFormatter(Formatter)
420 Объявляет — TSharedRef<ITableCellValueSorter> Sorter = MakeShared<FSorterByDoubleValue>(ColumnRef);
421 Вызывает Column.SetValueSorter(Sorter)
423 Вызывает Column.SetAggregation(ETableColumnAggregation::Sum)
425 Вызывает AddColumn(ColumnRef)
430 Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeShared<FTableColumn>(FPackageTableColumns::PackageAssetClassColumnId);
431 Объявляет — FTableColumn& Column = *ColumnRef;
433 Вызывает Column.SetIndex(ColumnIndex++)
435 Вызывает Column.SetShortName(LOCTEXT("AssetClassColumnName", "Asset Class"))
436 Вызывает Column.SetTitleName(LOCTEXT("AssetClassTitle", "Asset Class"))
437 Вызывает Column.SetDescription(LOCTEXT("AssetClassColumnDesc", "The class of the most significant asset in the package."))
439 Вызывает Column.SetFlags(ETableColumnFlags::ShouldBeVisible | ETableColumnFlags::CanBeHidden | ETableColumnFlags::CanBeFiltered)
441 Вызывает Column.SetHorizontalAlignment(HAlign_Left)
442 Вызывает Column.SetInitialWidth(200.0f)
444 Вызывает Column.SetDataType(ETableCellDataType::CString)
446 Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FPackageColumnValueGetter<DefaultPackageFieldGetterFuncts::GetAssetClass>>();
447 Вызывает Column.SetValueGetter(Getter)
449 Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FCStringValueFormatterAsText>();
450 Вызывает Column.SetValueFormatter(Formatter)
452 Объявляет — TSharedRef<ITableCellValueSorter> Sorter = MakeShared<FSorterByCStringValue>(ColumnRef);
453 Вызывает Column.SetValueSorter(Sorter)
455 Вызывает Column.SetAggregation(ETableColumnAggregation::SameValue)
457 Вызывает AddColumn(ColumnRef)
462 Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeShared<FTableColumn>(FPackageTableColumns::NameColumnId);
463 Объявляет — FTableColumn& Column = *ColumnRef;
465 Вызывает Column.SetIndex(ColumnIndex++)
467 Вызывает Column.SetShortName(LOCTEXT("PackageNameColumnName", "Package Name"))
468 Вызывает Column.SetTitleName(LOCTEXT("PackageNameTitle", "Package Name"))
469 Вызывает Column.SetDescription(LOCTEXT("PackageNameColumnDesc", "The name of the package."))
471 Вызывает Column.SetFlags(ETableColumnFlags::CanBeHidden | ETableColumnFlags::CanBeFiltered)
473 Вызывает Column.SetHorizontalAlignment(HAlign_Left)
474 Вызывает Column.SetInitialWidth(400.0f)
476 Вызывает Column.SetDataType(ETableCellDataType::CString)
478 Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FPackageColumnValueGetter<DefaultPackageFieldGetterFuncts::GetName>>();
479 Вызывает Column.SetValueGetter(Getter)
481 Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FCStringValueFormatterAsText>();
482 Вызывает Column.SetValueFormatter(Formatter)
484 Объявляет — TSharedRef<ITableCellValueSorter> Sorter = MakeShared<FSorterByCStringValue>(ColumnRef);
485 Вызывает Column.SetValueSorter(Sorter)
487 Вызывает Column.SetAggregation(ETableColumnAggregation::SameValue)
489 Вызывает AddColumn(ColumnRef)
```

<a id="sym-973060"></a>

## UE::Insights::CookProfiler::FPackageTable::FPackageTable

Source/Developer/TraceInsights/Private/Insights/CookProfiler/ViewModels/PackageTable.h, строка 49 · prototype

```
UE::Insights::CookProfiler::FPackageTable::FPackageTable()
```

[Разбор связанной реализации](symbols-0974.md#sym-973056)

<a id="sym-973061"></a>

## UE::Insights::CookProfiler::FPackageTable::~FPackageTable

Source/Developer/TraceInsights/Private/Insights/CookProfiler/ViewModels/PackageTable.h, строка 50 · prototype

```
UE::Insights::CookProfiler::FPackageTable::~FPackageTable()
```

[Разбор связанной реализации](symbols-0974.md#sym-973057)

<a id="sym-973062"></a>

## UE::Insights::CookProfiler::FPackageTable::Reset

Source/Developer/TraceInsights/Private/Insights/CookProfiler/ViewModels/PackageTable.h, строка 52 · prototype

```
void UE::Insights::CookProfiler::FPackageTable::Reset()
```

[Разбор связанной реализации](symbols-0974.md#sym-973058)

<a id="sym-973063"></a>

## UE::Insights::CookProfiler::FPackageTable::GetPackageEntries

Source/Developer/TraceInsights/Private/Insights/CookProfiler/ViewModels/PackageTable.h, строка 54 · function

```
TArray<FPackageEntry> & UE::Insights::CookProfiler::FPackageTable::GetPackageEntries()
```

Границы Ctags · строки 54–54

```
54 Возвращает PackageEntries
```

<a id="sym-973064"></a>

## UE::Insights::CookProfiler::FPackageTable::GetPackageEntries

Source/Developer/TraceInsights/Private/Insights/CookProfiler/ViewModels/PackageTable.h, строка 55 · function

```
const TArray<FPackageEntry> & UE::Insights::CookProfiler::FPackageTable::GetPackageEntries() const
```

Границы Ctags · строки 55–55

```
55 Возвращает PackageEntries
```

<a id="sym-973065"></a>

## UE::Insights::CookProfiler::FPackageTable::IsValidRowIndex

Source/Developer/TraceInsights/Private/Insights/CookProfiler/ViewModels/PackageTable.h, строка 57 · function

```
bool UE::Insights::CookProfiler::FPackageTable::IsValidRowIndex(int32 InIndex) const
```

AST · строки 57–57

```
57 Возвращает InIndex >= 0 && InIndex < PackageEntries.Num()
```

<a id="sym-973066"></a>

## UE::Insights::CookProfiler::FPackageTable::GetPackage

Source/Developer/TraceInsights/Private/Insights/CookProfiler/ViewModels/PackageTable.h, строка 58 · function

```
const FPackageEntry * UE::Insights::CookProfiler::FPackageTable::GetPackage(int32 InIndex) const
```

AST · строки 58–58

```
58 Возвращает IsValidRowIndex(InIndex) ? &PackageEntries[InIndex] : nullptr
```

<a id="sym-973067"></a>

## UE::Insights::CookProfiler::FPackageTable::GetPackageChecked

Source/Developer/TraceInsights/Private/Insights/CookProfiler/ViewModels/PackageTable.h, строка 59 · function

```
const FPackageEntry & UE::Insights::CookProfiler::FPackageTable::GetPackageChecked(int32 InIndex) const
```

Границы Ctags · строки 59–59

```
59 Вызывает check(IsValidRowIndex(InIndex))
59 Возвращает PackageEntries[InIndex]
```

<a id="sym-973068"></a>

## UE::Insights::CookProfiler::FPackageTable::AddDefaultColumns

Source/Developer/TraceInsights/Private/Insights/CookProfiler/ViewModels/PackageTable.h, строка 62 · prototype

```
void UE::Insights::CookProfiler::FPackageTable::AddDefaultColumns()
```

[Разбор связанной реализации](symbols-0974.md#sym-973059)

<a id="sym-973069"></a>

## UE::Insights::CookProfiler::FPackageTableTreeViewCommands::FPackageTableTreeViewCommands

Source/Developer/TraceInsights/Private/Insights/CookProfiler/Widgets/SPackageTableTreeView.cpp, строка 39 · function

```
UE::Insights::CookProfiler::FPackageTableTreeViewCommands::FPackageTableTreeViewCommands()
```

AST · строки 39–46

```
40 Инициализирует — : TCommands<FPackageTableTreeViewCommands>( TEXT("PackageTableTreeViewCommands"), NSLOCTEXT("Contexts", "PackageTableTreeViewCommands", "Insights - Package Table Tree View"), NAME_None, FInsightsStyle::GetStyleSetName())
45 Пустое тело функции.
```

<a id="sym-973070"></a>

## UE::Insights::CookProfiler::FPackageTableTreeViewCommands::~FPackageTableTreeViewCommands

Source/Developer/TraceInsights/Private/Insights/CookProfiler/Widgets/SPackageTableTreeView.cpp, строка 48 · function

```
UE::Insights::CookProfiler::FPackageTableTreeViewCommands::~FPackageTableTreeViewCommands()
```

AST · строки 48–50

```
49 Пустое тело функции.
```

<a id="sym-973071"></a>

## UE::Insights::CookProfiler::FPackageTableTreeViewCommands::RegisterCommands

Source/Developer/TraceInsights/Private/Insights/CookProfiler/Widgets/SPackageTableTreeView.cpp, строка 52 · function

```
void UE::Insights::CookProfiler::FPackageTableTreeViewCommands::RegisterCommands()
```

AST · строки 52–54

```
53 Пустое тело функции.
```

<a id="sym-973072"></a>

## UE::Insights::CookProfiler::SPackageTableTreeView::SPackageTableTreeView

Source/Developer/TraceInsights/Private/Insights/CookProfiler/Widgets/SPackageTableTreeView.cpp, строка 61 · function

```
UE::Insights::CookProfiler::SPackageTableTreeView::SPackageTableTreeView()
```

Выполняет присваивание bRunInAsyncMode из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 61–64

```
63 Записывает в bRunInAsyncMode значение true
```

<a id="sym-973073"></a>

## UE::Insights::CookProfiler::SPackageTableTreeView::~SPackageTableTreeView

Source/Developer/TraceInsights/Private/Insights/CookProfiler/Widgets/SPackageTableTreeView.cpp, строка 68 · function

```
UE::Insights::CookProfiler::SPackageTableTreeView::~SPackageTableTreeView()
```

AST · строки 68–70

```
69 Пустое тело функции.
```

<a id="sym-973074"></a>

## UE::Insights::CookProfiler::SPackageTableTreeView::Construct

Source/Developer/TraceInsights/Private/Insights/CookProfiler/Widgets/SPackageTableTreeView.cpp, строка 74 · function

```
void UE::Insights::CookProfiler::SPackageTableTreeView::Construct(const FArguments & InArgs,TSharedPtr<FPackageTable> InTablePtr)
```

AST · строки 74–81

```
76 Вызывает ConstructWidget(InTablePtr)
78 Вызывает AddCommmands()
80 Вызывает ViewPreset_OnSelectionChanged(AvailableViewPresets[0], ESelectInfo::Direct)
```

<a id="sym-973075"></a>

## UE::Insights::CookProfiler::SPackageTableTreeView::ExtendMenu

Source/Developer/TraceInsights/Private/Insights/CookProfiler/Widgets/SPackageTableTreeView.cpp, строка 85 · function

```
void UE::Insights::CookProfiler::SPackageTableTreeView::ExtendMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 85–87

```
86 Пустое тело функции.
```

<a id="sym-973076"></a>

## UE::Insights::CookProfiler::SPackageTableTreeView::AddCommmands

Source/Developer/TraceInsights/Private/Insights/CookProfiler/Widgets/SPackageTableTreeView.cpp, строка 91 · function

```
void UE::Insights::CookProfiler::SPackageTableTreeView::AddCommmands()
```

Передаёт управление FPackageTableTreeViewCommands::Register без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 91–94

```
93 Вызывает FPackageTableTreeViewCommands::Register()
```

<a id="sym-973077"></a>

## UE::Insights::CookProfiler::SPackageTableTreeView::Reset

Source/Developer/TraceInsights/Private/Insights/CookProfiler/Widgets/SPackageTableTreeView.cpp, строка 98 · function

```
void UE::Insights::CookProfiler::SPackageTableTreeView::Reset()
```

Передаёт управление STableTreeView::Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 98–101

```
100 Вызывает STableTreeView::Reset()
```

<a id="sym-973078"></a>

## UE::Insights::CookProfiler::SPackageTableTreeView::Tick

Source/Developer/TraceInsights/Private/Insights/CookProfiler/Widgets/SPackageTableTreeView.cpp, строка 105 · function

```
void UE::Insights::CookProfiler::SPackageTableTreeView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 105–113

```
107 Вызывает STableTreeView::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
109 Если (!bIsUpdateRunning)
111   Вызывает RebuildTree(false)
```

<a id="sym-973079"></a>

## UE::Insights::CookProfiler::SPackageTableTreeView::RebuildTree

Source/Developer/TraceInsights/Private/Insights/CookProfiler/Widgets/SPackageTableTreeView.cpp, строка 117 · function

```
void UE::Insights::CookProfiler::SPackageTableTreeView::RebuildTree(bool bResync)
```

AST · строки 117–167

```
119 Если (bDataLoaded == true)
121   Завершает вызов без значения
124 Если (!Session.IsValid())
126   Завершает вызов без значения
129 Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*Session.Get());
131 Если (!Session->IsAnalysisComplete())
133   Завершает вызов без значения
136 Объявляет — TSharedPtr<FPackageTable> PackageTable = GetPackageTable();
137 Объявляет — TArray<FPackageEntry>& Packages = PackageTable->GetPackageEntries();
138 Вызывает Packages.Empty()
139 Вызывает TableRowNodes.Empty()
141 Объявляет — const TraceServices::ICookProfilerProvider* CookProvider = TraceServices::ReadCookProfilerProvider(*Session.Get());
143 Если (CookProvider)
145   Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScope(*CookProvider);
147   Объявляет — TArray64<TraceServices::FPackageData> PackageAggregation;
148   Вызывает CookProvider->CreateAggregation(PackageAggregation)
149   Объявляет — const uint32 NumPackages = CookProvider->GetNumPackages();
150   Вызывает Packages.Reserve(NumPackages)
151   Вызывает TableRowNodes.Reserve(NumPackages)
153   Объявляет — TArray<FTableTreeNodePtr>* Nodes = &TableRowNodes;
154   Перебор — for (const TraceServices::FPackageData& Package : PackageAggregation)
156     Вызывает Packages.Emplace(Package)
157     Объявляет — uint32 Index = static_cast<uint32>(Packages.Num() - 1);
158     Объявляет — FPackageNodePtr NodePtr = MakeShared<FPackageNode>(PackageTable, Index, Package.Name);
159     Вызывает Nodes->Add(NodePtr)
163 Записывает в bDataLoaded значение true
165 Вызывает UpdateTree()
166 Вызывает TreeView->RebuildList()
```

<a id="sym-973080"></a>

## UE::Insights::CookProfiler::SPackageTableTreeView::IsRunning

Source/Developer/TraceInsights/Private/Insights/CookProfiler/Widgets/SPackageTableTreeView.cpp, строка 171 · function

```
bool UE::Insights::CookProfiler::SPackageTableTreeView::IsRunning() const
```

Возвращает результат STableTreeView::IsRunning без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 171–174

```
173 Возвращает STableTreeView::IsRunning()
```

<a id="sym-973081"></a>

## UE::Insights::CookProfiler::SPackageTableTreeView::GetAllOperationsDuration

Source/Developer/TraceInsights/Private/Insights/CookProfiler/Widgets/SPackageTableTreeView.cpp, строка 178 · function

```
double UE::Insights::CookProfiler::SPackageTableTreeView::GetAllOperationsDuration()
```

Возвращает результат STableTreeView::GetAllOperationsDuration без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 178–181

```
180 Возвращает STableTreeView::GetAllOperationsDuration()
```

<a id="sym-973082"></a>

## UE::Insights::CookProfiler::SPackageTableTreeView::GetCurrentOperationName

Source/Developer/TraceInsights/Private/Insights/CookProfiler/Widgets/SPackageTableTreeView.cpp, строка 185 · function

```
FText UE::Insights::CookProfiler::SPackageTableTreeView::GetCurrentOperationName() const
```

Возвращает результат STableTreeView::GetCurrentOperationName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 185–188

```
187 Возвращает STableTreeView::GetCurrentOperationName()
```

<a id="sym-973083"></a>

## UE::Insights::CookProfiler::SPackageTableTreeView::ConstructToolbar

Source/Developer/TraceInsights/Private/Insights/CookProfiler/Widgets/SPackageTableTreeView.cpp, строка 193 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedPtr<SWidget> UE::Insights::CookProfiler::SPackageTableTreeView::ConstructToolbar()
```

AST · строки 193–198

```
195 Объявляет — TSharedPtr<SHorizontalBox> Box = SNew(SHorizontalBox);
196 Вызывает ConstructViewPreset(Box, 128.0f)
197 Возвращает Box
```

<a id="sym-973084"></a>

## UE::Insights::CookProfiler::SPackageTableTreeView::InternalCreateGroupings

Source/Developer/TraceInsights/Private/Insights/CookProfiler/Widgets/SPackageTableTreeView.cpp, строка 203 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void UE::Insights::CookProfiler::SPackageTableTreeView::InternalCreateGroupings()
```

AST · строки 203–237

```
205 Вызывает STableTreeView::InternalCreateGroupings()
207 Вызывает AvailableGroupings.RemoveAll( [](TSharedPtr<FTreeNodeGrouping>& Grouping) { if (Grouping->Is<FTreeNodeGroupingByUniqueValue>()) { const FName ColumnId = Grouping->As<FTreeNodeGroupingByUniqueValue>().GetColumnId(); if (ColumnId == FPackageTableColumns::BeginCacheForCookedPlatformDataTimeInclColumnId || ColumnId == FPackageTableColumns::BeginCacheForCookedPlatformDataTimeExclColumnId || ColumnId == FPackageTableColumns::GetIsCachedCookedPlatformDataLoadedInclColumnId || ColumnId == FPackageTableColumns::GetIsCachedCookedPlatformDataLoadedExclColumnId || ColumnId == FPackageTableColumns::SaveTimeInclColumnId || ColumnId == FPackageTableColumns::SaveTimeExclColumnId || ColumnId == FPackageTableColumns::IdColumnId || ColumnId == FPackageTableColumns::NameColumnId || ColumnId == FPackageTableColumns::LoadTimeInclColumnId || ColumnId == FPackageTableColumns::LoadTimeExclColumnId) { return true; } } else if (Grouping->Is<FTreeNodeGroupingByPathBreakdown>()) { const FName ColumnId = Grouping->As<FTreeNodeGroupingByPathBreakdown>().GetColumnId(); if (ColumnId == FPackageTableColumns::PackageAssetClassColumnId) { return true; } } return false; })
```

<a id="sym-973085"></a>

## UE::Insights::CookProfiler::SPackageTableTreeView::InternalCreateGroupings::__anon4abf04ea0102

Source/Developer/TraceInsights/Private/Insights/CookProfiler/Widgets/SPackageTableTreeView.cpp, строка 209 · function

```
UE::Insights::CookProfiler::SPackageTableTreeView::InternalCreateGroupings::__anon4abf04ea0102(TSharedPtr<FTreeNodeGrouping>& Grouping)
```

Лямбда AST · строки 209–236

```
208 Захват лямбды — []
210 Если (Grouping->Is<FTreeNodeGroupingByUniqueValue>())
212   Объявляет — const FName ColumnId = Grouping->As<FTreeNodeGroupingByUniqueValue>().GetColumnId();
213   Если (ColumnId == FPackageTableColumns::BeginCacheForCookedPlatformDataTimeInclColumnId || ColumnId == FPackageTableColumns::BeginCacheForCookedPlatformDataTimeExclColumnId || ColumnId == FPackageTableColumns::GetIsCachedCookedPlatformDataLoadedInclColumnId || ColumnId == FPackageTableColumns::GetIsCachedCookedPlatformDataLoadedExclColumnId || ColumnId == FPackageTableColumns::SaveTimeInclColumnId || ColumnId == FPackageTableColumns::SaveTimeExclColumnId || ColumnId == FPackageTableColumns::IdColumnId || ColumnId == FPackageTableColumns::NameColumnId || ColumnId == FPackageTableColumns::LoadTimeInclColumnId || ColumnId == FPackageTableColumns::LoadTimeExclColumnId)
224     Возвращает true
227 Иначе
227   Если (Grouping->Is<FTreeNodeGroupingByPathBreakdown>())
229     Объявляет — const FName ColumnId = Grouping->As<FTreeNodeGroupingByPathBreakdown>().GetColumnId();
230     Если (ColumnId == FPackageTableColumns::PackageAssetClassColumnId)
232       Возвращает true
235 Возвращает false
```

<a id="sym-973086"></a>

## UE::Insights::CookProfiler::SPackageTableTreeView::TreeView_OnMouseButtonDoubleClick

Source/Developer/TraceInsights/Private/Insights/CookProfiler/Widgets/SPackageTableTreeView.cpp, строка 241 · function

```
void UE::Insights::CookProfiler::SPackageTableTreeView::TreeView_OnMouseButtonDoubleClick(FTableTreeNodePtr TreeNode)
```

Передаёт управление STableTreeView::TreeView_OnMouseButtonDoubleClick с аргументами TreeNode. Сам вызов записан как отдельная инструкция.

AST · строки 241–244

```
243 Вызывает STableTreeView::TreeView_OnMouseButtonDoubleClick(TreeNode)
```

<a id="sym-973087"></a>

## UE::Insights::CookProfiler::SPackageTableTreeView::InitAvailableViewPresets

Source/Developer/TraceInsights/Private/Insights/CookProfiler/Widgets/SPackageTableTreeView.cpp, строка 248 · function

```
void UE::Insights::CookProfiler::SPackageTableTreeView::InitAvailableViewPresets()
```

AST · строки 248–417

```
253 Операция — class FDefaultViewPreset : public ITableTreeViewPreset { public: virtual FText GetName() const override { return LOCTEXT("Default_PresetName", "Default"); } virtual FText GetToolTip() const override { return LOCTEXT("Default_PresetToolTip", "Default View\nConfigure the tree view to show default packages info."); } virtual FName GetSortColumn() const override { return FTable::GetHierarchyColumnId(); } virtual EColumnSortMode::Type GetSortMode() const override { return EColumnSortMode::Type::Ascending; } virtual void SetCurrentGroupings(const TArray<TSharedPtr<FTreeNodeGrouping>>& InAvailableGroupings, TArray<TSharedPtr<FTreeNodeGrouping>>& InOutCurrentGroupings) const override { InOutCurrentGroupings.Reset(); check(InAvailableGroupings[0]->Is<FTreeNodeGroupingFlat>()); InOutCurrentGroupings.Add(InAvailableGroupings[0]); } virtual void GetColumnConfigSet(TArray<FTableColumnConfig>& InOutConfigSet) const override { InOutConfigSet.Add({ FTable::GetHierarchyColumnId(), true, 500.0f }); InOutConfigSet.Add({ FPackageTableColumns::IdColumnId, true, 80.0f }); InOutConfigSet.Add({ FPackageTableColumns::LoadTimeExclColumnId, true, 100.0f }); InOutConfigSet.Add({ FPackageTableColumns::SaveTimeExclColumnId, true, 100.0f }); InOutConfigSet.Add({ FPackageTableColumns::BeginCacheForCookedPlatformDataTimeExclColumnId, true, 100.0f }); InOutConfigSet.Add({ FPackageTableColumns::GetIsCachedCookedPlatformDataLoadedExclColumnId, true, 100.0f }); InOutConfigSet.Add({ FPackageTableColumns::PackageAssetClassColumnId, true, 200.0f }); InOutConfigSet.Add({ FPackageTableColumns::NameColumnId, false, 400.0f }); InOutConfigSet.Add({ FPackageTableColumns::LoadTimeInclColumnId, true, 100.0f }); InOutConfigSet.Add({ FPackageTableColumns::SaveTimeInclColumnId, true, 100.0f }); InOutConfigSet.Add({ FPackageTableColumns::BeginCacheForCookedPlatformDataTimeInclColumnId, true, 100.0f }); InOutConfigSet.Add({ FPackageTableColumns::GetIsCachedCookedPlatformDataLoadedInclColumnId, true, 100.0f }); } }
295 Вызывает AvailableViewPresets.Add(MakeShared<FDefaultViewPreset>())
300 Операция — class FPackagePathViewPreset : public ITableTreeViewPreset { public: virtual FText GetName() const override { return LOCTEXT("PackagePath_PresetName", "Package Path"); } virtual FText GetToolTip() const override { return LOCTEXT("PackagePath_PresetToolTip", "Configure the tree view to show the packages grouped by package path."); } virtual FName GetSortColumn() const override { return FTable::GetHierarchyColumnId(); } virtual EColumnSortMode::Type GetSortMode() const override { return EColumnSortMode::Type::Ascending; } virtual void SetCurrentGroupings(const TArray<TSharedPtr<FTreeNodeGrouping>>& InAvailableGroupings, TArray<TSharedPtr<FTreeNodeGrouping>>& InOutCurrentGroupings) const override { InOutCurrentGroupings.Reset(); check(InAvailableGroupings[0]->Is<FTreeNodeGroupingFlat>()); InOutCurrentGroupings.Add(InAvailableGroupings[0]); const TSharedPtr<FTreeNodeGrouping>* PackagePathGrouping = InAvailableGroupings.FindByPredicate( [](TSharedPtr<FTreeNodeGrouping>& Grouping) { return Grouping->Is<FTreeNodeGroupingByPathBreakdown>() && Grouping->As<FTreeNodeGroupingByPathBreakdown>().GetColumnId() == FPackageTableColumns::NameColumnId; }); if (PackagePathGrouping) { InOutCurrentGroupings.Add(*PackagePathGrouping); } } virtual void GetColumnConfigSet(TArray<FTableColumnConfig>& InOutConfigSet) const override { InOutConfigSet.Add({ FTable::GetHierarchyColumnId(), true, 500.0f }); InOutConfigSet.Add({ FPackageTableColumns::IdColumnId, true, 80.0f }); InOutConfigSet.Add({ FPackageTableColumns::LoadTimeExclColumnId, true, 100.0f }); InOutConfigSet.Add({ FPackageTableColumns::SaveTimeExclColumnId, true, 100.0f }); InOutConfigSet.Add({ FPackageTableColumns::BeginCacheForCookedPlatformDataTimeExclColumnId, true, 100.0f }); InOutConfigSet.Add({ FPackageTableColumns::GetIsCachedCookedPlatformDataLoadedExclColumnId, true, 100.0f }); InOutConfigSet.Add({ FPackageTableColumns::PackageAssetClassColumnId, true, 200.0f }); InOutConfigSet.Add({ FPackageTableColumns::NameColumnId, false, 400.0f }); InOutConfigSet.Add({ FPackageTableColumns::LoadTimeInclColumnId, true, 100.0f }); InOutConfigSet.Add({ FPackageTableColumns::SaveTimeInclColumnId, true, 100.0f }); InOutConfigSet.Add({ FPackageTableColumns::BeginCacheForCookedPlatformDataTimeInclColumnId, true, 100.0f }); InOutConfigSet.Add({ FPackageTableColumns::GetIsCachedCookedPlatformDataLoadedInclColumnId, true, 100.0f }); } }
354 Вызывает AvailableViewPresets.Add(MakeShared<FPackagePathViewPreset>())
359 Операция — class FAssetClassViewPreset : public ITableTreeViewPreset { public: virtual FText GetName() const override { return LOCTEXT("AssetClass_PresetName", "Asset Class"); } virtual FText GetToolTip() const override { return LOCTEXT("AssetClass_PresetToolTip", "Configure the tree view to show the packages grouped by their most important asset class."); } virtual FName GetSortColumn() const override { return FTable::GetHierarchyColumnId(); } virtual EColumnSortMode::Type GetSortMode() const override { return EColumnSortMode::Type::Ascending; } virtual void SetCurrentGroupings(const TArray<TSharedPtr<FTreeNodeGrouping>>& InAvailableGroupings, TArray<TSharedPtr<FTreeNodeGrouping>>& InOutCurrentGroupings) const override { InOutCurrentGroupings.Reset(); check(InAvailableGroupings[0]->Is<FTreeNodeGroupingFlat>()); InOutCurrentGroupings.Add(InAvailableGroupings[0]); const TSharedPtr<FTreeNodeGrouping>* PackagePathGrouping = InAvailableGroupings.FindByPredicate( [](TSharedPtr<FTreeNodeGrouping>& Grouping) { return Grouping->Is<FTreeNodeGroupingByUniqueValue>() && Grouping->As<FTreeNodeGroupingByUniqueValue>().GetColumnId() == FPackageTableColumns::PackageAssetClassColumnId; }); if (PackagePathGrouping) { InOutCurrentGroupings.Add(*PackagePathGrouping); } } virtual void GetColumnConfigSet(TArray<FTableColumnConfig>& InOutConfigSet) const override { InOutConfigSet.Add({ FTable::GetHierarchyColumnId(), true, 300.0f }); InOutConfigSet.Add({ FPackageTableColumns::IdColumnId, true, 80.0f }); InOutConfigSet.Add({ FPackageTableColumns::LoadTimeExclColumnId, true, 100.0f }); InOutConfigSet.Add({ FPackageTableColumns::SaveTimeExclColumnId, true, 100.0f }); InOutConfigSet.Add({ FPackageTableColumns::BeginCacheForCookedPlatformDataTimeExclColumnId, true, 100.0f }); InOutConfigSet.Add({ FPackageTableColumns::GetIsCachedCookedPlatformDataLoadedExclColumnId, true, 100.0f }); InOutConfigSet.Add({ FPackageTableColumns::NameColumnId, true, 400.0f }); InOutConfigSet.Add({ FPackageTableColumns::PackageAssetClassColumnId, false, 200.0f }); InOutConfigSet.Add({ FPackageTableColumns::LoadTimeInclColumnId, true, 100.0f }); InOutConfigSet.Add({ FPackageTableColumns::SaveTimeInclColumnId, true, 100.0f }); InOutConfigSet.Add({ FPackageTableColumns::BeginCacheForCookedPlatformDataTimeInclColumnId, true, 100.0f }); InOutConfigSet.Add({ FPackageTableColumns::GetIsCachedCookedPlatformDataLoadedInclColumnId, true, 100.0f }); } }
414 Вызывает AvailableViewPresets.Add(MakeShared<FAssetClassViewPreset>())
416 Записывает в SelectedViewPreset значение AvailableViewPresets[0]
```

<a id="sym-973088"></a>

## UE::Insights::CookProfiler::SPackageTableTreeView::InitAvailableViewPresets::FDefaultViewPreset::GetName

Source/Developer/TraceInsights/Private/Insights/CookProfiler/Widgets/SPackageTableTreeView.cpp, строка 256 · function

```
FText UE::Insights::CookProfiler::SPackageTableTreeView::InitAvailableViewPresets::FDefaultViewPreset::GetName() const
```

Возвращает результат LOCTEXT с аргументами "Default_PresetName", "Default". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 256–259

```
258 Возвращает LOCTEXT("Default_PresetName", "Default")
```

<a id="sym-973089"></a>

## UE::Insights::CookProfiler::SPackageTableTreeView::InitAvailableViewPresets::FDefaultViewPreset::GetToolTip

Source/Developer/TraceInsights/Private/Insights/CookProfiler/Widgets/SPackageTableTreeView.cpp, строка 260 · function

```
FText UE::Insights::CookProfiler::SPackageTableTreeView::InitAvailableViewPresets::FDefaultViewPreset::GetToolTip() const
```

Возвращает результат LOCTEXT с аргументами "Default_PresetToolTip", "Default View\nConfigure the tree view to show default packages info.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 260–263

```
262 Возвращает LOCTEXT("Default_PresetToolTip", "Default View\nConfigure the tree view to show default packages info.")
```

<a id="sym-973090"></a>

## UE::Insights::CookProfiler::SPackageTableTreeView::InitAvailableViewPresets::FDefaultViewPreset::GetSortColumn

Source/Developer/TraceInsights/Private/Insights/CookProfiler/Widgets/SPackageTableTreeView.cpp, строка 264 · function

```
FName UE::Insights::CookProfiler::SPackageTableTreeView::InitAvailableViewPresets::FDefaultViewPreset::GetSortColumn() const
```

Возвращает результат FTable::GetHierarchyColumnId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 264–267

```
266 Возвращает FTable::GetHierarchyColumnId()
```

<a id="sym-973091"></a>

## UE::Insights::CookProfiler::SPackageTableTreeView::InitAvailableViewPresets::FDefaultViewPreset::GetSortMode

Source/Developer/TraceInsights/Private/Insights/CookProfiler/Widgets/SPackageTableTreeView.cpp, строка 268 · function

```
EColumnSortMode::Type UE::Insights::CookProfiler::SPackageTableTreeView::InitAvailableViewPresets::FDefaultViewPreset::GetSortMode() const
```

AST · строки 268–271

```
270 Возвращает EColumnSortMode::Type::Ascending
```

<a id="sym-973092"></a>

## UE::Insights::CookProfiler::SPackageTableTreeView::InitAvailableViewPresets::FDefaultViewPreset::SetCurrentGroupings

Source/Developer/TraceInsights/Private/Insights/CookProfiler/Widgets/SPackageTableTreeView.cpp, строка 272 · function

```
void UE::Insights::CookProfiler::SPackageTableTreeView::InitAvailableViewPresets::FDefaultViewPreset::SetCurrentGroupings(const TArray<TSharedPtr<FTreeNodeGrouping>> & InAvailableGroupings,TArray<TSharedPtr<FTreeNodeGrouping>> & InOutCurrentGroupings) const
```

AST · строки 272–278

```
274 Вызывает InOutCurrentGroupings.Reset()
276 Вызывает check(InAvailableGroupings[0]->Is<FTreeNodeGroupingFlat>())
277 Вызывает InOutCurrentGroupings.Add(InAvailableGroupings[0])
```

<a id="sym-973093"></a>

## UE::Insights::CookProfiler::SPackageTableTreeView::InitAvailableViewPresets::FDefaultViewPreset::GetColumnConfigSet

Source/Developer/TraceInsights/Private/Insights/CookProfiler/Widgets/SPackageTableTreeView.cpp, строка 279 · function

```
void UE::Insights::CookProfiler::SPackageTableTreeView::InitAvailableViewPresets::FDefaultViewPreset::GetColumnConfigSet(TArray<FTableColumnConfig> & InOutConfigSet) const
```

AST · строки 279–293

```
281 Вызывает InOutConfigSet.Add({ FTable::GetHierarchyColumnId(), true, 500.0f })
282 Вызывает InOutConfigSet.Add({ FPackageTableColumns::IdColumnId, true, 80.0f })
283 Вызывает InOutConfigSet.Add({ FPackageTableColumns::LoadTimeExclColumnId, true, 100.0f })
284 Вызывает InOutConfigSet.Add({ FPackageTableColumns::SaveTimeExclColumnId, true, 100.0f })
285 Вызывает InOutConfigSet.Add({ FPackageTableColumns::BeginCacheForCookedPlatformDataTimeExclColumnId, true, 100.0f })
286 Вызывает InOutConfigSet.Add({ FPackageTableColumns::GetIsCachedCookedPlatformDataLoadedExclColumnId, true, 100.0f })
287 Вызывает InOutConfigSet.Add({ FPackageTableColumns::PackageAssetClassColumnId, true, 200.0f })
288 Вызывает InOutConfigSet.Add({ FPackageTableColumns::NameColumnId, false, 400.0f })
289 Вызывает InOutConfigSet.Add({ FPackageTableColumns::LoadTimeInclColumnId, true, 100.0f })
290 Вызывает InOutConfigSet.Add({ FPackageTableColumns::SaveTimeInclColumnId, true, 100.0f })
291 Вызывает InOutConfigSet.Add({ FPackageTableColumns::BeginCacheForCookedPlatformDataTimeInclColumnId, true, 100.0f })
292 Вызывает InOutConfigSet.Add({ FPackageTableColumns::GetIsCachedCookedPlatformDataLoadedInclColumnId, true, 100.0f })
```

<a id="sym-973094"></a>

## UE::Insights::CookProfiler::SPackageTableTreeView::InitAvailableViewPresets::FPackagePathViewPreset::GetName

Source/Developer/TraceInsights/Private/Insights/CookProfiler/Widgets/SPackageTableTreeView.cpp, строка 303 · function

```
FText UE::Insights::CookProfiler::SPackageTableTreeView::InitAvailableViewPresets::FPackagePathViewPreset::GetName() const
```

Возвращает результат LOCTEXT с аргументами "PackagePath_PresetName", "Package Path". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 303–306

```
305 Возвращает LOCTEXT("PackagePath_PresetName", "Package Path")
```

<a id="sym-973095"></a>

## UE::Insights::CookProfiler::SPackageTableTreeView::InitAvailableViewPresets::FPackagePathViewPreset::GetToolTip

Source/Developer/TraceInsights/Private/Insights/CookProfiler/Widgets/SPackageTableTreeView.cpp, строка 307 · function

```
FText UE::Insights::CookProfiler::SPackageTableTreeView::InitAvailableViewPresets::FPackagePathViewPreset::GetToolTip() const
```

Возвращает результат LOCTEXT с аргументами "PackagePath_PresetToolTip", "Configure the tree view to show the packages grouped by package path.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 307–310

```
309 Возвращает LOCTEXT("PackagePath_PresetToolTip", "Configure the tree view to show the packages grouped by package path.")
```

<a id="sym-973096"></a>

## UE::Insights::CookProfiler::SPackageTableTreeView::InitAvailableViewPresets::FPackagePathViewPreset::GetSortColumn

Source/Developer/TraceInsights/Private/Insights/CookProfiler/Widgets/SPackageTableTreeView.cpp, строка 311 · function

```
FName UE::Insights::CookProfiler::SPackageTableTreeView::InitAvailableViewPresets::FPackagePathViewPreset::GetSortColumn() const
```

Возвращает результат FTable::GetHierarchyColumnId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 311–314

```
313 Возвращает FTable::GetHierarchyColumnId()
```

<a id="sym-973097"></a>

## UE::Insights::CookProfiler::SPackageTableTreeView::InitAvailableViewPresets::FPackagePathViewPreset::GetSortMode

Source/Developer/TraceInsights/Private/Insights/CookProfiler/Widgets/SPackageTableTreeView.cpp, строка 315 · function

```
EColumnSortMode::Type UE::Insights::CookProfiler::SPackageTableTreeView::InitAvailableViewPresets::FPackagePathViewPreset::GetSortMode() const
```

AST · строки 315–318

```
317 Возвращает EColumnSortMode::Type::Ascending
```

<a id="sym-973098"></a>

## UE::Insights::CookProfiler::SPackageTableTreeView::InitAvailableViewPresets::FPackagePathViewPreset::SetCurrentGroupings

Source/Developer/TraceInsights/Private/Insights/CookProfiler/Widgets/SPackageTableTreeView.cpp, строка 319 · function

```
void UE::Insights::CookProfiler::SPackageTableTreeView::InitAvailableViewPresets::FPackagePathViewPreset::SetCurrentGroupings(const TArray<TSharedPtr<FTreeNodeGrouping>> & InAvailableGroupings,TArray<TSharedPtr<FTreeNodeGrouping>> & InOutCurrentGroupings) const
```

AST · строки 319–337

```
321 Вызывает InOutCurrentGroupings.Reset()
323 Вызывает check(InAvailableGroupings[0]->Is<FTreeNodeGroupingFlat>())
324 Вызывает InOutCurrentGroupings.Add(InAvailableGroupings[0])
326 Объявляет — const TSharedPtr<FTreeNodeGrouping>* PackagePathGrouping = InAvailableGroupings.FindByPredicate( [](TSharedPtr<FTreeNodeGrouping>& Grouping) { return Grouping->Is<FTreeNodeGroupingByPathBreakdown>() && Grouping->As<FTreeNodeGroupingByPathBreakdown>().GetColumnId() == FPackageTableColumns::NameColumnId; });
333 Если (PackagePathGrouping)
335   Вызывает InOutCurrentGroupings.Add(*PackagePathGrouping)
```

<a id="sym-973099"></a>

## UE::Insights::CookProfiler::SPackageTableTreeView::InitAvailableViewPresets::FPackagePathViewPreset::SetCurrentGroupings::__anon4abf04ea0202

Source/Developer/TraceInsights/Private/Insights/CookProfiler/Widgets/SPackageTableTreeView.cpp, строка 328 · function

```
UE::Insights::CookProfiler::SPackageTableTreeView::InitAvailableViewPresets::FPackagePathViewPreset::SetCurrentGroupings::__anon4abf04ea0202(TSharedPtr<FTreeNodeGrouping>& Grouping)
```

Лямбда AST · строки 328–331

```
327 Захват лямбды — []
329 Возвращает Grouping->Is<FTreeNodeGroupingByPathBreakdown>() && Grouping->As<FTreeNodeGroupingByPathBreakdown>().GetColumnId() == FPackageTableColumns::NameColumnId
```

<a id="sym-973100"></a>

## UE::Insights::CookProfiler::SPackageTableTreeView::InitAvailableViewPresets::FPackagePathViewPreset::GetColumnConfigSet

Source/Developer/TraceInsights/Private/Insights/CookProfiler/Widgets/SPackageTableTreeView.cpp, строка 338 · function

```
void UE::Insights::CookProfiler::SPackageTableTreeView::InitAvailableViewPresets::FPackagePathViewPreset::GetColumnConfigSet(TArray<FTableColumnConfig> & InOutConfigSet) const
```

AST · строки 338–352

```
340 Вызывает InOutConfigSet.Add({ FTable::GetHierarchyColumnId(), true, 500.0f })
341 Вызывает InOutConfigSet.Add({ FPackageTableColumns::IdColumnId, true, 80.0f })
342 Вызывает InOutConfigSet.Add({ FPackageTableColumns::LoadTimeExclColumnId, true, 100.0f })
343 Вызывает InOutConfigSet.Add({ FPackageTableColumns::SaveTimeExclColumnId, true, 100.0f })
344 Вызывает InOutConfigSet.Add({ FPackageTableColumns::BeginCacheForCookedPlatformDataTimeExclColumnId, true, 100.0f })
345 Вызывает InOutConfigSet.Add({ FPackageTableColumns::GetIsCachedCookedPlatformDataLoadedExclColumnId, true, 100.0f })
346 Вызывает InOutConfigSet.Add({ FPackageTableColumns::PackageAssetClassColumnId, true, 200.0f })
347 Вызывает InOutConfigSet.Add({ FPackageTableColumns::NameColumnId, false, 400.0f })
348 Вызывает InOutConfigSet.Add({ FPackageTableColumns::LoadTimeInclColumnId, true, 100.0f })
349 Вызывает InOutConfigSet.Add({ FPackageTableColumns::SaveTimeInclColumnId, true, 100.0f })
350 Вызывает InOutConfigSet.Add({ FPackageTableColumns::BeginCacheForCookedPlatformDataTimeInclColumnId, true, 100.0f })
351 Вызывает InOutConfigSet.Add({ FPackageTableColumns::GetIsCachedCookedPlatformDataLoadedInclColumnId, true, 100.0f })
```

<a id="sym-973101"></a>

## UE::Insights::CookProfiler::SPackageTableTreeView::InitAvailableViewPresets::FAssetClassViewPreset::GetName

Source/Developer/TraceInsights/Private/Insights/CookProfiler/Widgets/SPackageTableTreeView.cpp, строка 362 · function

```
FText UE::Insights::CookProfiler::SPackageTableTreeView::InitAvailableViewPresets::FAssetClassViewPreset::GetName() const
```

Возвращает результат LOCTEXT с аргументами "AssetClass_PresetName", "Asset Class". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 362–365

```
364 Возвращает LOCTEXT("AssetClass_PresetName", "Asset Class")
```

<a id="sym-973102"></a>

## UE::Insights::CookProfiler::SPackageTableTreeView::InitAvailableViewPresets::FAssetClassViewPreset::GetToolTip

Source/Developer/TraceInsights/Private/Insights/CookProfiler/Widgets/SPackageTableTreeView.cpp, строка 366 · function

```
FText UE::Insights::CookProfiler::SPackageTableTreeView::InitAvailableViewPresets::FAssetClassViewPreset::GetToolTip() const
```

Возвращает результат LOCTEXT с аргументами "AssetClass_PresetToolTip", "Configure the tree view to show the packages grouped by their most important asset class.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 366–369

```
368 Возвращает LOCTEXT("AssetClass_PresetToolTip", "Configure the tree view to show the packages grouped by their most important asset class.")
```

<a id="sym-973103"></a>

## UE::Insights::CookProfiler::SPackageTableTreeView::InitAvailableViewPresets::FAssetClassViewPreset::GetSortColumn

Source/Developer/TraceInsights/Private/Insights/CookProfiler/Widgets/SPackageTableTreeView.cpp, строка 370 · function

```
FName UE::Insights::CookProfiler::SPackageTableTreeView::InitAvailableViewPresets::FAssetClassViewPreset::GetSortColumn() const
```

Возвращает результат FTable::GetHierarchyColumnId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 370–373

```
372 Возвращает FTable::GetHierarchyColumnId()
```

<a id="sym-973104"></a>

## UE::Insights::CookProfiler::SPackageTableTreeView::InitAvailableViewPresets::FAssetClassViewPreset::GetSortMode

Source/Developer/TraceInsights/Private/Insights/CookProfiler/Widgets/SPackageTableTreeView.cpp, строка 374 · function

```
EColumnSortMode::Type UE::Insights::CookProfiler::SPackageTableTreeView::InitAvailableViewPresets::FAssetClassViewPreset::GetSortMode() const
```

AST · строки 374–377

```
376 Возвращает EColumnSortMode::Type::Ascending
```

<a id="sym-973105"></a>

## UE::Insights::CookProfiler::SPackageTableTreeView::InitAvailableViewPresets::FAssetClassViewPreset::SetCurrentGroupings

Source/Developer/TraceInsights/Private/Insights/CookProfiler/Widgets/SPackageTableTreeView.cpp, строка 378 · function

```
void UE::Insights::CookProfiler::SPackageTableTreeView::InitAvailableViewPresets::FAssetClassViewPreset::SetCurrentGroupings(const TArray<TSharedPtr<FTreeNodeGrouping>> & InAvailableGroupings,TArray<TSharedPtr<FTreeNodeGrouping>> & InOutCurrentGroupings) const
```

AST · строки 378–396

```
380 Вызывает InOutCurrentGroupings.Reset()
382 Вызывает check(InAvailableGroupings[0]->Is<FTreeNodeGroupingFlat>())
383 Вызывает InOutCurrentGroupings.Add(InAvailableGroupings[0])
385 Объявляет — const TSharedPtr<FTreeNodeGrouping>* PackagePathGrouping = InAvailableGroupings.FindByPredicate( [](TSharedPtr<FTreeNodeGrouping>& Grouping) { return Grouping->Is<FTreeNodeGroupingByUniqueValue>() && Grouping->As<FTreeNodeGroupingByUniqueValue>().GetColumnId() == FPackageTableColumns::PackageAssetClassColumnId; });
392 Если (PackagePathGrouping)
394   Вызывает InOutCurrentGroupings.Add(*PackagePathGrouping)
```

<a id="sym-973106"></a>

## UE::Insights::CookProfiler::SPackageTableTreeView::InitAvailableViewPresets::FAssetClassViewPreset::SetCurrentGroupings::__anon4abf04ea0302

Source/Developer/TraceInsights/Private/Insights/CookProfiler/Widgets/SPackageTableTreeView.cpp, строка 387 · function

```
UE::Insights::CookProfiler::SPackageTableTreeView::InitAvailableViewPresets::FAssetClassViewPreset::SetCurrentGroupings::__anon4abf04ea0302(TSharedPtr<FTreeNodeGrouping>& Grouping)
```

Лямбда AST · строки 387–390

```
386 Захват лямбды — []
388 Возвращает Grouping->Is<FTreeNodeGroupingByUniqueValue>() && Grouping->As<FTreeNodeGroupingByUniqueValue>().GetColumnId() == FPackageTableColumns::PackageAssetClassColumnId
```

<a id="sym-973107"></a>

## UE::Insights::CookProfiler::SPackageTableTreeView::InitAvailableViewPresets::FAssetClassViewPreset::GetColumnConfigSet

Source/Developer/TraceInsights/Private/Insights/CookProfiler/Widgets/SPackageTableTreeView.cpp, строка 397 · function

```
void UE::Insights::CookProfiler::SPackageTableTreeView::InitAvailableViewPresets::FAssetClassViewPreset::GetColumnConfigSet(TArray<FTableColumnConfig> & InOutConfigSet) const
```

AST · строки 397–412

```
399 Вызывает InOutConfigSet.Add({ FTable::GetHierarchyColumnId(), true, 300.0f })
400 Вызывает InOutConfigSet.Add({ FPackageTableColumns::IdColumnId, true, 80.0f })
401 Вызывает InOutConfigSet.Add({ FPackageTableColumns::LoadTimeExclColumnId, true, 100.0f })
402 Вызывает InOutConfigSet.Add({ FPackageTableColumns::SaveTimeExclColumnId, true, 100.0f })
403 Вызывает InOutConfigSet.Add({ FPackageTableColumns::BeginCacheForCookedPlatformDataTimeExclColumnId, true, 100.0f })
404 Вызывает InOutConfigSet.Add({ FPackageTableColumns::GetIsCachedCookedPlatformDataLoadedExclColumnId, true, 100.0f })
405 Вызывает InOutConfigSet.Add({ FPackageTableColumns::NameColumnId, true, 400.0f })
406 Вызывает InOutConfigSet.Add({ FPackageTableColumns::PackageAssetClassColumnId, false, 200.0f })
407 Вызывает InOutConfigSet.Add({ FPackageTableColumns::LoadTimeInclColumnId, true, 100.0f })
408 Вызывает InOutConfigSet.Add({ FPackageTableColumns::SaveTimeInclColumnId, true, 100.0f })
409 Вызывает InOutConfigSet.Add({ FPackageTableColumns::BeginCacheForCookedPlatformDataTimeInclColumnId, true, 100.0f })
410 Вызывает InOutConfigSet.Add({ FPackageTableColumns::GetIsCachedCookedPlatformDataLoadedInclColumnId, true, 100.0f })
```

<a id="sym-973108"></a>

## UE::Insights::CookProfiler::SPackageTableTreeView::UpdateBannerText

Source/Developer/TraceInsights/Private/Insights/CookProfiler/Widgets/SPackageTableTreeView.cpp, строка 421 · function

```
void UE::Insights::CookProfiler::SPackageTableTreeView::UpdateBannerText()
```

AST · строки 421–431

```
423 Если (!bDataLoaded)
425   Записывает в TreeViewBannerText значение LOCTEXT("DataWillLoad", "Package data will load when session analysis is complete.")
427 Иначе
429   Вызывает STableTreeView::UpdateBannerText()
```

<a id="sym-973109"></a>

## UE::Insights::CookProfiler::SPackageTableTreeView::SPackageTableTreeView

Source/Developer/TraceInsights/Private/Insights/CookProfiler/Widgets/SPackageTableTreeView.h, строка 25 · prototype

```
UE::Insights::CookProfiler::SPackageTableTreeView::SPackageTableTreeView()
```

[Разбор связанной реализации](symbols-0974.md#sym-973072)

Комментарий исходника

```
Default constructor.
```

<a id="sym-973110"></a>

## UE::Insights::CookProfiler::SPackageTableTreeView::~SPackageTableTreeView

Source/Developer/TraceInsights/Private/Insights/CookProfiler/Widgets/SPackageTableTreeView.h, строка 28 · prototype

```
UE::Insights::CookProfiler::SPackageTableTreeView::~SPackageTableTreeView()
```

[Разбор связанной реализации](symbols-0974.md#sym-973073)

Комментарий исходника

```
Virtual destructor.
```

<a id="sym-973111"></a>

## UE::Insights::CookProfiler::SPackageTableTreeView::SLATE_BEGIN_ARGS

Source/Developer/TraceInsights/Private/Insights/CookProfiler/Widgets/SPackageTableTreeView.h, строка 30 · function

```
UE::Insights::CookProfiler::SPackageTableTreeView::SLATE_BEGIN_ARGS(SPackageTableTreeView)
```

AST · строки 30–30

```
30 Пустое тело функции.
```

<a id="sym-973112"></a>

## UE::Insights::CookProfiler::SPackageTableTreeView::SLATE_END_ARGS

Source/Developer/TraceInsights/Private/Insights/CookProfiler/Widgets/SPackageTableTreeView.h, строка 31 · prototype

```
UE::Insights::CookProfiler::SPackageTableTreeView::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-973113"></a>

## UE::Insights::CookProfiler::SPackageTableTreeView::ConstructToolbar

Source/Developer/TraceInsights/Private/Insights/CookProfiler/Widgets/SPackageTableTreeView.h, строка 39 · prototype

```
TSharedPtr<SWidget> UE::Insights::CookProfiler::SPackageTableTreeView::ConstructToolbar()
```

Реализация для этой записи пока не установлена.

<a id="sym-973114"></a>

## UE::Insights::CookProfiler::SPackageTableTreeView::GetPackageTable

Source/Developer/TraceInsights/Private/Insights/CookProfiler/Widgets/SPackageTableTreeView.h, строка 41 · function

```
TSharedPtr<FPackageTable> UE::Insights::CookProfiler::SPackageTableTreeView::GetPackageTable()
```

AST · строки 41–41

```
41 Возвращает StaticCastSharedPtr<FPackageTable>(GetTable())
```

<a id="sym-973115"></a>

## UE::Insights::CookProfiler::SPackageTableTreeView::GetPackageTable

Source/Developer/TraceInsights/Private/Insights/CookProfiler/Widgets/SPackageTableTreeView.h, строка 42 · function

```
const TSharedPtr<FPackageTable> UE::Insights::CookProfiler::SPackageTableTreeView::GetPackageTable() const
```

AST · строки 42–42

```
42 Возвращает StaticCastSharedPtr<FPackageTable>(GetTable())
```

<a id="sym-973116"></a>

## UE::Insights::CookProfiler::SPackageTableTreeView::Reset

Source/Developer/TraceInsights/Private/Insights/CookProfiler/Widgets/SPackageTableTreeView.h, строка 44 · prototype

```
void UE::Insights::CookProfiler::SPackageTableTreeView::Reset()
```

[Разбор связанной реализации](symbols-0974.md#sym-973077)

<a id="sym-973117"></a>

## UE::Insights::CookProfiler::SPackageTableTreeView::Tick

Source/Developer/TraceInsights/Private/Insights/CookProfiler/Widgets/SPackageTableTreeView.h, строка 53 · prototype

```
void UE::Insights::CookProfiler::SPackageTableTreeView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0974.md#sym-973078)

Комментарий исходника

```
Ticks this widget.  Override in derived classes, but always call the parent implementation.

@param  AllottedGeometry The space allotted for this widget
@param  InCurrentTime  Current absolute real time
@param  InDeltaTime  Real time passed since last tick
```

<a id="sym-973118"></a>

## UE::Insights::CookProfiler::SPackageTableTreeView::RebuildTree

Source/Developer/TraceInsights/Private/Insights/CookProfiler/Widgets/SPackageTableTreeView.h, строка 59 · prototype

```
void UE::Insights::CookProfiler::SPackageTableTreeView::RebuildTree(bool bResync)
```

[Разбор связанной реализации](symbols-0974.md#sym-973079)

Комментарий исходника

```
Rebuilds the tree (if necessary).
@param bResync - If true, it forces a resync even if the list did not changed since last sync.
```

<a id="sym-973119"></a>

## UE::Insights::CookProfiler::SPackageTableTreeView::IsRunning

Source/Developer/TraceInsights/Private/Insights/CookProfiler/Widgets/SPackageTableTreeView.h, строка 64 · prototype

```
bool UE::Insights::CookProfiler::SPackageTableTreeView::IsRunning() const
```

[Разбор связанной реализации](symbols-0974.md#sym-973080)

<a id="sym-973120"></a>

## UE::Insights::CookProfiler::SPackageTableTreeView::GetAllOperationsDuration

Source/Developer/TraceInsights/Private/Insights/CookProfiler/Widgets/SPackageTableTreeView.h, строка 65 · prototype

```
double UE::Insights::CookProfiler::SPackageTableTreeView::GetAllOperationsDuration()
```

[Разбор связанной реализации](symbols-0974.md#sym-973081)

<a id="sym-973121"></a>

## UE::Insights::CookProfiler::SPackageTableTreeView::GetCurrentOperationName

Source/Developer/TraceInsights/Private/Insights/CookProfiler/Widgets/SPackageTableTreeView.h, строка 66 · prototype

```
FText UE::Insights::CookProfiler::SPackageTableTreeView::GetCurrentOperationName() const
```

[Разбор связанной реализации](symbols-0974.md#sym-973082)

<a id="sym-973122"></a>

## UE::Insights::CookProfiler::SPackageTableTreeView::TreeView_OnMouseButtonDoubleClick

Source/Developer/TraceInsights/Private/Insights/CookProfiler/Widgets/SPackageTableTreeView.h, строка 70 · prototype

```
void UE::Insights::CookProfiler::SPackageTableTreeView::TreeView_OnMouseButtonDoubleClick(FTableTreeNodePtr TreeNode)
```

[Разбор связанной реализации](symbols-0974.md#sym-973086)

<a id="sym-973123"></a>

## UE::Insights::CookProfiler::SPackageTableTreeView::InternalCreateGroupings

Source/Developer/TraceInsights/Private/Insights/CookProfiler/Widgets/SPackageTableTreeView.h, строка 73 · prototype

```
void UE::Insights::CookProfiler::SPackageTableTreeView::InternalCreateGroupings()
```

Реализация для этой записи пока не установлена.

<a id="sym-973124"></a>

## UE::Insights::CookProfiler::SPackageTableTreeView::ExtendMenu

Source/Developer/TraceInsights/Private/Insights/CookProfiler/Widgets/SPackageTableTreeView.h, строка 75 · prototype

```
void UE::Insights::CookProfiler::SPackageTableTreeView::ExtendMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0974.md#sym-973075)

<a id="sym-973125"></a>

## UE::Insights::CookProfiler::SPackageTableTreeView::UpdateBannerText

Source/Developer/TraceInsights/Private/Insights/CookProfiler/Widgets/SPackageTableTreeView.h, строка 77 · prototype

```
void UE::Insights::CookProfiler::SPackageTableTreeView::UpdateBannerText()
```

[Разбор связанной реализации](symbols-0974.md#sym-973108)

<a id="sym-973126"></a>

## UE::Insights::CookProfiler::SPackageTableTreeView::AddCommmands

Source/Developer/TraceInsights/Private/Insights/CookProfiler/Widgets/SPackageTableTreeView.h, строка 80 · prototype

```
void UE::Insights::CookProfiler::SPackageTableTreeView::AddCommmands()
```

[Разбор связанной реализации](symbols-0974.md#sym-973076)

<a id="sym-973127"></a>

## UE::Insights::CookProfiler::SPackageTableTreeView::InitAvailableViewPresets

Source/Developer/TraceInsights/Private/Insights/CookProfiler/Widgets/SPackageTableTreeView.h, строка 82 · prototype

```
void UE::Insights::CookProfiler::SPackageTableTreeView::InitAvailableViewPresets()
```

[Разбор связанной реализации](symbols-0974.md#sym-973087)

<a id="sym-973128"></a>

## UE::Insights::FTableImportTool::FTableImportTool

Source/Developer/TraceInsights/Private/Insights/ImportTool/TableImportTool.cpp, строка 20 · function

```
UE::Insights::FTableImportTool::FTableImportTool()
```

AST · строки 20–23

```
21 Инициализирует — : TableImporter(MakeShared<FTableImporter>(FInsightsManager::Get()->GetLogListingName()))
22 Пустое тело функции.
```

<a id="sym-973129"></a>

## UE::Insights::FTableImportTool::~FTableImportTool

Source/Developer/TraceInsights/Private/Insights/ImportTool/TableImportTool.cpp, строка 27 · function

```
UE::Insights::FTableImportTool::~FTableImportTool()
```

AST · строки 27–29

```
28 Пустое тело функции.
```

<a id="sym-973130"></a>

## UE::Insights::FTableImportTool::CreateInstance

Source/Developer/TraceInsights/Private/Insights/ImportTool/TableImportTool.cpp, строка 33 · function

```
TSharedPtr<FTableImportTool> UE::Insights::FTableImportTool::CreateInstance()
```

AST · строки 33–39

```
35 Вызывает ensure(Instance == nullptr)
36 Записывает в Instance значение MakeShared<FTableImportTool>()
38 Возвращает Instance
```

<a id="sym-973131"></a>

## UE::Insights::FTableImportTool::Get

Source/Developer/TraceInsights/Private/Insights/ImportTool/TableImportTool.cpp, строка 43 · function

```
TSharedPtr<FTableImportTool> UE::Insights::FTableImportTool::Get()
```

AST · строки 43–46

```
45 Возвращает Instance
```

<a id="sym-973132"></a>

## UE::Insights::FTableImportTool::StartImportProcess

Source/Developer/TraceInsights/Private/Insights/ImportTool/TableImportTool.cpp, строка 50 · function

```
void UE::Insights::FTableImportTool::StartImportProcess()
```

Передаёт управление TableImporter->StartImportProcess без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 50–53

```
52 Вызывает TableImporter->StartImportProcess()
```

<a id="sym-973133"></a>

## UE::Insights::FTableImportTool::ImportFile

Source/Developer/TraceInsights/Private/Insights/ImportTool/TableImportTool.cpp, строка 57 · function

```
void UE::Insights::FTableImportTool::ImportFile(const FString & Filename)
```

Передаёт управление TableImporter->ImportFile с аргументами Filename. Сам вызов записан как отдельная инструкция.

AST · строки 57–60

```
59 Вызывает TableImporter->ImportFile(Filename)
```

<a id="sym-973134"></a>

## UE::Insights::FTableImportTool::StartDiffProcess

Source/Developer/TraceInsights/Private/Insights/ImportTool/TableImportTool.cpp, строка 64 · function

```
void UE::Insights::FTableImportTool::StartDiffProcess()
```

Передаёт управление TableImporter->StartDiffProcess без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 64–67

```
66 Вызывает TableImporter->StartDiffProcess()
```

<a id="sym-973135"></a>

## UE::Insights::FTableImportTool::DiffFiles

Source/Developer/TraceInsights/Private/Insights/ImportTool/TableImportTool.cpp, строка 71 · function

```
void UE::Insights::FTableImportTool::DiffFiles(const FString & FilenameA,const FString & FilenameB)
```

Передаёт управление TableImporter->DiffFiles с аргументами FilenameA, FilenameB. Сам вызов записан как отдельная инструкция.

AST · строки 71–74

```
73 Вызывает TableImporter->DiffFiles(FilenameA, FilenameB)
```

<a id="sym-973136"></a>

## UE::Insights::FTableImportTool::OnWindowClosedEvent

Source/Developer/TraceInsights/Private/Insights/ImportTool/TableImportTool.cpp, строка 78 · function

```
void UE::Insights::FTableImportTool::OnWindowClosedEvent()
```

Передаёт управление TableImporter->CloseAllOpenTabs без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 78–81

```
80 Вызывает TableImporter->CloseAllOpenTabs()
```

<a id="sym-973137"></a>

## UE::Insights::FTableImportTool::FTableImportTool

Source/Developer/TraceInsights/Private/Insights/ImportTool/TableImportTool.h, строка 20 · prototype

```
UE::Insights::FTableImportTool::FTableImportTool()
```

[Разбор связанной реализации](symbols-0974.md#sym-973128)

<a id="sym-973138"></a>

## UE::Insights::FTableImportTool::~FTableImportTool

Source/Developer/TraceInsights/Private/Insights/ImportTool/TableImportTool.h, строка 21 · prototype

```
UE::Insights::FTableImportTool::~FTableImportTool()
```

[Разбор связанной реализации](symbols-0974.md#sym-973129)

<a id="sym-973139"></a>

## UE::Insights::FTableImportTool::CreateInstance

Source/Developer/TraceInsights/Private/Insights/ImportTool/TableImportTool.h, строка 23 · prototype

```
TSharedPtr<FTableImportTool> UE::Insights::FTableImportTool::CreateInstance()
```

[Разбор связанной реализации](symbols-0974.md#sym-973130)

<a id="sym-973140"></a>

## UE::Insights::FTableImportTool::Get

Source/Developer/TraceInsights/Private/Insights/ImportTool/TableImportTool.h, строка 24 · prototype

```
TSharedPtr<FTableImportTool> UE::Insights::FTableImportTool::Get()
```

[Разбор связанной реализации](symbols-0974.md#sym-973131)

<a id="sym-973141"></a>

## UE::Insights::FTableImportTool::Initialize

Source/Developer/TraceInsights/Private/Insights/ImportTool/TableImportTool.h, строка 27 · function

```
void UE::Insights::FTableImportTool::Initialize(IUnrealInsightsModule & InsightsModule)
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-973142"></a>

## UE::Insights::FTableImportTool::Shutdown

Source/Developer/TraceInsights/Private/Insights/ImportTool/TableImportTool.h, строка 28 · function

```
void UE::Insights::FTableImportTool::Shutdown()
```

AST · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-973143"></a>

## UE::Insights::FTableImportTool::RegisterMajorTabs

Source/Developer/TraceInsights/Private/Insights/ImportTool/TableImportTool.h, строка 29 · function

```
void UE::Insights::FTableImportTool::RegisterMajorTabs(IUnrealInsightsModule & InsightsModule)
```

AST · строки 29–29

```
29 Пустое тело функции.
```

<a id="sym-973144"></a>

## UE::Insights::FTableImportTool::UnregisterMajorTabs

Source/Developer/TraceInsights/Private/Insights/ImportTool/TableImportTool.h, строка 30 · function

```
void UE::Insights::FTableImportTool::UnregisterMajorTabs()
```

AST · строки 30–30

```
30 Пустое тело функции.
```

<a id="sym-973145"></a>

## UE::Insights::FTableImportTool::OnWindowClosedEvent

Source/Developer/TraceInsights/Private/Insights/ImportTool/TableImportTool.h, строка 31 · prototype

```
void UE::Insights::FTableImportTool::OnWindowClosedEvent()
```

[Разбор связанной реализации](symbols-0974.md#sym-973136)

<a id="sym-973146"></a>

## UE::Insights::FTableImportTool::StartImportProcess

Source/Developer/TraceInsights/Private/Insights/ImportTool/TableImportTool.h, строка 33 · prototype

```
void UE::Insights::FTableImportTool::StartImportProcess()
```

[Разбор связанной реализации](symbols-0974.md#sym-973132)

<a id="sym-973147"></a>

## UE::Insights::FTableImportTool::ImportFile

Source/Developer/TraceInsights/Private/Insights/ImportTool/TableImportTool.h, строка 34 · prototype

```
void UE::Insights::FTableImportTool::ImportFile(const FString & Filename)
```

[Разбор связанной реализации](symbols-0974.md#sym-973133)

<a id="sym-973148"></a>

## UE::Insights::FTableImportTool::StartDiffProcess

Source/Developer/TraceInsights/Private/Insights/ImportTool/TableImportTool.h, строка 36 · prototype

```
void UE::Insights::FTableImportTool::StartDiffProcess()
```

[Разбор связанной реализации](symbols-0974.md#sym-973134)

<a id="sym-973149"></a>

## UE::Insights::FTableImportTool::DiffFiles

Source/Developer/TraceInsights/Private/Insights/ImportTool/TableImportTool.h, строка 37 · prototype

```
void UE::Insights::FTableImportTool::DiffFiles(const FString & FilenameA,const FString & FilenameB)
```

[Разбор связанной реализации](symbols-0974.md#sym-973135)

<a id="sym-973150"></a>

## UE::Insights::FInsightsCommands::FInsightsCommands

Source/Developer/TraceInsights/Private/Insights/InsightsCommands.cpp, строка 25 · function

```
UE::Insights::FInsightsCommands::FInsightsCommands()
```

AST · строки 25–32

```
26 Инициализирует — : TCommands<FInsightsCommands>( TEXT("InsightsCommands"), // Context name for fast lookup NSLOCTEXT("Contexts", "InsightsCommands", "Insights"), // Localized context name for displaying NAME_None, // Parent FInsightsStyle::GetStyleSetName())
31 Пустое тело функции.
```

<a id="sym-973151"></a>

## UE::Insights::FInsightsCommands::RegisterCommands

Source/Developer/TraceInsights/Private/Insights/InsightsCommands.cpp, строка 38 · function

```
UE_DISABLE_OPTIMIZATION_SHIP void UE::Insights::FInsightsCommands::RegisterCommands()
```

AST · строки 38–57

```
40 Вызывает UI_COMMAND(LoadTraceFile, "Load...", "Loads profiler data from a trace file.", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control, EKeys::L))
46 Вызывает UI_COMMAND(ToggleDebugInfo, "Debug", "Toggles the display of debug info.", EUserInterfaceActionType::ToggleButton, FInputChord(EModifierKey::Control, EKeys::D))
52 Вызывает UI_COMMAND(OpenSettings, "Settings", "Opens the Unreal Insights settings.", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control, EKeys::O))
```

<a id="sym-973152"></a>

## UE::Insights::INSIGHTS_IMPLEMENT_TOGGLE_COMMAND

Source/Developer/TraceInsights/Private/Insights/InsightsCommands.cpp, строка 64 · function

```
UE_ENABLE_OPTIMIZATION_SHIP UE::Insights::INSIGHTS_IMPLEMENT_TOGGLE_COMMAND(FInsightsActionManager,This,ToggleDebugInfo,IsDebugInfoEnabled,SetDebugInfo)
```

Границы Ctags · строки 64–77

```
72 Объявляет — FUIAction UIAction;
73 Записывает в UIAction.ExecuteAction значение FExecuteAction::CreateRaw(this, &FInsightsActionManager::LoadTraceFile_Execute)
74 Записывает в UIAction.CanExecuteAction значение FCanExecuteAction::CreateRaw(this, &FInsightsActionManager::LoadTraceFile_CanExecute)
76 Вызывает This->CommandList->MapAction(This->GetCommands().LoadTraceFile, UIAction)
```

<a id="sym-973153"></a>

## UE::Insights::FInsightsActionManager::LoadTraceFile_Execute

Source/Developer/TraceInsights/Private/Insights/InsightsCommands.cpp, строка 81 · function

```
void UE::Insights::FInsightsActionManager::LoadTraceFile_Execute()
```

AST · строки 81–114

```
84 Объявляет — const FString ProfilingDirectory(This->GetStoreDir());
86 Объявляет — TArray<FString> OutFiles;
88 Объявляет — bool bOpened = false;
90 Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
91 Если (DesktopPlatform != nullptr)
93   Вызывает FSlateApplication::Get().CloseToolTip()
95   Записывает в bOpened значение DesktopPlatform->OpenFileDialog ( FSlateApplication::Get().FindBestParentWindowHandleForDialogs(nullptr), LOCTEXT("LoadTrace_FileDesc", "Open trace file...").ToString(), ProfilingDirectory, TEXT(""), LOCTEXT("LoadTrace_FileFilter", "Trace files (*.utrace)|*.utrace|All files (*.*)|*.*").ToString(), EFileDialogFlags::None, OutFiles )
107 Если (bOpened == true)
109   Если (OutFiles.Num() == 1)
111     Вызывает This->LoadTraceFile(OutFiles[0])
```

<a id="sym-973154"></a>

## UE::Insights::FInsightsActionManager::LoadTraceFile_CanExecute

Source/Developer/TraceInsights/Private/Insights/InsightsCommands.cpp, строка 118 · function

```
bool UE::Insights::FInsightsActionManager::LoadTraceFile_CanExecute() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 118–121

```
120 Возвращает true
```

<a id="sym-973155"></a>

## UE::Insights::FInsightsActionManager::Map_OpenSettings

Source/Developer/TraceInsights/Private/Insights/InsightsCommands.cpp, строка 127 · function

```
void UE::Insights::FInsightsActionManager::Map_OpenSettings()
```

AST · строки 127–134

```
129 Объявляет — FUIAction UIAction;
130 Записывает в UIAction.ExecuteAction значение FExecuteAction::CreateRaw(this, &FInsightsActionManager::OpenSettings_Execute)
131 Записывает в UIAction.CanExecuteAction значение FCanExecuteAction::CreateRaw(this, &FInsightsActionManager::OpenSettings_CanExecute)
133 Вызывает This->CommandList->MapAction(This->GetCommands().OpenSettings, UIAction)
```

<a id="sym-973156"></a>

## UE::Insights::FInsightsActionManager::OpenSettings_Execute

Source/Developer/TraceInsights/Private/Insights/InsightsCommands.cpp, строка 138 · function

```
void UE::Insights::FInsightsActionManager::OpenSettings_Execute()
```

Передаёт управление This->OpenSettings без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 138–141

```
140 Вызывает This->OpenSettings()
```

<a id="sym-973157"></a>

## UE::Insights::FInsightsActionManager::OpenSettings_CanExecute

Source/Developer/TraceInsights/Private/Insights/InsightsCommands.cpp, строка 145 · function

```
bool UE::Insights::FInsightsActionManager::OpenSettings_CanExecute() const
```

AST · строки 145–148

```
147 Возвращает !This->Settings.IsEditing()
```

<a id="sym-973158"></a>

## UE::Insights::FInsightsCommands::FInsightsCommands

Source/Developer/TraceInsights/Private/Insights/InsightsCommands.h, строка 26 · prototype

```
UE::Insights::FInsightsCommands::FInsightsCommands()
```

[Разбор связанной реализации](symbols-0974.md#sym-973150)

Комментарий исходника

```
Default constructor.
```

<a id="sym-973159"></a>

## UE::Insights::FInsightsCommands::RegisterCommands

Source/Developer/TraceInsights/Private/Insights/InsightsCommands.h, строка 29 · prototype

```
void UE::Insights::FInsightsCommands::RegisterCommands()
```

Комментарий исходника

```
Initialize commands.
```

<a id="sym-973160"></a>

## UE::Insights::FInsightsActionManager::FInsightsActionManager

Source/Developer/TraceInsights/Private/Insights/InsightsCommands.h, строка 53 · function

```
UE::Insights::FInsightsActionManager::FInsightsActionManager(class FInsightsManager * Instance)
```

AST · строки 53–55

```
54 Инициализирует — : This(Instance)
55 Пустое тело функции.
```

<a id="sym-973161"></a>

## UE::Insights::FInsightsActionManager::Map_LoadTraceFile

Source/Developer/TraceInsights/Private/Insights/InsightsCommands.h, строка 66 · prototype

```
void UE::Insights::FInsightsActionManager::Map_LoadTraceFile()
```

Реализация для этой записи пока не установлена.

<a id="sym-973162"></a>

## UE::Insights::FInsightsActionManager::LoadTraceFile_Execute

Source/Developer/TraceInsights/Private/Insights/InsightsCommands.h, строка 68 · prototype

```
void UE::Insights::FInsightsActionManager::LoadTraceFile_Execute()
```

[Разбор связанной реализации](symbols-0974.md#sym-973153)

<a id="sym-973163"></a>

## UE::Insights::FInsightsActionManager::LoadTraceFile_CanExecute

Source/Developer/TraceInsights/Private/Insights/InsightsCommands.h, строка 69 · prototype

```
bool UE::Insights::FInsightsActionManager::LoadTraceFile_CanExecute() const
```

[Разбор связанной реализации](symbols-0974.md#sym-973154)

<a id="sym-973164"></a>

## UE::Insights::FInsightsActionManager::Map_OpenSettings

Source/Developer/TraceInsights/Private/Insights/InsightsCommands.h, строка 75 · prototype

```
void UE::Insights::FInsightsActionManager::Map_OpenSettings()
```

[Разбор связанной реализации](symbols-0974.md#sym-973155)

<a id="sym-973165"></a>

## UE::Insights::FInsightsActionManager::OpenSettings_Execute

Source/Developer/TraceInsights/Private/Insights/InsightsCommands.h, строка 77 · prototype

```
void UE::Insights::FInsightsActionManager::OpenSettings_Execute()
```

[Разбор связанной реализации](symbols-0974.md#sym-973156)

<a id="sym-973166"></a>

## UE::Insights::FInsightsActionManager::OpenSettings_CanExecute

Source/Developer/TraceInsights/Private/Insights/InsightsCommands.h, строка 78 · prototype

```
bool UE::Insights::FInsightsActionManager::OpenSettings_CanExecute() const
```

[Разбор связанной реализации](symbols-0974.md#sym-973157)

<a id="sym-973167"></a>

## UE::Insights::FInsightsManager::Get

Source/Developer/TraceInsights/Private/Insights/InsightsManager.cpp, строка 74 · function

```
TSharedPtr<FInsightsManager> UE::Insights::FInsightsManager::Get()
```

AST · строки 74–77

```
76 Возвращает FInsightsManager::Instance
```

<a id="sym-973168"></a>

## UE::Insights::FInsightsManager::CreateInstance

Source/Developer/TraceInsights/Private/Insights/InsightsManager.cpp, строка 81 · function

```
TSharedPtr<FInsightsManager> UE::Insights::FInsightsManager::CreateInstance(TSharedRef<TraceServices::IAnalysisService> TraceAnalysisService,TSharedRef<TraceServices::IModuleService> TraceModuleService)
```

AST · строки 81–93

```
84 Вызывает ensure(!FInsightsManager::Instance.IsValid())
85 Если (FInsightsManager::Instance.IsValid())
87   Вызывает FInsightsManager::Instance.Reset()
90 Записывает в FInsightsManager::Instance значение MakeShared<FInsightsManager>(TraceAnalysisService, TraceModuleService)
92 Возвращает FInsightsManager::Instance
```

<a id="sym-973169"></a>

## UE::Insights::FInsightsManager::FInsightsManager

Source/Developer/TraceInsights/Private/Insights/InsightsManager.cpp, строка 97 · function

```
UE::Insights::FInsightsManager::FInsightsManager(TSharedRef<TraceServices::IAnalysisService> InTraceAnalysisService,TSharedRef<TraceServices::IModuleService> InTraceModuleService)
```

AST · строки 97–107

```
99 Инициализирует — : LogListingName(TEXT("UnrealInsights")) , AnalysisLogListingName(TEXT("TraceAnalysis")) , AnalysisService(InTraceAnalysisService) , ModuleService(InTraceModuleService) , CommandList(new FUICommandList()) , ActionManager(this) , SourceFilePathHelper(MakeShared<FSourceFilePathHelper>())
106 Пустое тело функции.
```

<a id="sym-973170"></a>

## UE::Insights::FInsightsManager::Initialize

Source/Developer/TraceInsights/Private/Insights/InsightsManager.cpp, строка 111 · function

```
void UE::Insights::FInsightsManager::Initialize(IUnrealInsightsModule & InsightsModule)
```

AST · строки 111–135

```
113 Вызывает ensure(!bIsInitialized)
114 Если (bIsInitialized)
116   Завершает вызов без значения
118 Записывает в bIsInitialized значение true
120 Записывает в InsightsMenuBuilder значение MakeShared<FInsightsMenuBuilder>()
122 Объявляет — FMessageLogModule& MessageLogModule = FModuleManager::LoadModuleChecked<FMessageLogModule>("MessageLog");
123 Вызывает MessageLogModule.RegisterLogListing(GetLogListingName(), LOCTEXT("UnrealInsights", "Unreal Insights"))
124 Вызывает MessageLogModule.RegisterLogListing(AnalysisLogListingName, LOCTEXT("TraceAnalysis", "Trace Analysis"))
125 Вызывает MessageLogModule.EnableMessageLogDisplay(true)
127 Вызывает RegisterTraceControlTab()
130 Записывает в OnTick значение FTickerDelegate::CreateSP(this, &FInsightsManager::Tick)
131 Записывает в OnTickHandle значение FTSTicker::GetCoreTicker().AddTicker(OnTick, 0.0f)
133 Вызывает FInsightsCommands::Register()
134 Вызывает BindCommands()
```

<a id="sym-973171"></a>

## UE::Insights::FInsightsManager::Shutdown

Source/Developer/TraceInsights/Private/Insights/InsightsManager.cpp, строка 139 · function

```
void UE::Insights::FInsightsManager::Shutdown()
```

AST · строки 139–165

```
141 Если (!bIsInitialized)
143   Завершает вызов без значения
145 Записывает в bIsInitialized значение false
147 Вызывает ResetSession(false)
149 Вызывает FInsightsCommands::Unregister()
152 Вызывает FTSTicker::RemoveTicker(OnTickHandle)
155 Если (FModuleManager::Get().IsModuleLoaded("MessageLog"))
157   Объявляет — FMessageLogModule& MessageLogModule = FModuleManager::LoadModuleChecked<FMessageLogModule>("MessageLog");
158   Если (MessageLogModule.IsRegisteredLogListing(GetLogListingName()))
160     Вызывает MessageLogModule.UnregisterLogListing(GetLogListingName())
164 Вызывает FInsightsManager::Instance.Reset()
```

<a id="sym-973172"></a>

## UE::Insights::FInsightsManager::~FInsightsManager

Source/Developer/TraceInsights/Private/Insights/InsightsManager.cpp, строка 169 · function

```
UE::Insights::FInsightsManager::~FInsightsManager()
```

Передаёт управление ensure с аргументами !bIsInitialized. Сам вызов записан как отдельная инструкция.

AST · строки 169–172

```
171 Вызывает ensure(!bIsInitialized)
```

<a id="sym-973173"></a>

## UE::Insights::FInsightsManager::BindCommands

Source/Developer/TraceInsights/Private/Insights/InsightsManager.cpp, строка 176 · function

```
void UE::Insights::FInsightsManager::BindCommands()
```

AST · строки 176–181

```
178 Вызывает ActionManager.Map_LoadTraceFile()
179 Вызывает ActionManager.Map_ToggleDebugInfo()
180 Вызывает ActionManager.Map_OpenSettings()
```

<a id="sym-973174"></a>

## UE::Insights::FInsightsManager::RegisterMajorTabs

Source/Developer/TraceInsights/Private/Insights/InsightsManager.cpp, строка 185 · function

```
void UE::Insights::FInsightsManager::RegisterMajorTabs(IUnrealInsightsModule & InsightsModule)
```

AST · строки 185–205

```
187 Объявляет — const FInsightsMajorTabConfig& SessionInfoConfig = InsightsModule.FindMajorTabConfig(FInsightsManagerTabs::SessionInfoTabId);
188 Если (SessionInfoConfig.bIsAvailable)
191   Объявляет — FTabSpawnerEntry& TabSpawnerEntry = FGlobalTabmanager::Get()->RegisterNomadTabSpawner(FInsightsManagerTabs::SessionInfoTabId, FOnSpawnTab::CreateRaw(this, &FInsightsManager::SpawnSessionInfoTab)) .SetDisplayName(SessionInfoConfig.TabLabel.IsSet() ? SessionInfoConfig.TabLabel.GetValue() : LOCTEXT("SessionInfoTabTitle", "Session")) .SetTooltipText(SessionInfoConfig.TabTooltip.IsSet() ? SessionInfoConfig.TabTooltip.GetValue() : LOCTEXT("SessionInfoTooltipText", "Open the Session tab.")) .SetIcon(SessionInfoConfig.TabIcon.IsSet() ? SessionInfoConfig.TabIcon.GetValue() : FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.SessionInfo"));
197   Объявляет — TSharedRef<FWorkspaceItem> Group = SessionInfoConfig.WorkspaceGroup.IsValid() ? SessionInfoConfig.WorkspaceGroup.ToSharedRef() : GetInsightsMenuBuilder()->GetInsightsToolsGroup();
198   Вызывает TabSpawnerEntry.SetGroup(Group)
201 Ветка препроцессора — #if !WITH_EDITOR
202   Объявляет — FMessageLogModule& MessageLogModule = FModuleManager::LoadModuleChecked<FMessageLogModule>("MessageLog");
203   Вызывает MessageLogModule.RegisterMessageLogSpawner(GetInsightsMenuBuilder()->GetWindowsGroup())
```

<a id="sym-973175"></a>

## UE::Insights::FInsightsManager::UnregisterMajorTabs

Source/Developer/TraceInsights/Private/Insights/InsightsManager.cpp, строка 209 · function

```
void UE::Insights::FInsightsManager::UnregisterMajorTabs()
```

AST · строки 209–212

```
211 Вызывает FGlobalTabmanager::Get()->UnregisterNomadTabSpawner(FInsightsManagerTabs::SessionInfoTabId)
```

<a id="sym-973176"></a>

## UE::Insights::FInsightsManager::SpawnSessionInfoTab

Source/Developer/TraceInsights/Private/Insights/InsightsManager.cpp, строка 216 · function

```
TSharedRef<SDockTab> UE::Insights::FInsightsManager::SpawnSessionInfoTab(const FSpawnTabArgs & Args)
```

AST · строки 216–236

```
218 Объявляет — const TSharedRef<SDockTab> DockTab = SNew(SDockTab) .TabRole(ETabRole::NomadTab);
221 Вызывает DockTab->SetOnTabClosed(SDockTab::FOnTabClosedCallback::CreateRaw(this, &FInsightsManager::OnSessionInfoTabClosed))
224 Объявляет — TSharedRef<SSessionInfoWindow> Window = SNew(SSessionInfoWindow, DockTab, Args.GetOwnerWindow());
225 Вызывает DockTab->SetContent(Window)
227 Вызывает AssignSessionInfoWindow(Window)
229 Если (!bIsMainTabSet)
231   Вызывает FGlobalTabmanager::Get()->SetMainTab(DockTab)
232   Записывает в bIsMainTabSet значение true
235 Возвращает DockTab
```

<a id="sym-973177"></a>

## UE::Insights::FInsightsManager::OnSessionInfoTabClosed

Source/Developer/TraceInsights/Private/Insights/InsightsManager.cpp, строка 240 · function

```
void UE::Insights::FInsightsManager::OnSessionInfoTabClosed(TSharedRef<SDockTab> TabBeingClosed)
```

AST · строки 240–246

```
242 Вызывает RemoveSessionInfoWindow()
245 Вызывает TabBeingClosed->SetOnTabClosed(SDockTab::FOnTabClosedCallback())
```

<a id="sym-973178"></a>

## UE::Insights::FInsightsManager::GetSession

Source/Developer/TraceInsights/Private/Insights/InsightsManager.cpp, строка 250 · function

```
TSharedPtr<const TraceServices::IAnalysisSession> UE::Insights::FInsightsManager::GetSession() const
```

AST · строки 250–253

```
252 Возвращает Session
```

<a id="sym-973179"></a>

## UE::Insights::FInsightsManager::GetCommandList

Source/Developer/TraceInsights/Private/Insights/InsightsManager.cpp, строка 257 · function

```
const TSharedRef<FUICommandList> UE::Insights::FInsightsManager::GetCommandList() const
```

AST · строки 257–260

```
259 Возвращает CommandList
```

<a id="sym-973180"></a>

## UE::Insights::FInsightsManager::GetCommands

Source/Developer/TraceInsights/Private/Insights/InsightsManager.cpp, строка 264 · function

```
const FInsightsCommands & UE::Insights::FInsightsManager::GetCommands()
```

Возвращает результат FInsightsCommands::Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 264–267

```
266 Возвращает FInsightsCommands::Get()
```

<a id="sym-973181"></a>

## UE::Insights::FInsightsManager::GetActionManager

Source/Developer/TraceInsights/Private/Insights/InsightsManager.cpp, строка 271 · function

```
FInsightsActionManager & UE::Insights::FInsightsManager::GetActionManager()
```

Границы Ctags · строки 271–274

```
273 Возвращает FInsightsManager::Instance->ActionManager
```

<a id="sym-973182"></a>

## UE::Insights::FInsightsManager::GetSettings

Source/Developer/TraceInsights/Private/Insights/InsightsManager.cpp, строка 278 · function

```
FInsightsSettings & UE::Insights::FInsightsManager::GetSettings()
```

Границы Ctags · строки 278–281

```
280 Возвращает FInsightsManager::Instance->Settings
```

<a id="sym-973183"></a>

## UE::Insights::FInsightsManager::Tick

Source/Developer/TraceInsights/Private/Insights/InsightsManager.cpp, строка 285 · function

```
bool UE::Insights::FInsightsManager::Tick(float DeltaTime)
```

AST · строки 285–344

```
287 Если (RetryLoadLastLiveSessionTimer > 0.0f)
289   Вызывает LoadLastLiveSession(0.0f)
290   Если (Session)
292     Записывает в RetryLoadLastLiveSessionTimer значение 0.0f
294   Иначе
296     Обновляет RetryLoadLastLiveSessionTimer операцией -= с DeltaTime
300 Вызывает AutoLoadLiveSession()
302 Вызывает UpdateSessionDuration()
304 Вызывает PollAnalysisInfo()
306 Если (!bIsSessionInfoSet && Session.IsValid())
309   Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*Session.Get());
310   Объявляет — const TraceServices::IDiagnosticsProvider* DiagnosticsProvider = TraceServices::ReadDiagnosticsProvider(*Session.Get());
311   Если (DiagnosticsProvider && DiagnosticsProvider->IsSessionInfoAvailable())
313     Записывает в bIsSessionInfoSet значение true
314     Вызывает SourceFilePathHelper->InitVFSMapping(DiagnosticsProvider->GetSessionInfo().VFSPaths)
315     Записывает в InstanceId значение DiagnosticsProvider->GetSessionInfo().InstanceId
317     Ветка препроцессора — #if !WITH_EDITOR
318       Объявляет — TSharedPtr<SWidget> TraceControlPtr = TraceControl.Pin();
319       Если (TraceControlPtr.IsValid())
321         Вызывает FModuleManager::LoadModuleChecked<UE::TraceTools::ITraceToolsModule>("TraceTools").SetTraceControlWidgetInstanceId(TraceControlPtr.ToSharedRef(), InstanceId)
327   Ветка препроцессора — #if !WITH_EDITOR
328     Если (bIsSessionInfoSet)
330       Вызывает UpdateAppTitle()
335 Ветка препроцессора — #if !WITH_EDITOR
336   Объявляет — ISourceCodeAccessModule& SourceCodeAccessModule = FModuleManager::LoadModuleChecked<ISourceCodeAccessModule>("SourceCodeAccess");
337   Объявляет — ISourceCodeAccessor& SourceCodeAccessor = SourceCodeAccessModule.GetAccessor();
338   Вызывает SourceCodeAccessor.Tick(DeltaTime)
340   Вызывает CheckMemoryUsage()
343 Возвращает true
```

<a id="sym-973184"></a>

## UE::Insights::FInsightsManager::UpdateSessionDuration

Source/Developer/TraceInsights/Private/Insights/InsightsManager.cpp, строка 348 · function

```
void UE::Insights::FInsightsManager::UpdateSessionDuration()
```

AST · строки 348–409

```
350 Объявляет — using namespace UE::Insights;
352 Если (Session.IsValid())
354   Если (!bIsAnalysisComplete)
356     Вызывает AnalysisStopwatch.Update()
357     Записывает в AnalysisDuration значение AnalysisStopwatch.GetAccumulatedTime()
358     Записывает в AnalysisSpeedFactor значение SessionDuration / AnalysisDuration
361   Объявляет — bool bLocalIsAnalysisComplete = false;
362   Объявляет — double LocalSessionDuration = 0.0;
364   Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*Session.Get());
365   Записывает в bLocalIsAnalysisComplete значение Session->IsAnalysisComplete()
366   Записывает в LocalSessionDuration значение Session->GetDurationSeconds()
369   Если (LocalSessionDuration != SessionDuration)
371     Записывает в SessionDuration значение LocalSessionDuration
372     Записывает в AnalysisSpeedFactor значение SessionDuration / AnalysisDuration
373     Если (bIsAnalysisComplete)
375       Вызывает UE_LOGF(TraceInsights, Warning, "The session duration was updated (%ls) after the analysis has been completed.", *FormatTimeAuto(GetSessionDuration(), 2))
380   Если (bLocalIsAnalysisComplete && !bIsAnalysisComplete)
382     Записывает в bIsAnalysisComplete значение true
383     Вызывает AnalysisStopwatch.Update()
384     Записывает в AnalysisDuration значение AnalysisStopwatch.GetAccumulatedTime()
385     Записывает в AnalysisSpeedFactor значение SessionDuration / AnalysisDuration
386     Вызывает SessionAnalysisCompletedEvent.Broadcast()
388     Вызывает UE_LOGF(TraceInsights, Log, "Analysis has completed in %ls (%.1fX speed; session duration: %ls).", *FormatTimeAuto(AnalysisDuration, 2), AnalysisSpeedFactor, *FormatTimeAuto(SessionDuration, 2))
393     Вызывает OnSessionAnalysisCompleted()
396   Если (bIsAnalysisComplete && !bIsSymbolResolvingComplete)
398     Объявляет — const TraceServices::IModuleProvider* ModuleProvider = ReadModuleProvider(*Session.Get());
399     Если (ModuleProvider)
401       Если (ModuleProvider->HasFinishedResolving())
403         Записывает в bIsSymbolResolvingComplete значение true
404         Вызывает OnSessionSymbolResolverCompleted()
```

<a id="sym-973185"></a>

## UE::Insights::FInsightsManager::CheckMemoryUsage

Source/Developer/TraceInsights/Private/Insights/InsightsManager.cpp, строка 413 · function

```
void UE::Insights::FInsightsManager::CheckMemoryUsage()
```

AST · строки 413–460

```
415 Если (Session.IsValid())
417   Объявляет — constexpr double MemUsageLimitPercent = 80.0;
418   Объявляет — constexpr double MemUsageLimitHysteresisPercent = 50.0;
420   Объявляет — const uint64 Time = FPlatformTime::Cycles64();
421   Объявляет — const double DurationSeconds = static_cast<double>(Time - MemUsageLimitLastTimestamp) * FPlatformTime::GetSecondsPerCycle64();
422   Если (DurationSeconds > 1.0)
424     Записывает в MemUsageLimitLastTimestamp значение Time
426     Объявляет — FPlatformMemoryStats Stats = FPlatformMemory::GetStats();
428     Объявляет — constexpr double GiB = 1024.0 * 1024.0 * 1024.0;
429     Объявляет — const double UsedGiB = (double)(Stats.TotalPhysical - Stats.AvailablePhysical) / GiB;
430     Объявляет — const double TotalGiB = (double)(Stats.TotalPhysical) / GiB;
431     Объявляет — const double UsedPercent = (UsedGiB * 100.0) / TotalGiB;
433     Если (!bMemUsageLimitHysteresis)
435       Если (UsedPercent >= MemUsageLimitPercent)
437         Записывает в bMemUsageLimitHysteresis значение true
439         Объявляет — const FText MessageBoxTextFmt = LOCTEXT("MemUsageWarning_TextFmt", "High System Memory Usage Detected: {0} / {1} GiB ({2}%)!\nUnreal Insights might need more memory!");
440         Объявляет — const FText MessageBoxText = FText::Format(MessageBoxTextFmt, FText::AsNumber((uint32)(UsedGiB + 0.5)), FText::AsNumber((uint32)(TotalGiB + 0.5)), FText::AsNumber((uint32)(UsedPercent + 0.5)));
445         Объявляет — FMessageLog ReportMessageLog(GetLogListingName());
446         Объявляет — TSharedRef<FTokenizedMessage> Message = FTokenizedMessage::Create(EMessageSeverity::Warning, MessageBoxText);
447         Вызывает ReportMessageLog.AddMessage(Message)
448         Вызывает ReportMessageLog.Notify()
451     Иначе
453       Если (UsedPercent <= MemUsageLimitHysteresisPercent)
455         Записывает в bMemUsageLimitHysteresis значение false
```

<a id="sym-973186"></a>

## UE::Insights::FInsightsManager::ResetSession

Source/Developer/TraceInsights/Private/Insights/InsightsManager.cpp, строка 464 · function

```
void UE::Insights::FInsightsManager::ResetSession(bool bNotify)
```

AST · строки 464–489

```
466 Если (Session.IsValid())
468   Вызывает Session->Stop(true)
469   Вызывает Session.Reset()
471   Записывает в CurrentTraceStreamType значение ETraceStreamType::Unknown
472   Вызывает CurrentTraceName.Reset()
473   Записывает в CurrentTraceId значение 0
474   Записывает в CurrentDirectTracePort значение 0
476   Если (bNotify)
478     Вызывает OnSessionChanged()
482 Записывает в bIsSessionInfoSet значение false
483 Записывает в bIsAnalysisComplete значение false
484 Записывает в bIsSymbolResolvingComplete значение false
485 Записывает в SessionDuration значение 0.0
486 Вызывает AnalysisStopwatch.Restart()
487 Записывает в AnalysisDuration значение 0.0
488 Записывает в AnalysisSpeedFactor значение 0.0
```

<a id="sym-973187"></a>

## UE::Insights::FInsightsManager::PollAnalysisInfo

Source/Developer/TraceInsights/Private/Insights/InsightsManager.cpp, строка 493 · function

```
void UE::Insights::FInsightsManager::PollAnalysisInfo()
```

AST · строки 493–515

```
495 Если (Session.IsValid())
497   Если (Session->GetNumPendingMessages())
499     Объявляет — TSharedPtr<TraceServices::IAnalysisSession> EditableSession = ConstCastSharedPtr<TraceServices::IAnalysisSession>(Session);
500     Объявляет — TraceServices::FAnalysisSessionEditScope SessionEditScope(*EditableSession.Get());
501     Объявляет — const auto Messages = EditableSession->DrainPendingMessages();
503     Объявляет — FMessageLog ReportMessageLog(AnalysisLogListingName);
504     Перебор — for (const auto& Message : Messages)
506       Объявляет — TSharedRef<FTokenizedMessage> LogMessage = FTokenizedMessage::Create(Message.Severity, FText::FromString(Message.Message));
507       Вызывает ReportMessageLog.AddMessage(LogMessage)
508       Если (Message.Severity == EMessageSeverity::Error)
510         Вызывает ReportMessageLog.Notify()
```

<a id="sym-973188"></a>

## UE::Insights::FInsightsManager::OnSessionChanged

Source/Developer/TraceInsights/Private/Insights/InsightsManager.cpp, строка 519 · function

```
void UE::Insights::FInsightsManager::OnSessionChanged()
```

AST · строки 519–527

```
521 Если (Session.IsValid())
523   Вызывает FMessageLog(AnalysisLogListingName).NewPage(FText::FromString(Session->GetName()))
526 Вызывает SessionChangedEvent.Broadcast()
```

<a id="sym-973189"></a>

## UE::Insights::FInsightsManager::SpawnAndActivateTabs

Source/Developer/TraceInsights/Private/Insights/InsightsManager.cpp, строка 531 · function

```
void UE::Insights::FInsightsManager::SpawnAndActivateTabs()
```

AST · строки 531–567

```
534 Если (FGlobalTabmanager::Get()->HasTabSpawner(FInsightsManagerTabs::SessionInfoTabId))
536   Вызывает FGlobalTabmanager::Get()->TryInvokeTab(FInsightsManagerTabs::SessionInfoTabId)
540 Если (FGlobalTabmanager::Get()->HasTabSpawner(FInsightsManagerTabs::TimingProfilerTabId))
542   Вызывает FGlobalTabmanager::Get()->TryInvokeTab(FInsightsManagerTabs::TimingProfilerTabId)
546 Если (FGlobalTabmanager::Get()->HasTabSpawner(FInsightsManagerTabs::LoadingProfilerTabId))
548   Вызывает FGlobalTabmanager::Get()->TryInvokeTab(FInsightsManagerTabs::LoadingProfilerTabId)
554 Объявляет — FName TabId = FInsightsManagerTabs::NetworkingProfilerTabId;
556 Если (FGlobalTabmanager::Get()->HasTabSpawner(TabId))
558   Объявляет — TSharedPtr<SDockTab> NetworkingProfilerTab;
559   Цикл с условием — while ((NetworkingProfilerTab = FGlobalTabmanager::Get()->FindExistingLiveTab(TabId)).IsValid())
561     Вызывает NetworkingProfilerTab->RequestCloseTab()
566 Вызывает ActivateTimingInsightsTab()
```

<a id="sym-973190"></a>

## UE::Insights::FInsightsManager::ActivateTimingInsightsTab

Source/Developer/TraceInsights/Private/Insights/InsightsManager.cpp, строка 571 · function

```
void UE::Insights::FInsightsManager::ActivateTimingInsightsTab()
```

AST · строки 571–575

```
574 Вызывает TimingProfiler::FTimingProfilerManager::Get()->ActivateMajorTab()
```

<a id="sym-973191"></a>

## UE::Insights::FInsightsManager::ShowOpenTraceFileDialog

Source/Developer/TraceInsights/Private/Insights/InsightsManager.cpp, строка 579 · function

```
bool UE::Insights::FInsightsManager::ShowOpenTraceFileDialog(FString & OutTraceFile) const
```

AST · строки 579–611

```
581 Объявляет — static FString DefaultDirectory(FPaths::ConvertRelativePathToFull(GetStoreDir()));
583 Объявляет — TArray<FString> OutFiles;
584 Объявляет — bool bOpened = false;
586 Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
587 Если (DesktopPlatform != nullptr)
589   Вызывает FSlateApplication::Get().CloseToolTip()
591   Записывает в bOpened значение DesktopPlatform->OpenFileDialog ( FSlateApplication::Get().FindBestParentWindowHandleForDialogs(nullptr), LOCTEXT("LoadTrace_FileDesc", "Open trace file...").ToString(), DefaultDirectory, TEXT(""), LOCTEXT("LoadTrace_FileFilter", "Trace files (*.utrace)|*.utrace|All files (*.*)|*.*").ToString(), EFileDialogFlags::None, OutFiles )
603 Если (bOpened == true && OutFiles.Num() == 1)
605   Записывает в OutTraceFile значение OutFiles[0]
606   Записывает в DefaultDirectory значение FPaths::GetPath(OutTraceFile)
607   Возвращает true
610 Возвращает false
```

<a id="sym-973192"></a>

## UE::Insights::FInsightsManager::OpenTraceFile

Source/Developer/TraceInsights/Private/Insights/InsightsManager.cpp, строка 615 · function

```
void UE::Insights::FInsightsManager::OpenTraceFile() const
```

AST · строки 615–622

```
617 Объявляет — FString TraceFile;
618 Если (ShowOpenTraceFileDialog(TraceFile))
620   Вызывает OpenTraceFile(TraceFile)
```

<a id="sym-973193"></a>

## UE::Insights::FInsightsManager::OpenTraceFile

Source/Developer/TraceInsights/Private/Insights/InsightsManager.cpp, строка 626 · function

```
void UE::Insights::FInsightsManager::OpenTraceFile(const FString & InTraceFile) const
```

AST · строки 626–630

```
628 Объявляет — FString CmdLine = TEXT("-OpenTraceFile=\"") + InTraceFile + TEXT("\"");
629 Вызывает FMiscUtils::OpenUnrealInsights(*CmdLine)
```

<a id="sym-973194"></a>

## UE::Insights::FInsightsManager::AutoLoadLiveSession

Source/Developer/TraceInsights/Private/Insights/InsightsManager.cpp, строка 634 · function

```
void UE::Insights::FInsightsManager::AutoLoadLiveSession()
```

AST · строки 634–671

```
636 Если (!bIsAutoLoadLiveSessionEnabled)
638   Завершает вызов без значения
641 Объявляет — UE::Trace::FStoreClient* StoreClient = TraceStoreConnection.GetStoreClient();
642 Если (!StoreClient)
644   Завершает вызов без значения
647 Объявляет — uint32 AutoLoadTraceId = 0;
649 Объявляет — FScopeLock _(&TraceStoreConnection.GetStoreClientCriticalSection());
650 Объявляет — const uint32 SessionCount = StoreClient->GetSessionCount();
651 Цикл — for (uint32 SessionIndex = 0; SessionIndex < SessionCount; ++SessionIndex)
653   Объявляет — const UE::Trace::FStoreClient::FSessionInfo* SessionInfo = StoreClient->GetSessionInfo(SessionIndex);
654   Если (SessionInfo)
656     Объявляет — const uint32 TraceId = SessionInfo->GetTraceId();
657     Если (TraceId != CurrentTraceId && !AutoLoadedTraceIds.Contains(TraceId))
659       Записывает в AutoLoadTraceId значение TraceId
660       Выходит из ближайшего цикла или switch — break;
666 Если (AutoLoadTraceId != 0)
668   Вызывает AutoLoadedTraceIds.Add(AutoLoadTraceId)
669   Вызывает LoadTrace(AutoLoadTraceId)
```

<a id="sym-973195"></a>

## UE::Insights::FInsightsManager::LoadLastLiveSession

Source/Developer/TraceInsights/Private/Insights/InsightsManager.cpp, строка 675 · function

```
void UE::Insights::FInsightsManager::LoadLastLiveSession(float InRetryTime)
```

AST · строки 675–708

```
677 Вызывает ResetSession()
679 Объявляет — UE::Trace::FStoreClient* StoreClient = TraceStoreConnection.GetStoreClient();
680 Если (!StoreClient)
682   Завершает вызов без значения
685 Объявляет — uint32 LastLiveSessionTraceId = 0;
687 Объявляет — FScopeLock _(&TraceStoreConnection.GetStoreClientCriticalSection());
688 Объявляет — const uint32 SessionCount = StoreClient->GetSessionCount();
689 Если (SessionCount != 0)
691   Объявляет — const UE::Trace::FStoreClient::FSessionInfo* SessionInfo = StoreClient->GetSessionInfo(SessionCount - 1);
692   Если (SessionInfo)
694     Записывает в LastLiveSessionTraceId значение SessionInfo->GetTraceId()
699 Если (LastLiveSessionTraceId)
701   Вызывает LoadTrace(LastLiveSessionTraceId)
704 Если (Session == nullptr && InRetryTime > 0)
706   Записывает в RetryLoadLastLiveSessionTimer значение InRetryTime
```

<a id="sym-973196"></a>

## UE::Insights::FInsightsManager::LoadTrace

Source/Developer/TraceInsights/Private/Insights/InsightsManager.cpp, строка 712 · function

```
void UE::Insights::FInsightsManager::LoadTrace(uint32 InTraceId)
```

AST · строки 712–774

```
714 Вызывает ResetSession()
716 Объявляет — UE::Trace::FStoreClient* StoreClient = TraceStoreConnection.GetStoreClient();
717 Если (!StoreClient)
719   Если (bAutoQuit)
721     Вызывает RequestEngineExit(AutoQuitMsgOnFail)
723   Завершает вызов без значения
726 Объявляет — FScopeLock StoreClientLock(&TraceStoreConnection.GetStoreClientCriticalSection());
728 Объявляет — UE::Trace::FStoreClient::FTraceData TraceData = StoreClient->ReadTrace(InTraceId);
729 Если (!TraceData)
731   Если (bAutoQuit)
733     Вызывает RequestEngineExit(AutoQuitMsgOnFail)
735   Завершает вызов без значения
738 Объявляет — FString TraceName;
739 Объявляет — const UE::Trace::FStoreClient::FTraceInfo* TraceInfo = StoreClient->GetTraceInfoById(InTraceId);
740 Если (TraceInfo != nullptr)
742   Объявляет — FUtf8StringView Uri = TraceInfo->GetUri();
743   Если (Uri.Len() > 0)
745     Записывает в TraceName значение FString(Uri)
747   Иначе
750     Объявляет — FString StoreDirectory(StoreClient->GetStatus()->GetStoreDir());
751     Объявляет — FString Name(TraceInfo->GetName());
752     Записывает в TraceName значение FPaths::SetExtension(FPaths::Combine(StoreDirectory, Name), TEXT(".utrace"))
753     Вызывает FPaths::MakePlatformFilename(TraceName)
757 Вызывает StoreClientLock.Unlock()
759 Записывает в Session значение AnalysisService->StartAnalysis(InTraceId, *TraceName, MoveTemp(TraceData))
761 Если (Session)
763   Записывает в CurrentTraceStreamType значение ETraceStreamType::TraceStore
764   Записывает в CurrentTraceName значение TraceName
765   Записывает в CurrentTraceId значение InTraceId
766   Записывает в CurrentDirectTracePort значение 0
767   Записывает в bIsSessionInfoSet значение false
768   Вызывает OnSessionChanged()
770 Иначе
770   Если (bAutoQuit)
772     Вызывает RequestEngineExit(AutoQuitMsgOnFail)
```

<a id="sym-973197"></a>

## UE::Insights::FInsightsManager::LoadTraceFile

Source/Developer/TraceInsights/Private/Insights/InsightsManager.cpp, строка 778 · function

```
void UE::Insights::FInsightsManager::LoadTraceFile()
```

AST · строки 778–785

```
780 Объявляет — FString TraceFile;
781 Если (ShowOpenTraceFileDialog(TraceFile))
783   Вызывает LoadTraceFile(TraceFile)
```

<a id="sym-973198"></a>

## UE::Insights::FInsightsManager::LoadTraceFile

Source/Developer/TraceInsights/Private/Insights/InsightsManager.cpp, строка 789 · function

```
void UE::Insights::FInsightsManager::LoadTraceFile(const FString & InTraceFilename)
```

AST · строки 789–815

```
791 Объявляет — IPlatformFile& PlatformFile = IPlatformFile::GetPlatformPhysical();
792 Если (!PlatformFile.FileExists(*InTraceFilename))
794   Объявляет — const uint32 TraceId = uint32(FCString::Strtoui64(*InTraceFilename, nullptr, 10));
795   Возвращает LoadTrace(TraceId)
798 Вызывает ResetSession()
800 Записывает в Session значение AnalysisService->StartAnalysis(*InTraceFilename)
802 Если (Session)
804   Записывает в CurrentTraceStreamType значение ETraceStreamType::TraceFile
805   Записывает в CurrentTraceName значение InTraceFilename
806   Записывает в CurrentTraceId значение 0
807   Записывает в CurrentDirectTracePort значение 0
808   Записывает в bIsSessionInfoSet значение false
809   Вызывает OnSessionChanged()
811 Иначе
811   Если (bAutoQuit)
813     Вызывает RequestEngineExit(AutoQuitMsgOnFail)
```

<a id="sym-973199"></a>

## UE::Insights::FInsightsManager::ListenForDirectTrace

Source/Developer/TraceInsights/Private/Insights/InsightsManager.cpp, строка 819 · function

```
uint16 UE::Insights::FInsightsManager::ListenForDirectTrace(const TCHAR * InStreamName,uint16 InPort)
```

AST · строки 819–845

```
821 Вызывает ResetSession()
823 Объявляет — TUniquePtr<UE::Trace::FDirectSocketStream> TraceData = MakeUnique<UE::Trace::FDirectSocketStream>();
824 Объявляет — uint16 Port = TraceData->StartListening(InPort);
826 Объявляет — constexpr uint32 TraceId = 0;
827 Объявляет — FString TraceName = InStreamName ? InStreamName : FString::Printf(TEXT("Direct Trace Stream on Port %u"), uint32(Port));
828 Записывает в Session значение AnalysisService->StartAnalysis(TraceId, *TraceName, MoveTemp(TraceData))
830 Если (Session)
832   Записывает в CurrentTraceStreamType значение ETraceStreamType::DirectTrace
833   Записывает в CurrentTraceName значение TraceName
834   Записывает в CurrentTraceId значение 0
835   Записывает в CurrentDirectTracePort значение Port
836   Записывает в bIsSessionInfoSet значение false
837   Вызывает OnSessionChanged()
839 Иначе
839   Если (bAutoQuit)
841     Вызывает RequestEngineExit(AutoQuitMsgOnFail)
844 Возвращает Port
```

<a id="sym-973200"></a>

## UE::Insights::FInsightsManager::ConnectToSecureTrace

Source/Developer/TraceInsights/Private/Insights/InsightsManager.cpp, строка 849 · function

```
void UE::Insights::FInsightsManager::ConnectToSecureTrace(FStringView Host,uint16 Port,TConstArrayView<uint8> AuthorizationToken,FStringView CertificateFile,TConstArrayView<uint8> CertificateAuthority,FAnsiStringView Identity)
```

AST · строки 849–900

```
851 Ветка препроцессора — #if UE_TRACE_ANALYSIS_SSS_ENABLED
852   Вызывает ResetSession()
854   Объявляет — TUniquePtr<UE::Trace::FSecureSocketStream> TraceData = MakeUnique<UE::Trace::FSecureSocketStream>();
855   Объявляет — bool bConnected = false;
856   Если (!CertificateFile.IsEmpty())
858     Записывает в bConnected значение TraceData->ConnectWithCertificate(Host, Port, AuthorizationToken, CertificateFile)
860   Иначе
860     Если (!CertificateAuthority.IsEmpty())
862       Записывает в bConnected значение TraceData->ConnectWithSelfSigned(Host, Port, AuthorizationToken, CertificateAuthority)
864     Иначе
866       Записывает в bConnected значение TraceData->ConnectWithPreSharedKey(Host, Port, AuthorizationToken, Identity)
869   Объявляет — bool bSuccess = false;
870   Если (bConnected)
873     Объявляет — constexpr uint32 TraceId = 0;
874     Объявляет — TStringBuilder<64> TraceName;
875     Операция — TraceName << TEXT("Secure Trace Stream from ") << Host
877     Записывает в Session значение AnalysisService->StartAnalysis(TraceId, TraceName.ToString(), MoveTemp(TraceData))
879     Если (Session)
881       Записывает в CurrentTraceStreamType значение ETraceStreamType::DirectTraceSecure
882       Записывает в CurrentTraceName значение TraceName
883       Записывает в CurrentTraceId значение 0
884       Записывает в CurrentDirectTracePort значение Port
885       Записывает в bIsSessionInfoSet значение false
886       Вызывает OnSessionChanged()
887       Записывает в bSuccess значение true
890   Иначе
892     Вызывает UE_LOGF(LogCore, Error, "Failed to connect to secure trace session.")
895   Если (!bSuccess && bAutoQuit)
897     Вызывает RequestEngineExit(AutoQuitMsgOnFail)
```

<a id="sym-973201"></a>

## UE::Insights::FInsightsManager::StartAnalysisWithStream

Source/Developer/TraceInsights/Private/Insights/InsightsManager.cpp, строка 904 · function

```
void UE::Insights::FInsightsManager::StartAnalysisWithStream(TUniquePtr<UE::Trace::IInDataStream> && InStream,const TCHAR * InStreamName)
```

AST · строки 904–925

```
906 Вызывает ResetSession()
908 Объявляет — constexpr uint32 TraceId = 0;
909 Объявляет — FString TraceName = InStreamName ? InStreamName : TEXT("CustomStream");
910 Записывает в Session значение AnalysisService->StartAnalysis(TraceId, *TraceName, MoveTemp(InStream))
912 Если (Session)
914   Записывает в CurrentTraceStreamType значение ETraceStreamType::Custom
915   Записывает в CurrentTraceName значение TraceName
916   Записывает в CurrentTraceId значение 0
917   Записывает в CurrentDirectTracePort значение 0
918   Записывает в bIsSessionInfoSet значение false
919   Вызывает OnSessionChanged()
921 Иначе
921   Если (bAutoQuit)
923     Вызывает RequestEngineExit(AutoQuitMsgOnFail)
```

<a id="sym-973202"></a>

## UE::Insights::FInsightsManager::OnDragOver

Source/Developer/TraceInsights/Private/Insights/InsightsManager.cpp, строка 929 · function

```
bool UE::Insights::FInsightsManager::OnDragOver(const FDragDropEvent & DragDropEvent)
```

AST · строки 929–949

```
931 Объявляет — TSharedPtr<FExternalDragOperation> DragDropOp = DragDropEvent.GetOperationAs<FExternalDragOperation>();
932 Если (DragDropOp.IsValid())
934   Если (DragDropOp->HasFiles())
936     Объявляет — const TArray<FString>& Files = DragDropOp->GetFiles();
937     Если (Files.Num() == 1)
939       Объявляет — const FString DraggedFileExtension = FPaths::GetExtension(Files[0], true);
940       Если (DraggedFileExtension == TEXT(".utrace"))
942         Возвращает true
948 Возвращает false
```

<a id="sym-973203"></a>

## UE::Insights::FInsightsManager::OnDrop

Source/Developer/TraceInsights/Private/Insights/InsightsManager.cpp, строка 953 · function

```
bool UE::Insights::FInsightsManager::OnDrop(const FDragDropEvent & DragDropEvent)
```

AST · строки 953–976

```
955 Объявляет — TSharedPtr<FExternalDragOperation> DragDropOp = DragDropEvent.GetOperationAs<FExternalDragOperation>();
956 Если (DragDropOp.IsValid())
958   Если (DragDropOp->HasFiles())
961     Объявляет — const TArray<FString>& Files = DragDropOp->GetFiles();
962     Если (Files.Num() == 1)
964       Объявляет — const FString DraggedFileExtension = FPaths::GetExtension(Files[0], true);
965       Если (DraggedFileExtension == TEXT(".utrace"))
967         Вызывает LoadTraceFile(Files[0])
968         Вызывает UpdateAppTitle()
969         Возвращает true
975 Возвращает false
```

<a id="sym-973204"></a>

## UE::Insights::FInsightsManager::UpdateAppTitle

Source/Developer/TraceInsights/Private/Insights/InsightsManager.cpp, строка 980 · function

```
void UE::Insights::FInsightsManager::UpdateAppTitle()
```

AST · строки 980–1029

```
982 Ветка препроцессора — #if !WITH_EDITOR || defined(__INTELLISENSE__)
983   Объявляет — TSharedPtr<SWindow> RootWindow = FGlobalTabmanager::Get()->GetRootWindow();
984   Если (RootWindow)
986     Если (CurrentTraceName.IsEmpty())
988       Объявляет — const FText AppTitle = LOCTEXT("UnrealInsightsAppName", "Unreal Insights");
989       Вызывает RootWindow->SetTitle(AppTitle)
991     Иначе
993       Объявляет — const FString SessionName = (CurrentTraceStreamType == ETraceStreamType::TraceFile || CurrentTraceStreamType == ETraceStreamType::TraceStore) ? FPaths::GetBaseFilename(CurrentTraceName) : CurrentTraceName;
999       Объявляет — bool bWasAppTitleUpdated = false;
1000       Если (Session.IsValid())
1002         Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*Session.Get());
1003         Объявляет — const TraceServices::IDiagnosticsProvider* DiagnosticsProvider = TraceServices::ReadDiagnosticsProvider(*Session.Get());
1004         Если (DiagnosticsProvider && DiagnosticsProvider->IsSessionInfoAvailable())
1006           Объявляет — TraceServices::FSessionInfo SessionInfo = DiagnosticsProvider->GetSessionInfo();
1008           Объявляет — const FText AppTitle = FText::Format(LOCTEXT("UnrealInsightsAppNameFmt2", "{0}{1} - {2} - {3} - {4} - {5} Unreal Insights"), FText::FromString(SessionName), !SessionInfo.Branch.IsEmpty() ? FText::FromString(TEXT(" - ") + SessionInfo.Branch) : FText::GetEmpty(), FText::FromString(SessionInfo.Platform), FText::FromString(SessionInfo.AppName), FText::FromString(LexToString(SessionInfo.ConfigurationType)), FText::FromString(LexToString(SessionInfo.TargetType)));
1015           Вызывает RootWindow->SetTitle(AppTitle)
1017           Записывает в bWasAppTitleUpdated значение true
1021       Если (!bWasAppTitleUpdated)
1023         Объявляет — const FText AppTitle = FText::Format(LOCTEXT("UnrealInsightsAppNameFmt", "{0} - Unreal Insights"), FText::FromString(SessionName));
1024         Вызывает RootWindow->SetTitle(AppTitle)
```

<a id="sym-973205"></a>

## UE::Insights::FInsightsManager::OpenSettings

Source/Developer/TraceInsights/Private/Insights/InsightsManager.cpp, строка 1033 · function

```
void UE::Insights::FInsightsManager::OpenSettings()
```

AST · строки 1033–1035

```
1034 Пустое тело функции.
```

<a id="sym-973206"></a>

## UE::Insights::FInsightsManager::ScheduleCommand

Source/Developer/TraceInsights/Private/Insights/InsightsManager.cpp, строка 1039 · function

```
void UE::Insights::FInsightsManager::ScheduleCommand(const FString & InCmd)
```

Выполняет присваивание SessionAnalysisCompletedCmd из InCmd. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1039–1042

```
1041 Записывает в SessionAnalysisCompletedCmd значение InCmd
```

<a id="sym-973207"></a>

## UE::Insights::FInsightsManager::OnSessionAnalysisCompleted

Source/Developer/TraceInsights/Private/Insights/InsightsManager.cpp, строка 1046 · function

```
void UE::Insights::FInsightsManager::OnSessionAnalysisCompleted()
```

AST · строки 1046–1073

```
1048 Если (!SessionAnalysisCompletedCmd.IsEmpty())
1050   Объявляет — FOutputDevice& Ar = *GLog;
1051   Вызывает Ar.Logf(TEXT("Executing commands on analysis completed..."))
1052   Объявляет — UE::Insights::FStopwatch Stopwatch;
1053   Вызывает Stopwatch.Start()
1054   Объявляет — IUnrealInsightsModule& TraceInsightsModule = FModuleManager::LoadModuleChecked<IUnrealInsightsModule>("TraceInsights");
1055   Вызывает TraceInsightsModule.Exec(*SessionAnalysisCompletedCmd, Ar)
1056   Вызывает Stopwatch.Stop()
1057   Вызывает Ar.Logf(TEXT("Commands executed in %.3fs."), Stopwatch.GetAccumulatedTime())
1060 Ветка препроцессора — #if !UE_BUILD_SHIPPING && !WITH_EDITOR
1061   Если (FInsightsTestRunner::Get().IsValid())
1064     Записывает в bAutoQuit значение false
1068 Если (bAutoQuit && !bWaitForSymbolResolver)
1070   Записывает в bAutoQuit значение false
1071   Вызывает RequestEngineExit(AutoQuitMsg)
```

<a id="sym-973208"></a>

## UE::Insights::FInsightsManager::OnSessionSymbolResolverCompleted

Source/Developer/TraceInsights/Private/Insights/InsightsManager.cpp, строка 1077 · function

```
void UE::Insights::FInsightsManager::OnSessionSymbolResolverCompleted()
```

AST · строки 1077–1085

```
1079 Если (bAutoQuit && bWaitForSymbolResolver)
1081   Записывает в bAutoQuit значение false
1082   Записывает в bWaitForSymbolResolver значение false
1083   Вызывает RequestEngineExit(AutoQuitMsg)
```

<a id="sym-973209"></a>

## UE::Insights::FInsightsManager::Exec

Source/Developer/TraceInsights/Private/Insights/InsightsManager.cpp, строка 1089 · function

```
bool UE::Insights::FInsightsManager::Exec(const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 1089–1101

```
1092 Если (Cmd != nullptr && Cmd[0] == TEXT('@') && Cmd[1] == TEXT('='))
1096   Вызывает HandleResponseFileCmd(Cmd + 2, Ar)
1097   Возвращает true
1100 Возвращает false
```

<a id="sym-973210"></a>

## UE::Insights::FInsightsManager::HandleResponseFileCmd

Source/Developer/TraceInsights/Private/Insights/InsightsManager.cpp, строка 1105 · function

```
bool UE::Insights::FInsightsManager::HandleResponseFileCmd(const TCHAR * ResponseFile,FOutputDevice & Ar)
```

AST · строки 1105–1170

```
1107 Вызывает Ar.Logf(TEXT("Executing commands using response file (\"%s\")..."), ResponseFile)
1109 Объявляет — FString Contents;
1110 Если (!FFileHelper::LoadFileToString(Contents, &IPlatformFile::GetPlatformPhysical(), ResponseFile))
1112   Вызывает Ar.Logf(ELogVerbosity::Error, TEXT("Failed to open the response file (\"%s\")."), ResponseFile)
1113   Возвращает false
1116 Если (Contents.IsEmpty())
1118   Возвращает true
1121 Объявляет — IUnrealInsightsModule& TraceInsightsModule = FModuleManager::LoadModuleChecked<IUnrealInsightsModule>("TraceInsights");
1123 Объявляет — TCHAR* StartPos = &Contents[0];
1124 Объявляет — TCHAR* EndPos = StartPos + Contents.Len();
1125 Объявляет — TCHAR* CrtPos = StartPos;
1126 Цикл с условием — while (CrtPos != EndPos)
1128   Объявляет — uint32 EndOfLine = 0;
1129   Если (*CrtPos == TEXT('\r'))
1131     Если (*(CrtPos + 1) == TEXT('\n'))
1133       Записывает в EndOfLine значение 2
1135     Иначе
1137       Записывает в EndOfLine значение 1
1140   Иначе
1140     Если (*CrtPos == TEXT('\n'))
1142       Записывает в EndOfLine значение 1
1145   Если (EndOfLine > 0)
1147     Объявляет — const uint32 LineLen = uint32(CrtPos - StartPos);
1148     Если (LineLen > 0 && *StartPos != TEXT('#'))
1150       Записывает в StartPos[LineLen] значение TEXT('\0')
1151       Вызывает TraceInsightsModule.Exec(StartPos, Ar)
1154     Обновляет CrtPos операцией += с EndOfLine
1155     Записывает в StartPos значение CrtPos
1157   Иначе
1159     Операция — ++CrtPos
1162 Объявляет — const uint32 LineLen = uint32(CrtPos - StartPos);
1163 Если (LineLen > 0 && *StartPos != TEXT('#'))
1165   Записывает в StartPos[LineLen] значение TEXT('\0')
1166   Вызывает TraceInsightsModule.Exec(StartPos, Ar)
1169 Возвращает true
```

<a id="sym-973211"></a>

## UE::Insights::FInsightsManager::RegisterTraceControlTab

Source/Developer/TraceInsights/Private/Insights/InsightsManager.cpp, строка 1174 · function

```
void UE::Insights::FInsightsManager::RegisterTraceControlTab()
```

AST · строки 1174–1184

```
1176 Ветка препроцессора — #if !WITH_EDITOR
1177   Объявляет — FTabSpawnerEntry& TabSpawnerEntry = FGlobalTabmanager::Get()->RegisterNomadTabSpawner(FInsightsManagerTabs::TraceControlTabId, FOnSpawnTab::CreateRaw(this, &FInsightsManager::SpawnTraceControlTab)) .SetDisplayName(LOCTEXT("TraceControl", "Trace Control")) .SetTooltipText(LOCTEXT("TraceControlTooltip", "Open the Trace Control tab.")) .SetIcon(FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.TraceControl")) .SetAutoGenerateMenuEntry(false);
```

<a id="sym-973212"></a>

## UE::Insights::FInsightsManager::SpawnTraceControlTab

Source/Developer/TraceInsights/Private/Insights/InsightsManager.cpp, строка 1188 · function

```
TSharedRef<SDockTab> UE::Insights::FInsightsManager::SpawnTraceControlTab(const FSpawnTabArgs & Args)
```

AST · строки 1188–1205

```
1190 Объявляет — const TSharedRef<SDockTab> DockTab = SNew(SDockTab) .TabRole(ETabRole::NomadTab);
1193 Вызывает DockTab->SetOnTabClosed(SDockTab::FOnTabClosedCallback::CreateRaw(this, &FInsightsManager::OnTraceControlTabClosed))
1195 Объявляет — ISessionServicesModule& SessionServicesModule = FModuleManager::LoadModuleChecked<ISessionServicesModule>("SessionServices");
1196 Объявляет — TSharedPtr<ITraceController> TraceController = SessionServicesModule.GetTraceController();
1198 Объявляет — TSharedRef<SWidget> TraceControlRef = FModuleManager::LoadModuleChecked<UE::TraceTools::ITraceToolsModule>("TraceTools").CreateTraceControlWidget(TraceController, InstanceId);
1200 Вызывает DockTab->SetContent(TraceControlRef)
1202 Записывает в TraceControl значение TraceControlRef
1204 Возвращает DockTab
```

<a id="sym-973213"></a>

## UE::Insights::FInsightsManager::OnTraceControlTabClosed

Source/Developer/TraceInsights/Private/Insights/InsightsManager.cpp, строка 1209 · function

```
void UE::Insights::FInsightsManager::OnTraceControlTabClosed(TSharedRef<SDockTab> TabBeingClosed)
```

AST · строки 1209–1215

```
1211 Вызывает TraceControl.Reset()
1214 Вызывает TabBeingClosed->SetOnTabClosed(SDockTab::FOnTabClosedCallback())
```

<a id="sym-973214"></a>

## UE::Insights::FInsightsManager::OpenTraceControlWindow

Source/Developer/TraceInsights/Private/Insights/InsightsManager.cpp, строка 1219 · function

```
void UE::Insights::FInsightsManager::OpenTraceControlWindow()
```

AST · строки 1219–1222

```
1221 Вызывает FGlobalTabmanager::Get()->TryInvokeTab(FInsightsManagerTabs::TraceControlTabId)
```

<a id="sym-973215"></a>

## UE::Insights::FAsyncTaskData::FAsyncTaskData

Source/Developer/TraceInsights/Private/Insights/InsightsManager.h, строка 58 · function

```
UE::Insights::FAsyncTaskData::FAsyncTaskData(FGraphEventRef InGraphEvent,const FString InName)
```

AST · строки 58–62

```
60 Записывает в Name значение InName
61 Записывает в GraphEvent значение InGraphEvent
```

<a id="sym-973216"></a>

## UE::Insights::FInsightsManager::FInsightsManager

Source/Developer/TraceInsights/Private/Insights/InsightsManager.h, строка 89 · prototype

```
UE::Insights::FInsightsManager::FInsightsManager(TSharedRef<TraceServices::IAnalysisService> TraceAnalysisService,TSharedRef<TraceServices::IModuleService> TraceModuleService)
```

[Разбор связанной реализации](symbols-0974.md#sym-973169)

Комментарий исходника

```
Creates the main manager, only one instance can exist.
```

<a id="sym-973217"></a>

## UE::Insights::FInsightsManager::~FInsightsManager

Source/Developer/TraceInsights/Private/Insights/InsightsManager.h, строка 93 · prototype

```
UE::Insights::FInsightsManager::~FInsightsManager()
```

[Разбор связанной реализации](symbols-0974.md#sym-973172)

Комментарий исходника

```
Virtual destructor.
```

<a id="sym-973218"></a>

## UE::Insights::FInsightsManager::CreateInstance

Source/Developer/TraceInsights/Private/Insights/InsightsManager.h, строка 100 · prototype

```
TSharedPtr<FInsightsManager> UE::Insights::FInsightsManager::CreateInstance(TSharedRef<TraceServices::IAnalysisService> TraceAnalysisService,TSharedRef<TraceServices::IModuleService> TraceModuleService)
```

[Разбор связанной реализации](symbols-0974.md#sym-973168)

Комментарий исходника

```
Creates an instance of the main manager and initializes global instance with the previously created instance of the manager.
@param TraceAnalysisService The trace analysis service
@param TraceModuleService   The trace module service
```

<a id="sym-973219"></a>

## UE::Insights::FInsightsManager::Get

Source/Developer/TraceInsights/Private/Insights/InsightsManager.h, строка 104 · prototype

```
TSharedPtr<FInsightsManager> UE::Insights::FInsightsManager::Get()
```

[Разбор связанной реализации](symbols-0974.md#sym-973167)

Комментарий исходника

```
@return the global instance of the main manager (FInsightsManager).
```

<a id="sym-973220"></a>

## UE::Insights::FInsightsManager::Initialize

Source/Developer/TraceInsights/Private/Insights/InsightsManager.h, строка 109 · prototype

```
void UE::Insights::FInsightsManager::Initialize(IUnrealInsightsModule & InsightsModule)
```

[Разбор связанной реализации](symbols-0974.md#sym-973170)

<a id="sym-973221"></a>

## UE::Insights::FInsightsManager::Shutdown

Source/Developer/TraceInsights/Private/Insights/InsightsManager.h, строка 110 · prototype

```
void UE::Insights::FInsightsManager::Shutdown()
```

[Разбор связанной реализации](symbols-0974.md#sym-973171)

<a id="sym-973222"></a>

## UE::Insights::FInsightsManager::RegisterMajorTabs

Source/Developer/TraceInsights/Private/Insights/InsightsManager.h, строка 111 · prototype

```
void UE::Insights::FInsightsManager::RegisterMajorTabs(IUnrealInsightsModule & InsightsModule)
```

[Разбор связанной реализации](symbols-0974.md#sym-973174)

<a id="sym-973223"></a>

## UE::Insights::FInsightsManager::UnregisterMajorTabs

Source/Developer/TraceInsights/Private/Insights/InsightsManager.h, строка 112 · prototype

```
void UE::Insights::FInsightsManager::UnregisterMajorTabs()
```

[Разбор связанной реализации](symbols-0974.md#sym-973175)

<a id="sym-973224"></a>

## UE::Insights::FInsightsManager::Exec

Source/Developer/TraceInsights/Private/Insights/InsightsManager.h, строка 113 · prototype

```
bool UE::Insights::FInsightsManager::Exec(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-0974.md#sym-973209)

<a id="sym-973225"></a>

## UE::Insights::FInsightsManager::GetAnalysisService

Source/Developer/TraceInsights/Private/Insights/InsightsManager.h, строка 117 · function

```
TSharedRef<TraceServices::IAnalysisService> UE::Insights::FInsightsManager::GetAnalysisService() const
```

AST · строки 117–117

```
117 Возвращает AnalysisService
```

<a id="sym-973226"></a>

## UE::Insights::FInsightsManager::GetModuleService

Source/Developer/TraceInsights/Private/Insights/InsightsManager.h, строка 118 · function

```
TSharedRef<TraceServices::IModuleService> UE::Insights::FInsightsManager::GetModuleService() const
```

AST · строки 118–118

```
118 Возвращает ModuleService
```

<a id="sym-973227"></a>

## UE::Insights::FInsightsManager::ConnectToStore

Source/Developer/TraceInsights/Private/Insights/InsightsManager.h, строка 123 · function

```
bool UE::Insights::FInsightsManager::ConnectToStore(const TCHAR * Host,uint32 Port=0)
```

Возвращает результат TraceStoreConnection.ConnectToStore с аргументами Host, Port. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 123–123

```
123 Возвращает TraceStoreConnection.ConnectToStore(Host, Port)
```

<a id="sym-973228"></a>

## UE::Insights::FInsightsManager::ReconnectToStore

Source/Developer/TraceInsights/Private/Insights/InsightsManager.h, строка 124 · function

```
bool UE::Insights::FInsightsManager::ReconnectToStore()
```

Возвращает результат TraceStoreConnection.ReconnectToStore без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 124–124

```
124 Возвращает TraceStoreConnection.ReconnectToStore()
```

<a id="sym-973229"></a>

## UE::Insights::FInsightsManager::GetStoreClient

Source/Developer/TraceInsights/Private/Insights/InsightsManager.h, строка 126 · function

```
UE::Trace::FStoreClient * UE::Insights::FInsightsManager::GetStoreClient() const
```

Возвращает результат TraceStoreConnection.GetStoreClient без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 126–126

```
126 Возвращает TraceStoreConnection.GetStoreClient()
```

<a id="sym-973230"></a>

## UE::Insights::FInsightsManager::GetStoreClientCriticalSection

Source/Developer/TraceInsights/Private/Insights/InsightsManager.h, строка 127 · function

```
FCriticalSection & UE::Insights::FInsightsManager::GetStoreClientCriticalSection() const
```

Возвращает результат TraceStoreConnection.GetStoreClientCriticalSection без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 127–127

```
127 Возвращает TraceStoreConnection.GetStoreClientCriticalSection()
```

<a id="sym-973231"></a>

## UE::Insights::FInsightsManager::GetStoreAddressAndPort

Source/Developer/TraceInsights/Private/Insights/InsightsManager.h, строка 129 · function

```
bool UE::Insights::FInsightsManager::GetStoreAddressAndPort(uint32 & OutStoreAddress,uint32 & OutStorePort) const
```

Возвращает результат TraceStoreConnection.GetStoreAddressAndPort с аргументами OutStoreAddress, OutStorePort. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 129–129

```
129 Возвращает TraceStoreConnection.GetStoreAddressAndPort(OutStoreAddress, OutStorePort)
```

<a id="sym-973232"></a>

## UE::Insights::FInsightsManager::GetStoreDir

Source/Developer/TraceInsights/Private/Insights/InsightsManager.h, строка 130 · function

```
FString UE::Insights::FInsightsManager::GetStoreDir() const
```

Возвращает результат TraceStoreConnection.GetStoreDir без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 130–130

```
130 Возвращает TraceStoreConnection.GetStoreDir()
```

<a id="sym-973233"></a>

## UE::Insights::FInsightsManager::GetLastStoreHost

Source/Developer/TraceInsights/Private/Insights/InsightsManager.h, строка 132 · function

```
const FString & UE::Insights::FInsightsManager::GetLastStoreHost() const
```

Возвращает результат TraceStoreConnection.GetLastStoreHost без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 132–132

```
132 Возвращает TraceStoreConnection.GetLastStoreHost()
```

<a id="sym-973234"></a>

## UE::Insights::FInsightsManager::GetLastStorePort

Source/Developer/TraceInsights/Private/Insights/InsightsManager.h, строка 133 · function

```
uint32 UE::Insights::FInsightsManager::GetLastStorePort() const
```

Возвращает результат TraceStoreConnection.GetLastStorePort без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 133–133

```
133 Возвращает TraceStoreConnection.GetLastStorePort()
```

<a id="sym-973235"></a>

## UE::Insights::FInsightsManager::IsLocalHost

Source/Developer/TraceInsights/Private/Insights/InsightsManager.h, строка 135 · function

```
const bool UE::Insights::FInsightsManager::IsLocalHost() const
```

Возвращает результат TraceStoreConnection.IsLocalHost без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 135–135

```
135 Возвращает TraceStoreConnection.IsLocalHost()
```

<a id="sym-973236"></a>

## UE::Insights::FInsightsManager::CanChangeStoreSettings

Source/Developer/TraceInsights/Private/Insights/InsightsManager.h, строка 136 · function

```
const bool UE::Insights::FInsightsManager::CanChangeStoreSettings() const
```

Возвращает результат TraceStoreConnection.CanChangeStoreSettings без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 136–136

```
136 Возвращает TraceStoreConnection.CanChangeStoreSettings()
```

<a id="sym-973237"></a>

## UE::Insights::FInsightsManager::GetSession

Source/Developer/TraceInsights/Private/Insights/InsightsManager.h, строка 142 · prototype

```
TSharedPtr<const TraceServices::IAnalysisSession> UE::Insights::FInsightsManager::GetSession() const
```

[Разбор связанной реализации](symbols-0974.md#sym-973178)

Комментарий исходника

```
@return an instance of the trace analysis session.
```

<a id="sym-973238"></a>

## UE::Insights::FInsightsManager::GetTraceStreamType

Source/Developer/TraceInsights/Private/Insights/InsightsManager.h, строка 145 · function

```
ETraceStreamType UE::Insights::FInsightsManager::GetTraceStreamType() const
```

AST · строки 145–145

```
145 Возвращает CurrentTraceStreamType
```

<a id="sym-973239"></a>

## UE::Insights::FInsightsManager::GetTraceName

Source/Developer/TraceInsights/Private/Insights/InsightsManager.h, строка 148 · function

```
const FString & UE::Insights::FInsightsManager::GetTraceName() const
```

Границы Ctags · строки 148–148

```
148 Возвращает CurrentTraceName
```

<a id="sym-973240"></a>

## UE::Insights::FInsightsManager::GetTraceId

Source/Developer/TraceInsights/Private/Insights/InsightsManager.h, строка 151 · function

```
uint32 UE::Insights::FInsightsManager::GetTraceId() const
```

AST · строки 151–151

```
151 Возвращает CurrentTraceId
```

<a id="sym-973241"></a>

## UE::Insights::FInsightsManager::GetDirectTracePort

Source/Developer/TraceInsights/Private/Insights/InsightsManager.h, строка 154 · function

```
uint16 UE::Insights::FInsightsManager::GetDirectTracePort() const
```

AST · строки 154–154

```
154 Возвращает CurrentDirectTracePort
```

<a id="sym-973242"></a>

## UE::Insights::FInsightsManager::GetCommandList

Source/Developer/TraceInsights/Private/Insights/InsightsManager.h, строка 159 · prototype

```
const TSharedRef<FUICommandList> UE::Insights::FInsightsManager::GetCommandList() const
```

[Разбор связанной реализации](symbols-0974.md#sym-973179)

Комментарий исходника

```
@return UI command list for the main manager.
```

<a id="sym-973243"></a>

## UE::Insights::FInsightsManager::GetCommands

Source/Developer/TraceInsights/Private/Insights/InsightsManager.h, строка 162 · prototype

```
const FInsightsCommands & UE::Insights::FInsightsManager::GetCommands()
```

[Разбор связанной реализации](symbols-0974.md#sym-973180)

Комментарий исходника

```
@return an instance of the main commands.
```

<a id="sym-973244"></a>

## UE::Insights::FInsightsManager::GetActionManager

Source/Developer/TraceInsights/Private/Insights/InsightsManager.h, строка 165 · prototype

```
FInsightsActionManager & UE::Insights::FInsightsManager::GetActionManager()
```

[Разбор связанной реализации](symbols-0974.md#sym-973181)

Комментарий исходника

```
@return an instance of the main action manager.
```

<a id="sym-973245"></a>

## UE::Insights::FInsightsManager::GetSettings

Source/Developer/TraceInsights/Private/Insights/InsightsManager.h, строка 168 · prototype

```
FInsightsSettings & UE::Insights::FInsightsManager::GetSettings()
```

[Разбор связанной реализации](symbols-0974.md#sym-973182)

Комментарий исходника

```
@return an instance of the main settings.
```

<a id="sym-973246"></a>

## UE::Insights::FInsightsManager::AssignSessionInfoWindow

Source/Developer/TraceInsights/Private/Insights/InsightsManager.h, строка 173 · function

```
void UE::Insights::FInsightsManager::AssignSessionInfoWindow(const TSharedRef<SSessionInfoWindow> & InSessionInfoWindow)
```

Выполняет присваивание SessionInfoWindow из InSessionInfoWindow. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 173–176

```
175 Записывает в SessionInfoWindow значение InSessionInfoWindow
```

<a id="sym-973247"></a>

## UE::Insights::FInsightsManager::RemoveSessionInfoWindow

Source/Developer/TraceInsights/Private/Insights/InsightsManager.h, строка 178 · function

```
void UE::Insights::FInsightsManager::RemoveSessionInfoWindow()
```

Передаёт управление SessionInfoWindow.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 178–181

```
180 Вызывает SessionInfoWindow.Reset()
```

<a id="sym-973248"></a>

## UE::Insights::FInsightsManager::GetSessionInfoWindow

Source/Developer/TraceInsights/Private/Insights/InsightsManager.h, строка 187 · function

```
TSharedPtr<class SSessionInfoWindow> UE::Insights::FInsightsManager::GetSessionInfoWindow() const
```

Возвращает результат SessionInfoWindow.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 187–190

```
189 Возвращает SessionInfoWindow.Pin()
```

<a id="sym-973249"></a>

## UE::Insights::FInsightsManager::IsDebugInfoEnabled

Source/Developer/TraceInsights/Private/Insights/InsightsManager.h, строка 196 · function

```
bool UE::Insights::FInsightsManager::IsDebugInfoEnabled() const
```

AST · строки 196–196

```
196 Возвращает bIsDebugInfoEnabled
```

<a id="sym-973250"></a>

## UE::Insights::FInsightsManager::SetDebugInfo

Source/Developer/TraceInsights/Private/Insights/InsightsManager.h, строка 197 · function

```
void UE::Insights::FInsightsManager::SetDebugInfo(bool bDebugInfoEnabledState)
```

Выполняет присваивание bIsDebugInfoEnabled из bDebugInfoEnabledState. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 197–197

```
197 Записывает в bIsDebugInfoEnabled значение bDebugInfoEnabledState
```

<a id="sym-973251"></a>

## UE::Insights::FInsightsManager::IsAutoQuitEnabled

Source/Developer/TraceInsights/Private/Insights/InsightsManager.h, строка 199 · function

```
bool UE::Insights::FInsightsManager::IsAutoQuitEnabled() const
```

AST · строки 199–199

```
199 Возвращает bAutoQuit
```

<a id="sym-973252"></a>

## UE::Insights::FInsightsManager::IsWaitForSymbolResolverEnabled

Source/Developer/TraceInsights/Private/Insights/InsightsManager.h, строка 200 · function

```
bool UE::Insights::FInsightsManager::IsWaitForSymbolResolverEnabled() const
```

AST · строки 200–200

```
200 Возвращает bAutoQuit && bWaitForSymbolResolver
```

<a id="sym-973253"></a>

## UE::Insights::FInsightsManager::SetAutoQuit

Source/Developer/TraceInsights/Private/Insights/InsightsManager.h, строка 201 · function

```
void UE::Insights::FInsightsManager::SetAutoQuit(bool bInAutoQuit,bool bInWaitForSymbolResolver=false)
```

AST · строки 201–205

```
203 Записывает в bAutoQuit значение bInAutoQuit
204 Записывает в bWaitForSymbolResolver значение bInWaitForSymbolResolver
```

<a id="sym-973254"></a>

## UE::Insights::FInsightsManager::ShowOpenTraceFileDialog

Source/Developer/TraceInsights/Private/Insights/InsightsManager.h, строка 214 · prototype

```
bool UE::Insights::FInsightsManager::ShowOpenTraceFileDialog(FString & OutTraceFile) const
```

[Разбор связанной реализации](symbols-0974.md#sym-973191)

Комментарий исходника

```
Shows the open file dialog for choosing a trace file.
@param OutTraceFile - The chosen trace file, if successful
@return True, if successful.
```

<a id="sym-973255"></a>

## UE::Insights::FInsightsManager::OpenTraceFile

Source/Developer/TraceInsights/Private/Insights/InsightsManager.h, строка 219 · prototype

```
void UE::Insights::FInsightsManager::OpenTraceFile() const
```

[Разбор связанной реализации](symbols-0974.md#sym-973192)

Комментарий исходника

```
Shows the open file dialog and starts analysis session for the chosen trace file, in a new Unreal Insights instance.
```

<a id="sym-973256"></a>

## UE::Insights::FInsightsManager::OpenTraceFile

Source/Developer/TraceInsights/Private/Insights/InsightsManager.h, строка 225 · prototype

```
void UE::Insights::FInsightsManager::OpenTraceFile(const FString & TraceFilename) const
```

[Разбор связанной реализации](symbols-0974.md#sym-973193)

Комментарий исходника

```
Starts analysis session for the specified trace file, in a new Unreal Insights instance.
@param TraceFilename - The trace file to analyze
```

<a id="sym-973257"></a>

## UE::Insights::FInsightsManager::ToggleAutoLoadLiveSession

Source/Developer/TraceInsights/Private/Insights/InsightsManager.h, строка 227 · function

```
void UE::Insights::FInsightsManager::ToggleAutoLoadLiveSession()
```

AST · строки 227–227

```
227 Записывает в bIsAutoLoadLiveSessionEnabled значение !bIsAutoLoadLiveSessionEnabled
```

<a id="sym-973258"></a>

## UE::Insights::FInsightsManager::IsAutoLoadLiveSessionEnabled

Source/Developer/TraceInsights/Private/Insights/InsightsManager.h, строка 228 · function

```
bool UE::Insights::FInsightsManager::IsAutoLoadLiveSessionEnabled() const
```

AST · строки 228–228

```
228 Возвращает bIsAutoLoadLiveSessionEnabled
```

<a id="sym-973259"></a>

## UE::Insights::FInsightsManager::AutoLoadLiveSession

Source/Developer/TraceInsights/Private/Insights/InsightsManager.h, строка 229 · prototype

```
void UE::Insights::FInsightsManager::AutoLoadLiveSession()
```

[Разбор связанной реализации](symbols-0974.md#sym-973194)

<a id="sym-973260"></a>

## UE::Insights::FInsightsManager::LoadLastLiveSession

Source/Developer/TraceInsights/Private/Insights/InsightsManager.h, строка 236 · prototype

```
void UE::Insights::FInsightsManager::LoadLastLiveSession(float InRetryTime=1.0f)
```

[Разбор связанной реализации](symbols-0974.md#sym-973195)

Комментарий исходника

```
Creates a new analysis session instance and loads the latest available trace that is live.
Replaces the current analysis session. On failure, if InRetryTime is > 0, will retry connecting every frame for RetryTime seconds
@param InRetryTime - On failure, how many seconds to retry connecting during FInsightsManager::Tick
```

<a id="sym-973261"></a>

## UE::Insights::FInsightsManager::LoadTrace

Source/Developer/TraceInsights/Private/Insights/InsightsManager.h, строка 243 · prototype

```
void UE::Insights::FInsightsManager::LoadTrace(uint32 InTraceId)
```

[Разбор связанной реализации](symbols-0974.md#sym-973196)

Комментарий исходника

```
Creates a new analysis session instance using the specified trace id.
Replaces the current analysis session.
@param InTraceId - The id of the trace to analyze
```

<a id="sym-973262"></a>

## UE::Insights::FInsightsManager::LoadTraceFile

Source/Developer/TraceInsights/Private/Insights/InsightsManager.h, строка 249 · prototype

```
void UE::Insights::FInsightsManager::LoadTraceFile()
```

[Разбор связанной реализации](symbols-0974.md#sym-973197)

Комментарий исходника

```
Shows the open file dialog and creates a new analysis session instance for the chosen trace file.
Replaces the current analysis session.
```

<a id="sym-973263"></a>

## UE::Insights::FInsightsManager::LoadTraceFile

Source/Developer/TraceInsights/Private/Insights/InsightsManager.h, строка 256 · prototype

```
void UE::Insights::FInsightsManager::LoadTraceFile(const FString & InTraceFilename)
```

[Разбор связанной реализации](symbols-0974.md#sym-973198)

Комментарий исходника

```
Creates a new analysis session instance and loads a trace file from the specified location.
Replaces the current analysis session.
@param InTraceFilename - The trace file to analyze
```

<a id="sym-973264"></a>

## UE::Insights::FInsightsManager::ListenForDirectTrace

Source/Developer/TraceInsights/Private/Insights/InsightsManager.h, строка 265 · prototype

```
uint16 UE::Insights::FInsightsManager::ListenForDirectTrace(const TCHAR * InStreamName=nullptr,uint16 InPort=0)
```

[Разбор связанной реализации](symbols-0974.md#sym-973199)

Комментарий исходника

```
Creates a new analysis session instance and opens a listening port to await connections.
Replaces the current analysis session.
@param InStreamName User facing name of stream
@param InPort The specific port number to listen to or 0 to use any available port
@return The actual port used for listening to incoming connections. 0 if failed to open port.
```

<a id="sym-973265"></a>

## UE::Insights::FInsightsManager::ConnectToSecureTrace

Source/Developer/TraceInsights/Private/Insights/InsightsManager.h, строка 277 · prototype

```
void UE::Insights::FInsightsManager::ConnectToSecureTrace(FStringView Host,uint16 Port,TConstArrayView<uint8> AuthorizationToken,FStringView CertificateFile=FStringView (),TConstArrayView<uint8> CertificateAuthority=TConstArrayView<uint8> (),FAnsiStringView Identity=FAnsiStringView ())
```

[Разбор связанной реализации](symbols-0974.md#sym-973200)

Комментарий исходника

```
Creates a new analysis session instance using a secure connection to the specified host.
@param Host Hostname to connect to.
@param Port Port to connect to.
@param AuthorizationToken Optional authorization token to use when connecting.
@param CertificateFile Optional certificate to use when connecting. Excludes usage of CertificateAuthority.
@param CertificateAuthority Optional certificate to use as trusted. CertificateFile should be unset to use.
@param Identity Identity string used to connect when using pre-shared keys.
@note All view-type parameters are copied and does not have to outlive this function call.
```

<a id="sym-973266"></a>

## UE::Insights::FInsightsManager::StartAnalysisWithStream

Source/Developer/TraceInsights/Private/Insights/InsightsManager.h, строка 285 · prototype

```
void UE::Insights::FInsightsManager::StartAnalysisWithStream(TUniquePtr<UE::Trace::IInDataStream> && InStream,const TCHAR * InStreamName=nullptr)
```

[Разбор связанной реализации](symbols-0974.md#sym-973201)

Комментарий исходника

```
Creates a new analysis session instance from a provided data stream.
Replaces the current analysis session.
@param InStream Stream to read from
@param InStreamName User facing name of stream
```

<a id="sym-973267"></a>

## UE::Insights::FInsightsManager::OnDragOver

Source/Developer/TraceInsights/Private/Insights/InsightsManager.h, строка 287 · prototype

```
bool UE::Insights::FInsightsManager::OnDragOver(const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0974.md#sym-973202)

<a id="sym-973268"></a>

## UE::Insights::FInsightsManager::OnDrop

Source/Developer/TraceInsights/Private/Insights/InsightsManager.h, строка 288 · prototype

```
bool UE::Insights::FInsightsManager::OnDrop(const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0974.md#sym-973203)

<a id="sym-973269"></a>

## UE::Insights::FInsightsManager::UpdateAppTitle

Source/Developer/TraceInsights/Private/Insights/InsightsManager.h, строка 290 · prototype

```
void UE::Insights::FInsightsManager::UpdateAppTitle()
```

[Разбор связанной реализации](symbols-0974.md#sym-973204)

<a id="sym-973270"></a>

## UE::Insights::FInsightsManager::OpenSettings

Source/Developer/TraceInsights/Private/Insights/InsightsManager.h, строка 293 · prototype

```
void UE::Insights::FInsightsManager::OpenSettings()
```

[Разбор связанной реализации](symbols-0974.md#sym-973205)

Комментарий исходника

```
Opens the Settings dialog.
```

<a id="sym-973271"></a>

## UE::Insights::FInsightsManager::UpdateSessionDuration

Source/Developer/TraceInsights/Private/Insights/InsightsManager.h, строка 295 · prototype

```
void UE::Insights::FInsightsManager::UpdateSessionDuration()
```

[Разбор связанной реализации](symbols-0974.md#sym-973184)

<a id="sym-973272"></a>

## UE::Insights::FInsightsManager::CheckMemoryUsage

Source/Developer/TraceInsights/Private/Insights/InsightsManager.h, строка 296 · prototype

```
void UE::Insights::FInsightsManager::CheckMemoryUsage()
```

[Разбор связанной реализации](symbols-0974.md#sym-973185)

<a id="sym-973273"></a>

## UE::Insights::FInsightsManager::IsAnalysisComplete

Source/Developer/TraceInsights/Private/Insights/InsightsManager.h, строка 298 · function

```
bool UE::Insights::FInsightsManager::IsAnalysisComplete() const
```

AST · строки 298–298

```
298 Возвращает bIsAnalysisComplete
```

<a id="sym-973274"></a>

## UE::Insights::FInsightsManager::GetSessionDuration

Source/Developer/TraceInsights/Private/Insights/InsightsManager.h, строка 299 · function

```
double UE::Insights::FInsightsManager::GetSessionDuration() const
```

AST · строки 299–299

```
299 Возвращает SessionDuration
```

<a id="sym-973275"></a>

## UE::Insights::FInsightsManager::GetAnalysisDuration

Source/Developer/TraceInsights/Private/Insights/InsightsManager.h, строка 300 · function

```
double UE::Insights::FInsightsManager::GetAnalysisDuration() const
```

AST · строки 300–300

```
300 Возвращает AnalysisDuration
```

<a id="sym-973276"></a>

## UE::Insights::FInsightsManager::GetAnalysisSpeedFactor

Source/Developer/TraceInsights/Private/Insights/InsightsManager.h, строка 301 · function

```
double UE::Insights::FInsightsManager::GetAnalysisSpeedFactor() const
```

AST · строки 301–301

```
301 Возвращает AnalysisSpeedFactor
```

<a id="sym-973277"></a>

## UE::Insights::FInsightsManager::GetInsightsMenuBuilder

Source/Developer/TraceInsights/Private/Insights/InsightsManager.h, строка 303 · function

```
TSharedPtr<FInsightsMenuBuilder> UE::Insights::FInsightsManager::GetInsightsMenuBuilder()
```

AST · строки 303–303

```
303 Возвращает InsightsMenuBuilder
```

<a id="sym-973278"></a>

## UE::Insights::FInsightsManager::GetLogListingName

Source/Developer/TraceInsights/Private/Insights/InsightsManager.h, строка 305 · function

```
const FName & UE::Insights::FInsightsManager::GetLogListingName() const
```

Границы Ctags · строки 305–305

```
305 Возвращает LogListingName
```

<a id="sym-973279"></a>

## UE::Insights::FInsightsManager::ScheduleCommand

Source/Developer/TraceInsights/Private/Insights/InsightsManager.h, строка 307 · prototype

```
void UE::Insights::FInsightsManager::ScheduleCommand(const FString & InCmd)
```

[Разбор связанной реализации](symbols-0974.md#sym-973206)

<a id="sym-973280"></a>

## UE::Insights::FInsightsManager::ResetSession

Source/Developer/TraceInsights/Private/Insights/InsightsManager.h, строка 310 · prototype

```
void UE::Insights::FInsightsManager::ResetSession(bool bNotify=true)
```

[Разбор связанной реализации](symbols-0974.md#sym-973186)

Комментарий исходника

```
Resets (closes) current session instance.
```

<a id="sym-973281"></a>

## UE::Insights::FInsightsManager::OpenTraceControlWindow

Source/Developer/TraceInsights/Private/Insights/InsightsManager.h, строка 312 · prototype

```
void UE::Insights::FInsightsManager::OpenTraceControlWindow()
```

[Разбор связанной реализации](symbols-0974.md#sym-973214)

<a id="sym-973282"></a>

## UE::Insights::FInsightsManager::GetSourceFilePathHelper

Source/Developer/TraceInsights/Private/Insights/InsightsManager.h, строка 314 · function

```
FSourceFilePathHelper & UE::Insights::FInsightsManager::GetSourceFilePathHelper()
```

Возвращает результат SourceFilePathHelper.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 314–314

```
314 Возвращает SourceFilePathHelper.Get()
```

<a id="sym-973283"></a>

## UE::Insights::FInsightsManager::GetSourceFilePathHelper

Source/Developer/TraceInsights/Private/Insights/InsightsManager.h, строка 315 · function

```
const FSourceFilePathHelper & UE::Insights::FInsightsManager::GetSourceFilePathHelper() const
```

Возвращает результат SourceFilePathHelper.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 315–315

```
315 Возвращает SourceFilePathHelper.Get()
```

<a id="sym-973284"></a>

## UE::Insights::FInsightsManager::GetSessionChangedEvent

Source/Developer/TraceInsights/Private/Insights/InsightsManager.h, строка 322 · function

```
::Insights::IInsightsManager::FSessionChangedEvent & UE::Insights::FInsightsManager::GetSessionChangedEvent()
```

Границы Ctags · строки 322–322

```
322 Возвращает SessionChangedEvent
```

<a id="sym-973285"></a>

## UE::Insights::FInsightsManager::GetSessionAnalysisCompletedEvent

Source/Developer/TraceInsights/Private/Insights/InsightsManager.h, строка 332 · function

```
::Insights::IInsightsManager::FSessionAnalysisCompletedEvent & UE::Insights::FInsightsManager::GetSessionAnalysisCompletedEvent()
```

Границы Ctags · строки 332–332

```
332 Возвращает SessionAnalysisCompletedEvent
```

<a id="sym-973286"></a>

## UE::Insights::FInsightsManager::BindCommands

Source/Developer/TraceInsights/Private/Insights/InsightsManager.h, строка 341 · prototype

```
void UE::Insights::FInsightsManager::BindCommands()
```

[Разбор связанной реализации](symbols-0974.md#sym-973173)

Комментарий исходника

```
Binds our UI commands to delegates.
```

<a id="sym-973287"></a>

## UE::Insights::FInsightsManager::SpawnSessionInfoTab

Source/Developer/TraceInsights/Private/Insights/InsightsManager.h, строка 344 · prototype

```
TSharedRef<SDockTab> UE::Insights::FInsightsManager::SpawnSessionInfoTab(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0974.md#sym-973176)

Комментарий исходника

```
Called to spawn the Session Info major tab.
```

<a id="sym-973288"></a>

## UE::Insights::FInsightsManager::OnSessionInfoTabClosed

Source/Developer/TraceInsights/Private/Insights/InsightsManager.h, строка 347 · prototype

```
void UE::Insights::FInsightsManager::OnSessionInfoTabClosed(TSharedRef<SDockTab> TabBeingClosed)
```

[Разбор связанной реализации](symbols-0974.md#sym-973177)

Комментарий исходника

```
Callback called when the Session Info major tab is closed.
```

<a id="sym-973289"></a>

## UE::Insights::FInsightsManager::Tick

Source/Developer/TraceInsights/Private/Insights/InsightsManager.h, строка 350 · prototype

```
bool UE::Insights::FInsightsManager::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0974.md#sym-973183)

Комментарий исходника

```
Updates this manager, done through FCoreTicker.
```

<a id="sym-973290"></a>

## UE::Insights::FInsightsManager::PollAnalysisInfo

Source/Developer/TraceInsights/Private/Insights/InsightsManager.h, строка 353 · prototype

```
void UE::Insights::FInsightsManager::PollAnalysisInfo()
```

[Разбор связанной реализации](symbols-0974.md#sym-973187)

Комментарий исходника

```
Extract messages from the session
```

<a id="sym-973291"></a>

## UE::Insights::FInsightsManager::OnSessionChanged

Source/Developer/TraceInsights/Private/Insights/InsightsManager.h, строка 355 · prototype

```
void UE::Insights::FInsightsManager::OnSessionChanged()
```

[Разбор связанной реализации](symbols-0974.md#sym-973188)

<a id="sym-973292"></a>

## UE::Insights::FInsightsManager::OnSessionAnalysisCompleted

Source/Developer/TraceInsights/Private/Insights/InsightsManager.h, строка 356 · prototype

```
void UE::Insights::FInsightsManager::OnSessionAnalysisCompleted()
```

[Разбор связанной реализации](symbols-0974.md#sym-973207)

<a id="sym-973293"></a>

## UE::Insights::FInsightsManager::OnSessionSymbolResolverCompleted

Source/Developer/TraceInsights/Private/Insights/InsightsManager.h, строка 357 · prototype

```
void UE::Insights::FInsightsManager::OnSessionSymbolResolverCompleted()
```

[Разбор связанной реализации](symbols-0974.md#sym-973208)

<a id="sym-973294"></a>

## UE::Insights::FInsightsManager::SpawnAndActivateTabs

Source/Developer/TraceInsights/Private/Insights/InsightsManager.h, строка 359 · prototype

```
void UE::Insights::FInsightsManager::SpawnAndActivateTabs()
```

[Разбор связанной реализации](symbols-0974.md#sym-973189)

<a id="sym-973295"></a>

## UE::Insights::FInsightsManager::ActivateTimingInsightsTab

Source/Developer/TraceInsights/Private/Insights/InsightsManager.h, строка 361 · prototype

```
void UE::Insights::FInsightsManager::ActivateTimingInsightsTab()
```

[Разбор связанной реализации](symbols-0974.md#sym-973190)

<a id="sym-973296"></a>

## UE::Insights::FInsightsManager::HandleResponseFileCmd

Source/Developer/TraceInsights/Private/Insights/InsightsManager.h, строка 363 · prototype

```
bool UE::Insights::FInsightsManager::HandleResponseFileCmd(const TCHAR * ResponseFile,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-0974.md#sym-973210)

<a id="sym-973297"></a>

## UE::Insights::FInsightsManager::RegisterTraceControlTab

Source/Developer/TraceInsights/Private/Insights/InsightsManager.h, строка 365 · prototype

```
void UE::Insights::FInsightsManager::RegisterTraceControlTab()
```

[Разбор связанной реализации](symbols-0974.md#sym-973211)

<a id="sym-973298"></a>

## UE::Insights::FInsightsManager::SpawnTraceControlTab

Source/Developer/TraceInsights/Private/Insights/InsightsManager.h, строка 367 · prototype

```
TSharedRef<SDockTab> UE::Insights::FInsightsManager::SpawnTraceControlTab(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0974.md#sym-973212)

<a id="sym-973299"></a>

## UE::Insights::FInsightsManager::OnTraceControlTabClosed

Source/Developer/TraceInsights/Private/Insights/InsightsManager.h, строка 369 · prototype

```
void UE::Insights::FInsightsManager::OnTraceControlTabClosed(TSharedRef<SDockTab> TabBeingClosed)
```

[Разбор связанной реализации](symbols-0974.md#sym-973213)

<a id="sym-973300"></a>

## FInsightsSettings::Defaults

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.cpp, строка 14 · prototype

```
FInsightsSettings FInsightsSettings::Defaults(true)
```

Реализация для этой записи пока не установлена.

<a id="sym-973301"></a>

## FInsightsSettings::FInsightsSettings

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.cpp, строка 18 · function

```
FInsightsSettings::FInsightsSettings(bool bInIsDefault)
```

AST · строки 18–41

```
19 Инициализирует — : bIsDefault(bInIsDefault)
21 Если (!bIsDefault)
23   Вызывает LoadFromConfig()
25 Иначе
27   Вызывает TimersViewInstanceVisibleColumns.Add(TEXT("Count"))
28   Вызывает TimersViewInstanceVisibleColumns.Add(TEXT("TotalInclTime"))
29   Вызывает TimersViewInstanceVisibleColumns.Add(TEXT("TotalExclTime"))
31   Вызывает TimersViewGameFrameVisibleColumns.Add(TEXT("MaxInclTime"))
32   Вызывает TimersViewGameFrameVisibleColumns.Add(TEXT("AverageInclTime"))
33   Вызывает TimersViewGameFrameVisibleColumns.Add(TEXT("MedianInclTime"))
34   Вызывает TimersViewGameFrameVisibleColumns.Add(TEXT("MinInclTime"))
36   Вызывает TimersViewRenderingFrameVisibleColumns.Add(TEXT("MaxInclTime"))
37   Вызывает TimersViewRenderingFrameVisibleColumns.Add(TEXT("AverageInclTime"))
38   Вызывает TimersViewRenderingFrameVisibleColumns.Add(TEXT("MedianInclTime"))
39   Вызывает TimersViewRenderingFrameVisibleColumns.Add(TEXT("MinInclTime"))
```

<a id="sym-973302"></a>

## FInsightsSettings::~FInsightsSettings

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.cpp, строка 45 · function

```
FInsightsSettings::~FInsightsSettings()
```

AST · строки 45–52

```
47 Перебор — for (auto& KV : AllTimingViewSettings)
49   Операция — delete KV.Value
51 Вызывает AllTimingViewSettings.Reset()
```

<a id="sym-973303"></a>

## FInsightsSettings::ResetToDefaults

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.cpp, строка 56 · function

```
void FInsightsSettings::ResetToDefaults()
```

AST · строки 56–67

```
58 Записывает в DefaultZoomLevel значение Defaults.DefaultZoomLevel
59 Записывает в bAutoHideEmptyTracks значение Defaults.bAutoHideEmptyTracks
60 Записывает в bAllowPanningOnScreenEdges значение Defaults.bAllowPanningOnScreenEdges
61 Записывает в bAutoZoomOnFrameSelection значение Defaults.bAutoZoomOnFrameSelection
62 Записывает в AutoScrollFrameAlignment значение Defaults.AutoScrollFrameAlignment
63 Записывает в AutoScrollViewportOffsetPercent значение Defaults.AutoScrollViewportOffsetPercent
64 Записывает в AutoScrollMinDelay значение Defaults.AutoScrollMinDelay
65 Записывает в ThreadsToUseRatio значение Defaults.ThreadsToUseRatio
66 Записывает в bShowFormatInTimerNames значение Defaults.bShowFormatInTimerNames
```

<a id="sym-973304"></a>

## FInsightsSettings::LoadFromConfig

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.cpp, строка 71 · function

```
void FInsightsSettings::LoadFromConfig()
```

AST · строки 71–259

```
73 Если (!FConfigContext::ReadIntoGConfig().Load(TEXT("UnrealInsightsSettings"), SettingsIni))
75   Завершает вызов без значения
78 Объявляет — using namespace UE::Insights;
83 Объявляет — TArray<FString> PersistentTimingViewSettings;
84 Вызывает GConfig->GetArray(TEXT("Insights.PersistentTimingView"), TEXT("Name"), PersistentTimingViewSettings, SettingsIni)
86 Перебор — for (const FString& SettingsName : PersistentTimingViewSettings)
88   Объявляет — FTimingViewSettings& TimingViewSettings = GetOrCreateTimingViewSettings(*SettingsName);
90   Объявляет — const FString Section = FString::Printf(TEXT("Insights.%s.TimingView"), *SettingsName);
94   Вызывает TimingViewSettings.EnumerateToggleOptions([this, &Section](FTimingViewSettings::FToggleOption& Option) { GConfig->GetBool(*Section, Option.Name, Option.bValue, SettingsIni); })
102   Объявляет — TArray<FString> VisibleCpuThreadGroups;
103   Вызывает GConfig->GetArray(*Section, TEXT("VisibleCpuThreadGroups"), VisibleCpuThreadGroups, SettingsIni)
104   Перебор — for (const FString& CpuGroup : VisibleCpuThreadGroups)
106     Вызывает TimingViewSettings.AddCpuThreadGroup(*CpuGroup, true)
109   Объявляет — TArray<FString> HiddenCpuThreadGroups;
110   Вызывает GConfig->GetArray(*Section, TEXT("HiddenCpuThreadGroups"), HiddenCpuThreadGroups, SettingsIni)
111   Перебор — for (const FString& CpuGroup : HiddenCpuThreadGroups)
113     Вызывает TimingViewSettings.AddCpuThreadGroup(*CpuGroup, false)
122 Вызывает GConfig->GetDouble(TEXT("Insights.TimingProfiler"), TEXT("DefaultZoomLevel"), DefaultZoomLevel, SettingsIni)
123 Вызывает GConfig->GetBool(TEXT("Insights.TimingProfiler"), TEXT("bAutoHideEmptyTracks"), bAutoHideEmptyTracks, SettingsIni)
124 Вызывает GConfig->GetBool(TEXT("Insights.TimingProfiler"), TEXT("bAllowPanningOnScreenEdges"), bAllowPanningOnScreenEdges, SettingsIni)
125 Вызывает GConfig->GetDouble(TEXT("Insights.TimingProfiler"), TEXT("ThreadsToUseRatio"), ThreadsToUseRatio, SettingsIni)
126 Вызывает GConfig->GetBool(TEXT("Insights.TimingProfiler"), TEXT("bShowFormatInTimerNames"), bShowFormatInTimerNames, SettingsIni)
127 Вызывает GConfig->GetInt(TEXT("Insights.TimingProfiler"), TEXT("TimingTrackDepthLimit.Min"), TimingTrackDepthLimitMin, SettingsIni)
128 Вызывает GConfig->GetInt(TEXT("Insights.TimingProfiler"), TEXT("TimingTrackDepthLimit.Max"), TimingTrackDepthLimitMax, SettingsIni)
131 Вызывает GConfig->GetBool(TEXT("Insights.TimingProfiler"), TEXT("bAutoScroll"), bAutoScroll, SettingsIni)
132 Объявляет — FString FrameAlignment;
133 Если (GConfig->GetString(TEXT("Insights.TimingProfiler"), TEXT("AutoScrollFrameAlignment"), FrameAlignment, SettingsIni))
135   Вызывает FrameAlignment.TrimStartAndEndInline()
136   Если (FrameAlignment.Equals(TEXT("game"), ESearchCase::IgnoreCase))
138     Операция — static_assert((int32)TraceFrameType_Game == 0, "ETraceFrameType");
139     Записывает в AutoScrollFrameAlignment значение (int32)TraceFrameType_Game
141   Иначе
141     Если (FrameAlignment.Equals(TEXT("rendering"), ESearchCase::IgnoreCase))
143       Операция — static_assert((int32)TraceFrameType_Rendering == 1, "ETraceFrameType");
144       Записывает в AutoScrollFrameAlignment значение (int32)TraceFrameType_Rendering
146     Иначе
148       Записывает в AutoScrollFrameAlignment значение -1
151 Вызывает GConfig->GetDouble(TEXT("Insights.TimingProfiler"), TEXT("AutoScrollViewportOffsetPercent"), AutoScrollViewportOffsetPercent, SettingsIni)
152 Вызывает GConfig->GetDouble(TEXT("Insights.TimingProfiler"), TEXT("AutoScrollMinDelay"), AutoScrollMinDelay, SettingsIni)
157 Вызывает GConfig->GetBool(TEXT("Insights.TimingProfiler.FramesView"), TEXT("bShowUpperThresholdLine"), bShowUpperThresholdLine, SettingsIni)
158 Вызывает GConfig->GetBool(TEXT("Insights.TimingProfiler.FramesView"), TEXT("bShowLowerThresholdLine"), bShowLowerThresholdLine, SettingsIni)
160 Объявляет — static constexpr double MinThresholdTime = 0.001;
161 Объявляет — static constexpr double MaxThresholdTime = 1.0;
163 Объявляет — FString UpperThreshold;
164 Если (GConfig->GetString(TEXT("Insights.TimingProfiler.FramesView"), TEXT("UpperThreshold"), UpperThreshold, SettingsIni))
166   Если (UpperThreshold.IsEmpty())
168     Записывает в UpperThreshold значение TEXT("30 fps")
170   Если (UpperThreshold.EndsWith(TEXT("fps")))
172     Объявляет — double FPS = FCString::Atof(*UpperThreshold);
173     Записывает в UpperThresholdTime значение 1.0 / FMath::Clamp(FPS, 1.0 / MaxThresholdTime, 1.0 / MinThresholdTime)
174     Записывает в bShowUpperThresholdAsFps значение true
176   Иначе
178     Объявляет — double Time = FCString::Atof(*UpperThreshold);
179     Записывает в UpperThresholdTime значение FMath::Clamp(Time, MinThresholdTime, MaxThresholdTime)
180     Записывает в bShowUpperThresholdAsFps значение false
184 Объявляет — FString LowerThreshold;
185 Если (GConfig->GetString(TEXT("Insights.TimingProfiler.FramesView"), TEXT("LowerThreshold"), LowerThreshold, SettingsIni))
187   Если (LowerThreshold.IsEmpty())
189     Записывает в LowerThreshold значение TEXT("60 fps")
191   Если (LowerThreshold.EndsWith(TEXT("fps")))
193     Объявляет — double FPS = FCString::Atof(*LowerThreshold);
194     Записывает в LowerThresholdTime значение 1.0 / FMath::Clamp(FPS, 1.0 / MaxThresholdTime, 1.0 / MinThresholdTime)
195     Записывает в bShowLowerThresholdAsFps значение true
197   Иначе
199     Объявляет — double Time = FCString::Atof(*LowerThreshold);
200     Записывает в LowerThresholdTime значение FMath::Clamp(Time, MinThresholdTime, MaxThresholdTime)
201     Записывает в bShowLowerThresholdAsFps значение false
205 Вызывает GConfig->GetBool(TEXT("Insights.TimingProfiler.FramesView"), TEXT("bAutoZoomOnFrameSelection"), bAutoZoomOnFrameSelection, SettingsIni)
210 Вызывает GConfig->GetBool(TEXT("Insights.TimingProfiler.MainGraph"), TEXT("ShowPoints"), bTimingViewMainGraphShowPoints, SettingsIni)
211 Вызывает GConfig->GetBool(TEXT("Insights.TimingProfiler.MainGraph"), TEXT("ShowPointsWithBorder"), bTimingViewMainGraphShowPointsWithBorder, SettingsIni)
212 Вызывает GConfig->GetBool(TEXT("Insights.TimingProfiler.MainGraph"), TEXT("ShowConnectedLines"), bTimingViewMainGraphShowConnectedLines, SettingsIni)
213 Вызывает GConfig->GetBool(TEXT("Insights.TimingProfiler.MainGraph"), TEXT("ShowPolygons"), bTimingViewMainGraphShowPolygons, SettingsIni)
214 Вызывает GConfig->GetBool(TEXT("Insights.TimingProfiler.MainGraph"), TEXT("ShowEventDuration"), bTimingViewMainGraphShowEventDuration, SettingsIni)
215 Вызывает GConfig->GetBool(TEXT("Insights.TimingProfiler.MainGraph"), TEXT("ShowBars"), bTimingViewMainGraphShowBars, SettingsIni)
216 Вызывает GConfig->GetBool(TEXT("Insights.TimingProfiler.MainGraph"), TEXT("ShowGameFrames"), bTimingViewMainGraphShowGameFrames, SettingsIni)
217 Вызывает GConfig->GetBool(TEXT("Insights.TimingProfiler.MainGraph"), TEXT("ShowRenderingFrame"), bTimingViewMainGraphShowRenderingFrames, SettingsIni)
222 Вызывает GConfig->GetArray(TEXT("Insights.TimingProfiler.TimersView"), TEXT("InstanceColumns"), TimersViewInstanceVisibleColumns, SettingsIni)
223 Вызывает GConfig->GetArray(TEXT("Insights.TimingProfiler.TimersView"), TEXT("GameFrameColumns"), TimersViewGameFrameVisibleColumns, SettingsIni)
224 Вызывает GConfig->GetArray(TEXT("Insights.TimingProfiler.TimersView"), TEXT("RenderingFrameColumns"), TimersViewRenderingFrameVisibleColumns, SettingsIni)
226 Вызывает GConfig->GetInt(TEXT("Insights.TimingProfiler.TimersView"), TEXT("AggregationMode"), TimersViewAggregationMode, SettingsIni)
228 Вызывает GConfig->GetInt(TEXT("Insights.TimingProfiler.TimersView"), TEXT("GroupingMode"), TimersViewGroupingMode, SettingsIni)
229 Вызывает GConfig->GetBool(TEXT("Insights.TimingProfiler.TimersView"), TEXT("ShowGpuTimers"), bTimersViewShowGpuTimers, SettingsIni)
230 Вызывает GConfig->GetBool(TEXT("Insights.TimingProfiler.TimersView"), TEXT("ShowVerseSamplingTimers"), bTimersViewShowVerseSamplingTimers, SettingsIni)
231 Вызывает GConfig->GetBool(TEXT("Insights.TimingProfiler.TimersView"), TEXT("ShowCpuTimers"), bTimersViewShowCpuTimers, SettingsIni)
232 Вызывает GConfig->GetBool(TEXT("Insights.TimingProfiler.TimersView"), TEXT("ShowCpuSamplingTimers"), bTimersViewShowCpuSamplingTimers, SettingsIni)
233 Вызывает GConfig->GetBool(TEXT("Insights.TimingProfiler.TimersView"), TEXT("ShowZeroCountTimers"), bTimersViewShowZeroCountTimers, SettingsIni)
239 Объявляет — int32 FrameTypeInt = (int32)GoToFrameType;
240 Вызывает GConfig->GetInt(TEXT("Insights.GoToFrame"), TEXT("FrameType"), FrameTypeInt, SettingsIni)
241 Записывает в GoToFrameType значение (ETraceFrameType)FrameTypeInt
243 Вызывает GConfig->GetInt64(TEXT("Insights.GoToFrame"), TEXT("FrameNumber"), GoToFrameFrameNumber, SettingsIni)
244 Вызывает GConfig->GetBool(TEXT("Insights.GoToFrame"), TEXT("bZoomTimingView"), bGoToFrameZoomTimingView, SettingsIni)
245 Вызывает GConfig->GetBool(TEXT("Insights.GoToFrame"), TEXT("bSelectTimeRange"), bGoToFrameSelectTimeRange, SettingsIni)
250 Вызывает GConfig->GetDouble(TEXT("Insights.GoToTime"), TEXT("Time"), GoToTimeTime, SettingsIni)
251 Вызывает GConfig->GetDouble(TEXT("Insights.GoToTime"), TEXT("TimeRangeDuration"), GoToTimeTimeRangeDuration, SettingsIni)
252 Вызывает GConfig->GetBool(TEXT("Insights.GoToTime"), TEXT("bZoomTimingView"), bGoToTimeZoomTimingView, SettingsIni)
253 Вызывает GConfig->GetBool(TEXT("Insights.GoToTime"), TEXT("bSelectTimeRange"), bGoToTimeSelectTimeRange, SettingsIni)
257 Вызывает GConfig->GetString(TEXT("Insights"), TEXT("SourceFilesSearchPath"), SourceFilesSearchPath, SettingsIni)
258 Вызывает GConfig->GetArray(TEXT("Insights"), TEXT("SymbolSearchPaths"), SymbolSearchPaths, SettingsIni)
```

<a id="sym-973305"></a>

## FInsightsSettings::LoadFromConfig::__anon8019988e0102

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.cpp, строка 95 · function

```
FInsightsSettings::LoadFromConfig::__anon8019988e0102(FTimingViewSettings::FToggleOption& Option)
```

Лямбда AST · строки 95–97

```
94 Захват лямбды — [this, &Section]
96 Вызывает GConfig->GetBool(*Section, Option.Name, Option.bValue, SettingsIni)
```

<a id="sym-973306"></a>

## FInsightsSettings::SaveToConfig

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.cpp, строка 263 · function

```
void FInsightsSettings::SaveToConfig()
```

AST · строки 263–418

```
265 Объявляет — using namespace UE::Insights;
270 Объявляет — TArray<FString> PersistentTimingViewSettings;
271 Перебор — for (auto& KV : AllTimingViewSettings)
273   Вызывает PersistentTimingViewSettings.Add(KV.Key.ToString())
275 Вызывает GConfig->SetArray(TEXT("Insights.PersistentTimingView"), TEXT("Name"), PersistentTimingViewSettings, SettingsIni)
277 Перебор — for (auto& KV : AllTimingViewSettings)
279   Объявляет — FTimingViewSettings& TimingViewSettings = *KV.Value;
280   Объявляет — FString SettingsName = TimingViewSettings.GetName().ToString();
282   Объявляет — const FString Section = FString::Printf(TEXT("Insights.%s.TimingView"), *SettingsName);
286   Вызывает TimingViewSettings.EnumerateToggleOptions([this, &Section](const FTimingViewSettings::FToggleOption& Option) { GConfig->SetBool(*Section, Option.Name, Option.bValue, SettingsIni); })
294   Объявляет — const bool bShowAllCpuTracks = TimingViewSettings.IsToggleOptionEnabled(FTimingViewSettings::Option_ShowAllCpuTracks);
296   Объявляет — TArray<FString> VisibleCpuThreadGroups;
297   Объявляет — TArray<FString> HiddenCpuThreadGroups;
298   Вызывает TimingViewSettings.EnumerateCpuThreadGroups([this, bShowAllCpuTracks, &VisibleCpuThreadGroups, &HiddenCpuThreadGroups](const FString& GroupName, bool bIsVisible) { if (bIsVisible != bShowAllCpuTracks) { if (bIsVisible) { VisibleCpuThreadGroups.Add(GroupName); } else { HiddenCpuThreadGroups.Add(GroupName); } } })
312   Вызывает GConfig->SetArray(*Section, TEXT("VisibleCpuThreadGroups"), VisibleCpuThreadGroups, SettingsIni)
313   Вызывает GConfig->SetArray(*Section, TEXT("HiddenCpuThreadGroups"), HiddenCpuThreadGroups, SettingsIni)
321 Вызывает GConfig->SetDouble(TEXT("Insights.TimingProfiler"), TEXT("DefaultZoomLevel"), DefaultZoomLevel, SettingsIni)
322 Вызывает GConfig->SetBool(TEXT("Insights.TimingProfiler"), TEXT("bAutoHideEmptyTracks"), bAutoHideEmptyTracks, SettingsIni)
323 Вызывает GConfig->SetBool(TEXT("Insights.TimingProfiler"), TEXT("bAllowPanningOnScreenEdges"), bAllowPanningOnScreenEdges, SettingsIni)
324 Вызывает GConfig->SetDouble(TEXT("Insights.TimingProfiler"), TEXT("ThreadsToUseRatio"), ThreadsToUseRatio, SettingsIni)
325 Вызывает GConfig->SetBool(TEXT("Insights.TimingProfiler"), TEXT("bShowFormatInTimerNames"), bShowFormatInTimerNames, SettingsIni)
326 Вызывает GConfig->SetInt(TEXT("Insights.TimingProfiler"), TEXT("TimingTrackDepthLimit.Min"), TimingTrackDepthLimitMin, SettingsIni)
327 Вызывает GConfig->SetInt(TEXT("Insights.TimingProfiler"), TEXT("TimingTrackDepthLimit.Max"), TimingTrackDepthLimitMax, SettingsIni)
330 Вызывает GConfig->SetBool(TEXT("Insights.TimingProfiler"), TEXT("bAutoScroll"), bAutoScroll, SettingsIni)
331 Объявляет — const TCHAR* FrameAlignment = (AutoScrollFrameAlignment == 0) ? TEXT("game") : (AutoScrollFrameAlignment == 1) ? TEXT("rendering") : TEXT("none");
332 Вызывает GConfig->SetString(TEXT("Insights.TimingProfiler"), TEXT("AutoScrollFrameAlignment"), FrameAlignment, SettingsIni)
333 Вызывает GConfig->SetDouble(TEXT("Insights.TimingProfiler"), TEXT("AutoScrollViewportOffsetPercent"), AutoScrollViewportOffsetPercent, SettingsIni)
334 Вызывает GConfig->SetDouble(TEXT("Insights.TimingProfiler"), TEXT("AutoScrollMinDelay"), AutoScrollMinDelay, SettingsIni)
339 Вызывает GConfig->SetBool(TEXT("Insights.TimingProfiler.FramesView"), TEXT("bShowUpperThresholdLine"), bShowUpperThresholdLine, SettingsIni)
340 Вызывает GConfig->SetBool(TEXT("Insights.TimingProfiler.FramesView"), TEXT("bShowLowerThresholdLine"), bShowLowerThresholdLine, SettingsIni)
342 Если (bShowUpperThresholdAsFps)
344   Объявляет — FString UpperThreshold = FString::Printf(TEXT("%g fps"), 1.0 / UpperThresholdTime);
345   Вызывает GConfig->SetString(TEXT("Insights.TimingProfiler.FramesView"), TEXT("UpperThreshold"), *UpperThreshold, SettingsIni)
347 Иначе
349   Объявляет — FString UpperThreshold = FString::Printf(TEXT("%g"), UpperThresholdTime);
350   Вызывает GConfig->SetString(TEXT("Insights.TimingProfiler.FramesView"), TEXT("UpperThreshold"), *UpperThreshold, SettingsIni)
353 Если (bShowLowerThresholdAsFps)
355   Объявляет — FString LowerThreshold = FString::Printf(TEXT("%g fps"), 1.0 / LowerThresholdTime);
356   Вызывает GConfig->SetString(TEXT("Insights.TimingProfiler.FramesView"), TEXT("LowerThreshold"), *LowerThreshold, SettingsIni)
358 Иначе
360   Объявляет — FString LowerThreshold = FString::Printf(TEXT("%g"), LowerThresholdTime);
361   Вызывает GConfig->SetString(TEXT("Insights.TimingProfiler.FramesView"), TEXT("LowerThreshold"), *LowerThreshold, SettingsIni)
364 Вызывает GConfig->SetBool(TEXT("Insights.TimingProfiler.FramesView"), TEXT("bAutoZoomOnFrameSelection"), bAutoZoomOnFrameSelection, SettingsIni)
369 Вызывает GConfig->SetBool(TEXT("Insights.TimingProfiler.MainGraph"), TEXT("ShowPoints"), bTimingViewMainGraphShowPoints, SettingsIni)
370 Вызывает GConfig->SetBool(TEXT("Insights.TimingProfiler.MainGraph"), TEXT("ShowPointsWithBorder"), bTimingViewMainGraphShowPointsWithBorder, SettingsIni)
371 Вызывает GConfig->SetBool(TEXT("Insights.TimingProfiler.MainGraph"), TEXT("ShowConnectedLines"), bTimingViewMainGraphShowConnectedLines, SettingsIni)
372 Вызывает GConfig->SetBool(TEXT("Insights.TimingProfiler.MainGraph"), TEXT("ShowPolygons"), bTimingViewMainGraphShowPolygons, SettingsIni)
373 Вызывает GConfig->SetBool(TEXT("Insights.TimingProfiler.MainGraph"), TEXT("ShowEventDuration"), bTimingViewMainGraphShowEventDuration, SettingsIni)
374 Вызывает GConfig->SetBool(TEXT("Insights.TimingProfiler.MainGraph"), TEXT("ShowBars"), bTimingViewMainGraphShowBars, SettingsIni)
375 Вызывает GConfig->SetBool(TEXT("Insights.TimingProfiler.MainGraph"), TEXT("ShowGameFrames"), bTimingViewMainGraphShowGameFrames, SettingsIni)
376 Вызывает GConfig->SetBool(TEXT("Insights.TimingProfiler.MainGraph"), TEXT("ShowRenderingFrame"), bTimingViewMainGraphShowRenderingFrames, SettingsIni)
381 Вызывает GConfig->SetArray(TEXT("Insights.TimingProfiler.TimersView"), TEXT("InstanceColumns"), TimersViewInstanceVisibleColumns, SettingsIni)
382 Вызывает GConfig->SetArray(TEXT("Insights.TimingProfiler.TimersView"), TEXT("GameFrameColumns"), TimersViewGameFrameVisibleColumns, SettingsIni)
383 Вызывает GConfig->SetArray(TEXT("Insights.TimingProfiler.TimersView"), TEXT("RenderingFrameColumns"), TimersViewRenderingFrameVisibleColumns, SettingsIni)
385 Вызывает GConfig->SetInt(TEXT("Insights.TimingProfiler.TimersView"), TEXT("AggregationMode"), TimersViewAggregationMode, SettingsIni)
387 Вызывает GConfig->SetInt(TEXT("Insights.TimingProfiler.TimersView"), TEXT("GroupingMode"), TimersViewGroupingMode, SettingsIni)
388 Вызывает GConfig->SetBool(TEXT("Insights.TimingProfiler.TimersView"), TEXT("ShowGpuTimers"), bTimersViewShowGpuTimers, SettingsIni)
389 Вызывает GConfig->SetBool(TEXT("Insights.TimingProfiler.TimersView"), TEXT("ShowVerseSamplingTimers"), bTimersViewShowVerseSamplingTimers, SettingsIni)
390 Вызывает GConfig->SetBool(TEXT("Insights.TimingProfiler.TimersView"), TEXT("ShowCpuTimers"), bTimersViewShowCpuTimers, SettingsIni)
391 Вызывает GConfig->SetBool(TEXT("Insights.TimingProfiler.TimersView"), TEXT("ShowCpuSamplingTimers"), bTimersViewShowCpuSamplingTimers, SettingsIni)
392 Вызывает GConfig->SetBool(TEXT("Insights.TimingProfiler.TimersView"), TEXT("ShowZeroCountTimers"), bTimersViewShowZeroCountTimers, SettingsIni)
397 Вызывает GConfig->SetInt(TEXT("Insights.GoToFrame"), TEXT("FrameType"), (int32)GoToFrameType, SettingsIni)
398 Вызывает GConfig->SetString(TEXT("Insights.GoToFrame"), TEXT("FrameNumber"), *FString::Printf(TEXT("%lld"), GoToFrameFrameNumber), SettingsIni)
399 Вызывает GConfig->SetBool(TEXT("Insights.GoToFrame"), TEXT("bZoomTimingView"), bGoToFrameZoomTimingView, SettingsIni)
400 Вызывает GConfig->SetBool(TEXT("Insights.GoToFrame"), TEXT("bSelectTimeRange"), bGoToFrameSelectTimeRange, SettingsIni)
405 Вызывает GConfig->SetDouble(TEXT("Insights.GoToTime"), TEXT("Time"), GoToTimeTime, SettingsIni)
406 Вызывает GConfig->SetDouble(TEXT("Insights.GoToTime"), TEXT("TimeRangeDuration"), GoToTimeTimeRangeDuration, SettingsIni)
407 Вызывает GConfig->SetBool(TEXT("Insights.GoToTime"), TEXT("bZoomTimingView"), bGoToTimeZoomTimingView, SettingsIni)
408 Вызывает GConfig->SetBool(TEXT("Insights.GoToTime"), TEXT("bSelectTimeRange"), bGoToTimeSelectTimeRange, SettingsIni)
412 Вызывает GConfig->SetString(TEXT("Insights"), TEXT("SourceFilesSearchPath"), *SourceFilesSearchPath, SettingsIni)
413 Вызывает GConfig->SetArray(TEXT("Insights"), TEXT("SymbolSearchPaths"), SymbolSearchPaths, SettingsIni)
417 Вызывает GConfig->Flush(false, SettingsIni)
```

<a id="sym-973307"></a>

## FInsightsSettings::SaveToConfig::__anon8019988e0202

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.cpp, строка 287 · function

```
FInsightsSettings::SaveToConfig::__anon8019988e0202(const FTimingViewSettings::FToggleOption& Option)
```

Лямбда AST · строки 287–289

```
286 Захват лямбды — [this, &Section]
288 Вызывает GConfig->SetBool(*Section, Option.Name, Option.bValue, SettingsIni)
```

<a id="sym-973308"></a>

## FInsightsSettings::SaveToConfig::__anon8019988e0302

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.cpp, строка 299 · function

```
FInsightsSettings::SaveToConfig::__anon8019988e0302(const FString& GroupName, bool bIsVisible)
```

Лямбда AST · строки 299–311

```
298 Захват лямбды — [this, bShowAllCpuTracks, &VisibleCpuThreadGroups, &HiddenCpuThreadGroups]
300 Если (bIsVisible != bShowAllCpuTracks)
302   Если (bIsVisible)
304     Вызывает VisibleCpuThreadGroups.Add(GroupName)
306   Иначе
308     Вызывает HiddenCpuThreadGroups.Add(GroupName)
```

<a id="sym-973309"></a>

## UE::Insights::FTimingViewSettings::FTimingViewSettings

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 26 · function

```
UE::Insights::FTimingViewSettings::FTimingViewSettings()
```

Передаёт управление RegisterDefaultToggleOptions без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 26–29

```
28 Вызывает RegisterDefaultToggleOptions()
```

<a id="sym-973310"></a>

## UE::Insights::FTimingViewSettings::FTimingViewSettings

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 31 · function

```
UE::Insights::FTimingViewSettings::FTimingViewSettings(const FName & InName)
```

AST · строки 31–35

```
32 Инициализирует — : TimingViewName(InName)
34 Вызывает RegisterDefaultToggleOptions()
```

<a id="sym-973311"></a>

## UE::Insights::FTimingViewSettings::~FTimingViewSettings

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 37 · prototype

```
UE::Insights::FTimingViewSettings::~FTimingViewSettings()
```

Явное объявление · строки 37–37

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-973312"></a>

## UE::Insights::FTimingViewSettings::Reset

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 39 · function

```
void UE::Insights::FTimingViewSettings::Reset()
```

AST · строки 39–43

```
41 Вызывает ResetToggleOptions()
42 Вызывает ResetCpuThreadGroups()
```

<a id="sym-973313"></a>

## UE::Insights::FTimingViewSettings::GetName

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 45 · function

```
const FName & UE::Insights::FTimingViewSettings::GetName() const
```

Границы Ctags · строки 45–48

```
47 Возвращает TimingViewName
```

<a id="sym-973314"></a>

## UE::Insights::FTimingViewSettings::GetToggleOptions

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 53 · function

```
const FToggleOptionsMap & UE::Insights::FTimingViewSettings::GetToggleOptions() const
```

Границы Ctags · строки 53–56

```
55 Возвращает ToggleOptions
```

<a id="sym-973315"></a>

## UE::Insights::FTimingViewSettings::GetToggleOptions

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 57 · function

```
FToggleOptionsMap & UE::Insights::FTimingViewSettings::GetToggleOptions()
```

Границы Ctags · строки 57–60

```
59 Возвращает ToggleOptions
```

<a id="sym-973316"></a>

## UE::Insights::FTimingViewSettings::EnumerateToggleOptions

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 62 · function

```
void UE::Insights::FTimingViewSettings::EnumerateToggleOptions(TFunctionRef<void (const FToggleOption & Option)> Callback) const
```

AST · строки 62–68

```
64 Перебор — for (const auto& KV : ToggleOptions)
66   Вызывает Callback(KV.Value)
```

<a id="sym-973317"></a>

## UE::Insights::FTimingViewSettings::EnumerateToggleOptions

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 69 · function

```
void UE::Insights::FTimingViewSettings::EnumerateToggleOptions(TFunctionRef<void (FToggleOption & Option)> Callback)
```

AST · строки 69–75

```
71 Перебор — for (auto& KV : ToggleOptions)
73   Вызывает Callback(KV.Value)
```

<a id="sym-973318"></a>

## UE::Insights::FTimingViewSettings::IsToggleOptionRegistered

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 77 · function

```
bool UE::Insights::FTimingViewSettings::IsToggleOptionRegistered(const TCHAR * Key) const
```

Возвращает результат ToggleOptions.Contains с аргументами Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–80

```
79 Возвращает ToggleOptions.Contains(Key)
```

<a id="sym-973319"></a>

## UE::Insights::FTimingViewSettings::RegisterToggleOptions

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 81 · function

```
void UE::Insights::FTimingViewSettings::RegisterToggleOptions(const TCHAR * Name,bool bDefaultValue=false)
```

Передаёт управление ToggleOptions.Add с аргументами Name, FToggleOption{ Name, bDefaultValue, bDefaultValue }. Сам вызов записан как отдельная инструкция.

AST · строки 81–84

```
83 Вызывает ToggleOptions.Add(Name, FToggleOption{ Name, bDefaultValue, bDefaultValue })
```

<a id="sym-973320"></a>

## UE::Insights::FTimingViewSettings::GetDefaultToggleOptionValue

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 86 · function

```
bool UE::Insights::FTimingViewSettings::GetDefaultToggleOptionValue(const TCHAR * Key) const
```

AST · строки 86–90

```
88 Объявляет — const FToggleOption* Found = ToggleOptions.Find(Key);
89 Возвращает Found && Found->bDefaultValue
```

<a id="sym-973321"></a>

## UE::Insights::FTimingViewSettings::IsToggleOptionEnabled

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 91 · function

```
bool UE::Insights::FTimingViewSettings::IsToggleOptionEnabled(const TCHAR * Key) const
```

AST · строки 91–95

```
93 Объявляет — const FToggleOption* Found = ToggleOptions.Find(Key);
94 Возвращает Found && Found->bValue
```

<a id="sym-973322"></a>

## UE::Insights::FTimingViewSettings::SetToggleOption

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 96 · function

```
void UE::Insights::FTimingViewSettings::SetToggleOption(const TCHAR * Key,bool bValue)
```

AST · строки 96–103

```
98 Объявляет — const FToggleOption* Found = ToggleOptions.Find(Key);
99 Если (Found)
101   Записывает в Found->bValue значение bValue
```

<a id="sym-973323"></a>

## UE::Insights::FTimingViewSettings::ResetToggleOptions

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 104 · function

```
void UE::Insights::FTimingViewSettings::ResetToggleOptions()
```

AST · строки 104–110

```
106 Перебор — for (auto& KV : ToggleOptions)
108   Записывает в KV.Value.bValue значение KV.Value.bDefaultValue
```

<a id="sym-973324"></a>

## UE::Insights::FTimingViewSettings::EnumerateCpuThreadGroups

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 115 · function

```
void UE::Insights::FTimingViewSettings::EnumerateCpuThreadGroups(TFunctionRef<void (const FString & Name,bool bIsVisible)> Callback) const
```

AST · строки 115–121

```
117 Перебор — for (const auto& KV : CpuThreadGroups)
119   Вызывает Callback(KV.Key, KV.Value)
```

<a id="sym-973325"></a>

## UE::Insights::FTimingViewSettings::IsCpuThreadGroupVisible

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 123 · function

```
bool UE::Insights::FTimingViewSettings::IsCpuThreadGroupVisible(const TCHAR * GroupName) const
```

AST · строки 123–127

```
125 Объявляет — const bool* Found = CpuThreadGroups.Find(FString(GroupName));
126 Возвращает Found && *Found
```

<a id="sym-973326"></a>

## UE::Insights::FTimingViewSettings::HasCpuThreadGroup

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 128 · function

```
bool UE::Insights::FTimingViewSettings::HasCpuThreadGroup(const TCHAR * GroupName) const
```

AST · строки 128–131

```
130 Возвращает CpuThreadGroups.Contains(FString(GroupName))
```

<a id="sym-973327"></a>

## UE::Insights::FTimingViewSettings::AddCpuThreadGroup

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 132 · function

```
void UE::Insights::FTimingViewSettings::AddCpuThreadGroup(const TCHAR * GroupName,bool bIsVisible)
```

AST · строки 132–135

```
134 Вызывает CpuThreadGroups.Add(FString(GroupName), bIsVisible)
```

<a id="sym-973328"></a>

## UE::Insights::FTimingViewSettings::RemoveCpuThreadGroup

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 136 · function

```
void UE::Insights::FTimingViewSettings::RemoveCpuThreadGroup(const TCHAR * GroupName)
```

AST · строки 136–139

```
138 Вызывает CpuThreadGroups.Remove(FString(GroupName))
```

<a id="sym-973329"></a>

## UE::Insights::FTimingViewSettings::ResetCpuThreadGroups

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 140 · function

```
void UE::Insights::FTimingViewSettings::ResetCpuThreadGroups()
```

Передаёт управление CpuThreadGroups.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 140–143

```
142 Вызывает CpuThreadGroups.Reset()
```

<a id="sym-973330"></a>

## UE::Insights::FTimingViewSettings::RegisterDefaultToggleOptions

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 148 · function

```
void UE::Insights::FTimingViewSettings::RegisterDefaultToggleOptions()
```

AST · строки 148–169

```
150 Вызывает RegisterToggleOptions(Option_ShowAllGpuTracks, true)
151 Вызывает RegisterToggleOptions(Option_ShowGpuWorkTracks, true)
152 Вызывает RegisterToggleOptions(Option_ShowGpuWorkOverlays, true)
153 Вызывает RegisterToggleOptions(Option_ShowGpuWorkExtendedLines, true)
154 Вызывает RegisterToggleOptions(Option_ShowGpuFencesRelations, true)
155 Вызывает RegisterToggleOptions(Option_ShowGpuFencesTracks, false)
156 Вызывает RegisterToggleOptions(Option_ShowGpuFencesExtendedLines, true)
158 Вызывает RegisterToggleOptions(Option_ShowAllVerseTracks, true)
160 Вызывает RegisterToggleOptions(Option_ShowAllCpuTracks, true)
162 Вызывает RegisterToggleOptions(Option_ShowAllCpuSamplingTracks, true)
164 Вызывает RegisterToggleOptions(Option_ShowCpuCoreTracks, true)
165 Вызывает RegisterToggleOptions(Option_ShowContextSwitches, true)
166 Вызывает RegisterToggleOptions(Option_ShowContextSwitchOverlays, true)
167 Вызывает RegisterToggleOptions(Option_ShowContextSwitchExtendedLines, true)
168 Вызывает RegisterToggleOptions(Option_ShowNonTargetProcessEvents, true)
```

<a id="sym-973331"></a>

## FInsightsSettings::FInsightsSettings

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 231 · prototype

```
FInsightsSettings::FInsightsSettings(bool bInIsDefault=false)
```

[Разбор связанной реализации](symbols-0974.md#sym-973301)

<a id="sym-973332"></a>

## FInsightsSettings::~FInsightsSettings

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 232 · prototype

```
FInsightsSettings::~FInsightsSettings()
```

[Разбор связанной реализации](symbols-0974.md#sym-973302)

<a id="sym-973333"></a>

## FInsightsSettings::LoadFromConfig

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 234 · prototype

```
void FInsightsSettings::LoadFromConfig()
```

[Разбор связанной реализации](symbols-0974.md#sym-973304)

<a id="sym-973334"></a>

## FInsightsSettings::SaveToConfig

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 235 · prototype

```
void FInsightsSettings::SaveToConfig()
```

[Разбор связанной реализации](symbols-0974.md#sym-973306)

<a id="sym-973335"></a>

## FInsightsSettings::GetDefaults

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 237 · function

```
const FInsightsSettings & FInsightsSettings::GetDefaults() const
```

Границы Ctags · строки 237–240

```
239 Возвращает Defaults
```

<a id="sym-973336"></a>

## FInsightsSettings::ResetToDefaults

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 242 · prototype

```
void FInsightsSettings::ResetToDefaults()
```

[Разбор связанной реализации](symbols-0974.md#sym-973303)

<a id="sym-973337"></a>

## FInsightsSettings::EnterEditMode

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 244 · function

```
void FInsightsSettings::EnterEditMode()
```

Выполняет присваивание bIsEditing из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 244–247

```
246 Записывает в bIsEditing значение true
```

<a id="sym-973338"></a>

## FInsightsSettings::ExitEditMode

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 249 · function

```
void FInsightsSettings::ExitEditMode()
```

Выполняет присваивание bIsEditing из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 249–252

```
251 Записывает в bIsEditing значение false
```

<a id="sym-973339"></a>

## FInsightsSettings::IsEditing

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 254 · function

```
const bool FInsightsSettings::IsEditing() const
```

AST · строки 254–257

```
256 Возвращает bIsEditing
```

<a id="sym-973340"></a>

## FInsightsSettings::GetOrCreateTimingViewSettings

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 264 · function

```
UE::Insights::FTimingViewSettings & FInsightsSettings::GetOrCreateTimingViewSettings(const FName & TimingViewName)
```

Границы Ctags · строки 264–274

```
266 Объявляет — UE::Insights::FTimingViewSettings** Found = AllTimingViewSettings.Find(TimingViewName);
267 Если (Found)
269   Возвращает **Found
271 Объявляет — UE::Insights::FTimingViewSettings* NewTimingViewSettings = new UE::Insights::FTimingViewSettings(TimingViewName);
272 Вызывает AllTimingViewSettings.Add(TimingViewName, NewTimingViewSettings)
273 Возвращает *NewTimingViewSettings
```

<a id="sym-973341"></a>

## FInsightsSettings::GetTimingViewSettings

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 276 · function

```
UE::Insights::FTimingViewSettings & FInsightsSettings::GetTimingViewSettings(const FName & TimingViewName)
```

Границы Ctags · строки 276–284

```
278 Объявляет — UE::Insights::FTimingViewSettings** Found = AllTimingViewSettings.Find(TimingViewName);
279 Если (Found)
281   Возвращает **Found
283 Возвращает DefaultTimingViewSettings
```

<a id="sym-973342"></a>

## FInsightsSettings::GetTimingViewSettings

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 285 · function

```
const UE::Insights::FTimingViewSettings & FInsightsSettings::GetTimingViewSettings(const FName & TimingViewName) const
```

Границы Ctags · строки 285–293

```
287 Объявляет — UE::Insights::FTimingViewSettings*const* Found = AllTimingViewSettings.Find(TimingViewName);
288 Если (Found)
290   Возвращает **Found
292 Возвращает DefaultTimingViewSettings
```

<a id="sym-973343"></a>

## FInsightsSettings::ResetTimingViewSettings

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 295 · function

```
void FInsightsSettings::ResetTimingViewSettings(const FName & TimingViewName)
```

AST · строки 295–299

```
297 Вызывает GetTimingViewSettings(TimingViewName).Reset()
298 Вызывает SaveToConfig()
```

<a id="sym-973344"></a>

## FInsightsSettings::SetAndSaveTimingViewToggleOption

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 301 · function

```
void FInsightsSettings::SetAndSaveTimingViewToggleOption(const FName & TimingViewName,const TCHAR * Key,bool bNewValue)
```

AST · строки 301–310

```
303 Объявляет — UE::Insights::FTimingViewSettings& TimingViewSettings = GetTimingViewSettings(TimingViewName);
304 Объявляет — bool bOldValue = TimingViewSettings.IsToggleOptionEnabled(Key);
305 Если (bNewValue != bOldValue)
307   Вызывает TimingViewSettings.SetToggleOption(Key, bNewValue)
308   Вызывает SaveToConfig()
```

<a id="sym-973345"></a>

## FInsightsSettings::AddAndSaveTimingViewCpuThreadGroup

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 312 · function

```
void FInsightsSettings::AddAndSaveTimingViewCpuThreadGroup(const FName & TimingViewName,const TCHAR * GroupName,bool bIsVisible)
```

AST · строки 312–317

```
314 Объявляет — UE::Insights::FTimingViewSettings& TimingViewSettings = GetTimingViewSettings(TimingViewName);
315 Вызывает TimingViewSettings.AddCpuThreadGroup(GroupName, bIsVisible)
316 Вызывает SaveToConfig()
```

<a id="sym-973346"></a>

## FInsightsSettings::RemoveAndSaveTimingViewCpuThreadGroup

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 318 · function

```
void FInsightsSettings::RemoveAndSaveTimingViewCpuThreadGroup(const FName & TimingViewName,const TCHAR * GroupName)
```

AST · строки 318–323

```
320 Объявляет — UE::Insights::FTimingViewSettings& TimingViewSettings = GetTimingViewSettings(TimingViewName);
321 Вызывает TimingViewSettings.RemoveCpuThreadGroup(GroupName)
322 Вызывает SaveToConfig()
```

<a id="sym-973347"></a>

## FInsightsSettings::ResetAndSaveTimingViewCpuThreadGroups

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 324 · function

```
void FInsightsSettings::ResetAndSaveTimingViewCpuThreadGroups(const FName & TimingViewName)
```

AST · строки 324–329

```
326 Объявляет — UE::Insights::FTimingViewSettings& TimingViewSettings = GetTimingViewSettings(TimingViewName);
327 Вызывает TimingViewSettings.ResetCpuThreadGroups()
328 Вызывает SaveToConfig()
```

<a id="sym-973348"></a>

## FInsightsSettings::GetDefaultZoomLevel

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 334 · function

```
double FInsightsSettings::GetDefaultZoomLevel() const
```

AST · строки 334–334

```
334 Возвращает DefaultZoomLevel
```

<a id="sym-973349"></a>

## FInsightsSettings::SetDefaultZoomLevel

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 335 · function

```
void FInsightsSettings::SetDefaultZoomLevel(double ZoomLevel)
```

Выполняет присваивание DefaultZoomLevel из ZoomLevel. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 335–335

```
335 Записывает в DefaultZoomLevel значение ZoomLevel
```

<a id="sym-973350"></a>

## FInsightsSettings::SetAndSaveDefaultZoomLevel

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 336 · function

```
void FInsightsSettings::SetAndSaveDefaultZoomLevel(double ZoomLevel)
```

Передаёт управление SET_AND_SAVE с аргументами DefaultZoomLevel, ZoomLevel. Сам вызов записан как отдельная инструкция.

AST · строки 336–336

```
336 Вызывает SET_AND_SAVE(DefaultZoomLevel, ZoomLevel)
```

<a id="sym-973351"></a>

## FInsightsSettings::IsAutoHideEmptyTracksEnabled

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 338 · function

```
bool FInsightsSettings::IsAutoHideEmptyTracksEnabled() const
```

AST · строки 338–338

```
338 Возвращает bAutoHideEmptyTracks
```

<a id="sym-973352"></a>

## FInsightsSettings::SetAutoHideEmptyTracks

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 339 · function

```
void FInsightsSettings::SetAutoHideEmptyTracks(bool bOnOff)
```

Выполняет присваивание bAutoHideEmptyTracks из bOnOff. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 339–339

```
339 Записывает в bAutoHideEmptyTracks значение bOnOff
```

<a id="sym-973353"></a>

## FInsightsSettings::SetAndSaveAutoHideEmptyTracks

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 340 · function

```
void FInsightsSettings::SetAndSaveAutoHideEmptyTracks(bool bOnOff)
```

Передаёт управление SET_AND_SAVE с аргументами bAutoHideEmptyTracks, bOnOff. Сам вызов записан как отдельная инструкция.

AST · строки 340–340

```
340 Вызывает SET_AND_SAVE(bAutoHideEmptyTracks, bOnOff)
```

<a id="sym-973354"></a>

## FInsightsSettings::IsPanningOnScreenEdgesEnabled

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 342 · function

```
bool FInsightsSettings::IsPanningOnScreenEdgesEnabled() const
```

AST · строки 342–342

```
342 Возвращает bAllowPanningOnScreenEdges
```

<a id="sym-973355"></a>

## FInsightsSettings::SetPanningOnScreenEdges

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 343 · function

```
void FInsightsSettings::SetPanningOnScreenEdges(bool bOnOff)
```

Выполняет присваивание bAllowPanningOnScreenEdges из bOnOff. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 343–343

```
343 Записывает в bAllowPanningOnScreenEdges значение bOnOff
```

<a id="sym-973356"></a>

## FInsightsSettings::SetAndSavePanningOnScreenEdges

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 344 · function

```
void FInsightsSettings::SetAndSavePanningOnScreenEdges(bool bOnOff)
```

Передаёт управление SET_AND_SAVE с аргументами bAllowPanningOnScreenEdges, bOnOff. Сам вызов записан как отдельная инструкция.

AST · строки 344–344

```
344 Вызывает SET_AND_SAVE(bAllowPanningOnScreenEdges, bOnOff)
```

<a id="sym-973357"></a>

## FInsightsSettings::GetTimingTrackDepthLimitMin

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 346 · function

```
int32 FInsightsSettings::GetTimingTrackDepthLimitMin() const
```

AST · строки 346–346

```
346 Возвращает TimingTrackDepthLimitMin
```

<a id="sym-973358"></a>

## FInsightsSettings::SetTimingTrackDepthLimitMin

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 347 · function

```
void FInsightsSettings::SetTimingTrackDepthLimitMin(int32 DepthLimit)
```

Выполняет присваивание TimingTrackDepthLimitMin из DepthLimit. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 347–347

```
347 Записывает в TimingTrackDepthLimitMin значение DepthLimit
```

<a id="sym-973359"></a>

## FInsightsSettings::SetAndSaveTimingTrackDepthLimitMin

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 348 · function

```
void FInsightsSettings::SetAndSaveTimingTrackDepthLimitMin(int32 DepthLimit)
```

Передаёт управление SET_AND_SAVE с аргументами TimingTrackDepthLimitMin, DepthLimit. Сам вызов записан как отдельная инструкция.

AST · строки 348–348

```
348 Вызывает SET_AND_SAVE(TimingTrackDepthLimitMin, DepthLimit)
```

<a id="sym-973360"></a>

## FInsightsSettings::GetTimingTrackDepthLimitMax

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 350 · function

```
int32 FInsightsSettings::GetTimingTrackDepthLimitMax() const
```

AST · строки 350–350

```
350 Возвращает TimingTrackDepthLimitMax
```

<a id="sym-973361"></a>

## FInsightsSettings::SetTimingTrackDepthLimitMax

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 351 · function

```
void FInsightsSettings::SetTimingTrackDepthLimitMax(int32 DepthLimit)
```

Выполняет присваивание TimingTrackDepthLimitMax из DepthLimit. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 351–351

```
351 Записывает в TimingTrackDepthLimitMax значение DepthLimit
```

<a id="sym-973362"></a>

## FInsightsSettings::SetAndSaveTimingTrackDepthLimitMax

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 352 · function

```
void FInsightsSettings::SetAndSaveTimingTrackDepthLimitMax(int32 DepthLimit)
```

Передаёт управление SET_AND_SAVE с аргументами TimingTrackDepthLimitMax, DepthLimit. Сам вызов записан как отдельная инструкция.

AST · строки 352–352

```
352 Вызывает SET_AND_SAVE(TimingTrackDepthLimitMax, DepthLimit)
```

<a id="sym-973363"></a>

## FInsightsSettings::IsAutoScrollEnabled

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 354 · function

```
bool FInsightsSettings::IsAutoScrollEnabled() const
```

AST · строки 354–354

```
354 Возвращает bAutoScroll
```

<a id="sym-973364"></a>

## FInsightsSettings::SetAutoScroll

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 355 · function

```
void FInsightsSettings::SetAutoScroll(bool bOnOff)
```

Выполняет присваивание bAutoScroll из bOnOff. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 355–355

```
355 Записывает в bAutoScroll значение bOnOff
```

<a id="sym-973365"></a>

## FInsightsSettings::SetAndSaveAutoScroll

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 356 · function

```
void FInsightsSettings::SetAndSaveAutoScroll(bool bOnOff)
```

Передаёт управление SET_AND_SAVE с аргументами bAutoScroll, bOnOff. Сам вызов записан как отдельная инструкция.

AST · строки 356–356

```
356 Вызывает SET_AND_SAVE(bAutoScroll, bOnOff)
```

<a id="sym-973366"></a>

## FInsightsSettings::GetAutoScrollFrameAlignment

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 358 · function

```
int32 FInsightsSettings::GetAutoScrollFrameAlignment() const
```

AST · строки 358–358

```
358 Возвращает AutoScrollFrameAlignment
```

<a id="sym-973367"></a>

## FInsightsSettings::SetAutoScrollFrameAlignment

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 359 · function

```
void FInsightsSettings::SetAutoScrollFrameAlignment(int32 FrameType)
```

Выполняет присваивание AutoScrollFrameAlignment из FrameType. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 359–359

```
359 Записывает в AutoScrollFrameAlignment значение FrameType
```

<a id="sym-973368"></a>

## FInsightsSettings::SetAndSaveAutoScrollFrameAlignment

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 360 · function

```
void FInsightsSettings::SetAndSaveAutoScrollFrameAlignment(int32 FrameType)
```

Передаёт управление SET_AND_SAVE с аргументами AutoScrollFrameAlignment, FrameType. Сам вызов записан как отдельная инструкция.

AST · строки 360–360

```
360 Вызывает SET_AND_SAVE(AutoScrollFrameAlignment, FrameType)
```

<a id="sym-973369"></a>

## FInsightsSettings::GetAutoScrollViewportOffsetPercent

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 362 · function

```
double FInsightsSettings::GetAutoScrollViewportOffsetPercent() const
```

AST · строки 362–362

```
362 Возвращает AutoScrollViewportOffsetPercent
```

<a id="sym-973370"></a>

## FInsightsSettings::SetAutoScrollViewportOffsetPercent

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 363 · function

```
void FInsightsSettings::SetAutoScrollViewportOffsetPercent(double OffsetPercent)
```

Выполняет присваивание AutoScrollViewportOffsetPercent из OffsetPercent. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 363–363

```
363 Записывает в AutoScrollViewportOffsetPercent значение OffsetPercent
```

<a id="sym-973371"></a>

## FInsightsSettings::SetAndSaveAutoScrollViewportOffsetPercent

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 364 · function

```
void FInsightsSettings::SetAndSaveAutoScrollViewportOffsetPercent(double OffsetPercent)
```

Передаёт управление SET_AND_SAVE с аргументами AutoScrollViewportOffsetPercent, OffsetPercent. Сам вызов записан как отдельная инструкция.

AST · строки 364–364

```
364 Вызывает SET_AND_SAVE(AutoScrollViewportOffsetPercent, OffsetPercent)
```

<a id="sym-973372"></a>

## FInsightsSettings::GetAutoScrollMinDelay

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 366 · function

```
double FInsightsSettings::GetAutoScrollMinDelay() const
```

AST · строки 366–366

```
366 Возвращает AutoScrollMinDelay
```

<a id="sym-973373"></a>

## FInsightsSettings::SetAutoScrollMinDelay

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 367 · function

```
void FInsightsSettings::SetAutoScrollMinDelay(double Delay)
```

Выполняет присваивание AutoScrollMinDelay из Delay. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 367–367

```
367 Записывает в AutoScrollMinDelay значение Delay
```

<a id="sym-973374"></a>

## FInsightsSettings::SetAndSaveAutoScrollMinDelay

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 368 · function

```
void FInsightsSettings::SetAndSaveAutoScrollMinDelay(double Delay)
```

Передаёт управление SET_AND_SAVE с аргументами AutoScrollMinDelay, Delay. Сам вызов записан как отдельная инструкция.

AST · строки 368–368

```
368 Вызывает SET_AND_SAVE(AutoScrollMinDelay, Delay)
```

<a id="sym-973375"></a>

## FInsightsSettings::GetThreadRatio

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 370 · function

```
double FInsightsSettings::GetThreadRatio() const
```

AST · строки 370–370

```
370 Возвращает ThreadsToUseRatio
```

<a id="sym-973376"></a>

## FInsightsSettings::SetThreadRatio

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 371 · function

```
void FInsightsSettings::SetThreadRatio(double Ratio)
```

Выполняет присваивание ThreadsToUseRatio из Ratio. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 371–371

```
371 Записывает в ThreadsToUseRatio значение Ratio
```

<a id="sym-973377"></a>

## FInsightsSettings::SetAndSaveThreadRatio

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 372 · function

```
void FInsightsSettings::SetAndSaveThreadRatio(double Ratio)
```

Передаёт управление SET_AND_SAVE с аргументами ThreadsToUseRatio, Ratio. Сам вызов записан как отдельная инструкция.

AST · строки 372–372

```
372 Вызывает SET_AND_SAVE(ThreadsToUseRatio, Ratio)
```

<a id="sym-973378"></a>

## FInsightsSettings::GetShowFormatInTimerNames

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 374 · function

```
bool FInsightsSettings::GetShowFormatInTimerNames() const
```

AST · строки 374–374

```
374 Возвращает bShowFormatInTimerNames
```

<a id="sym-973379"></a>

## FInsightsSettings::SetShowFormatInTimerNames

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 375 · function

```
void FInsightsSettings::SetShowFormatInTimerNames(bool Value)
```

Выполняет присваивание bShowFormatInTimerNames из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 375–375

```
375 Записывает в bShowFormatInTimerNames значение Value
```

<a id="sym-973380"></a>

## FInsightsSettings::SetAndSaveShowFormatInTimerNames

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 376 · function

```
void FInsightsSettings::SetAndSaveShowFormatInTimerNames(bool Value)
```

Передаёт управление SET_AND_SAVE с аргументами bShowFormatInTimerNames, Value. Сам вызов записан как отдельная инструкция.

AST · строки 376–376

```
376 Вызывает SET_AND_SAVE(bShowFormatInTimerNames, Value)
```

<a id="sym-973381"></a>

## FInsightsSettings::IsShowUpperThresholdLineEnabled

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 381 · function

```
bool FInsightsSettings::IsShowUpperThresholdLineEnabled() const
```

AST · строки 381–381

```
381 Возвращает bShowUpperThresholdLine
```

<a id="sym-973382"></a>

## FInsightsSettings::SetShowUpperThresholdLineEnabled

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 382 · function

```
void FInsightsSettings::SetShowUpperThresholdLineEnabled(bool bOnOff)
```

Выполняет присваивание bShowUpperThresholdLine из bOnOff. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 382–382

```
382 Записывает в bShowUpperThresholdLine значение bOnOff
```

<a id="sym-973383"></a>

## FInsightsSettings::SetAndSaveShowUpperThresholdLineEnabled

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 383 · function

```
void FInsightsSettings::SetAndSaveShowUpperThresholdLineEnabled(bool bOnOff)
```

Передаёт управление SET_AND_SAVE с аргументами bShowUpperThresholdLine, bOnOff. Сам вызов записан как отдельная инструкция.

AST · строки 383–383

```
383 Вызывает SET_AND_SAVE(bShowUpperThresholdLine, bOnOff)
```

<a id="sym-973384"></a>

## FInsightsSettings::IsShowLowerThresholdLineEnabled

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 385 · function

```
bool FInsightsSettings::IsShowLowerThresholdLineEnabled() const
```

AST · строки 385–385

```
385 Возвращает bShowLowerThresholdLine
```

<a id="sym-973385"></a>

## FInsightsSettings::SetShowLowerThresholdLineEnabled

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 386 · function

```
void FInsightsSettings::SetShowLowerThresholdLineEnabled(bool bOnOff)
```

Выполняет присваивание bShowLowerThresholdLine из bOnOff. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 386–386

```
386 Записывает в bShowLowerThresholdLine значение bOnOff
```

<a id="sym-973386"></a>

## FInsightsSettings::SetAndSaveShowLowerThresholdLineEnabled

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 387 · function

```
void FInsightsSettings::SetAndSaveShowLowerThresholdLineEnabled(bool bOnOff)
```

Передаёт управление SET_AND_SAVE с аргументами bShowLowerThresholdLine, bOnOff. Сам вызов записан как отдельная инструкция.

AST · строки 387–387

```
387 Вызывает SET_AND_SAVE(bShowLowerThresholdLine, bOnOff)
```

<a id="sym-973387"></a>

## FInsightsSettings::GetUpperThresholdTime

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 389 · function

```
double FInsightsSettings::GetUpperThresholdTime() const
```

AST · строки 389–389

```
389 Возвращает UpperThresholdTime
```

<a id="sym-973388"></a>

## FInsightsSettings::SetUpperThresholdTime

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 390 · function

```
void FInsightsSettings::SetUpperThresholdTime(double InUpperThresholdTime)
```

Выполняет присваивание UpperThresholdTime из InUpperThresholdTime. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 390–390

```
390 Записывает в UpperThresholdTime значение InUpperThresholdTime
```

<a id="sym-973389"></a>

## FInsightsSettings::SetAndSaveUpperThresholdTime

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 391 · function

```
void FInsightsSettings::SetAndSaveUpperThresholdTime(double InUpperThresholdTime)
```

Передаёт управление SET_AND_SAVE с аргументами UpperThresholdTime, InUpperThresholdTime. Сам вызов записан как отдельная инструкция.

AST · строки 391–391

```
391 Вызывает SET_AND_SAVE(UpperThresholdTime, InUpperThresholdTime)
```

<a id="sym-973390"></a>

## FInsightsSettings::GetLowerThresholdTime

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 393 · function

```
double FInsightsSettings::GetLowerThresholdTime() const
```

AST · строки 393–393

```
393 Возвращает LowerThresholdTime
```

<a id="sym-973391"></a>

## FInsightsSettings::SetLowerThresholdTime

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 394 · function

```
void FInsightsSettings::SetLowerThresholdTime(double InLowerThresholdTime)
```

Выполняет присваивание LowerThresholdTime из InLowerThresholdTime. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 394–394

```
394 Записывает в LowerThresholdTime значение InLowerThresholdTime
```

<a id="sym-973392"></a>

## FInsightsSettings::SetAndSaveLowerThresholdTime

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 395 · function

```
void FInsightsSettings::SetAndSaveLowerThresholdTime(double InLowerThresholdTime)
```

Передаёт управление SET_AND_SAVE с аргументами LowerThresholdTime, InLowerThresholdTime. Сам вызов записан как отдельная инструкция.

AST · строки 395–395

```
395 Вызывает SET_AND_SAVE(LowerThresholdTime, InLowerThresholdTime)
```

<a id="sym-973393"></a>

## FInsightsSettings::IsShowUpperThresholdAsFpsEnabled

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 397 · function

```
bool FInsightsSettings::IsShowUpperThresholdAsFpsEnabled() const
```

AST · строки 397–397

```
397 Возвращает bShowUpperThresholdAsFps
```

<a id="sym-973394"></a>

## FInsightsSettings::SetShowUpperThresholdAsFpsEnabled

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 398 · function

```
void FInsightsSettings::SetShowUpperThresholdAsFpsEnabled(bool bOnOff)
```

Выполняет присваивание bShowUpperThresholdAsFps из bOnOff. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 398–398

```
398 Записывает в bShowUpperThresholdAsFps значение bOnOff
```

<a id="sym-973395"></a>

## FInsightsSettings::SetAndSaveShowUpperThresholdAsFpsEnabled

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 399 · function

```
void FInsightsSettings::SetAndSaveShowUpperThresholdAsFpsEnabled(bool bOnOff)
```

Передаёт управление SET_AND_SAVE с аргументами bShowUpperThresholdAsFps, bOnOff. Сам вызов записан как отдельная инструкция.

AST · строки 399–399

```
399 Вызывает SET_AND_SAVE(bShowUpperThresholdAsFps, bOnOff)
```

<a id="sym-973396"></a>

## FInsightsSettings::IsShowLowerThresholdAsFpsEnabled

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 401 · function

```
bool FInsightsSettings::IsShowLowerThresholdAsFpsEnabled() const
```

AST · строки 401–401

```
401 Возвращает bShowLowerThresholdAsFps
```

<a id="sym-973397"></a>

## FInsightsSettings::SetShowLowerThresholdAsFpsEnabled

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 402 · function

```
void FInsightsSettings::SetShowLowerThresholdAsFpsEnabled(bool bOnOff)
```

Выполняет присваивание bShowLowerThresholdAsFps из bOnOff. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 402–402

```
402 Записывает в bShowLowerThresholdAsFps значение bOnOff
```

<a id="sym-973398"></a>

## FInsightsSettings::SetAndSaveShowLowerThresholdAsFpsEnabled

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 403 · function

```
void FInsightsSettings::SetAndSaveShowLowerThresholdAsFpsEnabled(bool bOnOff)
```

Передаёт управление SET_AND_SAVE с аргументами bShowLowerThresholdAsFps, bOnOff. Сам вызов записан как отдельная инструкция.

AST · строки 403–403

```
403 Вызывает SET_AND_SAVE(bShowLowerThresholdAsFps, bOnOff)
```

<a id="sym-973399"></a>

## FInsightsSettings::SetAndSaveThresholds

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 405 · function

```
void FInsightsSettings::SetAndSaveThresholds(double InUpperThresholdTime,double InLowerThresholdTime,bool bInShowUpperThresholdAsFps,bool bInShowLowerThresholdAsFps)
```

AST · строки 405–432

```
407 Объявляет — bool bChanged = false;
408 Если (UpperThresholdTime != InUpperThresholdTime)
410   Записывает в UpperThresholdTime значение InUpperThresholdTime
411   Записывает в bChanged значение true
413 Если (LowerThresholdTime != InLowerThresholdTime)
415   Записывает в LowerThresholdTime значение InLowerThresholdTime
416   Записывает в bChanged значение true
418 Если (bShowUpperThresholdAsFps != bInShowUpperThresholdAsFps)
420   Записывает в bShowUpperThresholdAsFps значение bInShowUpperThresholdAsFps
421   Записывает в bChanged значение true
423 Если (bShowLowerThresholdAsFps != bInShowLowerThresholdAsFps)
425   Записывает в bShowLowerThresholdAsFps значение bInShowLowerThresholdAsFps
426   Записывает в bChanged значение true
428 Если (bChanged)
430   Вызывает SaveToConfig()
```

<a id="sym-973400"></a>

## FInsightsSettings::IsAutoZoomOnFrameSelectionEnabled

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 434 · function

```
bool FInsightsSettings::IsAutoZoomOnFrameSelectionEnabled() const
```

AST · строки 434–434

```
434 Возвращает bAutoZoomOnFrameSelection
```

<a id="sym-973401"></a>

## FInsightsSettings::SetAutoZoomOnFrameSelection

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 435 · function

```
void FInsightsSettings::SetAutoZoomOnFrameSelection(bool bOnOff)
```

Выполняет присваивание bAutoZoomOnFrameSelection из bOnOff. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 435–435

```
435 Записывает в bAutoZoomOnFrameSelection значение bOnOff
```

<a id="sym-973402"></a>

## FInsightsSettings::SetAndSaveAutoZoomOnFrameSelection

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 436 · function

```
void FInsightsSettings::SetAndSaveAutoZoomOnFrameSelection(bool bOnOff)
```

Передаёт управление SET_AND_SAVE с аргументами bAutoZoomOnFrameSelection, bOnOff. Сам вызов записан как отдельная инструкция.

AST · строки 436–436

```
436 Вызывает SET_AND_SAVE(bAutoZoomOnFrameSelection, bOnOff)
```

<a id="sym-973403"></a>

## FInsightsSettings::GetTimingViewMainGraphShowPoints

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 441 · function

```
bool FInsightsSettings::GetTimingViewMainGraphShowPoints() const
```

AST · строки 441–441

```
441 Возвращает bTimingViewMainGraphShowPoints
```

<a id="sym-973404"></a>

## FInsightsSettings::SetTimingViewMainGraphShowPoints

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 442 · function

```
void FInsightsSettings::SetTimingViewMainGraphShowPoints(bool InValue)
```

Выполняет присваивание bTimingViewMainGraphShowPoints из InValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 442–442

```
442 Записывает в bTimingViewMainGraphShowPoints значение InValue
```

<a id="sym-973405"></a>

## FInsightsSettings::SetAndSaveTimingViewMainGraphShowPoints

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 443 · function

```
void FInsightsSettings::SetAndSaveTimingViewMainGraphShowPoints(bool InValue)
```

Передаёт управление SET_AND_SAVE с аргументами bTimingViewMainGraphShowPoints, InValue. Сам вызов записан как отдельная инструкция.

AST · строки 443–443

```
443 Вызывает SET_AND_SAVE(bTimingViewMainGraphShowPoints, InValue)
```

<a id="sym-973406"></a>

## FInsightsSettings::GetTimingViewMainGraphShowPointsWithBorder

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 445 · function

```
bool FInsightsSettings::GetTimingViewMainGraphShowPointsWithBorder() const
```

AST · строки 445–445

```
445 Возвращает bTimingViewMainGraphShowPointsWithBorder
```

<a id="sym-973407"></a>

## FInsightsSettings::SetTimingViewMainGraphShowPointsWithBorder

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 446 · function

```
void FInsightsSettings::SetTimingViewMainGraphShowPointsWithBorder(bool InValue)
```

Выполняет присваивание bTimingViewMainGraphShowPointsWithBorder из InValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 446–446

```
446 Записывает в bTimingViewMainGraphShowPointsWithBorder значение InValue
```

<a id="sym-973408"></a>

## FInsightsSettings::SetAndSaveTimingViewMainGraphShowPointsWithBorder

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 447 · function

```
void FInsightsSettings::SetAndSaveTimingViewMainGraphShowPointsWithBorder(bool InValue)
```

Передаёт управление SET_AND_SAVE с аргументами bTimingViewMainGraphShowPointsWithBorder, InValue. Сам вызов записан как отдельная инструкция.

AST · строки 447–447

```
447 Вызывает SET_AND_SAVE(bTimingViewMainGraphShowPointsWithBorder, InValue)
```

<a id="sym-973409"></a>

## FInsightsSettings::GetTimingViewMainGraphShowConnectedLines

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 449 · function

```
bool FInsightsSettings::GetTimingViewMainGraphShowConnectedLines() const
```

AST · строки 449–449

```
449 Возвращает bTimingViewMainGraphShowConnectedLines
```

<a id="sym-973410"></a>

## FInsightsSettings::SetTimingViewMainGraphShowConnectedLines

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 450 · function

```
void FInsightsSettings::SetTimingViewMainGraphShowConnectedLines(bool InValue)
```

Выполняет присваивание bTimingViewMainGraphShowConnectedLines из InValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 450–450

```
450 Записывает в bTimingViewMainGraphShowConnectedLines значение InValue
```

<a id="sym-973411"></a>

## FInsightsSettings::SetAndSaveTimingViewMainGraphShowConnectedLines

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 451 · function

```
void FInsightsSettings::SetAndSaveTimingViewMainGraphShowConnectedLines(bool InValue)
```

Передаёт управление SET_AND_SAVE с аргументами bTimingViewMainGraphShowConnectedLines, InValue. Сам вызов записан как отдельная инструкция.

AST · строки 451–451

```
451 Вызывает SET_AND_SAVE(bTimingViewMainGraphShowConnectedLines, InValue)
```

<a id="sym-973412"></a>

## FInsightsSettings::GetTimingViewMainGraphShowPolygons

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 453 · function

```
bool FInsightsSettings::GetTimingViewMainGraphShowPolygons() const
```

AST · строки 453–453

```
453 Возвращает bTimingViewMainGraphShowPolygons
```

<a id="sym-973413"></a>

## FInsightsSettings::SetTimingViewMainGraphShowPolygons

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 454 · function

```
void FInsightsSettings::SetTimingViewMainGraphShowPolygons(bool InValue)
```

Выполняет присваивание bTimingViewMainGraphShowPolygons из InValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 454–454

```
454 Записывает в bTimingViewMainGraphShowPolygons значение InValue
```

<a id="sym-973414"></a>

## FInsightsSettings::SetAndTimingViewMainGraphShowPolygons

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 455 · function

```
void FInsightsSettings::SetAndTimingViewMainGraphShowPolygons(bool InValue)
```

Передаёт управление SET_AND_SAVE с аргументами bTimingViewMainGraphShowPolygons, InValue. Сам вызов записан как отдельная инструкция.

AST · строки 455–455

```
455 Вызывает SET_AND_SAVE(bTimingViewMainGraphShowPolygons, InValue)
```

<a id="sym-973415"></a>

## FInsightsSettings::GetTimingViewMainGraphShowEventDuration

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 457 · function

```
bool FInsightsSettings::GetTimingViewMainGraphShowEventDuration() const
```

AST · строки 457–457

```
457 Возвращает bTimingViewMainGraphShowEventDuration
```

<a id="sym-973416"></a>

## FInsightsSettings::SetTimingViewMainGraphShowEventDuration

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 458 · function

```
void FInsightsSettings::SetTimingViewMainGraphShowEventDuration(bool InValue)
```

Выполняет присваивание bTimingViewMainGraphShowEventDuration из InValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 458–458

```
458 Записывает в bTimingViewMainGraphShowEventDuration значение InValue
```

<a id="sym-973417"></a>

## FInsightsSettings::SetAndSaveTimingViewMainGraphShowEventDuration

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 459 · function

```
void FInsightsSettings::SetAndSaveTimingViewMainGraphShowEventDuration(bool InValue)
```

Передаёт управление SET_AND_SAVE с аргументами bTimingViewMainGraphShowEventDuration, InValue. Сам вызов записан как отдельная инструкция.

AST · строки 459–459

```
459 Вызывает SET_AND_SAVE(bTimingViewMainGraphShowEventDuration, InValue)
```

<a id="sym-973418"></a>

## FInsightsSettings::GetTimingViewMainGraphShowBars

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 461 · function

```
bool FInsightsSettings::GetTimingViewMainGraphShowBars() const
```

AST · строки 461–461

```
461 Возвращает bTimingViewMainGraphShowBars
```

<a id="sym-973419"></a>

## FInsightsSettings::SetTimingViewMainGraphShowBars

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 462 · function

```
void FInsightsSettings::SetTimingViewMainGraphShowBars(bool InValue)
```

Выполняет присваивание bTimingViewMainGraphShowBars из InValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 462–462

```
462 Записывает в bTimingViewMainGraphShowBars значение InValue
```

<a id="sym-973420"></a>

## FInsightsSettings::SetAndSaveTimingViewMainGraphShowBars

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 463 · function

```
void FInsightsSettings::SetAndSaveTimingViewMainGraphShowBars(bool InValue)
```

Передаёт управление SET_AND_SAVE с аргументами bTimingViewMainGraphShowBars, InValue. Сам вызов записан как отдельная инструкция.

AST · строки 463–463

```
463 Вызывает SET_AND_SAVE(bTimingViewMainGraphShowBars, InValue)
```

<a id="sym-973421"></a>

## FInsightsSettings::GetTimingViewMainGraphShowGameFrames

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 465 · function

```
bool FInsightsSettings::GetTimingViewMainGraphShowGameFrames() const
```

AST · строки 465–465

```
465 Возвращает bTimingViewMainGraphShowGameFrames
```

<a id="sym-973422"></a>

## FInsightsSettings::SetTimingViewMainGraphShowGameFrames

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 466 · function

```
void FInsightsSettings::SetTimingViewMainGraphShowGameFrames(bool InValue)
```

Выполняет присваивание bTimingViewMainGraphShowGameFrames из InValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 466–466

```
466 Записывает в bTimingViewMainGraphShowGameFrames значение InValue
```

<a id="sym-973423"></a>

## FInsightsSettings::SetAndSaveTimingViewMainGraphShowGameFrames

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 467 · function

```
void FInsightsSettings::SetAndSaveTimingViewMainGraphShowGameFrames(bool InValue)
```

Передаёт управление SET_AND_SAVE с аргументами bTimingViewMainGraphShowGameFrames, InValue. Сам вызов записан как отдельная инструкция.

AST · строки 467–467

```
467 Вызывает SET_AND_SAVE(bTimingViewMainGraphShowGameFrames, InValue)
```

<a id="sym-973424"></a>

## FInsightsSettings::GetTimingViewMainGraphShowRenderingFrames

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 469 · function

```
bool FInsightsSettings::GetTimingViewMainGraphShowRenderingFrames() const
```

AST · строки 469–469

```
469 Возвращает bTimingViewMainGraphShowRenderingFrames
```

<a id="sym-973425"></a>

## FInsightsSettings::SetTimingViewMainGraphShowRenderingFrames

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 470 · function

```
void FInsightsSettings::SetTimingViewMainGraphShowRenderingFrames(bool InValue)
```

Выполняет присваивание bTimingViewMainGraphShowRenderingFrames из InValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 470–470

```
470 Записывает в bTimingViewMainGraphShowRenderingFrames значение InValue
```

<a id="sym-973426"></a>

## FInsightsSettings::SetAndSaveTimingViewMainGraphShowRenderingFrames

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 471 · function

```
void FInsightsSettings::SetAndSaveTimingViewMainGraphShowRenderingFrames(bool InValue)
```

Передаёт управление SET_AND_SAVE с аргументами bTimingViewMainGraphShowRenderingFrames, InValue. Сам вызов записан как отдельная инструкция.

AST · строки 471–471

```
471 Вызывает SET_AND_SAVE(bTimingViewMainGraphShowRenderingFrames, InValue)
```

<a id="sym-973427"></a>

## FInsightsSettings::GetTimersViewInstanceVisibleColumns

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 476 · function

```
const TArray<FString> & FInsightsSettings::GetTimersViewInstanceVisibleColumns() const
```

Границы Ctags · строки 476–476

```
476 Возвращает TimersViewInstanceVisibleColumns
```

<a id="sym-973428"></a>

## FInsightsSettings::SetTimersViewInstanceVisibleColumns

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 477 · function

```
void FInsightsSettings::SetTimersViewInstanceVisibleColumns(const TArray<FString> & Columns)
```

Выполняет присваивание TimersViewInstanceVisibleColumns из Columns. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 477–477

```
477 Записывает в TimersViewInstanceVisibleColumns значение Columns
```

<a id="sym-973429"></a>

## FInsightsSettings::SetAndSaveTimersViewInstanceVisibleColumns

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 478 · function

```
void FInsightsSettings::SetAndSaveTimersViewInstanceVisibleColumns(const TArray<FString> & Columns)
```

Передаёт управление SET_AND_SAVE с аргументами TimersViewInstanceVisibleColumns, Columns. Сам вызов записан как отдельная инструкция.

AST · строки 478–478

```
478 Вызывает SET_AND_SAVE(TimersViewInstanceVisibleColumns, Columns)
```

<a id="sym-973430"></a>

## FInsightsSettings::GetTimersViewGameFrameVisibleColumns

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 480 · function

```
const TArray<FString> & FInsightsSettings::GetTimersViewGameFrameVisibleColumns() const
```

Границы Ctags · строки 480–480

```
480 Возвращает TimersViewGameFrameVisibleColumns
```

<a id="sym-973431"></a>

## FInsightsSettings::SetTimersViewGameFrameVisibleColumns

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 481 · function

```
void FInsightsSettings::SetTimersViewGameFrameVisibleColumns(const TArray<FString> & Columns)
```

Выполняет присваивание TimersViewGameFrameVisibleColumns из Columns. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 481–481

```
481 Записывает в TimersViewGameFrameVisibleColumns значение Columns
```

<a id="sym-973432"></a>

## FInsightsSettings::SetAndSaveTimersViewGameFrameVisibleColumns

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 482 · function

```
void FInsightsSettings::SetAndSaveTimersViewGameFrameVisibleColumns(const TArray<FString> & Columns)
```

Передаёт управление SET_AND_SAVE с аргументами TimersViewGameFrameVisibleColumns, Columns. Сам вызов записан как отдельная инструкция.

AST · строки 482–482

```
482 Вызывает SET_AND_SAVE(TimersViewGameFrameVisibleColumns, Columns)
```

<a id="sym-973433"></a>

## FInsightsSettings::GetTimersViewRenderingFrameVisibleColumns

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 484 · function

```
const TArray<FString> & FInsightsSettings::GetTimersViewRenderingFrameVisibleColumns() const
```

Границы Ctags · строки 484–484

```
484 Возвращает TimersViewRenderingFrameVisibleColumns
```

<a id="sym-973434"></a>

## FInsightsSettings::SetTimersViewRenderingFrameVisibleColumns

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 485 · function

```
void FInsightsSettings::SetTimersViewRenderingFrameVisibleColumns(const TArray<FString> & Columns)
```

Выполняет присваивание TimersViewRenderingFrameVisibleColumns из Columns. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 485–485

```
485 Записывает в TimersViewRenderingFrameVisibleColumns значение Columns
```

<a id="sym-973435"></a>

## FInsightsSettings::SetAndSaveTimersViewRenderingFrameVisibleColumns

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 486 · function

```
void FInsightsSettings::SetAndSaveTimersViewRenderingFrameVisibleColumns(const TArray<FString> & Columns)
```

Передаёт управление SET_AND_SAVE с аргументами TimersViewRenderingFrameVisibleColumns, Columns. Сам вызов записан как отдельная инструкция.

AST · строки 486–486

```
486 Вызывает SET_AND_SAVE(TimersViewRenderingFrameVisibleColumns, Columns)
```

<a id="sym-973436"></a>

## FInsightsSettings::GetTimersViewAggregationMode

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 488 · function

```
int32 FInsightsSettings::GetTimersViewAggregationMode() const
```

AST · строки 488–488

```
488 Возвращает TimersViewAggregationMode
```

<a id="sym-973437"></a>

## FInsightsSettings::SetTimersViewAggregationMode

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 489 · function

```
void FInsightsSettings::SetTimersViewAggregationMode(int32 InMode)
```

Выполняет присваивание TimersViewAggregationMode из InMode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 489–489

```
489 Записывает в TimersViewAggregationMode значение InMode
```

<a id="sym-973438"></a>

## FInsightsSettings::SetAndSaveTimersViewAggregationMode

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 490 · function

```
void FInsightsSettings::SetAndSaveTimersViewAggregationMode(int32 InMode)
```

Передаёт управление SET_AND_SAVE с аргументами TimersViewAggregationMode, InMode. Сам вызов записан как отдельная инструкция.

AST · строки 490–490

```
490 Вызывает SET_AND_SAVE(TimersViewAggregationMode, InMode)
```

<a id="sym-973439"></a>

## FInsightsSettings::GetTimersViewGroupingMode

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 492 · function

```
int32 FInsightsSettings::GetTimersViewGroupingMode() const
```

AST · строки 492–492

```
492 Возвращает TimersViewGroupingMode
```

<a id="sym-973440"></a>

## FInsightsSettings::SetTimersViewGroupingMode

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 493 · function

```
void FInsightsSettings::SetTimersViewGroupingMode(int32 InValue)
```

Выполняет присваивание TimersViewGroupingMode из InValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 493–493

```
493 Записывает в TimersViewGroupingMode значение InValue
```

<a id="sym-973441"></a>

## FInsightsSettings::SetAndSaveTimersViewGroupingMode

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 494 · function

```
void FInsightsSettings::SetAndSaveTimersViewGroupingMode(int32 InValue)
```

Передаёт управление SET_AND_SAVE с аргументами TimersViewGroupingMode, InValue. Сам вызов записан как отдельная инструкция.

AST · строки 494–494

```
494 Вызывает SET_AND_SAVE(TimersViewGroupingMode, InValue)
```

<a id="sym-973442"></a>

## FInsightsSettings::GetTimersViewShowGpuTimers

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 496 · function

```
bool FInsightsSettings::GetTimersViewShowGpuTimers() const
```

AST · строки 496–496

```
496 Возвращает bTimersViewShowGpuTimers
```

<a id="sym-973443"></a>

## FInsightsSettings::SetTimersViewShowGpuTimers

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 497 · function

```
void FInsightsSettings::SetTimersViewShowGpuTimers(bool InValue)
```

Выполняет присваивание bTimersViewShowGpuTimers из InValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 497–497

```
497 Записывает в bTimersViewShowGpuTimers значение InValue
```

<a id="sym-973444"></a>

## FInsightsSettings::SetAndSaveTimersViewShowGpuTimers

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 498 · function

```
void FInsightsSettings::SetAndSaveTimersViewShowGpuTimers(bool InValue)
```

Передаёт управление SET_AND_SAVE с аргументами bTimersViewShowGpuTimers, InValue. Сам вызов записан как отдельная инструкция.

AST · строки 498–498

```
498 Вызывает SET_AND_SAVE(bTimersViewShowGpuTimers, InValue)
```

<a id="sym-973445"></a>

## FInsightsSettings::GetTimersViewShowVerseSamplingTimers

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 500 · function

```
bool FInsightsSettings::GetTimersViewShowVerseSamplingTimers() const
```

AST · строки 500–500

```
500 Возвращает bTimersViewShowVerseSamplingTimers
```

<a id="sym-973446"></a>

## FInsightsSettings::SetTimersViewShowVerseSamplingTimers

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 501 · function

```
void FInsightsSettings::SetTimersViewShowVerseSamplingTimers(bool InValue)
```

Выполняет присваивание bTimersViewShowVerseSamplingTimers из InValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 501–501

```
501 Записывает в bTimersViewShowVerseSamplingTimers значение InValue
```

<a id="sym-973447"></a>

## FInsightsSettings::SetAndSaveTimersViewShowVerseSamplingTimers

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 502 · function

```
void FInsightsSettings::SetAndSaveTimersViewShowVerseSamplingTimers(bool InValue)
```

Передаёт управление SET_AND_SAVE с аргументами bTimersViewShowVerseSamplingTimers, InValue. Сам вызов записан как отдельная инструкция.

AST · строки 502–502

```
502 Вызывает SET_AND_SAVE(bTimersViewShowVerseSamplingTimers, InValue)
```

<a id="sym-973448"></a>

## FInsightsSettings::GetTimersViewShowCpuTimers

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 504 · function

```
bool FInsightsSettings::GetTimersViewShowCpuTimers() const
```

AST · строки 504–504

```
504 Возвращает bTimersViewShowCpuTimers
```

<a id="sym-973449"></a>

## FInsightsSettings::SetTimersViewShowCpuTimers

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 505 · function

```
void FInsightsSettings::SetTimersViewShowCpuTimers(bool InValue)
```

Выполняет присваивание bTimersViewShowCpuTimers из InValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 505–505

```
505 Записывает в bTimersViewShowCpuTimers значение InValue
```

<a id="sym-973450"></a>

## FInsightsSettings::SetAndSaveTimersViewShowCpuTimers

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 506 · function

```
void FInsightsSettings::SetAndSaveTimersViewShowCpuTimers(bool InValue)
```

Передаёт управление SET_AND_SAVE с аргументами bTimersViewShowCpuTimers, InValue. Сам вызов записан как отдельная инструкция.

AST · строки 506–506

```
506 Вызывает SET_AND_SAVE(bTimersViewShowCpuTimers, InValue)
```

<a id="sym-973451"></a>

## FInsightsSettings::GetTimersViewShowCpuSamplingTimers

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 508 · function

```
bool FInsightsSettings::GetTimersViewShowCpuSamplingTimers() const
```

AST · строки 508–508

```
508 Возвращает bTimersViewShowCpuSamplingTimers
```

<a id="sym-973452"></a>

## FInsightsSettings::SetTimersViewShowCpuSamplingTimers

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 509 · function

```
void FInsightsSettings::SetTimersViewShowCpuSamplingTimers(bool InValue)
```

Выполняет присваивание bTimersViewShowCpuSamplingTimers из InValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 509–509

```
509 Записывает в bTimersViewShowCpuSamplingTimers значение InValue
```

<a id="sym-973453"></a>

## FInsightsSettings::SetAndSaveTimersViewShowCpuSamplingTimers

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 510 · function

```
void FInsightsSettings::SetAndSaveTimersViewShowCpuSamplingTimers(bool InValue)
```

Передаёт управление SET_AND_SAVE с аргументами bTimersViewShowCpuSamplingTimers, InValue. Сам вызов записан как отдельная инструкция.

AST · строки 510–510

```
510 Вызывает SET_AND_SAVE(bTimersViewShowCpuSamplingTimers, InValue)
```

<a id="sym-973454"></a>

## FInsightsSettings::GetTimersViewShowZeroCountTimers

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 512 · function

```
bool FInsightsSettings::GetTimersViewShowZeroCountTimers() const
```

AST · строки 512–512

```
512 Возвращает bTimersViewShowZeroCountTimers
```

<a id="sym-973455"></a>

## FInsightsSettings::SetTimersViewShowZeroCountTimers

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 513 · function

```
void FInsightsSettings::SetTimersViewShowZeroCountTimers(bool InValue)
```

Выполняет присваивание bTimersViewShowZeroCountTimers из InValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 513–513

```
513 Записывает в bTimersViewShowZeroCountTimers значение InValue
```

<a id="sym-973456"></a>

## FInsightsSettings::SetAndSaveTimersViewShowZeroCountTimers

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 514 · function

```
void FInsightsSettings::SetAndSaveTimersViewShowZeroCountTimers(bool InValue)
```

Передаёт управление SET_AND_SAVE с аргументами bTimersViewShowZeroCountTimers, InValue. Сам вызов записан как отдельная инструкция.

AST · строки 514–514

```
514 Вызывает SET_AND_SAVE(bTimersViewShowZeroCountTimers, InValue)
```

<a id="sym-973457"></a>

## FInsightsSettings::GetGoToFrameType

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 519 · function

```
ETraceFrameType FInsightsSettings::GetGoToFrameType() const
```

AST · строки 519–519

```
519 Возвращает GoToFrameType
```

<a id="sym-973458"></a>

## FInsightsSettings::SetGoToFrameType

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 520 · function

```
void FInsightsSettings::SetGoToFrameType(ETraceFrameType InType)
```

Выполняет присваивание GoToFrameType из InType. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 520–520

```
520 Записывает в GoToFrameType значение InType
```

<a id="sym-973459"></a>

## FInsightsSettings::SetAndSaveGoToFrameType

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 521 · function

```
void FInsightsSettings::SetAndSaveGoToFrameType(ETraceFrameType InType)
```

Передаёт управление SET_AND_SAVE с аргументами GoToFrameType, InType. Сам вызов записан как отдельная инструкция.

AST · строки 521–521

```
521 Вызывает SET_AND_SAVE(GoToFrameType, InType)
```

<a id="sym-973460"></a>

## FInsightsSettings::GetGoToFrameFrameNumber

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 523 · function

```
int64 FInsightsSettings::GetGoToFrameFrameNumber() const
```

AST · строки 523–523

```
523 Возвращает GoToFrameFrameNumber
```

<a id="sym-973461"></a>

## FInsightsSettings::SetGoToFrameFrameNumber

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 524 · function

```
void FInsightsSettings::SetGoToFrameFrameNumber(int64 InFrameNumber)
```

Выполняет присваивание GoToFrameFrameNumber из InFrameNumber. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 524–524

```
524 Записывает в GoToFrameFrameNumber значение InFrameNumber
```

<a id="sym-973462"></a>

## FInsightsSettings::SetAndSaveGoToFrameFrameNumber

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 525 · function

```
void FInsightsSettings::SetAndSaveGoToFrameFrameNumber(int64 InFrameNumber)
```

Передаёт управление SET_AND_SAVE с аргументами GoToFrameFrameNumber, InFrameNumber. Сам вызов записан как отдельная инструкция.

AST · строки 525–525

```
525 Вызывает SET_AND_SAVE(GoToFrameFrameNumber, InFrameNumber)
```

<a id="sym-973463"></a>

## FInsightsSettings::IsGoToFrameZoomTimingViewEnabled

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 527 · function

```
bool FInsightsSettings::IsGoToFrameZoomTimingViewEnabled() const
```

AST · строки 527–527

```
527 Возвращает bGoToFrameZoomTimingView
```

<a id="sym-973464"></a>

## FInsightsSettings::SetGoToFrameZoomTimingView

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 528 · function

```
void FInsightsSettings::SetGoToFrameZoomTimingView(bool bOnOff)
```

Выполняет присваивание bGoToFrameZoomTimingView из bOnOff. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 528–528

```
528 Записывает в bGoToFrameZoomTimingView значение bOnOff
```

<a id="sym-973465"></a>

## FInsightsSettings::SetAndSaveGoToFrameZoom

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 529 · function

```
void FInsightsSettings::SetAndSaveGoToFrameZoom(bool bOnOff)
```

Передаёт управление SET_AND_SAVE с аргументами bGoToFrameZoomTimingView, bOnOff. Сам вызов записан как отдельная инструкция.

AST · строки 529–529

```
529 Вызывает SET_AND_SAVE(bGoToFrameZoomTimingView, bOnOff)
```

<a id="sym-973466"></a>

## FInsightsSettings::IsGoToFrameSelectTimeRangeEnabled

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 531 · function

```
bool FInsightsSettings::IsGoToFrameSelectTimeRangeEnabled() const
```

AST · строки 531–531

```
531 Возвращает bGoToFrameSelectTimeRange
```

<a id="sym-973467"></a>

## FInsightsSettings::SetGoToFrameSelectTimeRange

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 532 · function

```
void FInsightsSettings::SetGoToFrameSelectTimeRange(bool bOnOff)
```

Выполняет присваивание bGoToFrameSelectTimeRange из bOnOff. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 532–532

```
532 Записывает в bGoToFrameSelectTimeRange значение bOnOff
```

<a id="sym-973468"></a>

## FInsightsSettings::SetAndSaveGoToFrameSelectTimeRange

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 533 · function

```
void FInsightsSettings::SetAndSaveGoToFrameSelectTimeRange(bool bOnOff)
```

Передаёт управление SET_AND_SAVE с аргументами bGoToFrameSelectTimeRange, bOnOff. Сам вызов записан как отдельная инструкция.

AST · строки 533–533

```
533 Вызывает SET_AND_SAVE(bGoToFrameSelectTimeRange, bOnOff)
```

<a id="sym-973469"></a>

## FInsightsSettings::GetGoToTimeTime

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 538 · function

```
double FInsightsSettings::GetGoToTimeTime() const
```

AST · строки 538–538

```
538 Возвращает GoToTimeTime
```

<a id="sym-973470"></a>

## FInsightsSettings::SetGoToTimeTime

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 539 · function

```
void FInsightsSettings::SetGoToTimeTime(double InTime)
```

Выполняет присваивание GoToTimeTime из InTime. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 539–539

```
539 Записывает в GoToTimeTime значение InTime
```

<a id="sym-973471"></a>

## FInsightsSettings::SetAndSaveGoToTimeTime

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 540 · function

```
void FInsightsSettings::SetAndSaveGoToTimeTime(double InTime)
```

Передаёт управление SET_AND_SAVE с аргументами GoToTimeTime, InTime. Сам вызов записан как отдельная инструкция.

AST · строки 540–540

```
540 Вызывает SET_AND_SAVE(GoToTimeTime, InTime)
```

<a id="sym-973472"></a>

## FInsightsSettings::GetGoToTimeTimeRangeDuration

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 542 · function

```
double FInsightsSettings::GetGoToTimeTimeRangeDuration() const
```

AST · строки 542–542

```
542 Возвращает GoToTimeTimeRangeDuration
```

<a id="sym-973473"></a>

## FInsightsSettings::SetGoToTimeTimeRangeDuration

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 543 · function

```
void FInsightsSettings::SetGoToTimeTimeRangeDuration(double InDuration)
```

Выполняет присваивание GoToTimeTimeRangeDuration из InDuration. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 543–543

```
543 Записывает в GoToTimeTimeRangeDuration значение InDuration
```

<a id="sym-973474"></a>

## FInsightsSettings::SetAndSaveGoToTimeTimeRangeDuration

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 544 · function

```
void FInsightsSettings::SetAndSaveGoToTimeTimeRangeDuration(double InDuration)
```

Передаёт управление SET_AND_SAVE с аргументами GoToTimeTimeRangeDuration, InDuration. Сам вызов записан как отдельная инструкция.

AST · строки 544–544

```
544 Вызывает SET_AND_SAVE(GoToTimeTimeRangeDuration, InDuration)
```

<a id="sym-973475"></a>

## FInsightsSettings::IsGoToTimeZoomTimingViewEnabled

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 546 · function

```
bool FInsightsSettings::IsGoToTimeZoomTimingViewEnabled() const
```

AST · строки 546–546

```
546 Возвращает bGoToTimeZoomTimingView
```

<a id="sym-973476"></a>

## FInsightsSettings::SetGoToTimeZoomTimingView

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 547 · function

```
void FInsightsSettings::SetGoToTimeZoomTimingView(bool bOnOff)
```

Выполняет присваивание bGoToTimeZoomTimingView из bOnOff. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 547–547

```
547 Записывает в bGoToTimeZoomTimingView значение bOnOff
```

<a id="sym-973477"></a>

## FInsightsSettings::SetAndSaveGoToTimeZoom

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 548 · function

```
void FInsightsSettings::SetAndSaveGoToTimeZoom(bool bOnOff)
```

Передаёт управление SET_AND_SAVE с аргументами bGoToTimeZoomTimingView, bOnOff. Сам вызов записан как отдельная инструкция.

AST · строки 548–548

```
548 Вызывает SET_AND_SAVE(bGoToTimeZoomTimingView, bOnOff)
```

<a id="sym-973478"></a>

## FInsightsSettings::IsGoToTimeSelectTimeRangeEnabled

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 550 · function

```
bool FInsightsSettings::IsGoToTimeSelectTimeRangeEnabled() const
```

AST · строки 550–550

```
550 Возвращает bGoToTimeSelectTimeRange
```

<a id="sym-973479"></a>

## FInsightsSettings::SetGoToTimeSelectTimeRange

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 551 · function

```
void FInsightsSettings::SetGoToTimeSelectTimeRange(bool bOnOff)
```

Выполняет присваивание bGoToTimeSelectTimeRange из bOnOff. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 551–551

```
551 Записывает в bGoToTimeSelectTimeRange значение bOnOff
```

<a id="sym-973480"></a>

## FInsightsSettings::SetAndSaveGoToTimeSelectTimeRange

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 552 · function

```
void FInsightsSettings::SetAndSaveGoToTimeSelectTimeRange(bool bOnOff)
```

Передаёт управление SET_AND_SAVE с аргументами bGoToTimeSelectTimeRange, bOnOff. Сам вызов записан как отдельная инструкция.

AST · строки 552–552

```
552 Вызывает SET_AND_SAVE(bGoToTimeSelectTimeRange, bOnOff)
```

<a id="sym-973481"></a>

## FInsightsSettings::GetSourceFilesSearchPath

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 557 · function

```
const FString & FInsightsSettings::GetSourceFilesSearchPath() const
```

Границы Ctags · строки 557–557

```
557 Возвращает SourceFilesSearchPath
```

<a id="sym-973482"></a>

## FInsightsSettings::SetSourceFilesSearchPath

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 558 · function

```
void FInsightsSettings::SetSourceFilesSearchPath(const FString & SearchPath)
```

Выполняет присваивание SourceFilesSearchPath из SearchPath. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 558–558

```
558 Записывает в SourceFilesSearchPath значение SearchPath
```

<a id="sym-973483"></a>

## FInsightsSettings::SetAndSaveSourceFilesSearchPath

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 559 · function

```
void FInsightsSettings::SetAndSaveSourceFilesSearchPath(const FString & SearchPath)
```

Передаёт управление SET_AND_SAVE с аргументами SourceFilesSearchPath, SearchPath. Сам вызов записан как отдельная инструкция.

AST · строки 559–559

```
559 Вызывает SET_AND_SAVE(SourceFilesSearchPath, SearchPath)
```

<a id="sym-973484"></a>

## FInsightsSettings::GetSymbolSearchPaths

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 561 · function

```
const TArray<FString> & FInsightsSettings::GetSymbolSearchPaths() const
```

Границы Ctags · строки 561–561

```
561 Возвращает SymbolSearchPaths
```

<a id="sym-973485"></a>

## FInsightsSettings::SetSymbolSearchPaths

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 562 · function

```
void FInsightsSettings::SetSymbolSearchPaths(const TArray<FString> & SearchPaths)
```

Выполняет присваивание SymbolSearchPaths из SearchPaths. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 562–562

```
562 Записывает в SymbolSearchPaths значение SearchPaths
```

<a id="sym-973486"></a>

## FInsightsSettings::SetAndSaveSymbolSearchPaths

Source/Developer/TraceInsights/Private/Insights/InsightsSettings.h, строка 563 · function

```
void FInsightsSettings::SetAndSaveSymbolSearchPaths(const TArray<FString> & SearchPaths)
```

Передаёт управление SET_AND_SAVE с аргументами SymbolSearchPaths, SearchPaths. Сам вызов записан как отдельная инструкция.

AST · строки 563–563

```
563 Вызывает SET_AND_SAVE(SymbolSearchPaths, SearchPaths)
```

<a id="sym-973487"></a>

## FInsightsStyle::Get

Source/Developer/TraceInsights/Private/Insights/InsightsStyle.cpp, строка 22 · function

```
const ISlateStyle & FInsightsStyle::Get()
```

Границы Ctags · строки 22–25

```
24 Возвращает *StyleInstance
```

<a id="sym-973488"></a>

## FInsightsStyle::Initialize

Source/Developer/TraceInsights/Private/Insights/InsightsStyle.cpp, строка 29 · function

```
void FInsightsStyle::Initialize()
```

AST · строки 29–41

```
31 Вызывает LLM_SCOPE_BYNAME(TEXT("Insights/Style"))
34 Вызывает FSlateApplication::InitializeCoreStyle()
36 Если (!StyleInstance.IsValid())
38   Записывает в StyleInstance значение Create()
39   Вызывает FSlateStyleRegistry::RegisterSlateStyle(*StyleInstance)
```

<a id="sym-973489"></a>

## FInsightsStyle::Create

Source/Developer/TraceInsights/Private/Insights/InsightsStyle.cpp, строка 45 · function

```
TSharedRef<FInsightsStyle::FStyle> FInsightsStyle::Create()
```

AST · строки 45–50

```
47 Объявляет — TSharedRef<class FInsightsStyle::FStyle> NewStyle = MakeShareable(new FInsightsStyle::FStyle(FInsightsStyle::GetStyleSetName()));
48 Вызывает NewStyle->Initialize()
49 Возвращает NewStyle
```

<a id="sym-973490"></a>

## FInsightsStyle::Shutdown

Source/Developer/TraceInsights/Private/Insights/InsightsStyle.cpp, строка 54 · function

```
void FInsightsStyle::Shutdown()
```

AST · строки 54–59

```
56 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*StyleInstance)
57 Вызывает ensure(StyleInstance.IsUnique())
58 Вызывает StyleInstance.Reset()
```

<a id="sym-973491"></a>

## FInsightsStyle::GetStyleSetName

Source/Developer/TraceInsights/Private/Insights/InsightsStyle.cpp, строка 63 · function

```
FName FInsightsStyle::GetStyleSetName()
```

AST · строки 63–67

```
65 Объявляет — static FName StyleSetName(TEXT("InsightsStyle"));
66 Возвращает StyleSetName
```

<a id="sym-973492"></a>

## FInsightsStyle::FStyle::FStyle

Source/Developer/TraceInsights/Private/Insights/InsightsStyle.cpp, строка 73 · function

```
FInsightsStyle::FStyle::FStyle(const FName & InStyleSetName)
```

Границы Ctags · строки 73–76

```
75 Пустое тело функции.
```

<a id="sym-973493"></a>

## FInsightsStyle::FStyle::SyncParentStyles

Source/Developer/TraceInsights/Private/Insights/InsightsStyle.cpp, строка 80 · function

```
void FInsightsStyle::FStyle::SyncParentStyles()
```

Границы Ctags · строки 80–91

```
82 Объявляет — const ISlateStyle* ParentStyle = GetParentStyle();
84 Записывает в NormalText значение ParentStyle->GetWidgetStyle<FTextBlockStyle>("NormalText")
85 Записывает в Button значение ParentStyle->GetWidgetStyle<FButtonStyle>("Button")
87 Записывает в SelectorColor значение ParentStyle->GetSlateColor("SelectorColor")
88 Записывает в SelectionColor значение ParentStyle->GetSlateColor("SelectionColor")
89 Записывает в SelectionColor_Inactive значение ParentStyle->GetSlateColor("SelectionColor_Inactive")
90 Записывает в SelectionColor_Pressed значение ParentStyle->GetSlateColor("SelectionColor_Pressed")
```

<a id="sym-973494"></a>

## FInsightsStyle::FStyle::Initialize

Source/Developer/TraceInsights/Private/Insights/InsightsStyle.cpp, строка 104 · function

```
void FInsightsStyle::FStyle::Initialize()
```

Границы Ctags · строки 104–349

```
106 Вызывает SetParentStyleName("InsightsCoreStyle")
109 Вызывает SyncParentStyles()
111 Вызывает SetContentRoot(FPaths::EngineContentDir() / TEXT("Slate/Starship/Insights"))
112 Вызывает SetCoreContentRoot(FPaths::EngineContentDir() / TEXT("Slate"))
114 Объявляет — const FVector2D Icon12x12(12.0f, 12.0f);
115 Объявляет — const FVector2D Icon16x16(16.0f, 16.0f);
116 Объявляет — const FVector2D Icon20x20(20.0f, 20.0f);
118 Вызывает Set("AppIcon", new IMAGE_BRUSH_SVG("UnrealInsights", FVector2D(45.0f, 45.0f)))
119 Вызывает Set("AppIconPadding", FMargin(5.0f, 5.0f, 5.0f, 5.0f))
121 Вызывает Set("AppIcon.Small", new IMAGE_BRUSH_SVG("UnrealInsights", FVector2D(24.0f, 24.0f)))
122 Вызывает Set("AppIconPadding.Small", FMargin(4.0f, 4.0f, 0.0f, 0.0f))
127 Вызывает Set("Icons.SessionInfo", new IMAGE_BRUSH_SVG("Session", Icon16x16))
132 Вызывает Set("Icons.TimingProfiler", new IMAGE_BRUSH_SVG("Timing", Icon16x16))
134 Вызывает Set("Icons.FramesTrack", new IMAGE_BRUSH_SVG("Frames", Icon16x16))
135 Вызывает Set("Icons.FramesTrack.ToolBar", new IMAGE_BRUSH_SVG("Frames_20", Icon20x20))
137 Вызывает Set("Icons.TimingView", new IMAGE_BRUSH_SVG("Timing", Icon16x16))
138 Вызывает Set("Icons.TimingView.ToolBar", new IMAGE_BRUSH_SVG("Timing_20", Icon20x20))
140 Вызывает Set("Icons.TimersView", new IMAGE_BRUSH_SVG("Timer", Icon16x16))
141 Вызывает Set("Icons.TimersView.ToolBar", new IMAGE_BRUSH_SVG("Timer_20", Icon20x20))
143 Вызывает Set("Icons.CountersView", new IMAGE_BRUSH_SVG("Counter", Icon16x16))
144 Вызывает Set("Icons.CountersView.ToolBar", new IMAGE_BRUSH_SVG("Counter_20", Icon20x20))
146 Вызывает Set("Icons.CallersView", new IMAGE_BRUSH_SVG("Callers", Icon16x16))
147 Вызывает Set("Icons.CallersView.ToolBar", new IMAGE_BRUSH_SVG("Callers_20", Icon20x20))
149 Вызывает Set("Icons.CalleesView", new IMAGE_BRUSH_SVG("Callees", Icon16x16))
150 Вызывает Set("Icons.CalleesView.ToolBar", new IMAGE_BRUSH_SVG("Callees_20", Icon20x20))
152 Вызывает Set("Icons.LogView", new IMAGE_BRUSH_SVG("Log", Icon16x16))
153 Вызывает Set("Icons.LogView.ToolBar", new IMAGE_BRUSH_SVG("Log_20", Icon20x20))
155 Вызывает Set("Icons.TableTreeView", new EDITOR_IMAGE_BRUSH_SVG("Starship/Common/Spreadsheet", Icon16x16))
156 Вызывает Set("Icons.TableTreeView.ToolBar", new EDITOR_IMAGE_BRUSH_SVG("Starship/Common/Spreadsheet", Icon20x20))
158 Вызывает Set("Icons.TasksView", new IMAGE_BRUSH_SVG("Tasks", Icon16x16))
159 Вызывает Set("Icons.PackagesView", new EDITOR_IMAGE_BRUSH_SVG("Starship/Common/Spreadsheet", Icon16x16))
161 Вызывает Set("Icons.ObjectsView", new EDITOR_IMAGE_BRUSH_SVG("Starship/Common/Spreadsheet", Icon16x16))
163 Вызывает Set("Icons.PanelMenu.Toolbar", new CORE_IMAGE_BRUSH_SVG("Starship/Common/Menu", Icon20x20))
168 Вызывает Set("Icons.AllTracksMenu.ToolBar", new IMAGE_BRUSH_SVG("AllTracks_20", Icon20x20))
169 Вызывает Set("Icons.CpuGpuTracksMenu.ToolBar", new IMAGE_BRUSH_SVG("CpuGpuTracks_20", Icon20x20))
170 Вызывает Set("Icons.OtherTracksMenu.ToolBar", new IMAGE_BRUSH_SVG("SpecialTracks_20", Icon20x20))
171 Вызывает Set("Icons.PluginTracksMenu.ToolBar", new IMAGE_BRUSH_SVG("PluginTracks_20", Icon20x20))
172 Вызывает Set("Icons.ViewModeMenu.ToolBar", new IMAGE_BRUSH_SVG("ViewMode_20", Icon20x20))
174 Вызывает Set("Icons.HighlightEvents.ToolBar", new CORE_IMAGE_BRUSH_SVG("Starship/Common/Visualizer", Icon20x20))
175 Вызывает Set("Icons.ResetHighlight.ToolBar", new CORE_IMAGE_BRUSH_SVG("Starship/Common/Reject", Icon20x20))
177 Вызывает Set("Icons.TimeMarker", new IMAGE_BRUSH_SVG("TimeMarker", Icon16x16))
179 Вызывает Set("Icons.Annotation", new IMAGE_BRUSH_SVG("Annotation", Icon16x16))
180 Вызывает Set("Icons.Annotation.ToolBar", new IMAGE_BRUSH_SVG("Annotation_20", Icon20x20))
184 Вызывает Set("Icons.FindFirst", new IMAGE_BRUSH_SVG("ControlsFirst", Icon16x16))
185 Вызывает Set("Icons.FindFirst.ToolBar", new IMAGE_BRUSH_SVG("ControlsFirst", Icon20x20))
186 Вызывает Set("Icons.FindPrevious", new IMAGE_BRUSH_SVG("ControlsPrevious", Icon16x16))
187 Вызывает Set("Icons.FindPrevious.ToolBar", new IMAGE_BRUSH_SVG("ControlsPrevious", Icon20x20))
188 Вызывает Set("Icons.FindNext", new IMAGE_BRUSH_SVG("ControlsNext", Icon16x16))
189 Вызывает Set("Icons.FindNext.ToolBar", new IMAGE_BRUSH_SVG("ControlsNext", Icon20x20))
190 Вызывает Set("Icons.FindLast", new IMAGE_BRUSH_SVG("ControlsLast", Icon16x16))
191 Вызывает Set("Icons.FindLast.ToolBar", new IMAGE_BRUSH_SVG("ControlsLast", Icon20x20))
195 Вызывает Set("Icons.SizeSmall", new IMAGE_BRUSH_SVG("SizeSmall", Icon16x16))
196 Вызывает Set("Icons.SizeSmall.ToolBar", new IMAGE_BRUSH_SVG("SizeSmall_20", Icon20x20))
197 Вызывает Set("Icons.SizeMedium", new IMAGE_BRUSH_SVG("SizeMedium", Icon16x16))
198 Вызывает Set("Icons.SizeMedium.ToolBar", new IMAGE_BRUSH_SVG("SizeMedium_20", Icon20x20))
199 Вызывает Set("Icons.SizeLarge", new IMAGE_BRUSH_SVG("SizeLarge", Icon16x16))
200 Вызывает Set("Icons.SizeLarge.ToolBar", new IMAGE_BRUSH_SVG("SizeLarge_20", Icon20x20))
205 Вызывает Set("Icons.LoadingProfiler", new CORE_IMAGE_BRUSH_SVG("Starship/Common/file", Icon16x16))
210 Вызывает Set("Icons.NetworkingProfiler", new IMAGE_BRUSH_SVG("Networking", Icon16x16))
212 Вызывает Set("Icons.PacketView", new IMAGE_BRUSH_SVG("Packets", Icon16x16))
213 Вызывает Set("Icons.PacketView.ToolBar", new IMAGE_BRUSH_SVG("Packets_20", Icon20x20))
215 Вызывает Set("Icons.PacketContentView", new IMAGE_BRUSH_SVG("PacketContent", Icon16x16))
216 Вызывает Set("Icons.PacketContentView.ToolBar", new IMAGE_BRUSH_SVG("PacketContent_20", Icon20x20))
218 Вызывает Set("Icons.NetStatsView", new IMAGE_BRUSH_SVG("NetStats", Icon16x16))
219 Вызывает Set("Icons.NetStatsView.ToolBar", new IMAGE_BRUSH_SVG("NetStats_20", Icon20x20))
224 Вызывает Set("Icons.MemoryProfiler", new IMAGE_BRUSH_SVG("Memory", Icon16x16))
226 Вызывает Set("Icons.MemTagTreeView", new IMAGE_BRUSH_SVG("MemTags", Icon16x16))
227 Вызывает Set("Icons.MemTagTreeView.ToolBar", new IMAGE_BRUSH_SVG("MemTags_20", Icon20x20))
229 Вызывает Set("Icons.MemInvestigationView", new IMAGE_BRUSH_SVG("MemInvestigation", Icon16x16))
230 Вызывает Set("Icons.MemInvestigationView.ToolBar", new IMAGE_BRUSH_SVG("MemInvestigation_20", Icon20x20))
232 Вызывает Set("Icons.MemAllocTableTreeView", new IMAGE_BRUSH_SVG("MemAllocTable", Icon16x16))
234 Вызывает Set("Icons.ModulesView", new EDITOR_IMAGE_BRUSH_SVG("Starship/Common/Spreadsheet", Icon16x16))
235 Вызывает Set("Icons.ModulesView.ToolBar", new EDITOR_IMAGE_BRUSH_SVG("Starship/Common/Spreadsheet", Icon20x20))
237 Вызывает Set("Icons.AddMemTagGraphs", new CORE_IMAGE_BRUSH_SVG("Starship/Common/plus", Icon16x16))
238 Вызывает Set("Icons.RemoveMemTagGraphs", new CORE_IMAGE_BRUSH_SVG("Starship/Common/Delete", Icon16x16))
240 Вызывает Set("Icons.TagSet.Systems", new IMAGE_BRUSH_SVG("MemTagSet_Systems", Icon16x16))
241 Вызывает Set("Icons.TagSet.Assets", new IMAGE_BRUSH_SVG("MemTagSet_Assets", Icon16x16))
242 Вызывает Set("Icons.TagSet.AssetClasses", new IMAGE_BRUSH_SVG("MemTagSet_AssetClasses", Icon16x16))
243 Вызывает Set("Icons.TagSet.UObjectClasses", new IMAGE_BRUSH_SVG("MemTagSet_AssetClasses", Icon16x16))
244 Вызывает Set("Icons.TagSet.CodeOrContent", new IMAGE_BRUSH_SVG("MemTagSet_AssetClasses", Icon16x16))
246 Вызывает Set("Icons.BudgetSettings", new IMAGE_BRUSH_SVG("BudgetSettings", Icon16x16))
247 Вызывает Set("Icons.TimeMarkerSettings", new IMAGE_BRUSH_SVG("TimeMarkerSettings", Icon16x16))
252 Вызывает Set("Icons.ObjectProfiler", new IMAGE_BRUSH_SVG("MemoryAnalysis_16", Icon16x16))
254 Вызывает Set("Icons.ObjectTableTreeView", new EDITOR_IMAGE_BRUSH_SVG("Starship/Common/Spreadsheet", Icon16x16))
255 Вызывает Set("Icons.ObjectTableTreeView.ToolBar", new EDITOR_IMAGE_BRUSH_SVG("Starship/Common/Spreadsheet", Icon20x20))
257 Вызывает Set("Icons.ObjectDetailsView", new EDITOR_IMAGE_BRUSH_SVG("Starship/Common/Spreadsheet", Icon16x16))
258 Вызывает Set("Icons.ObjectDetailsView.ToolBar", new EDITOR_IMAGE_BRUSH_SVG("Starship/Common/Spreadsheet", Icon20x20))
260 Вызывает Set("ObjectDetailsView.ListView", FTableViewStyle() .SetBackgroundBrush(FSlateNoResource()))
266 Вызывает Set("Icons.GoToTask", new CORE_IMAGE_BRUSH("Icons/Profiler/profiler_ViewColumn_32x", Icon16x16))
267 Вызывает Set("Icons.ShowTaskCriticalPath", new CORE_IMAGE_BRUSH("Icons/Profiler/profiler_HotPath_32x", Icon16x16))
268 Вызывает Set("Icons.ShowTaskTransitions", new CORE_IMAGE_BRUSH("Icons/Profiler/profiler_Calls_32x", Icon16x16))
269 Вызывает Set("Icons.ShowTaskConnections", new CORE_IMAGE_BRUSH("Icons/Profiler/profiler_Calls_32x", Icon16x16))
270 Вызывает Set("Icons.ShowTaskPrerequisites", new CORE_IMAGE_BRUSH("Icons/Profiler/profiler_Calls_32x", Icon16x16))
271 Вызывает Set("Icons.ShowTaskSubsequents", new CORE_IMAGE_BRUSH("Icons/Profiler/profiler_Calls_32x", Icon16x16))
272 Вызывает Set("Icons.ShowParentTasks", new CORE_IMAGE_BRUSH("Icons/Profiler/profiler_Calls_32x", Icon16x16))
273 Вызывает Set("Icons.ShowNestedTasks", new CORE_IMAGE_BRUSH("Icons/Profiler/profiler_Calls_32x", Icon16x16))
274 Вызывает Set("Icons.ShowTaskTrack", new CORE_IMAGE_BRUSH("Icons/Profiler/profiler_Calls_32x", Icon16x16))
275 Вызывает Set("Icons.ShowDetailedTaskTrackInfo", new CORE_IMAGE_BRUSH("Icons/Profiler/profiler_Calls_32x", Icon16x16))
279 Вызывает Set("MainFrame.OpenVisualStudio", new EDITOR_IMAGE_BRUSH_SVG("Starship/Common/VisualStudio", Icon16x16))
280 Вызывает Set("MainFrame.OpenSourceCodeEditor", new EDITOR_IMAGE_BRUSH_SVG("Starship/Common/SourceCodeEditor", Icon16x16))
284 Вызывает Set("Icons.AddGraphSeries", new CORE_IMAGE_BRUSH_SVG("Starship/Common/plus", Icon16x16))
285 Вызывает Set("Icons.RemoveGraphSeries", new CORE_IMAGE_BRUSH_SVG("Starship/Common/close", Icon16x16))
287 Вызывает Set("Icons.AutoScroll", new IMAGE_BRUSH_SVG("AutoScrollRight_20", Icon16x16))
289 Вызывает Set("Icons.ZeroCountFilter", new IMAGE_BRUSH_SVG("ZeroCountFilter", Icon16x16))
291 Вызывает Set("Icons.Function", new IMAGE_BRUSH_SVG("Function", Icon16x16))
293 Вызывает Set("Icons.Pinned", new EDITOR_IMAGE_BRUSH_SVG("Starship/Common/Pinned", Icon16x16))
294 Вызывает Set("Icons.Unpinned", new EDITOR_IMAGE_BRUSH_SVG("Starship/Common/Unpinned", Icon16x16))
296 Вызывает Set("Icons.SelectEventRange", new EDITOR_IMAGE_BRUSH_SVG("Starship/Common/SelectInViewport", Icon16x16))
298 Вызывает Set("Icons.FindInstance", new CORE_IMAGE_BRUSH_SVG("Starship/Common/search", Icon16x16))
299 Вызывает Set("Icons.FindMinInstance", new IMAGE_BRUSH_SVG("SizeSmall", Icon16x16))
300 Вызывает Set("Icons.FindMinInstance.ToolBar", new IMAGE_BRUSH_SVG("SizeSmall_20", Icon20x20))
301 Вызывает Set("Icons.FindMaxInstance", new IMAGE_BRUSH_SVG("SizeLarge", Icon16x16))
302 Вызывает Set("Icons.FindMaxInstance.ToolBar", new IMAGE_BRUSH_SVG("SizeLarge_20", Icon20x20))
307 Вызывает Set("Icons.HotPath.TreeItem", new IMAGE_BRUSH_SVG("HotPath_12", Icon12x12))
308 Вызывает Set("Icons.GpuTimer.TreeItem", new TODO_IMAGE_BRUSH(Icon12x12))
309 Вызывает Set("Icons.CpuTimer.TreeItem", new TODO_IMAGE_BRUSH(Icon12x12))
310 Вызывает Set("Icons.Counter.TreeItem", new TODO_IMAGE_BRUSH(Icon12x12))
311 Вызывает Set("Icons.StatCounter.TreeItem", new TODO_IMAGE_BRUSH(Icon12x12))
312 Вызывает Set("Icons.DataTypeDouble.TreeItem", new TODO_IMAGE_BRUSH(Icon12x12))
313 Вызывает Set("Icons.DataTypeInt64.TreeItem", new TODO_IMAGE_BRUSH(Icon12x12))
314 Вызывает Set("Icons.NetEvent.TreeItem", new TODO_IMAGE_BRUSH(Icon12x12))
316 Вызывает Set("Icons.MemTag.TreeItem", new IMAGE_BRUSH_SVG("MemTags", Icon12x12))
317 Вызывает Set("Icons.SystemMemTag.TreeItem", new IMAGE_BRUSH_SVG("MemTag_System_12", Icon12x12))
318 Вызывает Set("Icons.AssetMemTag.TreeItem", new IMAGE_BRUSH_SVG("MemTag_Asset_12", Icon12x12))
319 Вызывает Set("Icons.ClassMemTag.TreeItem", new IMAGE_BRUSH_SVG("MemTag_Class_12", Icon12x12))
322 Вызывает Set("Icons.UObject.TreeItem", new IMAGE_BRUSH_SVG("Object", Icon12x12))
323 Вызывает Set("Icons.UObject.Group.TreeItem", new IMAGE_BRUSH_SVG("Object", Icon12x12))
324 Вызывает Set("Icons.UField.TreeItem", new CORE_IMAGE_BRUSH_SVG("Starship/Common/box-perspective", Icon12x12))
325 Вызывает Set("Icons.UEnum.TreeItem", new CORE_IMAGE_BRUSH_SVG("Starship/Common/file-tree", Icon12x12))
326 Вызывает Set("Icons.UProperty.TreeItem", new EDITOR_IMAGE_BRUSH_SVG("Starship/Common/tool-properties", Icon12x12))
327 Вызывает Set("Icons.UStruct.TreeItem", new EDITOR_IMAGE_BRUSH_SVG("Starship/Common/Struct", Icon12x12))
328 Вызывает Set("Icons.UClass.TreeItem", new EDITOR_IMAGE_BRUSH_SVG("Starship/Common/Class", Icon12x12))
329 Вызывает Set("Icons.UFunction.TreeItem", new EDITOR_IMAGE_BRUSH_SVG("Starship/GraphEditors/FunctionInputParameter", Icon12x12))
330 Вызывает Set("Icons.UPackage.TreeItem", new EDITOR_IMAGE_BRUSH_SVG("Starship/Common/ProjectPackage", Icon12x12))
333 Вызывает Set("Icons.UTexture.TreeItem", new CORE_IMAGE_BRUSH_SVG("Starship/Common/box-perspective", Icon12x12))
334 Вызывает Set("Icons.UMaterial.TreeItem", new CORE_IMAGE_BRUSH_SVG("Starship/Common/box-perspective", Icon12x12))
335 Вызывает Set("Icons.UStaticMesh.TreeItem", new EDITOR_IMAGE_BRUSH_SVG("Starship/Common/StaticMesh", Icon12x12))
336 Вызывает Set("Icons.USkeletalMesh.TreeItem", new EDITOR_IMAGE_BRUSH_SVG("Starship/Common/SkeletalMesh", Icon12x12))
337 Вызывает Set("Icons.ULevel.TreeItem", new EDITOR_IMAGE_BRUSH_SVG("Starship/Common/Levels", Icon12x12))
338 Вызывает Set("Icons.UWorld.TreeItem", new EDITOR_IMAGE_BRUSH_SVG("Starship/Common/World", Icon12x12))
339 Вызывает Set("Icons.AActor.TreeItem", new EDITOR_IMAGE_BRUSH_SVG("Starship/Common/LitCube", Icon12x12))
341 Вызывает Set("Icons.HasGraph.TreeItem", new IMAGE_BRUSH_SVG("RoundedBullet", Icon12x12))
346 Вызывает Set("Icons.TraceControl", new EDITOR_IMAGE_BRUSH_SVG("Starship/Common/TraceDataFiltering", Icon16x16))
```

<a id="sym-973495"></a>

## FInsightsStyle::Initialize

Source/Developer/TraceInsights/Private/Insights/InsightsStyle.h, строка 19 · prototype

```
void FInsightsStyle::Initialize()
```

[Разбор связанной реализации](symbols-0974.md#sym-973488)

<a id="sym-973496"></a>

## FInsightsStyle::Shutdown

Source/Developer/TraceInsights/Private/Insights/InsightsStyle.h, строка 20 · prototype

```
void FInsightsStyle::Shutdown()
```

[Разбор связанной реализации](symbols-0974.md#sym-973490)

<a id="sym-973497"></a>

## FInsightsStyle::Get

Source/Developer/TraceInsights/Private/Insights/InsightsStyle.h, строка 22 · prototype

```
const ISlateStyle & FInsightsStyle::Get()
```

[Разбор связанной реализации](symbols-0974.md#sym-973487)

<a id="sym-973498"></a>

## FInsightsStyle::GetStyleSetName

Source/Developer/TraceInsights/Private/Insights/InsightsStyle.h, строка 23 · prototype

```
FName FInsightsStyle::GetStyleSetName()
```

[Разбор связанной реализации](symbols-0974.md#sym-973491)

<a id="sym-973499"></a>

## FInsightsStyle::GetColor

Source/Developer/TraceInsights/Private/Insights/InsightsStyle.h, строка 25 · function

```
const FLinearColor & FInsightsStyle::GetColor(FName PropertyName,const ANSICHAR * Specifier=NULL)
```

Возвращает результат StyleInstance->GetColor с аргументами PropertyName, Specifier. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 25–28

```
27 Возвращает StyleInstance->GetColor(PropertyName, Specifier)
```

<a id="sym-973500"></a>

## FInsightsStyle::GetBrush

Source/Developer/TraceInsights/Private/Insights/InsightsStyle.h, строка 30 · function

```
const FSlateBrush * FInsightsStyle::GetBrush(FName PropertyName,const ANSICHAR * Specifier=NULL)
```

Возвращает результат StyleInstance->GetBrush с аргументами PropertyName, Specifier. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает StyleInstance->GetBrush(PropertyName, Specifier)
```

<a id="sym-973501"></a>

## FInsightsStyle::GetOutlineBrush

Source/Developer/TraceInsights/Private/Insights/InsightsStyle.h, строка 35 · function

```
const FSlateBrush * FInsightsStyle::GetOutlineBrush(EHorizontalAlignment HAlign)
```

AST · строки 35–49

```
37 Если (HAlign == HAlign_Left)
39   Возвращает StyleInstance->GetBrush("Border.L")
41 Иначе
41   Если (HAlign == HAlign_Right)
43     Возвращает StyleInstance->GetBrush("Border.R")
45   Иначе
47     Возвращает StyleInstance->GetBrush("Border.TB")
```

<a id="sym-973502"></a>

## FInsightsStyle::FStyle::FStyle

Source/Developer/TraceInsights/Private/Insights/InsightsStyle.h, строка 54 · prototype

```
FInsightsStyle::FStyle::FStyle(const FName & InStyleSetName)
```

[Разбор связанной реализации](symbols-0974.md#sym-973492)

<a id="sym-973503"></a>

## FInsightsStyle::FStyle::Initialize

Source/Developer/TraceInsights/Private/Insights/InsightsStyle.h, строка 56 · prototype

```
void FInsightsStyle::FStyle::Initialize()
```

[Разбор связанной реализации](symbols-0974.md#sym-973494)

<a id="sym-973504"></a>

## FInsightsStyle::FStyle::SyncParentStyles

Source/Developer/TraceInsights/Private/Insights/InsightsStyle.h, строка 58 · prototype

```
void FInsightsStyle::FStyle::SyncParentStyles()
```

[Разбор связанной реализации](symbols-0974.md#sym-973493)

<a id="sym-973505"></a>

## FInsightsStyle::Create

Source/Developer/TraceInsights/Private/Insights/InsightsStyle.h, строка 70 · prototype

```
TSharedRef<FInsightsStyle::FStyle> FInsightsStyle::Create()
```

[Разбор связанной реализации](symbols-0974.md#sym-973489)

<a id="sym-973506"></a>

## UE::Insights::LoadingProfiler::FLoadingProfilerCommands::FLoadingProfilerCommands

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/LoadingProfilerCommands.cpp, строка 22 · function

```
UE::Insights::LoadingProfiler::FLoadingProfilerCommands::FLoadingProfilerCommands()
```

AST · строки 22–29

```
23 Инициализирует — : TCommands<FLoadingProfilerCommands>( TEXT("LoadingProfilerCommands"), NSLOCTEXT("Contexts", "LoadingProfilerCommands", "Insights - Asset Loading Insights"), NAME_None, FInsightsStyle::GetStyleSetName())
28 Пустое тело функции.
```

<a id="sym-973507"></a>

## UE::Insights::LoadingProfiler::FLoadingProfilerCommands::RegisterCommands

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/LoadingProfilerCommands.cpp, строка 35 · function

```
UE_DISABLE_OPTIMIZATION_SHIP void UE::Insights::LoadingProfiler::FLoadingProfilerCommands::RegisterCommands()
```

AST · строки 35–72

```
37 Вызывает UI_COMMAND(ToggleTimingViewVisibility, "Timing", "Toggles the visibility of the main Timing view.", EUserInterfaceActionType::ToggleButton, FInputChord())
43 Вызывает UI_COMMAND(ToggleEventAggregationTreeViewVisibility, "Event Aggregation", "Toggles the visibility of the Event Aggregation table/tree view.", EUserInterfaceActionType::ToggleButton, FInputChord())
49 Вызывает UI_COMMAND(ToggleObjectTypeAggregationTreeViewVisibility, "Object Type Aggregation", "Toggles the visibility of the Object Type Aggregation table/tree view.", EUserInterfaceActionType::ToggleButton, FInputChord())
55 Вызывает UI_COMMAND(TogglePackageDetailsTreeViewVisibility, "Package Details", "Toggles the visibility of the Package Details table/tree view.", EUserInterfaceActionType::ToggleButton, FInputChord())
61 Вызывает UI_COMMAND(ToggleExportDetailsTreeViewVisibility, "Export Details", "Toggles the visibility of the Export Details table/tree view.", EUserInterfaceActionType::ToggleButton, FInputChord())
67 Вызывает UI_COMMAND(ToggleRequestsTreeViewVisibility, "Requests", "Toggles the visibility of the Requests table/tree view.", EUserInterfaceActionType::ToggleButton, FInputChord())
```

<a id="sym-973508"></a>

## UE::Insights::LoadingProfiler::FLoadingProfilerCommands::FLoadingProfilerCommands

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/LoadingProfilerCommands.h, строка 26 · prototype

```
UE::Insights::LoadingProfiler::FLoadingProfilerCommands::FLoadingProfilerCommands()
```

[Разбор связанной реализации](symbols-0974.md#sym-973506)

Комментарий исходника

```
Default constructor.
```

<a id="sym-973509"></a>

## UE::Insights::LoadingProfiler::FLoadingProfilerCommands::RegisterCommands

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/LoadingProfilerCommands.h, строка 29 · prototype

```
void UE::Insights::LoadingProfiler::FLoadingProfilerCommands::RegisterCommands()
```

Комментарий исходника

```
Initialize commands.
```

<a id="sym-973510"></a>

## UE::Insights::LoadingProfiler::FLoadingProfilerActionManager::FLoadingProfilerActionManager

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/LoadingProfilerCommands.h, строка 62 · function

```
UE::Insights::LoadingProfiler::FLoadingProfilerActionManager::FLoadingProfilerActionManager(class FLoadingProfilerManager * Instance)
```

AST · строки 62–64

```
63 Инициализирует — : This(Instance)
64 Пустое тело функции.
```

<a id="sym-973511"></a>

## UE::Insights::LoadingProfiler::DEFINE_LOG_CATEGORY

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/LoadingProfilerManager.cpp, строка 29 · prototype

```
UE::Insights::LoadingProfiler::DEFINE_LOG_CATEGORY(LogLoadingProfiler)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-973512"></a>

## UE::Insights::LoadingProfiler::FLoadingProfilerManager::Get

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/LoadingProfilerManager.cpp, строка 35 · function

```
TSharedPtr<FLoadingProfilerManager> UE::Insights::LoadingProfiler::FLoadingProfilerManager::Get()
```

AST · строки 35–38

```
37 Возвращает FLoadingProfilerManager::Instance
```

<a id="sym-973513"></a>

## UE::Insights::LoadingProfiler::FLoadingProfilerManager::CreateInstance

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/LoadingProfilerManager.cpp, строка 42 · function

```
TSharedPtr<FLoadingProfilerManager> UE::Insights::LoadingProfiler::FLoadingProfilerManager::CreateInstance()
```

AST · строки 42–53

```
44 Вызывает ensure(!FLoadingProfilerManager::Instance.IsValid())
45 Если (FLoadingProfilerManager::Instance.IsValid())
47   Вызывает FLoadingProfilerManager::Instance.Reset()
50 Записывает в FLoadingProfilerManager::Instance значение MakeShared<FLoadingProfilerManager>(FInsightsManager::Get()->GetCommandList())
52 Возвращает FLoadingProfilerManager::Instance
```

<a id="sym-973514"></a>

## UE::Insights::LoadingProfiler::FLoadingProfilerManager::FLoadingProfilerManager

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/LoadingProfilerManager.cpp, строка 57 · function

```
UE::Insights::LoadingProfiler::FLoadingProfilerManager::FLoadingProfilerManager(TSharedRef<FUICommandList> InCommandList)
```

AST · строки 57–63

```
58 Инициализирует — : CommandList(InCommandList) , ActionManager(this) , MajorTabId(FInsightsManagerTabs::LoadingProfilerTabId) , LogListingName("LoadingInsights")
62 Пустое тело функции.
```

<a id="sym-973515"></a>

## UE::Insights::LoadingProfiler::FLoadingProfilerManager::Initialize

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/LoadingProfilerManager.cpp, строка 67 · function

```
void UE::Insights::LoadingProfiler::FLoadingProfilerManager::Initialize(IUnrealInsightsModule & InsightsModule)
```

AST · строки 67–87

```
69 Вызывает ensure(!bIsInitialized)
70 Если (bIsInitialized)
72   Завершает вызов без значения
74 Записывает в bIsInitialized значение true
76 Вызывает UE_LOGF(LogLoadingProfiler, Log, "Initialize")
79 Записывает в OnTick значение FTickerDelegate::CreateSP(this, &FLoadingProfilerManager::Tick)
80 Записывает в OnTickHandle значение FTSTicker::GetCoreTicker().AddTicker(OnTick, 0.0f)
82 Вызывает FLoadingProfilerCommands::Register()
83 Вызывает BindCommands()
85 Вызывает FInsightsManager::Get()->GetSessionChangedEvent().AddSP(this, &FLoadingProfilerManager::OnSessionChanged)
86 Вызывает OnSessionChanged()
```

<a id="sym-973516"></a>

## UE::Insights::LoadingProfiler::FLoadingProfilerManager::Shutdown

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/LoadingProfilerManager.cpp, строка 91 · function

```
void UE::Insights::LoadingProfiler::FLoadingProfilerManager::Shutdown()
```

AST · строки 91–119

```
93 Если (!bIsInitialized)
95   Завершает вызов без значения
97 Записывает в bIsInitialized значение false
100 Если (FModuleManager::Get().IsModuleLoaded("MessageLog"))
102   Объявляет — FMessageLogModule& MessageLogModule = FModuleManager::LoadModuleChecked<FMessageLogModule>("MessageLog");
103   Если (MessageLogModule.IsRegisteredLogListing(GetLogListingName()))
105     Вызывает MessageLogModule.UnregisterLogListing(GetLogListingName())
109 Вызывает FInsightsManager::Get()->GetSessionChangedEvent().RemoveAll(this)
111 Вызывает FLoadingProfilerCommands::Unregister()
114 Вызывает FTSTicker::RemoveTicker(OnTickHandle)
116 Вызывает FLoadingProfilerManager::Instance.Reset()
118 Вызывает UE_LOGF(LogLoadingProfiler, Log, "Shutdown")
```

<a id="sym-973517"></a>

## UE::Insights::LoadingProfiler::FLoadingProfilerManager::~FLoadingProfilerManager

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/LoadingProfilerManager.cpp, строка 123 · function

```
UE::Insights::LoadingProfiler::FLoadingProfilerManager::~FLoadingProfilerManager()
```

Передаёт управление ensure с аргументами !bIsInitialized. Сам вызов записан как отдельная инструкция.

AST · строки 123–126

```
125 Вызывает ensure(!bIsInitialized)
```

<a id="sym-973518"></a>

## UE::Insights::LoadingProfiler::FLoadingProfilerManager::BindCommands

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/LoadingProfilerManager.cpp, строка 130 · function

```
void UE::Insights::LoadingProfiler::FLoadingProfilerManager::BindCommands()
```

AST · строки 130–138

```
132 Вызывает ActionManager.Map_ToggleTimingViewVisibility()
133 Вызывает ActionManager.Map_ToggleEventAggregationTreeViewVisibility()
134 Вызывает ActionManager.Map_ToggleObjectTypeAggregationTreeViewVisibility()
135 Вызывает ActionManager.Map_TogglePackageDetailsTreeViewVisibility()
136 Вызывает ActionManager.Map_ToggleExportDetailsTreeViewVisibility()
137 Вызывает ActionManager.Map_ToggleRequestsTreeViewVisibility()
```

<a id="sym-973519"></a>

## UE::Insights::LoadingProfiler::FLoadingProfilerManager::RegisterMajorTabs

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/LoadingProfilerManager.cpp, строка 142 · function

```
void UE::Insights::LoadingProfiler::FLoadingProfilerManager::RegisterMajorTabs(IUnrealInsightsModule & InsightsModule)
```

AST · строки 142–162

```
144 Если (!bIsTabRegistered)
146   Записывает в bIsTabRegistered значение true
147   Объявляет — const FInsightsMajorTabConfig& Config = InsightsModule.FindMajorTabConfig(MajorTabId);
148   Если (Config.bIsAvailable)
151     Объявляет — FTabSpawnerEntry& TabSpawnerEntry = FGlobalTabmanager::Get()->RegisterNomadTabSpawner(MajorTabId, FOnSpawnTab::CreateRaw(this, &FLoadingProfilerManager::SpawnTab), FCanSpawnTab::CreateRaw(this, &FLoadingProfilerManager::CanSpawnTab)) .SetDisplayName(Config.TabLabel.IsSet() ? Config.TabLabel.GetValue() : LOCTEXT("LoadingProfilerTabTitle", "Asset Loading Insights")) .SetTooltipText(Config.TabTooltip.IsSet() ? Config.TabTooltip.GetValue() : LOCTEXT("LoadingProfilerTooltipText", "Open the Asset Loading Insights tab.")) .SetIcon(Config.TabIcon.IsSet() ? Config.TabIcon.GetValue() : FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.LoadingProfiler"));
158     Объявляет — TSharedRef<FWorkspaceItem> Group = Config.WorkspaceGroup.IsValid() ? Config.WorkspaceGroup.ToSharedRef() : FInsightsManager::Get()->GetInsightsMenuBuilder()->GetInsightsToolsGroup();
159     Вызывает TabSpawnerEntry.SetGroup(Group)
```

<a id="sym-973520"></a>

## UE::Insights::LoadingProfiler::FLoadingProfilerManager::UnregisterMajorTabs

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/LoadingProfilerManager.cpp, строка 166 · function

```
void UE::Insights::LoadingProfiler::FLoadingProfilerManager::UnregisterMajorTabs()
```

AST · строки 166–170

```
168 Вызывает FGlobalTabmanager::Get()->UnregisterNomadTabSpawner(MajorTabId)
169 Записывает в bIsTabRegistered значение false
```

<a id="sym-973521"></a>

## UE::Insights::LoadingProfiler::FLoadingProfilerManager::SpawnTab

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/LoadingProfilerManager.cpp, строка 174 · function

```
TSharedRef<SDockTab> UE::Insights::LoadingProfiler::FLoadingProfilerManager::SpawnTab(const FSpawnTabArgs & Args)
```

AST · строки 174–189

```
176 Объявляет — const TSharedRef<SDockTab> DockTab = SNew(SDockTab) .TabRole(ETabRole::NomadTab);
180 Вызывает DockTab->SetOnTabClosed(SDockTab::FOnTabClosedCallback::CreateRaw(this, &FLoadingProfilerManager::OnTabClosed))
183 Объявляет — TSharedRef<SLoadingProfilerWindow> Window = SNew(SLoadingProfilerWindow, DockTab, Args.GetOwnerWindow());
184 Вызывает DockTab->SetContent(Window)
186 Вызывает AssignProfilerWindow(Window)
188 Возвращает DockTab
```

<a id="sym-973522"></a>

## UE::Insights::LoadingProfiler::FLoadingProfilerManager::CanSpawnTab

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/LoadingProfilerManager.cpp, строка 193 · function

```
bool UE::Insights::LoadingProfiler::FLoadingProfilerManager::CanSpawnTab(const FSpawnTabArgs & Args) const
```

AST · строки 193–196

```
195 Возвращает bIsAvailable
```

<a id="sym-973523"></a>

## UE::Insights::LoadingProfiler::FLoadingProfilerManager::OnTabClosed

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/LoadingProfilerManager.cpp, строка 200 · function

```
void UE::Insights::LoadingProfiler::FLoadingProfilerManager::OnTabClosed(TSharedRef<SDockTab> TabBeingClosed)
```

AST · строки 200–208

```
202 Вызывает OnWindowClosedEvent()
204 Вызывает RemoveProfilerWindow()
207 Вызывает TabBeingClosed->SetOnTabClosed(SDockTab::FOnTabClosedCallback())
```

<a id="sym-973524"></a>

## UE::Insights::LoadingProfiler::FLoadingProfilerManager::GetCommandList

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/LoadingProfilerManager.cpp, строка 212 · function

```
const TSharedRef<FUICommandList> UE::Insights::LoadingProfiler::FLoadingProfilerManager::GetCommandList() const
```

AST · строки 212–215

```
214 Возвращает CommandList
```

<a id="sym-973525"></a>

## UE::Insights::LoadingProfiler::FLoadingProfilerManager::GetCommands

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/LoadingProfilerManager.cpp, строка 219 · function

```
const FLoadingProfilerCommands & UE::Insights::LoadingProfiler::FLoadingProfilerManager::GetCommands()
```

Возвращает результат FLoadingProfilerCommands::Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 219–222

```
221 Возвращает FLoadingProfilerCommands::Get()
```

<a id="sym-973526"></a>

## UE::Insights::LoadingProfiler::FLoadingProfilerManager::GetActionManager

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/LoadingProfilerManager.cpp, строка 226 · function

```
FLoadingProfilerActionManager & UE::Insights::LoadingProfiler::FLoadingProfilerManager::GetActionManager()
```

Границы Ctags · строки 226–229

```
228 Возвращает FLoadingProfilerManager::Instance->ActionManager
```

<a id="sym-973527"></a>

## UE::Insights::LoadingProfiler::FLoadingProfilerManager::Tick

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/LoadingProfilerManager.cpp, строка 233 · function

```
bool UE::Insights::LoadingProfiler::FLoadingProfilerManager::Tick(float DeltaTime)
```

AST · строки 233–283

```
236 Если (!bIsAvailable && AvailabilityCheck.Tick())
238   Объявляет — bool bIsProviderAvailable = false;
240   Объявляет — TSharedPtr<FInsightsManager> InsightsManager = FInsightsManager::Get();
241   Вызывает check(InsightsManager.IsValid())
243   Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> Session = InsightsManager->GetSession();
244   Если (Session.IsValid())
246     Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*Session.Get());
248     Если (Session->IsAnalysisComplete())
251       Вызывает AvailabilityCheck.Disable()
254     Объявляет — const TraceServices::ILoadTimeProfilerProvider* LoadTimeProfilerProvider = TraceServices::ReadLoadTimeProfilerProvider(*Session.Get());
255     Если (LoadTimeProfilerProvider)
257       Записывает в bIsProviderAvailable значение (LoadTimeProfilerProvider->GetTimelineCount() > 0)
260   Иначе
263     Вызывает AvailabilityCheck.Disable()
266   Если (bIsProviderAvailable)
268     Записывает в bIsAvailable значение true
270     Объявляет — FMessageLogModule& MessageLogModule = FModuleManager::LoadModuleChecked<FMessageLogModule>("MessageLog");
271     Вызывает MessageLogModule.RegisterLogListing(GetLogListingName(), LOCTEXT("LoadingInsights", "Loading Insights"))
272     Вызывает MessageLogModule.EnableMessageLogDisplay(true)
274     Если (FGlobalTabmanager::Get()->HasTabSpawner(MajorTabId))
276       Вызывает UE_LOGF(LogLoadingProfiler, Log, "Opening the \"Asset Loading Insights\" tab...")
277       Вызывает FGlobalTabmanager::Get()->TryInvokeTab(MajorTabId)
282 Возвращает true
```

<a id="sym-973528"></a>

## UE::Insights::LoadingProfiler::FLoadingProfilerManager::OnSessionChanged

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/LoadingProfilerManager.cpp, строка 287 · function

```
void UE::Insights::LoadingProfiler::FLoadingProfilerManager::OnSessionChanged()
```

AST · строки 287–306

```
289 Вызывает UE_LOGF(LogLoadingProfiler, Log, "OnSessionChanged")
291 Записывает в bIsAvailable значение false
292 Если (FInsightsManager::Get()->GetSession().IsValid())
294   Вызывает AvailabilityCheck.Enable(0.3)
296 Иначе
298   Вызывает AvailabilityCheck.Disable()
301 Объявляет — TSharedPtr<SLoadingProfilerWindow> Wnd = GetProfilerWindow();
302 Если (Wnd)
304   Вызывает Wnd->Reset()
```

<a id="sym-973529"></a>

## UE::Insights::LoadingProfiler::FLoadingProfilerManager::ShowHideTimingView

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/LoadingProfilerManager.cpp, строка 310 · function

```
void UE::Insights::LoadingProfiler::FLoadingProfilerManager::ShowHideTimingView(const bool bIsVisible)
```

AST · строки 310–319

```
312 Записывает в bIsTimingViewVisible значение bIsVisible
314 Объявляет — TSharedPtr<SLoadingProfilerWindow> Wnd = GetProfilerWindow();
315 Если (Wnd)
317   Вызывает Wnd->ShowHideTab(FLoadingProfilerTabs::TimingViewID, bIsVisible)
```

<a id="sym-973530"></a>

## UE::Insights::LoadingProfiler::FLoadingProfilerManager::ShowHideEventAggregationTreeView

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/LoadingProfilerManager.cpp, строка 323 · function

```
void UE::Insights::LoadingProfiler::FLoadingProfilerManager::ShowHideEventAggregationTreeView(const bool bIsVisible)
```

AST · строки 323–332

```
325 Записывает в bIsEventAggregationTreeViewVisible значение bIsVisible
327 Объявляет — TSharedPtr<SLoadingProfilerWindow> Wnd = GetProfilerWindow();
328 Если (Wnd)
330   Вызывает Wnd->ShowHideTab(FLoadingProfilerTabs::EventAggregationTreeViewID, bIsVisible)
```

<a id="sym-973531"></a>

## UE::Insights::LoadingProfiler::FLoadingProfilerManager::ShowHideObjectTypeAggregationTreeView

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/LoadingProfilerManager.cpp, строка 336 · function

```
void UE::Insights::LoadingProfiler::FLoadingProfilerManager::ShowHideObjectTypeAggregationTreeView(const bool bIsVisible)
```

AST · строки 336–345

```
338 Записывает в bIsObjectTypeAggregationTreeViewVisible значение bIsVisible
340 Объявляет — TSharedPtr<SLoadingProfilerWindow> Wnd = GetProfilerWindow();
341 Если (Wnd)
343   Вызывает Wnd->ShowHideTab(FLoadingProfilerTabs::ObjectTypeAggregationTreeViewID, bIsVisible)
```

<a id="sym-973532"></a>

## UE::Insights::LoadingProfiler::FLoadingProfilerManager::ShowHidePackageDetailsTreeView

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/LoadingProfilerManager.cpp, строка 349 · function

```
void UE::Insights::LoadingProfiler::FLoadingProfilerManager::ShowHidePackageDetailsTreeView(const bool bIsVisible)
```

AST · строки 349–358

```
351 Записывает в bIsPackageDetailsTreeViewVisible значение bIsVisible
353 Объявляет — TSharedPtr<SLoadingProfilerWindow> Wnd = GetProfilerWindow();
354 Если (Wnd)
356   Вызывает Wnd->ShowHideTab(FLoadingProfilerTabs::PackageDetailsTreeViewID, bIsVisible)
```

<a id="sym-973533"></a>

## UE::Insights::LoadingProfiler::FLoadingProfilerManager::ShowHideExportDetailsTreeView

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/LoadingProfilerManager.cpp, строка 362 · function

```
void UE::Insights::LoadingProfiler::FLoadingProfilerManager::ShowHideExportDetailsTreeView(const bool bIsVisible)
```

AST · строки 362–371

```
364 Записывает в bIsExportDetailsTreeViewVisible значение bIsVisible
366 Объявляет — TSharedPtr<SLoadingProfilerWindow> Wnd = GetProfilerWindow();
367 Если (Wnd)
369   Вызывает Wnd->ShowHideTab(FLoadingProfilerTabs::ExportDetailsTreeViewID, bIsVisible)
```

<a id="sym-973534"></a>

## UE::Insights::LoadingProfiler::FLoadingProfilerManager::ShowHideRequestsTreeView

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/LoadingProfilerManager.cpp, строка 375 · function

```
void UE::Insights::LoadingProfiler::FLoadingProfilerManager::ShowHideRequestsTreeView(const bool bIsVisible)
```

AST · строки 375–384

```
377 Записывает в bIsRequestsTreeViewVisible значение bIsVisible
379 Объявляет — TSharedPtr<SLoadingProfilerWindow> Wnd = GetProfilerWindow();
380 Если (Wnd)
382   Вызывает Wnd->ShowHideTab(FLoadingProfilerTabs::RequestsTreeViewID, bIsVisible)
```

<a id="sym-973535"></a>

## UE::Insights::LoadingProfiler::FLoadingProfilerManager::OnWindowClosedEvent

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/LoadingProfilerManager.cpp, строка 388 · function

```
void UE::Insights::LoadingProfiler::FLoadingProfilerManager::OnWindowClosedEvent()
```

AST · строки 388–399

```
390 Объявляет — TSharedPtr<SLoadingProfilerWindow> Wnd = GetProfilerWindow();
391 Если (Wnd)
393   Объявляет — TSharedPtr<TimingProfiler::STimingView> TimingView = Wnd->GetTimingView();
394   Если (TimingView)
396     Вызывает TimingView->CloseQuickFindTab()
```

<a id="sym-973536"></a>

## UE::Insights::LoadingProfiler::DECLARE_LOG_CATEGORY_EXTERN

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/LoadingProfilerManager.h, строка 24 · prototype

```
UE::Insights::LoadingProfiler::DECLARE_LOG_CATEGORY_EXTERN(LogLoadingProfiler,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-973537"></a>

## UE::Insights::LoadingProfiler::FLoadingProfilerManager::FLoadingProfilerManager

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/LoadingProfilerManager.h, строка 36 · prototype

```
UE::Insights::LoadingProfiler::FLoadingProfilerManager::FLoadingProfilerManager(TSharedRef<FUICommandList> InCommandList)
```

[Разбор связанной реализации](symbols-0974.md#sym-973514)

Комментарий исходника

```
Creates the Loading Profiler manager, only one instance can exist.
```

<a id="sym-973538"></a>

## UE::Insights::LoadingProfiler::FLoadingProfilerManager::~FLoadingProfilerManager

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/LoadingProfilerManager.h, строка 39 · prototype

```
UE::Insights::LoadingProfiler::FLoadingProfilerManager::~FLoadingProfilerManager()
```

[Разбор связанной реализации](symbols-0974.md#sym-973517)

Комментарий исходника

```
Virtual destructor.
```

<a id="sym-973539"></a>

## UE::Insights::LoadingProfiler::FLoadingProfilerManager::CreateInstance

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/LoadingProfilerManager.h, строка 42 · prototype

```
TSharedPtr<FLoadingProfilerManager> UE::Insights::LoadingProfiler::FLoadingProfilerManager::CreateInstance()
```

[Разбор связанной реализации](symbols-0974.md#sym-973513)

Комментарий исходника

```
Creates an instance of the Loading Profiler manager.
```

<a id="sym-973540"></a>

## UE::Insights::LoadingProfiler::FLoadingProfilerManager::Get

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/LoadingProfilerManager.h, строка 51 · prototype

```
TSharedPtr<FLoadingProfilerManager> UE::Insights::LoadingProfiler::FLoadingProfilerManager::Get()
```

[Разбор связанной реализации](symbols-0974.md#sym-973512)

Комментарий исходника

```
@return the global instance of the Loading Profiler manager.
This is an internal singleton and cannot be used outside TraceInsights.
For external use:
    IUnrealInsightsModule& Module = FModuleManager::Get().LoadModuleChecked<IUnrealInsightsModule>("TraceInsights");
    Module.GetLoadingProfilerManager();
```

<a id="sym-973541"></a>

## UE::Insights::LoadingProfiler::FLoadingProfilerManager::IsAvailable

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/LoadingProfilerManager.h, строка 53 · function

```
bool UE::Insights::LoadingProfiler::FLoadingProfilerManager::IsAvailable() const
```

AST · строки 53–53

```
53 Возвращает bIsAvailable
```

<a id="sym-973542"></a>

## UE::Insights::LoadingProfiler::FLoadingProfilerManager::Initialize

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/LoadingProfilerManager.h, строка 58 · prototype

```
void UE::Insights::LoadingProfiler::FLoadingProfilerManager::Initialize(IUnrealInsightsModule & InsightsModule)
```

[Разбор связанной реализации](symbols-0974.md#sym-973515)

<a id="sym-973543"></a>

## UE::Insights::LoadingProfiler::FLoadingProfilerManager::Shutdown

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/LoadingProfilerManager.h, строка 59 · prototype

```
void UE::Insights::LoadingProfiler::FLoadingProfilerManager::Shutdown()
```

[Разбор связанной реализации](symbols-0974.md#sym-973516)

<a id="sym-973544"></a>

## UE::Insights::LoadingProfiler::FLoadingProfilerManager::RegisterMajorTabs

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/LoadingProfilerManager.h, строка 60 · prototype

```
void UE::Insights::LoadingProfiler::FLoadingProfilerManager::RegisterMajorTabs(IUnrealInsightsModule & InsightsModule)
```

[Разбор связанной реализации](symbols-0974.md#sym-973519)

<a id="sym-973545"></a>

## UE::Insights::LoadingProfiler::FLoadingProfilerManager::UnregisterMajorTabs

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/LoadingProfilerManager.h, строка 61 · prototype

```
void UE::Insights::LoadingProfiler::FLoadingProfilerManager::UnregisterMajorTabs()
```

[Разбор связанной реализации](symbols-0974.md#sym-973520)

<a id="sym-973546"></a>

## UE::Insights::LoadingProfiler::FLoadingProfilerManager::OnWindowClosedEvent

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/LoadingProfilerManager.h, строка 62 · prototype

```
void UE::Insights::LoadingProfiler::FLoadingProfilerManager::OnWindowClosedEvent()
```

[Разбор связанной реализации](symbols-0974.md#sym-973535)

<a id="sym-973547"></a>

## UE::Insights::LoadingProfiler::FLoadingProfilerManager::GetCommandList

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/LoadingProfilerManager.h, строка 67 · prototype

```
const TSharedRef<FUICommandList> UE::Insights::LoadingProfiler::FLoadingProfilerManager::GetCommandList() const
```

[Разбор связанной реализации](symbols-0974.md#sym-973524)

Комментарий исходника

```
@return UI command list for the Loading Profiler manager.
```

<a id="sym-973548"></a>

## UE::Insights::LoadingProfiler::FLoadingProfilerManager::GetCommands

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/LoadingProfilerManager.h, строка 70 · prototype

```
const FLoadingProfilerCommands & UE::Insights::LoadingProfiler::FLoadingProfilerManager::GetCommands()
```

[Разбор связанной реализации](symbols-0974.md#sym-973525)

Комментарий исходника

```
@return an instance of the Loading Profiler commands.
```

<a id="sym-973549"></a>

## UE::Insights::LoadingProfiler::FLoadingProfilerManager::GetActionManager

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/LoadingProfilerManager.h, строка 73 · prototype

```
FLoadingProfilerActionManager & UE::Insights::LoadingProfiler::FLoadingProfilerManager::GetActionManager()
```

[Разбор связанной реализации](symbols-0974.md#sym-973526)

Комментарий исходника

```
@return an instance of the Loading Profiler action manager.
```

<a id="sym-973550"></a>

## UE::Insights::LoadingProfiler::FLoadingProfilerManager::GetProfilerWindow

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/LoadingProfilerManager.h, строка 79 · function

```
TSharedPtr<SLoadingProfilerWindow> UE::Insights::LoadingProfiler::FLoadingProfilerManager::GetProfilerWindow() const
```

Возвращает результат ProfilerWindowWeakPtr.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–82

```
81 Возвращает ProfilerWindowWeakPtr.Pin()
```

<a id="sym-973551"></a>

## UE::Insights::LoadingProfiler::FLoadingProfilerManager::GetMajorTabId

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/LoadingProfilerManager.h, строка 84 · function

```
const FName & UE::Insights::LoadingProfiler::FLoadingProfilerManager::GetMajorTabId() const
```

Границы Ctags · строки 84–84

```
84 Возвращает MajorTabId
```

<a id="sym-973552"></a>

## UE::Insights::LoadingProfiler::FLoadingProfilerManager::GetLogListingName

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/LoadingProfilerManager.h, строка 85 · function

```
const FName & UE::Insights::LoadingProfiler::FLoadingProfilerManager::GetLogListingName() const
```

Границы Ctags · строки 85–85

```
85 Возвращает LogListingName
```

<a id="sym-973553"></a>

## UE::Insights::LoadingProfiler::FLoadingProfilerManager::IsTimingViewVisible

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/LoadingProfilerManager.h, строка 91 · function

```
const bool UE::Insights::LoadingProfiler::FLoadingProfilerManager::IsTimingViewVisible() const
```

AST · строки 91–91

```
91 Возвращает bIsTimingViewVisible
```

<a id="sym-973554"></a>

## UE::Insights::LoadingProfiler::FLoadingProfilerManager::SetTimingViewVisible

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/LoadingProfilerManager.h, строка 92 · function

```
void UE::Insights::LoadingProfiler::FLoadingProfilerManager::SetTimingViewVisible(const bool bIsVisible)
```

Выполняет присваивание bIsTimingViewVisible из bIsVisible. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 92–92

```
92 Записывает в bIsTimingViewVisible значение bIsVisible
```

<a id="sym-973555"></a>

## UE::Insights::LoadingProfiler::FLoadingProfilerManager::ShowHideTimingView

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/LoadingProfilerManager.h, строка 93 · prototype

```
void UE::Insights::LoadingProfiler::FLoadingProfilerManager::ShowHideTimingView(const bool bIsVisible)
```

[Разбор связанной реализации](symbols-0974.md#sym-973529)

<a id="sym-973556"></a>

## UE::Insights::LoadingProfiler::FLoadingProfilerManager::IsEventAggregationTreeViewVisible

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/LoadingProfilerManager.h, строка 96 · function

```
const bool UE::Insights::LoadingProfiler::FLoadingProfilerManager::IsEventAggregationTreeViewVisible() const
```

AST · строки 96–96

```
96 Возвращает bIsEventAggregationTreeViewVisible
```

<a id="sym-973557"></a>

## UE::Insights::LoadingProfiler::FLoadingProfilerManager::SetEventAggregationTreeViewVisible

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/LoadingProfilerManager.h, строка 97 · function

```
void UE::Insights::LoadingProfiler::FLoadingProfilerManager::SetEventAggregationTreeViewVisible(const bool bIsVisible)
```

Выполняет присваивание bIsEventAggregationTreeViewVisible из bIsVisible. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 97–97

```
97 Записывает в bIsEventAggregationTreeViewVisible значение bIsVisible
```

<a id="sym-973558"></a>

## UE::Insights::LoadingProfiler::FLoadingProfilerManager::ShowHideEventAggregationTreeView

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/LoadingProfilerManager.h, строка 98 · prototype

```
void UE::Insights::LoadingProfiler::FLoadingProfilerManager::ShowHideEventAggregationTreeView(const bool bIsVisible)
```

[Разбор связанной реализации](symbols-0974.md#sym-973530)

<a id="sym-973559"></a>

## UE::Insights::LoadingProfiler::FLoadingProfilerManager::IsObjectTypeAggregationTreeViewVisible

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/LoadingProfilerManager.h, строка 101 · function

```
const bool UE::Insights::LoadingProfiler::FLoadingProfilerManager::IsObjectTypeAggregationTreeViewVisible() const
```

AST · строки 101–101

```
101 Возвращает bIsObjectTypeAggregationTreeViewVisible
```

<a id="sym-973560"></a>

## UE::Insights::LoadingProfiler::FLoadingProfilerManager::SetObjectTypeAggregationTreeViewVisible

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/LoadingProfilerManager.h, строка 102 · function

```
void UE::Insights::LoadingProfiler::FLoadingProfilerManager::SetObjectTypeAggregationTreeViewVisible(const bool bIsVisible)
```

Выполняет присваивание bIsObjectTypeAggregationTreeViewVisible из bIsVisible. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 102–102

```
102 Записывает в bIsObjectTypeAggregationTreeViewVisible значение bIsVisible
```

<a id="sym-973561"></a>

## UE::Insights::LoadingProfiler::FLoadingProfilerManager::ShowHideObjectTypeAggregationTreeView

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/LoadingProfilerManager.h, строка 103 · prototype

```
void UE::Insights::LoadingProfiler::FLoadingProfilerManager::ShowHideObjectTypeAggregationTreeView(const bool bIsVisible)
```

[Разбор связанной реализации](symbols-0974.md#sym-973531)

<a id="sym-973562"></a>

## UE::Insights::LoadingProfiler::FLoadingProfilerManager::IsPackageDetailsTreeViewVisible

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/LoadingProfilerManager.h, строка 106 · function

```
const bool UE::Insights::LoadingProfiler::FLoadingProfilerManager::IsPackageDetailsTreeViewVisible() const
```

AST · строки 106–106

```
106 Возвращает bIsPackageDetailsTreeViewVisible
```

<a id="sym-973563"></a>

## UE::Insights::LoadingProfiler::FLoadingProfilerManager::SetPackageDetailsTreeViewVisible

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/LoadingProfilerManager.h, строка 107 · function

```
void UE::Insights::LoadingProfiler::FLoadingProfilerManager::SetPackageDetailsTreeViewVisible(const bool bIsVisible)
```

Выполняет присваивание bIsPackageDetailsTreeViewVisible из bIsVisible. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 107–107

```
107 Записывает в bIsPackageDetailsTreeViewVisible значение bIsVisible
```

<a id="sym-973564"></a>

## UE::Insights::LoadingProfiler::FLoadingProfilerManager::ShowHidePackageDetailsTreeView

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/LoadingProfilerManager.h, строка 108 · prototype

```
void UE::Insights::LoadingProfiler::FLoadingProfilerManager::ShowHidePackageDetailsTreeView(const bool bIsVisible)
```

[Разбор связанной реализации](symbols-0974.md#sym-973532)

<a id="sym-973565"></a>

## UE::Insights::LoadingProfiler::FLoadingProfilerManager::IsExportDetailsTreeViewVisible

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/LoadingProfilerManager.h, строка 111 · function

```
const bool UE::Insights::LoadingProfiler::FLoadingProfilerManager::IsExportDetailsTreeViewVisible() const
```

AST · строки 111–111

```
111 Возвращает bIsExportDetailsTreeViewVisible
```

<a id="sym-973566"></a>

## UE::Insights::LoadingProfiler::FLoadingProfilerManager::SetExportDetailsTreeViewVisible

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/LoadingProfilerManager.h, строка 112 · function

```
void UE::Insights::LoadingProfiler::FLoadingProfilerManager::SetExportDetailsTreeViewVisible(const bool bIsVisible)
```

Выполняет присваивание bIsExportDetailsTreeViewVisible из bIsVisible. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 112–112

```
112 Записывает в bIsExportDetailsTreeViewVisible значение bIsVisible
```

<a id="sym-973567"></a>

## UE::Insights::LoadingProfiler::FLoadingProfilerManager::ShowHideExportDetailsTreeView

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/LoadingProfilerManager.h, строка 113 · prototype

```
void UE::Insights::LoadingProfiler::FLoadingProfilerManager::ShowHideExportDetailsTreeView(const bool bIsVisible)
```

[Разбор связанной реализации](symbols-0974.md#sym-973533)

<a id="sym-973568"></a>

## UE::Insights::LoadingProfiler::FLoadingProfilerManager::IsRequestsTreeViewVisible

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/LoadingProfilerManager.h, строка 116 · function

```
const bool UE::Insights::LoadingProfiler::FLoadingProfilerManager::IsRequestsTreeViewVisible() const
```

AST · строки 116–116

```
116 Возвращает bIsRequestsTreeViewVisible
```

<a id="sym-973569"></a>

## UE::Insights::LoadingProfiler::FLoadingProfilerManager::SetRequestsTreeViewVisible

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/LoadingProfilerManager.h, строка 117 · function

```
void UE::Insights::LoadingProfiler::FLoadingProfilerManager::SetRequestsTreeViewVisible(const bool bIsVisible)
```

Выполняет присваивание bIsRequestsTreeViewVisible из bIsVisible. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 117–117

```
117 Записывает в bIsRequestsTreeViewVisible значение bIsVisible
```

<a id="sym-973570"></a>

## UE::Insights::LoadingProfiler::FLoadingProfilerManager::ShowHideRequestsTreeView

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/LoadingProfilerManager.h, строка 118 · prototype

```
void UE::Insights::LoadingProfiler::FLoadingProfilerManager::ShowHideRequestsTreeView(const bool bIsVisible)
```

[Разбор связанной реализации](symbols-0974.md#sym-973534)

<a id="sym-973571"></a>

## UE::Insights::LoadingProfiler::FLoadingProfilerManager::OnSessionChanged

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/LoadingProfilerManager.h, строка 122 · prototype

```
void UE::Insights::LoadingProfiler::FLoadingProfilerManager::OnSessionChanged()
```

[Разбор связанной реализации](symbols-0974.md#sym-973528)

<a id="sym-973572"></a>

## UE::Insights::LoadingProfiler::FLoadingProfilerManager::BindCommands

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/LoadingProfilerManager.h, строка 126 · prototype

```
void UE::Insights::LoadingProfiler::FLoadingProfilerManager::BindCommands()
```

[Разбор связанной реализации](symbols-0974.md#sym-973518)

Комментарий исходника

```
Binds our UI commands to delegates.
```

<a id="sym-973573"></a>

## UE::Insights::LoadingProfiler::FLoadingProfilerManager::SpawnTab

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/LoadingProfilerManager.h, строка 129 · prototype

```
TSharedRef<SDockTab> UE::Insights::LoadingProfiler::FLoadingProfilerManager::SpawnTab(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0974.md#sym-973521)

Комментарий исходника

```
Called to spawn the Loading Profiler major tab.
```

<a id="sym-973574"></a>

## UE::Insights::LoadingProfiler::FLoadingProfilerManager::CanSpawnTab

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/LoadingProfilerManager.h, строка 131 · prototype

```
bool UE::Insights::LoadingProfiler::FLoadingProfilerManager::CanSpawnTab(const FSpawnTabArgs & Args) const
```

[Разбор связанной реализации](symbols-0974.md#sym-973522)

<a id="sym-973575"></a>

## UE::Insights::LoadingProfiler::FLoadingProfilerManager::OnTabClosed

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/LoadingProfilerManager.h, строка 134 · prototype

```
void UE::Insights::LoadingProfiler::FLoadingProfilerManager::OnTabClosed(TSharedRef<SDockTab> TabBeingClosed)
```

[Разбор связанной реализации](symbols-0974.md#sym-973523)

Комментарий исходника

```
Callback called when the Loading Profiler major tab is closed.
```

<a id="sym-973576"></a>

## UE::Insights::LoadingProfiler::FLoadingProfilerManager::Tick

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/LoadingProfilerManager.h, строка 137 · prototype

```
bool UE::Insights::LoadingProfiler::FLoadingProfilerManager::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0974.md#sym-973527)

Комментарий исходника

```
Updates this manager, done through FCoreTicker.
```

<a id="sym-973577"></a>

## UE::Insights::LoadingProfiler::FLoadingProfilerManager::AssignProfilerWindow

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/LoadingProfilerManager.h, строка 139 · function

```
void UE::Insights::LoadingProfiler::FLoadingProfilerManager::AssignProfilerWindow(const TSharedRef<SLoadingProfilerWindow> & InProfilerWindow)
```

Выполняет присваивание ProfilerWindowWeakPtr из InProfilerWindow. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 139–142

```
141 Записывает в ProfilerWindowWeakPtr значение InProfilerWindow
```

<a id="sym-973578"></a>

## UE::Insights::LoadingProfiler::FLoadingProfilerManager::RemoveProfilerWindow

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/LoadingProfilerManager.h, строка 144 · function

```
void UE::Insights::LoadingProfiler::FLoadingProfilerManager::RemoveProfilerWindow()
```

Передаёт управление ProfilerWindowWeakPtr.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 144–147

```
146 Вызывает ProfilerWindowWeakPtr.Reset()
```

<a id="sym-973579"></a>

## UE::Insights::LoadingProfiler::FLoadingTimingTrackFilterContext::FLoadingTimingTrackFilterContext

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/Tracks/LoadingTimingTrack.cpp, строка 35 · function

```
UE::Insights::LoadingProfiler::FLoadingTimingTrackFilterContext::FLoadingTimingTrackFilterContext(const FLoadingTimingTrack & InTrack)
```

AST · строки 35–38

```
36 Инициализирует — : Track(InTrack)
37 Пустое тело функции.
```

<a id="sym-973580"></a>

## UE::Insights::LoadingProfiler::FLoadingTimingTrackFilterContext::~FLoadingTimingTrackFilterContext

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/Tracks/LoadingTimingTrack.cpp, строка 39 · prototype

```
UE::Insights::LoadingProfiler::FLoadingTimingTrackFilterContext::~FLoadingTimingTrackFilterContext()
```

Явное объявление · строки 39–39

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-973581"></a>

## UE::Insights::LoadingProfiler::FLoadingTimingTrackFilterContext::HasData

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/Tracks/LoadingTimingTrack.cpp, строка 41 · function

```
bool UE::Insights::LoadingProfiler::FLoadingTimingTrackFilterContext::HasData(int32 Key) const
```

AST · строки 41–53

```
43 Выбор ветви — switch (Key)
45   Ветка static_cast<int32>(EFilterField::StartTime)
46   Ветка static_cast<int32>(EFilterField::EndTime)
47   Ветка static_cast<int32>(EFilterField::Duration)
48   Ветка static_cast<int32>(EFilterField::TrackName)
49     Возвращает true
50   Ветка default
51     Возвращает false
```

<a id="sym-973582"></a>

## UE::Insights::LoadingProfiler::FLoadingTimingTrackFilterContext::GetDataType

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/Tracks/LoadingTimingTrack.cpp, строка 55 · function

```
EFilterDataType UE::Insights::LoadingProfiler::FLoadingTimingTrackFilterContext::GetDataType(int32 Key) const
```

AST · строки 55–68

```
57 Выбор ветви — switch (Key)
59   Ветка static_cast<int32>(EFilterField::StartTime)
60   Ветка static_cast<int32>(EFilterField::EndTime)
61   Ветка static_cast<int32>(EFilterField::Duration)
62     Возвращает EFilterDataType::Double
63   Ветка static_cast<int32>(EFilterField::TrackName)
64     Возвращает EFilterDataType::String
65   Ветка default
66     Возвращает EFilterDataType::Void
```

<a id="sym-973583"></a>

## UE::Insights::LoadingProfiler::FLoadingTimingTrackFilterContext::GetDataAsDouble

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/Tracks/LoadingTimingTrack.cpp, строка 70 · function

```
double UE::Insights::LoadingProfiler::FLoadingTimingTrackFilterContext::GetDataAsDouble(int32 Key) const
```

AST · строки 70–85

```
72 Если (Key == static_cast<int32>(EFilterField::StartTime))
74   Возвращает EventStartTime
76 Если (Key == static_cast<int32>(EFilterField::EndTime))
78   Возвращает EventEndTime
80 Если (Key == static_cast<int32>(EFilterField::Duration))
82   Возвращает EventEndTime - EventStartTime
84 Возвращает 0.0
```

<a id="sym-973584"></a>

## UE::Insights::LoadingProfiler::FLoadingTimingTrackFilterContext::GetDataAsString

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/Tracks/LoadingTimingTrack.cpp, строка 87 · function

```
const FString & UE::Insights::LoadingProfiler::FLoadingTimingTrackFilterContext::GetDataAsString(int32 Key) const
```

Границы Ctags · строки 87–94

```
89 Если (Key == static_cast<int32>(EFilterField::TrackName))
91   Возвращает Track.GetName()
93 Возвращает EmptyString
```

<a id="sym-973585"></a>

## UE::Insights::LoadingProfiler::FLoadingTimingTrackFilterContext::SetEvent

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/Tracks/LoadingTimingTrack.cpp, строка 96 · function

```
void UE::Insights::LoadingProfiler::FLoadingTimingTrackFilterContext::SetEvent(double StartTime,double EndTime,uint32 Depth,const TraceServices::FLoadTimeProfilerCpuEvent & InEvent)
```

AST · строки 96–102

```
98 Записывает в EventStartTime значение StartTime
99 Записывает в EventEndTime значение EndTime
100 Записывает в EventDepth значение Depth
101 Записывает в Event значение &InEvent
```

<a id="sym-973586"></a>

## UE::Insights::LoadingProfiler::INSIGHTS_IMPLEMENT_RTTI

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/Tracks/LoadingTimingTrack.cpp, строка 116 · function

```
UE::Insights::LoadingProfiler::INSIGHTS_IMPLEMENT_RTTI(FLoadingTimingTrack)
```

Границы Ctags · строки 116–173

```
122 Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> Session = FInsightsManager::Get()->GetSession();
123 Если (!Session.IsValid())
125   Завершает вызов без значения
128 Если (const TraceServices::ILoadTimeProfilerProvider* LoadTimeProfilerProvider = TraceServices::ReadLoadTimeProfilerProvider(*Session.Get()))
130   Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*Session.Get());
132   Объявляет — const FTimingTrackViewport& Viewport = Context.GetViewport();
134   Вызывает LoadTimeProfilerProvider->ReadTimeline(TimelineIndex, [this, &Builder, &Viewport] (const TraceServices::ILoadTimeProfilerProvider::CpuTimeline& Timeline) { if (FTimingEventsTrack::bUseDownSampling) { const double SecondsPerPixel = 1.0 / Viewport.GetScaleX(); Timeline.EnumerateEventsDownSampled(Viewport.GetStartTime(), Viewport.GetEndTime(), SecondsPerPixel, [this, &Builder] (double StartTime, double EndTime, uint32 Depth, const TraceServices::FLoadTimeProfilerCpuEvent& Event) { if (Event.Package) { const TCHAR* Name = SharedState.GetEventName(Depth, Event); const uint64 Type = static_cast<uint64>(Event.EventType); const uint32 Color = 0; Builder.AddEvent(StartTime, EndTime, Depth, Name, Type, Color); } return TraceServices::EEventEnumerate::Continue; }); } else { Timeline.EnumerateEvents(Viewport.GetStartTime(), Viewport.GetEndTime(), [this, &Builder] (double StartTime, double EndTime, uint32 Depth, const TraceServices::FLoadTimeProfilerCpuEvent& Event) { if (Event.Package) { const TCHAR* Name = SharedState.GetEventName(Depth, Event); const uint64 Type = static_cast<uint64>(Event.EventType); const uint32 Color = 0; Builder.AddEvent(StartTime, EndTime, Depth, Name, Type, Color); } return TraceServices::EEventEnumerate::Continue; }); } })
```

<a id="sym-973587"></a>

## UE::Insights::LoadingProfiler::INSIGHTS_IMPLEMENT_RTTI::__anon63b39fb60102

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/Tracks/LoadingTimingTrack.cpp, строка 137 · function

```
UE::Insights::LoadingProfiler::INSIGHTS_IMPLEMENT_RTTI::__anon63b39fb60102(const TraceServices::ILoadTimeProfilerProvider::CpuTimeline& Timeline)
```

Лямбда AST · строки 137–171

```
135 Захват лямбды — [this, &Builder, &Viewport]
138 Если (FTimingEventsTrack::bUseDownSampling)
140   Объявляет — const double SecondsPerPixel = 1.0 / Viewport.GetScaleX();
141   Вызывает Timeline.EnumerateEventsDownSampled(Viewport.GetStartTime(), Viewport.GetEndTime(), SecondsPerPixel, [this, &Builder] (double StartTime, double EndTime, uint32 Depth, const TraceServices::FLoadTimeProfilerCpuEvent& Event) { if (Event.Package) { const TCHAR* Name = SharedState.GetEventName(Depth, Event); const uint64 Type = static_cast<uint64>(Event.EventType); const uint32 Color = 0; Builder.AddEvent(StartTime, EndTime, Depth, Name, Type, Color); } return TraceServices::EEventEnumerate::Continue; })
155 Иначе
157   Вызывает Timeline.EnumerateEvents(Viewport.GetStartTime(), Viewport.GetEndTime(), [this, &Builder] (double StartTime, double EndTime, uint32 Depth, const TraceServices::FLoadTimeProfilerCpuEvent& Event) { if (Event.Package) { const TCHAR* Name = SharedState.GetEventName(Depth, Event); const uint64 Type = static_cast<uint64>(Event.EventType); const uint32 Color = 0; Builder.AddEvent(StartTime, EndTime, Depth, Name, Type, Color); } return TraceServices::EEventEnumerate::Continue; })
```

<a id="sym-973588"></a>

## UE::Insights::LoadingProfiler::INSIGHTS_IMPLEMENT_RTTI::__anon63b39fb60102::__anon63b39fb60202

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/Tracks/LoadingTimingTrack.cpp, строка 144 · function

```
UE::Insights::LoadingProfiler::INSIGHTS_IMPLEMENT_RTTI::__anon63b39fb60102::__anon63b39fb60202(double StartTime, double EndTime, uint32 Depth, const TraceServices::FLoadTimeProfilerCpuEvent& Event)
```

Лямбда AST · строки 144–153

```
142 Захват лямбды — [this, &Builder]
145 Если (Event.Package)
147   Объявляет — const TCHAR* Name = SharedState.GetEventName(Depth, Event);
148   Объявляет — const uint64 Type = static_cast<uint64>(Event.EventType);
149   Объявляет — const uint32 Color = 0;
150   Вызывает Builder.AddEvent(StartTime, EndTime, Depth, Name, Type, Color)
152 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-973589"></a>

## UE::Insights::LoadingProfiler::INSIGHTS_IMPLEMENT_RTTI::__anon63b39fb60102::__anon63b39fb60302

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/Tracks/LoadingTimingTrack.cpp, строка 160 · function

```
UE::Insights::LoadingProfiler::INSIGHTS_IMPLEMENT_RTTI::__anon63b39fb60102::__anon63b39fb60302(double StartTime, double EndTime, uint32 Depth, const TraceServices::FLoadTimeProfilerCpuEvent& Event)
```

Лямбда AST · строки 160–169

```
158 Захват лямбды — [this, &Builder]
161 Если (Event.Package)
163   Объявляет — const TCHAR* Name = SharedState.GetEventName(Depth, Event);
164   Объявляет — const uint64 Type = static_cast<uint64>(Event.EventType);
165   Объявляет — const uint32 Color = 0;
166   Вызывает Builder.AddEvent(StartTime, EndTime, Depth, Name, Type, Color)
168 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-973590"></a>

## UE::Insights::LoadingProfiler::FLoadingTimingTrack::BuildFilteredDrawState

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/Tracks/LoadingTimingTrack.cpp, строка 177 · function

```
void UE::Insights::LoadingProfiler::FLoadingTimingTrack::BuildFilteredDrawState(ITimingEventsTrackDrawStateBuilder & Builder,const ITimingTrackUpdateContext & Context)
```

AST · строки 177–217

```
179 Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> Session = FInsightsManager::Get()->GetSession();
180 Если (!Session.IsValid())
182   Завершает вызов без значения
185 Если (HasCustomFilter())
187   Если (const TraceServices::ILoadTimeProfilerProvider* LoadTimeProfilerProvider = TraceServices::ReadLoadTimeProfilerProvider(*Session.Get()))
189     Объявляет — FLoadingTimingTrackFilterContext FilterContext(*this);
190     Объявляет — const FTimingTrackViewport& Viewport = Context.GetViewport();
192     Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*Session.Get());
193     Вызывает LoadTimeProfilerProvider->ReadTimeline(TimelineIndex, [this, &Builder, &Viewport, &FilterContext] (const TraceServices::ILoadTimeProfilerProvider::CpuTimeline& Timeline) { Timeline.EnumerateEvents(Viewport.GetStartTime(), Viewport.GetEndTime(), [this, &Builder, &FilterContext] (double StartTime, double EndTime, uint32 Depth, const TraceServices::FLoadTimeProfilerCpuEvent& Event) { if (Event.Package) { FilterContext.SetEvent(StartTime, EndTime, Depth, Event); if (FilterConfigurator->ApplyFilters(FilterContext)) { const TCHAR* Name = SharedState.GetEventName(Depth, Event); const uint64 Type = static_cast<uint64>(Event.EventType); const uint32 Color = 0; Builder.AddEvent(StartTime, EndTime, Depth, Name, Type, Color); } } return TraceServices::EEventEnumerate::Continue; }); // EnumerateEvents })
```

<a id="sym-973591"></a>

## UE::Insights::LoadingProfiler::FLoadingTimingTrack::BuildFilteredDrawState::__anon63b39fb60402

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/Tracks/LoadingTimingTrack.cpp, строка 196 · function

```
UE::Insights::LoadingProfiler::FLoadingTimingTrack::BuildFilteredDrawState::__anon63b39fb60402(const TraceServices::ILoadTimeProfilerProvider::CpuTimeline& Timeline)
```

Лямбда AST · строки 196–214

```
194 Захват лямбды — [this, &Builder, &Viewport, &FilterContext]
197 Вызывает Timeline.EnumerateEvents(Viewport.GetStartTime(), Viewport.GetEndTime(), [this, &Builder, &FilterContext] (double StartTime, double EndTime, uint32 Depth, const TraceServices::FLoadTimeProfilerCpuEvent& Event) { if (Event.Package) { FilterContext.SetEvent(StartTime, EndTime, Depth, Event); if (FilterConfigurator->ApplyFilters(FilterContext)) { const TCHAR* Name = SharedState.GetEventName(Depth, Event); const uint64 Type = static_cast<uint64>(Event.EventType); const uint32 Color = 0; Builder.AddEvent(StartTime, EndTime, Depth, Name, Type, Color); } } return TraceServices::EEventEnumerate::Continue; })
```

<a id="sym-973592"></a>

## UE::Insights::LoadingProfiler::FLoadingTimingTrack::BuildFilteredDrawState::__anon63b39fb60402::__anon63b39fb60502

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/Tracks/LoadingTimingTrack.cpp, строка 200 · function

```
UE::Insights::LoadingProfiler::FLoadingTimingTrack::BuildFilteredDrawState::__anon63b39fb60402::__anon63b39fb60502(double StartTime, double EndTime, uint32 Depth, const TraceServices::FLoadTimeProfilerCpuEvent& Event)
```

Лямбда AST · строки 200–213

```
198 Захват лямбды — [this, &Builder, &FilterContext]
201 Если (Event.Package)
203   Вызывает FilterContext.SetEvent(StartTime, EndTime, Depth, Event)
204   Если (FilterConfigurator->ApplyFilters(FilterContext))
206     Объявляет — const TCHAR* Name = SharedState.GetEventName(Depth, Event);
207     Объявляет — const uint64 Type = static_cast<uint64>(Event.EventType);
208     Объявляет — const uint32 Color = 0;
209     Вызывает Builder.AddEvent(StartTime, EndTime, Depth, Name, Type, Color)
212 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-973593"></a>

## UE::Insights::LoadingProfiler::FLoadingTimingTrack::InitTooltip

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/Tracks/LoadingTimingTrack.cpp, строка 221 · function

```
void UE::Insights::LoadingProfiler::FLoadingTimingTrack::InitTooltip(FTooltipDrawState & InOutTooltip,const ITimingEvent & InTooltipEvent) const
```

AST · строки 221–269

```
223 Если (InTooltipEvent.CheckTrack(this) && InTooltipEvent.Is<FTimingEvent>())
225   Объявляет — const FTimingEvent& TooltipEvent = InTooltipEvent.As<FTimingEvent>();
227   Объявляет — auto MatchEvent = [&TooltipEvent](double InStartTime, double InEndTime, uint32 InDepth) { return InDepth == TooltipEvent.GetDepth() && InStartTime == TooltipEvent.GetStartTime() && InEndTime == TooltipEvent.GetEndTime(); };
234   Объявляет — FTimingEventSearchParameters SearchParameters(TooltipEvent.GetStartTime(), TooltipEvent.GetEndTime(), ETimingEventSearchFlags::StopAtFirstMatch, MatchEvent);
235   Вызывает FindLoadTimeProfilerCpuEvent(SearchParameters, [this, &InOutTooltip, &TooltipEvent](double InFoundStartTime, double InFoundEndTime, uint32 InFoundDepth, const TraceServices::FLoadTimeProfilerCpuEvent& InFoundEvent) { InOutTooltip.ResetContent(); InOutTooltip.AddTitle(SharedState.GetEventName(TooltipEvent.GetDepth(), InFoundEvent)); const TraceServices::FPackageExportInfo* Export = InFoundEvent.Export; const TraceServices::FPackageInfo* Package = InFoundEvent.Export ? InFoundEvent.Export->Package : InFoundEvent.Package; InOutTooltip.AddNameValueTextLine(TEXT("Duration:"), UE::Insights::FormatTimeAuto(TooltipEvent.GetDuration())); InOutTooltip.AddNameValueTextLine(TEXT("Depth:"), FString::Printf(TEXT("%d"), TooltipEvent.GetDepth())); if (Package) { InOutTooltip.AddNameValueTextLine(TEXT("Package Name:"), Package->Name); InOutTooltip.AddNameValueTextLine(TEXT("Header Size:"), FString::Printf(TEXT("%s bytes"), *FText::AsNumber(Package->Summary.TotalHeaderSize).ToString())); InOutTooltip.AddNameValueTextLine(TEXT("Package Summary:"), FString::Printf(TEXT("%d imports, %d exports"), Package->Summary.ImportCount, Package->Summary.ExportCount)); InOutTooltip.AddNameValueTextLine(TEXT("Request Priority:"), FString::Printf(TEXT("%d"), Package->Summary.Priority)); if (!Export) { InOutTooltip.AddNameValueTextLine(TEXT("Event:"), TEXT("ProcessPackageSummary")); } } if (Export) { InOutTooltip.AddNameValueTextLine(TEXT("Event:"), FString::Printf(TEXT("%s"), TraceServices::GetLoadTimeProfilerObjectEventTypeString(InFoundEvent.EventType))); InOutTooltip.AddNameValueTextLine(TEXT("Export Class:"), Export->Class ? Export->Class->Name : TEXT("N/A")); InOutTooltip.AddNameValueTextLine(TEXT("Serial Size:"), FString::Printf(TEXT("%s bytes"), *FText::AsNumber(Export->SerialSize).ToString())); } InOutTooltip.UpdateLayout(); })
```

<a id="sym-973594"></a>

## UE::Insights::LoadingProfiler::FLoadingTimingTrack::InitTooltip::__anon63b39fb60602

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/Tracks/LoadingTimingTrack.cpp, строка 228 · function

```
UE::Insights::LoadingProfiler::FLoadingTimingTrack::InitTooltip::__anon63b39fb60602(double InStartTime, double InEndTime, uint32 InDepth)
```

Лямбда AST · строки 228–232

```
227 Захват лямбды — [&TooltipEvent]
229 Возвращает InDepth == TooltipEvent.GetDepth() && InStartTime == TooltipEvent.GetStartTime() && InEndTime == TooltipEvent.GetEndTime()
```

<a id="sym-973595"></a>

## UE::Insights::LoadingProfiler::FLoadingTimingTrack::InitTooltip::__anon63b39fb60702

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/Tracks/LoadingTimingTrack.cpp, строка 236 · function

```
UE::Insights::LoadingProfiler::FLoadingTimingTrack::InitTooltip::__anon63b39fb60702(double InFoundStartTime, double InFoundEndTime, uint32 InFoundDepth, const TraceServices::FLoadTimeProfilerCpuEvent& InFoundEvent)
```

Лямбда AST · строки 236–267

```
235 Захват лямбды — [this, &InOutTooltip, &TooltipEvent]
237 Вызывает InOutTooltip.ResetContent()
239 Вызывает InOutTooltip.AddTitle(SharedState.GetEventName(TooltipEvent.GetDepth(), InFoundEvent))
241 Объявляет — const TraceServices::FPackageExportInfo* Export = InFoundEvent.Export;
242 Объявляет — const TraceServices::FPackageInfo* Package = InFoundEvent.Export ? InFoundEvent.Export->Package : InFoundEvent.Package;
244 Вызывает InOutTooltip.AddNameValueTextLine(TEXT("Duration:"), UE::Insights::FormatTimeAuto(TooltipEvent.GetDuration()))
245 Вызывает InOutTooltip.AddNameValueTextLine(TEXT("Depth:"), FString::Printf(TEXT("%d"), TooltipEvent.GetDepth()))
247 Если (Package)
249   Вызывает InOutTooltip.AddNameValueTextLine(TEXT("Package Name:"), Package->Name)
250   Вызывает InOutTooltip.AddNameValueTextLine(TEXT("Header Size:"), FString::Printf(TEXT("%s bytes"), *FText::AsNumber(Package->Summary.TotalHeaderSize).ToString()))
251   Вызывает InOutTooltip.AddNameValueTextLine(TEXT("Package Summary:"), FString::Printf(TEXT("%d imports, %d exports"), Package->Summary.ImportCount, Package->Summary.ExportCount))
252   Вызывает InOutTooltip.AddNameValueTextLine(TEXT("Request Priority:"), FString::Printf(TEXT("%d"), Package->Summary.Priority))
253   Если (!Export)
255     Вызывает InOutTooltip.AddNameValueTextLine(TEXT("Event:"), TEXT("ProcessPackageSummary"))
259 Если (Export)
261   Вызывает InOutTooltip.AddNameValueTextLine(TEXT("Event:"), FString::Printf(TEXT("%s"), TraceServices::GetLoadTimeProfilerObjectEventTypeString(InFoundEvent.EventType)))
262   Вызывает InOutTooltip.AddNameValueTextLine(TEXT("Export Class:"), Export->Class ? Export->Class->Name : TEXT("N/A"))
263   Вызывает InOutTooltip.AddNameValueTextLine(TEXT("Serial Size:"), FString::Printf(TEXT("%s bytes"), *FText::AsNumber(Export->SerialSize).ToString()))
266 Вызывает InOutTooltip.UpdateLayout()
```

<a id="sym-973596"></a>

## UE::Insights::LoadingProfiler::FLoadingTimingTrack::SearchEvent

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/Tracks/LoadingTimingTrack.cpp, строка 273 · function

```
const TSharedPtr<const ITimingEvent> UE::Insights::LoadingProfiler::FLoadingTimingTrack::SearchEvent(const FTimingEventSearchParameters & InSearchParameters) const
```

AST · строки 273–285

```
275 Объявляет — TSharedPtr<const ITimingEvent> FoundEvent;
277 Вызывает FindLoadTimeProfilerCpuEvent(InSearchParameters, [this, &FoundEvent] (double InFoundStartTime, double InFoundEndTime, uint32 InFoundDepth, const TraceServices::FLoadTimeProfilerCpuEvent& InFoundEvent) { FoundEvent = MakeShared<FTimingEvent>(SharedThis(this), InFoundStartTime, InFoundEndTime, InFoundDepth); })
284 Возвращает FoundEvent
```

<a id="sym-973597"></a>

## UE::Insights::LoadingProfiler::FLoadingTimingTrack::SearchEvent::__anon63b39fb60802

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/Tracks/LoadingTimingTrack.cpp, строка 280 · function

```
UE::Insights::LoadingProfiler::FLoadingTimingTrack::SearchEvent::__anon63b39fb60802(double InFoundStartTime, double InFoundEndTime, uint32 InFoundDepth, const TraceServices::FLoadTimeProfilerCpuEvent& InFoundEvent)
```

Лямбда AST · строки 280–282

```
278 Захват лямбды — [this, &FoundEvent]
281 Записывает в FoundEvent значение MakeShared<FTimingEvent>(SharedThis(this), InFoundStartTime, InFoundEndTime, InFoundDepth)
```

<a id="sym-973598"></a>

## UE::Insights::LoadingProfiler::FLoadingTimingTrack::FindLoadTimeProfilerCpuEvent

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/Tracks/LoadingTimingTrack.cpp, строка 289 · function

```
bool UE::Insights::LoadingProfiler::FLoadingTimingTrack::FindLoadTimeProfilerCpuEvent(const FTimingEventSearchParameters & InParameters,TFunctionRef<void (double,double,uint32,const TraceServices::FLoadTimeProfilerCpuEvent &)> InFoundPredicate) const
```

AST · строки 289–367

```
293 Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> Session = FInsightsManager::Get()->GetSession();
294 Если (!Session.IsValid())
296   Возвращает false
299 Объявляет — FLoadingTimingTrackFilterContext FilterContext(*this);
301 Возвращает TTimingEventSearch<TraceServices::FLoadTimeProfilerCpuEvent>::Search( InParameters, // Search Predicate [this] (TTimingEventSearch<TraceServices::FLoadTimeProfilerCpuEvent>::FContext& InContext) { TSharedPtr<const TraceServices::IAnalysisSession> Session = FInsightsManager::Get()->GetSession(); if (Session.IsValid()) { if (const TraceServices::ILoadTimeProfilerProvider* LoadTimeProfilerProvider = TraceServices::ReadLoadTimeProfilerProvider(*Session.Get())) { TraceServices::FAnalysisSessionReadScope SessionReadScope(*Session.Get()); LoadTimeProfilerProvider->ReadTimeline(TimelineIndex, [&InContext] (const TraceServices::ILoadTimeProfilerProvider::CpuTimeline& Timeline) { auto Callback = [&InContext] (double EventStartTime, double EventEndTime, uint32 EventDepth, const TraceServices::FLoadTimeProfilerCpuEvent& Event) { if (!Event.Package) { return TraceServices::EEventEnumerate::Continue; } InContext.Check(EventStartTime, EventEndTime, EventDepth, Event); return InContext.ShouldContinueSearching() ? TraceServices::EEventEnumerate::Continue : TraceServices::EEventEnumerate::Stop; }; if (InContext.GetParameters().SearchDirection == FTimingEventSearchParameters::ESearchDirection::Forward) { Timeline.EnumerateEvents(InContext.GetParameters().StartTime, InContext.GetParameters().EndTime, Callback); } else { Timeline.EnumerateEventsBackwards(InContext.GetParameters().EndTime, InContext.GetParameters().StartTime, Callback); } }); // ReadTimeline } } }, // Filter Predicate [&FilterContext, &InParameters] (double EventStartTime, double EventEndTime, uint32 EventDepth, const TraceServices::FLoadTimeProfilerCpuEvent& Event) { if (!InParameters.FilterExecutor.IsValid()) { return true; } FilterContext.SetEvent(EventStartTime, EventEndTime, EventDepth, Event); return InParameters.FilterExecutor->ApplyFilters(FilterContext); }, // Found Predicate InFoundPredicate, // Payload Matched Predicate TTimingEventSearch<TraceServices::FLoadTimeProfilerCpuEvent>::NoMatch )
```

<a id="sym-973599"></a>

## UE::Insights::LoadingProfiler::FLoadingTimingTrack::FindLoadTimeProfilerCpuEvent::__anon63b39fb60902

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/Tracks/LoadingTimingTrack.cpp, строка 308 · function

```
UE::Insights::LoadingProfiler::FLoadingTimingTrack::FindLoadTimeProfilerCpuEvent::__anon63b39fb60902(TTimingEventSearch<TraceServices::FLoadTimeProfilerCpuEvent>::FContext& InContext)
```

Лямбда AST · строки 308–345

```
306 Захват лямбды — [this]
309 Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> Session = FInsightsManager::Get()->GetSession();
310 Если (Session.IsValid())
312   Если (const TraceServices::ILoadTimeProfilerProvider* LoadTimeProfilerProvider = TraceServices::ReadLoadTimeProfilerProvider(*Session.Get()))
314     Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*Session.Get());
316     Вызывает LoadTimeProfilerProvider->ReadTimeline(TimelineIndex, [&InContext] (const TraceServices::ILoadTimeProfilerProvider::CpuTimeline& Timeline) { auto Callback = [&InContext] (double EventStartTime, double EventEndTime, uint32 EventDepth, const TraceServices::FLoadTimeProfilerCpuEvent& Event) { if (!Event.Package) { return TraceServices::EEventEnumerate::Continue; } InContext.Check(EventStartTime, EventEndTime, EventDepth, Event); return InContext.ShouldContinueSearching() ? TraceServices::EEventEnumerate::Continue : TraceServices::EEventEnumerate::Stop; }; if (InContext.GetParameters().SearchDirection == FTimingEventSearchParameters::ESearchDirection::Forward) { Timeline.EnumerateEvents(InContext.GetParameters().StartTime, InContext.GetParameters().EndTime, Callback); } else { Timeline.EnumerateEventsBackwards(InContext.GetParameters().EndTime, InContext.GetParameters().StartTime, Callback); } })
```

<a id="sym-973600"></a>

## UE::Insights::LoadingProfiler::FLoadingTimingTrack::FindLoadTimeProfilerCpuEvent::__anon63b39fb60902::__anon63b39fb60a02

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/Tracks/LoadingTimingTrack.cpp, строка 319 · function

```
UE::Insights::LoadingProfiler::FLoadingTimingTrack::FindLoadTimeProfilerCpuEvent::__anon63b39fb60902::__anon63b39fb60a02(const TraceServices::ILoadTimeProfilerProvider::CpuTimeline& Timeline)
```

Лямбда AST · строки 319–342

```
317 Захват лямбды — [&InContext]
320 Объявляет — auto Callback = [&InContext] (double EventStartTime, double EventEndTime, uint32 EventDepth, const TraceServices::FLoadTimeProfilerCpuEvent& Event) { if (!Event.Package) { return TraceServices::EEventEnumerate::Continue; } InContext.Check(EventStartTime, EventEndTime, EventDepth, Event); return InContext.ShouldContinueSearching() ? TraceServices::EEventEnumerate::Continue : TraceServices::EEventEnumerate::Stop; };
334 Если (InContext.GetParameters().SearchDirection == FTimingEventSearchParameters::ESearchDirection::Forward)
336   Вызывает Timeline.EnumerateEvents(InContext.GetParameters().StartTime, InContext.GetParameters().EndTime, Callback)
338 Иначе
340   Вызывает Timeline.EnumerateEventsBackwards(InContext.GetParameters().EndTime, InContext.GetParameters().StartTime, Callback)
```

<a id="sym-973601"></a>

## UE::Insights::LoadingProfiler::FLoadingTimingTrack::FindLoadTimeProfilerCpuEvent::__anon63b39fb60902::__anon63b39fb60a02::__anon63b39fb60b02

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/Tracks/LoadingTimingTrack.cpp, строка 323 · function

```
UE::Insights::LoadingProfiler::FLoadingTimingTrack::FindLoadTimeProfilerCpuEvent::__anon63b39fb60902::__anon63b39fb60a02::__anon63b39fb60b02(double EventStartTime, double EventEndTime, uint32 EventDepth, const TraceServices::FLoadTimeProfilerCpuEvent& Event)
```

Лямбда AST · строки 323–332

```
321 Захват лямбды — [&InContext]
324 Если (!Event.Package)
326   Возвращает TraceServices::EEventEnumerate::Continue
328 Вызывает InContext.Check(EventStartTime, EventEndTime, EventDepth, Event)
329 Возвращает InContext.ShouldContinueSearching() ? TraceServices::EEventEnumerate::Continue : TraceServices::EEventEnumerate::Stop
```

<a id="sym-973602"></a>

## UE::Insights::LoadingProfiler::FLoadingTimingTrack::FindLoadTimeProfilerCpuEvent::__anon63b39fb60c02

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/Tracks/LoadingTimingTrack.cpp, строка 350 · function

```
UE::Insights::LoadingProfiler::FLoadingTimingTrack::FindLoadTimeProfilerCpuEvent::__anon63b39fb60c02(double EventStartTime, double EventEndTime, uint32 EventDepth, const TraceServices::FLoadTimeProfilerCpuEvent& Event)
```

Лямбда AST · строки 350–358

```
348 Захват лямбды — [&FilterContext, &InParameters]
351 Если (!InParameters.FilterExecutor.IsValid())
353   Возвращает true
356 Вызывает FilterContext.SetEvent(EventStartTime, EventEndTime, EventDepth, Event)
357 Возвращает InParameters.FilterExecutor->ApplyFilters(FilterContext)
```

<a id="sym-973603"></a>

## UE::Insights::LoadingProfiler::FLoadingTimingTrack::HasCustomFilter

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/Tracks/LoadingTimingTrack.cpp, строка 371 · function

```
bool UE::Insights::LoadingProfiler::FLoadingTimingTrack::HasCustomFilter() const
```

AST · строки 371–374

```
373 Возвращает FilterConfigurator.IsValid() && !FilterConfigurator->IsEmpty()
```

<a id="sym-973604"></a>

## UE::Insights::LoadingProfiler::FLoadingTimingTrack::SetFilterConfigurator

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/Tracks/LoadingTimingTrack.cpp, строка 378 · function

```
void UE::Insights::LoadingProfiler::FLoadingTimingTrack::SetFilterConfigurator(TSharedPtr<FFilterConfigurator> InFilterConfigurator)
```

AST · строки 378–385

```
380 Если (FilterConfigurator != InFilterConfigurator)
382   Записывает в FilterConfigurator значение InFilterConfigurator
383   Вызывает SetDirtyFlag()
```

<a id="sym-973605"></a>

## UE::Insights::LoadingProfiler::FLoadingTimingTrack::FLoadingTimingTrack

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/Tracks/LoadingTimingTrack.h, строка 31 · function

```
UE::Insights::LoadingProfiler::FLoadingTimingTrack::FLoadingTimingTrack(FLoadingSharedState & InSharedState,uint32 InTimelineIndex,const FString & InName)
```

AST · строки 31–36

```
32 Инициализирует — : FTimingEventsTrack(InName) , SharedState(InSharedState) , TimelineIndex(InTimelineIndex)
35 Пустое тело функции.
```

<a id="sym-973606"></a>

## UE::Insights::LoadingProfiler::FLoadingTimingTrack::~FLoadingTimingTrack

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/Tracks/LoadingTimingTrack.h, строка 37 · prototype

```
UE::Insights::LoadingProfiler::FLoadingTimingTrack::~FLoadingTimingTrack()
```

Явное объявление · строки 37–37

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-973607"></a>

## UE::Insights::LoadingProfiler::FLoadingTimingTrack::BuildDrawState

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/Tracks/LoadingTimingTrack.h, строка 39 · prototype

```
void UE::Insights::LoadingProfiler::FLoadingTimingTrack::BuildDrawState(ITimingEventsTrackDrawStateBuilder & Builder,const ITimingTrackUpdateContext & Context)
```

Реализация для этой записи пока не установлена.

<a id="sym-973608"></a>

## UE::Insights::LoadingProfiler::FLoadingTimingTrack::BuildFilteredDrawState

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/Tracks/LoadingTimingTrack.h, строка 41 · prototype

```
void UE::Insights::LoadingProfiler::FLoadingTimingTrack::BuildFilteredDrawState(ITimingEventsTrackDrawStateBuilder & Builder,const ITimingTrackUpdateContext & Context)
```

[Разбор связанной реализации](symbols-0974.md#sym-973590)

<a id="sym-973609"></a>

## UE::Insights::LoadingProfiler::FLoadingTimingTrack::InitTooltip

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/Tracks/LoadingTimingTrack.h, строка 43 · prototype

```
void UE::Insights::LoadingProfiler::FLoadingTimingTrack::InitTooltip(FTooltipDrawState & InOutTooltip,const ITimingEvent & InTooltipEvent) const
```

[Разбор связанной реализации](symbols-0974.md#sym-973593)

<a id="sym-973610"></a>

## UE::Insights::LoadingProfiler::FLoadingTimingTrack::SearchEvent

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/Tracks/LoadingTimingTrack.h, строка 45 · prototype

```
const TSharedPtr<const ITimingEvent> UE::Insights::LoadingProfiler::FLoadingTimingTrack::SearchEvent(const FTimingEventSearchParameters & InSearchParameters) const
```

[Разбор связанной реализации](symbols-0974.md#sym-973596)

<a id="sym-973611"></a>

## UE::Insights::LoadingProfiler::FLoadingTimingTrack::SetFilterConfigurator

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/Tracks/LoadingTimingTrack.h, строка 47 · prototype

```
void UE::Insights::LoadingProfiler::FLoadingTimingTrack::SetFilterConfigurator(TSharedPtr<UE::Insights::FFilterConfigurator> InFilterConfigurator)
```

Реализация для этой записи пока не установлена.

<a id="sym-973612"></a>

## UE::Insights::LoadingProfiler::FLoadingTimingTrack::FindLoadTimeProfilerCpuEvent

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/Tracks/LoadingTimingTrack.h, строка 51 · prototype

```
bool UE::Insights::LoadingProfiler::FLoadingTimingTrack::FindLoadTimeProfilerCpuEvent(const FTimingEventSearchParameters & InParameters,TFunctionRef<void (double,double,uint32,const TraceServices::FLoadTimeProfilerCpuEvent &)> InFoundPredicate) const
```

[Разбор связанной реализации](symbols-0974.md#sym-973598)

Комментарий исходника

```
Helper function to find an event given search parameters
```

<a id="sym-973613"></a>

## UE::Insights::LoadingProfiler::FLoadingTimingTrack::HasCustomFilter

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/Tracks/LoadingTimingTrack.h, строка 53 · prototype

```
bool UE::Insights::LoadingProfiler::FLoadingTimingTrack::HasCustomFilter() const
```

[Разбор связанной реализации](symbols-0974.md#sym-973603)

<a id="sym-973614"></a>

## UE::Insights::LoadingProfiler::FLoadingSharedState::FLoadingSharedState

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/ViewModels/LoadingSharedState.cpp, строка 29 · function

```
UE::Insights::LoadingProfiler::FLoadingSharedState::FLoadingSharedState(UE::Insights::TimingProfiler::STimingView * InTimingView)
```

AST · строки 29–37

```
30 Инициализирует — : TimingView(InTimingView) , bShowHideAllLoadingTracks(false) //, LoadingTracks , LoadTimeProfilerTimelineCount(0)
36 Вызывает check(TimingView != nullptr)
```

<a id="sym-973615"></a>

## UE::Insights::LoadingProfiler::FLoadingSharedState::OnBeginSession

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/ViewModels/LoadingSharedState.cpp, строка 41 · function

```
void UE::Insights::LoadingProfiler::FLoadingSharedState::OnBeginSession(UE::Insights::Timing::ITimingViewSession & InSession)
```

AST · строки 41–62

```
43 Если (&InSession != TimingView)
45   Завершает вызов без значения
48 Если (TimingView->GetName() == FInsightsManagerTabs::LoadingProfilerTabId)
50   Записывает в bShowHideAllLoadingTracks значение true
52 Иначе
54   Записывает в bShowHideAllLoadingTracks значение false
57 Вызывает LoadingTracks.Reset()
59 Записывает в LoadTimeProfilerTimelineCount значение 0
61 Вызывает SetColorSchema(1)
```

<a id="sym-973616"></a>

## UE::Insights::LoadingProfiler::FLoadingSharedState::OnEndSession

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/ViewModels/LoadingSharedState.cpp, строка 66 · function

```
void UE::Insights::LoadingProfiler::FLoadingSharedState::OnEndSession(UE::Insights::Timing::ITimingViewSession & InSession)
```

AST · строки 66–80

```
68 Если (&InSession != TimingView)
70   Завершает вызов без значения
73 Записывает в bShowHideAllLoadingTracks значение false
75 Вызывает LoadingTracks.Reset()
77 Записывает в LoadTimeProfilerTimelineCount значение 0
79 Записывает в GetEventNameDelegate значение nullptr
```

<a id="sym-973617"></a>

## UE::Insights::LoadingProfiler::FLoadingSharedState::Tick

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/ViewModels/LoadingSharedState.cpp, строка 84 · function

```
void UE::Insights::LoadingProfiler::FLoadingSharedState::Tick(UE::Insights::Timing::ITimingViewSession & InSession,const TraceServices::IAnalysisSession & InAnalysisSession)
```

AST · строки 84–124

```
86 Если (&InSession != TimingView)
88   Завершает вызов без значения
91 Объявляет — const TraceServices::ILoadTimeProfilerProvider* LoadTimeProfilerProvider = TraceServices::ReadLoadTimeProfilerProvider(InAnalysisSession);
92 Если (LoadTimeProfilerProvider)
94   Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(InAnalysisSession);
96   Объявляет — const uint64 CurrentLoadTimeProfilerTimelineCount = LoadTimeProfilerProvider->GetTimelineCount();
97   Если (CurrentLoadTimeProfilerTimelineCount != LoadTimeProfilerTimelineCount)
99     Записывает в LoadTimeProfilerTimelineCount значение CurrentLoadTimeProfilerTimelineCount
102     Объявляет — const TraceServices::IThreadProvider& ThreadProvider = TraceServices::ReadThreadProvider(InAnalysisSession);
103     Вызывает ThreadProvider.EnumerateThreads([this, &InSession, LoadTimeProfilerProvider](const TraceServices::FThreadInfo& ThreadInfo) { // Check available Asset Loading tracks. uint32 LoadingTimelineIndex; if (LoadTimeProfilerProvider->GetCpuThreadTimelineIndex(ThreadInfo.Id, LoadingTimelineIndex)) { if (!LoadingTracks.Contains(LoadingTimelineIndex)) { //const TCHAR* const GroupName = ThreadInfo.GroupName ? ThreadInfo.GroupName : ThreadInfo.Name; const FString TrackName(ThreadInfo.Name && *ThreadInfo.Name ? FString::Printf(TEXT("Loading - %s"), ThreadInfo.Name) : FString::Printf(TEXT("Loading - Thread %u"), ThreadInfo.Id)); TSharedRef<FLoadingTimingTrack> LoadingThreadTrack = MakeShared<FLoadingTimingTrack>(*this, LoadingTimelineIndex, TrackName); static_assert(FTimingTrackOrder::GroupRange > 1000, "Order group range too small"); LoadingThreadTrack->SetOrder(FTimingTrackOrder::Cpu - 1000 + LoadingTracks.Num() * 10); LoadingThreadTrack->SetVisibilityFlag(bShowHideAllLoadingTracks); InSession.AddScrollableTrack(LoadingThreadTrack); LoadingTracks.Add(LoadingTimelineIndex, LoadingThreadTrack); } } })
```

<a id="sym-973618"></a>

## UE::Insights::LoadingProfiler::FLoadingSharedState::Tick::__anonfdfe48e80102

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/ViewModels/LoadingSharedState.cpp, строка 104 · function

```
UE::Insights::LoadingProfiler::FLoadingSharedState::Tick::__anonfdfe48e80102(const TraceServices::FThreadInfo& ThreadInfo)
```

Лямбда AST · строки 104–121

```
103 Захват лямбды — [this, &InSession, LoadTimeProfilerProvider]
106 Объявляет — uint32 LoadingTimelineIndex;
107 Если (LoadTimeProfilerProvider->GetCpuThreadTimelineIndex(ThreadInfo.Id, LoadingTimelineIndex))
109   Если (!LoadingTracks.Contains(LoadingTimelineIndex))
112     Объявляет — const FString TrackName(ThreadInfo.Name && *ThreadInfo.Name ? FString::Printf(TEXT("Loading - %s"), ThreadInfo.Name) : FString::Printf(TEXT("Loading - Thread %u"), ThreadInfo.Id));
113     Объявляет — TSharedRef<FLoadingTimingTrack> LoadingThreadTrack = MakeShared<FLoadingTimingTrack>(*this, LoadingTimelineIndex, TrackName);
114     Операция — static_assert(FTimingTrackOrder::GroupRange > 1000, "Order group range too small");
115     Вызывает LoadingThreadTrack->SetOrder(FTimingTrackOrder::Cpu - 1000 + LoadingTracks.Num() * 10)
116     Вызывает LoadingThreadTrack->SetVisibilityFlag(bShowHideAllLoadingTracks)
117     Вызывает InSession.AddScrollableTrack(LoadingThreadTrack)
118     Вызывает LoadingTracks.Add(LoadingTimelineIndex, LoadingThreadTrack)
```

<a id="sym-973619"></a>

## UE::Insights::LoadingProfiler::FLoadingSharedState::ExtendOtherTracksFilterMenu

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/ViewModels/LoadingSharedState.cpp, строка 128 · function

```
void UE::Insights::LoadingProfiler::FLoadingSharedState::ExtendOtherTracksFilterMenu(UE::Insights::Timing::ITimingViewSession & InSession,FMenuBuilder & InOutMenuBuilder)
```

AST · строки 128–140

```
130 Если (&InSession != TimingView)
132   Завершает вызов без значения
135 Вызывает InOutMenuBuilder.BeginSection("Asset Loading", LOCTEXT("ContextMenu_Section_AssetLoading", "Asset Loading"))
137 Вызывает InOutMenuBuilder.AddMenuEntry(FLoadingTimingViewCommands::Get().ShowHideAllLoadingTracks)
139 Вызывает InOutMenuBuilder.EndSection()
```

<a id="sym-973620"></a>

## UE::Insights::LoadingProfiler::FLoadingSharedState::BindCommands

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/ViewModels/LoadingSharedState.cpp, строка 144 · function

```
void UE::Insights::LoadingProfiler::FLoadingSharedState::BindCommands()
```

AST · строки 144–156

```
146 Вызывает FLoadingTimingViewCommands::Register()
148 Объявляет — TSharedPtr<FUICommandList> CommandList = TimingView->GetCommandList();
149 Вызывает ensure(CommandList.IsValid())
151 Вызывает CommandList->MapAction( FLoadingTimingViewCommands::Get().ShowHideAllLoadingTracks, FExecuteAction::CreateSP(this, &FLoadingSharedState::ShowHideAllLoadingTracks), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FLoadingSharedState::IsAllLoadingTracksToggleOn))
```

<a id="sym-973621"></a>

## UE::Insights::LoadingProfiler::FLoadingSharedState::SetAllLoadingTracksToggle

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/ViewModels/LoadingSharedState.cpp, строка 160 · function

```
void UE::Insights::LoadingProfiler::FLoadingSharedState::SetAllLoadingTracksToggle(bool bOnOff)
```

AST · строки 160–171

```
162 Записывает в bShowHideAllLoadingTracks значение bOnOff
164 Перебор — for (const auto& KV : LoadingTracks)
166   Объявляет — FLoadingTimingTrack& Track = *KV.Value;
167   Вызывает Track.SetVisibilityFlag(bShowHideAllLoadingTracks)
170 Вызывает TimingView->HandleTrackVisibilityChanged()
```

<a id="sym-973622"></a>

## UE::Insights::LoadingProfiler::FLoadingSharedState::GetEventNameByEventType

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/ViewModels/LoadingSharedState.cpp, строка 175 · function

```
const TCHAR * UE::Insights::LoadingProfiler::FLoadingSharedState::GetEventNameByEventType(uint32 Depth,const TraceServices::FLoadTimeProfilerCpuEvent & Event) const
```

AST · строки 175–185

```
177 Если (Event.Export)
179   Возвращает TraceServices::GetLoadTimeProfilerObjectEventTypeString(Event.EventType)
181 Иначе
183   Возвращает TEXT("ProcessPackageHeader")
```

<a id="sym-973623"></a>

## UE::Insights::LoadingProfiler::FLoadingSharedState::GetEventNameByPackageName

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/ViewModels/LoadingSharedState.cpp, строка 189 · function

```
const TCHAR * UE::Insights::LoadingProfiler::FLoadingSharedState::GetEventNameByPackageName(uint32 Depth,const TraceServices::FLoadTimeProfilerCpuEvent & Event) const
```

AST · строки 189–192

```
191 Возвращает Event.Package ? Event.Package->Name : TEXT("")
```

<a id="sym-973624"></a>

## UE::Insights::LoadingProfiler::FLoadingSharedState::GetEventNameByExportClassName

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/ViewModels/LoadingSharedState.cpp, строка 196 · function

```
const TCHAR * UE::Insights::LoadingProfiler::FLoadingSharedState::GetEventNameByExportClassName(uint32 Depth,const TraceServices::FLoadTimeProfilerCpuEvent & Event) const
```

AST · строки 196–199

```
198 Возвращает Event.Export && Event.Export->Class ? Event.Export->Class->Name : TEXT("")
```

<a id="sym-973625"></a>

## UE::Insights::LoadingProfiler::FLoadingSharedState::GetEventNameByPackageAndExportClassName

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/ViewModels/LoadingSharedState.cpp, строка 203 · function

```
const TCHAR * UE::Insights::LoadingProfiler::FLoadingSharedState::GetEventNameByPackageAndExportClassName(uint32 Depth,const TraceServices::FLoadTimeProfilerCpuEvent & Event) const
```

AST · строки 203–219

```
205 Если (Depth == 0)
207   Если (Event.Package)
209     Возвращает Event.Package->Name
213 Если (Event.Export && Event.Export->Class)
215   Возвращает Event.Export->Class->Name
218 Возвращает TEXT("")
```

<a id="sym-973626"></a>

## UE::Insights::LoadingProfiler::FLoadingSharedState::GetEventName

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/ViewModels/LoadingSharedState.cpp, строка 223 · function

```
const TCHAR * UE::Insights::LoadingProfiler::FLoadingSharedState::GetEventName(uint32 Depth,const TraceServices::FLoadTimeProfilerCpuEvent & Event) const
```

AST · строки 223–230

```
225 Если (GetEventNameDelegate.IsBound())
227   Возвращает GetEventNameDelegate.Execute(Depth, Event)
229 Возвращает TEXT("")
```

<a id="sym-973627"></a>

## UE::Insights::LoadingProfiler::FLoadingSharedState::SetColorSchema

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/ViewModels/LoadingSharedState.cpp, строка 234 · function

```
void UE::Insights::LoadingProfiler::FLoadingSharedState::SetColorSchema(int32 Schema)
```

AST · строки 234–250

```
236 Выбор ветви — switch (Schema)
238   Ветка 0
238     Записывает в GetEventNameDelegate значение FLoadingTrackGetEventNameDelegate::CreateRaw(this, &FLoadingSharedState::GetEventNameByEventType)
238     Выходит из ближайшего цикла или switch — break;
239   Ветка 1
239     Записывает в GetEventNameDelegate значение FLoadingTrackGetEventNameDelegate::CreateRaw(this, &FLoadingSharedState::GetEventNameByPackageName)
239     Выходит из ближайшего цикла или switch — break;
240   Ветка 2
240     Записывает в GetEventNameDelegate значение FLoadingTrackGetEventNameDelegate::CreateRaw(this, &FLoadingSharedState::GetEventNameByExportClassName)
240     Выходит из ближайшего цикла или switch — break;
241   Ветка 3
241     Записывает в GetEventNameDelegate значение FLoadingTrackGetEventNameDelegate::CreateRaw(this, &FLoadingSharedState::GetEventNameByPackageAndExportClassName)
241     Выходит из ближайшего цикла или switch — break;
242   Ветка default
242     Вызывает GetEventNameDelegate.Unbind()
243 Операция — ;
245 Перебор — for (const auto& KV : LoadingTracks)
247   Объявляет — FLoadingTimingTrack& Track = *KV.Value;
248   Вызывает Track.SetDirtyFlag()
```

<a id="sym-973628"></a>

## UE::Insights::LoadingProfiler::DECLARE_DELEGATE_RetVal_TwoParams

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/ViewModels/LoadingSharedState.h, строка 32 · prototype

```
UE::Insights::LoadingProfiler::DECLARE_DELEGATE_RetVal_TwoParams(const TCHAR *,FLoadingTrackGetEventNameDelegate,uint32,const TraceServices::FLoadTimeProfilerCpuEvent &)
```

Явное объявление · строки 32–32

```
Объявляет одноадресный делегат. Аргументы объявления — (const TCHAR *,FLoadingTrackGetEventNameDelegate,uint32,const TraceServices::FLoadTimeProfilerCpuEvent &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-973629"></a>

## UE::Insights::LoadingProfiler::FLoadingSharedState::FLoadingSharedState

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/ViewModels/LoadingSharedState.h, строка 39 · prototype

```
UE::Insights::LoadingProfiler::FLoadingSharedState::FLoadingSharedState(UE::Insights::TimingProfiler::STimingView * InTimingView)
```

[Разбор связанной реализации](symbols-0974.md#sym-973614)

<a id="sym-973630"></a>

## UE::Insights::LoadingProfiler::FLoadingSharedState::~FLoadingSharedState

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/ViewModels/LoadingSharedState.h, строка 40 · prototype

```
UE::Insights::LoadingProfiler::FLoadingSharedState::~FLoadingSharedState()
```

Явное объявление · строки 40–40

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-973631"></a>

## UE::Insights::LoadingProfiler::FLoadingSharedState::OnBeginSession

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/ViewModels/LoadingSharedState.h, строка 45 · prototype

```
void UE::Insights::LoadingProfiler::FLoadingSharedState::OnBeginSession(UE::Insights::Timing::ITimingViewSession & InSession)
```

[Разбор связанной реализации](symbols-0974.md#sym-973615)

<a id="sym-973632"></a>

## UE::Insights::LoadingProfiler::FLoadingSharedState::OnEndSession

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/ViewModels/LoadingSharedState.h, строка 46 · prototype

```
void UE::Insights::LoadingProfiler::FLoadingSharedState::OnEndSession(UE::Insights::Timing::ITimingViewSession & InSession)
```

[Разбор связанной реализации](symbols-0974.md#sym-973616)

<a id="sym-973633"></a>

## UE::Insights::LoadingProfiler::FLoadingSharedState::Tick

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/ViewModels/LoadingSharedState.h, строка 47 · prototype

```
void UE::Insights::LoadingProfiler::FLoadingSharedState::Tick(UE::Insights::Timing::ITimingViewSession & InSession,const TraceServices::IAnalysisSession & InAnalysisSession)
```

[Разбор связанной реализации](symbols-0974.md#sym-973617)

<a id="sym-973634"></a>

## UE::Insights::LoadingProfiler::FLoadingSharedState::ExtendOtherTracksFilterMenu

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/ViewModels/LoadingSharedState.h, строка 48 · prototype

```
void UE::Insights::LoadingProfiler::FLoadingSharedState::ExtendOtherTracksFilterMenu(UE::Insights::Timing::ITimingViewSession & InSession,FMenuBuilder & InMenuBuilder)
```

[Разбор связанной реализации](symbols-0974.md#sym-973619)

<a id="sym-973635"></a>

## UE::Insights::LoadingProfiler::FLoadingSharedState::BindCommands

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/ViewModels/LoadingSharedState.h, строка 52 · prototype

```
void UE::Insights::LoadingProfiler::FLoadingSharedState::BindCommands()
```

[Разбор связанной реализации](symbols-0974.md#sym-973620)

<a id="sym-973636"></a>

## UE::Insights::LoadingProfiler::FLoadingSharedState::GetEventName

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/ViewModels/LoadingSharedState.h, строка 54 · prototype

```
const TCHAR * UE::Insights::LoadingProfiler::FLoadingSharedState::GetEventName(uint32 Depth,const TraceServices::FLoadTimeProfilerCpuEvent & Event) const
```

[Разбор связанной реализации](symbols-0974.md#sym-973626)

<a id="sym-973637"></a>

## UE::Insights::LoadingProfiler::FLoadingSharedState::SetColorSchema

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/ViewModels/LoadingSharedState.h, строка 55 · prototype

```
void UE::Insights::LoadingProfiler::FLoadingSharedState::SetColorSchema(int32 Schema)
```

[Разбор связанной реализации](symbols-0974.md#sym-973627)

<a id="sym-973638"></a>

## UE::Insights::LoadingProfiler::FLoadingSharedState::GetLoadingTrack

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/ViewModels/LoadingSharedState.h, строка 57 · function

```
TSharedPtr<FLoadingTimingTrack> UE::Insights::LoadingProfiler::FLoadingSharedState::GetLoadingTrack(uint32 InThreadId)
```

AST · строки 57–61

```
59 Объявляет — TSharedPtr<FLoadingTimingTrack>* TrackPtrPtr = LoadingTracks.Find(InThreadId);
60 Возвращает TrackPtrPtr ? *TrackPtrPtr : nullptr
```

<a id="sym-973639"></a>

## UE::Insights::LoadingProfiler::FLoadingSharedState::IsAllLoadingTracksToggleOn

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/ViewModels/LoadingSharedState.h, строка 63 · function

```
bool UE::Insights::LoadingProfiler::FLoadingSharedState::IsAllLoadingTracksToggleOn() const
```

AST · строки 63–63

```
63 Возвращает bShowHideAllLoadingTracks
```

<a id="sym-973640"></a>

## UE::Insights::LoadingProfiler::FLoadingSharedState::SetAllLoadingTracksToggle

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/ViewModels/LoadingSharedState.h, строка 64 · prototype

```
void UE::Insights::LoadingProfiler::FLoadingSharedState::SetAllLoadingTracksToggle(bool bOnOff)
```

[Разбор связанной реализации](symbols-0974.md#sym-973621)

<a id="sym-973641"></a>

## UE::Insights::LoadingProfiler::FLoadingSharedState::ShowAllLoadingTracks

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/ViewModels/LoadingSharedState.h, строка 65 · function

```
void UE::Insights::LoadingProfiler::FLoadingSharedState::ShowAllLoadingTracks()
```

Передаёт управление SetAllLoadingTracksToggle с аргументами true. Сам вызов записан как отдельная инструкция.

AST · строки 65–65

```
65 Вызывает SetAllLoadingTracksToggle(true)
```

<a id="sym-973642"></a>

## UE::Insights::LoadingProfiler::FLoadingSharedState::HideAllLoadingTracks

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/ViewModels/LoadingSharedState.h, строка 66 · function

```
void UE::Insights::LoadingProfiler::FLoadingSharedState::HideAllLoadingTracks()
```

Передаёт управление SetAllLoadingTracksToggle с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 66–66

```
66 Вызывает SetAllLoadingTracksToggle(false)
```

<a id="sym-973643"></a>

## UE::Insights::LoadingProfiler::FLoadingSharedState::ShowHideAllLoadingTracks

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/ViewModels/LoadingSharedState.h, строка 67 · function

```
void UE::Insights::LoadingProfiler::FLoadingSharedState::ShowHideAllLoadingTracks()
```

AST · строки 67–67

```
67 Вызывает SetAllLoadingTracksToggle(!IsAllLoadingTracksToggleOn())
```

<a id="sym-973644"></a>

## UE::Insights::LoadingProfiler::FLoadingSharedState::GetEventNameByEventType

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/ViewModels/LoadingSharedState.h, строка 70 · prototype

```
const TCHAR * UE::Insights::LoadingProfiler::FLoadingSharedState::GetEventNameByEventType(uint32 Depth,const TraceServices::FLoadTimeProfilerCpuEvent & Event) const
```

[Разбор связанной реализации](symbols-0974.md#sym-973622)

<a id="sym-973645"></a>

## UE::Insights::LoadingProfiler::FLoadingSharedState::GetEventNameByPackageName

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/ViewModels/LoadingSharedState.h, строка 71 · prototype

```
const TCHAR * UE::Insights::LoadingProfiler::FLoadingSharedState::GetEventNameByPackageName(uint32 Depth,const TraceServices::FLoadTimeProfilerCpuEvent & Event) const
```

[Разбор связанной реализации](symbols-0974.md#sym-973623)

<a id="sym-973646"></a>

## UE::Insights::LoadingProfiler::FLoadingSharedState::GetEventNameByExportClassName

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/ViewModels/LoadingSharedState.h, строка 72 · prototype

```
const TCHAR * UE::Insights::LoadingProfiler::FLoadingSharedState::GetEventNameByExportClassName(uint32 Depth,const TraceServices::FLoadTimeProfilerCpuEvent & Event) const
```

[Разбор связанной реализации](symbols-0974.md#sym-973624)

<a id="sym-973647"></a>

## UE::Insights::LoadingProfiler::FLoadingSharedState::GetEventNameByPackageAndExportClassName

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/ViewModels/LoadingSharedState.h, строка 73 · prototype

```
const TCHAR * UE::Insights::LoadingProfiler::FLoadingSharedState::GetEventNameByPackageAndExportClassName(uint32 Depth,const TraceServices::FLoadTimeProfilerCpuEvent & Event) const
```

[Разбор связанной реализации](symbols-0974.md#sym-973625)

<a id="sym-973648"></a>

## UE::Insights::LoadingProfiler::FLoadingTimingViewCommands::FLoadingTimingViewCommands

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/ViewModels/LoadingTimingViewCommands.cpp, строка 15 · function

```
UE::Insights::LoadingProfiler::FLoadingTimingViewCommands::FLoadingTimingViewCommands()
```

AST · строки 15–22

```
16 Инициализирует — : TCommands<FLoadingTimingViewCommands>( TEXT("LoadingTimingViewCommands"), NSLOCTEXT("Contexts", "LoadingTimingViewCommands", "Insights - Timing View - Asset Loading"), NAME_None, FInsightsStyle::GetStyleSetName())
21 Пустое тело функции.
```

<a id="sym-973649"></a>

## UE::Insights::LoadingProfiler::FLoadingTimingViewCommands::~FLoadingTimingViewCommands

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/ViewModels/LoadingTimingViewCommands.cpp, строка 26 · function

```
UE::Insights::LoadingProfiler::FLoadingTimingViewCommands::~FLoadingTimingViewCommands()
```

AST · строки 26–28

```
27 Пустое тело функции.
```

<a id="sym-973650"></a>

## UE::Insights::LoadingProfiler::FLoadingTimingViewCommands::RegisterCommands

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/ViewModels/LoadingTimingViewCommands.cpp, строка 34 · function

```
UE_DISABLE_OPTIMIZATION_SHIP void UE::Insights::LoadingProfiler::FLoadingTimingViewCommands::RegisterCommands()
```

AST · строки 34–41

```
36 Вызывает UI_COMMAND(ShowHideAllLoadingTracks, "Asset Loading Tracks", "Shows/hides the Asset Loading tracks.", EUserInterfaceActionType::ToggleButton, FInputChord(EKeys::L))
```

<a id="sym-973651"></a>

## UE::Insights::LoadingProfiler::FLoadingTimingViewCommands::FLoadingTimingViewCommands

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/ViewModels/LoadingTimingViewCommands.h, строка 16 · prototype

```
UE::Insights::LoadingProfiler::FLoadingTimingViewCommands::FLoadingTimingViewCommands()
```

[Разбор связанной реализации](symbols-0974.md#sym-973648)

<a id="sym-973652"></a>

## UE::Insights::LoadingProfiler::FLoadingTimingViewCommands::~FLoadingTimingViewCommands

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/ViewModels/LoadingTimingViewCommands.h, строка 17 · prototype

```
UE::Insights::LoadingProfiler::FLoadingTimingViewCommands::~FLoadingTimingViewCommands()
```

[Разбор связанной реализации](symbols-0974.md#sym-973649)

<a id="sym-973653"></a>

## UE::Insights::LoadingProfiler::FLoadingTimingViewCommands::RegisterCommands

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/ViewModels/LoadingTimingViewCommands.h, строка 18 · prototype

```
void UE::Insights::LoadingProfiler::FLoadingTimingViewCommands::RegisterCommands()
```

Реализация для этой записи пока не установлена.

<a id="sym-973654"></a>

## UE::Insights::LoadingProfiler::SLoadingProfilerToolbar::SLoadingProfilerToolbar

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/Widgets/SLoadingProfilerToolbar.cpp, строка 20 · function

```
UE::Insights::LoadingProfiler::SLoadingProfilerToolbar::SLoadingProfilerToolbar()
```

AST · строки 20–22

```
21 Пустое тело функции.
```

<a id="sym-973655"></a>

## UE::Insights::LoadingProfiler::SLoadingProfilerToolbar::~SLoadingProfilerToolbar

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/Widgets/SLoadingProfilerToolbar.cpp, строка 26 · function

```
UE::Insights::LoadingProfiler::SLoadingProfilerToolbar::~SLoadingProfilerToolbar()
```

AST · строки 26–28

```
27 Пустое тело функции.
```

<a id="sym-973656"></a>

## UE::Insights::LoadingProfiler::SLoadingProfilerToolbar::Construct

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/Widgets/SLoadingProfilerToolbar.cpp, строка 32 · function

```
void UE::Insights::LoadingProfiler::SLoadingProfilerToolbar::Construct(const FArguments & InArgs,const FInsightsMajorTabConfig & Config)
```

AST · строки 32–134

```
34 Операция — struct Local { static void FillViewToolbar(FToolBarBuilder& ToolbarBuilder, const FArguments &InArgs, const FInsightsMajorTabConfig& Config) { ToolbarBuilder.BeginSection("View"); { if (Config.ShouldRegisterMinorTab(FLoadingProfilerTabs::TimingViewID)) { ToolbarBuilder.AddToolBarButton(FLoadingProfilerCommands::Get().ToggleTimingViewVisibility, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.TimingView.ToolBar")); } if (Config.ShouldRegisterMinorTab(FLoadingProfilerTabs::EventAggregationTreeViewID)) { ToolbarBuilder.AddToolBarButton(FLoadingProfilerCommands::Get().ToggleEventAggregationTreeViewVisibility, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.TableTreeView.ToolBar")); } if (Config.ShouldRegisterMinorTab(FLoadingProfilerTabs::ObjectTypeAggregationTreeViewID)) { ToolbarBuilder.AddToolBarButton(FLoadingProfilerCommands::Get().ToggleObjectTypeAggregationTreeViewVisibility, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.TableTreeView.ToolBar")); } if (Config.ShouldRegisterMinorTab(FLoadingProfilerTabs::PackageDetailsTreeViewID)) { ToolbarBuilder.AddToolBarButton(FLoadingProfilerCommands::Get().TogglePackageDetailsTreeViewVisibility, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.TableTreeView.ToolBar")); } if (Config.ShouldRegisterMinorTab(FLoadingProfilerTabs::ExportDetailsTreeViewID)) { ToolbarBuilder.AddToolBarButton(FLoadingProfilerCommands::Get().ToggleExportDetailsTreeViewVisibility, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.TableTreeView.ToolBar")); } if (Config.ShouldRegisterMinorTab(FLoadingProfilerTabs::RequestsTreeViewID)) { ToolbarBuilder.AddToolBarButton(FLoadingProfilerCommands::Get().ToggleRequestsTreeViewVisibility, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.TableTreeView.ToolBar")); } } ToolbarBuilder.EndSection(); if (InArgs._ToolbarExtender.IsValid()) { InArgs._ToolbarExtender->Apply("MainToolbar", EExtensionHook::First, ToolbarBuilder); } } static void FillRightSideToolbar(FToolBarBuilder& ToolbarBuilder, const FArguments &InArgs) { ToolbarBuilder.BeginSection("Debug"); { ToolbarBuilder.AddToolBarButton(FInsightsCommands::Get().ToggleDebugInfo, NAME_None, FText(), TAttribute<FText>(), FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.Debug.ToolBar")); } ToolbarBuilder.EndSection(); if (InArgs._ToolbarExtender.IsValid()) { InArgs._ToolbarExtender->Apply("RightSideToolbar", EExtensionHook::First, ToolbarBuilder); } } }
102 Объявляет — TSharedPtr<FUICommandList> CommandList = FInsightsManager::Get()->GetCommandList();
104 Объявляет — FSlimHorizontalToolBarBuilder ToolbarBuilder(CommandList.ToSharedRef(), FMultiBoxCustomization::None);
105 Вызывает ToolbarBuilder.SetStyle(&FInsightsStyle::Get(), "PrimaryToolbar")
106 Вызывает Local::FillViewToolbar(ToolbarBuilder, InArgs, Config)
108 Объявляет — FSlimHorizontalToolBarBuilder RightSideToolbarBuilder(CommandList.ToSharedRef(), FMultiBoxCustomization::None);
109 Вызывает RightSideToolbarBuilder.SetStyle(&FInsightsStyle::Get(), "PrimaryToolbar")
110 Вызывает Local::FillRightSideToolbar(RightSideToolbarBuilder, InArgs)
112 Операция — ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .FillWidth(1.0) .Padding(0.0f) [ ToolbarBuilder.MakeWidget() ] + SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .AutoWidth() .Padding(0.0f) [ RightSideToolbarBuilder.MakeWidget() ] ]
```

<a id="sym-973657"></a>

## UE::Insights::LoadingProfiler::SLoadingProfilerToolbar::Construct::Local::FillViewToolbar

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/Widgets/SLoadingProfilerToolbar.cpp, строка 36 · function

```
void UE::Insights::LoadingProfiler::SLoadingProfilerToolbar::Construct::Local::FillViewToolbar(FToolBarBuilder & ToolbarBuilder,const FArguments & InArgs,const FInsightsMajorTabConfig & Config)
```

AST · строки 36–83

```
38 Вызывает ToolbarBuilder.BeginSection("View")
40 Если (Config.ShouldRegisterMinorTab(FLoadingProfilerTabs::TimingViewID))
42   Вызывает ToolbarBuilder.AddToolBarButton(FLoadingProfilerCommands::Get().ToggleTimingViewVisibility, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.TimingView.ToolBar"))
46 Если (Config.ShouldRegisterMinorTab(FLoadingProfilerTabs::EventAggregationTreeViewID))
48   Вызывает ToolbarBuilder.AddToolBarButton(FLoadingProfilerCommands::Get().ToggleEventAggregationTreeViewVisibility, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.TableTreeView.ToolBar"))
52 Если (Config.ShouldRegisterMinorTab(FLoadingProfilerTabs::ObjectTypeAggregationTreeViewID))
54   Вызывает ToolbarBuilder.AddToolBarButton(FLoadingProfilerCommands::Get().ToggleObjectTypeAggregationTreeViewVisibility, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.TableTreeView.ToolBar"))
58 Если (Config.ShouldRegisterMinorTab(FLoadingProfilerTabs::PackageDetailsTreeViewID))
60   Вызывает ToolbarBuilder.AddToolBarButton(FLoadingProfilerCommands::Get().TogglePackageDetailsTreeViewVisibility, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.TableTreeView.ToolBar"))
64 Если (Config.ShouldRegisterMinorTab(FLoadingProfilerTabs::ExportDetailsTreeViewID))
66   Вызывает ToolbarBuilder.AddToolBarButton(FLoadingProfilerCommands::Get().ToggleExportDetailsTreeViewVisibility, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.TableTreeView.ToolBar"))
70 Если (Config.ShouldRegisterMinorTab(FLoadingProfilerTabs::RequestsTreeViewID))
72   Вызывает ToolbarBuilder.AddToolBarButton(FLoadingProfilerCommands::Get().ToggleRequestsTreeViewVisibility, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.TableTreeView.ToolBar"))
77 Вызывает ToolbarBuilder.EndSection()
79 Если (InArgs._ToolbarExtender.IsValid())
81   Вызывает InArgs._ToolbarExtender->Apply("MainToolbar", EExtensionHook::First, ToolbarBuilder)
```

<a id="sym-973658"></a>

## UE::Insights::LoadingProfiler::SLoadingProfilerToolbar::Construct::Local::FillRightSideToolbar

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/Widgets/SLoadingProfilerToolbar.cpp, строка 85 · function

```
void UE::Insights::LoadingProfiler::SLoadingProfilerToolbar::Construct::Local::FillRightSideToolbar(FToolBarBuilder & ToolbarBuilder,const FArguments & InArgs)
```

AST · строки 85–99

```
87 Вызывает ToolbarBuilder.BeginSection("Debug")
89 Вызывает ToolbarBuilder.AddToolBarButton(FInsightsCommands::Get().ToggleDebugInfo, NAME_None, FText(), TAttribute<FText>(), FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.Debug.ToolBar"))
93 Вызывает ToolbarBuilder.EndSection()
95 Если (InArgs._ToolbarExtender.IsValid())
97   Вызывает InArgs._ToolbarExtender->Apply("RightSideToolbar", EExtensionHook::First, ToolbarBuilder)
```

<a id="sym-973659"></a>

## UE::Insights::LoadingProfiler::SLoadingProfilerToolbar::SLoadingProfilerToolbar

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/Widgets/SLoadingProfilerToolbar.h, строка 21 · prototype

```
UE::Insights::LoadingProfiler::SLoadingProfilerToolbar::SLoadingProfilerToolbar()
```

[Разбор связанной реализации](symbols-0974.md#sym-973654)

Комментарий исходника

```
Default constructor.
```

<a id="sym-973660"></a>

## UE::Insights::LoadingProfiler::SLoadingProfilerToolbar::~SLoadingProfilerToolbar

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/Widgets/SLoadingProfilerToolbar.h, строка 24 · prototype

```
UE::Insights::LoadingProfiler::SLoadingProfilerToolbar::~SLoadingProfilerToolbar()
```

[Разбор связанной реализации](symbols-0974.md#sym-973655)

Комментарий исходника

```
Virtual destructor.
```

<a id="sym-973661"></a>

## UE::Insights::LoadingProfiler::SLoadingProfilerToolbar::SLATE_BEGIN_ARGS

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/Widgets/SLoadingProfilerToolbar.h, строка 26 · function

```
UE::Insights::LoadingProfiler::SLoadingProfilerToolbar::SLATE_BEGIN_ARGS(SLoadingProfilerToolbar)
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-973662"></a>

## UE::Insights::LoadingProfiler::SLoadingProfilerToolbar::SLATE_ARGUMENT

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/Widgets/SLoadingProfilerToolbar.h, строка 27 · prototype

```
UE::Insights::LoadingProfiler::SLoadingProfilerToolbar::SLATE_ARGUMENT(TSharedPtr<FExtender>,ToolbarExtender)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-973663"></a>

## UE::Insights::LoadingProfiler::SLoadingProfilerToolbar::SLATE_END_ARGS

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/Widgets/SLoadingProfilerToolbar.h, строка 28 · prototype

```
UE::Insights::LoadingProfiler::SLoadingProfilerToolbar::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-973664"></a>

## UE::Insights::LoadingProfiler::SLoadingProfilerWindow::SLoadingProfilerWindow

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/Widgets/SLoadingProfilerWindow.cpp, строка 42 · function

```
UE::Insights::LoadingProfiler::SLoadingProfilerWindow::SLoadingProfilerWindow()
```

AST · строки 42–47

```
43 Инициализирует — : SMajorTabWindow(FInsightsManagerTabs::LoadingProfilerTabId) , SelectionStartTime(0.0f) , SelectionEndTime(0.0f)
46 Пустое тело функции.
```

<a id="sym-973665"></a>

## UE::Insights::LoadingProfiler::SLoadingProfilerWindow::~SLoadingProfilerWindow

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/Widgets/SLoadingProfilerWindow.cpp, строка 51 · function

```
UE::Insights::LoadingProfiler::SLoadingProfilerWindow::~SLoadingProfilerWindow()
```

AST · строки 51–61

```
53 Вызывает CloseAllOpenTabs()
55 Вызывает check(RequestsTreeView == nullptr)
56 Вызывает check(ExportDetailsTreeView == nullptr)
57 Вызывает check(PackageDetailsTreeView == nullptr)
58 Вызывает check(ObjectTypeAggregationTreeView == nullptr)
59 Вызывает check(EventAggregationTreeView == nullptr)
60 Вызывает check(TimingView == nullptr)
```

<a id="sym-973666"></a>

## UE::Insights::LoadingProfiler::SLoadingProfilerWindow::GetAnalyticsEventName

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/Widgets/SLoadingProfilerWindow.cpp, строка 65 · function

```
const TCHAR * UE::Insights::LoadingProfiler::SLoadingProfilerWindow::GetAnalyticsEventName() const
```

Возвращает результат TEXT с аргументами "Insights.Usage.LoadingProfiler". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–68

```
67 Возвращает TEXT("Insights.Usage.LoadingProfiler")
```

<a id="sym-973667"></a>

## UE::Insights::LoadingProfiler::SLoadingProfilerWindow::Reset

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/Widgets/SLoadingProfilerWindow.cpp, строка 72 · function

```
void UE::Insights::LoadingProfiler::SLoadingProfilerWindow::Reset()
```

AST · строки 72–105

```
74 Если (TimingView)
76   Вызывает TimingView->Reset()
79 Если (EventAggregationTreeView)
81   Вызывает EventAggregationTreeView->Reset()
84 Если (ObjectTypeAggregationTreeView)
86   Вызывает ObjectTypeAggregationTreeView->Reset()
89 Если (PackageDetailsTreeView)
91   Вызывает PackageDetailsTreeView->Reset()
94 Если (ExportDetailsTreeView)
96   Вызывает ExportDetailsTreeView->Reset()
99 Если (RequestsTreeView)
101   Вызывает RequestsTreeView->Reset()
104 Вызывает UpdateTableTreeViews()
```

<a id="sym-973668"></a>

## UE::Insights::LoadingProfiler::SLoadingProfilerWindow::UpdateTableTreeViews

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/Widgets/SLoadingProfilerWindow.cpp, строка 109 · function

```
void UE::Insights::LoadingProfiler::SLoadingProfilerWindow::UpdateTableTreeViews()
```

AST · строки 109–116

```
111 Вызывает UpdateEventAggregationTreeView()
112 Вызывает UpdateObjectTypeAggregationTreeView()
113 Вызывает UpdatePackageDetailsTreeView()
114 Вызывает UpdateExportDetailsTreeView()
115 Вызывает UpdateRequestsTreeView()
```

<a id="sym-973669"></a>

## UE::Insights::LoadingProfiler::SLoadingProfilerWindow::UpdateEventAggregationTreeView

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/Widgets/SLoadingProfilerWindow.cpp, строка 120 · function

```
void UE::Insights::LoadingProfiler::SLoadingProfilerWindow::UpdateEventAggregationTreeView()
```

AST · строки 120–143

```
122 Объявляет — using namespace TraceServices;
124 Если (EventAggregationTreeView)
126   Объявляет — TSharedPtr<IUntypedTable> SourceTable;
128   Объявляет — TSharedPtr<const IAnalysisSession> Session = FInsightsManager::Get()->GetSession();
129   Если (Session.IsValid())
131     Объявляет — const ILoadTimeProfilerProvider* LoadTimeProfilerProvider = ReadLoadTimeProfilerProvider(*Session.Get());
132     Если (LoadTimeProfilerProvider)
134       Объявляет — FAnalysisSessionReadScope SessionReadScope(*Session.Get());
135       Объявляет — ITable<FLoadTimeProfilerAggregatedStats>* EventAggregationTable = LoadTimeProfilerProvider->CreateEventAggregation(SelectionStartTime, SelectionEndTime);
137       Записывает в SourceTable значение MakeShareable(EventAggregationTable)
141   Вызывает EventAggregationTreeView->UpdateSourceTable(SourceTable)
```

<a id="sym-973670"></a>

## UE::Insights::LoadingProfiler::SLoadingProfilerWindow::UpdateObjectTypeAggregationTreeView

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/Widgets/SLoadingProfilerWindow.cpp, строка 147 · function

```
void UE::Insights::LoadingProfiler::SLoadingProfilerWindow::UpdateObjectTypeAggregationTreeView()
```

AST · строки 147–170

```
149 Объявляет — using namespace TraceServices;
151 Если (ObjectTypeAggregationTreeView)
153   Объявляет — TSharedPtr<IUntypedTable> SourceTable;
155   Объявляет — TSharedPtr<const IAnalysisSession> Session = FInsightsManager::Get()->GetSession();
156   Если (Session.IsValid())
158     Объявляет — const ILoadTimeProfilerProvider* LoadTimeProfilerProvider = ReadLoadTimeProfilerProvider(*Session.Get());
159     Если (LoadTimeProfilerProvider)
161       Объявляет — FAnalysisSessionReadScope SessionReadScope(*Session.Get());
162       Объявляет — ITable<FLoadTimeProfilerAggregatedStats>* ObjectTypeAggregationTable = LoadTimeProfilerProvider->CreateObjectTypeAggregation(SelectionStartTime, SelectionEndTime);
164       Записывает в SourceTable значение MakeShareable(ObjectTypeAggregationTable)
168   Вызывает ObjectTypeAggregationTreeView->UpdateSourceTable(SourceTable)
```

<a id="sym-973671"></a>

## UE::Insights::LoadingProfiler::SLoadingProfilerWindow::UpdatePackageDetailsTreeView

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/Widgets/SLoadingProfilerWindow.cpp, строка 174 · function

```
void UE::Insights::LoadingProfiler::SLoadingProfilerWindow::UpdatePackageDetailsTreeView()
```

AST · строки 174–197

```
176 Объявляет — using namespace TraceServices;
178 Если (PackageDetailsTreeView)
180   Объявляет — TSharedPtr<IUntypedTable> SourceTable;
182   Объявляет — TSharedPtr<const IAnalysisSession> Session = FInsightsManager::Get()->GetSession();
183   Если (Session.IsValid())
185     Объявляет — const ILoadTimeProfilerProvider* LoadTimeProfilerProvider = ReadLoadTimeProfilerProvider(*Session.Get());
186     Если (LoadTimeProfilerProvider)
188       Объявляет — FAnalysisSessionReadScope SessionReadScope(*Session.Get());
189       Объявляет — ITable<FPackagesTableRow>* PackageDetailsTable = LoadTimeProfilerProvider->CreatePackageDetailsTable(SelectionStartTime, SelectionEndTime);
191       Записывает в SourceTable значение MakeShareable(PackageDetailsTable)
195   Вызывает PackageDetailsTreeView->UpdateSourceTable(SourceTable)
```

<a id="sym-973672"></a>

## UE::Insights::LoadingProfiler::SLoadingProfilerWindow::UpdateExportDetailsTreeView

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/Widgets/SLoadingProfilerWindow.cpp, строка 201 · function

```
void UE::Insights::LoadingProfiler::SLoadingProfilerWindow::UpdateExportDetailsTreeView()
```

AST · строки 201–224

```
203 Объявляет — using namespace TraceServices;
205 Если (ExportDetailsTreeView)
207   Объявляет — TSharedPtr<IUntypedTable> SourceTable;
209   Объявляет — TSharedPtr<const IAnalysisSession> Session = FInsightsManager::Get()->GetSession();
210   Если (Session.IsValid())
212     Объявляет — const ILoadTimeProfilerProvider* LoadTimeProfilerProvider = ReadLoadTimeProfilerProvider(*Session.Get());
213     Если (LoadTimeProfilerProvider)
215       Объявляет — FAnalysisSessionReadScope SessionReadScope(*Session.Get());
216       Объявляет — ITable<FExportsTableRow>* ExportDetailsTable = LoadTimeProfilerProvider->CreateExportDetailsTable(SelectionStartTime, SelectionEndTime);
218       Записывает в SourceTable значение MakeShareable(ExportDetailsTable)
222   Вызывает ExportDetailsTreeView->UpdateSourceTable(SourceTable)
```

<a id="sym-973673"></a>

## UE::Insights::LoadingProfiler::SLoadingProfilerWindow::UpdateRequestsTreeView

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/Widgets/SLoadingProfilerWindow.cpp, строка 228 · function

```
void UE::Insights::LoadingProfiler::SLoadingProfilerWindow::UpdateRequestsTreeView()
```

AST · строки 228–251

```
230 Объявляет — using namespace TraceServices;
232 Если (RequestsTreeView)
234   Объявляет — TSharedPtr<IUntypedTable> SourceTable;
236   Объявляет — TSharedPtr<const IAnalysisSession> Session = FInsightsManager::Get()->GetSession();
237   Если (Session.IsValid())
239     Объявляет — const ILoadTimeProfilerProvider* LoadTimeProfilerProvider = ReadLoadTimeProfilerProvider(*Session.Get());
240     Если (LoadTimeProfilerProvider)
242       Объявляет — FAnalysisSessionReadScope SessionReadScope(*Session.Get());
243       Объявляет — ITable<FRequestsTableRow>* RequestsTable = LoadTimeProfilerProvider->CreateRequestsTable(SelectionStartTime, SelectionEndTime);
245       Записывает в SourceTable значение MakeShareable(RequestsTable)
249   Вызывает RequestsTreeView->UpdateSourceTable(SourceTable)
```

<a id="sym-973674"></a>

## UE::Insights::LoadingProfiler::SLoadingProfilerWindow::SpawnTab_TimingView

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/Widgets/SLoadingProfilerWindow.cpp, строка 256 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SDockTab> UE::Insights::LoadingProfiler::SLoadingProfilerWindow::SpawnTab_TimingView(const FSpawnTabArgs & Args)
```

AST · строки 256–275

```
258 Вызывает FLoadingProfilerManager::Get()->SetTimingViewVisible(true)
260 Объявляет — const TSharedRef<SDockTab> DockTab = SNew(SDockTab) .ShouldAutosize(false) .TabRole(ETabRole::PanelTab) [ SAssignNew(TimingView, TimingProfiler::STimingView, FInsightsManagerTabs::LoadingProfilerTabId) ];
267 Вызывает TimingView->Reset(true)
268 Вызывает TimingView->OnSelectionChanged().AddSP(this, &SLoadingProfilerWindow::OnTimeSelectionChanged)
269 Вызывает TimingView->SelectTimeInterval(SelectionStartTime, SelectionEndTime - SelectionStartTime)
271 Вызывает DockTab->SetOnTabClosed(SDockTab::FOnTabClosedCallback::CreateRaw(this, &SLoadingProfilerWindow::OnTimingViewTabClosed))
272 Вызывает AddOpenTab(DockTab)
274 Возвращает DockTab
```

<a id="sym-973675"></a>

## UE::Insights::LoadingProfiler::SLoadingProfilerWindow::OnTimingViewTabClosed

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/Widgets/SLoadingProfilerWindow.cpp, строка 280 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void UE::Insights::LoadingProfiler::SLoadingProfilerWindow::OnTimingViewTabClosed(TSharedRef<SDockTab> TabBeingClosed)
```

AST · строки 280–290

```
282 Вызывает FLoadingProfilerManager::Get()->SetTimingViewVisible(false)
283 Если (TimingView)
285   Вызывает TimingView->OnSelectionChanged().RemoveAll(this)
286   Записывает в TimingView значение nullptr
289 Вызывает RemoveOpenTab(TabBeingClosed)
```

<a id="sym-973676"></a>

## UE::Insights::LoadingProfiler::SLoadingProfilerWindow::SpawnTab_EventAggregationTreeView

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/Widgets/SLoadingProfilerWindow.cpp, строка 295 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SDockTab> UE::Insights::LoadingProfiler::SLoadingProfilerWindow::SpawnTab_EventAggregationTreeView(const FSpawnTabArgs & Args)
```

AST · строки 295–316

```
297 Вызывает FLoadingProfilerManager::Get()->SetEventAggregationTreeViewVisible(true)
299 Объявляет — TSharedRef<FUntypedTable> Table = MakeShared<FUntypedTable>();
300 Вызывает Table->SetDisplayName(LOCTEXT("EventAggregation_TableName", "Event Aggregation"))
302 Объявляет — const TSharedRef<SDockTab> DockTab = SNew(SDockTab) .ShouldAutosize(false) .TabRole(ETabRole::PanelTab) [ SAssignNew(EventAggregationTreeView, SUntypedTableTreeView, Table) ];
309 Вызывает EventAggregationTreeView->SetLogListingName(FLoadingProfilerManager::Get()->GetLogListingName())
310 Вызывает UpdateEventAggregationTreeView()
312 Вызывает DockTab->SetOnTabClosed(SDockTab::FOnTabClosedCallback::CreateRaw(this, &SLoadingProfilerWindow::OnEventAggregationTreeViewTabClosed))
313 Вызывает AddOpenTab(DockTab)
315 Возвращает DockTab
```

<a id="sym-973677"></a>

## UE::Insights::LoadingProfiler::SLoadingProfilerWindow::OnEventAggregationTreeViewTabClosed

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/Widgets/SLoadingProfilerWindow.cpp, строка 321 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void UE::Insights::LoadingProfiler::SLoadingProfilerWindow::OnEventAggregationTreeViewTabClosed(TSharedRef<SDockTab> TabBeingClosed)
```

AST · строки 321–327

```
323 Вызывает FLoadingProfilerManager::Get()->SetEventAggregationTreeViewVisible(false)
324 Записывает в EventAggregationTreeView значение nullptr
326 Вызывает RemoveOpenTab(TabBeingClosed)
```

<a id="sym-973678"></a>

## UE::Insights::LoadingProfiler::SLoadingProfilerWindow::SpawnTab_ObjectTypeAggregationTreeView

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/Widgets/SLoadingProfilerWindow.cpp, строка 332 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SDockTab> UE::Insights::LoadingProfiler::SLoadingProfilerWindow::SpawnTab_ObjectTypeAggregationTreeView(const FSpawnTabArgs & Args)
```

AST · строки 332–353

```
334 Вызывает FLoadingProfilerManager::Get()->SetObjectTypeAggregationTreeViewVisible(true)
336 Объявляет — TSharedRef<FUntypedTable> Table = MakeShared<FUntypedTable>();
337 Вызывает Table->SetDisplayName(LOCTEXT("ObjectTypeAggregation_TableName", "Object Type Aggregation"))
339 Объявляет — const TSharedRef<SDockTab> DockTab = SNew(SDockTab) .ShouldAutosize(false) .TabRole(ETabRole::PanelTab) [ SAssignNew(ObjectTypeAggregationTreeView, SUntypedTableTreeView, Table) ];
346 Вызывает ObjectTypeAggregationTreeView->SetLogListingName(FLoadingProfilerManager::Get()->GetLogListingName())
347 Вызывает UpdateObjectTypeAggregationTreeView()
349 Вызывает DockTab->SetOnTabClosed(SDockTab::FOnTabClosedCallback::CreateRaw(this, &SLoadingProfilerWindow::OnObjectTypeAggregationTreeViewTabClosed))
350 Вызывает AddOpenTab(DockTab)
352 Возвращает DockTab
```

<a id="sym-973679"></a>

## UE::Insights::LoadingProfiler::SLoadingProfilerWindow::OnObjectTypeAggregationTreeViewTabClosed

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/Widgets/SLoadingProfilerWindow.cpp, строка 358 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void UE::Insights::LoadingProfiler::SLoadingProfilerWindow::OnObjectTypeAggregationTreeViewTabClosed(TSharedRef<SDockTab> TabBeingClosed)
```

AST · строки 358–364

```
360 Вызывает FLoadingProfilerManager::Get()->SetObjectTypeAggregationTreeViewVisible(false)
361 Записывает в ObjectTypeAggregationTreeView значение nullptr
363 Вызывает RemoveOpenTab(TabBeingClosed)
```

<a id="sym-973680"></a>

## UE::Insights::LoadingProfiler::SLoadingProfilerWindow::SpawnTab_PackageDetailsTreeView

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/Widgets/SLoadingProfilerWindow.cpp, строка 369 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SDockTab> UE::Insights::LoadingProfiler::SLoadingProfilerWindow::SpawnTab_PackageDetailsTreeView(const FSpawnTabArgs & Args)
```

AST · строки 369–390

```
371 Вызывает FLoadingProfilerManager::Get()->SetPackageDetailsTreeViewVisible(true)
373 Объявляет — TSharedRef<FUntypedTable> Table = MakeShared<FUntypedTable>();
374 Вызывает Table->SetDisplayName(LOCTEXT("PackageDetails_TableName", "Package Details"))
376 Объявляет — const TSharedRef<SDockTab> DockTab = SNew(SDockTab) .ShouldAutosize(false) .TabRole(ETabRole::PanelTab) [ SAssignNew(PackageDetailsTreeView, SUntypedTableTreeView, Table) ];
383 Вызывает PackageDetailsTreeView->SetLogListingName(FLoadingProfilerManager::Get()->GetLogListingName())
384 Вызывает UpdatePackageDetailsTreeView()
386 Вызывает DockTab->SetOnTabClosed(SDockTab::FOnTabClosedCallback::CreateRaw(this, &SLoadingProfilerWindow::OnPackageDetailsTreeViewTabClosed))
387 Вызывает AddOpenTab(DockTab)
389 Возвращает DockTab
```

<a id="sym-973681"></a>

## UE::Insights::LoadingProfiler::SLoadingProfilerWindow::OnPackageDetailsTreeViewTabClosed

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/Widgets/SLoadingProfilerWindow.cpp, строка 395 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void UE::Insights::LoadingProfiler::SLoadingProfilerWindow::OnPackageDetailsTreeViewTabClosed(TSharedRef<SDockTab> TabBeingClosed)
```

AST · строки 395–401

```
397 Вызывает FLoadingProfilerManager::Get()->SetPackageDetailsTreeViewVisible(false)
398 Записывает в PackageDetailsTreeView значение nullptr
400 Вызывает RemoveOpenTab(TabBeingClosed)
```

<a id="sym-973682"></a>

## UE::Insights::LoadingProfiler::SLoadingProfilerWindow::SpawnTab_ExportDetailsTreeView

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/Widgets/SLoadingProfilerWindow.cpp, строка 406 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SDockTab> UE::Insights::LoadingProfiler::SLoadingProfilerWindow::SpawnTab_ExportDetailsTreeView(const FSpawnTabArgs & Args)
```

AST · строки 406–427

```
408 Вызывает FLoadingProfilerManager::Get()->SetExportDetailsTreeViewVisible(true)
410 Объявляет — TSharedRef<FUntypedTable> Table = MakeShared<FUntypedTable>();
411 Вызывает Table->SetDisplayName(LOCTEXT("ExportDetails_TableName", "Export Details"))
413 Объявляет — const TSharedRef<SDockTab> DockTab = SNew(SDockTab) .ShouldAutosize(false) .TabRole(ETabRole::PanelTab) [ SAssignNew(ExportDetailsTreeView, SUntypedTableTreeView, Table) ];
420 Вызывает ExportDetailsTreeView->SetLogListingName(FLoadingProfilerManager::Get()->GetLogListingName())
421 Вызывает UpdateExportDetailsTreeView()
423 Вызывает DockTab->SetOnTabClosed(SDockTab::FOnTabClosedCallback::CreateRaw(this, &SLoadingProfilerWindow::OnExportDetailsTreeViewTabClosed))
424 Вызывает AddOpenTab(DockTab)
426 Возвращает DockTab
```

<a id="sym-973683"></a>

## UE::Insights::LoadingProfiler::SLoadingProfilerWindow::OnExportDetailsTreeViewTabClosed

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/Widgets/SLoadingProfilerWindow.cpp, строка 432 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void UE::Insights::LoadingProfiler::SLoadingProfilerWindow::OnExportDetailsTreeViewTabClosed(TSharedRef<SDockTab> TabBeingClosed)
```

AST · строки 432–438

```
434 Вызывает FLoadingProfilerManager::Get()->SetExportDetailsTreeViewVisible(false)
435 Записывает в ExportDetailsTreeView значение nullptr
437 Вызывает RemoveOpenTab(TabBeingClosed)
```

<a id="sym-973684"></a>

## UE::Insights::LoadingProfiler::SLoadingProfilerWindow::SpawnTab_RequestsTreeView

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/Widgets/SLoadingProfilerWindow.cpp, строка 443 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SDockTab> UE::Insights::LoadingProfiler::SLoadingProfilerWindow::SpawnTab_RequestsTreeView(const FSpawnTabArgs & Args)
```

AST · строки 443–464

```
445 Вызывает FLoadingProfilerManager::Get()->SetRequestsTreeViewVisible(true)
447 Объявляет — TSharedRef<FUntypedTable> Table = MakeShared<FUntypedTable>();
448 Вызывает Table->SetDisplayName(LOCTEXT("Requests_TableName", "Requests"))
450 Объявляет — const TSharedRef<SDockTab> DockTab = SNew(SDockTab) .ShouldAutosize(false) .TabRole(ETabRole::PanelTab) [ SAssignNew(RequestsTreeView, SUntypedTableTreeView, Table) ];
457 Вызывает RequestsTreeView->SetLogListingName(FLoadingProfilerManager::Get()->GetLogListingName())
458 Вызывает UpdateRequestsTreeView()
460 Вызывает DockTab->SetOnTabClosed(SDockTab::FOnTabClosedCallback::CreateRaw(this, &SLoadingProfilerWindow::OnRequestsTreeViewTabClosed))
461 Вызывает AddOpenTab(DockTab)
463 Возвращает DockTab
```

<a id="sym-973685"></a>

## UE::Insights::LoadingProfiler::SLoadingProfilerWindow::OnRequestsTreeViewTabClosed

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/Widgets/SLoadingProfilerWindow.cpp, строка 469 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void UE::Insights::LoadingProfiler::SLoadingProfilerWindow::OnRequestsTreeViewTabClosed(TSharedRef<SDockTab> TabBeingClosed)
```

AST · строки 469–475

```
471 Вызывает FLoadingProfilerManager::Get()->SetRequestsTreeViewVisible(false)
472 Записывает в RequestsTreeView значение nullptr
474 Вызывает RemoveOpenTab(TabBeingClosed)
```

<a id="sym-973686"></a>

## UE::Insights::LoadingProfiler::SLoadingProfilerWindow::SpawnTab_UserAnnotations

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/Widgets/SLoadingProfilerWindow.cpp, строка 480 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SDockTab> UE::Insights::LoadingProfiler::SLoadingProfilerWindow::SpawnTab_UserAnnotations(const FSpawnTabArgs & Args)
```

AST · строки 480–494

```
482 Объявляет — const TSharedRef<SDockTab> DockTab = SNew(SDockTab) .ShouldAutosize(false) .TabRole(ETabRole::PanelTab) [ SAssignNew(UserAnnotationsPanel, TimingProfiler::SUserAnnotationsPanel) .HostTimingView(TimingView) ];
490 Вызывает DockTab->SetOnTabClosed(SDockTab::FOnTabClosedCallback::CreateRaw(this, &SLoadingProfilerWindow::OnUserAnnotationsTabClosed))
491 Вызывает AddOpenTab(DockTab)
493 Возвращает DockTab
```

<a id="sym-973687"></a>

## UE::Insights::LoadingProfiler::SLoadingProfilerWindow::OnUserAnnotationsTabClosed

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/Widgets/SLoadingProfilerWindow.cpp, строка 499 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void UE::Insights::LoadingProfiler::SLoadingProfilerWindow::OnUserAnnotationsTabClosed(TSharedRef<SDockTab> TabBeingClosed)
```

AST · строки 499–504

```
501 Записывает в UserAnnotationsPanel значение nullptr
503 Вызывает RemoveOpenTab(TabBeingClosed)
```

<a id="sym-973688"></a>

## UE::Insights::LoadingProfiler::SLoadingProfilerWindow::Construct

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/Widgets/SLoadingProfilerWindow.cpp, строка 508 · function

```
void UE::Insights::LoadingProfiler::SLoadingProfilerWindow::Construct(const FArguments & InArgs,const TSharedRef<SDockTab> & ConstructUnderMajorTab,const TSharedPtr<SWindow> & ConstructUnderWindow)
```

AST · строки 508–517

```
510 Объявляет — TSharedPtr<FLoadingProfilerManager> LoadingProfilerManager = FLoadingProfilerManager::Get();
511 Вызывает ensure(LoadingProfilerManager.IsValid())
513 Вызывает SetCommandList(LoadingProfilerManager->GetCommandList())
515 Объявляет — SMajorTabWindow::FArguments Args;
516 Вызывает SMajorTabWindow::Construct(Args, ConstructUnderMajorTab, ConstructUnderWindow)
```

<a id="sym-973689"></a>

## UE::Insights::LoadingProfiler::SLoadingProfilerWindow::CreateWorkspaceMenuGroup

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/Widgets/SLoadingProfilerWindow.cpp, строка 521 · function

```
TSharedRef<FWorkspaceItem> UE::Insights::LoadingProfiler::SLoadingProfilerWindow::CreateWorkspaceMenuGroup()
```

AST · строки 521–524

```
523 Возвращает GetTabManager()->AddLocalWorkspaceMenuCategory(LOCTEXT("LoadingProfilerMenuGroupName", "Asset Loading Insights"))
```

<a id="sym-973690"></a>

## UE::Insights::LoadingProfiler::SLoadingProfilerWindow::RegisterTabSpawners

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/Widgets/SLoadingProfilerWindow.cpp, строка 528 · function

```
void UE::Insights::LoadingProfiler::SLoadingProfilerWindow::RegisterTabSpawners()
```

AST · строки 528–594

```
530 Вызывает check(GetTabManager().IsValid())
531 Объявляет — FTabManager* TabManagerPtr = GetTabManager().Get();
532 Вызывает check(GetWorkspaceMenuGroup().IsValid())
533 Объявляет — const TSharedRef<FWorkspaceItem> Group = GetWorkspaceMenuGroup().ToSharedRef();
535 Объявляет — IUnrealInsightsModule& InsightsModule = FModuleManager::LoadModuleChecked<IUnrealInsightsModule>("TraceInsights");
536 Объявляет — const FInsightsMajorTabConfig& Config = InsightsModule.FindMajorTabConfig(FInsightsManagerTabs::LoadingProfilerTabId);
538 Если (Config.ShouldRegisterMinorTab(FLoadingProfilerTabs::TimingViewID))
541   Вызывает TabManagerPtr->RegisterTabSpawner(FLoadingProfilerTabs::TimingViewID, FOnSpawnTab::CreateRaw(this, &SLoadingProfilerWindow::SpawnTab_TimingView)) .SetDisplayName(LOCTEXT("TimingViewTabTitle", "Timing View")) .SetIcon(FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.TimingView")) .SetGroup(Group)
547 Если (Config.ShouldRegisterMinorTab(FLoadingProfilerTabs::EventAggregationTreeViewID))
549   Вызывает TabManagerPtr->RegisterTabSpawner(FLoadingProfilerTabs::EventAggregationTreeViewID, FOnSpawnTab::CreateRaw(this, &SLoadingProfilerWindow::SpawnTab_EventAggregationTreeView)) .SetDisplayName(LOCTEXT("EventAggregationTreeViewTabTitle", "Event Aggregation")) .SetIcon(FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.TableTreeView")) .SetGroup(Group)
555 Если (Config.ShouldRegisterMinorTab(FLoadingProfilerTabs::ObjectTypeAggregationTreeViewID))
557   Вызывает TabManagerPtr->RegisterTabSpawner(FLoadingProfilerTabs::ObjectTypeAggregationTreeViewID, FOnSpawnTab::CreateRaw(this, &SLoadingProfilerWindow::SpawnTab_ObjectTypeAggregationTreeView)) .SetDisplayName(LOCTEXT("ObjectTypeAggregationTreeViewTabTitle", "Object Type Aggregation")) .SetIcon(FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.TableTreeView")) .SetGroup(Group)
563 Если (Config.ShouldRegisterMinorTab(FLoadingProfilerTabs::PackageDetailsTreeViewID))
565   Вызывает TabManagerPtr->RegisterTabSpawner(FLoadingProfilerTabs::PackageDetailsTreeViewID, FOnSpawnTab::CreateRaw(this, &SLoadingProfilerWindow::SpawnTab_PackageDetailsTreeView)) .SetDisplayName(LOCTEXT("PackageDetailsTreeViewTabTitle", "Package Details")) .SetIcon(FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.TableTreeView")) .SetGroup(Group)
571 Если (Config.ShouldRegisterMinorTab(FLoadingProfilerTabs::ExportDetailsTreeViewID))
573   Вызывает TabManagerPtr->RegisterTabSpawner(FLoadingProfilerTabs::ExportDetailsTreeViewID, FOnSpawnTab::CreateRaw(this, &SLoadingProfilerWindow::SpawnTab_ExportDetailsTreeView)) .SetDisplayName(LOCTEXT("ExportDetailsTreeViewTabTitle", "Export Details")) .SetIcon(FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.TableTreeView")) .SetGroup(Group)
579 Если (Config.ShouldRegisterMinorTab(FLoadingProfilerTabs::RequestsTreeViewID))
581   Вызывает TabManagerPtr->RegisterTabSpawner(FLoadingProfilerTabs::RequestsTreeViewID, FOnSpawnTab::CreateRaw(this, &SLoadingProfilerWindow::SpawnTab_RequestsTreeView)) .SetDisplayName(LOCTEXT("RequestsTreeViewTabTitle", "Requests")) .SetIcon(FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.TableTreeView")) .SetGroup(Group)
587 Если (Config.ShouldRegisterMinorTab(FLoadingProfilerTabs::UserAnnotationsID))
589   Вызывает TabManagerPtr->RegisterTabSpawner(FLoadingProfilerTabs::UserAnnotationsID, FOnSpawnTab::CreateRaw(this, &SLoadingProfilerWindow::SpawnTab_UserAnnotations)) .SetDisplayName(LOCTEXT("UserAnnotationsTabTitle", "Annotations")) .SetIcon(FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.Annotation")) .SetGroup(Group)
```

<a id="sym-973691"></a>

## UE::Insights::LoadingProfiler::SLoadingProfilerWindow::CreateDefaultTabLayout

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/Widgets/SLoadingProfilerWindow.cpp, строка 599 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<FTabManager::FLayout> UE::Insights::LoadingProfiler::SLoadingProfilerWindow::CreateDefaultTabLayout() const
```

AST · строки 599–626

```
601 Возвращает FTabManager::NewLayout("InsightsLoadingProfilerLayout_v1.3") ->AddArea ( FTabManager::NewPrimaryArea() ->SetOrientation(Orient_Horizontal) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.5f) ->SetHideTabWell(true) ->AddTab(FLoadingProfilerTabs::TimingViewID, ETabState::OpenedTab) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.35f) ->AddTab(FLoadingProfilerTabs::EventAggregationTreeViewID, ETabState::OpenedTab) ->AddTab(FLoadingProfilerTabs::ObjectTypeAggregationTreeViewID, ETabState::OpenedTab) ->AddTab(FLoadingProfilerTabs::PackageDetailsTreeViewID, ETabState::OpenedTab) ->AddTab(FLoadingProfilerTabs::ExportDetailsTreeViewID, ETabState::OpenedTab) ->AddTab(FLoadingProfilerTabs::RequestsTreeViewID, ETabState::OpenedTab) ->AddTab(FLoadingProfilerTabs::UserAnnotationsID, ETabState::OpenedTab) ->SetForegroundTab(FLoadingProfilerTabs::PackageDetailsTreeViewID) ) )
```

<a id="sym-973692"></a>

## UE::Insights::LoadingProfiler::SLoadingProfilerWindow::CreateToolbar

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/Widgets/SLoadingProfilerWindow.cpp, строка 631 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SWidget> UE::Insights::LoadingProfiler::SLoadingProfilerWindow::CreateToolbar(TSharedPtr<FExtender> Extender)
```

AST · строки 631–637

```
633 Объявляет — IUnrealInsightsModule& InsightsModule = FModuleManager::LoadModuleChecked<IUnrealInsightsModule>("TraceInsights");
634 Объявляет — const FInsightsMajorTabConfig& Config = InsightsModule.FindMajorTabConfig(FInsightsManagerTabs::LoadingProfilerTabId);
636 Возвращает SNew(SLoadingProfilerToolbar, Config).ToolbarExtender(Extender)
```

<a id="sym-973693"></a>

## UE::Insights::LoadingProfiler::SLoadingProfilerWindow::OnTimeSelectionChanged

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/Widgets/SLoadingProfilerWindow.cpp, строка 641 · function

```
void UE::Insights::LoadingProfiler::SLoadingProfilerWindow::OnTimeSelectionChanged(Timing::ETimeChangedFlags InFlags,double InStartTime,double InEndTime)
```

AST · строки 641–652

```
643 Если (InFlags != Timing::ETimeChangedFlags::Interactive)
645   Если (InStartTime < InEndTime)
647     Записывает в SelectionStartTime значение InStartTime
648     Записывает в SelectionEndTime значение InEndTime
649     Вызывает UpdateTableTreeViews()
```

<a id="sym-973694"></a>

## UE::Insights::LoadingProfiler::SLoadingProfilerWindow::SLoadingProfilerWindow

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/Widgets/SLoadingProfilerWindow.h, строка 24 · prototype

```
UE::Insights::LoadingProfiler::SLoadingProfilerWindow::SLoadingProfilerWindow()
```

[Разбор связанной реализации](symbols-0974.md#sym-973664)

Комментарий исходника

```
Default constructor.
```

<a id="sym-973695"></a>

## UE::Insights::LoadingProfiler::SLoadingProfilerWindow::~SLoadingProfilerWindow

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/Widgets/SLoadingProfilerWindow.h, строка 27 · prototype

```
UE::Insights::LoadingProfiler::SLoadingProfilerWindow::~SLoadingProfilerWindow()
```

[Разбор связанной реализации](symbols-0974.md#sym-973665)

Комментарий исходника

```
Virtual destructor.
```

<a id="sym-973696"></a>

## UE::Insights::LoadingProfiler::SLoadingProfilerWindow::SLATE_BEGIN_ARGS

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/Widgets/SLoadingProfilerWindow.h, строка 29 · function

```
UE::Insights::LoadingProfiler::SLoadingProfilerWindow::SLATE_BEGIN_ARGS(SLoadingProfilerWindow)
```

AST · строки 29–29

```
29 Пустое тело функции.
```

<a id="sym-973697"></a>

## UE::Insights::LoadingProfiler::SLoadingProfilerWindow::SLATE_END_ARGS

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/Widgets/SLoadingProfilerWindow.h, строка 30 · prototype

```
UE::Insights::LoadingProfiler::SLoadingProfilerWindow::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-973698"></a>

## UE::Insights::LoadingProfiler::SLoadingProfilerWindow::UpdateTableTreeViews

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/Widgets/SLoadingProfilerWindow.h, строка 34 · prototype

```
void UE::Insights::LoadingProfiler::SLoadingProfilerWindow::UpdateTableTreeViews()
```

[Разбор связанной реализации](symbols-0974.md#sym-973668)

<a id="sym-973699"></a>

## UE::Insights::LoadingProfiler::SLoadingProfilerWindow::UpdateEventAggregationTreeView

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/Widgets/SLoadingProfilerWindow.h, строка 35 · prototype

```
void UE::Insights::LoadingProfiler::SLoadingProfilerWindow::UpdateEventAggregationTreeView()
```

[Разбор связанной реализации](symbols-0974.md#sym-973669)

<a id="sym-973700"></a>

## UE::Insights::LoadingProfiler::SLoadingProfilerWindow::UpdateObjectTypeAggregationTreeView

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/Widgets/SLoadingProfilerWindow.h, строка 36 · prototype

```
void UE::Insights::LoadingProfiler::SLoadingProfilerWindow::UpdateObjectTypeAggregationTreeView()
```

[Разбор связанной реализации](symbols-0974.md#sym-973670)

<a id="sym-973701"></a>

## UE::Insights::LoadingProfiler::SLoadingProfilerWindow::UpdatePackageDetailsTreeView

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/Widgets/SLoadingProfilerWindow.h, строка 37 · prototype

```
void UE::Insights::LoadingProfiler::SLoadingProfilerWindow::UpdatePackageDetailsTreeView()
```

[Разбор связанной реализации](symbols-0974.md#sym-973671)

<a id="sym-973702"></a>

## UE::Insights::LoadingProfiler::SLoadingProfilerWindow::UpdateExportDetailsTreeView

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/Widgets/SLoadingProfilerWindow.h, строка 38 · prototype

```
void UE::Insights::LoadingProfiler::SLoadingProfilerWindow::UpdateExportDetailsTreeView()
```

[Разбор связанной реализации](symbols-0974.md#sym-973672)

<a id="sym-973703"></a>

## UE::Insights::LoadingProfiler::SLoadingProfilerWindow::UpdateRequestsTreeView

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/Widgets/SLoadingProfilerWindow.h, строка 39 · prototype

```
void UE::Insights::LoadingProfiler::SLoadingProfilerWindow::UpdateRequestsTreeView()
```

[Разбор связанной реализации](symbols-0974.md#sym-973673)

<a id="sym-973704"></a>

## UE::Insights::LoadingProfiler::SLoadingProfilerWindow::Construct

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/Widgets/SLoadingProfilerWindow.h, строка 42 · prototype

```
void UE::Insights::LoadingProfiler::SLoadingProfilerWindow::Construct(const FArguments & InArgs,const TSharedRef<SDockTab> & ConstructUnderMajorTab,const TSharedPtr<SWindow> & ConstructUnderWindow)
```

[Разбор связанной реализации](symbols-0974.md#sym-973688)

Комментарий исходника

```
Constructs this widget.
```

<a id="sym-973705"></a>

## UE::Insights::LoadingProfiler::SLoadingProfilerWindow::GetTimingView

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/Widgets/SLoadingProfilerWindow.h, строка 44 · function

```
TSharedPtr<TimingProfiler::STimingView> UE::Insights::LoadingProfiler::SLoadingProfilerWindow::GetTimingView() const
```

AST · строки 44–44

```
44 Возвращает TimingView
```

<a id="sym-973706"></a>

## UE::Insights::LoadingProfiler::SLoadingProfilerWindow::GetEventAggregationTreeView

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/Widgets/SLoadingProfilerWindow.h, строка 45 · function

```
TSharedPtr<SUntypedTableTreeView> UE::Insights::LoadingProfiler::SLoadingProfilerWindow::GetEventAggregationTreeView() const
```

AST · строки 45–45

```
45 Возвращает EventAggregationTreeView
```

<a id="sym-973707"></a>

## UE::Insights::LoadingProfiler::SLoadingProfilerWindow::GetObjectTypeAggregationTreeView

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/Widgets/SLoadingProfilerWindow.h, строка 46 · function

```
TSharedPtr<SUntypedTableTreeView> UE::Insights::LoadingProfiler::SLoadingProfilerWindow::GetObjectTypeAggregationTreeView() const
```

AST · строки 46–46

```
46 Возвращает ObjectTypeAggregationTreeView
```

<a id="sym-973708"></a>

## UE::Insights::LoadingProfiler::SLoadingProfilerWindow::GetPackageDetailsTreeView

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/Widgets/SLoadingProfilerWindow.h, строка 47 · function

```
TSharedPtr<SUntypedTableTreeView> UE::Insights::LoadingProfiler::SLoadingProfilerWindow::GetPackageDetailsTreeView() const
```

AST · строки 47–47

```
47 Возвращает PackageDetailsTreeView
```

<a id="sym-973709"></a>

## UE::Insights::LoadingProfiler::SLoadingProfilerWindow::GetExportDetailsTreeView

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/Widgets/SLoadingProfilerWindow.h, строка 48 · function

```
TSharedPtr<SUntypedTableTreeView> UE::Insights::LoadingProfiler::SLoadingProfilerWindow::GetExportDetailsTreeView() const
```

AST · строки 48–48

```
48 Возвращает ExportDetailsTreeView
```

<a id="sym-973710"></a>

## UE::Insights::LoadingProfiler::SLoadingProfilerWindow::GetRequestsTreeView

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/Widgets/SLoadingProfilerWindow.h, строка 49 · function

```
TSharedPtr<SUntypedTableTreeView> UE::Insights::LoadingProfiler::SLoadingProfilerWindow::GetRequestsTreeView() const
```

AST · строки 49–49

```
49 Возвращает RequestsTreeView
```

<a id="sym-973711"></a>

## UE::Insights::LoadingProfiler::SLoadingProfilerWindow::GetAnalyticsEventName

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/Widgets/SLoadingProfilerWindow.h, строка 52 · prototype

```
const TCHAR * UE::Insights::LoadingProfiler::SLoadingProfilerWindow::GetAnalyticsEventName() const
```

[Разбор связанной реализации](symbols-0974.md#sym-973666)

<a id="sym-973712"></a>

## UE::Insights::LoadingProfiler::SLoadingProfilerWindow::CreateWorkspaceMenuGroup

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/Widgets/SLoadingProfilerWindow.h, строка 53 · prototype

```
TSharedRef<FWorkspaceItem> UE::Insights::LoadingProfiler::SLoadingProfilerWindow::CreateWorkspaceMenuGroup()
```

[Разбор связанной реализации](symbols-0974.md#sym-973689)

<a id="sym-973713"></a>

## UE::Insights::LoadingProfiler::SLoadingProfilerWindow::RegisterTabSpawners

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/Widgets/SLoadingProfilerWindow.h, строка 54 · prototype

```
void UE::Insights::LoadingProfiler::SLoadingProfilerWindow::RegisterTabSpawners()
```

[Разбор связанной реализации](symbols-0974.md#sym-973690)

<a id="sym-973714"></a>

## UE::Insights::LoadingProfiler::SLoadingProfilerWindow::CreateDefaultTabLayout

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/Widgets/SLoadingProfilerWindow.h, строка 55 · prototype

```
TSharedRef<FTabManager::FLayout> UE::Insights::LoadingProfiler::SLoadingProfilerWindow::CreateDefaultTabLayout() const
```

Реализация для этой записи пока не установлена.

<a id="sym-973715"></a>

## UE::Insights::LoadingProfiler::SLoadingProfilerWindow::CreateToolbar

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/Widgets/SLoadingProfilerWindow.h, строка 56 · prototype

```
TSharedRef<SWidget> UE::Insights::LoadingProfiler::SLoadingProfilerWindow::CreateToolbar(TSharedPtr<FExtender> Extender)
```

Реализация для этой записи пока не установлена.

<a id="sym-973716"></a>

## UE::Insights::LoadingProfiler::SLoadingProfilerWindow::SpawnTab_TimingView

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/Widgets/SLoadingProfilerWindow.h, строка 59 · prototype

```
TSharedRef<SDockTab> UE::Insights::LoadingProfiler::SLoadingProfilerWindow::SpawnTab_TimingView(const FSpawnTabArgs & Args)
```

Реализация для этой записи пока не установлена.

<a id="sym-973717"></a>

## UE::Insights::LoadingProfiler::SLoadingProfilerWindow::OnTimingViewTabClosed

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/Widgets/SLoadingProfilerWindow.h, строка 60 · prototype

```
void UE::Insights::LoadingProfiler::SLoadingProfilerWindow::OnTimingViewTabClosed(TSharedRef<SDockTab> TabBeingClosed)
```

Реализация для этой записи пока не установлена.

<a id="sym-973718"></a>

## UE::Insights::LoadingProfiler::SLoadingProfilerWindow::SpawnTab_EventAggregationTreeView

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/Widgets/SLoadingProfilerWindow.h, строка 62 · prototype

```
TSharedRef<SDockTab> UE::Insights::LoadingProfiler::SLoadingProfilerWindow::SpawnTab_EventAggregationTreeView(const FSpawnTabArgs & Args)
```

Реализация для этой записи пока не установлена.

<a id="sym-973719"></a>

## UE::Insights::LoadingProfiler::SLoadingProfilerWindow::OnEventAggregationTreeViewTabClosed

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/Widgets/SLoadingProfilerWindow.h, строка 63 · prototype

```
void UE::Insights::LoadingProfiler::SLoadingProfilerWindow::OnEventAggregationTreeViewTabClosed(TSharedRef<SDockTab> TabBeingClosed)
```

Реализация для этой записи пока не установлена.

<a id="sym-973720"></a>

## UE::Insights::LoadingProfiler::SLoadingProfilerWindow::SpawnTab_ObjectTypeAggregationTreeView

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/Widgets/SLoadingProfilerWindow.h, строка 65 · prototype

```
TSharedRef<SDockTab> UE::Insights::LoadingProfiler::SLoadingProfilerWindow::SpawnTab_ObjectTypeAggregationTreeView(const FSpawnTabArgs & Args)
```

Реализация для этой записи пока не установлена.

<a id="sym-973721"></a>

## UE::Insights::LoadingProfiler::SLoadingProfilerWindow::OnObjectTypeAggregationTreeViewTabClosed

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/Widgets/SLoadingProfilerWindow.h, строка 66 · prototype

```
void UE::Insights::LoadingProfiler::SLoadingProfilerWindow::OnObjectTypeAggregationTreeViewTabClosed(TSharedRef<SDockTab> TabBeingClosed)
```

Реализация для этой записи пока не установлена.

<a id="sym-973722"></a>

## UE::Insights::LoadingProfiler::SLoadingProfilerWindow::SpawnTab_PackageDetailsTreeView

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/Widgets/SLoadingProfilerWindow.h, строка 68 · prototype

```
TSharedRef<SDockTab> UE::Insights::LoadingProfiler::SLoadingProfilerWindow::SpawnTab_PackageDetailsTreeView(const FSpawnTabArgs & Args)
```

Реализация для этой записи пока не установлена.

<a id="sym-973723"></a>

## UE::Insights::LoadingProfiler::SLoadingProfilerWindow::OnPackageDetailsTreeViewTabClosed

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/Widgets/SLoadingProfilerWindow.h, строка 69 · prototype

```
void UE::Insights::LoadingProfiler::SLoadingProfilerWindow::OnPackageDetailsTreeViewTabClosed(TSharedRef<SDockTab> TabBeingClosed)
```

Реализация для этой записи пока не установлена.

<a id="sym-973724"></a>

## UE::Insights::LoadingProfiler::SLoadingProfilerWindow::SpawnTab_ExportDetailsTreeView

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/Widgets/SLoadingProfilerWindow.h, строка 71 · prototype

```
TSharedRef<SDockTab> UE::Insights::LoadingProfiler::SLoadingProfilerWindow::SpawnTab_ExportDetailsTreeView(const FSpawnTabArgs & Args)
```

Реализация для этой записи пока не установлена.

<a id="sym-973725"></a>

## UE::Insights::LoadingProfiler::SLoadingProfilerWindow::OnExportDetailsTreeViewTabClosed

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/Widgets/SLoadingProfilerWindow.h, строка 72 · prototype

```
void UE::Insights::LoadingProfiler::SLoadingProfilerWindow::OnExportDetailsTreeViewTabClosed(TSharedRef<SDockTab> TabBeingClosed)
```

Реализация для этой записи пока не установлена.

<a id="sym-973726"></a>

## UE::Insights::LoadingProfiler::SLoadingProfilerWindow::SpawnTab_RequestsTreeView

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/Widgets/SLoadingProfilerWindow.h, строка 74 · prototype

```
TSharedRef<SDockTab> UE::Insights::LoadingProfiler::SLoadingProfilerWindow::SpawnTab_RequestsTreeView(const FSpawnTabArgs & Args)
```

Реализация для этой записи пока не установлена.

<a id="sym-973727"></a>

## UE::Insights::LoadingProfiler::SLoadingProfilerWindow::OnRequestsTreeViewTabClosed

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/Widgets/SLoadingProfilerWindow.h, строка 75 · prototype

```
void UE::Insights::LoadingProfiler::SLoadingProfilerWindow::OnRequestsTreeViewTabClosed(TSharedRef<SDockTab> TabBeingClosed)
```

Реализация для этой записи пока не установлена.

<a id="sym-973728"></a>

## UE::Insights::LoadingProfiler::SLoadingProfilerWindow::SpawnTab_UserAnnotations

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/Widgets/SLoadingProfilerWindow.h, строка 77 · prototype

```
TSharedRef<SDockTab> UE::Insights::LoadingProfiler::SLoadingProfilerWindow::SpawnTab_UserAnnotations(const FSpawnTabArgs & Args)
```

Реализация для этой записи пока не установлена.

<a id="sym-973729"></a>

## UE::Insights::LoadingProfiler::SLoadingProfilerWindow::OnUserAnnotationsTabClosed

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/Widgets/SLoadingProfilerWindow.h, строка 78 · prototype

```
void UE::Insights::LoadingProfiler::SLoadingProfilerWindow::OnUserAnnotationsTabClosed(TSharedRef<SDockTab> TabBeingClosed)
```

Реализация для этой записи пока не установлена.

<a id="sym-973730"></a>

## UE::Insights::LoadingProfiler::SLoadingProfilerWindow::OnTimeSelectionChanged

Source/Developer/TraceInsights/Private/Insights/LoadingProfiler/Widgets/SLoadingProfilerWindow.h, строка 80 · prototype

```
void UE::Insights::LoadingProfiler::SLoadingProfilerWindow::OnTimeSelectionChanged(Timing::ETimeChangedFlags InFlags,double InStartTime,double InEndTime)
```

[Разбор связанной реализации](symbols-0974.md#sym-973693)

<a id="sym-973731"></a>

## UE::Insights::FSymbolSearchPathsHelper::GetLocalizedSymbolSearchPathsText

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Common/SymbolSearchPathsHelper.h, строка 24 · function

```
FText UE::Insights::FSymbolSearchPathsHelper::GetLocalizedSymbolSearchPathsText(const TraceServices::IModuleProvider * ModuleProvider)
```

AST · строки 24–34

```
26 Объявляет — TStringBuilder<2048> PathsListStr;
27 Вызывает ModuleProvider->EnumerateSymbolSearchPaths([&](FStringView Path) { PathsListStr << TEXT("\n \u2022 ") << Path;})
28 Если (PathsListStr.Len())
30   Возвращает FText::Format(LOCTEXT("SymbolResolutionPaths", "Symbol search paths (in order of precedence): {0}"), FText::FromStringView(PathsListStr))
33 Возвращает LOCTEXT("SymbolResolutionNoPaths", "No symbol paths has been setup.\nUse configuration file, UE_INSIGHTS_SYMBOL_PATH environment variable or manually select a file or directory from the Modules view.")
```

<a id="sym-973732"></a>

## UE::Insights::FSymbolSearchPathsHelper::GetLocalizedSymbolSearchPathsText::__anon510992c80102

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Common/SymbolSearchPathsHelper.h, строка 27 · function

```
UE::Insights::FSymbolSearchPathsHelper::GetLocalizedSymbolSearchPathsText::__anon510992c80102(FStringView Path)
```

Лямбда AST · строки 27–27

```
27 Захват лямбды — [&]
27 Операция — PathsListStr << TEXT("\n \u2022 ") << Path
```

<a id="sym-973733"></a>

## UE::Insights::MemoryProfiler::DEFINE_LOG_CATEGORY

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/MemoryExportCommandParser.cpp, строка 12 · prototype

```
UE::Insights::MemoryProfiler::DEFINE_LOG_CATEGORY(LogMemoryCommandParser)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-973734"></a>

## UE::Insights::MemoryProfiler::FMemoryExportCommandParser::FMemoryExportCommandParser

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/MemoryExportCommandParser.cpp, строка 16 · function

```
UE::Insights::MemoryProfiler::FMemoryExportCommandParser::FMemoryExportCommandParser()
```

AST · строки 16–19

```
16 Инициализирует — : TimeA(-1.0), TimeB(-1.0), TimeC(-1.0), TimeD(-1.0), MaxResults(0)
18 Пустое тело функции.
```

<a id="sym-973735"></a>

## UE::Insights::MemoryProfiler::ParseTimeParameter

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/MemoryExportCommandParser.cpp, строка 23 · function

```
bool UE::Insights::MemoryProfiler::ParseTimeParameter(double & OutTime,const FString & Value,const TCHAR * TimeName)
```

AST · строки 23–37

```
25 Если (!Value.IsNumeric())
27   Вызывает UE_LOGF(LogMemoryCommandParser, Error, "Time%ls value (%ls) is not a valid number.", TimeName, *Value)
28   Возвращает false
30 Записывает в OutTime значение FCString::Atod(*Value)
31 Если (OutTime < 0.0)
33   Вызывает UE_LOGF(LogMemoryCommandParser, Error, "Cannot pass a negative value (%.2f) for Time%ls.", OutTime, TimeName)
34   Возвращает false
36 Возвращает true
```

<a id="sym-973736"></a>

## UE::Insights::MemoryProfiler::FMemoryExportCommandParser::ParseParameters

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/MemoryExportCommandParser.cpp, строка 41 · function

```
bool UE::Insights::MemoryProfiler::FMemoryExportCommandParser::ParseParameters(const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 41–192

```
43 Вызывает UE_LOGF(LogMemoryCommandParser, Log, "Validating parameters necessary to execute chosen rule...")
44 Объявляет — const bool UseEscape = true;
45 Цикл с условием — while (Cmd && Cmd[0] != TEXT('\0'))
47   Объявляет — FString Token;
48   Если (FParse::Token(Cmd, Token, UseEscape))
50     Вызывает UE_LOGF(LogMemoryCommandParser, Log, "Reading Parameter %ls", *Token)
52     Объявляет — static constexpr TCHAR RuleToken[] = TEXT("-Rule=");
53     Объявляет — static constexpr TCHAR OutputToken[] = TEXT("-Output=");
54     Объявляет — static constexpr TCHAR BookmarkAToken[] = TEXT("-BookmarkA=");
55     Объявляет — static constexpr TCHAR BookmarkBToken[] = TEXT("-BookmarkB=");
56     Объявляет — static constexpr TCHAR BookmarkCToken[] = TEXT("-BookmarkC=");
57     Объявляет — static constexpr TCHAR BookmarkDToken[] = TEXT("-BookmarkD=");
58     Объявляет — static constexpr TCHAR TimeAToken[] = TEXT("-TimeA=");
59     Объявляет — static constexpr TCHAR TimeBToken[] = TEXT("-TimeB=");
60     Объявляет — static constexpr TCHAR TimeCToken[] = TEXT("-TimeC=");
61     Объявляет — static constexpr TCHAR TimeDToken[] = TEXT("-TimeD=");
62     Объявляет — static constexpr TCHAR MaxResultsToken[] = TEXT("-MaxResults=");
63     Объявляет — static constexpr TCHAR ColumnsToken[] = TEXT("-Columns=");
65     Если (Token.StartsWith(RuleToken))
67       Вызывает Token.RightChopInline(UE_ARRAY_COUNT(RuleToken) - 1)
68       Вызывает Token.TrimQuotesInline()
69       Если (Token.IsEmpty())
71         Вызывает UE_LOGF(LogMemoryCommandParser, Error, "Exporter stopped because no Rule was provided! Please, specify one. Ex: -Rule=AaBCf")
72         Возвращает false
74       Объявляет — TOptional<EQueryRule> OptRule = GetRule(Token);
75       Если (!OptRule.IsSet())
77         Вызывает UE_LOGF(LogMemoryCommandParser, Error, "Exporter stopped because Rule (%ls) is not valid!", *Token)
78         Вызывает UE_LOGF(LogMemoryCommandParser, Error, "Available rules: %ls", *GetAllRulesString())
79         Возвращает false
81       Записывает в RuleName значение Token
82       Записывает в RuleEnum значение OptRule.GetValue()
84     Иначе
84       Если (Token.StartsWith(OutputToken))
86         Вызывает Token.RightChopInline(UE_ARRAY_COUNT(OutputToken) - 1)
87         Вызывает Token.TrimQuotesInline()
88         Записывает в OutputPath значение Token
90       Иначе
90         Если (Token.StartsWith(BookmarkAToken))
92           Вызывает Token.RightChopInline(UE_ARRAY_COUNT(BookmarkAToken) - 1)
93           Вызывает Token.TrimQuotesInline()
94           Записывает в BookmarkA значение Token
96         Иначе
96           Если (Token.StartsWith(BookmarkBToken))
98             Вызывает Token.RightChopInline(UE_ARRAY_COUNT(BookmarkBToken) - 1)
99             Вызывает Token.TrimQuotesInline()
100             Записывает в BookmarkB значение Token
102           Иначе
102             Если (Token.StartsWith(BookmarkCToken))
104               Вызывает Token.RightChopInline(UE_ARRAY_COUNT(BookmarkCToken) - 1)
105               Вызывает Token.TrimQuotesInline()
106               Записывает в BookmarkC значение Token
108             Иначе
108               Если (Token.StartsWith(BookmarkDToken))
110                 Вызывает Token.RightChopInline(UE_ARRAY_COUNT(BookmarkDToken) - 1)
111                 Вызывает Token.TrimQuotesInline()
112                 Записывает в BookmarkD значение Token
114               Иначе
114                 Если (Token.StartsWith(TimeAToken))
116                   Вызывает Token.RightChopInline(UE_ARRAY_COUNT(TimeAToken) - 1)
117                   Если (Token.IsEmpty())
119                     Переходит к следующей итерации — continue;
121                   Если (!ParseTimeParameter(TimeA, Token, TEXT("A")))
123                     Возвращает false
126                 Иначе
126                   Если (Token.StartsWith(TimeBToken))
128                     Вызывает Token.RightChopInline(UE_ARRAY_COUNT(TimeBToken) - 1)
129                     Если (Token.IsEmpty())
131                       Переходит к следующей итерации — continue;
133                     Если (!ParseTimeParameter(TimeB, Token, TEXT("B")))
135                       Возвращает false
138                   Иначе
138                     Если (Token.StartsWith(TimeCToken))
140                       Вызывает Token.RightChopInline(UE_ARRAY_COUNT(TimeCToken) - 1)
141                       Если (Token.IsEmpty())
143                         Переходит к следующей итерации — continue;
145                       Если (!ParseTimeParameter(TimeC, Token, TEXT("C")))
147                         Возвращает false
150                     Иначе
150                       Если (Token.StartsWith(TimeDToken))
152                         Вызывает Token.RightChopInline(UE_ARRAY_COUNT(TimeDToken) - 1)
153                         Если (Token.IsEmpty())
155                           Переходит к следующей итерации — continue;
157                         Если (!ParseTimeParameter(TimeD, Token, TEXT("D")))
159                           Возвращает false
162                       Иначе
162                         Если (Token.StartsWith(MaxResultsToken))
164                           Вызывает Token.RightChopInline(UE_ARRAY_COUNT(MaxResultsToken) - 1)
168                           Записывает в MaxResults значение FCString::Atoi(*Token)
169                           Если (MaxResults < 0)
171                             Вызывает UE_LOGF(LogMemoryCommandParser, Error, "Cannot pass a negative value (%d) for MaxResults!", MaxResults)
172                             Возвращает false
175                         Иначе
175                           Если (Token.StartsWith(ColumnsToken))
177                             Вызывает Token.RightChopInline(UE_ARRAY_COUNT(ColumnsToken) - 1)
178                             Записывает в Columns значение Token
180                           Иначе
182                             Вызывает UE_LOGF(LogMemoryCommandParser, Warning, "Skipped unknown parameter: %ls", *Token)
185   Иначе
187     Вызывает UE_LOGF(LogMemoryCommandParser, Error, "Failed parsing command parameters at: %ls", Cmd)
188     Возвращает false
191 Возвращает true
```

<a id="sym-973737"></a>

## UE::Insights::MemoryProfiler::FMemoryExportCommandParser::ValidateParameters

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/MemoryExportCommandParser.cpp, строка 196 · function

```
bool UE::Insights::MemoryProfiler::FMemoryExportCommandParser::ValidateParameters(const FMemoryExporter & Exporter)
```

AST · строки 196–230

```
198 Если (RuleName.IsEmpty())
200   Вызывает UE_LOGF(LogMemoryCommandParser, Error, "Rule must be specified. Ex: -Rule=AaBCf")
201   Возвращает false
205 Если (OutputPath.IsEmpty())
207   Вызывает UE_LOGF(LogMemoryCommandParser, Error, "Missing required parameter: -Output=\"path/to/file.csv\"")
208   Возвращает false
212 Если (!ValidateTimeParameters(RuleEnum, 1, BookmarkA, TimeA, TEXT("A"), Exporter))
214   Возвращает false
216 Если (!ValidateTimeParameters(RuleEnum, 2, BookmarkB, TimeB, TEXT("B"), Exporter))
218   Возвращает false
220 Если (!ValidateTimeParameters(RuleEnum, 3, BookmarkC, TimeC, TEXT("C"), Exporter))
222   Возвращает false
224 Если (!ValidateTimeParameters(RuleEnum, 4, BookmarkD, TimeD, TEXT("D"), Exporter))
226   Возвращает false
229 Возвращает true
```

<a id="sym-973738"></a>

## UE::Insights::MemoryProfiler::FMemoryExportCommandParser::GetNumTimeMarkers

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/MemoryExportCommandParser.cpp, строка 234 · function

```
uint32 UE::Insights::MemoryProfiler::FMemoryExportCommandParser::GetNumTimeMarkers(EQueryRule Rule)
```

AST · строки 234–265

```
236 Выбор ветви — switch (Rule)
238   Ветка EQueryRule::aAf
239   Ветка EQueryRule::afA
240   Ветка EQueryRule::Aaf
241     Возвращает 1
243   Ветка EQueryRule::aAfB
244   Ветка EQueryRule::AaBf
245   Ветка EQueryRule::aAfaBf
246   Ветка EQueryRule::AfB
247   Ветка EQueryRule::AaB
248   Ветка EQueryRule::AafB
249   Ветка EQueryRule::aABf
250   Ветка EQueryRule::AoB
251   Ветка EQueryRule::AiB
252     Возвращает 2
254   Ветка EQueryRule::AaBCf
255   Ветка EQueryRule::AaBfC
256   Ветка EQueryRule::aABfC
257     Возвращает 3
259   Ветка EQueryRule::AaBCfD
260     Возвращает 4
262   Ветка default
263     Возвращает 0
```

<a id="sym-973739"></a>

## UE::Insights::MemoryProfiler::FMemoryExportCommandParser::ValidateTimeParameters

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/MemoryExportCommandParser.cpp, строка 269 · function

```
bool UE::Insights::MemoryProfiler::FMemoryExportCommandParser::ValidateTimeParameters(EQueryRule Rule,uint32 TimeMarkerId,const FString & BookmarkX,double & TimeX,const TCHAR * TimeName,const FMemoryExporter & Exporter)
```

AST · строки 269–303

```
277 Объявляет — const uint32 NumTimeMarkers = GetNumTimeMarkers(Rule);
279 Если (TimeMarkerId <= NumTimeMarkers)
281   Если (BookmarkX.IsEmpty() && TimeX < 0.0)
283     Вызывает UE_LOGF(LogMemoryCommandParser, Error, "Time%ls must be specified using either -Bookmark%ls=\"<a bookmark name>\" or -Time%ls=<a real positive number in seconds> parameters!", TimeName, TimeName, TimeName)
286     Возвращает false
288   Если (!BookmarkX.IsEmpty() && TimeX >= 0.0)
290     Вызывает UE_LOGF(LogMemoryCommandParser, Error, "Cannot specify both -Bookmark%ls= and -Time%ls= parameters! Choose one.", TimeName, TimeName)
292     Возвращает false
295   Если (!BookmarkX.IsEmpty() && !Exporter.FindBookmarkByName(BookmarkX, TimeX))
297     Вызывает UE_LOGF(LogMemoryCommandParser, Error, "Bookmark '%ls' not found! Please re-run trace with valid bookmark name.", *BookmarkX)
298     Возвращает false
302 Возвращает true
```

<a id="sym-973740"></a>

## UE::Insights::MemoryProfiler::FMemoryExportCommandParser::QueryRuleMap

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/MemoryExportCommandParser.cpp, строка 307 · function

```
const FMemoryExportCommandParser::FStringToQueryRuleMap & UE::Insights::MemoryProfiler::FMemoryExportCommandParser::QueryRuleMap()
```

Границы Ctags · строки 307–329

```
309 Объявляет — static const FStringToQueryRuleMap Map = { { TEXT("aAf"), EQueryRule::aAf }, { TEXT("afA"), EQueryRule::afA }, { TEXT("Aaf"), EQueryRule::Aaf }, { TEXT("aAfB"), EQueryRule::aAfB }, { TEXT("AaBf"), EQueryRule::AaBf }, { TEXT("aAfaBf"), EQueryRule::aAfaBf }, { TEXT("AfB"), EQueryRule::AfB }, { TEXT("AaB"), EQueryRule::AaB }, { TEXT("AafB"), EQueryRule::AafB }, { TEXT("aABf"), EQueryRule::aABf }, { TEXT("AaBCf"), EQueryRule::AaBCf }, { TEXT("AaBfC"), EQueryRule::AaBfC }, { TEXT("aABfC"), EQueryRule::aABfC }, { TEXT("AaBCfD"), EQueryRule::AaBCfD }, { TEXT("AoB"), EQueryRule::AoB }, { TEXT("AiB"), EQueryRule::AiB } };
328 Возвращает Map
```

<a id="sym-973741"></a>

## UE::Insights::MemoryProfiler::FMemoryExportCommandParser::GetRule

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/MemoryExportCommandParser.cpp, строка 333 · function

```
TOptional<FMemoryExportCommandParser::EQueryRule> UE::Insights::MemoryProfiler::FMemoryExportCommandParser::GetRule(const FString & InRuleName)
```

AST · строки 333–337

```
335 Объявляет — const EQueryRule* FoundRule = QueryRuleMap().Find(InRuleName);
336 Возвращает (FoundRule) ? *FoundRule : TOptional<EQueryRule>()
```

<a id="sym-973742"></a>

## UE::Insights::MemoryProfiler::FMemoryExportCommandParser::GetAllRulesString

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/MemoryExportCommandParser.cpp, строка 341 · function

```
FString UE::Insights::MemoryProfiler::FMemoryExportCommandParser::GetAllRulesString()
```

AST · строки 341–358

```
343 Объявляет — TStringBuilder<1024> AllRules;
344 Объявляет — bool bShouldAddComma = false;
345 Перебор — for (const auto& KV : QueryRuleMap())
347   Если (bShouldAddComma)
349     Вызывает AllRules.Append(TEXT(", "))
351   Иначе
353     Записывает в bShouldAddComma значение true
355   Вызывает AllRules.Append(KV.Key)
357 Возвращает FString(AllRules.ToString())
```

<a id="sym-973743"></a>

## UE::Insights::MemoryProfiler::DECLARE_LOG_CATEGORY_EXTERN

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/MemoryExportCommandParser.h, строка 19 · prototype

```
UE::Insights::MemoryProfiler::DECLARE_LOG_CATEGORY_EXTERN(LogMemoryCommandParser,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-973744"></a>

## UE::Insights::MemoryProfiler::FMemoryExportCommandParser::FMemoryExportCommandParser

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/MemoryExportCommandParser.h, строка 27 · prototype

```
UE::Insights::MemoryProfiler::FMemoryExportCommandParser::FMemoryExportCommandParser()
```

[Разбор связанной реализации](symbols-0974.md#sym-973734)

<a id="sym-973745"></a>

## UE::Insights::MemoryProfiler::FMemoryExportCommandParser::~FMemoryExportCommandParser

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/MemoryExportCommandParser.h, строка 28 · function

```
UE::Insights::MemoryProfiler::FMemoryExportCommandParser::~FMemoryExportCommandParser()
```

AST · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-973746"></a>

## UE::Insights::MemoryProfiler::FMemoryExportCommandParser::ParseParameters

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/MemoryExportCommandParser.h, строка 30 · prototype

```
bool UE::Insights::MemoryProfiler::FMemoryExportCommandParser::ParseParameters(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-0974.md#sym-973736)

<a id="sym-973747"></a>

## UE::Insights::MemoryProfiler::FMemoryExportCommandParser::ValidateParameters

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/MemoryExportCommandParser.h, строка 31 · prototype

```
bool UE::Insights::MemoryProfiler::FMemoryExportCommandParser::ValidateParameters(const FMemoryExporter & Exporter)
```

[Разбор связанной реализации](symbols-0974.md#sym-973737)

<a id="sym-973748"></a>

## UE::Insights::MemoryProfiler::FMemoryExportCommandParser::GetRuleName

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/MemoryExportCommandParser.h, строка 34 · function

```
const FString & UE::Insights::MemoryProfiler::FMemoryExportCommandParser::GetRuleName() const
```

Границы Ctags · строки 34–34

```
34 Возвращает RuleName
```

<a id="sym-973749"></a>

## UE::Insights::MemoryProfiler::FMemoryExportCommandParser::GetRuleNumTimeMarkers

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/MemoryExportCommandParser.h, строка 35 · function

```
uint32 UE::Insights::MemoryProfiler::FMemoryExportCommandParser::GetRuleNumTimeMarkers() const
```

Возвращает результат GetNumTimeMarkers с аргументами RuleEnum. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–35

```
35 Возвращает GetNumTimeMarkers(RuleEnum)
```

<a id="sym-973750"></a>

## UE::Insights::MemoryProfiler::FMemoryExportCommandParser::GetRuleEnum

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/MemoryExportCommandParser.h, строка 36 · function

```
const EQueryRule UE::Insights::MemoryProfiler::FMemoryExportCommandParser::GetRuleEnum() const
```

AST · строки 36–36

```
36 Возвращает RuleEnum
```

<a id="sym-973751"></a>

## UE::Insights::MemoryProfiler::FMemoryExportCommandParser::GetOutputPathName

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/MemoryExportCommandParser.h, строка 37 · function

```
const FString & UE::Insights::MemoryProfiler::FMemoryExportCommandParser::GetOutputPathName() const
```

Границы Ctags · строки 37–37

```
37 Возвращает OutputPath
```

<a id="sym-973752"></a>

## UE::Insights::MemoryProfiler::FMemoryExportCommandParser::GetBookmarkA

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/MemoryExportCommandParser.h, строка 38 · function

```
const FString & UE::Insights::MemoryProfiler::FMemoryExportCommandParser::GetBookmarkA() const
```

Границы Ctags · строки 38–38

```
38 Возвращает BookmarkA
```

<a id="sym-973753"></a>

## UE::Insights::MemoryProfiler::FMemoryExportCommandParser::GetBookmarkB

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/MemoryExportCommandParser.h, строка 39 · function

```
const FString & UE::Insights::MemoryProfiler::FMemoryExportCommandParser::GetBookmarkB() const
```

Границы Ctags · строки 39–39

```
39 Возвращает BookmarkB
```

<a id="sym-973754"></a>

## UE::Insights::MemoryProfiler::FMemoryExportCommandParser::GetBookmarkC

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/MemoryExportCommandParser.h, строка 40 · function

```
const FString & UE::Insights::MemoryProfiler::FMemoryExportCommandParser::GetBookmarkC() const
```

Границы Ctags · строки 40–40

```
40 Возвращает BookmarkC
```

<a id="sym-973755"></a>

## UE::Insights::MemoryProfiler::FMemoryExportCommandParser::GetBookmarkD

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/MemoryExportCommandParser.h, строка 41 · function

```
const FString & UE::Insights::MemoryProfiler::FMemoryExportCommandParser::GetBookmarkD() const
```

Границы Ctags · строки 41–41

```
41 Возвращает BookmarkD
```

<a id="sym-973756"></a>

## UE::Insights::MemoryProfiler::FMemoryExportCommandParser::GetTimeA

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/MemoryExportCommandParser.h, строка 42 · function

```
double UE::Insights::MemoryProfiler::FMemoryExportCommandParser::GetTimeA() const
```

AST · строки 42–42

```
42 Возвращает TimeA
```

<a id="sym-973757"></a>

## UE::Insights::MemoryProfiler::FMemoryExportCommandParser::GetTimeB

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/MemoryExportCommandParser.h, строка 43 · function

```
double UE::Insights::MemoryProfiler::FMemoryExportCommandParser::GetTimeB() const
```

AST · строки 43–43

```
43 Возвращает TimeB
```

<a id="sym-973758"></a>

## UE::Insights::MemoryProfiler::FMemoryExportCommandParser::GetTimeC

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/MemoryExportCommandParser.h, строка 44 · function

```
double UE::Insights::MemoryProfiler::FMemoryExportCommandParser::GetTimeC() const
```

AST · строки 44–44

```
44 Возвращает TimeC
```

<a id="sym-973759"></a>

## UE::Insights::MemoryProfiler::FMemoryExportCommandParser::GetTimeD

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/MemoryExportCommandParser.h, строка 45 · function

```
double UE::Insights::MemoryProfiler::FMemoryExportCommandParser::GetTimeD() const
```

AST · строки 45–45

```
45 Возвращает TimeD
```

<a id="sym-973760"></a>

## UE::Insights::MemoryProfiler::FMemoryExportCommandParser::GetMaxResults

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/MemoryExportCommandParser.h, строка 46 · function

```
int32 UE::Insights::MemoryProfiler::FMemoryExportCommandParser::GetMaxResults() const
```

AST · строки 46–46

```
46 Возвращает MaxResults
```

<a id="sym-973761"></a>

## UE::Insights::MemoryProfiler::FMemoryExportCommandParser::GetColumns

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/MemoryExportCommandParser.h, строка 47 · function

```
const FString & UE::Insights::MemoryProfiler::FMemoryExportCommandParser::GetColumns() const
```

Границы Ctags · строки 47–47

```
47 Возвращает Columns
```

<a id="sym-973762"></a>

## UE::Insights::MemoryProfiler::FMemoryExportCommandParser::ValidateTimeParameters

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/MemoryExportCommandParser.h, строка 50 · prototype

```
bool UE::Insights::MemoryProfiler::FMemoryExportCommandParser::ValidateTimeParameters(EQueryRule Rule,uint32 TimeMarkerId,const FString & Bookmark,double & Time,const TCHAR * TimeName,const FMemoryExporter & Exporter)
```

[Разбор связанной реализации](symbols-0974.md#sym-973739)

<a id="sym-973763"></a>

## UE::Insights::MemoryProfiler::FMemoryExportCommandParser::GetNumTimeMarkers

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/MemoryExportCommandParser.h, строка 58 · prototype

```
uint32 UE::Insights::MemoryProfiler::FMemoryExportCommandParser::GetNumTimeMarkers(EQueryRule Rule)
```

[Разбор связанной реализации](symbols-0974.md#sym-973738)

<a id="sym-973764"></a>

## UE::Insights::MemoryProfiler::FMemoryExportCommandParser::FCaseSensitiveStringMapFuncs::GetSetKey

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/MemoryExportCommandParser.h, строка 63 · function

```
const FString & UE::Insights::MemoryProfiler::FMemoryExportCommandParser::FCaseSensitiveStringMapFuncs::GetSetKey(const TPair<FString,ValueType> & Element)
```

Границы Ctags · строки 63–66

```
65 Возвращает Element.Key
```

<a id="sym-973765"></a>

## UE::Insights::MemoryProfiler::FMemoryExportCommandParser::FCaseSensitiveStringMapFuncs::Matches

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/MemoryExportCommandParser.h, строка 67 · function

```
bool UE::Insights::MemoryProfiler::FMemoryExportCommandParser::FCaseSensitiveStringMapFuncs::Matches(const FString & A,const FString & B)
```

Возвращает результат A.Equals с аргументами B, ESearchCase::CaseSensitive. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–70

```
69 Возвращает A.Equals(B, ESearchCase::CaseSensitive)
```

<a id="sym-973766"></a>

## UE::Insights::MemoryProfiler::FMemoryExportCommandParser::FCaseSensitiveStringMapFuncs::GetKeyHash

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/MemoryExportCommandParser.h, строка 71 · function

```
uint32 UE::Insights::MemoryProfiler::FMemoryExportCommandParser::FCaseSensitiveStringMapFuncs::GetKeyHash(const FString & Key)
```

AST · строки 71–74

```
73 Возвращает UE::HashStringFNV1a32(MakeStringView(Key))
```

<a id="sym-973767"></a>

## UE::Insights::MemoryProfiler::FMemoryExportCommandParser::QueryRuleMap

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/MemoryExportCommandParser.h, строка 79 · prototype

```
const FStringToQueryRuleMap & UE::Insights::MemoryProfiler::FMemoryExportCommandParser::QueryRuleMap()
```

Реализация для этой записи пока не установлена.

<a id="sym-973768"></a>

## UE::Insights::MemoryProfiler::FMemoryExportCommandParser::GetRule

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/MemoryExportCommandParser.h, строка 80 · prototype

```
TOptional<EQueryRule> UE::Insights::MemoryProfiler::FMemoryExportCommandParser::GetRule(const FString & InRuleName)
```

Реализация для этой записи пока не установлена.

<a id="sym-973769"></a>

## UE::Insights::MemoryProfiler::FMemoryExportCommandParser::GetAllRulesString

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/MemoryExportCommandParser.h, строка 81 · prototype

```
FString UE::Insights::MemoryProfiler::FMemoryExportCommandParser::GetAllRulesString()
```

[Разбор связанной реализации](symbols-0974.md#sym-973742)

<a id="sym-973770"></a>

## UE::Insights::MemoryProfiler::FMemoryProfilerCommands::FMemoryProfilerCommands

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/MemoryProfilerCommands.cpp, строка 24 · function

```
UE::Insights::MemoryProfiler::FMemoryProfilerCommands::FMemoryProfilerCommands()
```

AST · строки 24–31

```
25 Инициализирует — : TCommands<FMemoryProfilerCommands>( TEXT("MemoryProfilerCommands"), NSLOCTEXT("Contexts", "MemoryProfilerCommands", "Insights - Memory Insights"), NAME_None, FInsightsStyle::GetStyleSetName())
30 Пустое тело функции.
```

<a id="sym-973771"></a>

## UE::Insights::MemoryProfiler::FMemoryProfilerCommands::~FMemoryProfilerCommands

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/MemoryProfilerCommands.cpp, строка 35 · function

```
UE::Insights::MemoryProfiler::FMemoryProfilerCommands::~FMemoryProfilerCommands()
```

AST · строки 35–37

```
36 Пустое тело функции.
```

<a id="sym-973772"></a>

## UE::Insights::MemoryProfiler::FMemoryProfilerCommands::RegisterCommands

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/MemoryProfilerCommands.cpp, строка 43 · function

```
UE_DISABLE_OPTIMIZATION_SHIP void UE::Insights::MemoryProfiler::FMemoryProfilerCommands::RegisterCommands()
```

AST · строки 43–68

```
45 Вызывает UI_COMMAND(ToggleTimingViewVisibility, "Timing", "Toggles the visibility of the main Timing view.", EUserInterfaceActionType::ToggleButton, FInputChord())
51 Вызывает UI_COMMAND(ToggleMemInvestigationViewVisibility, "Investigation", "Toggles the visibility of the Memory Investigation (Alloc Queries) view.", EUserInterfaceActionType::ToggleButton, FInputChord())
57 Вызывает UI_COMMAND(ToggleMemTagTreeViewVisibility, "Memory Tags", "Toggles the visibility of the Memory Tags (LLM) tree view.", EUserInterfaceActionType::ToggleButton, FInputChord())
63 Вызывает UI_COMMAND(ToggleModulesViewVisibility, "Modules", "Toggles the visibility of the Modules view.", EUserInterfaceActionType::ToggleButton, FInputChord())
```

<a id="sym-973773"></a>

## UE::Insights::MemoryProfiler::FMemoryProfilerCommands::FMemoryProfilerCommands

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/MemoryProfilerCommands.h, строка 23 · prototype

```
UE::Insights::MemoryProfiler::FMemoryProfilerCommands::FMemoryProfilerCommands()
```

[Разбор связанной реализации](symbols-0974.md#sym-973770)

<a id="sym-973774"></a>

## UE::Insights::MemoryProfiler::FMemoryProfilerCommands::~FMemoryProfilerCommands

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/MemoryProfilerCommands.h, строка 24 · prototype

```
UE::Insights::MemoryProfiler::FMemoryProfilerCommands::~FMemoryProfilerCommands()
```

[Разбор связанной реализации](symbols-0974.md#sym-973771)

<a id="sym-973775"></a>

## UE::Insights::MemoryProfiler::FMemoryProfilerCommands::RegisterCommands

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/MemoryProfilerCommands.h, строка 25 · prototype

```
void UE::Insights::MemoryProfiler::FMemoryProfilerCommands::RegisterCommands()
```

Реализация для этой записи пока не установлена.

<a id="sym-973776"></a>

## UE::Insights::MemoryProfiler::FMemoryProfilerActionManager::FMemoryProfilerActionManager

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/MemoryProfilerCommands.h, строка 52 · function

```
UE::Insights::MemoryProfiler::FMemoryProfilerActionManager::FMemoryProfilerActionManager(class FMemoryProfilerManager * Instance)
```

AST · строки 52–54

```
53 Инициализирует — : This(Instance)
54 Пустое тело функции.
```

<a id="sym-973777"></a>

## UE::Insights::MemoryProfiler::DEFINE_LOG_CATEGORY

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/MemoryProfilerManager.cpp, строка 44 · prototype

```
UE::Insights::MemoryProfiler::DEFINE_LOG_CATEGORY(LogMemoryProfiler)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-973778"></a>

## UE::Insights::MemoryProfiler::FMemoryProfilerManager::Get

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/MemoryProfilerManager.cpp, строка 50 · function

```
TSharedPtr<FMemoryProfilerManager> UE::Insights::MemoryProfiler::FMemoryProfilerManager::Get()
```

AST · строки 50–53

```
52 Возвращает FMemoryProfilerManager::Instance
```

<a id="sym-973779"></a>

## UE::Insights::MemoryProfiler::FMemoryProfilerManager::CreateInstance

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/MemoryProfilerManager.cpp, строка 57 · function

```
TSharedPtr<FMemoryProfilerManager> UE::Insights::MemoryProfiler::FMemoryProfilerManager::CreateInstance()
```

AST · строки 57–68

```
59 Вызывает ensure(!FMemoryProfilerManager::Instance.IsValid())
60 Если (FMemoryProfilerManager::Instance.IsValid())
62   Вызывает FMemoryProfilerManager::Instance.Reset()
65 Записывает в FMemoryProfilerManager::Instance значение MakeShared<FMemoryProfilerManager>(FInsightsManager::Get()->GetCommandList())
67 Возвращает FMemoryProfilerManager::Instance
```

<a id="sym-973780"></a>

## UE::Insights::MemoryProfiler::FMemoryProfilerManager::FMemoryProfilerManager

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/MemoryProfilerManager.cpp, строка 72 · function

```
UE::Insights::MemoryProfiler::FMemoryProfilerManager::FMemoryProfilerManager(TSharedRef<FUICommandList> InCommandList)
```

AST · строки 72–78

```
73 Инициализирует — : CommandList(InCommandList) , ActionManager(this) , MajorTabId(FInsightsManagerTabs::MemoryProfilerTabId) , LogListingName("MemoryInsights")
77 Пустое тело функции.
```

<a id="sym-973781"></a>

## UE::Insights::MemoryProfiler::FMemoryProfilerManager::Initialize

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/MemoryProfilerManager.cpp, строка 82 · function

```
void UE::Insights::MemoryProfiler::FMemoryProfilerManager::Initialize(IUnrealInsightsModule & InsightsModule)
```

AST · строки 82–102

```
84 Вызывает ensure(!bIsInitialized)
85 Если (bIsInitialized)
87   Завершает вызов без значения
89 Записывает в bIsInitialized значение true
91 Вызывает UE_LOGF(LogMemoryProfiler, Log, "Initialize")
94 Записывает в OnTick значение FTickerDelegate::CreateSP(this, &FMemoryProfilerManager::Tick)
95 Записывает в OnTickHandle значение FTSTicker::GetCoreTicker().AddTicker(OnTick, 0.0f)
97 Вызывает FMemoryProfilerCommands::Register()
98 Вызывает BindCommands()
100 Вызывает FInsightsManager::Get()->GetSessionChangedEvent().AddSP(this, &FMemoryProfilerManager::OnSessionChanged)
101 Вызывает OnSessionChanged()
```

<a id="sym-973782"></a>

## UE::Insights::MemoryProfiler::FMemoryProfilerManager::Shutdown

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/MemoryProfilerManager.cpp, строка 106 · function

```
void UE::Insights::MemoryProfiler::FMemoryProfilerManager::Shutdown()
```

AST · строки 106–134

```
108 Если (!bIsInitialized)
110   Завершает вызов без значения
112 Записывает в bIsInitialized значение false
115 Если (FModuleManager::Get().IsModuleLoaded("MessageLog"))
117   Объявляет — FMessageLogModule& MessageLogModule = FModuleManager::LoadModuleChecked<FMessageLogModule>("MessageLog");
118   Если (MessageLogModule.IsRegisteredLogListing(GetLogListingName()))
120     Вызывает MessageLogModule.UnregisterLogListing(GetLogListingName())
124 Вызывает FInsightsManager::Get()->GetSessionChangedEvent().RemoveAll(this)
126 Вызывает FMemoryProfilerCommands::Unregister()
129 Вызывает FTSTicker::RemoveTicker(OnTickHandle)
131 Вызывает FMemoryProfilerManager::Instance.Reset()
133 Вызывает UE_LOGF(LogMemoryProfiler, Log, "Shutdown")
```

<a id="sym-973783"></a>

## UE::Insights::MemoryProfiler::FMemoryProfilerManager::~FMemoryProfilerManager

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/MemoryProfilerManager.cpp, строка 138 · function

```
UE::Insights::MemoryProfiler::FMemoryProfilerManager::~FMemoryProfilerManager()
```

Передаёт управление ensure с аргументами !bIsInitialized. Сам вызов записан как отдельная инструкция.

AST · строки 138–141

```
140 Вызывает ensure(!bIsInitialized)
```

<a id="sym-973784"></a>

## UE::Insights::MemoryProfiler::FMemoryProfilerManager::BindCommands

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/MemoryProfilerManager.cpp, строка 145 · function

```
void UE::Insights::MemoryProfiler::FMemoryProfilerManager::BindCommands()
```

AST · строки 145–151

```
147 Вызывает ActionManager.Map_ToggleTimingViewVisibility()
148 Вызывает ActionManager.Map_ToggleMemInvestigationViewVisibility()
149 Вызывает ActionManager.Map_ToggleMemTagTreeViewVisibility()
150 Вызывает ActionManager.Map_ToggleModulesViewVisibility()
```

<a id="sym-973785"></a>

## UE::Insights::MemoryProfiler::FMemoryProfilerManager::RegisterMajorTabs

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/MemoryProfilerManager.cpp, строка 155 · function

```
void UE::Insights::MemoryProfiler::FMemoryProfilerManager::RegisterMajorTabs(IUnrealInsightsModule & InsightsModule)
```

AST · строки 155–185

```
157 Объявляет — bool bShouldRegister = true;
159 Ветка препроцессора — #if WITH_EDITOR
160   Ветка препроцессора — #if UE_BUILD_SHIPPING
161     Записывает в bShouldRegister значение false
162     Ветка препроцессора — #else
163       Записывает в bShouldRegister значение GEnableMemoryInsightsInEditor
167 Если (!bIsTabRegistered && bShouldRegister)
169   Записывает в bIsTabRegistered значение true
170   Объявляет — const FInsightsMajorTabConfig& Config = InsightsModule.FindMajorTabConfig(MajorTabId);
171   Если (Config.bIsAvailable)
174     Объявляет — FTabSpawnerEntry& TabSpawnerEntry = FGlobalTabmanager::Get()->RegisterNomadTabSpawner(MajorTabId, FOnSpawnTab::CreateRaw(this, &FMemoryProfilerManager::SpawnTab), FCanSpawnTab::CreateRaw(this, &FMemoryProfilerManager::CanSpawnTab)) .SetDisplayName(Config.TabLabel.IsSet() ? Config.TabLabel.GetValue() : LOCTEXT("MemoryProfilerTabTitle", "Memory Insights")) .SetTooltipText(Config.TabTooltip.IsSet() ? Config.TabTooltip.GetValue() : LOCTEXT("MemoryProfilerTooltipText", "Open the Memory Insights tab.")) .SetIcon(Config.TabIcon.IsSet() ? Config.TabIcon.GetValue() : FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.MemoryProfiler"));
181     Объявляет — TSharedRef<FWorkspaceItem> Group = Config.WorkspaceGroup.IsValid() ? Config.WorkspaceGroup.ToSharedRef() : FInsightsManager::Get()->GetInsightsMenuBuilder()->GetInsightsToolsGroup();
182     Вызывает TabSpawnerEntry.SetGroup(Group)
```

<a id="sym-973786"></a>

## UE::Insights::MemoryProfiler::FMemoryProfilerManager::UnregisterMajorTabs

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/MemoryProfilerManager.cpp, строка 189 · function

```
void UE::Insights::MemoryProfiler::FMemoryProfilerManager::UnregisterMajorTabs()
```

AST · строки 189–193

```
191 Вызывает FGlobalTabmanager::Get()->UnregisterNomadTabSpawner(MajorTabId)
192 Записывает в bIsTabRegistered значение false
```

<a id="sym-973787"></a>

## UE::Insights::MemoryProfiler::FMemoryProfilerManager::SpawnTab

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/MemoryProfilerManager.cpp, строка 197 · function

```
TSharedRef<SDockTab> UE::Insights::MemoryProfiler::FMemoryProfilerManager::SpawnTab(const FSpawnTabArgs & Args)
```

AST · строки 197–212

```
199 Объявляет — const TSharedRef<SDockTab> DockTab = SNew(SDockTab) .TabRole(ETabRole::NomadTab);
203 Вызывает DockTab->SetOnTabClosed(SDockTab::FOnTabClosedCallback::CreateRaw(this, &FMemoryProfilerManager::OnTabClosed))
206 Объявляет — TSharedRef<SMemoryProfilerWindow> Window = SNew(SMemoryProfilerWindow, DockTab, Args.GetOwnerWindow());
207 Вызывает DockTab->SetContent(Window)
209 Вызывает AssignProfilerWindow(Window)
211 Возвращает DockTab
```

<a id="sym-973788"></a>

## UE::Insights::MemoryProfiler::FMemoryProfilerManager::CanSpawnTab

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/MemoryProfilerManager.cpp, строка 216 · function

```
bool UE::Insights::MemoryProfiler::FMemoryProfilerManager::CanSpawnTab(const FSpawnTabArgs & Args) const
```

AST · строки 216–223

```
218 Ветка препроцессора — #if WITH_EDITOR
219   Возвращает true
220   Ветка препроцессора — #else
221     Возвращает bIsAvailable
```

<a id="sym-973789"></a>

## UE::Insights::MemoryProfiler::FMemoryProfilerManager::OnTabClosed

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/MemoryProfilerManager.cpp, строка 227 · function

```
void UE::Insights::MemoryProfiler::FMemoryProfilerManager::OnTabClosed(TSharedRef<SDockTab> TabBeingClosed)
```

AST · строки 227–235

```
229 Вызывает OnWindowClosedEvent()
231 Вызывает RemoveProfilerWindow()
234 Вызывает TabBeingClosed->SetOnTabClosed(SDockTab::FOnTabClosedCallback())
```

<a id="sym-973790"></a>

## UE::Insights::MemoryProfiler::FMemoryProfilerManager::GetCommandList

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/MemoryProfilerManager.cpp, строка 239 · function

```
const TSharedRef<FUICommandList> UE::Insights::MemoryProfiler::FMemoryProfilerManager::GetCommandList() const
```

AST · строки 239–242

```
241 Возвращает CommandList
```

<a id="sym-973791"></a>

## UE::Insights::MemoryProfiler::FMemoryProfilerManager::GetCommands

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/MemoryProfilerManager.cpp, строка 246 · function

```
const FMemoryProfilerCommands & UE::Insights::MemoryProfiler::FMemoryProfilerManager::GetCommands()
```

Возвращает результат FMemoryProfilerCommands::Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 246–249

```
248 Возвращает FMemoryProfilerCommands::Get()
```

<a id="sym-973792"></a>

## UE::Insights::MemoryProfiler::FMemoryProfilerManager::GetActionManager

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/MemoryProfilerManager.cpp, строка 253 · function

```
FMemoryProfilerActionManager & UE::Insights::MemoryProfiler::FMemoryProfilerManager::GetActionManager()
```

Границы Ctags · строки 253–256

```
255 Возвращает FMemoryProfilerManager::Instance->ActionManager
```

<a id="sym-973793"></a>

## UE::Insights::MemoryProfiler::FMemoryProfilerManager::GetSharedState

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/MemoryProfilerManager.cpp, строка 260 · function

```
FMemorySharedState * UE::Insights::MemoryProfiler::FMemoryProfilerManager::GetSharedState()
```

AST · строки 260–264

```
262 Объявляет — TSharedPtr<SMemoryProfilerWindow> Wnd = GetProfilerWindow();
263 Возвращает Wnd.IsValid() ? &Wnd->GetSharedState() : nullptr
```

<a id="sym-973794"></a>

## UE::Insights::MemoryProfiler::FMemoryProfilerManager::Tick

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/MemoryProfilerManager.cpp, строка 268 · function

```
bool UE::Insights::MemoryProfiler::FMemoryProfilerManager::Tick(float DeltaTime)
```

AST · строки 268–350

```
270 Ветка препроцессора — #if WITH_EDITOR
271   Если (!bIsTabRegistered && GEnableMemoryInsightsInEditor)
273     Объявляет — IUnrealInsightsModule& TraceInsightsModule = FModuleManager::LoadModuleChecked<IUnrealInsightsModule>("TraceInsights");
274     Вызывает RegisterMajorTabs(TraceInsightsModule)
279 Если (!bIsAvailable && AvailabilityCheck.Tick())
281   Объявляет — bool bShouldBeAvailable = false;
283   Объявляет — TSharedPtr<FInsightsManager> InsightsManager = FInsightsManager::Get();
284   Вызывает check(InsightsManager.IsValid())
286   Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> Session = InsightsManager->GetSession();
287   Если (Session.IsValid())
290     Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*Session.Get());
291     Если (Session->IsAnalysisComplete())
294       Вызывает AvailabilityCheck.Disable()
298     Объявляет — const TraceServices::IMemoryProvider* MemoryProvider = TraceServices::ReadMemoryProvider(*Session.Get());
299     Если (MemoryProvider)
301       Объявляет — TraceServices::FProviderReadScopeLock _(*MemoryProvider);
302       Объявляет — uint32 TagCount = MemoryProvider->GetTagCount();
303       Если (TagCount > 0)
305         Записывает в bShouldBeAvailable значение true
309     Объявляет — const TraceServices::IAllocationsProvider* AllocationsProvider = TraceServices::ReadAllocationsProvider(*Session.Get());
310     Если (AllocationsProvider)
312       Объявляет — TraceServices::FProviderReadScopeLock _(*AllocationsProvider);
313       Если (AllocationsProvider->IsInitialized())
315         Записывает в bShouldBeAvailable значение true
319   Иначе
322     Вызывает AvailabilityCheck.Disable()
325   Если (bShouldBeAvailable)
327     Записывает в bIsAvailable значение true
329     Объявляет — FMessageLogModule& MessageLogModule = FModuleManager::LoadModuleChecked<FMessageLogModule>("MessageLog");
330     Вызывает MessageLogModule.RegisterLogListing(GetLogListingName(), LOCTEXT("MemoryInsights", "Memory Insights"))
331     Вызывает MessageLogModule.EnableMessageLogDisplay(true)
333     Ветка препроцессора — #if !WITH_EDITOR
334       Если (FGlobalTabmanager::Get()->HasTabSpawner(MajorTabId))
336         Вызывает UE_LOGF(LogMemoryProfiler, Log, "Opening the \"Memory Insights\" tab...")
337         Вызывает FGlobalTabmanager::Get()->TryInvokeTab(MajorTabId)
343 Объявляет — FMemorySharedState* SharedState = GetSharedState();
344 Если (SharedState)
346   Вызывает SharedState->UpdateMemoryTags()
349 Возвращает true
```

<a id="sym-973795"></a>

## UE::Insights::MemoryProfiler::FMemoryProfilerManager::OnSessionChanged

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/MemoryProfilerManager.cpp, строка 354 · function

```
void UE::Insights::MemoryProfiler::FMemoryProfilerManager::OnSessionChanged()
```

AST · строки 354–373

```
356 Вызывает UE_LOGF(LogMemoryProfiler, Log, "OnSessionChanged")
358 Записывает в bIsAvailable значение false
359 Если (FInsightsManager::Get()->GetSession().IsValid())
361   Вызывает AvailabilityCheck.Enable(0.5)
363 Иначе
365   Вызывает AvailabilityCheck.Disable()
368 Объявляет — TSharedPtr<SMemoryProfilerWindow> Wnd = GetProfilerWindow();
369 Если (Wnd)
371   Вызывает Wnd->Reset()
```

<a id="sym-973796"></a>

## UE::Insights::MemoryProfiler::FMemoryProfilerManager::ShowHideTimingView

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/MemoryProfilerManager.cpp, строка 377 · function

```
void UE::Insights::MemoryProfiler::FMemoryProfilerManager::ShowHideTimingView(const bool bIsVisible)
```

AST · строки 377–386

```
379 Записывает в bIsTimingViewVisible значение bIsVisible
381 Объявляет — TSharedPtr<SMemoryProfilerWindow> Wnd = GetProfilerWindow();
382 Если (Wnd)
384   Вызывает Wnd->ShowHideTab(FMemoryProfilerTabs::TimingViewID, bIsVisible)
```

<a id="sym-973797"></a>

## UE::Insights::MemoryProfiler::FMemoryProfilerManager::ShowHideMemInvestigationView

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/MemoryProfilerManager.cpp, строка 390 · function

```
void UE::Insights::MemoryProfiler::FMemoryProfilerManager::ShowHideMemInvestigationView(const bool bIsVisible)
```

AST · строки 390–399

```
392 Записывает в bIsMemInvestigationViewVisible значение bIsVisible
394 Объявляет — TSharedPtr<SMemoryProfilerWindow> Wnd = GetProfilerWindow();
395 Если (Wnd)
397   Вызывает Wnd->ShowHideTab(FMemoryProfilerTabs::MemInvestigationViewID, bIsVisible)
```

<a id="sym-973798"></a>

## UE::Insights::MemoryProfiler::FMemoryProfilerManager::ShowHideMemTagTreeView

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/MemoryProfilerManager.cpp, строка 403 · function

```
void UE::Insights::MemoryProfiler::FMemoryProfilerManager::ShowHideMemTagTreeView(const bool bIsVisible)
```

AST · строки 403–412

```
405 Записывает в bIsMemTagTreeViewVisible значение bIsVisible
407 Объявляет — TSharedPtr<SMemoryProfilerWindow> Wnd = GetProfilerWindow();
408 Если (Wnd)
410   Вызывает Wnd->ShowHideTab(FMemoryProfilerTabs::MemTagTreeViewID, bIsVisible)
```

<a id="sym-973799"></a>

## UE::Insights::MemoryProfiler::FMemoryProfilerManager::ShowHideModulesView

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/MemoryProfilerManager.cpp, строка 416 · function

```
void UE::Insights::MemoryProfiler::FMemoryProfilerManager::ShowHideModulesView(const bool bIsVisible)
```

AST · строки 416–425

```
418 Записывает в bIsModulesViewVisible значение bIsVisible
420 Объявляет — TSharedPtr<SMemoryProfilerWindow> Wnd = GetProfilerWindow();
421 Если (Wnd)
423   Вызывает Wnd->ShowHideTab(FMemoryProfilerTabs::ModulesViewID, bIsVisible)
```

<a id="sym-973800"></a>

## UE::Insights::MemoryProfiler::FMemoryProfilerManager::OnWindowClosedEvent

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/MemoryProfilerManager.cpp, строка 429 · function

```
void UE::Insights::MemoryProfiler::FMemoryProfilerManager::OnWindowClosedEvent()
```

AST · строки 429–443

```
431 Объявляет — TSharedPtr<SMemoryProfilerWindow> Wnd = GetProfilerWindow();
432 Если (Wnd)
435   Вызывает Wnd->CloseMemAllocTableTreeTabs()
437   Объявляет — TSharedPtr<TimingProfiler::STimingView> TimingView = Wnd->GetTimingView();
438   Если (TimingView)
440     Вызывает TimingView->CloseQuickFindTab()
```

<a id="sym-973801"></a>

## UE::Insights::MemoryProfiler::FMemoryProfilerManager::Exec

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/MemoryProfilerManager.cpp, строка 447 · function

```
bool UE::Insights::MemoryProfiler::FMemoryProfilerManager::Exec(const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 447–545

```
450 Если (FParse::Command(&Cmd, TEXT("MemoryInsights.ExportAllocs")))
452   Объявляет — FStopwatch Stopwatch;
453   Вызывает Stopwatch.Start()
455   Объявляет — TSharedPtr<FInsightsManager> InsightsManager = FInsightsManager::Get();
456   Если (!InsightsManager.IsValid())
458     Вызывает UE_LOGF(LogMemoryProfiler, Error, "InsightsManager is invalid")
459     Возвращает false
462   Если (!InsightsManager->GetSession().IsValid())
464     Вызывает UE_LOGF(LogMemoryProfiler, Error, "Session is invalid")
465     Возвращает false
468   Объявляет — FMemoryExporter Exporter(*InsightsManager->GetSession().Get());
470   Объявляет — FMemoryExportCommandParser ExportCommandParser;
472   Если (!ExportCommandParser.ParseParameters(Cmd, Ar))
474     Вызывает UE_LOGF(LogMemoryProfiler, Error, "Exporter stopped while parsing cmd parameters")
475     Возвращает false
478   Если (!ExportCommandParser.ValidateParameters(Exporter))
480     Вызывает UE_LOGF(LogMemoryProfiler, Error, "Exporter stopped while validating parameters")
481     Возвращает false
485   Вызывает UE_LOGF(LogMemoryProfiler, Log, " === MemoryInsights.ExportAllocs -Rule=\"%ls\" === ", *ExportCommandParser.GetRuleName())
487   Объявляет — FMemoryExporter::FExportMemoryAllocsParams Params;
488   Записывает в Params.Rule значение ExportCommandParser.GetRuleEnum()
489   Записывает в Params.OutputPathName значение ExportCommandParser.GetOutputPathName()
490   Записывает в Params.TimeA значение ExportCommandParser.GetTimeA()
491   Записывает в Params.TimeB значение ExportCommandParser.GetTimeB()
492   Записывает в Params.TimeC значение ExportCommandParser.GetTimeC()
493   Записывает в Params.TimeD значение ExportCommandParser.GetTimeD()
494   Записывает в Params.MaxResults значение ExportCommandParser.GetMaxResults()
495   Записывает в Params.Columns значение ExportCommandParser.GetColumns()
497   Вызывает UE_LOGF(LogMemoryProfiler, Log, "Parameters provided by user:")
498   Вызывает UE_LOGF(LogMemoryProfiler, Log, "-> Rule:       %ls", *ExportCommandParser.GetRuleName())
499   Вызывает UE_LOGF(LogMemoryProfiler, Log, "-> Output:     %ls", *Params.OutputPathName)
501   Объявляет — const uint32 RuleNumTimeMarkers = ExportCommandParser.GetRuleNumTimeMarkers();
502   Если (RuleNumTimeMarkers >= 1)
504     Объявляет — FString BookmarkA = ExportCommandParser.GetBookmarkA();
505     Вызывает UE_LOGF(LogMemoryProfiler, Log, "-> TimeA:      %.2f%ls", Params.TimeA, BookmarkA.IsEmpty() ? TEXT("") : *FString::Printf(TEXT(" (from bookmark '%s')"), *BookmarkA))
508   Если (RuleNumTimeMarkers >= 2)
510     Объявляет — FString BookmarkB = ExportCommandParser.GetBookmarkB();
511     Вызывает UE_LOGF(LogMemoryProfiler, Log, "-> TimeB:      %.2f%ls", Params.TimeB, BookmarkB.IsEmpty() ? TEXT("") : *FString::Printf(TEXT(" (from bookmark '%s')"), *BookmarkB))
514   Если (RuleNumTimeMarkers >= 3)
516     Объявляет — FString BookmarkC = ExportCommandParser.GetBookmarkC();
517     Вызывает UE_LOGF(LogMemoryProfiler, Log, "-> TimeC:      %.2f%ls", Params.TimeC, BookmarkC.IsEmpty() ? TEXT("") : *FString::Printf(TEXT(" (from bookmark '%s')"), *BookmarkC))
520   Если (RuleNumTimeMarkers >= 4)
522     Объявляет — FString BookmarkD = ExportCommandParser.GetBookmarkD();
523     Вызывает UE_LOGF(LogMemoryProfiler, Log, "-> TimeD:      %.2f%ls", Params.TimeD, BookmarkD.IsEmpty() ? TEXT("") : *FString::Printf(TEXT(" (from bookmark '%s')"), *BookmarkD))
527   Вызывает UE_LOGF(LogMemoryProfiler, Log, "-> MaxResults: %d (0 = unlimited)", Params.MaxResults)
529   Вызывает UE_LOGF(LogMemoryProfiler, Log, "Starting export...")
530   Объявляет — int ResultCount = Exporter.ExportMemoryAllocsAsText(Params);
532   Если (ResultCount >= 0)
534     Вызывает UE_LOGF(LogMemoryProfiler, Log, "SUCCESS! Exported %d allocations", ResultCount)
535     Вызывает UE_LOGF(LogMemoryProfiler, Log, "Output file: %ls", *Params.OutputPathName)
536     Возвращает true
538   Иначе
540     Вызывает UE_LOGF(LogMemoryProfiler, Error, "Export failed with code %d", ResultCount)
541     Возвращает false
544 Возвращает false
```

<a id="sym-973802"></a>

## UE::Insights::MemoryProfiler::DECLARE_LOG_CATEGORY_EXTERN

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/MemoryProfilerManager.h, строка 25 · prototype

```
UE::Insights::MemoryProfiler::DECLARE_LOG_CATEGORY_EXTERN(LogMemoryProfiler,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-973803"></a>

## UE::Insights::MemoryProfiler::FMemoryProfilerManager::FMemoryProfilerManager

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/MemoryProfilerManager.h, строка 37 · prototype

```
UE::Insights::MemoryProfiler::FMemoryProfilerManager::FMemoryProfilerManager(TSharedRef<FUICommandList> InCommandList)
```

[Разбор связанной реализации](symbols-0974.md#sym-973780)

Комментарий исходника

```
Creates the Memory Profiler manager, only one instance can exist.
```

<a id="sym-973804"></a>

## UE::Insights::MemoryProfiler::FMemoryProfilerManager::~FMemoryProfilerManager

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/MemoryProfilerManager.h, строка 40 · prototype

```
UE::Insights::MemoryProfiler::FMemoryProfilerManager::~FMemoryProfilerManager()
```

[Разбор связанной реализации](symbols-0974.md#sym-973783)

Комментарий исходника

```
Virtual destructor.
```

<a id="sym-973805"></a>

## UE::Insights::MemoryProfiler::FMemoryProfilerManager::CreateInstance

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/MemoryProfilerManager.h, строка 43 · prototype

```
TSharedPtr<FMemoryProfilerManager> UE::Insights::MemoryProfiler::FMemoryProfilerManager::CreateInstance()
```

[Разбор связанной реализации](symbols-0974.md#sym-973779)

Комментарий исходника

```
Creates an instance of the Memory Profiler manager.
```

<a id="sym-973806"></a>

## UE::Insights::MemoryProfiler::FMemoryProfilerManager::Get

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/MemoryProfilerManager.h, строка 52 · prototype

```
TSharedPtr<FMemoryProfilerManager> UE::Insights::MemoryProfiler::FMemoryProfilerManager::Get()
```

[Разбор связанной реализации](symbols-0974.md#sym-973778)

Комментарий исходника

```
@return the global instance of the Memory Profiler manager.
This is an internal singleton and cannot be used outside TraceInsights.
For external use:
    IUnrealInsightsModule& Module = FModuleManager::Get().LoadModuleChecked<IUnrealInsightsModule>("TraceInsights");
    Module.GetMemoryProfilerManager();
```

<a id="sym-973807"></a>

## UE::Insights::MemoryProfiler::FMemoryProfilerManager::IsAvailable

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/MemoryProfilerManager.h, строка 54 · function

```
bool UE::Insights::MemoryProfiler::FMemoryProfilerManager::IsAvailable() const
```

AST · строки 54–54

```
54 Возвращает bIsAvailable
```

<a id="sym-973808"></a>

## UE::Insights::MemoryProfiler::FMemoryProfilerManager::Initialize

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/MemoryProfilerManager.h, строка 59 · prototype

```
void UE::Insights::MemoryProfiler::FMemoryProfilerManager::Initialize(IUnrealInsightsModule & InsightsModule)
```

[Разбор связанной реализации](symbols-0974.md#sym-973781)

<a id="sym-973809"></a>

## UE::Insights::MemoryProfiler::FMemoryProfilerManager::Shutdown

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/MemoryProfilerManager.h, строка 60 · prototype

```
void UE::Insights::MemoryProfiler::FMemoryProfilerManager::Shutdown()
```

[Разбор связанной реализации](symbols-0974.md#sym-973782)

<a id="sym-973810"></a>

## UE::Insights::MemoryProfiler::FMemoryProfilerManager::RegisterMajorTabs

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/MemoryProfilerManager.h, строка 61 · prototype

```
void UE::Insights::MemoryProfiler::FMemoryProfilerManager::RegisterMajorTabs(IUnrealInsightsModule & InsightsModule)
```

[Разбор связанной реализации](symbols-0974.md#sym-973785)

<a id="sym-973811"></a>

## UE::Insights::MemoryProfiler::FMemoryProfilerManager::UnregisterMajorTabs

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/MemoryProfilerManager.h, строка 62 · prototype

```
void UE::Insights::MemoryProfiler::FMemoryProfilerManager::UnregisterMajorTabs()
```

[Разбор связанной реализации](symbols-0974.md#sym-973786)

<a id="sym-973812"></a>

## UE::Insights::MemoryProfiler::FMemoryProfilerManager::OnWindowClosedEvent

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/MemoryProfilerManager.h, строка 63 · prototype

```
void UE::Insights::MemoryProfiler::FMemoryProfilerManager::OnWindowClosedEvent()
```

[Разбор связанной реализации](symbols-0974.md#sym-973800)

<a id="sym-973813"></a>

## UE::Insights::MemoryProfiler::FMemoryProfilerManager::Exec

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/MemoryProfilerManager.h, строка 64 · prototype

```
bool UE::Insights::MemoryProfiler::FMemoryProfilerManager::Exec(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-0974.md#sym-973801)

<a id="sym-973814"></a>

## UE::Insights::MemoryProfiler::FMemoryProfilerManager::GetCommandList

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/MemoryProfilerManager.h, строка 69 · prototype

```
const TSharedRef<FUICommandList> UE::Insights::MemoryProfiler::FMemoryProfilerManager::GetCommandList() const
```

[Разбор связанной реализации](symbols-0974.md#sym-973790)

Комментарий исходника

```
@return UI command list for the Memory Profiler manager.
```

<a id="sym-973815"></a>

## UE::Insights::MemoryProfiler::FMemoryProfilerManager::GetCommands

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/MemoryProfilerManager.h, строка 72 · prototype

```
const FMemoryProfilerCommands & UE::Insights::MemoryProfiler::FMemoryProfilerManager::GetCommands()
```

[Разбор связанной реализации](symbols-0974.md#sym-973791)

Комментарий исходника

```
@return an instance of the Memory Profiler commands.
```

<a id="sym-973816"></a>

## UE::Insights::MemoryProfiler::FMemoryProfilerManager::GetActionManager

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/MemoryProfilerManager.h, строка 75 · prototype

```
FMemoryProfilerActionManager & UE::Insights::MemoryProfiler::FMemoryProfilerManager::GetActionManager()
```

[Разбор связанной реализации](symbols-0974.md#sym-973792)

Комментарий исходника

```
@return an instance of the Memory Profiler action manager.
```

<a id="sym-973817"></a>

## UE::Insights::MemoryProfiler::FMemoryProfilerManager::GetProfilerWindow

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/MemoryProfilerManager.h, строка 81 · function

```
TSharedPtr<SMemoryProfilerWindow> UE::Insights::MemoryProfiler::FMemoryProfilerManager::GetProfilerWindow() const
```

Возвращает результат ProfilerWindowWeakPtr.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–84

```
83 Возвращает ProfilerWindowWeakPtr.Pin()
```

<a id="sym-973818"></a>

## UE::Insights::MemoryProfiler::FMemoryProfilerManager::GetMajorTabId

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/MemoryProfilerManager.h, строка 86 · function

```
const FName & UE::Insights::MemoryProfiler::FMemoryProfilerManager::GetMajorTabId() const
```

Границы Ctags · строки 86–86

```
86 Возвращает MajorTabId
```

<a id="sym-973819"></a>

## UE::Insights::MemoryProfiler::FMemoryProfilerManager::GetLogListingName

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/MemoryProfilerManager.h, строка 87 · function

```
const FName & UE::Insights::MemoryProfiler::FMemoryProfilerManager::GetLogListingName() const
```

Границы Ctags · строки 87–87

```
87 Возвращает LogListingName
```

<a id="sym-973820"></a>

## UE::Insights::MemoryProfiler::FMemoryProfilerManager::GetSharedState

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/MemoryProfilerManager.h, строка 89 · prototype

```
FMemorySharedState * UE::Insights::MemoryProfiler::FMemoryProfilerManager::GetSharedState()
```

[Разбор связанной реализации](symbols-0974.md#sym-973793)

<a id="sym-973821"></a>

## UE::Insights::MemoryProfiler::FMemoryProfilerManager::IsTimingViewVisible

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/MemoryProfilerManager.h, строка 94 · function

```
const bool UE::Insights::MemoryProfiler::FMemoryProfilerManager::IsTimingViewVisible() const
```

AST · строки 94–94

```
94 Возвращает bIsTimingViewVisible
```

<a id="sym-973822"></a>

## UE::Insights::MemoryProfiler::FMemoryProfilerManager::SetTimingViewVisible

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/MemoryProfilerManager.h, строка 95 · function

```
void UE::Insights::MemoryProfiler::FMemoryProfilerManager::SetTimingViewVisible(const bool bIsVisible)
```

Выполняет присваивание bIsTimingViewVisible из bIsVisible. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 95–95

```
95 Записывает в bIsTimingViewVisible значение bIsVisible
```

<a id="sym-973823"></a>

## UE::Insights::MemoryProfiler::FMemoryProfilerManager::ShowHideTimingView

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/MemoryProfilerManager.h, строка 96 · prototype

```
void UE::Insights::MemoryProfiler::FMemoryProfilerManager::ShowHideTimingView(const bool bIsVisible)
```

[Разбор связанной реализации](symbols-0974.md#sym-973796)

<a id="sym-973824"></a>

## UE::Insights::MemoryProfiler::FMemoryProfilerManager::IsMemInvestigationViewVisible

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/MemoryProfilerManager.h, строка 98 · function

```
const bool UE::Insights::MemoryProfiler::FMemoryProfilerManager::IsMemInvestigationViewVisible() const
```

AST · строки 98–98

```
98 Возвращает bIsMemInvestigationViewVisible
```

<a id="sym-973825"></a>

## UE::Insights::MemoryProfiler::FMemoryProfilerManager::SetMemInvestigationViewVisible

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/MemoryProfilerManager.h, строка 99 · function

```
void UE::Insights::MemoryProfiler::FMemoryProfilerManager::SetMemInvestigationViewVisible(const bool bIsVisible)
```

Выполняет присваивание bIsMemInvestigationViewVisible из bIsVisible. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 99–99

```
99 Записывает в bIsMemInvestigationViewVisible значение bIsVisible
```

<a id="sym-973826"></a>

## UE::Insights::MemoryProfiler::FMemoryProfilerManager::ShowHideMemInvestigationView

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/MemoryProfilerManager.h, строка 100 · prototype

```
void UE::Insights::MemoryProfiler::FMemoryProfilerManager::ShowHideMemInvestigationView(const bool bIsVisible)
```

[Разбор связанной реализации](symbols-0974.md#sym-973797)

<a id="sym-973827"></a>

## UE::Insights::MemoryProfiler::FMemoryProfilerManager::IsMemTagTreeViewVisible

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/MemoryProfilerManager.h, строка 102 · function

```
const bool UE::Insights::MemoryProfiler::FMemoryProfilerManager::IsMemTagTreeViewVisible() const
```

AST · строки 102–102

```
102 Возвращает bIsMemTagTreeViewVisible
```

<a id="sym-973828"></a>

## UE::Insights::MemoryProfiler::FMemoryProfilerManager::SetMemTagTreeViewVisible

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/MemoryProfilerManager.h, строка 103 · function

```
void UE::Insights::MemoryProfiler::FMemoryProfilerManager::SetMemTagTreeViewVisible(const bool bIsVisible)
```

Выполняет присваивание bIsMemTagTreeViewVisible из bIsVisible. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 103–103

```
103 Записывает в bIsMemTagTreeViewVisible значение bIsVisible
```

<a id="sym-973829"></a>

## UE::Insights::MemoryProfiler::FMemoryProfilerManager::ShowHideMemTagTreeView

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/MemoryProfilerManager.h, строка 104 · prototype

```
void UE::Insights::MemoryProfiler::FMemoryProfilerManager::ShowHideMemTagTreeView(const bool bIsVisible)
```

[Разбор связанной реализации](symbols-0974.md#sym-973798)

<a id="sym-973830"></a>

## UE::Insights::MemoryProfiler::FMemoryProfilerManager::IsModulesViewVisible

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/MemoryProfilerManager.h, строка 106 · function

```
const bool UE::Insights::MemoryProfiler::FMemoryProfilerManager::IsModulesViewVisible() const
```

AST · строки 106–106

```
106 Возвращает bIsModulesViewVisible
```

<a id="sym-973831"></a>

## UE::Insights::MemoryProfiler::FMemoryProfilerManager::SetModulesViewVisible

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/MemoryProfilerManager.h, строка 107 · function

```
void UE::Insights::MemoryProfiler::FMemoryProfilerManager::SetModulesViewVisible(const bool bIsVisible)
```

Выполняет присваивание bIsModulesViewVisible из bIsVisible. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 107–107

```
107 Записывает в bIsModulesViewVisible значение bIsVisible
```

<a id="sym-973832"></a>

## UE::Insights::MemoryProfiler::FMemoryProfilerManager::ShowHideModulesView

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/MemoryProfilerManager.h, строка 108 · prototype

```
void UE::Insights::MemoryProfiler::FMemoryProfilerManager::ShowHideModulesView(const bool bIsVisible)
```

[Разбор связанной реализации](symbols-0974.md#sym-973799)

<a id="sym-973833"></a>

## UE::Insights::MemoryProfiler::FMemoryProfilerManager::OnSessionChanged

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/MemoryProfilerManager.h, строка 112 · prototype

```
void UE::Insights::MemoryProfiler::FMemoryProfilerManager::OnSessionChanged()
```

[Разбор связанной реализации](symbols-0974.md#sym-973795)

<a id="sym-973834"></a>

## UE::Insights::MemoryProfiler::FMemoryProfilerManager::BindCommands

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/MemoryProfilerManager.h, строка 116 · prototype

```
void UE::Insights::MemoryProfiler::FMemoryProfilerManager::BindCommands()
```

[Разбор связанной реализации](symbols-0974.md#sym-973784)

Комментарий исходника

```
Binds our UI commands to delegates.
```

<a id="sym-973835"></a>

## UE::Insights::MemoryProfiler::FMemoryProfilerManager::SpawnTab

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/MemoryProfilerManager.h, строка 119 · prototype

```
TSharedRef<SDockTab> UE::Insights::MemoryProfiler::FMemoryProfilerManager::SpawnTab(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0974.md#sym-973787)

Комментарий исходника

```
Called to spawn the Memory Profiler major tab.
```

<a id="sym-973836"></a>

## UE::Insights::MemoryProfiler::FMemoryProfilerManager::CanSpawnTab

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/MemoryProfilerManager.h, строка 121 · prototype

```
bool UE::Insights::MemoryProfiler::FMemoryProfilerManager::CanSpawnTab(const FSpawnTabArgs & Args) const
```

[Разбор связанной реализации](symbols-0974.md#sym-973788)

<a id="sym-973837"></a>

## UE::Insights::MemoryProfiler::FMemoryProfilerManager::OnTabClosed

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/MemoryProfilerManager.h, строка 124 · prototype

```
void UE::Insights::MemoryProfiler::FMemoryProfilerManager::OnTabClosed(TSharedRef<SDockTab> TabBeingClosed)
```

[Разбор связанной реализации](symbols-0974.md#sym-973789)

Комментарий исходника

```
Callback called when the Memory Profiler major tab is closed.
```

<a id="sym-973838"></a>

## UE::Insights::MemoryProfiler::FMemoryProfilerManager::Tick

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/MemoryProfilerManager.h, строка 127 · prototype

```
bool UE::Insights::MemoryProfiler::FMemoryProfilerManager::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0974.md#sym-973794)

Комментарий исходника

```
Updates this manager, done through FCoreTicker.
```

<a id="sym-973839"></a>

## UE::Insights::MemoryProfiler::FMemoryProfilerManager::AssignProfilerWindow

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/MemoryProfilerManager.h, строка 129 · function

```
void UE::Insights::MemoryProfiler::FMemoryProfilerManager::AssignProfilerWindow(const TSharedRef<SMemoryProfilerWindow> & InProfilerWindow)
```

Выполняет присваивание ProfilerWindowWeakPtr из InProfilerWindow. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 129–132

```
131 Записывает в ProfilerWindowWeakPtr значение InProfilerWindow
```

<a id="sym-973840"></a>

## UE::Insights::MemoryProfiler::FMemoryProfilerManager::RemoveProfilerWindow

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/MemoryProfilerManager.h, строка 134 · function

```
void UE::Insights::MemoryProfiler::FMemoryProfilerManager::RemoveProfilerWindow()
```

Передаёт управление ProfilerWindowWeakPtr.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 134–137

```
136 Вызывает ProfilerWindowWeakPtr.Reset()
```

<a id="sym-973841"></a>

## UE::Insights::MemoryProfiler::INSIGHTS_IMPLEMENT_RTTI

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Tracks/AllocationsGraphSeries.cpp, строка 26 · function

```
UE::Insights::MemoryProfiler::INSIGHTS_IMPLEMENT_RTTI(FAllocationsGraphSeries)
```

Передаёт управление Initialize без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 26–34

```
33 Вызывает Initialize()
```

<a id="sym-973842"></a>

## UE::Insights::MemoryProfiler::FAllocationsGraphSeries::~FAllocationsGraphSeries

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Tracks/AllocationsGraphSeries.cpp, строка 38 · function

```
UE::Insights::MemoryProfiler::FAllocationsGraphSeries::~FAllocationsGraphSeries()
```

AST · строки 38–40

```
39 Пустое тело функции.
```

<a id="sym-973843"></a>

## UE::Insights::MemoryProfiler::FAllocationsGraphSeries::Initialize

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Tracks/AllocationsGraphSeries.cpp, строка 44 · function

```
void UE::Insights::MemoryProfiler::FAllocationsGraphSeries::Initialize()
```

AST · строки 44–165

```
46 Выбор ветви — switch (Timeline)
48   Ветка ETimeline::MinTotalMem
50     Записывает в ValueType значение EValueType::IntegerBytes
51     Вызывает SetName(LOCTEXT("TotalAllocatedMemoryMin_TrackName", "Total Allocated Memory (Min)"))
52     Вызывает SetDescription(LOCTEXT("TotalAllocatedMemoryMin_TrackDesc", "Minimum value per sample for the Total Allocated Memory"))
53     Вызывает SetColor(FLinearColor(0.0f, 0.5f, 1.0f, 1.0f))
54     Выходит из ближайшего цикла или switch — break;
57   Ветка ETimeline::MaxTotalMem
59     Записывает в ValueType значение EValueType::IntegerBytes
60     Вызывает SetName(LOCTEXT("TotalAllocatedMemoryMax_TrackName", "Total Allocated Memory (Max)"))
61     Вызывает SetDescription(LOCTEXT("TotalAllocatedMemoryMax_TrackDesc", "Maximum value per sample for the Total Allocated Memory"))
62     Вызывает SetColor(FLinearColor(1.0f, 0.25f, 1.0f, 1.0f))
63     Выходит из ближайшего цикла или switch — break;
66   Ветка ETimeline::MinLiveAllocs
68     Записывает в ValueType значение EValueType::IntegerCounter
69     Вызывает SetName(LOCTEXT("LiveAllocationCountMin_TrackName", "Live Allocation Count (Min)"))
70     Вызывает SetDescription(LOCTEXT("LiveAllocationCountMin_TrackDesc", "Minimum value per sample for the Live Allocation Count"))
71     Вызывает SetColor(FLinearColor(1.0f, 1.0f, 0.25f, 1.0f))
72     Выходит из ближайшего цикла или switch — break;
75   Ветка ETimeline::MaxLiveAllocs
77     Записывает в ValueType значение EValueType::IntegerCounter
78     Вызывает SetName(LOCTEXT("LiveAllocationCountMax_TrackName", "Live Allocation Count (Max)"))
79     Вызывает SetDescription(LOCTEXT("LiveAllocationCountMax_TrackDesc", "Maximum value per sample for the Live Allocation Count"))
80     Вызывает SetColor(FLinearColor(1.0f, 0.25f, 1.0f, 1.0f))
81     Выходит из ближайшего цикла или switch — break;
84   Ветка ETimeline::MinSwapMem
86     Записывает в ValueType значение EValueType::IntegerBytes
87     Вызывает SetName(LOCTEXT("TotalSwapMemoryMin_TrackName", "Total Swap Memory (Min)"))
88     Вызывает SetDescription(LOCTEXT("TotalSwapMemoryMin_TrackDesc", "Minimum value per sample for the Total Swap Memory"))
89     Вызывает SetColor(FLinearColor(0.0f, 0.5f, 1.0f, 1.0f))
90     Выходит из ближайшего цикла или switch — break;
93   Ветка ETimeline::MaxSwapMem
95     Записывает в ValueType значение EValueType::IntegerBytes
96     Вызывает SetName(LOCTEXT("TotalSwapMemoryMax_TrackName", "Total Swap Memory (Max)"))
97     Вызывает SetDescription(LOCTEXT("TotalSwapMemoryMax_TrackDesc", "Maximum value per sample for the Total Swap Memory"))
98     Вызывает SetColor(FLinearColor(1.0f, 0.25f, 1.0f, 1.0f))
99     Выходит из ближайшего цикла или switch — break;
102   Ветка ETimeline::MinCompressedSwapMem
104     Записывает в ValueType значение EValueType::IntegerBytes
105     Вызывает SetName(LOCTEXT("TotalCompressedSwapMemoryMin_TrackName", "Total Compressed Swap Memory (Min)"))
106     Вызывает SetDescription(LOCTEXT("TotalCompressedSwapMemoryMin_TrackDesc", "Minimum value per sample for the Total Compressed Swap Memory"))
107     Вызывает SetColor(FLinearColor(1.0f, 1.0f, 0.25f, 1.0f))
108     Выходит из ближайшего цикла или switch — break;
111   Ветка ETimeline::MaxCompressedSwapMem
113     Записывает в ValueType значение EValueType::IntegerBytes
114     Вызывает SetName(LOCTEXT("TotalCompressedSwapMemoryMax_TrackName", "Total Compressed Swap Memory (Max)"))
115     Вызывает SetDescription(LOCTEXT("TotalCompressedSwapMemoryMax_TrackDesc", "Maximum value per sample for the Total Compressed Swap Memory"))
116     Вызывает SetColor(FLinearColor(1.0f, 0.25f, 1.0f, 1.0f))
117     Выходит из ближайшего цикла или switch — break;
120   Ветка ETimeline::AllocEvents
122     Записывает в ValueType значение EValueType::IntegerCounter
123     Вызывает SetName(LOCTEXT("AllocEventCount_TrackName", "Alloc Event Count"))
124     Вызывает SetDescription(LOCTEXT("AllocEventCount_TrackDesc", "Number of alloc events per sample"))
125     Вызывает SetColor(FLinearColor(0.0f, 1.0f, 0.5f, 1.0f))
126     Выходит из ближайшего цикла или switch — break;
129   Ветка ETimeline::FreeEvents
131     Записывает в ValueType значение EValueType::IntegerCounter
132     Вызывает SetName(LOCTEXT("FreeEventCount_TrackName", "Free Event Count"))
133     Вызывает SetDescription(LOCTEXT("FreeEventCount_TrackDesc", "Number of free events per sample"))
134     Вызывает SetColor(FLinearColor(1.0f, 0.5f, 0.25f, 1.0f))
135     Выходит из ближайшего цикла или switch — break;
138   Ветка ETimeline::PageInEvents
140     Записывает в ValueType значение EValueType::IntegerCounter
141     Вызывает SetName(LOCTEXT("PageInEventCount_TrackName", "Page In Event Count"))
142     Вызывает SetDescription(LOCTEXT("PageInEventCount_TrackDesc", "Number of page in events per sample"))
143     Вызывает SetColor(FLinearColor(0.0f, 1.0f, 0.5f, 1.0f))
144     Выходит из ближайшего цикла или switch — break;
147   Ветка ETimeline::PageOutEvents
149     Записывает в ValueType значение EValueType::IntegerCounter
150     Вызывает SetName(LOCTEXT("PageOutEventCount_TrackName", "Page Out Event Count"))
151     Вызывает SetDescription(LOCTEXT("PageOutEventCount_TrackDesc", "Number of page out events per sample"))
152     Вызывает SetColor(FLinearColor(1.0f, 0.5f, 0.25f, 1.0f))
153     Выходит из ближайшего цикла или switch — break;
156   Ветка ETimeline::SwapFreeEvents
158     Записывает в ValueType значение EValueType::IntegerCounter
159     Вызывает SetName(LOCTEXT("SwapFreeEventCount_TrackName", "Swap Free Event Count"))
160     Вызывает SetDescription(LOCTEXT("SwapFreeEventCount_TrackDesc", "Number of swap free events per sample"))
161     Вызывает SetColor(FLinearColor(0.25f, 0.5f, 1.0f, 1.0f))
162     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-973844"></a>

## UE::Insights::MemoryProfiler::FAllocationsGraphSeries::FormatValue

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Tracks/AllocationsGraphSeries.cpp, строка 169 · function

```
FString UE::Insights::MemoryProfiler::FAllocationsGraphSeries::FormatValue(double Value) const
```

AST · строки 169–210

```
171 Если (ValueType == EValueType::IntegerBytes)
173   Объявляет — const int64 ValueInt64 = static_cast<int64>(Value);
174   Если (ValueInt64 == 0)
176     Возвращает TEXT("0")
179   Объявляет — double UnitValue;
180   Объявляет — const TCHAR* UnitText;
181   Вызывает FMemoryGraphTrack::GetUnit(EGraphTrackLabelUnit::Auto, FMath::Abs(Value), UnitValue, UnitText)
183   Объявляет — constexpr int32 DefaultDecimalDigitCount = 2;
185   Если (ValueInt64 < 0)
187     Объявляет — FString Auto = FMemoryGraphTrack::FormatValue(-Value, UnitValue, UnitText, DefaultDecimalDigitCount);
188     Возвращает FString::Printf(TEXT("-%s (%s bytes)"), *Auto, *FText::AsNumber(ValueInt64).ToString())
190   Иначе
192     Объявляет — FString Auto = FMemoryGraphTrack::FormatValue(Value, UnitValue, UnitText, DefaultDecimalDigitCount);
193     Возвращает FString::Printf(TEXT("%s (%s bytes)"), *Auto, *FText::AsNumber(ValueInt64).ToString())
196 Иначе
196   Если (ValueType == EValueType::IntegerCounter)
198     Объявляет — const int64 ValueInt64 = static_cast<int64>(Value);
199     Если (ValueInt64 == 0)
201       Возвращает TEXT("0")
204     Возвращает FText::AsNumber(ValueInt64).ToString()
206   Иначе
208     Возвращает FText::AsNumber(Value).ToString()
```

<a id="sym-973845"></a>

## UE::Insights::MemoryProfiler::FAllocationsGraphSeries::PreUpdate

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Tracks/AllocationsGraphSeries.cpp, строка 214 · function

```
void UE::Insights::MemoryProfiler::FAllocationsGraphSeries::PreUpdate(FGraphTrack & GraphTrack,const FTimingTrackViewport & Viewport)
```

AST · строки 214–318

```
216 Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> Session = FInsightsManager::Get()->GetSession();
217 Если (Session.IsValid())
219   Объявляет — const TraceServices::IAllocationsProvider* AllocationsProvider = TraceServices::ReadAllocationsProvider(*Session.Get());
220   Если (AllocationsProvider)
222     Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScope(*AllocationsProvider);
224     Объявляет — int32 StartIndex = -1;
225     Объявляет — int32 EndIndex = -1;
227     Вызывает AllocationsProvider->GetTimelineIndexRange(Viewport.GetStartTime(), Viewport.GetEndTime(), StartIndex, EndIndex)
229     Если (EndIndex >= 0)
231       Операция — --StartIndex
232       Операция — ++EndIndex
235     Объявляет — uint64 LocalMinValue = std::numeric_limits<uint64>::max();
236     Объявляет — uint64 LocalMaxValue = 0;
239     Объявляет — auto Callback64 = [&LocalMinValue, &LocalMaxValue](double Time, double Duration, uint64 Value) { if (Value < LocalMinValue) { LocalMinValue = Value; } if (Value > LocalMaxValue) { LocalMaxValue = Value; } };
250     Объявляет — auto Callback32 = [&LocalMinValue, &LocalMaxValue](double Time, double Duration, uint32 Value) { if (Value < LocalMinValue) { LocalMinValue = Value; } if (Value > LocalMaxValue) { LocalMaxValue = Value; } };
262     Операция — using ETimelineU32 = TraceServices::IAllocationsProvider::ETimelineU32;
263     Операция — using ETimelineU64 = TraceServices::IAllocationsProvider::ETimelineU64;
264     Выбор ветви — switch (Timeline)
266       Ветка ETimeline::MinTotalMem
267         Вызывает AllocationsProvider->EnumerateTimeline(ETimelineU64::MinTotalAllocatedMemory, StartIndex, EndIndex, Callback64)
268         Выходит из ближайшего цикла или switch — break;
269       Ветка ETimeline::MaxTotalMem
270         Вызывает AllocationsProvider->EnumerateTimeline(ETimelineU64::MaxTotalAllocatedMemory, StartIndex, EndIndex, Callback64)
271         Выходит из ближайшего цикла или switch — break;
272       Ветка ETimeline::MinLiveAllocs
273         Вызывает AllocationsProvider->EnumerateTimeline(ETimelineU32::MinLiveAllocations, StartIndex, EndIndex, Callback32)
274         Выходит из ближайшего цикла или switch — break;
275       Ветка ETimeline::MaxLiveAllocs
276         Вызывает AllocationsProvider->EnumerateTimeline(ETimelineU32::MaxLiveAllocations, StartIndex, EndIndex, Callback32)
277         Выходит из ближайшего цикла или switch — break;
278       Ветка ETimeline::MinSwapMem
279         Вызывает AllocationsProvider->EnumerateTimeline(ETimelineU64::MinTotalSwapMemory, StartIndex, EndIndex, Callback64)
280         Выходит из ближайшего цикла или switch — break;
281       Ветка ETimeline::MaxSwapMem
282         Вызывает AllocationsProvider->EnumerateTimeline(ETimelineU64::MaxTotalSwapMemory, StartIndex, EndIndex, Callback64)
283         Выходит из ближайшего цикла или switch — break;
284       Ветка ETimeline::MinCompressedSwapMem
285         Вызывает AllocationsProvider->EnumerateTimeline(ETimelineU64::MinTotalCompressedSwapMemory, StartIndex, EndIndex, Callback64)
286         Выходит из ближайшего цикла или switch — break;
287       Ветка ETimeline::MaxCompressedSwapMem
288         Вызывает AllocationsProvider->EnumerateTimeline(ETimelineU64::MaxTotalCompressedSwapMemory, StartIndex, EndIndex, Callback64)
289         Выходит из ближайшего цикла или switch — break;
290       Ветка ETimeline::AllocEvents
291         Вызывает AllocationsProvider->EnumerateTimeline(ETimelineU32::AllocEvents, StartIndex, EndIndex, Callback32)
292         Выходит из ближайшего цикла или switch — break;
293       Ветка ETimeline::FreeEvents
294         Вызывает AllocationsProvider->EnumerateTimeline(ETimelineU32::FreeEvents, StartIndex, EndIndex, Callback32)
295         Выходит из ближайшего цикла или switch — break;
296       Ветка ETimeline::PageInEvents
297         Вызывает AllocationsProvider->EnumerateTimeline(ETimelineU32::PageInEvents, StartIndex, EndIndex, Callback32)
298         Выходит из ближайшего цикла или switch — break;
299       Ветка ETimeline::PageOutEvents
300         Вызывает AllocationsProvider->EnumerateTimeline(ETimelineU32::PageOutEvents, StartIndex, EndIndex, Callback32)
301         Выходит из ближайшего цикла или switch — break;
302       Ветка ETimeline::SwapFreeEvents
303         Вызывает AllocationsProvider->EnumerateTimeline(ETimelineU32::SwapFreeEvents, StartIndex, EndIndex, Callback32)
304         Выходит из ближайшего цикла или switch — break;
307     Если (Timeline == ETimeline::FreeEvents)
310       Вызывает SetValueRange(-static_cast<double>(LocalMaxValue), -static_cast<double>(LocalMinValue))
312     Иначе
314       Вызывает SetValueRange(static_cast<double>(LocalMinValue), static_cast<double>(LocalMaxValue))
```

<a id="sym-973846"></a>

## UE::Insights::MemoryProfiler::FAllocationsGraphSeries::PreUpdate::__anon256e124c0102

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Tracks/AllocationsGraphSeries.cpp, строка 240 · function

```
UE::Insights::MemoryProfiler::FAllocationsGraphSeries::PreUpdate::__anon256e124c0102(double Time, double Duration, uint64 Value)
```

Лямбда AST · строки 240–249

```
239 Захват лямбды — [&LocalMinValue, &LocalMaxValue]
241 Если (Value < LocalMinValue)
243   Записывает в LocalMinValue значение Value
245 Если (Value > LocalMaxValue)
247   Записывает в LocalMaxValue значение Value
```

<a id="sym-973847"></a>

## UE::Insights::MemoryProfiler::FAllocationsGraphSeries::PreUpdate::__anon256e124c0202

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Tracks/AllocationsGraphSeries.cpp, строка 251 · function

```
UE::Insights::MemoryProfiler::FAllocationsGraphSeries::PreUpdate::__anon256e124c0202(double Time, double Duration, uint32 Value)
```

Лямбда AST · строки 251–260

```
250 Захват лямбды — [&LocalMinValue, &LocalMaxValue]
252 Если (Value < LocalMinValue)
254   Записывает в LocalMinValue значение Value
256 Если (Value > LocalMaxValue)
258   Записывает в LocalMaxValue значение Value
```

<a id="sym-973848"></a>

## UE::Insights::MemoryProfiler::FAllocationsGraphSeries::Update

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Tracks/AllocationsGraphSeries.cpp, строка 322 · function

```
void UE::Insights::MemoryProfiler::FAllocationsGraphSeries::Update(FGraphTrack & GraphTrack,const FTimingTrackViewport & Viewport)
```

AST · строки 322–418

```
324 Объявляет — FGraphTrackBuilder Builder(GraphTrack, *this, Viewport);
329 Объявляет — const float TopY = 4.0f;
330 Объявляет — const float BottomY = GraphTrack.GetHeight() - 4.0f;
332 Если (IsAutoZoomEnabled() && TopY < BottomY)
334   Вызывает UpdateAutoZoom(TopY, BottomY, GetMinValue(), GetMaxValue())
339 Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> Session = FInsightsManager::Get()->GetSession();
340 Если (Session.IsValid())
342   Объявляет — const TraceServices::IAllocationsProvider* AllocationsProvider = TraceServices::ReadAllocationsProvider(*Session.Get());
343   Если (AllocationsProvider)
345     Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScope(*AllocationsProvider);
347     Объявляет — int32 StartIndex = -1;
348     Объявляет — int32 EndIndex = -1;
350     Вызывает AllocationsProvider->GetTimelineIndexRange(Viewport.GetStartTime(), Viewport.GetEndTime(), StartIndex, EndIndex)
352     Если (EndIndex >= 0)
354       Операция — --StartIndex
355       Операция — ++EndIndex
358     Объявляет — auto Callback64 = [&Builder](double Time, double Duration, uint64 Value) { Builder.AddEvent(Time, Duration, static_cast<double>(Value)); };
362     Объявляет — auto Callback32 = [&Builder](double Time, double Duration, uint32 Value) { Builder.AddEvent(Time, Duration, static_cast<double>(Value)); };
366     Объявляет — auto Callback32Negative = [&Builder](double Time, double Duration, uint32 Value) { // Shows FreeEvents as negative values in order to be displayed on same graph as AllocEvents. Builder.AddEvent(Time, Duration, -static_cast<double>(Value)); };
372     Операция — using ETimelineU32 = TraceServices::IAllocationsProvider::ETimelineU32;
373     Операция — using ETimelineU64 = TraceServices::IAllocationsProvider::ETimelineU64;
374     Выбор ветви — switch (Timeline)
376       Ветка ETimeline::MinTotalMem
377         Вызывает AllocationsProvider->EnumerateTimeline(ETimelineU64::MinTotalAllocatedMemory, StartIndex, EndIndex, Callback64)
378         Выходит из ближайшего цикла или switch — break;
379       Ветка ETimeline::MaxTotalMem
380         Вызывает AllocationsProvider->EnumerateTimeline(ETimelineU64::MaxTotalAllocatedMemory, StartIndex, EndIndex, Callback64)
381         Выходит из ближайшего цикла или switch — break;
382       Ветка ETimeline::MinLiveAllocs
383         Вызывает AllocationsProvider->EnumerateTimeline(ETimelineU32::MinLiveAllocations, StartIndex, EndIndex, Callback32)
384         Выходит из ближайшего цикла или switch — break;
385       Ветка ETimeline::MaxLiveAllocs
386         Вызывает AllocationsProvider->EnumerateTimeline(ETimelineU32::MaxLiveAllocations, StartIndex, EndIndex, Callback32)
387         Выходит из ближайшего цикла или switch — break;
388       Ветка ETimeline::MinSwapMem
389         Вызывает AllocationsProvider->EnumerateTimeline(ETimelineU64::MinTotalSwapMemory, StartIndex, EndIndex, Callback64)
390         Выходит из ближайшего цикла или switch — break;
391       Ветка ETimeline::MaxSwapMem
392         Вызывает AllocationsProvider->EnumerateTimeline(ETimelineU64::MaxTotalSwapMemory, StartIndex, EndIndex, Callback64)
393         Выходит из ближайшего цикла или switch — break;
394       Ветка ETimeline::MinCompressedSwapMem
395         Вызывает AllocationsProvider->EnumerateTimeline(ETimelineU64::MinTotalCompressedSwapMemory, StartIndex, EndIndex, Callback64)
396         Выходит из ближайшего цикла или switch — break;
397       Ветка ETimeline::MaxCompressedSwapMem
398         Вызывает AllocationsProvider->EnumerateTimeline(ETimelineU64::MaxTotalCompressedSwapMemory, StartIndex, EndIndex, Callback64)
399         Выходит из ближайшего цикла или switch — break;
400       Ветка ETimeline::AllocEvents
401         Вызывает AllocationsProvider->EnumerateTimeline(ETimelineU32::AllocEvents, StartIndex, EndIndex, Callback32)
402         Выходит из ближайшего цикла или switch — break;
403       Ветка ETimeline::FreeEvents
404         Вызывает AllocationsProvider->EnumerateTimeline(ETimelineU32::FreeEvents, StartIndex, EndIndex, Callback32Negative)
405         Выходит из ближайшего цикла или switch — break;
406       Ветка ETimeline::PageInEvents
407         Вызывает AllocationsProvider->EnumerateTimeline(ETimelineU32::PageInEvents, StartIndex, EndIndex, Callback32)
408         Выходит из ближайшего цикла или switch — break;
409       Ветка ETimeline::PageOutEvents
410         Вызывает AllocationsProvider->EnumerateTimeline(ETimelineU32::PageOutEvents, StartIndex, EndIndex, Callback32Negative)
411         Выходит из ближайшего цикла или switch — break;
412       Ветка ETimeline::SwapFreeEvents
413         Вызывает AllocationsProvider->EnumerateTimeline(ETimelineU32::SwapFreeEvents, StartIndex, EndIndex, Callback32)
414         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-973849"></a>

## UE::Insights::MemoryProfiler::FAllocationsGraphSeries::Update::__anon256e124c0302

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Tracks/AllocationsGraphSeries.cpp, строка 359 · function

```
UE::Insights::MemoryProfiler::FAllocationsGraphSeries::Update::__anon256e124c0302(double Time, double Duration, uint64 Value)
```

Лямбда AST · строки 359–361

```
358 Захват лямбды — [&Builder]
360 Вызывает Builder.AddEvent(Time, Duration, static_cast<double>(Value))
```

<a id="sym-973850"></a>

## UE::Insights::MemoryProfiler::FAllocationsGraphSeries::Update::__anon256e124c0402

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Tracks/AllocationsGraphSeries.cpp, строка 363 · function

```
UE::Insights::MemoryProfiler::FAllocationsGraphSeries::Update::__anon256e124c0402(double Time, double Duration, uint32 Value)
```

Лямбда AST · строки 363–365

```
362 Захват лямбды — [&Builder]
364 Вызывает Builder.AddEvent(Time, Duration, static_cast<double>(Value))
```

<a id="sym-973851"></a>

## UE::Insights::MemoryProfiler::FAllocationsGraphSeries::Update::__anon256e124c0502

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Tracks/AllocationsGraphSeries.cpp, строка 367 · function

```
UE::Insights::MemoryProfiler::FAllocationsGraphSeries::Update::__anon256e124c0502(double Time, double Duration, uint32 Value)
```

Лямбда AST · строки 367–370

```
366 Захват лямбды — [&Builder]
369 Вызывает Builder.AddEvent(Time, Duration, -static_cast<double>(Value))
```

<a id="sym-973852"></a>

## UE::Insights::MemoryProfiler::FAllocationsGraphSeries::FAllocationsGraphSeries

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Tracks/AllocationsGraphSeries.h, строка 48 · prototype

```
UE::Insights::MemoryProfiler::FAllocationsGraphSeries::FAllocationsGraphSeries(ETimeline InTimeline)
```

Реализация для этой записи пока не установлена.

<a id="sym-973853"></a>

## UE::Insights::MemoryProfiler::FAllocationsGraphSeries::~FAllocationsGraphSeries

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Tracks/AllocationsGraphSeries.h, строка 49 · prototype

```
UE::Insights::MemoryProfiler::FAllocationsGraphSeries::~FAllocationsGraphSeries()
```

[Разбор связанной реализации](symbols-0974.md#sym-973842)

<a id="sym-973854"></a>

## UE::Insights::MemoryProfiler::FAllocationsGraphSeries::FormatValue

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Tracks/AllocationsGraphSeries.h, строка 51 · prototype

```
FString UE::Insights::MemoryProfiler::FAllocationsGraphSeries::FormatValue(double Value) const
```

[Разбор связанной реализации](symbols-0974.md#sym-973844)

<a id="sym-973855"></a>

## UE::Insights::MemoryProfiler::FAllocationsGraphSeries::PreUpdate

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Tracks/AllocationsGraphSeries.h, строка 52 · prototype

```
void UE::Insights::MemoryProfiler::FAllocationsGraphSeries::PreUpdate(FGraphTrack & GraphTrack,const FTimingTrackViewport & Viewport)
```

[Разбор связанной реализации](symbols-0974.md#sym-973845)

<a id="sym-973856"></a>

## UE::Insights::MemoryProfiler::FAllocationsGraphSeries::Update

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Tracks/AllocationsGraphSeries.h, строка 53 · prototype

```
void UE::Insights::MemoryProfiler::FAllocationsGraphSeries::Update(FGraphTrack & GraphTrack,const FTimingTrackViewport & Viewport)
```

[Разбор связанной реализации](symbols-0974.md#sym-973848)

<a id="sym-973857"></a>

## UE::Insights::MemoryProfiler::FAllocationsGraphSeries::GetTimeline

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Tracks/AllocationsGraphSeries.h, строка 55 · function

```
ETimeline UE::Insights::MemoryProfiler::FAllocationsGraphSeries::GetTimeline() const
```

AST · строки 55–55

```
55 Возвращает Timeline
```

<a id="sym-973858"></a>

## UE::Insights::MemoryProfiler::FAllocationsGraphSeries::Initialize

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Tracks/AllocationsGraphSeries.h, строка 58 · prototype

```
void UE::Insights::MemoryProfiler::FAllocationsGraphSeries::Initialize()
```

[Разбор связанной реализации](symbols-0974.md#sym-973843)

<a id="sym-973859"></a>

## UE::Insights::MemoryProfiler::INSIGHTS_IMPLEMENT_RTTI

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Tracks/MemTagGraphSeries.cpp, строка 27 · function

```
UE::Insights::MemoryProfiler::INSIGHTS_IMPLEMENT_RTTI(FMemTagGraphSeries)
```

Границы Ctags · строки 27–38

```
36 Вызывает SetName(TEXT("LLM Tag"))
37 Вызывает SetDescription(TEXT("Low Level Memory Tag"))
```

<a id="sym-973860"></a>

## UE::Insights::MemoryProfiler::FMemTagGraphSeries::~FMemTagGraphSeries

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Tracks/MemTagGraphSeries.cpp, строка 42 · function

```
UE::Insights::MemoryProfiler::FMemTagGraphSeries::~FMemTagGraphSeries()
```

AST · строки 42–44

```
43 Пустое тело функции.
```

<a id="sym-973861"></a>

## UE::Insights::MemoryProfiler::FMemTagGraphSeries::HasHighThresholdValue

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Tracks/MemTagGraphSeries.cpp, строка 48 · function

```
bool UE::Insights::MemoryProfiler::FMemTagGraphSeries::HasHighThresholdValue() const
```

Возвращает результат std::isfinite с аргументами HighThresholdValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–51

```
50 Возвращает std::isfinite(HighThresholdValue)
```

<a id="sym-973862"></a>

## UE::Insights::MemoryProfiler::FMemTagGraphSeries::GetHighThresholdValue

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Tracks/MemTagGraphSeries.cpp, строка 55 · function

```
double UE::Insights::MemoryProfiler::FMemTagGraphSeries::GetHighThresholdValue() const
```

AST · строки 55–58

```
57 Возвращает HighThresholdValue
```

<a id="sym-973863"></a>

## UE::Insights::MemoryProfiler::FMemTagGraphSeries::SetHighThresholdValue

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Tracks/MemTagGraphSeries.cpp, строка 62 · function

```
void UE::Insights::MemoryProfiler::FMemTagGraphSeries::SetHighThresholdValue(double InValue)
```

AST · строки 62–66

```
64 Записывает в HighThresholdValue значение InValue
65 Вызывает SetAutoZoomDirty()
```

<a id="sym-973864"></a>

## UE::Insights::MemoryProfiler::FMemTagGraphSeries::ResetHighThresholdValue

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Tracks/MemTagGraphSeries.cpp, строка 70 · function

```
void UE::Insights::MemoryProfiler::FMemTagGraphSeries::ResetHighThresholdValue()
```

AST · строки 70–74

```
72 Записывает в HighThresholdValue значение +std::numeric_limits<double>::infinity()
73 Вызывает SetAutoZoomDirty()
```

<a id="sym-973865"></a>

## UE::Insights::MemoryProfiler::FMemTagGraphSeries::HasLowThresholdValue

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Tracks/MemTagGraphSeries.cpp, строка 78 · function

```
bool UE::Insights::MemoryProfiler::FMemTagGraphSeries::HasLowThresholdValue() const
```

Возвращает результат std::isfinite с аргументами LowThresholdValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–81

```
80 Возвращает std::isfinite(LowThresholdValue)
```

<a id="sym-973866"></a>

## UE::Insights::MemoryProfiler::FMemTagGraphSeries::GetLowThresholdValue

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Tracks/MemTagGraphSeries.cpp, строка 85 · function

```
double UE::Insights::MemoryProfiler::FMemTagGraphSeries::GetLowThresholdValue() const
```

AST · строки 85–88

```
87 Возвращает LowThresholdValue
```

<a id="sym-973867"></a>

## UE::Insights::MemoryProfiler::FMemTagGraphSeries::SetLowThresholdValue

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Tracks/MemTagGraphSeries.cpp, строка 92 · function

```
void UE::Insights::MemoryProfiler::FMemTagGraphSeries::SetLowThresholdValue(double InValue)
```

AST · строки 92–96

```
94 Записывает в LowThresholdValue значение InValue
95 Вызывает SetAutoZoomDirty()
```

<a id="sym-973868"></a>

## UE::Insights::MemoryProfiler::FMemTagGraphSeries::ResetLowThresholdValue

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Tracks/MemTagGraphSeries.cpp, строка 100 · function

```
void UE::Insights::MemoryProfiler::FMemTagGraphSeries::ResetLowThresholdValue()
```

AST · строки 100–104

```
102 Записывает в LowThresholdValue значение -std::numeric_limits<double>::infinity()
103 Вызывает SetAutoZoomDirty()
```

<a id="sym-973869"></a>

## UE::Insights::MemoryProfiler::FMemTagGraphSeries::FormatValue

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Tracks/MemTagGraphSeries.cpp, строка 108 · function

```
FString UE::Insights::MemoryProfiler::FMemTagGraphSeries::FormatValue(double Value) const
```

AST · строки 108–132

```
110 Объявляет — const int64 ValueInt64 = static_cast<int64>(Value);
111 Если (ValueInt64 == 0)
113   Возвращает TEXT("0")
116 Объявляет — double UnitValue;
117 Объявляет — const TCHAR* UnitText;
118 Вызывает FMemoryGraphTrack::GetUnit(EGraphTrackLabelUnit::Auto, FMath::Abs(Value), UnitValue, UnitText)
120 Объявляет — constexpr int32 DefaultDecimalDigitCount = 2;
122 Если (ValueInt64 < 0)
124   Объявляет — FString Auto = FMemoryGraphTrack::FormatValue(-Value, UnitValue, UnitText, DefaultDecimalDigitCount);
125   Возвращает FString::Printf(TEXT("-%s (%s bytes)"), *Auto, *FText::AsNumber(ValueInt64).ToString())
127 Иначе
129   Объявляет — FString Auto = FMemoryGraphTrack::FormatValue(Value, UnitValue, UnitText, DefaultDecimalDigitCount);
130   Возвращает FString::Printf(TEXT("%s (%s bytes)"), *Auto, *FText::AsNumber(ValueInt64).ToString())
```

<a id="sym-973870"></a>

## UE::Insights::MemoryProfiler::FMemTagGraphSeries::PreUpdate

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Tracks/MemTagGraphSeries.cpp, строка 136 · function

```
void UE::Insights::MemoryProfiler::FMemTagGraphSeries::PreUpdate(FGraphTrack & GraphTrack,const FTimingTrackViewport & Viewport)
```

AST · строки 136–164

```
138 Объявляет — double LocalMinValue = +std::numeric_limits<double>::infinity();
139 Объявляет — double LocalMaxValue = -std::numeric_limits<double>::infinity();
141 Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> Session = FInsightsManager::Get()->GetSession();
142 Если (Session.IsValid())
144   Объявляет — const TraceServices::IMemoryProvider* MemoryProvider = TraceServices::ReadMemoryProvider(*Session.Get());
145   Если (MemoryProvider)
147     Объявляет — TraceServices::FProviderReadScopeLock _(*MemoryProvider);
149     Объявляет — const uint64 TotalSampleCount = MemoryProvider->GetTagSampleCount(TrackerId, TagId);
150     Если (TotalSampleCount > 0)
153       Вызывает MemoryProvider->EnumerateTagSamples(TrackerId, TagId, Viewport.GetStartTime(), Viewport.GetEndTime(), true, [&LocalMinValue, &LocalMaxValue](double Time, double Duration, const TraceServices::FMemoryTagSample& Sample) { const double Value = static_cast<double>(Sample.Value); ExpandRange(LocalMinValue, LocalMaxValue, Value); })
163 Вызывает SetValueRange(LocalMinValue, LocalMaxValue)
```

<a id="sym-973871"></a>

## UE::Insights::MemoryProfiler::FMemTagGraphSeries::PreUpdate::__anon0a0df7ae0102

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Tracks/MemTagGraphSeries.cpp, строка 155 · function

```
UE::Insights::MemoryProfiler::FMemTagGraphSeries::PreUpdate::__anon0a0df7ae0102(double Time, double Duration, const TraceServices::FMemoryTagSample& Sample)
```

Лямбда AST · строки 155–158

```
154 Захват лямбды — [&LocalMinValue, &LocalMaxValue]
156 Объявляет — const double Value = static_cast<double>(Sample.Value);
157 Вызывает ExpandRange(LocalMinValue, LocalMaxValue, Value)
```

<a id="sym-973872"></a>

## UE::Insights::MemoryProfiler::FMemTagGraphSeries::Update

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Tracks/MemTagGraphSeries.cpp, строка 168 · function

```
void UE::Insights::MemoryProfiler::FMemTagGraphSeries::Update(FGraphTrack & GraphTrack,const FTimingTrackViewport & Viewport)
```

AST · строки 168–226

```
170 Объявляет — FGraphTrackBuilder Builder(GraphTrack, *this, Viewport);
175 Объявляет — const float TopY = 4.0f;
176 Объявляет — const float BottomY = GraphTrack.GetHeight() - 4.0f;
178 Если (IsAutoZoomEnabled() && TopY < BottomY)
180   Объявляет — double ZoomMinValue = GetMinValue();
181   Объявляет — double ZoomMaxValue = GetMaxValue();
183   Объявляет — bool bAutoZoomIncludesBaseline = GraphTrack.IsAnyOptionEnabled(EGraphOptions::AutoZoomIncludesBaseline);
184   Если (bAutoZoomIncludesBaseline)
186     Вызывает ExpandRange(ZoomMinValue, ZoomMaxValue, 0.0)
189   Объявляет — bool bAutoZoomIncludesThresholds = GraphTrack.IsAnyOptionEnabled(EGraphOptions::AutoZoomIncludesThresholds);
190   Если (bAutoZoomIncludesThresholds)
192     Если (HasHighThresholdValue())
194       Вызывает ExpandRange(ZoomMinValue, ZoomMaxValue, GetHighThresholdValue())
196     Если (HasLowThresholdValue())
198       Вызывает ExpandRange(ZoomMinValue, ZoomMaxValue, GetLowThresholdValue())
202   Вызывает UpdateAutoZoom(TopY, BottomY, ZoomMinValue, ZoomMaxValue)
207 Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> Session = FInsightsManager::Get()->GetSession();
208 Если (Session.IsValid())
210   Объявляет — const TraceServices::IMemoryProvider* MemoryProvider = TraceServices::ReadMemoryProvider(*Session.Get());
211   Если (MemoryProvider)
213     Объявляет — TraceServices::FProviderReadScopeLock _(*MemoryProvider);
215     Объявляет — const uint64 TotalSampleCount = MemoryProvider->GetTagSampleCount(TrackerId, TagId);
216     Если (TotalSampleCount > 0)
218       Вызывает MemoryProvider->EnumerateTagSamples(TrackerId, TagId, Viewport.GetStartTime(), Viewport.GetEndTime(), true, [this, &Builder](double Time, double Duration, const TraceServices::FMemoryTagSample& Sample) { Builder.AddEvent(Time, Duration, static_cast<double>(Sample.Value)); })
```

<a id="sym-973873"></a>

## UE::Insights::MemoryProfiler::FMemTagGraphSeries::Update::__anon0a0df7ae0202

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Tracks/MemTagGraphSeries.cpp, строка 220 · function

```
UE::Insights::MemoryProfiler::FMemTagGraphSeries::Update::__anon0a0df7ae0202(double Time, double Duration, const TraceServices::FMemoryTagSample& Sample)
```

Лямбда AST · строки 220–222

```
219 Захват лямбды — [this, &Builder]
221 Вызывает Builder.AddEvent(Time, Duration, static_cast<double>(Sample.Value))
```

<a id="sym-973874"></a>

## UE::Insights::MemoryProfiler::FMemTagGraphSeries::FMemTagGraphSeries

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Tracks/MemTagGraphSeries.h, строка 22 · prototype

```
UE::Insights::MemoryProfiler::FMemTagGraphSeries::FMemTagGraphSeries(FMemoryTrackerId InTrackerId,FMemoryTagSetId InTagSetId,FMemoryTagId InTagId)
```

Реализация для этой записи пока не установлена.

<a id="sym-973875"></a>

## UE::Insights::MemoryProfiler::FMemTagGraphSeries::~FMemTagGraphSeries

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Tracks/MemTagGraphSeries.h, строка 23 · prototype

```
UE::Insights::MemoryProfiler::FMemTagGraphSeries::~FMemTagGraphSeries()
```

[Разбор связанной реализации](symbols-0974.md#sym-973860)

<a id="sym-973876"></a>

## UE::Insights::MemoryProfiler::FMemTagGraphSeries::HasHighThresholdValue

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Tracks/MemTagGraphSeries.h, строка 25 · prototype

```
bool UE::Insights::MemoryProfiler::FMemTagGraphSeries::HasHighThresholdValue() const
```

[Разбор связанной реализации](symbols-0974.md#sym-973861)

<a id="sym-973877"></a>

## UE::Insights::MemoryProfiler::FMemTagGraphSeries::GetHighThresholdValue

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Tracks/MemTagGraphSeries.h, строка 26 · prototype

```
double UE::Insights::MemoryProfiler::FMemTagGraphSeries::GetHighThresholdValue() const
```

[Разбор связанной реализации](symbols-0974.md#sym-973862)

<a id="sym-973878"></a>

## UE::Insights::MemoryProfiler::FMemTagGraphSeries::SetHighThresholdValue

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Tracks/MemTagGraphSeries.h, строка 27 · prototype

```
void UE::Insights::MemoryProfiler::FMemTagGraphSeries::SetHighThresholdValue(double InValue)
```

[Разбор связанной реализации](symbols-0974.md#sym-973863)

<a id="sym-973879"></a>

## UE::Insights::MemoryProfiler::FMemTagGraphSeries::ResetHighThresholdValue

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Tracks/MemTagGraphSeries.h, строка 28 · prototype

```
void UE::Insights::MemoryProfiler::FMemTagGraphSeries::ResetHighThresholdValue()
```

[Разбор связанной реализации](symbols-0974.md#sym-973864)

<a id="sym-973880"></a>

## UE::Insights::MemoryProfiler::FMemTagGraphSeries::HasLowThresholdValue

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Tracks/MemTagGraphSeries.h, строка 30 · prototype

```
bool UE::Insights::MemoryProfiler::FMemTagGraphSeries::HasLowThresholdValue() const
```

[Разбор связанной реализации](symbols-0974.md#sym-973865)

<a id="sym-973881"></a>

## UE::Insights::MemoryProfiler::FMemTagGraphSeries::GetLowThresholdValue

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Tracks/MemTagGraphSeries.h, строка 31 · prototype

```
double UE::Insights::MemoryProfiler::FMemTagGraphSeries::GetLowThresholdValue() const
```

[Разбор связанной реализации](symbols-0974.md#sym-973866)

<a id="sym-973882"></a>

## UE::Insights::MemoryProfiler::FMemTagGraphSeries::SetLowThresholdValue

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Tracks/MemTagGraphSeries.h, строка 32 · prototype

```
void UE::Insights::MemoryProfiler::FMemTagGraphSeries::SetLowThresholdValue(double InValue)
```

[Разбор связанной реализации](symbols-0974.md#sym-973867)

<a id="sym-973883"></a>

## UE::Insights::MemoryProfiler::FMemTagGraphSeries::ResetLowThresholdValue

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Tracks/MemTagGraphSeries.h, строка 33 · prototype

```
void UE::Insights::MemoryProfiler::FMemTagGraphSeries::ResetLowThresholdValue()
```

[Разбор связанной реализации](symbols-0974.md#sym-973868)

<a id="sym-973884"></a>

## UE::Insights::MemoryProfiler::FMemTagGraphSeries::FormatValue

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Tracks/MemTagGraphSeries.h, строка 35 · prototype

```
FString UE::Insights::MemoryProfiler::FMemTagGraphSeries::FormatValue(double Value) const
```

[Разбор связанной реализации](symbols-0974.md#sym-973869)

<a id="sym-973885"></a>

## UE::Insights::MemoryProfiler::FMemTagGraphSeries::PreUpdate

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Tracks/MemTagGraphSeries.h, строка 36 · prototype

```
void UE::Insights::MemoryProfiler::FMemTagGraphSeries::PreUpdate(FGraphTrack & GraphTrack,const FTimingTrackViewport & Viewport)
```

[Разбор связанной реализации](symbols-0974.md#sym-973870)

<a id="sym-973886"></a>

## UE::Insights::MemoryProfiler::FMemTagGraphSeries::Update

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Tracks/MemTagGraphSeries.h, строка 37 · prototype

```
void UE::Insights::MemoryProfiler::FMemTagGraphSeries::Update(FGraphTrack & GraphTrack,const FTimingTrackViewport & Viewport)
```

[Разбор связанной реализации](symbols-0974.md#sym-973872)

<a id="sym-973887"></a>

## UE::Insights::MemoryProfiler::FMemTagGraphSeries::GetTrackerId

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Tracks/MemTagGraphSeries.h, строка 39 · function

```
FMemoryTrackerId UE::Insights::MemoryProfiler::FMemTagGraphSeries::GetTrackerId() const
```

AST · строки 39–39

```
39 Возвращает TrackerId
```

<a id="sym-973888"></a>

## UE::Insights::MemoryProfiler::FMemTagGraphSeries::GetTagSetId

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Tracks/MemTagGraphSeries.h, строка 40 · function

```
FMemoryTagSetId UE::Insights::MemoryProfiler::FMemTagGraphSeries::GetTagSetId() const
```

AST · строки 40–40

```
40 Возвращает TagSetId
```

<a id="sym-973889"></a>

## UE::Insights::MemoryProfiler::FMemTagGraphSeries::GetTagId

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Tracks/MemTagGraphSeries.h, строка 41 · function

```
FMemoryTagId UE::Insights::MemoryProfiler::FMemTagGraphSeries::GetTagId() const
```

AST · строки 41–41

```
41 Возвращает TagId
```

<a id="sym-973890"></a>

## UE::Insights::MemoryProfiler::INSIGHTS_IMPLEMENT_RTTI

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Tracks/MemoryGraphSeries.cpp, строка 12 · function

```
UE::Insights::MemoryProfiler::INSIGHTS_IMPLEMENT_RTTI(FMemoryGraphSeries)
```

Границы Ctags · строки 12–25

```
18 Объявляет — const int64 ValueInt64 = static_cast<int64>(Value);
19 Если (ValueInt64 == 0)
21   Возвращает TEXT("0")
24 Возвращает FText::AsNumber(ValueInt64).ToString()
```

<a id="sym-973891"></a>

## UE::Insights::MemoryProfiler::FMemoryGraphSeries::ExpandRange

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Tracks/MemoryGraphSeries.cpp, строка 29 · function

```
void UE::Insights::MemoryProfiler::FMemoryGraphSeries::ExpandRange(double & InOutMinValue,double & InOutMaxValue,double InValue)
```

AST · строки 29–39

```
31 Если (InValue < InOutMinValue)
33   Записывает в InOutMinValue значение InValue
35 Если (InValue > InOutMaxValue)
37   Записывает в InOutMaxValue значение InValue
```

<a id="sym-973892"></a>

## UE::Insights::MemoryProfiler::FMemoryGraphSeries::FMemoryGraphSeries

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Tracks/MemoryGraphSeries.h, строка 19 · function

```
UE::Insights::MemoryProfiler::FMemoryGraphSeries::FMemoryGraphSeries()
```

AST · строки 19–21

```
20 Пустое тело функции.
```

<a id="sym-973893"></a>

## UE::Insights::MemoryProfiler::FMemoryGraphSeries::~FMemoryGraphSeries

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Tracks/MemoryGraphSeries.h, строка 22 · prototype

```
UE::Insights::MemoryProfiler::FMemoryGraphSeries::~FMemoryGraphSeries()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-973894"></a>

## UE::Insights::MemoryProfiler::FMemoryGraphSeries::FormatValue

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Tracks/MemoryGraphSeries.h, строка 24 · prototype

```
FString UE::Insights::MemoryProfiler::FMemoryGraphSeries::FormatValue(double Value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-973895"></a>

## UE::Insights::MemoryProfiler::FMemoryGraphSeries::PreUpdate

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Tracks/MemoryGraphSeries.h, строка 25 · prototype

```
void UE::Insights::MemoryProfiler::FMemoryGraphSeries::PreUpdate(FGraphTrack & GraphTrack,const FTimingTrackViewport & Viewport)
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-973896"></a>

## UE::Insights::MemoryProfiler::FMemoryGraphSeries::Update

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Tracks/MemoryGraphSeries.h, строка 26 · prototype

```
void UE::Insights::MemoryProfiler::FMemoryGraphSeries::Update(FGraphTrack & GraphTrack,const FTimingTrackViewport & Viewport)
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-973897"></a>

## UE::Insights::MemoryProfiler::FMemoryGraphSeries::GetMinValue

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Tracks/MemoryGraphSeries.h, строка 28 · function

```
double UE::Insights::MemoryProfiler::FMemoryGraphSeries::GetMinValue() const
```

AST · строки 28–28

```
28 Возвращает MinValue
```

<a id="sym-973898"></a>

## UE::Insights::MemoryProfiler::FMemoryGraphSeries::GetMaxValue

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Tracks/MemoryGraphSeries.h, строка 29 · function

```
double UE::Insights::MemoryProfiler::FMemoryGraphSeries::GetMaxValue() const
```

AST · строки 29–29

```
29 Возвращает MaxValue
```

<a id="sym-973899"></a>

## UE::Insights::MemoryProfiler::FMemoryGraphSeries::SetValueRange

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Tracks/MemoryGraphSeries.h, строка 30 · function

```
void UE::Insights::MemoryProfiler::FMemoryGraphSeries::SetValueRange(double Min,double Max)
```

AST · строки 30–30

```
30 Записывает в MinValue значение Min
30 Записывает в MaxValue значение Max
```

<a id="sym-973900"></a>

## UE::Insights::MemoryProfiler::FMemoryGraphSeries::ExpandRange

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Tracks/MemoryGraphSeries.h, строка 33 · prototype

```
void UE::Insights::MemoryProfiler::FMemoryGraphSeries::ExpandRange(double & InOutMinValue,double & InOutMaxValue,double InValue)
```

[Разбор связанной реализации](symbols-0974.md#sym-973891)

<a id="sym-973901"></a>

## UE::Insights::MemoryProfiler::INSIGHTS_IMPLEMENT_RTTI

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Tracks/MemoryGraphTrack.cpp, строка 34 · function

```
UE::Insights::MemoryProfiler::INSIGHTS_IMPLEMENT_RTTI(FMemoryGraphTrack)
```

Границы Ctags · строки 34–62

```
42 Обновляет EnabledOptions операцией = //EGraphOptions::ShowDebugInfo | //EGraphOptions::ShowPoints | с EGraphOptions::ShowPointsWithBorder | EGraphOptions::ShowLines | EGraphOptions::ShowPolygon | EGraphOptions::UseEventDuration | //EGraphOptions::ShowBars | //EGraphOptions::ShowBaseline | //EGraphOptions::ShowThresholds | EGraphOptions::ShowVerticalAxisGrid | EGraphOptions::ShowHeader | EGraphOptions::None
57 Цикл — for (uint32 Mode = 0; Mode < static_cast<uint32>(EMemoryTrackHeightMode::Count); ++Mode)
59   Вызывает SetAvailableTrackHeight(static_cast<EMemoryTrackHeightMode>(Mode), 100.0f * static_cast<float>(Mode + 1))
61 Вызывает SetHeight(200.0f)
```

<a id="sym-973902"></a>

## UE::Insights::MemoryProfiler::FMemoryGraphTrack::ResetDefaultValueRange

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Tracks/MemoryGraphTrack.cpp, строка 66 · function

```
void UE::Insights::MemoryProfiler::FMemoryGraphTrack::ResetDefaultValueRange()
```

AST · строки 66–70

```
68 Записывает в DefaultMinValue значение +std::numeric_limits<double>::infinity()
69 Записывает в DefaultMaxValue значение -std::numeric_limits<double>::infinity()
```

<a id="sym-973903"></a>

## UE::Insights::MemoryProfiler::FMemoryGraphTrack::~FMemoryGraphTrack

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Tracks/MemoryGraphTrack.cpp, строка 74 · function

```
UE::Insights::MemoryProfiler::FMemoryGraphTrack::~FMemoryGraphTrack()
```

AST · строки 74–76

```
75 Пустое тело функции.
```

<a id="sym-973904"></a>

## UE::Insights::MemoryProfiler::ExpandRange

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Tracks/MemoryGraphTrack.cpp, строка 80 · function

```
void UE::Insights::MemoryProfiler::ExpandRange(double & InOutMinValue,double & InOutMaxValue,double InValue)
```

AST · строки 80–90

```
82 Если (InValue < InOutMinValue)
84   Записывает в InOutMinValue значение InValue
86 Если (InValue > InOutMaxValue)
88   Записывает в InOutMaxValue значение InValue
```

<a id="sym-973905"></a>

## UE::Insights::MemoryProfiler::FMemoryGraphTrack::Update

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Tracks/MemoryGraphTrack.cpp, строка 94 · function

```
void UE::Insights::MemoryProfiler::FMemoryGraphTrack::Update(const ITimingTrackUpdateContext & Context)
```

AST · строки 94–205

```
96 Вызывает FGraphTrack::Update(Context)
98 Объявляет — const bool bIsEntireGraphTrackDirty = IsDirty() || Context.GetViewport().IsHorizontalViewportDirty();
99 Объявляет — bool bNeedsUpdate = bIsEntireGraphTrackDirty;
101 Если (!bNeedsUpdate)
103   Перебор — for (TSharedPtr<FGraphSeries>& Series : AllSeries)
105     Если (Series->IsVisible() && Series->IsDirty())
108       Записывает в bNeedsUpdate значение true
109       Выходит из ближайшего цикла или switch — break;
114 Если (bNeedsUpdate)
116   Вызывает ClearDirtyFlag()
118   Записывает в NumAddedEvents значение 0
120   Объявляет — const FTimingTrackViewport& Viewport = Context.GetViewport();
122   Записывает в AllSeriesMinValue значение DefaultMinValue
123   Записывает в AllSeriesMaxValue значение DefaultMaxValue
125   Если (IsAnyOptionEnabled(EGraphOptions::AutoZoomIncludesBaseline))
127     Вызывает ExpandRange(AllSeriesMinValue, AllSeriesMaxValue, 0.0)
130   Перебор — for (TSharedPtr<FGraphSeries>& Series : AllSeries)
132     Если (Series->IsVisible() && Series->Is<FMemoryGraphSeries>())
135       Объявляет — FMemoryGraphSeries& MemorySeries = Series->As<FMemoryGraphSeries>();
137       Если (bIsEntireGraphTrackDirty || MemorySeries.IsDirty())
139         Вызывает MemorySeries.PreUpdate(*this, Viewport)
142       Объявляет — const double SeriesMinValue = MemorySeries.GetMinValue();
143       Объявляет — const double SeriesMaxValue = MemorySeries.GetMaxValue();
144       Если (SeriesMinValue <= SeriesMaxValue && std::isfinite(SeriesMinValue))
146         Вызывает ExpandRange(AllSeriesMinValue, AllSeriesMaxValue, SeriesMinValue)
147         Вызывает ExpandRange(AllSeriesMinValue, AllSeriesMaxValue, SeriesMaxValue)
150       Если (IsAnyOptionEnabled(EGraphOptions::AutoZoomIncludesThresholds))
152         Если (Series->HasHighThresholdValue())
154           Вызывает ExpandRange(AllSeriesMinValue, AllSeriesMaxValue, Series->GetHighThresholdValue())
156         Если (Series->HasLowThresholdValue())
158           Вызывает ExpandRange(AllSeriesMinValue, AllSeriesMaxValue, Series->GetLowThresholdValue())
164   Если (bAutoZoom)
166     Объявляет — const float TopY = 4.0f;
167     Объявляет — const float BottomY = GetHeight() - 4.0f;
168     Если (TopY < BottomY)
170       Перебор — for (TSharedPtr<FGraphSeries>& Series : AllSeries)
172         Если (Series->IsVisible())
174           Если (Series->UpdateAutoZoomEx(TopY, BottomY, AllSeriesMinValue, AllSeriesMaxValue, true))
176             Вызывает Series->SetDirtyFlag()
183   Перебор — for (TSharedPtr<FGraphSeries>& Series : AllSeries)
185     Если (Series->IsVisible() && (bIsEntireGraphTrackDirty || Series->IsDirty()))
188       Вызывает Series->ClearDirtyFlag()
190       Если (Series->Is<FMemoryGraphSeries>())
192         Объявляет — FMemoryGraphSeries& MemorySeries = Series->As<FMemoryGraphSeries>();
193         Вызывает MemorySeries.Update(*this, Viewport)
196       Если (Series->IsAutoZoomDirty())
198         Вызывает Series->SetDirtyFlag()
203   Вызывает UpdateStats()
```

<a id="sym-973906"></a>

## UE::Insights::MemoryProfiler::FMemoryGraphTrack::GetMemTagSeries

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Tracks/MemoryGraphTrack.cpp, строка 211 · function

```
TSharedPtr<FMemTagGraphSeries> UE::Insights::MemoryProfiler::FMemoryGraphTrack::GetMemTagSeries(FMemoryTrackerId InMemTrackerId,FMemoryTagSetId InMemTagSetId,FMemoryTagId InMemTagId)
```

AST · строки 211–226

```
213 Объявляет — TSharedPtr<FGraphSeries>* FoundSeries = AllSeries.FindByPredicate( [InMemTrackerId, InMemTagSetId, InMemTagId](const TSharedPtr<FGraphSeries>& GraphSeries) { if (!GraphSeries->Is<FMemTagGraphSeries>()) { return false; } const FMemTagGraphSeries& MemTagSeries = GraphSeries->As<FMemTagGraphSeries>(); return MemTagSeries.GetTrackerId() == InMemTrackerId && MemTagSeries.GetTagSetId() == InMemTagSetId && MemTagSeries.GetTagId() == InMemTagId; });
225 Возвращает FoundSeries ? StaticCastSharedPtr<FMemTagGraphSeries>(*FoundSeries) : nullptr
```

<a id="sym-973907"></a>

## UE::Insights::MemoryProfiler::FMemoryGraphTrack::GetMemTagSeries::__anon8d73fcf60102

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Tracks/MemoryGraphTrack.cpp, строка 215 · function

```
UE::Insights::MemoryProfiler::FMemoryGraphTrack::GetMemTagSeries::__anon8d73fcf60102(const TSharedPtr<FGraphSeries>& GraphSeries)
```

Лямбда AST · строки 215–224

```
214 Захват лямбды — [InMemTrackerId, InMemTagSetId, InMemTagId]
216 Если (!GraphSeries->Is<FMemTagGraphSeries>())
218   Возвращает false
220 Объявляет — const FMemTagGraphSeries& MemTagSeries = GraphSeries->As<FMemTagGraphSeries>();
221 Возвращает MemTagSeries.GetTrackerId() == InMemTrackerId && MemTagSeries.GetTagSetId() == InMemTagSetId && MemTagSeries.GetTagId() == InMemTagId
```

<a id="sym-973908"></a>

## UE::Insights::MemoryProfiler::FMemoryGraphTrack::AddMemTagSeries

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Tracks/MemoryGraphTrack.cpp, строка 230 · function

```
TSharedPtr<FMemTagGraphSeries> UE::Insights::MemoryProfiler::FMemoryGraphTrack::AddMemTagSeries(FMemoryTrackerId InMemTrackerId,FMemoryTagSetId InMemTagSetId,FMemoryTagId InMemTagId)
```

AST · строки 230–248

```
232 Объявляет — TSharedPtr<FMemTagGraphSeries> Series = GetMemTagSeries(InMemTrackerId, InMemTagSetId, InMemTagId);
234 Если (!Series.IsValid())
236   Записывает в Series значение MakeShared<FMemTagGraphSeries>(InMemTrackerId, InMemTagSetId, InMemTagId)
238   Вызывает Series->SetValueRange(0.0f, 0.0f)
240   Вызывает Series->SetBaselineY(GetHeight() - 1.0f)
241   Вызывает Series->SetScaleY(1.0)
243   Вызывает AllSeries.Add(Series)
244   Вызывает SetDirtyFlag()
247 Возвращает Series
```

<a id="sym-973909"></a>

## UE::Insights::MemoryProfiler::FMemoryGraphTrack::RemoveMemTagSeries

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Tracks/MemoryGraphTrack.cpp, строка 252 · function

```
int32 UE::Insights::MemoryProfiler::FMemoryGraphTrack::RemoveMemTagSeries(FMemoryTrackerId InMemTrackerId,FMemoryTagSetId InMemTagSetId,FMemoryTagId InMemTagId)
```

AST · строки 252–267

```
254 Вызывает SetDirtyFlag()
255 Возвращает AllSeries.RemoveAll( [InMemTrackerId, InMemTagSetId, InMemTagId](const TSharedPtr<FGraphSeries>& GraphSeries) { if (!GraphSeries->Is<FMemTagGraphSeries>()) { return false; } const FMemTagGraphSeries& MemTagSeries = GraphSeries->As<FMemTagGraphSeries>(); return MemTagSeries.GetTrackerId() == InMemTrackerId && MemTagSeries.GetTagSetId() == InMemTagSetId && MemTagSeries.GetTagId() == InMemTagId; })
```

<a id="sym-973910"></a>

## UE::Insights::MemoryProfiler::FMemoryGraphTrack::RemoveMemTagSeries::__anon8d73fcf60202

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Tracks/MemoryGraphTrack.cpp, строка 257 · function

```
UE::Insights::MemoryProfiler::FMemoryGraphTrack::RemoveMemTagSeries::__anon8d73fcf60202(const TSharedPtr<FGraphSeries>& GraphSeries)
```

Лямбда AST · строки 257–266

```
256 Захват лямбды — [InMemTrackerId, InMemTagSetId, InMemTagId]
258 Если (!GraphSeries->Is<FMemTagGraphSeries>())
260   Возвращает false
262 Объявляет — const FMemTagGraphSeries& MemTagSeries = GraphSeries->As<FMemTagGraphSeries>();
263 Возвращает MemTagSeries.GetTrackerId() == InMemTrackerId && MemTagSeries.GetTagSetId() == InMemTagSetId && MemTagSeries.GetTagId() == InMemTagId
```

<a id="sym-973911"></a>

## UE::Insights::MemoryProfiler::FMemoryGraphTrack::RemoveAllMemTagSeries

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Tracks/MemoryGraphTrack.cpp, строка 271 · function

```
int32 UE::Insights::MemoryProfiler::FMemoryGraphTrack::RemoveAllMemTagSeries()
```

AST · строки 271–275

```
273 Вызывает SetDirtyFlag()
274 Возвращает AllSeries.RemoveAll([](const TSharedPtr<FGraphSeries>& GraphSeries) { return GraphSeries->Is<FMemTagGraphSeries>(); })
```

<a id="sym-973912"></a>

## UE::Insights::MemoryProfiler::FMemoryGraphTrack::RemoveAllMemTagSeries::__anon8d73fcf60302

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Tracks/MemoryGraphTrack.cpp, строка 274 · function

```
UE::Insights::MemoryProfiler::FMemoryGraphTrack::RemoveAllMemTagSeries::__anon8d73fcf60302(const TSharedPtr<FGraphSeries>& GraphSeries)
```

Лямбда AST · строки 274–274

```
274 Захват лямбды — []
274 Возвращает GraphSeries->Is<FMemTagGraphSeries>()
```

<a id="sym-973913"></a>

## UE::Insights::MemoryProfiler::FMemoryGraphTrack::GetTimelineSeries

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Tracks/MemoryGraphTrack.cpp, строка 281 · function

```
TSharedPtr<FAllocationsGraphSeries> UE::Insights::MemoryProfiler::FMemoryGraphTrack::GetTimelineSeries(FAllocationsGraphSeries::ETimeline InTimeline)
```

AST · строки 281–294

```
283 Объявляет — TSharedPtr<FGraphSeries>* FoundSeries = AllSeries.FindByPredicate( [InTimeline](const TSharedPtr<FGraphSeries>& GraphSeries) { if (!GraphSeries->Is<FAllocationsGraphSeries>()) { return false; } const FAllocationsGraphSeries& AllocationsSeries = GraphSeries->As<FAllocationsGraphSeries>(); return AllocationsSeries.GetTimeline() == InTimeline; });
293 Возвращает FoundSeries ? StaticCastSharedPtr<FAllocationsGraphSeries>(*FoundSeries) : nullptr
```

<a id="sym-973914"></a>

## UE::Insights::MemoryProfiler::FMemoryGraphTrack::GetTimelineSeries::__anon8d73fcf60402

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Tracks/MemoryGraphTrack.cpp, строка 285 · function

```
UE::Insights::MemoryProfiler::FMemoryGraphTrack::GetTimelineSeries::__anon8d73fcf60402(const TSharedPtr<FGraphSeries>& GraphSeries)
```

Лямбда AST · строки 285–292

```
284 Захват лямбды — [InTimeline]
286 Если (!GraphSeries->Is<FAllocationsGraphSeries>())
288   Возвращает false
290 Объявляет — const FAllocationsGraphSeries& AllocationsSeries = GraphSeries->As<FAllocationsGraphSeries>();
291 Возвращает AllocationsSeries.GetTimeline() == InTimeline
```

<a id="sym-973915"></a>

## UE::Insights::MemoryProfiler::FMemoryGraphTrack::AddTimelineSeries

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Tracks/MemoryGraphTrack.cpp, строка 298 · function

```
TSharedPtr<FAllocationsGraphSeries> UE::Insights::MemoryProfiler::FMemoryGraphTrack::AddTimelineSeries(FAllocationsGraphSeries::ETimeline InTimeline)
```

AST · строки 298–316

```
300 Объявляет — TSharedPtr<FAllocationsGraphSeries> Series = GetTimelineSeries(InTimeline);
302 Если (!Series.IsValid())
304   Записывает в Series значение MakeShared<FAllocationsGraphSeries>(InTimeline)
306   Вызывает Series->SetValueRange(0.0f, 0.0f)
308   Вызывает Series->SetBaselineY(GetHeight() - 1.0f)
309   Вызывает Series->SetScaleY(1.0)
311   Вызывает AllSeries.Add(Series)
312   Вызывает SetDirtyFlag()
315 Возвращает Series
```

<a id="sym-973916"></a>

## UE::Insights::MemoryProfiler::FMemoryGraphTrack::DrawVerticalAxisGrid

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Tracks/MemoryGraphTrack.cpp, строка 322 · function

```
void UE::Insights::MemoryProfiler::FMemoryGraphTrack::DrawVerticalAxisGrid(const ITimingTrackDrawContext & Context) const
```

AST · строки 322–613

```
324 Объявляет — TSharedPtr<FMemoryGraphSeries> Series = MainSeries;
326 Если (!Series.IsValid())
329   Перебор — for (const TSharedPtr<FGraphSeries>& GraphSeries : AllSeries)
331     Если (GraphSeries->IsVisible() && GraphSeries->Is<FMemoryGraphSeries>())
333       Записывает в Series значение StaticCastSharedPtr<FMemoryGraphSeries>(GraphSeries)
334       Выходит из ближайшего цикла или switch — break;
339 Если (!Series.IsValid())
341   Завершает вызов без значения
344 Объявляет — FAxisViewportDouble ViewportY;
345 Вызывает ViewportY.SetSize(GetHeight())
346 Вызывает ViewportY.SetScaleLimits(std::numeric_limits<double>::min(), std::numeric_limits<double>::max())
347 Вызывает ViewportY.SetScale(Series->GetScaleY())
348 Вызывает ViewportY.ScrollAtPos(static_cast<float>(Series->GetBaselineY()) - GetHeight())
350 Объявляет — const float ViewWidth = Context.GetViewport().GetWidth();
351 Объявляет — const float RoundedViewHeight = FMath::RoundToFloat(GetHeight());
353 Объявляет — const float X0 = ViewWidth - 12.0f;
354 Объявляет — const float Y0 = GetPosY();
356 Объявляет — constexpr float MinDY = 32.0f;
357 Объявляет — constexpr float TextH = 14.0f;
359 Объявляет — const float MinLabelY = Y0 + 1.0f;
360 Объявляет — const float MaxLabelY = Y0 + RoundedViewHeight - TextH;
362 Объявляет — float MinValueY = Y0 - MinDY;
363 Объявляет — float MaxValueY = Y0 + RoundedViewHeight + MinDY;
364 Объявляет — float ActualMinValueY = MinValueY;
365 Объявляет — float ActualMaxValueY = MaxValueY;
367 Объявляет — const bool bHasMinMax = (AllSeriesMinValue <= AllSeriesMaxValue);
368 Если (bHasMinMax)
370   Объявляет — const float MinValueOffset = ViewportY.GetOffsetForValue(AllSeriesMinValue);
371   Объявляет — const float MinValueRoundedOffset = FMath::RoundToFloat(MinValueOffset);
372   Записывает в ActualMinValueY значение Y0 + RoundedViewHeight - MinValueRoundedOffset
373   Записывает в MinValueY значение FMath::Min(MaxLabelY, FMath::Max(MinLabelY, ActualMinValueY - TextH / 2))
375   Объявляет — const float MaxValueOffset = ViewportY.GetOffsetForValue(AllSeriesMaxValue);
376   Объявляет — const float MaxValueRoundedOffset = FMath::RoundToFloat(MaxValueOffset);
377   Записывает в ActualMaxValueY значение Y0 + RoundedViewHeight - MaxValueRoundedOffset
378   Записывает в MaxValueY значение FMath::Min(MaxLabelY, FMath::Max(MinLabelY, ActualMaxValueY - TextH / 2))
382 Объявляет — float HighThresholdLabelY = 0.0;
383 Объявляет — bool bShowHighThresholdLabel = IsAnyOptionEnabled(EGraphOptions::ShowThresholds) && Series->HasHighThresholdValue();
384 Если (bShowHighThresholdLabel)
386   Записывает в HighThresholdLabelY значение Y0 + RoundedViewHeight - FMath::RoundToFloat(ViewportY.GetOffsetForValue(Series->GetHighThresholdValue())) - TextH / 2
387   Если (HighThresholdLabelY < MinLabelY || HighThresholdLabelY > MaxLabelY || (bHasMinMax && FMath::Abs(MinValueY - HighThresholdLabelY) < TextH) || (bHasMinMax && FMath::Abs(MaxValueY - HighThresholdLabelY) < TextH))
392     Записывает в bShowHighThresholdLabel значение false
397 Объявляет — float LowThresholdLabelY = 0.0;
398 Объявляет — bool bShowLowThresholdLabel = IsAnyOptionEnabled(EGraphOptions::ShowThresholds) && Series->HasLowThresholdValue();
399 Если (bShowLowThresholdLabel)
401   Записывает в LowThresholdLabelY значение Y0 + RoundedViewHeight - FMath::RoundToFloat(ViewportY.GetOffsetForValue(Series->GetLowThresholdValue())) - TextH / 2
402   Если (LowThresholdLabelY < MinLabelY || LowThresholdLabelY > MaxLabelY || (bHasMinMax && FMath::Abs(MinValueY - LowThresholdLabelY) < TextH) || (bHasMinMax && FMath::Abs(MaxValueY - LowThresholdLabelY) < TextH))
407     Записывает в bShowLowThresholdLabel значение false
411 Объявляет — FDrawContext& DrawContext = Context.GetDrawContext();
412 Объявляет — const FSlateBrush* Brush = Context.GetHelper().GetWhiteBrush();
413 Объявляет — const TSharedRef<FSlateFontMeasure> FontMeasureService = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
415 Если (AllSeries.Num() == 1 && Series->Is<FMemTagGraphSeries>())
419   Объявляет — TDrawLabelParams Params(DrawContext, Brush, FontMeasureService);
420   Записывает в Params.TextBgColor значение (Series->GetColor() * 0.05f).CopyWithNewOpacity(0.2f)
421   Записывает в Params.TextColor значение Series->GetBorderColor().CopyWithNewOpacity(0.2f)
422   Записывает в Params.X значение ViewWidth - 150.0f
423   Записывает в Params.Y значение Y0 + RoundedViewHeight - 20.0f
424   Записывает в Params.Precision значение std::numeric_limits<double>::quiet_NaN()
425   Записывает в Params.Prefix значение GetName()
426   Вызывает DrawLabel(Params)
429 Объявляет — const double TopValue = ViewportY.GetValueAtOffset(RoundedViewHeight);
430 Объявляет — const double GridValue = ViewportY.GetValueAtOffset(MinDY);
431 Объявляет — const double BottomValue = ViewportY.GetValueAtOffset(0.0f);
432 Объявляет — const double Delta = GridValue - BottomValue;
434 Объявляет — double Precision = FMath::Abs(TopValue - BottomValue);
435 Цикл — for (int32 Digit = FMath::Abs(LabelDecimalDigitCount); Digit > 0; --Digit)
437   Обновляет Precision операцией *= с 10.0
439 Записывает в Precision значение FMath::Min(Precision, TopValue)
441 Если (Delta > 0.0)
443   Объявляет — double Grid;
445   Если (Series->Is<FMemTagGraphSeries>() || (Series->Is<FAllocationsGraphSeries>() && Series->As<FAllocationsGraphSeries>().GetTimeline() <= FAllocationsGraphSeries::ETimeline::MaxTotalMem))
449     Объявляет — const uint64 DeltaBytes = FMath::Max(1ULL, static_cast<uint64>(Delta));
450     Записывает в Grid значение static_cast<double>(FMath::RoundUpToPowerOfTwo64(DeltaBytes))
452   Иначе
454     Объявляет — const uint64 DeltaCount = FMath::Max(1ULL, static_cast<uint64>(Delta));
457     Объявляет — uint64 Delta10 = DeltaCount;
458     Объявляет — uint64 Power10 = 1;
459     Цикл с условием — while (Delta10 > 0)
461       Обновляет Delta10 операцией /= с 10
462       Обновляет Power10 операцией *= с 10
464     Если (Power10 >= 100)
466       Обновляет Power10 операцией /= с 100
468     Иначе
470       Записывает в Power10 значение 1
474     Записывает в Grid значение static_cast<double>(((DeltaCount + Power10 - 1) / Power10) * Power10)
477   Объявляет — const double StartValue = FMath::GridSnap(BottomValue, Grid);
479   Объявляет — TDrawLabelParams Params(DrawContext, Brush, FontMeasureService);
480   Записывает в Params.TextBgColor значение FLinearColor(0.05f, 0.05f, 0.05f, 1.0f)
481   Записывает в Params.TextColor значение FLinearColor(1.0f, 1.0f, 1.0f, 1.0f)
482   Записывает в Params.X значение X0
483   Записывает в Params.Precision значение Precision
485   Объявляет — const FLinearColor GridLineColor(0.0f, 0.0f, 0.0f, 0.1f);
487   Цикл — for (double Value = StartValue; Value < TopValue; Value += Grid)
489     Объявляет — const float Y = Y0 + RoundedViewHeight - FMath::RoundToFloat(ViewportY.GetOffsetForValue(Value));
491     Объявляет — const float LabelY = FMath::Min(MaxLabelY, FMath::Max(MinLabelY, Y - TextH / 2));
494     Если (bHasMinMax && (FMath::Abs(LabelY - MinValueY) < TextH || FMath::Abs(LabelY - MaxValueY) < TextH))
496       Переходит к следующей итерации — continue;
499     Если (bShowHighThresholdLabel && FMath::Abs(LabelY - HighThresholdLabelY) < TextH)
501       Переходит к следующей итерации — continue;
504     Если (bShowLowThresholdLabel && FMath::Abs(LabelY - LowThresholdLabelY) < TextH)
506       Переходит к следующей итерации — continue;
510     Вызывает DrawContext.DrawBox(0, Y, ViewWidth, 1, Brush, GridLineColor)
513     Записывает в Params.Y значение LabelY
514     Записывает в Params.Value значение Value
515     Вызывает DrawLabel(Params)
519 Объявляет — const bool bIsMinHeight = (GetHeight() >= TextH);
522 Если (bShowHighThresholdLabel && bIsMinHeight)
524   Объявляет — TDrawLabelParams Params(DrawContext, Brush, FontMeasureService);
525   Записывает в Params.TextBgColor значение FLinearColor(0.1f, 0.05f, 0.05f, 1.0f)
526   Записывает в Params.TextColor значение FLinearColor(1.0f, 0.3f, 0.3f, 1.0f)
527   Записывает в Params.X значение X0
528   Записывает в Params.Y значение HighThresholdLabelY
529   Записывает в Params.Value значение Series->GetHighThresholdValue()
530   Записывает в Params.Precision значение -Precision
531   Вызывает DrawLabel(Params)
535 Если (bShowLowThresholdLabel && bIsMinHeight)
537   Объявляет — TDrawLabelParams Params(DrawContext, Brush, FontMeasureService);
538   Записывает в Params.TextBgColor значение FLinearColor(0.1f, 0.1f, 0.05f, 1.0f)
539   Записывает в Params.TextColor значение FLinearColor(1.0f, 1.0f, 0.3f, 1.0f)
540   Записывает в Params.X значение X0
541   Записывает в Params.Y значение LowThresholdLabelY
542   Записывает в Params.Value значение Series->GetLowThresholdValue()
543   Записывает в Params.Precision значение -Precision
544   Вызывает DrawLabel(Params)
547 Если (bHasMinMax && bIsMinHeight)
549   Объявляет — TDrawLabelParams Params(DrawContext, Brush, FontMeasureService);
551   Если (MainSeries.IsValid() || AllSeries.Num() == 1)
553     Записывает в Params.TextBgColor значение (Series->GetColor() * 0.05f).CopyWithNewOpacity(1.0f)
554     Записывает в Params.TextColor значение Series->GetBorderColor().CopyWithNewOpacity(1.0f)
556   Иначе
558     Записывает в Params.TextBgColor значение FLinearColor(0.02f, 0.02f, 0.02f, 1.0f)
559     Записывает в Params.TextColor значение FLinearColor(1.0f, 1.0f, 1.0f, 1.0f)
562   Записывает в Params.X значение X0
563   Записывает в Params.Precision значение -Precision
565   Объявляет — int32 MinMaxAxis = 0;
568   Если (MaxValueY >= Y0 && MaxValueY <= Y0 + RoundedViewHeight)
570     Записывает в Params.Y значение MaxValueY
571     Записывает в Params.Value значение AllSeriesMaxValue
572     Вызывает DrawLabel(Params)
573     Операция — ++MinMaxAxis
577   Если (MinValueY >= Y0 && MinValueY <= Y0 + RoundedViewHeight && FMath::Abs(MaxValueY - MinValueY) > TextH)
579     Записывает в Params.Y значение MinValueY
580     Записывает в Params.Value значение AllSeriesMinValue
581     Вызывает DrawLabel(Params)
582     Операция — ++MinMaxAxis
586   Если (MinMaxAxis == 2)
588     Объявляет — const float MX = static_cast<float>(Context.GetMousePosition().X);
589     Объявляет — const float MY = static_cast<float>(Context.GetMousePosition().Y);
591     Объявляет — constexpr float MX2 = 120.0f;
593     Если (MX > ViewWidth - MX2 && MY >= MaxValueY && MY < MinValueY + TextH)
595       Объявляет — const float LineX = MX - 16.0f;
596       Вызывает DrawContext.DrawBox(DrawContext.LayerId + 1, LineX, ActualMaxValueY, X0 - LineX, 1.0f, Params.Brush, Params.TextBgColor)
597       Вызывает DrawContext.DrawBox(DrawContext.LayerId + 1, LineX, ActualMaxValueY, 1.0f, ActualMinValueY - ActualMaxValueY, Params.Brush, Params.TextBgColor)
598       Вызывает DrawContext.DrawBox(DrawContext.LayerId + 1, LineX, ActualMinValueY, X0 - LineX, 1.0f, Params.Brush, Params.TextBgColor)
600       Обновляет DrawContext.LayerId операцией += с 3
602       Записывает в Params.X значение MX
603       Записывает в Params.Y значение MY - TextH / 2
604       Записывает в Params.Value значение AllSeriesMaxValue - AllSeriesMinValue
605       Записывает в Params.Precision значение -Precision
606       Записывает в Params.Prefix значение TEXT("\u0394=")
607       Вызывает DrawLabel(Params)
612 Обновляет DrawContext.LayerId операцией += с 3
```

<a id="sym-973917"></a>

## UE::Insights::MemoryProfiler::FMemoryGraphTrack::DrawLabel

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Tracks/MemoryGraphTrack.cpp, строка 617 · function

```
void UE::Insights::MemoryProfiler::FMemoryGraphTrack::DrawLabel(const TDrawLabelParams & Params) const
```

AST · строки 617–662

```
619 Объявляет — FString LabelText = Params.Prefix;
621 Если (std::isnan(Params.Precision))
625 Иначе
625   Если (FMath::IsNearlyZero(Params.Value, 0.5))
627     Обновляет LabelText операцией += с TEXT("0")
629   Иначе
631     Объявляет — double UnitValue;
632     Объявляет — const TCHAR* UnitText;
633     Вызывает GetUnit(LabelUnit, FMath::Abs(Params.Precision), UnitValue, UnitText)
635     Обновляет LabelText операцией += с FormatValue(Params.Value, UnitValue, UnitText, LabelDecimalDigitCount)
637     Если (Params.Precision < 0 && LabelUnit == EGraphTrackLabelUnit::Auto)
639       Объявляет — double ValueUnitValue;
640       Объявляет — const TCHAR* ValueUnitText;
641       Вызывает GetUnit(LabelUnit, Params.Value, ValueUnitValue, ValueUnitText)
642       Если (ValueUnitValue > UnitValue)
644         Объявляет — FString LabelTextDetail = FormatValue(Params.Value, ValueUnitValue, ValueUnitText, LabelDecimalDigitCount);
645         Обновляет LabelText операцией += с TEXT(" (")
646         Обновляет LabelText операцией += с LabelTextDetail
647         Обновляет LabelText операцией += с TEXT(")")
652 Объявляет — const float FontScale = Params.DrawContext.Geometry.Scale;
653 Объявляет — const FVector2D TextSize = Params.FontMeasureService->Measure(LabelText, Font, FontScale) / FontScale;
654 Объявляет — const float TextW = static_cast<float>(TextSize.X);
655 Объявляет — constexpr float TextH = 14.0f;
658 Вызывает Params.DrawContext.DrawBox(Params.DrawContext.LayerId + 1, Params.X - TextW - 4.0f, Params.Y, TextW + 5.0f, TextH, Params.Brush, Params.TextBgColor)
661 Вызывает Params.DrawContext.DrawText(Params.DrawContext.LayerId + 2, Params.X - TextW - 2.0f, Params.Y + 1.0f, LabelText, Font, Params.TextColor)
```

<a id="sym-973918"></a>

## UE::Insights::MemoryProfiler::FMemoryGraphTrack::GetUnit

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Tracks/MemoryGraphTrack.cpp, строка 666 · function

```
void UE::Insights::MemoryProfiler::FMemoryGraphTrack::GetUnit(const EGraphTrackLabelUnit InLabelUnit,const double InPrecision,double & OutUnitValue,const TCHAR * & OutUnitText)
```

AST · строки 666–805

```
668 Объявляет — constexpr double KiB = (double)(1LL << 10);
669 Объявляет — constexpr double MiB = (double)(1LL << 20);
670 Объявляет — constexpr double GiB = (double)(1LL << 30);
671 Объявляет — constexpr double TiB = (double)(1LL << 40);
672 Объявляет — constexpr double PiB = (double)(1LL << 50);
673 Объявляет — constexpr double EiB = (double)(1LL << 60);
675 Объявляет — constexpr double K10 = 1000.0;
676 Объявляет — constexpr double M10 = K10 * K10;
677 Объявляет — constexpr double G10 = M10 * K10;
678 Объявляет — constexpr double T10 = G10 * K10;
679 Объявляет — constexpr double P10 = T10 * K10;
680 Объявляет — constexpr double E10 = P10 * K10;
682 Выбор ветви — switch (InLabelUnit)
684   Ветка EGraphTrackLabelUnit::Auto
686     Если (InPrecision >= EiB)
688       Записывает в OutUnitValue значение EiB
689       Записывает в OutUnitText значение TEXT("EiB")
691     Иначе
691       Если (InPrecision >= PiB)
693         Записывает в OutUnitValue значение PiB
694         Записывает в OutUnitText значение TEXT("PiB")
696       Иначе
696         Если (InPrecision >= TiB)
698           Записывает в OutUnitValue значение TiB
699           Записывает в OutUnitText значение TEXT("TiB")
701         Иначе
701           Если (InPrecision >= GiB)
703             Записывает в OutUnitValue значение GiB
704             Записывает в OutUnitText значение TEXT("GiB")
706           Иначе
706             Если (InPrecision >= MiB)
708               Записывает в OutUnitValue значение MiB
709               Записывает в OutUnitText значение TEXT("MiB")
711             Иначе
711               Если (InPrecision >= KiB)
713                 Записывает в OutUnitValue значение KiB
714                 Записывает в OutUnitText значение TEXT("KiB")
716               Иначе
718                 Записывает в OutUnitValue значение 1.0
719                 Записывает в OutUnitText значение TEXT("B")
722     Выходит из ближайшего цикла или switch — break;
724   Ветка EGraphTrackLabelUnit::KiB
725     Записывает в OutUnitValue значение KiB
726     Записывает в OutUnitText значение TEXT("KiB")
727     Выходит из ближайшего цикла или switch — break;
729   Ветка EGraphTrackLabelUnit::MiB
730     Записывает в OutUnitValue значение MiB
731     Записывает в OutUnitText значение TEXT("MiB")
732     Выходит из ближайшего цикла или switch — break;
734   Ветка EGraphTrackLabelUnit::GiB
735     Записывает в OutUnitValue значение GiB
736     Записывает в OutUnitText значение TEXT("GiB")
737     Выходит из ближайшего цикла или switch — break;
739   Ветка EGraphTrackLabelUnit::TiB
740     Записывает в OutUnitValue значение TiB
741     Записывает в OutUnitText значение TEXT("TiB")
742     Выходит из ближайшего цикла или switch — break;
744   Ветка EGraphTrackLabelUnit::PiB
745     Записывает в OutUnitValue значение PiB
746     Записывает в OutUnitText значение TEXT("PiB")
747     Выходит из ближайшего цикла или switch — break;
749   Ветка EGraphTrackLabelUnit::EiB
750     Записывает в OutUnitValue значение EiB
751     Записывает в OutUnitText значение TEXT("EiB")
752     Выходит из ближайшего цикла или switch — break;
754   Ветка EGraphTrackLabelUnit::Byte
755     Записывает в OutUnitValue значение 1.0
756     Записывает в OutUnitText значение TEXT("B")
757     Выходит из ближайшего цикла или switch — break;
759   Ветка EGraphTrackLabelUnit::AutoCount
761     Если (InPrecision >= E10)
763       Записывает в OutUnitValue значение E10
764       Записывает в OutUnitText значение TEXT("E")
766     Иначе
766       Если (InPrecision >= P10)
768         Записывает в OutUnitValue значение P10
769         Записывает в OutUnitText значение TEXT("P")
771       Иначе
771         Если (InPrecision >= T10)
773           Записывает в OutUnitValue значение T10
774           Записывает в OutUnitText значение TEXT("T")
776         Иначе
776           Если (InPrecision >= G10)
778             Записывает в OutUnitValue значение G10
779             Записывает в OutUnitText значение TEXT("G")
781           Иначе
781             Если (InPrecision >= M10)
783               Записывает в OutUnitValue значение M10
784               Записывает в OutUnitText значение TEXT("M")
786             Иначе
786               Если (InPrecision >= K10)
788                 Записывает в OutUnitValue значение K10
789                 Записывает в OutUnitText значение TEXT("K")
791               Иначе
793                 Записывает в OutUnitValue значение 1.0
794                 Записывает в OutUnitText значение TEXT("")
797     Выходит из ближайшего цикла или switch — break;
799   Ветка EGraphTrackLabelUnit::Count
800   Ветка default
801     Записывает в OutUnitValue значение 1.0
802     Записывает в OutUnitText значение TEXT("")
803     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-973919"></a>

## UE::Insights::MemoryProfiler::FMemoryGraphTrack::FormatValue

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Tracks/MemoryGraphTrack.cpp, строка 809 · function

```
FString UE::Insights::MemoryProfiler::FMemoryGraphTrack::FormatValue(const double InValue,const double InUnitValue,const TCHAR * InUnitText,const int32 InDecimalDigitCount)
```

AST · строки 809–839

```
811 Если (InUnitText[0] == TEXT('\0') && InDecimalDigitCount == 0)
813   Возвращает FText::AsNumber(static_cast<int64>(InValue)).ToString()
816 Объявляет — FString OutText = FString::Printf(TEXT("%.*f"), FMath::Abs(InDecimalDigitCount), InValue / InUnitValue);
818 Если (InDecimalDigitCount < 0)
821   Цикл с условием — while (OutText.Len() > 0 && OutText[OutText.Len() - 1] == TEXT('0'))
823     Вызывает OutText.RemoveAt(OutText.Len() - 1, 1)
826   Если (OutText.Len() > 0 && OutText[OutText.Len() - 1] == TEXT('.'))
828     Вызывает OutText.RemoveAt(OutText.Len() - 1, 1)
832 Если (InUnitText[0] != TEXT('\0'))
834   Обновляет OutText операцией += с TEXT(' ')
835   Обновляет OutText операцией += с InUnitText
838 Возвращает OutText
```

<a id="sym-973920"></a>

## UE::Insights::MemoryProfiler::FMemoryGraphTrack::SetAvailableTrackHeight

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Tracks/MemoryGraphTrack.cpp, строка 843 · function

```
void UE::Insights::MemoryProfiler::FMemoryGraphTrack::SetAvailableTrackHeight(EMemoryTrackHeightMode InMode,float InTrackHeight)
```

AST · строки 843–847

```
845 Вызывает check(static_cast<uint32>(InMode) < static_cast<uint32>(EMemoryTrackHeightMode::Count))
846 Записывает в AvailableTrackHeights[static_cast<uint32>(InMode)] значение InTrackHeight
```

<a id="sym-973921"></a>

## UE::Insights::MemoryProfiler::FMemoryGraphTrack::SetCurrentTrackHeight

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Tracks/MemoryGraphTrack.cpp, строка 851 · function

```
void UE::Insights::MemoryProfiler::FMemoryGraphTrack::SetCurrentTrackHeight(EMemoryTrackHeightMode InMode)
```

AST · строки 851–864

```
853 Вызывает check(static_cast<uint32>(InMode) < static_cast<uint32>(EMemoryTrackHeightMode::Count))
854 Вызывает SetHeight(AvailableTrackHeights[static_cast<uint32>(InMode)])
856 Объявляет — const float TrackHeight = GetHeight();
857 Перебор — for (TSharedPtr<FGraphSeries> Series : AllSeries)
859   Вызывает Series->SetBaselineY(TrackHeight - 1.0f)
860   Вызывает Series->SetDirtyFlag()
863 Вызывает SetDirtyFlag()
```

<a id="sym-973922"></a>

## UE::Insights::MemoryProfiler::FMemoryGraphTrack::InitTooltip

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Tracks/MemoryGraphTrack.cpp, строка 868 · function

```
void UE::Insights::MemoryProfiler::FMemoryGraphTrack::InitTooltip(FTooltipDrawState & InOutTooltip,const ITimingEvent & InTooltipEvent) const
```

AST · строки 868–900

```
870 Если (InTooltipEvent.CheckTrack(this) && InTooltipEvent.Is<FGraphTrackEvent>())
872   Объявляет — const FGraphTrackEvent& TooltipEvent = InTooltipEvent.As<FGraphTrackEvent>();
873   Объявляет — const TSharedRef<const FGraphSeries> GraphSeries = TooltipEvent.GetSeries();
874   Если (GraphSeries->Is<FMemoryGraphSeries>())
876     Объявляет — const FMemoryGraphSeries& Series = GraphSeries->As<FMemoryGraphSeries>();
878     Вызывает InOutTooltip.ResetContent()
880     Вызывает InOutTooltip.AddTitle(Series.GetName().ToString(), Series.GetColor())
882     Если (Series.Is<FMemTagGraphSeries>())
884       Объявляет — const FMemTagGraphSeries& MemTagSeries = Series.As<FMemTagGraphSeries>();
885       Объявляет — FString SubTitle = FString::Printf(TEXT("(tag id 0x%llX, tag set id %i, tracker id %i)"), (uint64)MemTagSeries.GetTagId(), (int32)MemTagSeries.GetTagSetId(), (int32)MemTagSeries.GetTrackerId());
886       Вызывает InOutTooltip.AddTitle(SubTitle, Series.GetColor())
889     Объявляет — const double Precision = FMath::Max(1.0 / TimeScaleX, FTimeValue::Nanosecond);
890     Вызывает InOutTooltip.AddNameValueTextLine(TEXT("Time:"), FormatTime(TooltipEvent.GetStartTime(), Precision))
891     Если (Series.HasEventDuration())
893       Вызывает InOutTooltip.AddNameValueTextLine(TEXT("Duration:"), FormatTimeAuto(TooltipEvent.GetDuration()))
895     Вызывает InOutTooltip.AddNameValueTextLine(TEXT("Value:"), Series.FormatValue(TooltipEvent.GetValue()))
897     Вызывает InOutTooltip.UpdateLayout()
```

<a id="sym-973923"></a>

## UE::Insights::MemoryProfiler::FMemoryGraphTrack::FMemoryGraphTrack

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Tracks/MemoryGraphTrack.h, строка 60 · prototype

```
UE::Insights::MemoryProfiler::FMemoryGraphTrack::FMemoryGraphTrack(FMemorySharedState & InSharedState)
```

Реализация для этой записи пока не установлена.

<a id="sym-973924"></a>

## UE::Insights::MemoryProfiler::FMemoryGraphTrack::~FMemoryGraphTrack

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Tracks/MemoryGraphTrack.h, строка 61 · prototype

```
UE::Insights::MemoryProfiler::FMemoryGraphTrack::~FMemoryGraphTrack()
```

[Разбор связанной реализации](symbols-0974.md#sym-973903)

<a id="sym-973925"></a>

## UE::Insights::MemoryProfiler::FMemoryGraphTrack::SetLabelUnit

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Tracks/MemoryGraphTrack.h, строка 63 · function

```
void UE::Insights::MemoryProfiler::FMemoryGraphTrack::SetLabelUnit(EGraphTrackLabelUnit InLabelUnit,int32 InLabelDecimalDigitCount)
```

AST · строки 63–63

```
63 Записывает в LabelUnit значение InLabelUnit
63 Записывает в LabelDecimalDigitCount значение InLabelDecimalDigitCount
```

<a id="sym-973926"></a>

## UE::Insights::MemoryProfiler::FMemoryGraphTrack::IsAutoZoomEnabled

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Tracks/MemoryGraphTrack.h, строка 65 · function

```
bool UE::Insights::MemoryProfiler::FMemoryGraphTrack::IsAutoZoomEnabled() const
```

AST · строки 65–65

```
65 Возвращает bAutoZoom
```

<a id="sym-973927"></a>

## UE::Insights::MemoryProfiler::FMemoryGraphTrack::EnableAutoZoom

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Tracks/MemoryGraphTrack.h, строка 66 · function

```
void UE::Insights::MemoryProfiler::FMemoryGraphTrack::EnableAutoZoom()
```

Выполняет присваивание bAutoZoom из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 66–66

```
66 Записывает в bAutoZoom значение true
```

<a id="sym-973928"></a>

## UE::Insights::MemoryProfiler::FMemoryGraphTrack::DisableAutoZoom

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Tracks/MemoryGraphTrack.h, строка 67 · function

```
void UE::Insights::MemoryProfiler::FMemoryGraphTrack::DisableAutoZoom()
```

Выполняет присваивание bAutoZoom из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 67–67

```
67 Записывает в bAutoZoom значение false
```

<a id="sym-973929"></a>

## UE::Insights::MemoryProfiler::FMemoryGraphTrack::SetAutoZoom

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Tracks/MemoryGraphTrack.h, строка 68 · function

```
void UE::Insights::MemoryProfiler::FMemoryGraphTrack::SetAutoZoom(bool bOnOff)
```

Выполняет присваивание bAutoZoom из bOnOff. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 68–68

```
68 Записывает в bAutoZoom значение bOnOff
```

<a id="sym-973930"></a>

## UE::Insights::MemoryProfiler::FMemoryGraphTrack::SetDefaultValueRange

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Tracks/MemoryGraphTrack.h, строка 70 · function

```
void UE::Insights::MemoryProfiler::FMemoryGraphTrack::SetDefaultValueRange(double InDefaultMinValue,double InDefaultMaxValue)
```

AST · строки 70–70

```
70 Записывает в DefaultMinValue значение InDefaultMinValue
70 Записывает в DefaultMaxValue значение InDefaultMaxValue
```

<a id="sym-973931"></a>

## UE::Insights::MemoryProfiler::FMemoryGraphTrack::ResetDefaultValueRange

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Tracks/MemoryGraphTrack.h, строка 71 · prototype

```
void UE::Insights::MemoryProfiler::FMemoryGraphTrack::ResetDefaultValueRange()
```

[Разбор связанной реализации](symbols-0974.md#sym-973902)

<a id="sym-973932"></a>

## UE::Insights::MemoryProfiler::FMemoryGraphTrack::IsStacked

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Tracks/MemoryGraphTrack.h, строка 73 · function

```
bool UE::Insights::MemoryProfiler::FMemoryGraphTrack::IsStacked() const
```

AST · строки 73–73

```
73 Возвращает bIsStacked
```

<a id="sym-973933"></a>

## UE::Insights::MemoryProfiler::FMemoryGraphTrack::SetStacked

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Tracks/MemoryGraphTrack.h, строка 74 · function

```
void UE::Insights::MemoryProfiler::FMemoryGraphTrack::SetStacked(bool bOnOff)
```

Выполняет присваивание bIsStacked из bOnOff. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 74–74

```
74 Записывает в bIsStacked значение bOnOff
```

<a id="sym-973934"></a>

## UE::Insights::MemoryProfiler::FMemoryGraphTrack::GetMainSeries

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Tracks/MemoryGraphTrack.h, строка 76 · function

```
TSharedPtr<FMemoryGraphSeries> UE::Insights::MemoryProfiler::FMemoryGraphTrack::GetMainSeries() const
```

AST · строки 76–76

```
76 Возвращает MainSeries
```

<a id="sym-973935"></a>

## UE::Insights::MemoryProfiler::FMemoryGraphTrack::SetMainSeries

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Tracks/MemoryGraphTrack.h, строка 77 · function

```
void UE::Insights::MemoryProfiler::FMemoryGraphTrack::SetMainSeries(TSharedPtr<FMemoryGraphSeries> InMainSeries)
```

Выполняет присваивание MainSeries из InMainSeries. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 77–77

```
77 Записывает в MainSeries значение InMainSeries
```

<a id="sym-973936"></a>

## UE::Insights::MemoryProfiler::FMemoryGraphTrack::Update

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Tracks/MemoryGraphTrack.h, строка 79 · prototype

```
void UE::Insights::MemoryProfiler::FMemoryGraphTrack::Update(const ITimingTrackUpdateContext & Context)
```

[Разбор связанной реализации](symbols-0974.md#sym-973905)

<a id="sym-973937"></a>

## UE::Insights::MemoryProfiler::FMemoryGraphTrack::InitTooltip

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Tracks/MemoryGraphTrack.h, строка 80 · prototype

```
void UE::Insights::MemoryProfiler::FMemoryGraphTrack::InitTooltip(FTooltipDrawState & InOutTooltip,const ITimingEvent & InTooltipEvent) const
```

[Разбор связанной реализации](symbols-0974.md#sym-973922)

<a id="sym-973938"></a>

## UE::Insights::MemoryProfiler::FMemoryGraphTrack::GetMemTagSeries

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Tracks/MemoryGraphTrack.h, строка 82 · prototype

```
TSharedPtr<FMemTagGraphSeries> UE::Insights::MemoryProfiler::FMemoryGraphTrack::GetMemTagSeries(FMemoryTrackerId InMemTrackerId,FMemoryTagSetId InMemTagSetId,FMemoryTagId InMemTagId)
```

[Разбор связанной реализации](symbols-0974.md#sym-973906)

<a id="sym-973939"></a>

## UE::Insights::MemoryProfiler::FMemoryGraphTrack::AddMemTagSeries

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Tracks/MemoryGraphTrack.h, строка 83 · prototype

```
TSharedPtr<FMemTagGraphSeries> UE::Insights::MemoryProfiler::FMemoryGraphTrack::AddMemTagSeries(FMemoryTrackerId InMemTrackerId,FMemoryTagSetId InMemTagSetId,FMemoryTagId InMemTagId)
```

[Разбор связанной реализации](symbols-0974.md#sym-973908)

<a id="sym-973940"></a>

## UE::Insights::MemoryProfiler::FMemoryGraphTrack::RemoveMemTagSeries

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Tracks/MemoryGraphTrack.h, строка 84 · prototype

```
int32 UE::Insights::MemoryProfiler::FMemoryGraphTrack::RemoveMemTagSeries(FMemoryTrackerId InMemTrackerId,FMemoryTagSetId InMemTagSetId,FMemoryTagId InMemTagId)
```

[Разбор связанной реализации](symbols-0974.md#sym-973909)

<a id="sym-973941"></a>

## UE::Insights::MemoryProfiler::FMemoryGraphTrack::RemoveAllMemTagSeries

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Tracks/MemoryGraphTrack.h, строка 85 · prototype

```
int32 UE::Insights::MemoryProfiler::FMemoryGraphTrack::RemoveAllMemTagSeries()
```

[Разбор связанной реализации](symbols-0974.md#sym-973911)

<a id="sym-973942"></a>

## UE::Insights::MemoryProfiler::FMemoryGraphTrack::GetTimelineSeries

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Tracks/MemoryGraphTrack.h, строка 87 · prototype

```
TSharedPtr<FAllocationsGraphSeries> UE::Insights::MemoryProfiler::FMemoryGraphTrack::GetTimelineSeries(FAllocationsGraphSeries::ETimeline InTimeline)
```

[Разбор связанной реализации](symbols-0974.md#sym-973913)

<a id="sym-973943"></a>

## UE::Insights::MemoryProfiler::FMemoryGraphTrack::AddTimelineSeries

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Tracks/MemoryGraphTrack.h, строка 88 · prototype

```
TSharedPtr<FAllocationsGraphSeries> UE::Insights::MemoryProfiler::FMemoryGraphTrack::AddTimelineSeries(FAllocationsGraphSeries::ETimeline InTimeline)
```

[Разбор связанной реализации](symbols-0974.md#sym-973915)

<a id="sym-973944"></a>

## UE::Insights::MemoryProfiler::FMemoryGraphTrack::SetAvailableTrackHeight

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Tracks/MemoryGraphTrack.h, строка 90 · prototype

```
void UE::Insights::MemoryProfiler::FMemoryGraphTrack::SetAvailableTrackHeight(EMemoryTrackHeightMode InMode,float InTrackHeight)
```

[Разбор связанной реализации](symbols-0974.md#sym-973920)

<a id="sym-973945"></a>

## UE::Insights::MemoryProfiler::FMemoryGraphTrack::SetCurrentTrackHeight

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Tracks/MemoryGraphTrack.h, строка 91 · prototype

```
void UE::Insights::MemoryProfiler::FMemoryGraphTrack::SetCurrentTrackHeight(EMemoryTrackHeightMode InMode)
```

[Разбор связанной реализации](symbols-0974.md#sym-973921)

<a id="sym-973946"></a>

## UE::Insights::MemoryProfiler::FMemoryGraphTrack::GetUnit

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Tracks/MemoryGraphTrack.h, строка 93 · prototype

```
void UE::Insights::MemoryProfiler::FMemoryGraphTrack::GetUnit(const EGraphTrackLabelUnit InLabelUnit,const double InPrecision,double & OutUnitValue,const TCHAR * & OutUnitText)
```

[Разбор связанной реализации](symbols-0974.md#sym-973918)

<a id="sym-973947"></a>

## UE::Insights::MemoryProfiler::FMemoryGraphTrack::FormatValue

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Tracks/MemoryGraphTrack.h, строка 94 · prototype

```
FString UE::Insights::MemoryProfiler::FMemoryGraphTrack::FormatValue(const double InValue,const double InUnitValue,const TCHAR * InUnitText,const int32 InDecimalDigitCount)
```

[Разбор связанной реализации](symbols-0974.md#sym-973919)

<a id="sym-973948"></a>

## UE::Insights::MemoryProfiler::FMemoryGraphTrack::DrawVerticalAxisGrid

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Tracks/MemoryGraphTrack.h, строка 97 · prototype

```
void UE::Insights::MemoryProfiler::FMemoryGraphTrack::DrawVerticalAxisGrid(const ITimingTrackDrawContext & Context) const
```

[Разбор связанной реализации](symbols-0974.md#sym-973916)

<a id="sym-973949"></a>

## UE::Insights::MemoryProfiler::FMemoryGraphTrack::TDrawLabelParams::TDrawLabelParams

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Tracks/MemoryGraphTrack.h, строка 101 · function

```
UE::Insights::MemoryProfiler::FMemoryGraphTrack::TDrawLabelParams::TDrawLabelParams(FDrawContext & InDrawContext,const FSlateBrush * InBrush,const TSharedRef<FSlateFontMeasure> & InFontMeasureService)
```

AST · строки 101–104

```
102 Инициализирует — : DrawContext(InDrawContext), Brush(InBrush), FontMeasureService(InFontMeasureService)
103 Пустое тело функции.
```

<a id="sym-973950"></a>

## UE::Insights::MemoryProfiler::FMemoryGraphTrack::DrawLabel

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Tracks/MemoryGraphTrack.h, строка 117 · prototype

```
void UE::Insights::MemoryProfiler::FMemoryGraphTrack::DrawLabel(const TDrawLabelParams & Params) const
```

[Разбор связанной реализации](symbols-0974.md#sym-973917)

<a id="sym-973951"></a>

## UE::Insights::GetCallstackNotAvailableString

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/CallstackFormatting.cpp, строка 19 · function

```
FText UE::Insights::GetCallstackNotAvailableString()
```

Возвращает результат LOCTEXT с аргументами "UnknownCallstack", "Unknown Callstack". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает LOCTEXT("UnknownCallstack", "Unknown Callstack")
```

<a id="sym-973952"></a>

## UE::Insights::GetNoCallstackString

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/CallstackFormatting.cpp, строка 26 · function

```
FText UE::Insights::GetNoCallstackString()
```

Возвращает результат LOCTEXT с аргументами "NoCallstackRecorded", "No Callstack Recorded". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–29

```
28 Возвращает LOCTEXT("NoCallstackRecorded", "No Callstack Recorded")
```

<a id="sym-973953"></a>

## UE::Insights::GetEmptyCallstackString

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/CallstackFormatting.cpp, строка 33 · function

```
FText UE::Insights::GetEmptyCallstackString()
```

Возвращает результат LOCTEXT с аргументами "EmptyCallstack", "Empty Callstack". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–36

```
35 Возвращает LOCTEXT("EmptyCallstack", "Empty Callstack")
```

<a id="sym-973954"></a>

## UE::Insights::FormatStackFrame

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/CallstackFormatting.cpp, строка 40 · function

```
void UE::Insights::FormatStackFrame(const TraceServices::FStackFrame & Frame,FStringBuilderBase & OutString,EStackFrameFormatFlags FormatFlags)
```

AST · строки 40–112

```
42 Объявляет — using namespace TraceServices;
43 Объявляет — const ESymbolQueryResult Result = Frame.Symbol->GetResult();
44 Выбор ветви — switch (Result)
46   Ветка ESymbolQueryResult::OK
47     Если (EnumHasAnyFlags(FormatFlags, EStackFrameFormatFlags::Module))
49       Вызывает OutString.Append(Frame.Symbol->Module)
50       Если (FormatFlags != EStackFrameFormatFlags::Module && FormatFlags != (EStackFrameFormatFlags::Module | EStackFrameFormatFlags::Multiline))
53         Вызывает OutString.AppendChar(EnumHasAnyFlags(FormatFlags, EStackFrameFormatFlags::Multiline) ? TEXT('\n') : TEXT('!'))
56     Если (EnumHasAnyFlags(FormatFlags, EStackFrameFormatFlags::Symbol))
58       Вызывает OutString.Append(Frame.Symbol->Name)
60     Если (EnumHasAnyFlags(FormatFlags, EStackFrameFormatFlags::Symbol) && EnumHasAnyFlags(FormatFlags, EStackFrameFormatFlags::File | EStackFrameFormatFlags::Line))
63       Вызывает OutString.AppendChar(EnumHasAnyFlags(FormatFlags, EStackFrameFormatFlags::Multiline) ? TEXT('\n') : TEXT(' '))
65     Если (EnumHasAnyFlags(FormatFlags, EStackFrameFormatFlags::File))
67       Объявляет — FString UsablePath;
68       Вызывает FInsightsManager::Get()->GetSourceFilePathHelper().GetUsableFilePath(Frame.Symbol->File, UsablePath)
69       Вызывает OutString.Append(UsablePath)
71     Если (EnumHasAnyFlags(FormatFlags, EStackFrameFormatFlags::Line))
73       Вызывает OutString.Appendf(TEXT("(%d)"), Frame.Symbol->Line)
75     Выходит из ближайшего цикла или switch — break;
77   Ветка ESymbolQueryResult::Mismatch
78   Ветка ESymbolQueryResult::NotFound
79   Ветка ESymbolQueryResult::NotLoaded
80     Если (EnumHasAnyFlags(FormatFlags, EStackFrameFormatFlags::Module))
82       Вызывает OutString.Append(Frame.Symbol->Module)
83       Если (FormatFlags != EStackFrameFormatFlags::Module && FormatFlags != (EStackFrameFormatFlags::Module | EStackFrameFormatFlags::Multiline))
86         Вызывает OutString.AppendChar(EnumHasAnyFlags(FormatFlags, EStackFrameFormatFlags::Multiline) ? TEXT('\n') : TEXT('!'))
89     Если (EnumHasAnyFlags(FormatFlags, EStackFrameFormatFlags::Symbol))
91       Если (Frame.Addr == 0)
93         Вызывает OutString.Append(TEXT("0x00000000"))
95       Иначе
97         Вызывает OutString.Appendf(TEXT("0x%llX"), Frame.Addr)
100     Если (EnumHasAnyFlags(FormatFlags, EStackFrameFormatFlags::ModuleAndSymbol))
102       Вызывает OutString.AppendChar(EnumHasAnyFlags(FormatFlags, EStackFrameFormatFlags::Multiline) ? TEXT('\n') : TEXT(' '))
104     Вызывает OutString.Appendf(TEXT("(%s)"), QueryResultToString((Result)))
105     Выходит из ближайшего цикла или switch — break;
107   Ветка ESymbolQueryResult::Pending
108   Ветка default
109     Вызывает OutString.Append(QueryResultToString(Result))
110     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-973955"></a>

## UE::Insights::ENUM_CLASS_FLAGS

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/CallstackFormatting.h, строка 27 · prototype

```
UE::Insights::ENUM_CLASS_FLAGS(EStackFrameFormatFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-973956"></a>

## UE::Insights::GetCallstackNotAvailableString

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/CallstackFormatting.h, строка 29 · prototype

```
FText UE::Insights::GetCallstackNotAvailableString()
```

[Разбор связанной реализации](symbols-0974.md#sym-973951)

<a id="sym-973957"></a>

## UE::Insights::GetNoCallstackString

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/CallstackFormatting.h, строка 30 · prototype

```
FText UE::Insights::GetNoCallstackString()
```

[Разбор связанной реализации](symbols-0974.md#sym-973952)

<a id="sym-973958"></a>

## UE::Insights::GetEmptyCallstackString

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/CallstackFormatting.h, строка 31 · prototype

```
FText UE::Insights::GetEmptyCallstackString()
```

[Разбор связанной реализации](symbols-0974.md#sym-973953)

<a id="sym-973959"></a>

## UE::Insights::FormatStackFrame

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/CallstackFormatting.h, строка 33 · prototype

```
void UE::Insights::FormatStackFrame(const TraceServices::FStackFrame & Frame,FStringBuilderBase & OutString,EStackFrameFormatFlags FormatFlags)
```

[Разбор связанной реализации](symbols-0974.md#sym-973954)

<a id="sym-973960"></a>

## UE::Insights::MemoryProfiler::FMemoryFilterValueConverter::Convert

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocFilterValueConverter.cpp, строка 17 · function

```
bool UE::Insights::MemoryProfiler::FMemoryFilterValueConverter::Convert(const FString & Input,int64 & Output,FText & OutError) const
```

AST · строки 17–70

```
19 Объявляет — FString TrimmedInput = Input.TrimStartAndEnd();
21 Если (TrimmedInput.IsNumeric())
23   Записывает в Output значение FCString::Atoi64(*TrimmedInput)
26 Объявляет — static const TCHAR* Prefixes = TEXT("KMGTPE");
27 Объявляет — static const TCHAR* Suffix = TEXT("iB");
28 Цикл — for (int Index = 0; Index < TrimmedInput.Len(); ++Index)
30   Объявляет — TCHAR Character = TrimmedInput[Index];
31   Если (TChar<TCHAR>::IsDigit(Character) || TChar<TCHAR>::IsWhitespace(Character) || Character == '.')
33     Переходит к следующей итерации — continue;
35   Иначе
35     Если (TChar<TCHAR>::IsAlpha(Character))
37       Записывает в Character значение TChar<TCHAR>::ToUpper(Character)
38       Объявляет — const TCHAR* PrefixPos = FCString::Strchr(Prefixes, Character);
39       Если (PrefixPos == nullptr)
41         Записывает в OutError значение LOCTEXT("InvalidUnit", "Invalid unit. Expected one of KiB, MiB, GiB, TiB, PiB, EiB.")
42         Возвращает false
45       Объявляет — int EndIndex = Index + 1;
46       Цикл с условием — while (EndIndex < TrimmedInput.Len() && TChar<TCHAR>::IsWhitespace(TrimmedInput[EndIndex]))
48         Операция — ++EndIndex
51       Если (TrimmedInput.Mid(EndIndex).Compare(Suffix, ESearchCase::Type::IgnoreCase) != 0)
53         Записывает в OutError значение LOCTEXT("InvalidUnit", "Invalid unit. Expected one of KiB, MiB, GiB, TiB, PiB, EiB.")
54         Возвращает false
57       Объявляет — const int64 Unit = 1LL << ((PrefixPos - Prefixes + 1) * 10);
58       Объявляет — double Value = FCString::Atod(*TrimmedInput.Left(Index));
59       Записывает в Output значение static_cast<int64>(Value * static_cast<double>(Unit))
60       Выходит из ближайшего цикла или switch — break;
62     Иначе
64       Записывает в OutError значение LOCTEXT("InvalidCharacters", "Invalid character.")
65       Возвращает false
69 Возвращает true
```

<a id="sym-973961"></a>

## UE::Insights::MemoryProfiler::FMemoryFilterValueConverter::GetTooltipText

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocFilterValueConverter.cpp, строка 74 · function

```
FText UE::Insights::MemoryProfiler::FMemoryFilterValueConverter::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "MemoryTooltipText", "Enter a memory value, such as 100 or 4 KiB or 1 MiB". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–77

```
76 Возвращает LOCTEXT("MemoryTooltipText", "Enter a memory value, such as 100 or 4 KiB or 1 MiB")
```

<a id="sym-973962"></a>

## UE::Insights::MemoryProfiler::FMemoryFilterValueConverter::GetHintText

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocFilterValueConverter.cpp, строка 81 · function

```
FText UE::Insights::MemoryProfiler::FMemoryFilterValueConverter::GetHintText() const
```

Возвращает результат LOCTEXT с аргументами "MemoryHintText", "Ex. 4 KiB". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–84

```
83 Возвращает LOCTEXT("MemoryHintText", "Ex. 4 KiB")
```

<a id="sym-973963"></a>

## UE::Insights::MemoryProfiler::FMemoryFilterValueConverter::Convert

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocFilterValueConverter.h, строка 16 · prototype

```
bool UE::Insights::MemoryProfiler::FMemoryFilterValueConverter::Convert(const FString & Input,int64 & Output,FText & OutError) const
```

[Разбор связанной реализации](symbols-0974.md#sym-973960)

<a id="sym-973964"></a>

## UE::Insights::MemoryProfiler::FMemoryFilterValueConverter::GetTooltipText

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocFilterValueConverter.h, строка 17 · prototype

```
FText UE::Insights::MemoryProfiler::FMemoryFilterValueConverter::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0974.md#sym-973961)

<a id="sym-973965"></a>

## UE::Insights::MemoryProfiler::FMemoryFilterValueConverter::GetHintText

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocFilterValueConverter.h, строка 18 · prototype

```
FText UE::Insights::MemoryProfiler::FMemoryFilterValueConverter::GetHintText() const
```

[Разбор связанной реализации](symbols-0974.md#sym-973962)

<a id="sym-973966"></a>

## UE::Insights::MemoryProfiler::INSIGHTS_IMPLEMENT_RTTI

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocGroupingByCallstack.cpp, строка 25 · function

```
UE::Insights::MemoryProfiler::INSIGHTS_IMPLEMENT_RTTI(FCallstackFrameGroupNode)
```

Границы Ctags · строки 25–34

```
33 Пустое тело функции.
```

<a id="sym-973967"></a>

## UE::Insights::MemoryProfiler::FCallstackFrameGroupNode::GetTooltipText

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocGroupingByCallstack.cpp, строка 38 · function

```
const FText UE::Insights::MemoryProfiler::FCallstackFrameGroupNode::GetTooltipText() const
```

AST · строки 38–47

```
40 Если (StackFrame)
42   Объявляет — TStringBuilder<1024> String;
43   Вызывает FormatStackFrame(*StackFrame, String, EStackFrameFormatFlags::ModuleSymbolFileAndLine | EStackFrameFormatFlags::Multiline)
44   Возвращает FText::FromString(FString(String))
46 Возвращает FText::GetEmpty()
```

<a id="sym-973968"></a>

## UE::Insights::MemoryProfiler::FCallstackFrameGroupNode::GetIcon

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocGroupingByCallstack.cpp, строка 51 · function

```
const FSlateBrush * UE::Insights::MemoryProfiler::FCallstackFrameGroupNode::GetIcon() const
```

Возвращает результат FInsightsStyle::GetBrush с аргументами "Icons.Group.TreeItem". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–54

```
53 Возвращает FInsightsStyle::GetBrush("Icons.Group.TreeItem")
```

<a id="sym-973969"></a>

## UE::Insights::MemoryProfiler::FCallstackFrameGroupNode::GetIconColor

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocGroupingByCallstack.cpp, строка 58 · function

```
FLinearColor UE::Insights::MemoryProfiler::FCallstackFrameGroupNode::GetIconColor() const
```

Возвращает результат FLinearColor с аргументами 0.5f, 0.75f, 1.0f, 1.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–61

```
60 Возвращает FLinearColor(0.5f, 0.75f, 1.0f, 1.0f)
```

<a id="sym-973970"></a>

## UE::Insights::MemoryProfiler::FCallstackFrameGroupNode::GetColor

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocGroupingByCallstack.cpp, строка 65 · function

```
FLinearColor UE::Insights::MemoryProfiler::FCallstackFrameGroupNode::GetColor() const
```

Возвращает результат FLinearColor с аргументами 0.5f, 0.75f, 1.0f, 1.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–68

```
67 Возвращает FLinearColor(0.5f, 0.75f, 1.0f, 1.0f)
```

<a id="sym-973971"></a>

## UE::Insights::MemoryProfiler::INSIGHTS_IMPLEMENT_RTTI

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocGroupingByCallstack.cpp, строка 74 · function

```
UE::Insights::MemoryProfiler::INSIGHTS_IMPLEMENT_RTTI(FMemAllocGroupingByCallstack)
```

Границы Ctags · строки 74–86

```
85 Вызывает SetColor(FLinearColor(0.5f, 0.75f, 1.0f, 1.0f))
```

<a id="sym-973972"></a>

## UE::Insights::MemoryProfiler::FMemAllocGroupingByCallstack::FMemAllocGroupingByCallstack

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocGroupingByCallstack.cpp, строка 90 · function

```
UE::Insights::MemoryProfiler::FMemAllocGroupingByCallstack::FMemAllocGroupingByCallstack(bool bInIsAllocCallstack,bool bInIsInverted,bool bInIsGroupingByFunction)
```

AST · строки 90–108

```
91 Инициализирует — : FMemAllocGroupingByCallstack( bInIsAllocCallstack ? (bInIsInverted ? LOCTEXT("Grouping_ByCallstack2_ShortName", "Inverted Alloc Callstack") : LOCTEXT("Grouping_ByCallstack1_ShortName", "Alloc Callstack")) : (bInIsInverted ? LOCTEXT("Grouping_ByCallstack4_ShortName", "Inverted Free Callstack") : LOCTEXT("Grouping_ByCallstack3_ShortName", "Free Callstack")), bInIsAllocCallstack ? (bInIsInverted ? LOCTEXT("Grouping_ByCallstack2_TitleName", "By Inverted Alloc Callstack") : LOCTEXT("Grouping_ByCallstack1_TitleName", "By Alloc Callstack")) : (bInIsInverted ? LOCTEXT("Grouping_ByCallstack4_TitleName", "By Inverted Free Callstack") : LOCTEXT("Grouping_ByCallstack3_TitleName", "By Free Callstack")), LOCTEXT("Grouping_Callstack_Desc", "Creates a tree based on callstack of each allocation."), nullptr, bInIsAllocCallstack, bInIsInverted, bInIsGroupingByFunction)
107 Пустое тело функции.
```

<a id="sym-973973"></a>

## UE::Insights::MemoryProfiler::FMemAllocGroupingByCallstack::~FMemAllocGroupingByCallstack

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocGroupingByCallstack.cpp, строка 112 · function

```
UE::Insights::MemoryProfiler::FMemAllocGroupingByCallstack::~FMemAllocGroupingByCallstack()
```

AST · строки 112–114

```
113 Пустое тело функции.
```

<a id="sym-973974"></a>

## UE::Insights::MemoryProfiler::FMemAllocGroupingByCallstack::GroupNodes

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocGroupingByCallstack.cpp, строка 118 · function

```
void UE::Insights::MemoryProfiler::FMemAllocGroupingByCallstack::GroupNodes(const TArray<FTableTreeNodePtr> & Nodes,FTableTreeNode & ParentGroup,TWeakPtr<FTable> InParentTable,IAsyncOperationProgress & InAsyncOperationProgress) const
```

AST · строки 118–125

```
124 Вызывает GroupNodesInternal(Nodes, ParentGroup, InParentTable, InAsyncOperationProgress, [](FTableTreeNodePtr& InTableTreeNodePtr) { return InTableTreeNodePtr; })
```

<a id="sym-973975"></a>

## UE::Insights::MemoryProfiler::FMemAllocGroupingByCallstack::GroupNodes::__anonb1d2d12f0102

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocGroupingByCallstack.cpp, строка 124 · function

```
UE::Insights::MemoryProfiler::FMemAllocGroupingByCallstack::GroupNodes::__anonb1d2d12f0102(FTableTreeNodePtr& InTableTreeNodePtr)
```

Лямбда AST · строки 124–124

```
124 Захват лямбды — []
124 Возвращает InTableTreeNodePtr
```

<a id="sym-973976"></a>

## UE::Insights::MemoryProfiler::FMemAllocGroupingByCallstack::GroupNodesInternal

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocGroupingByCallstack.cpp, строка 129 · function

```
void UE::Insights::MemoryProfiler::FMemAllocGroupingByCallstack::GroupNodesInternal(const TArray<FTableTreeNodePtr> & Nodes,FTableTreeNode & ParentGroup,TWeakPtr<FTable> InParentTable,IAsyncOperationProgress & InAsyncOperationProgress,TUniqueFunction<FTableTreeNodePtr (FTableTreeNodePtr &)> ProcessNode) const
```

AST с фрагментами · строки 129–289

```
136 Объявляет — const bool bLocalIsGroupingByFunction = bIsGroupingByFunction;
137 Объявляет — const bool bLocalShouldSkipFilteredFrames = bShouldSkipFilteredFrames;
139 Вызывает ParentGroup.ClearChildren()
141 Объявляет — TArray<FCallstackGroup*> CallstackGroups;
142 Операция — ON_SCOPE_EXIT { for (FCallstackGroup* Group : CallstackGroups) { delete Group; } }
150 Объявляет — FCallstackGroup* Root = new FCallstackGroup();
151 Записывает в Root->Node значение &ParentGroup
152 Вызывает CallstackGroups.Add(Root)
154 Объявляет — FTableTreeNode* UnsetGroupPtr = nullptr;
155 Объявляет — FTableTreeNode* NoCallstackGroupPtr = nullptr;
156 Объявляет — FTableTreeNode* EmptyCallstackGroupPtr = nullptr;
157 Объявляет — TMap<const TraceServices::FCallstack*, FCallstackGroup*> GroupMapByCallstack;
159 Перебор — for (FTableTreeNodePtr NodePtr : Nodes)
161   Если (InAsyncOperationProgress.ShouldCancelAsyncOp())
163     Завершает вызов без значения
166   Если (NodePtr->IsGroup())
168     Вызывает ParentGroup.AddChildAndSetParent(NodePtr)
169     Переходит к следующей итерации — continue;
172   Если (!NodePtr->Is<FMemAllocNode>())
174     Переходит к следующей итерации — continue;
177   Объявляет — FCallstackGroup* GroupPtr = Root;
178   Объявляет — bool bIsEmptyCallstack = false;
179   Объявляет — bool bIsDefaultEmptyCallstack = false;
181   Объявляет — const FMemAllocNode& MemAllocNode = NodePtr->As<FMemAllocNode>();
182   Объявляет — const FMemoryAlloc* Alloc = MemAllocNode.GetMemAlloc();
183   Если (Alloc)
185     Объявляет — const TraceServices::FCallstack* Callstack = bIsAllocCallstack ? Alloc->GetAllocCallstack() : Alloc->GetFreeCallstack();
187     Записывает в NodePtr значение ProcessNode(NodePtr)
188     Если (!NodePtr.IsValid())
190       Переходит к следующей итерации — continue;
193     Объявляет — FCallstackGroup** FoundGroupPtrPtr = GroupMapByCallstack.Find(Callstack);
194     Если (FoundGroupPtrPtr)
196       Записывает в GroupPtr значение *FoundGroupPtrPtr
198     Иначе
198       Если (Callstack)
200         Если (Callstack->Num() == 0)
202           Записывает в bIsEmptyCallstack значение true
203           Записывает в bIsDefaultEmptyCallstack значение (Callstack->GetEmptyId() == 0)
205         Иначе
207           Объявляет — int32 NumFrames = static_cast<int32>(Callstack->Num());
208           Вызывает check(NumFrames > 0)
209           Вызывает check(NumFrames <= 256)
210           Цикл — for (int32 FrameDepth = NumFrames - 1; FrameDepth >= 0; --FrameDepth)
212             Объявляет — const TraceServices::FStackFrame* Frame = Callstack->Frame(static_cast<uint8>(bIsInverted ? NumFrames - FrameDepth - 1 : FrameDepth));
213             Вызывает check(Frame != nullptr)
215             Если (bLocalShouldSkipFilteredFrames && Frame->Symbol->FilterStatus.load() == TraceServices::EResolvedSymbolFilterStatus::Filtered)
218               Переходит к следующей итерации — continue;
221             Объявляет — uint64 GroupNameId = 0;
222             Если (bLocalIsGroupingByFunction)
225               Записывает в GroupNameId значение GetGroupNameId(Frame)
228               Если (GroupPtr->Parent != nullptr && GroupPtr->NameId == GroupNameId)
230                 Записывает в GroupPtr значение GroupPtr->Parent
233             Иначе
236               Записывает в GroupNameId значение Frame->Addr
239             Объявляет — FCallstackGroup** FoundGroup = GroupPtr->GroupMap.Find(GroupNameId);
240             Если (!FoundGroup)
242               Записывает в GroupPtr значение CreateGroup(CallstackGroups, GroupPtr, GroupNameId, InParentTable, Frame)
243               Вызывает check(GroupPtr->Parent != nullptr)
244               Вызывает GroupPtr->Parent->GroupMap.Add(GroupNameId, GroupPtr)
246             Иначе
248               Записывает в GroupPtr значение *FoundGroup
252           Вызывает GroupMapByCallstack.Add(Callstack, GroupPtr)
257   Если (GroupPtr != Root)
259     Вызывает GroupPtr->Node->AddChildAndSetParent(NodePtr)
261   Иначе
261     Если (bIsEmptyCallstack)
263       Если (bIsDefaultEmptyCallstack)
265         Если (!NoCallstackGroupPtr)
267           Записывает в NoCallstackGroupPtr значение CreateNoCallstackGroup(InParentTable, ParentGroup)
269         Вызывает NoCallstackGroupPtr->AddChildAndSetParent(NodePtr)
271       Иначе
273         Если (!EmptyCallstackGroupPtr)
275           Записывает в EmptyCallstackGroupPtr значение CreateEmptyCallstackGroup(InParentTable, ParentGroup)
277         Вызывает EmptyCallstackGroupPtr->AddChildAndSetParent(NodePtr)
280     Иначе
282       Если (!UnsetGroupPtr)
284         Записывает в UnsetGroupPtr значение CreateUnsetGroup(InParentTable, ParentGroup)
286       Вызывает UnsetGroupPtr->AddChildAndSetParent(NodePtr)
```

<a id="sym-973977"></a>

## UE::Insights::MemoryProfiler::FMemAllocGroupingByCallstack::GetGroupNameId

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocGroupingByCallstack.cpp, строка 293 · function

```
uint64 UE::Insights::MemoryProfiler::FMemAllocGroupingByCallstack::GetGroupNameId(const TraceServices::FStackFrame * Frame) const
```

AST · строки 293–304

```
295 Объявляет — const TraceServices::ESymbolQueryResult Result = Frame->Symbol->GetResult();
296 Если (Result == TraceServices::ESymbolQueryResult::OK)
298   Возвращает uint64(Frame->Symbol->Name)
300 Иначе
302   Возвращает Frame->Addr
```

<a id="sym-973978"></a>

## UE::Insights::MemoryProfiler::FMemAllocGroupingByCallstack::GetDisplayName

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocGroupingByCallstack.cpp, строка 308 · function

```
FText UE::Insights::MemoryProfiler::FMemAllocGroupingByCallstack::GetDisplayName(const TraceServices::FStackFrame * Frame)
```

AST · строки 308–326

```
310 Объявляет — const TraceServices::ESymbolQueryResult Result = Frame->Symbol->GetResult();
311 Если (Result == TraceServices::ESymbolQueryResult::OK)
313   Возвращает FText::FromString(Frame->Symbol->Name)
315 Иначе
317   Объявляет — TStringBuilder<1024> Str;
318   Вызывает Str.Append(Frame->Symbol->Module)
319   Вызывает Str.Appendf(TEXT("!0x%llX"), Frame->Addr)
320   Если (Result == TraceServices::ESymbolQueryResult::Pending)
322     Вызывает Str.Append(TEXT(" [...]"))
324   Возвращает FText::FromStringView(Str.ToView())
```

<a id="sym-973979"></a>

## UE::Insights::MemoryProfiler::FMemAllocGroupingByCallstack::CreateGroup

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocGroupingByCallstack.cpp, строка 330 · function

```
FMemAllocGroupingByCallstack::FCallstackGroup * UE::Insights::MemoryProfiler::FMemAllocGroupingByCallstack::CreateGroup(TArray<FCallstackGroup * > & InOutAllCallstackGroup,FCallstackGroup * InParentGroup,uint64 InGroupNameId,TWeakPtr<FTable> InParentTable,const TraceServices::FStackFrame * InFrame) const
```

AST · строки 330–350

```
337 Объявляет — FCallstackGroup* NewGroupPtr = new FCallstackGroup();
338 Записывает в NewGroupPtr->Parent значение InParentGroup
339 Записывает в NewGroupPtr->NameId значение InGroupNameId
341 Вызывает InOutAllCallstackGroup.Add(NewGroupPtr)
343 Объявляет — auto Node = MakeShared<FCallstackFrameGroupNode>(InParentTable, InFrame);
344 Вызывает Node->SetExpansion(false)
346 Вызывает InParentGroup->Node->AddChildAndSetParent(Node)
347 Записывает в NewGroupPtr->Node значение &Node.Get()
349 Возвращает NewGroupPtr
```

<a id="sym-973980"></a>

## UE::Insights::MemoryProfiler::FMemAllocGroupingByCallstack::CreateUnsetGroup

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocGroupingByCallstack.cpp, строка 354 · function

```
FTableTreeNode * UE::Insights::MemoryProfiler::FMemAllocGroupingByCallstack::CreateUnsetGroup(TWeakPtr<FTable> ParentTable,FTableTreeNode & Parent) const
```

AST · строки 354–361

```
356 Объявляет — const FText DisplayName = GetCallstackNotAvailableString();
357 Объявляет — auto GroupNode = MakeShared<FCustomTableTreeNode>(ParentTable, DisplayName);
358 Вызывает GroupNode->SetExpansion(false)
359 Вызывает Parent.AddChildAndSetParent(GroupNode)
360 Возвращает &GroupNode.Get()
```

<a id="sym-973981"></a>

## UE::Insights::MemoryProfiler::FMemAllocGroupingByCallstack::CreateNoCallstackGroup

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocGroupingByCallstack.cpp, строка 365 · function

```
FTableTreeNode * UE::Insights::MemoryProfiler::FMemAllocGroupingByCallstack::CreateNoCallstackGroup(TWeakPtr<FTable> ParentTable,FTableTreeNode & Parent) const
```

AST · строки 365–372

```
367 Объявляет — const FText DisplayName = GetNoCallstackString();
368 Объявляет — auto GroupNode = MakeShared<FCustomTableTreeNode>(ParentTable, DisplayName);
369 Вызывает GroupNode->SetExpansion(false)
370 Вызывает Parent.AddChildAndSetParent(GroupNode)
371 Возвращает &GroupNode.Get()
```

<a id="sym-973982"></a>

## UE::Insights::MemoryProfiler::FMemAllocGroupingByCallstack::CreateEmptyCallstackGroup

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocGroupingByCallstack.cpp, строка 376 · function

```
FTableTreeNode * UE::Insights::MemoryProfiler::FMemAllocGroupingByCallstack::CreateEmptyCallstackGroup(TWeakPtr<FTable> ParentTable,FTableTreeNode & Parent) const
```

AST · строки 376–383

```
378 Объявляет — const FText DisplayName = GetEmptyCallstackString();
379 Объявляет — auto GroupNode = MakeShared<FCustomTableTreeNode>(ParentTable, DisplayName);
380 Вызывает GroupNode->SetExpansion(false)
381 Вызывает Parent.AddChildAndSetParent(GroupNode)
382 Возвращает &GroupNode.Get()
```

<a id="sym-973983"></a>

## UE::Insights::MemoryProfiler::FCallstackFrameGroupNode::FCallstackFrameGroupNode

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocGroupingByCallstack.h, строка 25 · prototype

```
UE::Insights::MemoryProfiler::FCallstackFrameGroupNode::FCallstackFrameGroupNode(TWeakPtr<FTable> InParentTable,const TraceServices::FStackFrame * InStackFrame)
```

Комментарий исходника

```
Initialization constructor for the group node.
```

<a id="sym-973984"></a>

## UE::Insights::MemoryProfiler::FCallstackFrameGroupNode::~FCallstackFrameGroupNode

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocGroupingByCallstack.h, строка 27 · prototype

```
UE::Insights::MemoryProfiler::FCallstackFrameGroupNode::~FCallstackFrameGroupNode()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-973985"></a>

## UE::Insights::MemoryProfiler::FCallstackFrameGroupNode::GetDisplayName

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocGroupingByCallstack.h, строка 29 · function

```
const FText UE::Insights::MemoryProfiler::FCallstackFrameGroupNode::GetDisplayName() const
```

AST · строки 29–32

```
31 Возвращает DisplayName
```

<a id="sym-973986"></a>

## UE::Insights::MemoryProfiler::FCallstackFrameGroupNode::GetTooltipText

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocGroupingByCallstack.h, строка 34 · prototype

```
const FText UE::Insights::MemoryProfiler::FCallstackFrameGroupNode::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0974.md#sym-973967)

<a id="sym-973987"></a>

## UE::Insights::MemoryProfiler::FCallstackFrameGroupNode::GetIcon

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocGroupingByCallstack.h, строка 35 · prototype

```
const FSlateBrush * UE::Insights::MemoryProfiler::FCallstackFrameGroupNode::GetIcon() const
```

[Разбор связанной реализации](symbols-0974.md#sym-973968)

<a id="sym-973988"></a>

## UE::Insights::MemoryProfiler::FCallstackFrameGroupNode::GetIconColor

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocGroupingByCallstack.h, строка 36 · prototype

```
FLinearColor UE::Insights::MemoryProfiler::FCallstackFrameGroupNode::GetIconColor() const
```

[Разбор связанной реализации](symbols-0974.md#sym-973969)

<a id="sym-973989"></a>

## UE::Insights::MemoryProfiler::FCallstackFrameGroupNode::GetColor

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocGroupingByCallstack.h, строка 37 · prototype

```
FLinearColor UE::Insights::MemoryProfiler::FCallstackFrameGroupNode::GetColor() const
```

[Разбор связанной реализации](symbols-0974.md#sym-973970)

<a id="sym-973990"></a>

## UE::Insights::MemoryProfiler::FCallstackFrameGroupNode::GetStackFrame

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocGroupingByCallstack.h, строка 42 · function

```
const TraceServices::FStackFrame * UE::Insights::MemoryProfiler::FCallstackFrameGroupNode::GetStackFrame() const
```

AST · строки 42–45

```
44 Возвращает StackFrame
```

<a id="sym-973991"></a>

## UE::Insights::MemoryProfiler::FMemAllocGroupingByCallstack::FMemAllocGroupingByCallstack

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocGroupingByCallstack.h, строка 69 · prototype

```
UE::Insights::MemoryProfiler::FMemAllocGroupingByCallstack::FMemAllocGroupingByCallstack(bool bInIsAllocCallstack,bool bInIsInverted,bool bInIsGroupingByFunction)
```

[Разбор связанной реализации](symbols-0974.md#sym-973972)

<a id="sym-973992"></a>

## UE::Insights::MemoryProfiler::FMemAllocGroupingByCallstack::~FMemAllocGroupingByCallstack

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocGroupingByCallstack.h, строка 70 · prototype

```
UE::Insights::MemoryProfiler::FMemAllocGroupingByCallstack::~FMemAllocGroupingByCallstack()
```

[Разбор связанной реализации](symbols-0974.md#sym-973973)

<a id="sym-973993"></a>

## UE::Insights::MemoryProfiler::FMemAllocGroupingByCallstack::GroupNodes

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocGroupingByCallstack.h, строка 72 · prototype

```
void UE::Insights::MemoryProfiler::FMemAllocGroupingByCallstack::GroupNodes(const TArray<FTableTreeNodePtr> & Nodes,FTableTreeNode & ParentGroup,TWeakPtr<FTable> InParentTable,IAsyncOperationProgress & InAsyncOperationProgress) const
```

[Разбор связанной реализации](symbols-0974.md#sym-973974)

<a id="sym-973994"></a>

## UE::Insights::MemoryProfiler::FMemAllocGroupingByCallstack::IsInverted

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocGroupingByCallstack.h, строка 74 · function

```
bool UE::Insights::MemoryProfiler::FMemAllocGroupingByCallstack::IsInverted() const
```

AST · строки 74–74

```
74 Возвращает bIsInverted
```

<a id="sym-973995"></a>

## UE::Insights::MemoryProfiler::FMemAllocGroupingByCallstack::IsAllocCallstack

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocGroupingByCallstack.h, строка 75 · function

```
bool UE::Insights::MemoryProfiler::FMemAllocGroupingByCallstack::IsAllocCallstack() const
```

AST · строки 75–75

```
75 Возвращает bIsAllocCallstack
```

<a id="sym-973996"></a>

## UE::Insights::MemoryProfiler::FMemAllocGroupingByCallstack::IsGroupingByFunction

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocGroupingByCallstack.h, строка 77 · function

```
bool UE::Insights::MemoryProfiler::FMemAllocGroupingByCallstack::IsGroupingByFunction() const
```

AST · строки 77–77

```
77 Возвращает bIsGroupingByFunction
```

<a id="sym-973997"></a>

## UE::Insights::MemoryProfiler::FMemAllocGroupingByCallstack::SetGroupingByFunction

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocGroupingByCallstack.h, строка 78 · function

```
void UE::Insights::MemoryProfiler::FMemAllocGroupingByCallstack::SetGroupingByFunction(bool bOnOff)
```

Выполняет присваивание bIsGroupingByFunction из bOnOff. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 78–78

```
78 Записывает в bIsGroupingByFunction значение bOnOff
```

<a id="sym-973998"></a>

## UE::Insights::MemoryProfiler::FMemAllocGroupingByCallstack::ShouldSkipFilteredFrames

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocGroupingByCallstack.h, строка 80 · function

```
bool UE::Insights::MemoryProfiler::FMemAllocGroupingByCallstack::ShouldSkipFilteredFrames() const
```

AST · строки 80–80

```
80 Возвращает bShouldSkipFilteredFrames
```

<a id="sym-973999"></a>

## UE::Insights::MemoryProfiler::FMemAllocGroupingByCallstack::SetSkipFilteredFrames

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocGroupingByCallstack.h, строка 81 · function

```
void UE::Insights::MemoryProfiler::FMemAllocGroupingByCallstack::SetSkipFilteredFrames(bool bOnOff)
```

Выполняет присваивание bShouldSkipFilteredFrames из bOnOff. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 81–81

```
81 Записывает в bShouldSkipFilteredFrames значение bOnOff
```

<a id="sym-974000"></a>

## UE::Insights::MemoryProfiler::FMemAllocGroupingByCallstack::GetDisplayName

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocGroupingByCallstack.h, строка 83 · prototype

```
FText UE::Insights::MemoryProfiler::FMemAllocGroupingByCallstack::GetDisplayName(const TraceServices::FStackFrame * Frame)
```

[Разбор связанной реализации](symbols-0974.md#sym-973978)

