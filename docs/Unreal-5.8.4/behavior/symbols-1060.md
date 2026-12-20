# Записи 1059001–1060000

[По модулям](README.md) · [Предыдущий том](symbols-1059.md) · [Следующий том](symbols-1061.md)

<a id="sym-1059001"></a>

## FMaterialStats::GetShadersStats

Source/Editor/MaterialEditor/Private/MaterialStats.h, строка 499 · prototype

```
FString FMaterialStats::GetShadersStats() const
```

[Разбор связанной реализации](symbols-1059.md#sym-1058870)

Комментарий исходника

```
returns all shaders' stats concatenated together
```

<a id="sym-1059002"></a>

## FMaterialStats::SignalMaterialChanged

Source/Editor/MaterialEditor/Private/MaterialStats.h, строка 502 · prototype

```
void FMaterialStats::SignalMaterialChanged()
```

[Разбор связанной реализации](symbols-1059.md#sym-1058858)

Комментарий исходника

```
call this whenever some material property is changed, as it will trigger shader recompilation
```

<a id="sym-1059003"></a>

## FMaterialStats::AddReferencedObjects

Source/Editor/MaterialEditor/Private/MaterialStats.h, строка 505 · prototype

```
void FMaterialStats::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058909)

Комментарий исходника

```
FGCObject interface
```

<a id="sym-1059004"></a>

## FMaterialStats::GetReferencerName

Source/Editor/MaterialEditor/Private/MaterialStats.h, строка 506 · function

```
FString FMaterialStats::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FMaterialStats". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 506–509

```
508 Возвращает TEXT("FMaterialStats")
```

<a id="sym-1059005"></a>

## FMaterialStats::RegisterTabs

Source/Editor/MaterialEditor/Private/MaterialStats.h, строка 516 · prototype

```
void FMaterialStats::RegisterTabs()
```

[Разбор связанной реализации](symbols-1059.md#sym-1058907)

Комментарий исходника

```
call this from chosen IMaterialEditor, when all other tabs are registered, to add the material stats grid tab and shader view menus
```

<a id="sym-1059006"></a>

## FMaterialStats::UnregisterTabs

Source/Editor/MaterialEditor/Private/MaterialStats.h, строка 519 · prototype

```
void FMaterialStats::UnregisterTabs()
```

[Разбор связанной реализации](symbols-1059.md#sym-1058908)

Комментарий исходника

```
call this from chosen IMaterialEditor, when all other tabs are unregistered, to remove material stats grid tab and shader view menus
```

<a id="sym-1059007"></a>

## FMaterialStats::Initialize

Source/Editor/MaterialEditor/Private/MaterialStats.h, строка 523 · prototype

```
void FMaterialStats::Initialize(IMaterialEditor * MaterialEditor,const bool bShowMaterialInstancesMenu,const bool bAllowIgnoringCompilationErrors)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058846)

Комментарий исходника

```
this function will do the setup procedure and its called from FMaterialStatsUtils::CreateMaterialStats()
```

<a id="sym-1059008"></a>

## FMaterialStats::Update

Source/Editor/MaterialEditor/Private/MaterialStats.h, строка 531 · prototype

```
void FMaterialStats::Update()
```

[Разбор связанной реализации](symbols-1059.md#sym-1058871)

Комментарий исходника

```
call this from chosen IMaterialEditor whenever an update to this analysis tool in appropriate
```

<a id="sym-1059009"></a>

## FMaterialStats::CacheAndCompilePendingShaders

Source/Editor/MaterialEditor/Private/MaterialStats.h, строка 534 · prototype

```
void FMaterialStats::CacheAndCompilePendingShaders()
```

[Разбор связанной реализации](symbols-1059.md#sym-1058872)

Комментарий исходника

```
call this to request caching required shaders regardless of cooldown
```

<a id="sym-1059010"></a>

## FMaterialStats::SetMaterial

Source/Editor/MaterialEditor/Private/MaterialStats.h, строка 537 · prototype

```
void FMaterialStats::SetMaterial(UMaterial * InMaterial,const TArray<TObjectPtr<UMaterialInstance>> & InDerivedMaterialInstances)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058873)

Комментарий исходника

```
this will set the material or material instance to be analyzed by this class
```

<a id="sym-1059011"></a>

## FMaterialStats::SetMaterial

Source/Editor/MaterialEditor/Private/MaterialStats.h, строка 538 · prototype

```
void FMaterialStats::SetMaterial(UMaterialInstance * InMaterialInstance)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058874)

<a id="sym-1059012"></a>

## FMaterialStats::AnyNewCompilationErrors

Source/Editor/MaterialEditor/Private/MaterialStats.h, строка 544 · prototype

```
bool FMaterialStats::AnyNewCompilationErrors(const int32 StartingFromInstanceIndex=0)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058875)

Комментарий исходника

```
returns true if any new compilation errors are discovered
```

<a id="sym-1059013"></a>

## FMaterialStats::GetPlatformsDB

Source/Editor/MaterialEditor/Private/MaterialStats.h, строка 551 · function

```
const TMapPlatformTypeSettings & FMaterialStats::GetPlatformsDB() const
```

Границы Ctags · строки 551–554

```
553 Возвращает ShaderPlatformStatsDB
```

<a id="sym-1059014"></a>

## FMaterialStats::GetPlatformsTypeDB

Source/Editor/MaterialEditor/Private/MaterialStats.h, строка 556 · function

```
const TMapPlatformSettings & FMaterialStats::GetPlatformsTypeDB() const
```

Границы Ctags · строки 556–559

```
558 Возвращает PlatformTypeDB
```

<a id="sym-1059015"></a>

## FMaterialStats::GetStatsGrid

Source/Editor/MaterialEditor/Private/MaterialStats.h, строка 561 · function

```
TSharedPtr<FMaterialStatsGrid> FMaterialStats::GetStatsGrid()
```

Границы Ctags · строки 561–564

```
563 Возвращает StatsGrid
```

<a id="sym-1059016"></a>

## FMaterialStats::GetOldStatsListing

Source/Editor/MaterialEditor/Private/MaterialStats.h, строка 566 · function

```
TSharedPtr<class IMessageLogListing> FMaterialStats::GetOldStatsListing()
```

Границы Ctags · строки 566–569

```
568 Возвращает OldStatsListing
```

<a id="sym-1059017"></a>

## FMaterialStats::IsShowingStats

Source/Editor/MaterialEditor/Private/MaterialStats.h, строка 571 · function

```
bool FMaterialStats::IsShowingStats() const
```

AST · строки 571–574

```
573 Возвращает bShowStats
```

<a id="sym-1059018"></a>

## FMaterialStats::IsShowingOldStats

Source/Editor/MaterialEditor/Private/MaterialStats.h, строка 576 · function

```
bool FMaterialStats::IsShowingOldStats() const
```

AST · строки 576–579

```
578 Возвращает bShowOldStats
```

<a id="sym-1059019"></a>

## FMaterialStats::SetMaterialsDisplayNames

Source/Editor/MaterialEditor/Private/MaterialStats.h, строка 581 · function

```
void FMaterialStats::SetMaterialsDisplayNames(const TArray<FString> & Names)
```

Выполняет присваивание MaterialNames из Names. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 581–584

```
583 Записывает в MaterialNames значение Names
```

<a id="sym-1059020"></a>

## FMaterialStats::GetMaterialName

Source/Editor/MaterialEditor/Private/MaterialStats.h, строка 586 · function

```
FString FMaterialStats::GetMaterialName(const int32 InstanceIndex) const
```

AST · строки 586–596

```
588 Если (InstanceIndex < MaterialNames.Num())
590   Возвращает MaterialNames[InstanceIndex]
592 Иначе
594   Возвращает TEXT("")
```

<a id="sym-1059021"></a>

## FMaterialStats::GetGridStatsTabName

Source/Editor/MaterialEditor/Private/MaterialStats.h, строка 598 · function

```
FName FMaterialStats::GetGridStatsTabName()
```

AST · строки 598–601

```
600 Возвращает StatsTabId
```

<a id="sym-1059022"></a>

## FMaterialStats::GetGridOldStatsTabName

Source/Editor/MaterialEditor/Private/MaterialStats.h, строка 603 · function

```
FName FMaterialStats::GetGridOldStatsTabName()
```

AST · строки 603–606

```
605 Возвращает OldStatsTabId
```

<a id="sym-1059023"></a>

## FMaterialStats::GetStatsQualityFlag

Source/Editor/MaterialEditor/Private/MaterialStats.h, строка 608 · function

```
bool FMaterialStats::GetStatsQualityFlag(const EMaterialQualityLevel::Type Quality)
```

AST · строки 608–612

```
610 Вызывает check(Quality < EMaterialQualityLevel::Num)
611 Возвращает bArrStatsQualitySelector[(int32)Quality]
```

<a id="sym-1059024"></a>

## FMaterialStats::GetStatsQualityFlagAlwaysOn

Source/Editor/MaterialEditor/Private/MaterialStats.h, строка 614 · function

```
bool FMaterialStats::GetStatsQualityFlagAlwaysOn(const EMaterialQualityLevel::Type Quality)
```

AST · строки 614–618

```
616 Вызывает check(Quality < EMaterialQualityLevel::Num)
617 Возвращает bArrStatsQualitySelectorAlwaysOn[(int32)Quality]
```

<a id="sym-1059025"></a>

## FMaterialStats::GetMaterialStatsDerivedMIOption

Source/Editor/MaterialEditor/Private/MaterialStats.h, строка 620 · function

```
EMaterialStatsDerivedMIOption FMaterialStats::GetMaterialStatsDerivedMIOption() const
```

Границы Ctags · строки 620–623

```
622 Возвращает MaterialStatsDerivedMIOption
```

<a id="sym-1059026"></a>

## FMaterialStats::GetProvideDerivedMIFlag

Source/Editor/MaterialEditor/Private/MaterialStats.h, строка 625 · function

```
bool FMaterialStats::GetProvideDerivedMIFlag() const
```

Результат определяет оператор != для левого операнда MaterialStatsDerivedMIOption и правого операнда EMaterialStatsDerivedMIOption::Ignore.

AST · строки 625–628

```
627 Возвращает MaterialStatsDerivedMIOption != EMaterialStatsDerivedMIOption::Ignore
```

<a id="sym-1059027"></a>

## FMaterialStats::GetGridStatsWidget

Source/Editor/MaterialEditor/Private/MaterialStats.h, строка 630 · function

```
TSharedPtr<class SMaterialEditorStatsWidget> FMaterialStats::GetGridStatsWidget()
```

Границы Ctags · строки 630–633

```
632 Возвращает GridStatsWidget
```

<a id="sym-1059028"></a>

## FShaderPlatformSettings::~FShaderPlatformSettings

Source/Editor/MaterialEditor/Private/MaterialStats.h, строка 640 · function

```
FShaderPlatformSettings::~FShaderPlatformSettings()
```

Передаёт управление ClearResources без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 640–643

```
642 Вызывает ClearResources()
```

<a id="sym-1059029"></a>

## FShaderPlatformSettings::GetPlatformName

Source/Editor/MaterialEditor/Private/MaterialStats.h, строка 645 · function

```
FName FShaderPlatformSettings::GetPlatformName() const
```

AST · строки 645–648

```
647 Возвращает PlatformName
```

<a id="sym-1059030"></a>

## FShaderPlatformSettings::GetPlatformID

Source/Editor/MaterialEditor/Private/MaterialStats.h, строка 650 · function

```
FName FShaderPlatformSettings::GetPlatformID() const
```

AST · строки 650–653

```
652 Возвращает PlatformNameID
```

<a id="sym-1059031"></a>

## FShaderPlatformSettings::GetCategoryType

Source/Editor/MaterialEditor/Private/MaterialStats.h, строка 655 · function

```
EPlatformCategoryType FShaderPlatformSettings::GetCategoryType() const
```

Границы Ctags · строки 655–658

```
657 Возвращает PlatformType
```

<a id="sym-1059032"></a>

## FShaderPlatformSettings::GetPlatformDescription

Source/Editor/MaterialEditor/Private/MaterialStats.h, строка 660 · function

```
FString FShaderPlatformSettings::GetPlatformDescription() const
```

AST · строки 660–663

```
662 Возвращает PlatformDescription
```

<a id="sym-1059033"></a>

## FShaderPlatformSettings::GetShaderViewerScrollBox

Source/Editor/MaterialEditor/Private/MaterialStats.h, строка 665 · function

```
TSharedPtr<class SScrollBox> FShaderPlatformSettings::GetShaderViewerScrollBox(const EMaterialQualityLevel::Type QualityLevel)
```

Границы Ctags · строки 665–669

```
667 Объявляет — FPlatformData& SomePlatformData = GetPlatformData(QualityLevel);
668 Возвращает SomePlatformData.CodeScrollBox
```

<a id="sym-1059034"></a>

## FShaderPlatformSettings::SetCodeViewerTab

Source/Editor/MaterialEditor/Private/MaterialStats.h, строка 671 · function

```
void FShaderPlatformSettings::SetCodeViewerTab(const EMaterialQualityLevel::Type QualityLevel,TSharedRef<SDockTab> Tab)
```

AST · строки 671–675

```
673 Объявляет — FPlatformData& SomePlatformData = GetPlatformData(QualityLevel);
674 Записывает в SomePlatformData.CodeViewerTab значение Tab
```

<a id="sym-1059035"></a>

## FShaderPlatformSettings::GetCodeViewerTab

Source/Editor/MaterialEditor/Private/MaterialStats.h, строка 677 · function

```
TWeakPtr<class SDockTab> FShaderPlatformSettings::GetCodeViewerTab(const EMaterialQualityLevel::Type QualityLevel)
```

Границы Ctags · строки 677–681

```
679 Объявляет — FPlatformData& SomePlatformData = GetPlatformData(QualityLevel);
680 Возвращает SomePlatformData.CodeViewerTab
```

<a id="sym-1059036"></a>

## FShaderPlatformSettings::GetShaderEntries

Source/Editor/MaterialEditor/Private/MaterialStats.h, строка 683 · function

```
const TArray<TSharedPtr<FMaterialShaderEntry>> * FShaderPlatformSettings::GetShaderEntries(const EMaterialQualityLevel::Type QualityLevel,const int32 InstanceIndex)
```

AST · строки 683–695

```
685 Вызывает check(QualityLevel < EMaterialQualityLevel::Num)
686 Если (InstanceIndex < PlatformData[QualityLevel].Instances.Num())
688   Объявляет — auto& InstanceData = GetInstanceData(QualityLevel, InstanceIndex);
689   Возвращает &InstanceData.ArrShaderEntries
691 Иначе
693   Возвращает nullptr
```

<a id="sym-1059037"></a>

## FShaderPlatformSettings::SetExtractStatsFlag

Source/Editor/MaterialEditor/Private/MaterialStats.h, строка 697 · function

```
void FShaderPlatformSettings::SetExtractStatsFlag(const EMaterialQualityLevel::Type QualityType,const bool bValue)
```

AST · строки 697–701

```
699 Вызывает check(QualityType != EMaterialQualityLevel::Num)
700 Записывает в PlatformData[QualityType].bExtractStats значение bValue
```

<a id="sym-1059038"></a>

## FShaderPlatformSettings::IsCodeViewAllowed

Source/Editor/MaterialEditor/Private/MaterialStats.h, строка 703 · function

```
bool FShaderPlatformSettings::IsCodeViewAllowed() const
```

AST · строки 703–706

```
705 Возвращает bAllowCodeView
```

<a id="sym-1059039"></a>

## FShaderPlatformSettings::IsStatsGridPresenceAllowed

Source/Editor/MaterialEditor/Private/MaterialStats.h, строка 708 · function

```
bool FShaderPlatformSettings::IsStatsGridPresenceAllowed() const
```

AST · строки 708–711

```
710 Возвращает bAllowPresenceInGrid
```

<a id="sym-1059040"></a>

## FShaderPlatformSettings::SetCodeViewNeeded

Source/Editor/MaterialEditor/Private/MaterialStats.h, строка 713 · function

```
void FShaderPlatformSettings::SetCodeViewNeeded(const EMaterialQualityLevel::Type Quality,const bool bValue)
```

AST · строки 713–716

```
715 Записывает в PlatformData[Quality].bExtractCode значение bValue
```

<a id="sym-1059041"></a>

## FShaderPlatformSettings::IsPresentInGrid

Source/Editor/MaterialEditor/Private/MaterialStats.h, строка 718 · function

```
bool FShaderPlatformSettings::IsPresentInGrid() const
```

AST · строки 718–721

```
720 Возвращает bPresentInGrid
```

<a id="sym-1059042"></a>

## FShaderPlatformSettings::IsAlwaysOn

Source/Editor/MaterialEditor/Private/MaterialStats.h, строка 723 · function

```
bool FShaderPlatformSettings::IsAlwaysOn() const
```

AST · строки 723–726

```
725 Возвращает bAlwaysOn
```

<a id="sym-1059043"></a>

## FShaderPlatformSettings::FlipPresentInGrid

Source/Editor/MaterialEditor/Private/MaterialStats.h, строка 728 · function

```
bool FShaderPlatformSettings::FlipPresentInGrid()
```

AST · строки 728–733

```
730 Вызывает SetPresentInGrid(!IsPresentInGrid())
732 Возвращает IsPresentInGrid()
```

<a id="sym-1059044"></a>

## FShaderPlatformSettings::SetPresentInGrid

Source/Editor/MaterialEditor/Private/MaterialStats.h, строка 735 · function

```
void FShaderPlatformSettings::SetPresentInGrid(const bool bValue)
```

AST · строки 735–755

```
737 Если (bAllowPresenceInGrid)
739   Если (!bAlwaysOn)
741     Записывает в bPresentInGrid значение bValue
743   Иначе
743     Если (bValue == true)
745       Записывает в bPresentInGrid значение bValue
748 Иначе
750   Если (bValue == false)
752     Записывает в bPresentInGrid значение bValue
```

<a id="sym-1059045"></a>

## FShaderPlatformSettings::SetNeedShaderCompilation

Source/Editor/MaterialEditor/Private/MaterialStats.h, строка 757 · function

```
void FShaderPlatformSettings::SetNeedShaderCompilation(const EMaterialQualityLevel::Type QualityLevel,const bool bValue,const bool bOnlyCompileDerivedMI)
```

AST · строки 757–766

```
759 Вызывает check(QualityLevel < EMaterialQualityLevel::Num)
760 Цикл — for (int32 InstancesIndex = 0; InstancesIndex < PlatformData[QualityLevel].Instances.Num(); ++InstancesIndex)
762   Объявляет — auto& Instance = GetInstanceData(QualityLevel, InstancesIndex);
763   Записывает в Instance.bNeedShaderRecompilation значение bValue
764   Записывает в Instance.bOnlyCompileMostComplexShader значение (InstancesIndex > 0) && bOnlyCompileDerivedMI
```

<a id="sym-1059046"></a>

## FShaderPlatformSettings::GetPlatformShaderType

Source/Editor/MaterialEditor/Private/MaterialStats.h, строка 768 · function

```
EShaderPlatform FShaderPlatformSettings::GetPlatformShaderType() const
```

Границы Ctags · строки 768–771

```
770 Возвращает PlatformShaderID
```

<a id="sym-1059047"></a>

## FShaderPlatformSettings::GetPlatformData

Source/Editor/MaterialEditor/Private/MaterialStats.h, строка 773 · function

```
FShaderPlatformSettings::FPlatformData & FShaderPlatformSettings::GetPlatformData(const EMaterialQualityLevel::Type QualityLevel)
```

Границы Ctags · строки 773–777

```
775 Вызывает check(QualityLevel < EMaterialQualityLevel::Num)
776 Возвращает PlatformData[QualityLevel]
```

<a id="sym-1059048"></a>

## FShaderPlatformSettings::GetInstanceData

Source/Editor/MaterialEditor/Private/MaterialStats.h, строка 779 · function

```
FShaderPlatformSettings::FInstanceData & FShaderPlatformSettings::GetInstanceData(const EMaterialQualityLevel::Type QualityLevel,const int32 InstanceIndex)
```

Границы Ctags · строки 779–783

```
781 Вызывает check(QualityLevel < EMaterialQualityLevel::Num)
782 Возвращает PlatformData[QualityLevel].Instances[InstanceIndex]
```

<a id="sym-1059049"></a>

## FMaterialResourceStats::SetupExtraCompilationSettings

Source/Editor/MaterialEditor/Private/MaterialStatsCommon.cpp, строка 18 · function

```
void FMaterialResourceStats::SetupExtraCompilationSettings(FExtraShaderCompilerSettings & Settings) const
```

AST · строки 18–22

```
20 Записывает в Settings.bExtractShaderSource значение true
21 Вызывает FMaterialStatsUtils::GetPlatformOfflineCompilerSettings(GetShaderPlatform(), Settings)
```

<a id="sym-1059050"></a>

## FMaterialStatsUtils::CreateMaterialStats

Source/Editor/MaterialEditor/Private/MaterialStatsCommon.cpp, строка 30 · function

```
TSharedPtr<FMaterialStats> FMaterialStatsUtils::CreateMaterialStats(class IMaterialEditor * MaterialEditor,const bool bShowMaterialInstancesMenu,const bool bAllowIgnoringCompilationErrors)
```

AST · строки 30–36

```
32 Объявляет — TSharedPtr<FMaterialStats> MaterialStats = MakeShareable(new FMaterialStats());
33 Вызывает MaterialStats->Initialize(MaterialEditor, bShowMaterialInstancesMenu, bAllowIgnoringCompilationErrors)
35 Возвращает MaterialStats
```

<a id="sym-1059051"></a>

## FMaterialStatsUtils::MaterialQualityToString

Source/Editor/MaterialEditor/Private/MaterialStatsCommon.cpp, строка 38 · function

```
FString FMaterialStatsUtils::MaterialQualityToString(const EMaterialQualityLevel::Type Quality)
```

AST · строки 38–59

```
40 Объявляет — FString StrQuality;
42 Выбор ветви — switch (Quality)
44   Ветка EMaterialQualityLevel::High
45     Записывает в StrQuality значение TEXT("High Quality")
46     Выходит из ближайшего цикла или switch — break;
47   Ветка EMaterialQualityLevel::Medium
48     Записывает в StrQuality значение TEXT("Medium Quality")
49     Выходит из ближайшего цикла или switch — break;
50   Ветка EMaterialQualityLevel::Low
51     Записывает в StrQuality значение TEXT("Low Quality")
52     Выходит из ближайшего цикла или switch — break;
53   Ветка EMaterialQualityLevel::Epic
54     Записывает в StrQuality значение TEXT("Epic Quality")
55     Выходит из ближайшего цикла или switch — break;
58 Возвращает StrQuality
```

<a id="sym-1059052"></a>

## FMaterialStatsUtils::MaterialQualityToShortString

Source/Editor/MaterialEditor/Private/MaterialStatsCommon.cpp, строка 61 · function

```
FString FMaterialStatsUtils::MaterialQualityToShortString(const EMaterialQualityLevel::Type Quality)
```

AST · строки 61–82

```
63 Объявляет — FString StrQuality;
65 Выбор ветви — switch (Quality)
67   Ветка EMaterialQualityLevel::High
68     Записывает в StrQuality значение TEXT("High")
69     Выходит из ближайшего цикла или switch — break;
70   Ветка EMaterialQualityLevel::Medium
71     Записывает в StrQuality значение TEXT("Medium")
72     Выходит из ближайшего цикла или switch — break;
73   Ветка EMaterialQualityLevel::Low
74     Записывает в StrQuality значение TEXT("Low")
75     Выходит из ближайшего цикла или switch — break;
76   Ветка EMaterialQualityLevel::Epic
77     Записывает в StrQuality значение TEXT("Epic")
78     Выходит из ближайшего цикла или switch — break;
81 Возвращает StrQuality
```

<a id="sym-1059053"></a>

## FMaterialStatsUtils::StringToMaterialQuality

Source/Editor/MaterialEditor/Private/MaterialStatsCommon.cpp, строка 84 · function

```
EMaterialQualityLevel::Type FMaterialStatsUtils::StringToMaterialQuality(const FString & StrQuality)
```

AST · строки 84–104

```
86 Если (StrQuality.Equals(TEXT("High Quality")))
88   Возвращает EMaterialQualityLevel::High
90 Иначе
90   Если (StrQuality.Equals(TEXT("Medium Quality")))
92     Возвращает EMaterialQualityLevel::Medium
94   Иначе
94     Если (StrQuality.Equals(TEXT("Low Quality")))
96       Возвращает EMaterialQualityLevel::Low
98     Иначе
98       Если (StrQuality.Equals(TEXT("Epic Quality")))
100         Возвращает EMaterialQualityLevel::Epic
103 Возвращает EMaterialQualityLevel::Num
```

<a id="sym-1059054"></a>

## FMaterialStatsUtils::GetPlatformTypeName

Source/Editor/MaterialEditor/Private/MaterialStatsCommon.cpp, строка 106 · function

```
FString FMaterialStatsUtils::GetPlatformTypeName(const EPlatformCategoryType InEnumValue)
```

AST · строки 106–127

```
108 Объявляет — FString PlatformName;
110 Выбор ветви — switch (InEnumValue)
112   Ветка EPlatformCategoryType::Desktop
113     Записывает в PlatformName значение FString("Desktop")
114     Выходит из ближайшего цикла или switch — break;
115   Ветка EPlatformCategoryType::Android
116     Записывает в PlatformName значение FString("Android")
117     Выходит из ближайшего цикла или switch — break;
118   Ветка EPlatformCategoryType::IOS
119     Записывает в PlatformName значение FString("IOS")
120     Выходит из ближайшего цикла или switch — break;
121   Ветка EPlatformCategoryType::Console
122     Записывает в PlatformName значение FString("Console")
123     Выходит из ближайшего цикла или switch — break;
126 Возвращает PlatformName
```

<a id="sym-1059055"></a>

## FMaterialStatsUtils::ShaderPlatformTypeName

Source/Editor/MaterialEditor/Private/MaterialStatsCommon.cpp, строка 129 · function

```
FString FMaterialStatsUtils::ShaderPlatformTypeName(const EShaderPlatform PlatformID)
```

AST · строки 129–137

```
131 Объявляет — FString FormatName = LexToString(PlatformID);
132 Если (FormatName.StartsWith(TEXT("SF_")))
134   Вызывает FormatName.MidInline(3, MAX_int32, EAllowShrinking::No)
136 Возвращает FormatName
```

<a id="sym-1059056"></a>

## FMaterialStatsUtils::GetPlatformOfflineCompilerPath

Source/Editor/MaterialEditor/Private/MaterialStatsCommon.cpp, строка 139 · function

```
FString FMaterialStatsUtils::GetPlatformOfflineCompilerPath(const EShaderPlatform ShaderPlatform)
```

AST · строки 139–144

```
141 Объявляет — FExtraShaderCompilerSettings SCSettings;
142 Вызывает GetPlatformOfflineCompilerSettings(ShaderPlatform, SCSettings)
143 Возвращает SCSettings.OfflineCompilerPath
```

<a id="sym-1059057"></a>

## FMaterialStatsUtils::GetPlatformOfflineCompilerSettings

Source/Editor/MaterialEditor/Private/MaterialStatsCommon.cpp, строка 146 · function

```
void FMaterialStatsUtils::GetPlatformOfflineCompilerSettings(const EShaderPlatform ShaderPlatform,FExtraShaderCompilerSettings & SCSettings)
```

AST · строки 146–177

```
148 Объявляет — auto GetSCType = [](EOfflineShaderCompiler SC) { switch (SC) { case EOfflineShaderCompiler::Mali: return EOfflineShaderCompilerType::Mali; case EOfflineShaderCompiler::Adreno: return EOfflineShaderCompilerType::Adreno; default: return EOfflineShaderCompilerType::Num; } };
160 Если (FDataDrivenShaderPlatformInfo::GetNeedsOfflineCompiler(ShaderPlatform))
162   Если (FDataDrivenShaderPlatformInfo::GetIsAndroidOpenGLES(ShaderPlatform) || (FDataDrivenShaderPlatformInfo::GetIsLanguageVulkan(ShaderPlatform) && FDataDrivenShaderPlatformInfo::GetIsMobile(ShaderPlatform)))
165     Записывает в SCSettings.OfflineCompiler значение GetSCType(GetDefault<UMaterialEditorSettings>()->OfflineCompiler)
166     Записывает в SCSettings.OfflineCompilerPath значение FPaths::ConvertRelativePathToFull(GetDefault<UMaterialEditorSettings>()->OfflineCompilerPath.FilePath)
167     Записывает в SCSettings.GPUTarget значение GetDefault<UMaterialEditorSettings>()->GPUTarget
168     Записывает в SCSettings.bDumpAll значение GetDefault<UMaterialEditorSettings>()->bDumpAll
169     Записывает в SCSettings.bSaveCompilerStatsFiles значение GetDefault<UMaterialEditorSettings>()->bSaveCompilerStatsFiles
170     Объявляет — static const auto CVarMobileMultiView = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("vr.MobileMultiView"));
171     Записывает в SCSettings.bMobileMultiView значение (CVarMobileMultiView && CVarMobileMultiView->GetValueOnAnyThread() != 0)
172     Завершает вызов без значения
175 Записывает в SCSettings.OfflineCompiler значение EOfflineShaderCompilerType::Num
176 Завершает вызов без значения
```

<a id="sym-1059058"></a>

## FMaterialStatsUtils::GetPlatformOfflineCompilerSettings::__anon08eabd420102

Source/Editor/MaterialEditor/Private/MaterialStatsCommon.cpp, строка 149 · function

```
FMaterialStatsUtils::GetPlatformOfflineCompilerSettings::__anon08eabd420102(EOfflineShaderCompiler SC)
```

Лямбда AST · строки 149–159

```
148 Захват лямбды — []
150 Выбор ветви — switch (SC)
152   Ветка EOfflineShaderCompiler::Mali
153     Возвращает EOfflineShaderCompilerType::Mali
154   Ветка EOfflineShaderCompiler::Adreno
155     Возвращает EOfflineShaderCompilerType::Adreno
156   Ветка default
157     Возвращает EOfflineShaderCompilerType::Num
```

<a id="sym-1059059"></a>

## FMaterialStatsUtils::IsPlatformOfflineCompilerAvailable

Source/Editor/MaterialEditor/Private/MaterialStatsCommon.cpp, строка 179 · function

```
bool FMaterialStatsUtils::IsPlatformOfflineCompilerAvailable(const EShaderPlatform ShaderPlatform)
```

AST · строки 179–187

```
181 Объявляет — FExtraShaderCompilerSettings Settings;
182 Вызывает GetPlatformOfflineCompilerSettings(ShaderPlatform, Settings)
184 Объявляет — bool bCompilerExists = FPaths::FileExists(Settings.OfflineCompilerPath);
186 Возвращает bCompilerExists
```

<a id="sym-1059060"></a>

## FMaterialStatsUtils::PlatformNeedsOfflineCompiler

Source/Editor/MaterialEditor/Private/MaterialStatsCommon.cpp, строка 189 · function

```
bool FMaterialStatsUtils::PlatformNeedsOfflineCompiler(const EShaderPlatform ShaderPlatform)
```

Возвращает результат FDataDrivenShaderPlatformInfo::GetNeedsOfflineCompiler с аргументами ShaderPlatform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 189–192

```
191 Возвращает FDataDrivenShaderPlatformInfo::GetNeedsOfflineCompiler(ShaderPlatform)
```

<a id="sym-1059061"></a>

## FMaterialStatsUtils::RepresentativeShaderTypeToString

Source/Editor/MaterialEditor/Private/MaterialStatsCommon.cpp, строка 194 · function

```
FString FMaterialStatsUtils::RepresentativeShaderTypeToString(const ERepresentativeShader ShaderType)
```

AST · строки 194–240

```
196 Выбор ветви — switch (ShaderType)
198   Ветка ERepresentativeShader::StationarySurface
199     Возвращает TEXT("Stationary surface")
201   Ветка ERepresentativeShader::StationarySurfaceCSM
202     Возвращает TEXT("Stationary surface + CSM")
204   Ветка ERepresentativeShader::StationarySurfaceNPointLights
205     Возвращает TEXT("Stationary surface + Point Lights")
207   Ветка ERepresentativeShader::DynamicallyLitObject
208     Возвращает TEXT("Dynamically lit object")
210   Ветка ERepresentativeShader::StaticMesh
211     Возвращает TEXT("Static Mesh")
213   Ветка ERepresentativeShader::SkeletalMesh
214     Возвращает TEXT("Skeletal Mesh")
216   Ветка ERepresentativeShader::SkinnedCloth
217     Возвращает TEXT("Skinned Cloth")
219   Ветка ERepresentativeShader::NaniteMesh
220     Возвращает TEXT("Nanite Mesh")
222   Ветка ERepresentativeShader::UIDefaultFragmentShader
223     Возвращает TEXT("UI Pixel Shader")
225   Ветка ERepresentativeShader::UIDynamicFragmentShader
226     Возвращает TEXT("UI Pixel Shader (Dynamic)")
228   Ветка ERepresentativeShader::UIDefaultVertexShader
229     Возвращает TEXT("UI Vertex Shader")
231   Ветка ERepresentativeShader::UIInstancedVertexShader
232     Возвращает TEXT("UI Instanced Vertex Shader")
234   Ветка ERepresentativeShader::RuntimeVirtualTextureOutput
235     Возвращает TEXT("Runtime Virtual Texture Output")
237   Ветка default
238     Возвращает TEXT("Unknown shader name")
```

<a id="sym-1059062"></a>

## FMaterialStatsUtils::PlatformTypeColor

Source/Editor/MaterialEditor/Private/MaterialStatsCommon.cpp, строка 242 · function

```
FSlateColor FMaterialStatsUtils::PlatformTypeColor(EPlatformCategoryType PlatformType)
```

AST · строки 242–266

```
244 Объявляет — FSlateColor Color(FStyleColors::Foreground);
246 Выбор ветви — switch (PlatformType)
248   Ветка EPlatformCategoryType::Desktop
249     Записывает в Color значение FStyleColors::AccentBlue
250     Выходит из ближайшего цикла или switch — break;
251   Ветка EPlatformCategoryType::Android
252     Записывает в Color значение FStyleColors::AccentGreen
253     Выходит из ближайшего цикла или switch — break;
254   Ветка EPlatformCategoryType::IOS
255     Записывает в Color значение FStyleColors::AccentYellow
256     Выходит из ближайшего цикла или switch — break;
257   Ветка EPlatformCategoryType::Console
258     Записывает в Color значение FStyleColors::AccentPurple
259     Выходит из ближайшего цикла или switch — break;
261   Ветка default
262     Возвращает Color
265 Возвращает Color
```

<a id="sym-1059063"></a>

## FMaterialStatsUtils::QualitySettingColor

Source/Editor/MaterialEditor/Private/MaterialStatsCommon.cpp, строка 268 · function

```
FSlateColor FMaterialStatsUtils::QualitySettingColor(const EMaterialQualityLevel::Type QualityType)
```

AST · строки 268–283

```
270 Выбор ветви — switch (QualityType)
272   Ветка EMaterialQualityLevel::Low
273     Возвращает FStyleColors::AccentGreen
274   Ветка EMaterialQualityLevel::High
275     Возвращает FStyleColors::AccentOrange
276   Ветка EMaterialQualityLevel::Medium
277     Возвращает FStyleColors::Warning
278   Ветка EMaterialQualityLevel::Epic
279     Возвращает FStyleColors::Error
280   Ветка default
281     Возвращает FStyleColors::Foreground
```

<a id="sym-1059064"></a>

## FMaterialStatsUtils::GetRepresentativeShaderTypesAndDescriptions

Source/Editor/MaterialEditor/Private/MaterialStatsCommon.cpp, строка 285 · function

```
void FMaterialStatsUtils::GetRepresentativeShaderTypesAndDescriptions(TMap<FName,TArray<FRepresentativeShaderInfo>> & ShaderTypeNamesAndDescriptions,const FMaterial * TargetMaterial)
```

AST · строки 285–446

```
287 Объявляет — static const FName FLocalVertexFactoryName = FLocalVertexFactory::StaticType.GetFName();
288 Объявляет — static const FName FGPUFactoryName = TEXT("TGPUSkinVertexFactoryDefault");
289 Объявляет — static const FName FClothVertexFactoryName = TEXT("TGPUSkinAPEXClothVertexFactoryDefault");
290 Объявляет — static const FName FNaniteVertexFactoryName = TEXT("FNaniteVertexFactory");
292 Если (TargetMaterial->IsUIMaterial())
294   Объявляет — static FName TSlateMaterialShaderPSDefaultName = TEXT("TSlateMaterialShaderPSDefault");
295   Вызывает ShaderTypeNamesAndDescriptions.FindOrAdd(FLocalVertexFactoryName) .Add(FRepresentativeShaderInfo(ERepresentativeShader::UIDefaultFragmentShader, TSlateMaterialShaderPSDefaultName, TEXT("Default UI Pixel Shader")))
298   Объявляет — static FName TSlateMaterialShaderPSDynamicName = TEXT("TSlateMaterialShaderPSDynamic");
299   Вызывает ShaderTypeNamesAndDescriptions.FindOrAdd(FLocalVertexFactoryName) .Add(FRepresentativeShaderInfo(ERepresentativeShader::UIDynamicFragmentShader, TSlateMaterialShaderPSDynamicName, TEXT("Dynamic UI Pixel Shader")))
302   Объявляет — static FName TSlateMaterialShaderVSfalseName = TEXT("TSlateMaterialShaderVSfalse");
303   Вызывает ShaderTypeNamesAndDescriptions.FindOrAdd(FLocalVertexFactoryName) .Add(FRepresentativeShaderInfo(ERepresentativeShader::UIDefaultVertexShader, TSlateMaterialShaderVSfalseName, TEXT("Default UI Vertex Shader")))
306   Объявляет — static FName TSlateMaterialShaderVStrueName = TEXT("TSlateMaterialShaderVStrue");
307   Вызывает ShaderTypeNamesAndDescriptions.FindOrAdd(FLocalVertexFactoryName) .Add(FRepresentativeShaderInfo(ERepresentativeShader::UIInstancedVertexShader, TSlateMaterialShaderVStrueName, TEXT("Instanced UI Vertex Shader")))
310 Иначе
310   Если (TargetMaterial->GetFeatureLevel() >= ERHIFeatureLevel::SM5)
312     Объявляет — static FName TBasePassPSFNoLightMapPolicyName = TEXT("TBasePassPSFNoLightMapPolicy");
314     Объявляет — const bool bTranslucent = IsTranslucentBlendMode(*TargetMaterial);
315     Если (TargetMaterial->GetShadingModels().IsUnlit())
317       Вызывает ShaderTypeNamesAndDescriptions.FindOrAdd(FLocalVertexFactoryName) .Add(FRepresentativeShaderInfo( ERepresentativeShader::StationarySurface, TBasePassPSFNoLightMapPolicyName, TBasePassPSFNoLightMapPolicyName.ToString()))
323     Иначе
325       Вызывает ShaderTypeNamesAndDescriptions.FindOrAdd(FLocalVertexFactoryName) .Add(FRepresentativeShaderInfo( ERepresentativeShader::DynamicallyLitObject, TBasePassPSFNoLightMapPolicyName, TBasePassPSFNoLightMapPolicyName.ToString()))
331       Если (IsStaticLightingAllowed())
333         Если (TargetMaterial->IsUsedWithStaticLighting())
335           Объявляет — static FName TBasePassPSTLightMapPolicyName = TEXT("TBasePassPSTDistanceFieldShadowsAndLightMapPolicyHQ");
336           Вызывает ShaderTypeNamesAndDescriptions.FindOrAdd(FLocalVertexFactoryName) .Add(FRepresentativeShaderInfo(ERepresentativeShader::StationarySurface, TBasePassPSTLightMapPolicyName, TEXT("Base pass shader with Surface Lightmap")))
340         Объявляет — static FName TBasePassPSFPrecomputedVolumetricLightmapLightingPolicyName = TEXT("TBasePassPSFPrecomputedVolumetricLightmapLightingPolicy");
341         Вызывает ShaderTypeNamesAndDescriptions.FindOrAdd(FLocalVertexFactoryName) .Add(FRepresentativeShaderInfo(ERepresentativeShader::DynamicallyLitObject, TBasePassPSFPrecomputedVolumetricLightmapLightingPolicyName, TEXT("Base pass shader with Volumetric Lightmap")))
346     Объявляет — static FName TBasePassVSFNoLightMapPolicyName = TEXT("TBasePassVSFNoLightMapPolicy");
347     Вызывает ShaderTypeNamesAndDescriptions.FindOrAdd(FLocalVertexFactoryName) .Add(FRepresentativeShaderInfo(ERepresentativeShader::StaticMesh, TBasePassVSFNoLightMapPolicyName, TEXT("Base pass vertex shader")))
350     Если (TargetMaterial->IsUsedWithSkeletalMesh() || TargetMaterial->IsUsedWithMorphTargets())
352       Вызывает ShaderTypeNamesAndDescriptions.FindOrAdd(FGPUFactoryName) .Add(FRepresentativeShaderInfo(ERepresentativeShader::SkeletalMesh, TBasePassVSFNoLightMapPolicyName, TEXT("Base pass vertex shader")))
355     Если (TargetMaterial->IsUsedWithAPEXCloth())
357       Вызывает ShaderTypeNamesAndDescriptions.FindOrAdd(FClothVertexFactoryName) .Add(FRepresentativeShaderInfo(ERepresentativeShader::SkinnedCloth, TBasePassVSFNoLightMapPolicyName, TEXT("Base pass vertex shader")))
361     Если (TargetMaterial->GetFeatureLevel() >= ERHIFeatureLevel::SM6)
363       Если (TargetMaterial->IsUsedWithNanite())
365         Объявляет — static FName TBasePassCSFNoLightMapPolicyName = TEXT("TBasePassCSFNoLightMapPolicy");
366         Вызывает ShaderTypeNamesAndDescriptions.FindOrAdd(FNaniteVertexFactoryName) .Add(FRepresentativeShaderInfo(ERepresentativeShader::NaniteMesh, TBasePassCSFNoLightMapPolicyName, TEXT("Nanite Compute Shader")))
373     Вызывает ShaderTypeNamesAndDescriptions.FindOrAdd(FLocalVertexFactoryName) .Add(FRepresentativeShaderInfo(ERepresentativeShader::StationarySurface, FName(TEXT("TBasePassPSFCachedVolumeIndirectLightingPolicy")), TEXT("MaxSampler")))
377     Если (TargetMaterial->HasRuntimeVirtualTextureOutput())
379       Объявляет — static const FName LandscapeFactoryName = TEXT("FLandscapeVertexFactory");
380       Объявляет — static const FName RuntimeVirtualTexturePSName = TEXT("TVirtualTexturePSBaseColorNormalSpecular");
382       Вызывает ShaderTypeNamesAndDescriptions.FindOrAdd(LandscapeFactoryName) .Add(FRepresentativeShaderInfo(ERepresentativeShader::RuntimeVirtualTextureOutput, FName(RuntimeVirtualTexturePSName), TEXT("Runtime Virtual Texture Output")))
386   Иначе
388     Объявляет — static const FName TMobileBasePassVSFNoLightMapPolicyName = TEXT("TMobileBasePassVSFNoLightMapPolicy");
389     Объявляет — static const FName TMobileBasePassPSFNoLightMapPolicyName = TEXT("TMobileBasePassPSFNoLightMapPolicy");
391     Если (TargetMaterial->GetShadingModels().IsUnlit())
393       Вызывает ShaderTypeNamesAndDescriptions.Add(FLocalVertexFactoryName) .Add(FRepresentativeShaderInfo(ERepresentativeShader::StationarySurface, TMobileBasePassPSFNoLightMapPolicyName, TEXT("Mobile base pass shader without light map")))
397     Иначе
399       Если (IsStaticLightingAllowed() && TargetMaterial->IsUsedWithStaticLighting())
401         Объявляет — static auto* CVarAllowDistanceFieldShadows = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.Mobile.AllowDistanceFieldShadows"));
402         Объявляет — const bool bAllowDistanceFieldShadows = CVarAllowDistanceFieldShadows->GetValueOnAnyThread() != 0;
403         Если (bAllowDistanceFieldShadows)
406           Объявляет — static const FName TMobileBasePassPSFMobileDistanceFieldShadowsAndLQLightMapPolicyName = TEXT("TMobileBasePassPSFMobileDistanceFieldShadowsAndLQLightMapPolicy");
409           Вызывает ShaderTypeNamesAndDescriptions.FindOrAdd(FLocalVertexFactoryName) .Add(FRepresentativeShaderInfo(ERepresentativeShader::StationarySurface, TMobileBasePassPSFMobileDistanceFieldShadowsAndLQLightMapPolicyName, TEXT("Mobile base pass shader with distance field shadows")))
413         Иначе
415           Объявляет — static const FName TMobileBasePassPSTLightMapPolicyLQName = TEXT("TMobileBasePassPSTLightMapPolicyLQ");
418           Вызывает ShaderTypeNamesAndDescriptions.FindOrAdd(FLocalVertexFactoryName) .Add(FRepresentativeShaderInfo(ERepresentativeShader::StationarySurface, TMobileBasePassPSTLightMapPolicyLQName, TEXT("Mobile base pass shader with static lighting")))
424       Вызывает ShaderTypeNamesAndDescriptions.FindOrAdd(FLocalVertexFactoryName) .Add(FRepresentativeShaderInfo(ERepresentativeShader::DynamicallyLitObject, TMobileBasePassPSFNoLightMapPolicyName, TEXT("Mobile base pass shader with only dynamic lighting")))
429     Вызывает ShaderTypeNamesAndDescriptions.FindOrAdd(FLocalVertexFactoryName) .Add(FRepresentativeShaderInfo(ERepresentativeShader::StaticMesh, TMobileBasePassVSFNoLightMapPolicyName, TEXT("Mobile base pass vertex shader")))
433     Если (TargetMaterial->IsUsedWithSkeletalMesh() || TargetMaterial->IsUsedWithMorphTargets())
435       Вызывает ShaderTypeNamesAndDescriptions.FindOrAdd(FGPUFactoryName) .Add(FRepresentativeShaderInfo(ERepresentativeShader::SkeletalMesh, TMobileBasePassVSFNoLightMapPolicyName, TEXT("Mobile base pass vertex shader")))
439     Если (TargetMaterial->IsUsedWithAPEXCloth())
441       Вызывает ShaderTypeNamesAndDescriptions.FindOrAdd(FClothVertexFactoryName) .Add(FRepresentativeShaderInfo(ERepresentativeShader::SkinnedCloth, TMobileBasePassVSFNoLightMapPolicyName, TEXT("Mobile base pass vertex shader")))
```

<a id="sym-1059065"></a>

## GenericShaderStatsToString

Source/Editor/MaterialEditor/Private/MaterialStatsCommon.cpp, строка 450 · function

```
FString GenericShaderStatsToString(const TArray<FGenericShaderStat> & Statistics)
```

AST · строки 450–463

```
452 Объявляет — TStringBuilder<2048> StatisticsStrBuilder;
453 Перебор — for (const FGenericShaderStat& Stat : Statistics)
455   Операция — StatisticsStrBuilder << "\n" << Stat.StatName << ": "
456   Вызывает Visit([&StatisticsStrBuilder](auto& StoredValue) { StatisticsStrBuilder << StoredValue; }, Stat.Value)
462 Возвращает StatisticsStrBuilder.ToString()
```

<a id="sym-1059066"></a>

## GenericShaderStatsToString::__anon08eabd420202

Source/Editor/MaterialEditor/Private/MaterialStatsCommon.cpp, строка 457 · function

```
GenericShaderStatsToString::__anon08eabd420202(auto& StoredValue)
```

Лямбда AST · строки 457–459

```
456 Захват лямбды — [&StatisticsStrBuilder]
458 Операция — StatisticsStrBuilder << StoredValue
```

<a id="sym-1059067"></a>

## FMaterialStatsUtils::GetRepresentativeInstructionCounts

Source/Editor/MaterialEditor/Private/MaterialStatsCommon.cpp, строка 470 · function

```
void FMaterialStatsUtils::GetRepresentativeInstructionCounts(TArray<FShaderInstructionsInfo> & Results,const FMaterialResource * Target)
```

AST · строки 470–563

```
472 Объявляет — TMap<FName, TArray<FRepresentativeShaderInfo>> ShaderTypeNamesAndDescriptions;
473 Вызывает Results.Empty()
477 Объявляет — const FMaterialShaderMap* MaterialShaderMap = Target->GetGameThreadShaderMap();
478 Если (MaterialShaderMap)
480   Вызывает GetRepresentativeShaderTypesAndDescriptions(ShaderTypeNamesAndDescriptions, Target)
481   Объявляет — TStaticArray<bool, (int32)ERepresentativeShader::Num> bShaderTypeAdded(InPlace, false);
483   Если (Target->IsUIMaterial())
486     Перебор — for (auto DescriptionPair : ShaderTypeNamesAndDescriptions)
488       Объявляет — auto& DescriptionArray = DescriptionPair.Value;
489       Цикл — for (int32 i = 0; i < DescriptionArray.Num(); ++i)
491         Объявляет — const FRepresentativeShaderInfo& ShaderInfo = DescriptionArray[i];
492         Если (!bShaderTypeAdded[(int32)ShaderInfo.ShaderType])
494           Объявляет — FShaderType* ShaderType = FindShaderTypeByName(ShaderInfo.ShaderName);
495           Вызывает check(ShaderType)
496           Объявляет — const int32 NumInstructions = MaterialShaderMap->GetMaxNumInstructionsForShader(ShaderType);
498           Объявляет — FShaderInstructionsInfo Info;
499           Записывает в Info.ShaderType значение ShaderInfo.ShaderType
500           Записывает в Info.ShaderDescription значение ShaderInfo.ShaderDescription
501           Записывает в Info.InstructionCount значение NumInstructions
502           Записывает в Info.ShaderStatisticsString значение GenericShaderStatsToString(MaterialShaderMap->GetShaderStatistics(ShaderType))
503           Если (Info.ShaderStatisticsString.Len() == 0)
505             Записывает в Info.ShaderStatisticsString значение TEXT("n/a")
508           Вызывает Results.Push(Info)
510           Записывает в bShaderTypeAdded[(int32)ShaderInfo.ShaderType] значение true
515   Иначе
517     Перебор — for (auto DescriptionPair : ShaderTypeNamesAndDescriptions)
519       Объявляет — FVertexFactoryType* FactoryType = FindVertexFactoryType(DescriptionPair.Key);
520       Объявляет — const FMeshMaterialShaderMap* MeshShaderMap = MaterialShaderMap->GetMeshShaderMap(FactoryType);
521       Если (MeshShaderMap)
523         Объявляет — TMap<FHashedName, TShaderRef<FShader>> ShaderMap;
524         Вызывает MeshShaderMap->GetShaderList(*MaterialShaderMap, ShaderMap)
526         Объявляет — auto& DescriptionArray = DescriptionPair.Value;
528         Цикл — for (int32 i = 0; i < DescriptionArray.Num(); ++i)
530           Объявляет — const FRepresentativeShaderInfo& ShaderInfo = DescriptionArray[i];
531           Если (!bShaderTypeAdded[(int32)ShaderInfo.ShaderType])
533             Объявляет — TShaderRef<FShader>* ShaderEntry = ShaderMap.Find(ShaderInfo.ShaderName);
534             Если (ShaderEntry != nullptr)
536               Объявляет — FShaderType* ShaderType = (*ShaderEntry).GetType();
538               Объявляет — const int32 NumInstructions = MeshShaderMap->GetMaxNumInstructionsForShader(*MaterialShaderMap, ShaderType);
540               Объявляет — FShaderInstructionsInfo Info;
541               Записывает в Info.ShaderType значение ShaderInfo.ShaderType
542               Записывает в Info.ShaderDescription значение ShaderInfo.ShaderDescription
543               Записывает в Info.InstructionCount значение NumInstructions
544               Ветка препроцессора — #if WITH_EDITORONLY_DATA
545                 Записывает в Info.ShaderStatisticsString значение GenericShaderStatsToString(MeshShaderMap->GetShaderStatistics(*MaterialShaderMap, ShaderType))
547               Если (Info.ShaderStatisticsString.Len() == 0)
549                 Записывает в Info.ShaderStatisticsString значение TEXT("n/a")
552               Вызывает Results.Push(Info)
554               Записывает в bShaderTypeAdded[(int32)ShaderInfo.ShaderType] значение true
```

<a id="sym-1059068"></a>

## FMaterialStatsUtils::ExtractMatertialStatsInfo

Source/Editor/MaterialEditor/Private/MaterialStatsCommon.cpp, строка 565 · function

```
void FMaterialStatsUtils::ExtractMatertialStatsInfo(EShaderPlatform ShaderPlatform,FShaderStatsInfo & OutInfo,const FMaterialResource * MaterialResource)
```

AST · строки 565–695

```
568 Объявляет — const ERHIFeatureLevel::Type MaterialFeatureLevel = MaterialResource->GetFeatureLevel();
569 Объявляет — FString FeatureLevelName;
570 Вызывает GetFeatureLevelName(MaterialFeatureLevel, FeatureLevelName)
572 Вызывает OutInfo.Empty()
573 Объявляет — TArray<FString> CompileErrors = MaterialResource->GetCompileErrors();
574 Цикл — for (int32 ErrorIndex = 0; ErrorIndex < CompileErrors.Num(); ErrorIndex++)
576   Обновляет OutInfo.StrShaderErrors операцией += с FString::Printf(TEXT("[%s] %s\n"), *FeatureLevelName, *CompileErrors[ErrorIndex])
579 Объявляет — bool bNoErrors = OutInfo.StrShaderErrors.Len() == 0;
581 Объявляет — const FMaterialShaderMap* MaterialShaderMap = MaterialResource->GetGameThreadShaderMap();
582 Если (!bNoErrors || !MaterialShaderMap)
584   Завершает вызов без значения
588 Объявляет — TArray<FMaterialStatsUtils::FShaderInstructionsInfo> ShaderInstructionInfo;
589 Вызывает GetRepresentativeInstructionCounts(ShaderInstructionInfo, MaterialResource)
591 Цикл — for (int32 InstructionIndex = 0; InstructionIndex < ShaderInstructionInfo.Num(); InstructionIndex++)
593   Объявляет — FShaderStatsInfo::FContent Content;
595   Записывает в Content.StrDescription значение ShaderInstructionInfo[InstructionIndex].InstructionCount > 0 ? FString::Printf(TEXT("%u"), ShaderInstructionInfo[InstructionIndex].InstructionCount) : TEXT("n/a")
596   Записывает в Content.StrDescriptionLong значение ShaderInstructionInfo[InstructionIndex].InstructionCount > 0 ? FString::Printf(TEXT("%s: %u instructions\nStats: %s"), *ShaderInstructionInfo[InstructionIndex].ShaderDescription, ShaderInstructionInfo[InstructionIndex].InstructionCount, *ShaderInstructionInfo[InstructionIndex].ShaderStatisticsString) : TEXT("Offline shader compiler not available or an error was encountered!")
600   Вызывает OutInfo.ShaderInstructionCount.Add(ShaderInstructionInfo[InstructionIndex].ShaderType, Content)
602   Объявляет — FString Description = ShaderInstructionInfo[InstructionIndex].ShaderStatisticsString;
603   Объявляет — FShaderStatsInfo::FContent GenericContent;
604   Записывает в GenericContent.StrDescription значение Description
605   Записывает в GenericContent.StrDescriptionLong значение Description
606   Вызывает OutInfo.GenericShaderStatistics.Add(ShaderInstructionInfo[InstructionIndex].ShaderType, GenericContent)
610 Объявляет — const int32 SamplersUsed = FMath::Max(MaterialResource->GetSamplerUsage(), 0);
611 Объявляет — const int32 MaxSamplers = GetExpectedFeatureLevelMaxTextureSamplers(MaterialResource->GetFeatureLevel());
612 Записывает в OutInfo.SamplersCount.StrDescription значение FString::Printf(TEXT("%u/%u"), SamplersUsed, MaxSamplers)
613 Записывает в OutInfo.SamplersCount.StrDescriptionLong значение FString::Printf(TEXT("%s samplers: %u/%u"), TEXT("Texture"), SamplersUsed, MaxSamplers)
616 Объявляет — uint32 NumVSTextureSamples = 0, NumPSTextureSamples = 0;
617 Вызывает MaterialResource->GetEstimatedNumTextureSamples(NumVSTextureSamples, NumPSTextureSamples)
619 Записывает в OutInfo.TextureSampleCount.StrDescription значение FString::Printf(TEXT("VS(%u), PS(%u)"), NumVSTextureSamples, NumPSTextureSamples)
620 Записывает в OutInfo.TextureSampleCount.StrDescriptionLong значение FString::Printf(TEXT("Texture Lookups (Est.): Vertex(%u), Pixel(%u)"), NumVSTextureSamples, NumPSTextureSamples)
623 Объявляет — const uint32 NumVirtualTextureLookups = MaterialResource->GetEstimatedNumVirtualTextureLookups();
624 Записывает в OutInfo.VirtualTextureLookupCount.StrDescription значение FString::Printf(TEXT("%u"), NumVirtualTextureLookups)
625 Записывает в OutInfo.VirtualTextureLookupCount.StrDescriptionLong значение FString::Printf(TEXT("Virtual Texture Lookups (Est.): %u"), NumVirtualTextureLookups)
627 Объявляет — const uint32 NumVirtualTextureStacks = MaterialResource->GetNumVirtualTextureStacks();
628 Записывает в OutInfo.VirtualTextureStackCount.StrDescription значение FString::Printf(TEXT("%u"), NumVirtualTextureStacks)
629 Записывает в OutInfo.VirtualTextureStackCount.StrDescriptionLong значение FString::Printf(TEXT("Virtual Texture Stacks (Est.): %u"), NumVirtualTextureStacks)
632 Объявляет — uint32 UVScalarsUsed, CustomInterpolatorScalarsUsed;
633 Вызывает MaterialResource->GetUserInterpolatorUsage(UVScalarsUsed, CustomInterpolatorScalarsUsed)
635 Объявляет — const uint32 TotalScalars = UVScalarsUsed + CustomInterpolatorScalarsUsed;
636 Объявляет — const uint32 MaxScalars = FMath::DivideAndRoundUp(TotalScalars, 4u) * 4;
638 Записывает в OutInfo.InterpolatorsCount.StrDescription значение FString::Printf(TEXT("%u/%u"), TotalScalars, MaxScalars)
639 Записывает в OutInfo.InterpolatorsCount.StrDescriptionLong значение FString::Printf(TEXT("User interpolators: %u/%u Scalars (%u/4 Vectors) (TexCoords: %i, Custom: %i)"), TotalScalars, MaxScalars, MaxScalars / 4, UVScalarsUsed, CustomInterpolatorScalarsUsed)
643 Объявляет — FPlatformTypeLayoutParameters LayoutParams;
644 Вызывает LayoutParams.InitializeForPlatform(nullptr)
647 Объявляет — const FMaterialCompilationOutput& CompilationOutput = MaterialShaderMap->GetCompilationOutput();
648 Объявляет — TArray<FDebugShaderTypeInfo> OutShaderInfo;
649 Вызывает MaterialResource->GetShaderTypes(LayoutParams, OutShaderInfo, FCompilationShaderParameters(MaterialResource, CompilationOutput))
651 Объявляет — int TotalShadersForMaterial = 0;
652 Перебор — for (const FDebugShaderTypeInfo& ShaderInfo : OutShaderInfo)
654   Обновляет TotalShadersForMaterial операцией += с ShaderInfo.ShaderTypes.Num()
656   Перебор — for (const FDebugShaderPipelineInfo& PipelineInfo : ShaderInfo.Pipelines)
658     Обновляет TotalShadersForMaterial операцией += с PipelineInfo.ShaderTypes.Num()
662 Записывает в OutInfo.ShaderCount.StrDescription значение FString::Printf(TEXT("%u"), TotalShadersForMaterial)
663 Записывает в OutInfo.ShaderCount.StrDescriptionLong значение FString::Printf(TEXT("Total Shaders: %u"), TotalShadersForMaterial)
665 Объявляет — FString LWCMessage;
666 Объявляет — FMaterialResource::FLWCUsagesArray LWCFuncUsagesVS;
667 Объявляет — FMaterialResource::FLWCUsagesArray LWCFuncUsagesPS;
668 Объявляет — FMaterialResource::FLWCUsagesArray LWCFuncUsagesCS;
669 Вызывает MaterialResource->GetEstimatedLWCFuncUsages(LWCFuncUsagesVS, LWCFuncUsagesPS, LWCFuncUsagesCS)
670 Цикл — for (int KindIndex = 0; KindIndex < (int)ELWCFunctionKind::Max; ++KindIndex)
672   Объявляет — int Usages = LWCFuncUsagesVS[KindIndex] + LWCFuncUsagesPS[KindIndex] + LWCFuncUsagesCS[KindIndex];
673   Если (Usages > 0)
675     Обновляет LWCMessage операцией += с FString::Printf( TEXT("%s: %u (VS), %u (PS), %u (CS)\n"), *UEnum::GetDisplayValueAsText((ELWCFunctionKind)KindIndex).ToString(), LWCFuncUsagesVS[KindIndex], LWCFuncUsagesPS[KindIndex], LWCFuncUsagesCS[KindIndex])
684 Записывает в OutInfo.LWCUsage.StrDescription значение LWCMessage
685 Записывает в OutInfo.LWCUsage.StrDescriptionLong значение LWCMessage
687 Если (FMaterialShaderMap* ShaderMap = MaterialResource->GetGameThreadShaderMap())
690   Объявляет — uint32 TotalParams, TotalOps;
691   Вызывает MaterialResource->GetPreshaderStats(TotalParams, TotalOps)
692   Записывает в OutInfo.PreShaderCount.StrDescription значение FString::Printf(TEXT("%u outputs\n%u params\n%u ops"), ShaderMap->GetNumPreshaders(), TotalParams, TotalOps)
693   Записывает в OutInfo.PreShaderCount.StrDescriptionLong значение FString::Printf(TEXT("%u outputs, %u parameter fetches, %u total operations"), ShaderMap->GetNumPreshaders(), TotalParams, TotalOps)
```

<a id="sym-1059069"></a>

## FStatsGridRow::AddCell

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.cpp, строка 11 · function

```
void FStatsGridRow::AddCell(FName ColumnName,TSharedPtr<FGridCell> Cell)
```

Передаёт управление RowCells.Add с аргументами ColumnName, Cell. Сам вызов записан как отдельная инструкция.

AST · строки 11–14

```
13 Вызывает RowCells.Add(ColumnName, Cell)
```

<a id="sym-1059070"></a>

## FStatsGridRow::RemoveCell

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.cpp, строка 16 · function

```
void FStatsGridRow::RemoveCell(FName ColumnName)
```

Передаёт управление RowCells.Remove с аргументами ColumnName. Сам вызов записан как отдельная инструкция.

AST · строки 16–19

```
18 Вызывает RowCells.Remove(ColumnName)
```

<a id="sym-1059071"></a>

## FStatsGridRow::GetCell

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.cpp, строка 21 · function

```
TSharedPtr<FGridCell> FStatsGridRow::GetCell(const FName ColumnName)
```

AST · строки 21–33

```
23 Объявляет — TSharedPtr<FGridCell> RetCell = nullptr;
25 Объявляет — auto* CellPtr = RowCells.Find(ColumnName);
27 Если (CellPtr != nullptr)
29   Записывает в RetCell значение *CellPtr
32 Возвращает RetCell
```

<a id="sym-1059072"></a>

## FStatsGridRow::RemovePlatform

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.cpp, строка 35 · function

```
void FStatsGridRow::RemovePlatform(TSharedPtr<FMaterialStats> StatsManager,const TSharedPtr<FShaderPlatformSettings> Platform,const EMaterialQualityLevel::Type QualityLevel,const int32 InstanceIndex)
```

AST · строки 35–39

```
37 Объявляет — const FName ColumnName = FMaterialStatsGrid::MakePlatformColumnName(Platform, QualityLevel, InstanceIndex);
38 Вызывает RemoveCell(ColumnName)
```

<a id="sym-1059073"></a>

## FStatsGridRow::FillPlatformCellsHelper

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.cpp, строка 41 · function

```
void FStatsGridRow::FillPlatformCellsHelper(TSharedPtr<FMaterialStats> StatsManager)
```

AST · строки 41–66

```
43 Объявляет — auto& PlatformDB = StatsManager->GetPlatformsDB();
44 Перебор — for (auto Pair : PlatformDB)
46   Объявляет — auto Platform = Pair.Value;
47   Если (!Platform->IsPresentInGrid())
49     Переходит к следующей итерации — continue;
52   Цикл — for (int32 q = 0; q < (int32)EMaterialQualityLevel::Num; ++q)
54     Объявляет — EMaterialQualityLevel::Type QualityLevel = (EMaterialQualityLevel::Type)q;
56     Если (StatsManager->GetStatsQualityFlag(QualityLevel))
58       Цикл — for (int32 InstanceIndex = 0; InstanceIndex < Platform->GetPlatformData(QualityLevel).Instances.Num(); ++InstanceIndex)
61         Вызывает AddPlatform(StatsManager, Platform, QualityLevel, InstanceIndex)
```

<a id="sym-1059074"></a>

## FStatsGridRow_Empty::CreateRow

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.cpp, строка 74 · function

```
void FStatsGridRow_Empty::CreateRow(TSharedPtr<FMaterialStats> StatsManager)
```

AST · строки 74–82

```
77 Вызывает AddCell(FMaterialStatsGrid::DescriptorColumnName, MakeShareable(new FGridCell_Empty()))
78 Вызывает AddCell(FMaterialStatsGrid::ShaderColumnName, MakeShareable(new FGridCell_Empty()))
79 Вызывает AddCell(FMaterialStatsGrid::ShaderStatisticColumnName, MakeShareable(new FGridCell_Empty()))
81 Вызывает FillPlatformCellsHelper(StatsManager)
```

<a id="sym-1059075"></a>

## FStatsGridRow_Empty::AddPlatform

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.cpp, строка 84 · function

```
void FStatsGridRow_Empty::AddPlatform(TSharedPtr<FMaterialStats> StatsManager,const TSharedPtr<FShaderPlatformSettings> Platform,const EMaterialQualityLevel::Type QualityLevel,const int32 InstanceIndex)
```

AST · строки 84–90

```
86 Объявляет — TSharedPtr<FGridCell_Empty> Cell = MakeShareable(new FGridCell_Empty());
88 Объявляет — const FName ColumnName = FMaterialStatsGrid::MakePlatformColumnName(Platform, QualityLevel, InstanceIndex);
89 Вызывает AddCell(ColumnName, Cell)
```

<a id="sym-1059076"></a>

## FStatsGridRow_Name::CreateRow

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.cpp, строка 98 · function

```
void FStatsGridRow_Name::CreateRow(TSharedPtr<FMaterialStats> StatsManager)
```

AST · строки 98–106

```
101 Вызывает AddCell(FMaterialStatsGrid::DescriptorColumnName, MakeShareable(new FGridCell_Empty()))
102 Вызывает AddCell(FMaterialStatsGrid::ShaderColumnName, MakeShareable(new FGridCell_Empty()))
103 Вызывает AddCell(FMaterialStatsGrid::ShaderStatisticColumnName, MakeShareable(new FGridCell_Empty()))
105 Вызывает FillPlatformCellsHelper(StatsManager)
```

<a id="sym-1059077"></a>

## FStatsGridRow_Name::AddPlatform

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.cpp, строка 108 · function

```
void FStatsGridRow_Name::AddPlatform(TSharedPtr<FMaterialStats> StatsManager,const TSharedPtr<FShaderPlatformSettings> Platform,const EMaterialQualityLevel::Type QualityLevel,const int32 InstanceIndex)
```

AST · строки 108–116

```
111 Объявляет — TSharedPtr<FGridCell_ShaderValue> Cell = MakeShareable(new FGridCell_ShaderValue(StatsManager, EShaderInfoType::Name, ERepresentativeShader::Num, QualityLevel, Platform->GetPlatformShaderType(), InstanceIndex));
112 Вызывает Cell->SetHorizontalAlignment(HAlign_Fill)
114 Объявляет — const FName ColumnName = FMaterialStatsGrid::MakePlatformColumnName(Platform, QualityLevel, InstanceIndex);
115 Вызывает AddCell(ColumnName, Cell)
```

<a id="sym-1059078"></a>

## FStatsGridRow_Quality::CreateRow

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.cpp, строка 124 · function

```
void FStatsGridRow_Quality::CreateRow(TSharedPtr<FMaterialStats> StatsManager)
```

AST · строки 124–132

```
127 Вызывает AddCell(FMaterialStatsGrid::DescriptorColumnName, MakeShareable(new FGridCell_Empty()))
128 Вызывает AddCell(FMaterialStatsGrid::ShaderColumnName, MakeShareable(new FGridCell_Empty()))
129 Вызывает AddCell(FMaterialStatsGrid::ShaderStatisticColumnName, MakeShareable(new FGridCell_Empty()))
131 Вызывает FillPlatformCellsHelper(StatsManager)
```

<a id="sym-1059079"></a>

## FStatsGridRow_Quality::AddPlatform

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.cpp, строка 134 · function

```
void FStatsGridRow_Quality::AddPlatform(TSharedPtr<FMaterialStats> StatsManager,const TSharedPtr<FShaderPlatformSettings> Platform,const EMaterialQualityLevel::Type QualityLevel,const int32 InstanceIndex)
```

AST · строки 134–146

```
137 Объявляет — const FString CellContent = FMaterialStatsUtils::MaterialQualityToShortString(QualityLevel);
138 Объявляет — TSharedPtr<FGridCell_StaticString> Cell = MakeShareable(new FGridCell_StaticString(CellContent, CellContent));
140 Вызывает Cell->SetContentBold(true)
141 Объявляет — FSlateColor CellColor = FMaterialStatsUtils::QualitySettingColor(QualityLevel);
142 Вызывает Cell->SetColor(CellColor)
144 Объявляет — const FName ColumnName = FMaterialStatsGrid::MakePlatformColumnName(Platform, QualityLevel, InstanceIndex);
145 Вызывает AddCell(ColumnName, Cell)
```

<a id="sym-1059080"></a>

## FStatsGridRow_Shaders::FStatsGridRow_Shaders

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.cpp, строка 154 · function

```
FStatsGridRow_Shaders::FStatsGridRow_Shaders(ERepresentativeShader RepresentativeShader,bool bHeader,bool bInstructionRow)
```

AST · строки 154–159

```
155 Инициализирует — : bIsHeaderRow(bHeader) , bInstructionRow(bInstructionRow) , ShaderType(RepresentativeShader)
158 Пустое тело функции.
```

<a id="sym-1059081"></a>

## FStatsGridRow_Shaders::GetShaderClass

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.cpp, строка 161 · function

```
FStatsGridRow_Shaders::EShaderClass FStatsGridRow_Shaders::GetShaderClass(const ERepresentativeShader Shader)
```

AST · строки 161–184

```
163 Выбор ветви — switch (Shader)
165   Ветка ERepresentativeShader::StationarySurface
166   Ветка ERepresentativeShader::StationarySurfaceCSM
167   Ветка ERepresentativeShader::StationarySurfaceNPointLights
168   Ветка ERepresentativeShader::DynamicallyLitObject
169   Ветка ERepresentativeShader::UIDefaultFragmentShader
170   Ветка ERepresentativeShader::RuntimeVirtualTextureOutput
171     Возвращает EShaderClass::FragmentShader
173   Ветка ERepresentativeShader::StaticMesh
174   Ветка ERepresentativeShader::SkeletalMesh
175   Ветка ERepresentativeShader::UIDefaultVertexShader
176   Ветка ERepresentativeShader::UIInstancedVertexShader
177     Возвращает EShaderClass::VertexShader
179   Ветка ERepresentativeShader::NaniteMesh
180     Возвращает EShaderClass::ComputeShader
183 Возвращает EShaderClass::VertexShader
```

<a id="sym-1059082"></a>

## FStatsGridRow_Shaders::CreateRow

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.cpp, строка 186 · function

```
void FStatsGridRow_Shaders::CreateRow(TSharedPtr<FMaterialStats> StatsManager)
```

AST · строки 186–233

```
188 Объявляет — TSharedPtr<FGridCell> HeaderCell;
191 Если (bIsHeaderRow)
193   Объявляет — EShaderClass ShaderClass = GetShaderClass(ShaderType);
195   Объявляет — FString HeaderContent;
196   Если (ShaderClass == EShaderClass::VertexShader)
198     Записывает в HeaderContent значение TEXT("Vertex Shader")
200   Иначе
200     Если (ShaderClass == EShaderClass::FragmentShader)
202       Записывает в HeaderContent значение TEXT("Pixel Shader")
204     Иначе
204       Если (ShaderClass == EShaderClass::ComputeShader)
206         Записывает в HeaderContent значение TEXT("Compute Shader")
209   Записывает в HeaderCell значение MakeShareable(new FGridCell_StaticString(HeaderContent, HeaderContent))
210   Вызывает HeaderCell->SetContentBold(true)
211   Вызывает HeaderCell->SetColor(FStyleColors::Foreground)
213 Иначе
215   Записывает в HeaderCell значение MakeShareable(new FGridCell_Empty())
218 Вызывает AddCell(FMaterialStatsGrid::DescriptorColumnName, HeaderCell)
221 Объявляет — FString ShaderColumnContent = FMaterialStatsUtils::RepresentativeShaderTypeToString(ShaderType);
222 Объявляет — TSharedPtr<FGridCell> ShaderNameCell = MakeShareable(new FGridCell_StaticString(ShaderColumnContent, ShaderColumnContent));
223 Вызывает ShaderNameCell->SetHorizontalAlignment(HAlign_Fill)
224 Вызывает ShaderNameCell->SetContentBold(true)
225 Вызывает ShaderNameCell->SetColor(FStyleColors::Foreground)
226 Вызывает AddCell(FMaterialStatsGrid::ShaderColumnName, ShaderNameCell)
229 Объявляет — FString ColumnContent = bInstructionRow ? TEXT("Instruction Count") : TEXT("Platform Statistics");
230 Вызывает AddCell(FMaterialStatsGrid::ShaderStatisticColumnName, MakeShareable(new FGridCell_StaticString(ColumnContent, ColumnContent)))
232 Вызывает FillPlatformCellsHelper(StatsManager)
```

<a id="sym-1059083"></a>

## FStatsGridRow_Shaders::AddPlatform

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.cpp, строка 235 · function

```
void FStatsGridRow_Shaders::AddPlatform(TSharedPtr<FMaterialStats> StatsManager,const TSharedPtr<FShaderPlatformSettings> Platform,const EMaterialQualityLevel::Type QualityLevel,const int32 InstanceIndex)
```

AST · строки 235–243

```
238 Объявляет — const FString CellContent = FMaterialStatsUtils::MaterialQualityToShortString(QualityLevel);
239 Объявляет — TSharedPtr<FGridCell_ShaderValue> Cell = MakeShareable(new FGridCell_ShaderValue(StatsManager, bInstructionRow ? EShaderInfoType::InstructionsCount : EShaderInfoType::GenericShaderStatistics, ShaderType, QualityLevel, Platform->GetPlatformShaderType(), InstanceIndex));
241 Объявляет — const FName ColumnName = FMaterialStatsGrid::MakePlatformColumnName(Platform, QualityLevel, InstanceIndex);
242 Вызывает AddCell(ColumnName, Cell)
```

<a id="sym-1059084"></a>

## FStatsGridRow_Samplers::CreateRow

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.cpp, строка 251 · function

```
void FStatsGridRow_Samplers::CreateRow(TSharedPtr<FMaterialStats> StatsManager)
```

AST · строки 251–263

```
254 Объявляет — TSharedPtr<FGridCell> HeaderCell = MakeShareable(new FGridCell_StaticString(TEXT("Samplers"), TEXT("Texture Samplers")));
255 Вызывает HeaderCell->SetColor(FLinearColor::Gray)
256 Вызывает HeaderCell->SetContentBold(true)
257 Вызывает AddCell(FMaterialStatsGrid::DescriptorColumnName, HeaderCell)
259 Вызывает AddCell(FMaterialStatsGrid::ShaderColumnName, MakeShareable(new FGridCell_Empty()))
260 Вызывает AddCell(FMaterialStatsGrid::ShaderStatisticColumnName, MakeShareable(new FGridCell_Empty()))
262 Вызывает FillPlatformCellsHelper(StatsManager)
```

<a id="sym-1059085"></a>

## FStatsGridRow_Samplers::AddPlatform

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.cpp, строка 265 · function

```
void FStatsGridRow_Samplers::AddPlatform(TSharedPtr<FMaterialStats> StatsManager,const TSharedPtr<FShaderPlatformSettings> Platform,const EMaterialQualityLevel::Type QualityLevel,const int32 InstanceIndex)
```

AST · строки 265–273

```
268 Объявляет — const FString CellContent = FMaterialStatsUtils::MaterialQualityToShortString(QualityLevel);
269 Объявляет — TSharedPtr<FGridCell_ShaderValue> Cell = MakeShareable(new FGridCell_ShaderValue(StatsManager, EShaderInfoType::SamplersCount, ERepresentativeShader::Num, QualityLevel, Platform->GetPlatformShaderType(), InstanceIndex));
271 Объявляет — const FName ColumnName = FMaterialStatsGrid::MakePlatformColumnName(Platform, QualityLevel, InstanceIndex);
272 Вызывает AddCell(ColumnName, Cell)
```

<a id="sym-1059086"></a>

## FStatsGridRow_Interpolators::CreateRow

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.cpp, строка 281 · function

```
void FStatsGridRow_Interpolators::CreateRow(TSharedPtr<FMaterialStats> StatsManager)
```

AST · строки 281–293

```
284 Объявляет — TSharedPtr<FGridCell> HeaderCell = MakeShareable(new FGridCell_StaticString(TEXT("Interpolators"), TEXT("Interpolators")));
285 Вызывает HeaderCell->SetColor(FStyleColors::Foreground)
286 Вызывает HeaderCell->SetContentBold(true)
287 Вызывает AddCell(FMaterialStatsGrid::DescriptorColumnName, HeaderCell)
289 Вызывает AddCell(FMaterialStatsGrid::ShaderColumnName, MakeShareable(new FGridCell_Empty()))
290 Вызывает AddCell(FMaterialStatsGrid::ShaderStatisticColumnName, MakeShareable(new FGridCell_Empty()))
292 Вызывает FillPlatformCellsHelper(StatsManager)
```

<a id="sym-1059087"></a>

## FStatsGridRow_Interpolators::AddPlatform

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.cpp, строка 295 · function

```
void FStatsGridRow_Interpolators::AddPlatform(TSharedPtr<FMaterialStats> StatsManager,const TSharedPtr<FShaderPlatformSettings> Platform,const EMaterialQualityLevel::Type QualityLevel,const int32 InstanceIndex)
```

AST · строки 295–303

```
298 Объявляет — const FString CellContent = FMaterialStatsUtils::MaterialQualityToShortString(QualityLevel);
299 Объявляет — TSharedPtr<FGridCell_ShaderValue> Cell = MakeShareable(new FGridCell_ShaderValue(StatsManager, EShaderInfoType::InterpolatorsCount, ERepresentativeShader::Num, QualityLevel, Platform->GetPlatformShaderType(), InstanceIndex));
301 Объявляет — const FName ColumnName = FMaterialStatsGrid::MakePlatformColumnName(Platform, QualityLevel, InstanceIndex);
302 Вызывает AddCell(ColumnName, Cell)
```

<a id="sym-1059088"></a>

## FStatsGridRow_NumTextureSamples::CreateRow

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.cpp, строка 311 · function

```
void FStatsGridRow_NumTextureSamples::CreateRow(TSharedPtr<FMaterialStats> StatsManager)
```

AST · строки 311–323

```
314 Объявляет — TSharedPtr<FGridCell> HeaderCell = MakeShareable(new FGridCell_StaticString(TEXT("Texture Lookups (Est.)"), TEXT("Texture Lookups (Est.)")));
315 Вызывает HeaderCell->SetColor(FStyleColors::Foreground)
316 Вызывает HeaderCell->SetContentBold(true)
317 Вызывает AddCell(FMaterialStatsGrid::DescriptorColumnName, HeaderCell)
319 Вызывает AddCell(FMaterialStatsGrid::ShaderColumnName, MakeShareable(new FGridCell_Empty()))
320 Вызывает AddCell(FMaterialStatsGrid::ShaderStatisticColumnName, MakeShareable(new FGridCell_Empty()))
322 Вызывает FillPlatformCellsHelper(StatsManager)
```

<a id="sym-1059089"></a>

## FStatsGridRow_NumTextureSamples::AddPlatform

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.cpp, строка 325 · function

```
void FStatsGridRow_NumTextureSamples::AddPlatform(TSharedPtr<FMaterialStats> StatsManager,const TSharedPtr<FShaderPlatformSettings> Platform,const EMaterialQualityLevel::Type QualityLevel,const int32 InstanceIndex)
```

AST · строки 325–333

```
328 Объявляет — const FString CellContent = FMaterialStatsUtils::MaterialQualityToShortString(QualityLevel);
329 Объявляет — TSharedPtr<FGridCell_ShaderValue> Cell = MakeShareable(new FGridCell_ShaderValue(StatsManager, EShaderInfoType::TextureSampleCount, ERepresentativeShader::Num, QualityLevel, Platform->GetPlatformShaderType(), InstanceIndex));
331 Объявляет — const FName ColumnName = FMaterialStatsGrid::MakePlatformColumnName(Platform, QualityLevel, InstanceIndex);
332 Вызывает AddCell(ColumnName, Cell)
```

<a id="sym-1059090"></a>

## FStatsGridRow_NumVirtualTextureLookups::CreateRow

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.cpp, строка 341 · function

```
void FStatsGridRow_NumVirtualTextureLookups::CreateRow(TSharedPtr<FMaterialStats> StatsManager)
```

AST · строки 341–353

```
344 Объявляет — TSharedPtr<FGridCell> HeaderCell = MakeShareable(new FGridCell_StaticString(TEXT("VT Lookups (Est.)"), TEXT("Virtual Texture Lookups (Est.)")));
345 Вызывает HeaderCell->SetColor(FStyleColors::Foreground)
346 Вызывает HeaderCell->SetContentBold(true)
347 Вызывает AddCell(FMaterialStatsGrid::DescriptorColumnName, HeaderCell)
349 Вызывает AddCell(FMaterialStatsGrid::ShaderColumnName, MakeShareable(new FGridCell_Empty()))
350 Вызывает AddCell(FMaterialStatsGrid::ShaderStatisticColumnName, MakeShareable(new FGridCell_Empty()))
352 Вызывает FillPlatformCellsHelper(StatsManager)
```

<a id="sym-1059091"></a>

## FStatsGridRow_NumVirtualTextureLookups::AddPlatform

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.cpp, строка 355 · function

```
void FStatsGridRow_NumVirtualTextureLookups::AddPlatform(TSharedPtr<FMaterialStats> StatsManager,const TSharedPtr<FShaderPlatformSettings> Platform,const EMaterialQualityLevel::Type QualityLevel,const int32 InstanceIndex)
```

AST · строки 355–363

```
358 Объявляет — const FString CellContent = FMaterialStatsUtils::MaterialQualityToShortString(QualityLevel);
359 Объявляет — TSharedPtr<FGridCell_ShaderValue> Cell = MakeShareable(new FGridCell_ShaderValue(StatsManager, EShaderInfoType::VirtualTextureLookupCount, ERepresentativeShader::Num, QualityLevel, Platform->GetPlatformShaderType(), InstanceIndex));
361 Объявляет — const FName ColumnName = FMaterialStatsGrid::MakePlatformColumnName(Platform, QualityLevel, InstanceIndex);
362 Вызывает AddCell(ColumnName, Cell)
```

<a id="sym-1059092"></a>

## FStatsGridRow_NumVirtualTextureStacks::CreateRow

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.cpp, строка 371 · function

```
void FStatsGridRow_NumVirtualTextureStacks::CreateRow(TSharedPtr<FMaterialStats> StatsManager)
```

AST · строки 371–383

```
374 Объявляет — TSharedPtr<FGridCell> HeaderCell = MakeShareable(new FGridCell_StaticString(TEXT("VT Stacks (Est.)"), TEXT("Virtual Texture Stacks (Est.)")));
375 Вызывает HeaderCell->SetColor(FStyleColors::Foreground)
376 Вызывает HeaderCell->SetContentBold(true)
377 Вызывает AddCell(FMaterialStatsGrid::DescriptorColumnName, HeaderCell)
379 Вызывает AddCell(FMaterialStatsGrid::ShaderColumnName, MakeShareable(new FGridCell_Empty()))
380 Вызывает AddCell(FMaterialStatsGrid::ShaderStatisticColumnName, MakeShareable(new FGridCell_Empty()))
382 Вызывает FillPlatformCellsHelper(StatsManager)
```

<a id="sym-1059093"></a>

## FStatsGridRow_NumVirtualTextureStacks::AddPlatform

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.cpp, строка 385 · function

```
void FStatsGridRow_NumVirtualTextureStacks::AddPlatform(TSharedPtr<FMaterialStats> StatsManager,const TSharedPtr<FShaderPlatformSettings> Platform,const EMaterialQualityLevel::Type QualityLevel,const int32 InstanceIndex)
```

AST · строки 385–393

```
388 Объявляет — const FString CellContent = FMaterialStatsUtils::MaterialQualityToShortString(QualityLevel);
389 Объявляет — TSharedPtr<FGridCell_ShaderValue> Cell = MakeShareable(new FGridCell_ShaderValue(StatsManager, EShaderInfoType::VirtualTextureStackCount, ERepresentativeShader::Num, QualityLevel, Platform->GetPlatformShaderType(), InstanceIndex));
391 Объявляет — const FName ColumnName = FMaterialStatsGrid::MakePlatformColumnName(Platform, QualityLevel, InstanceIndex);
392 Вызывает AddCell(ColumnName, Cell)
```

<a id="sym-1059094"></a>

## FStatsGridRow_NumShaders::CreateRow

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.cpp, строка 402 · function

```
void FStatsGridRow_NumShaders::CreateRow(TSharedPtr<FMaterialStats> StatsManager)
```

AST · строки 402–414

```
405 Объявляет — TSharedPtr<FGridCell> HeaderCell = MakeShareable(new FGridCell_StaticString(TEXT("Shader Count"), TEXT("Number of shaders compiled for this platform and quality level.")));
406 Вызывает HeaderCell->SetColor(FStyleColors::Foreground)
407 Вызывает HeaderCell->SetContentBold(true)
408 Вызывает AddCell(FMaterialStatsGrid::DescriptorColumnName, HeaderCell)
410 Вызывает AddCell(FMaterialStatsGrid::ShaderColumnName, MakeShareable(new FGridCell_Empty()))
411 Вызывает AddCell(FMaterialStatsGrid::ShaderStatisticColumnName, MakeShareable(new FGridCell_Empty()))
413 Вызывает FillPlatformCellsHelper(StatsManager)
```

<a id="sym-1059095"></a>

## FStatsGridRow_NumShaders::AddPlatform

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.cpp, строка 416 · function

```
void FStatsGridRow_NumShaders::AddPlatform(TSharedPtr<FMaterialStats> StatsManager,const TSharedPtr<FShaderPlatformSettings> Platform,const EMaterialQualityLevel::Type QualityLevel,const int32 InstanceIndex)
```

AST · строки 416–424

```
419 Объявляет — const FString CellContent = FMaterialStatsUtils::MaterialQualityToShortString(QualityLevel);
420 Объявляет — TSharedPtr<FGridCell_ShaderValue> Cell = MakeShareable(new FGridCell_ShaderValue(StatsManager, EShaderInfoType::ShaderCount, ERepresentativeShader::Num, QualityLevel, Platform->GetPlatformShaderType(), InstanceIndex));
422 Объявляет — const FName ColumnName = FMaterialStatsGrid::MakePlatformColumnName(Platform, QualityLevel, InstanceIndex);
423 Вызывает AddCell(ColumnName, Cell)
```

<a id="sym-1059096"></a>

## FStatsGridRow_NumPreshaders::CreateRow

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.cpp, строка 432 · function

```
void FStatsGridRow_NumPreshaders::CreateRow(TSharedPtr<FMaterialStats> StatsManager)
```

AST · строки 432–444

```
435 Объявляет — TSharedPtr<FGridCell> HeaderCell = MakeShareable(new FGridCell_StaticString(TEXT("Preshader Count"), TEXT("Number of preshader instructions that will be evaluated on the CPU for this material.")));
436 Вызывает HeaderCell->SetColor(FStyleColors::Foreground)
437 Вызывает HeaderCell->SetContentBold(true)
438 Вызывает AddCell(FMaterialStatsGrid::DescriptorColumnName, HeaderCell)
440 Вызывает AddCell(FMaterialStatsGrid::ShaderColumnName, MakeShareable(new FGridCell_Empty()))
441 Вызывает AddCell(FMaterialStatsGrid::ShaderStatisticColumnName, MakeShareable(new FGridCell_Empty()))
443 Вызывает FillPlatformCellsHelper(StatsManager)
```

<a id="sym-1059097"></a>

## FStatsGridRow_NumPreshaders::AddPlatform

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.cpp, строка 446 · function

```
void FStatsGridRow_NumPreshaders::AddPlatform(TSharedPtr<FMaterialStats> StatsManager,const TSharedPtr<FShaderPlatformSettings> Platform,const EMaterialQualityLevel::Type QualityLevel,const int32 InstanceIndex)
```

AST · строки 446–454

```
449 Объявляет — const FString CellContent = FMaterialStatsUtils::MaterialQualityToShortString(QualityLevel);
450 Объявляет — TSharedPtr<FGridCell_ShaderValue> Cell = MakeShareable(new FGridCell_ShaderValue(StatsManager, EShaderInfoType::PreShaderCount, ERepresentativeShader::Num, QualityLevel, Platform->GetPlatformShaderType(), InstanceIndex));
452 Объявляет — const FName ColumnName = FMaterialStatsGrid::MakePlatformColumnName(Platform, QualityLevel, InstanceIndex);
453 Вызывает AddCell(ColumnName, Cell)
```

<a id="sym-1059098"></a>

## FStatsGridRow_LWCUsage::CreateRow

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.cpp, строка 462 · function

```
void FStatsGridRow_LWCUsage::CreateRow(TSharedPtr<FMaterialStats> StatsManager)
```

AST · строки 462–474

```
465 Объявляет — TSharedPtr<FGridCell> HeaderCell = MakeShareable(new FGridCell_StaticString(TEXT("Large World Coordinate Usages (Est.)"), TEXT("Estimates for the number of large world coordinate operations in the material.")));
466 Вызывает HeaderCell->SetColor(FStyleColors::Foreground)
467 Вызывает HeaderCell->SetContentBold(true)
468 Вызывает AddCell(FMaterialStatsGrid::DescriptorColumnName, HeaderCell)
470 Вызывает AddCell(FMaterialStatsGrid::ShaderColumnName, MakeShareable(new FGridCell_Empty()))
471 Вызывает AddCell(FMaterialStatsGrid::ShaderStatisticColumnName, MakeShareable(new FGridCell_Empty()))
473 Вызывает FillPlatformCellsHelper(StatsManager)
```

<a id="sym-1059099"></a>

## FStatsGridRow_LWCUsage::AddPlatform

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.cpp, строка 476 · function

```
void FStatsGridRow_LWCUsage::AddPlatform(TSharedPtr<FMaterialStats> StatsManager,const TSharedPtr<FShaderPlatformSettings> Platform,const EMaterialQualityLevel::Type QualityLevel,const int32 InstanceIndex)
```

AST · строки 476–484

```
479 Объявляет — const FString CellContent = FMaterialStatsUtils::MaterialQualityToShortString(QualityLevel);
480 Объявляет — TSharedPtr<FGridCell_ShaderValue> Cell = MakeShareable(new FGridCell_ShaderValue(StatsManager, EShaderInfoType::LWCUsage, ERepresentativeShader::Num, QualityLevel, Platform->GetPlatformShaderType(), InstanceIndex));
482 Объявляет — const FName ColumnName = FMaterialStatsGrid::MakePlatformColumnName(Platform, QualityLevel, InstanceIndex);
483 Вызывает AddCell(ColumnName, Cell)
```

<a id="sym-1059100"></a>

## FMaterialStatsGrid::FMaterialStatsGrid

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.cpp, строка 496 · function

```
FMaterialStatsGrid::FMaterialStatsGrid(TWeakPtr<FMaterialStats> _StatsManager)
```

Выполняет присваивание StatsManagerWPtr из _StatsManager. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 496–499

```
498 Записывает в StatsManagerWPtr значение _StatsManager
```

<a id="sym-1059101"></a>

## FMaterialStatsGrid::~FMaterialStatsGrid

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.cpp, строка 501 · function

```
FMaterialStatsGrid::~FMaterialStatsGrid()
```

AST · строки 501–507

```
503 Вызывает StaticRows.Empty()
504 Вызывает VertexShaderRows.Empty()
505 Вызывает FragmentShaderRows.Empty()
506 Вызывает GridColumnContent.Empty()
```

<a id="sym-1059102"></a>

## FMaterialStatsGrid::GetCell

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.cpp, строка 509 · function

```
TSharedPtr<FGridCell> FMaterialStatsGrid::GetCell(int32 RowID,FName ColumnName)
```

AST · строки 509–534

```
512 Объявляет — ERowType RowType;
513 Объявляет — int32 Index;
514 Вызывает DissasambleRowKey(RowType, Index, RowID)
516 Если (RowType == ERowType::FragmentShader && Index >= 0 && Index < FragmentShaderRows.Num())
518   Возвращает FragmentShaderRows[Index]->GetCell(ColumnName)
520 Иначе
520   Если (RowType == ERowType::VertexShader && Index >= 0 && Index < VertexShaderRows.Num())
522     Возвращает VertexShaderRows[Index]->GetCell(ColumnName)
524   Иначе
526     Объявляет — auto* RowPtr = StaticRows.Find(RowType);
527     Если (RowPtr != nullptr)
529       Возвращает (*RowPtr)->GetCell(ColumnName)
533 Возвращает MakeShareable(new FGridCell_Empty())
```

<a id="sym-1059103"></a>

## FMaterialStatsGrid::CollectShaderInfo

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.cpp, строка 536 · function

```
void FMaterialStatsGrid::CollectShaderInfo(const TSharedPtr<FShaderPlatformSettings> & PlatformPtr,const EMaterialQualityLevel::Type QualityLevel,const int32 InstanceIndex)
```

AST · строки 536–544

```
538 Объявляет — const FShaderPlatformSettings::FPlatformData& PlatformData = PlatformPtr->GetPlatformData(QualityLevel);
540 Цикл — for (int32 i = 0; i < (int32)ERepresentativeShader::Num; ++i)
542   Обновляет UsedShaders[i] операцией |= с PlatformData.Instances[InstanceIndex].ShaderStatsInfo.ShaderInstructionCount.Contains((ERepresentativeShader)i)
```

<a id="sym-1059104"></a>

## FMaterialStatsGrid::CollectShaderInfo

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.cpp, строка 546 · function

```
void FMaterialStatsGrid::CollectShaderInfo()
```

AST · строки 546–579

```
548 Объявляет — TSharedPtr<FMaterialStats> StatsManager = StatsManagerWPtr.Pin();
549 Если (!StatsManager.IsValid())
551   Завершает вызов без значения
554 Цикл — for (int32 i = 0; i < UsedShaders.Num(); ++i)
556   Записывает в UsedShaders[i] значение false
559 Объявляет — auto& PlatformDB = StatsManager->GetPlatformsDB();
560 Перебор — for (auto Pair : PlatformDB)
562   Объявляет — auto Platform = Pair.Value;
564   Если (!Platform->IsPresentInGrid())
566     Переходит к следующей итерации — continue;
569   Цикл — for (int32 q = 0; q < EMaterialQualityLevel::Num; ++q)
571     Объявляет — EMaterialQualityLevel::Type QualitySetting = static_cast<EMaterialQualityLevel::Type>(q);
573     Цикл — for (int32 InstanceIndex = 0; InstanceIndex < Platform->GetPlatformData(QualitySetting).Instances.Num(); ++InstanceIndex)
575       Вызывает CollectShaderInfo(Platform, QualitySetting, InstanceIndex)
```

<a id="sym-1059105"></a>

## FMaterialStatsGrid::GetColumnContent

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.cpp, строка 581 · function

```
FString FMaterialStatsGrid::GetColumnContent(const FName ColumnName) const
```

AST · строки 581–586

```
583 Объявляет — auto* Ptr = GridColumnContent.Find(ColumnName);
585 Возвращает Ptr != nullptr ? Ptr->Content : TEXT("")
```

<a id="sym-1059106"></a>

## FMaterialStatsGrid::GetColumnContentLong

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.cpp, строка 588 · function

```
FString FMaterialStatsGrid::GetColumnContentLong(const FName ColumnName) const
```

AST · строки 588–593

```
590 Объявляет — auto* Ptr = GridColumnContent.Find(ColumnName);
592 Возвращает Ptr != nullptr ? Ptr->ContentLong : TEXT("")
```

<a id="sym-1059107"></a>

## FMaterialStatsGrid::GetColumnColor

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.cpp, строка 595 · function

```
FSlateColor FMaterialStatsGrid::GetColumnColor(const FName ColumnName) const
```

AST · строки 595–600

```
597 Объявляет — auto* Ptr = GridColumnContent.Find(ColumnName);
599 Возвращает Ptr != nullptr ? Ptr->Color : FLinearColor::Gray
```

<a id="sym-1059108"></a>

## FMaterialStatsGrid::BuildKeyAndInsert

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.cpp, строка 602 · function

```
void FMaterialStatsGrid::BuildKeyAndInsert(const ERowType RowType,int16 Index)
```

AST · строки 602–606

```
604 Объявляет — int32 Key = AssembleRowKey(RowType, Index);
605 Вызывает RowIDs.Add(MakeShareable(new int32(Key)))
```

<a id="sym-1059109"></a>

## FMaterialStatsGrid::CheckForErrors

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.cpp, строка 608 · function

```
void FMaterialStatsGrid::CheckForErrors()
```

AST · строки 608–647

```
610 Записывает в PlatformErrorsType значение EGlobalErrorsType::NoErrors
612 Объявляет — TSharedPtr<FMaterialStats> StatsManager = StatsManagerWPtr.Pin();
613 Если (StatsManager.IsValid())
615   Объявляет — auto& PlatformDB = StatsManager->GetPlatformsDB();
616   Перебор — for (auto Pair : PlatformDB)
618     Объявляет — auto Platform = Pair.Value;
620     Если (!Platform->IsPresentInGrid())
622       Переходит к следующей итерации — continue;
625     Цикл — for (int32 q = 0; q < EMaterialQualityLevel::Num; ++q)
627       Объявляет — EMaterialQualityLevel::Type QualitySetting = static_cast<EMaterialQualityLevel::Type>(q);
628       Если (StatsManager->GetStatsQualityFlag(QualitySetting))
630         Цикл — for (int32 InstanceIndex = 0; InstanceIndex < Platform->GetPlatformData(QualitySetting).Instances.Num(); ++InstanceIndex)
632           Объявляет — auto &Data = Platform->GetInstanceData(QualitySetting, InstanceIndex);
634           Если (Data.ShaderStatsInfo.HasErrors())
636             Записывает в PlatformErrorsType значение PlatformErrorsType == EGlobalErrorsType::SpecificPlatformErrors ? EGlobalErrorsType::SpecificPlatformErrors : EGlobalErrorsType::GlobalPlatformErrors
638           Иначе
640             Записывает в PlatformErrorsType значение PlatformErrorsType == EGlobalErrorsType::NoErrors ? EGlobalErrorsType::NoErrors : EGlobalErrorsType::SpecificPlatformErrors
```

<a id="sym-1059110"></a>

## FMaterialStatsGrid::BuildRowIds

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.cpp, строка 649 · function

```
void FMaterialStatsGrid::BuildRowIds()
```

AST · строки 649–688

```
651 Вызывает RowIDs.Reset()
653 Вызывает BuildKeyAndInsert(ERowType::Name)
654 Вызывает BuildKeyAndInsert(ERowType::Quality)
657 Если (PlatformErrorsType != EGlobalErrorsType::GlobalPlatformErrors)
659   Цикл — for (int32 i = 0; i < FragmentShaderRows.Num(); ++i)
661     Вызывает BuildKeyAndInsert(ERowType::FragmentShader, (int16)i)
664   Если (FragmentShaderRows.Num())
666     Вызывает BuildKeyAndInsert(ERowType::Empty)
669   Цикл — for (int32 i = 0; i < VertexShaderRows.Num(); ++i)
671     Вызывает BuildKeyAndInsert(ERowType::VertexShader, (int16)i)
674   Если (VertexShaderRows.Num())
676     Вызывает BuildKeyAndInsert(ERowType::Empty)
679   Вызывает BuildKeyAndInsert(ERowType::Samplers)
680   Вызывает BuildKeyAndInsert(ERowType::TextureSamples)
681   Вызывает BuildKeyAndInsert(ERowType::VirtualTextureLookups)
682   Вызывает BuildKeyAndInsert(ERowType::VirtualTextureStacks)
683   Вызывает BuildKeyAndInsert(ERowType::Interpolators)
684   Вызывает BuildKeyAndInsert(ERowType::Shaders)
685   Вызывает BuildKeyAndInsert(ERowType::PreShaders)
686   Вызывает BuildKeyAndInsert(ERowType::LWCUsage)
```

<a id="sym-1059111"></a>

## FMaterialStatsGrid::OnShaderChanged

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.cpp, строка 690 · function

```
void FMaterialStatsGrid::OnShaderChanged()
```

AST · строки 690–699

```
692 Вызывает CollectShaderInfo()
694 Вызывает BuildShaderRows()
695 Вызывает BuildColumnInfo()
696 Вызывает CheckForErrors()
698 Вызывает BuildRowIds()
```

<a id="sym-1059112"></a>

## FMaterialStatsGrid::OnColumnNumChanged

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.cpp, строка 701 · function

```
void FMaterialStatsGrid::OnColumnNumChanged()
```

AST · строки 701–706

```
704 Вызывает BuildStaticRows()
705 Вызывает OnShaderChanged()
```

<a id="sym-1059113"></a>

## FMaterialStatsGrid::BuildStaticRows

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.cpp, строка 708 · function

```
void FMaterialStatsGrid::BuildStaticRows()
```

AST · строки 708–772

```
710 Объявляет — TSharedPtr<FMaterialStats> StatsManager = StatsManagerWPtr.Pin();
711 Если (!StatsManager.IsValid())
713   Завершает вызов без значения
716 Вызывает StaticRows.Reset()
718 Объявляет — TSharedPtr<FStatsGridRow> Row = MakeShareable(new FStatsGridRow_Empty());
719 Вызывает Row->CreateRow(StatsManager)
720 Вызывает StaticRows.Add(ERowType::Empty, Row)
723 Объявляет — TSharedPtr<FStatsGridRow> Row = MakeShareable(new FStatsGridRow_Name());
724 Вызывает Row->CreateRow(StatsManager)
725 Вызывает StaticRows.Add(ERowType::Name, Row)
728 Объявляет — TSharedPtr<FStatsGridRow> Row = MakeShareable(new FStatsGridRow_Quality());
729 Вызывает Row->CreateRow(StatsManager)
730 Вызывает StaticRows.Add(ERowType::Quality, Row)
733 Объявляет — TSharedPtr<FStatsGridRow> Row = MakeShareable(new FStatsGridRow_Samplers());
734 Вызывает Row->CreateRow(StatsManager)
735 Вызывает StaticRows.Add(ERowType::Samplers, Row)
738 Объявляет — TSharedPtr<FStatsGridRow> Row = MakeShareable(new FStatsGridRow_NumTextureSamples());
739 Вызывает Row->CreateRow(StatsManager)
740 Вызывает StaticRows.Add(ERowType::TextureSamples, Row)
743 Объявляет — TSharedPtr<FStatsGridRow> Row = MakeShareable(new FStatsGridRow_NumVirtualTextureLookups());
744 Вызывает Row->CreateRow(StatsManager)
745 Вызывает StaticRows.Add(ERowType::VirtualTextureLookups, Row)
748 Объявляет — TSharedPtr<FStatsGridRow> Row = MakeShareable(new FStatsGridRow_NumVirtualTextureStacks());
749 Вызывает Row->CreateRow(StatsManager)
750 Вызывает StaticRows.Add(ERowType::VirtualTextureStacks, Row)
753 Объявляет — TSharedPtr<FStatsGridRow> Row = MakeShareable(new FStatsGridRow_Interpolators());
754 Вызывает Row->CreateRow(StatsManager)
755 Вызывает StaticRows.Add(ERowType::Interpolators, Row)
758 Объявляет — TSharedPtr<FStatsGridRow> Row = MakeShareable(new FStatsGridRow_NumShaders());
759 Вызывает Row->CreateRow(StatsManager)
760 Вызывает StaticRows.Add(ERowType::Shaders, Row)
763 Объявляет — TSharedPtr<FStatsGridRow> Row = MakeShareable(new FStatsGridRow_NumPreshaders());
764 Вызывает Row->CreateRow(StatsManager)
765 Вызывает StaticRows.Add(ERowType::PreShaders, Row)
768 Объявляет — TSharedPtr<FStatsGridRow> Row = MakeShareable(new FStatsGridRow_LWCUsage());
769 Вызывает Row->CreateRow(StatsManager)
770 Вызывает StaticRows.Add(ERowType::LWCUsage, Row)
```

<a id="sym-1059114"></a>

## FMaterialStatsGrid::BuildShaderRows

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.cpp, строка 774 · function

```
void FMaterialStatsGrid::BuildShaderRows()
```

AST · строки 774–822

```
776 Объявляет — TSharedPtr<FMaterialStats> StatsManager = StatsManagerWPtr.Pin();
777 Если (!StatsManager.IsValid())
779   Завершает вызов без значения
782 Вызывает VertexShaderRows.Empty()
783 Вызывает FragmentShaderRows.Empty()
786 Цикл — for (auto i = (int32)ERepresentativeShader::FirstFragmentShader; i <= (int32)ERepresentativeShader::LastFragmentShader; ++i)
788   Если (UsedShaders[i])
790     Объявляет — bool bFirstShader = !FragmentShaderRows.Num();
792     Объявляет — TSharedPtr<FStatsGridRow> FragShaderRow = MakeShareable(new FStatsGridRow_Shaders((ERepresentativeShader)i, bFirstShader, true));
793     Вызывает FragShaderRow->CreateRow(StatsManager)
795     Вызывает FragmentShaderRows.Add(FragShaderRow)
797     Объявляет — TSharedPtr<FStatsGridRow> FragShaderRow2 = MakeShareable(new FStatsGridRow_Shaders((ERepresentativeShader)i, false, false));
798     Вызывает FragShaderRow2->CreateRow(StatsManager)
800     Вызывает FragmentShaderRows.Add(FragShaderRow2)
805 Цикл — for (auto i = (int32)ERepresentativeShader::FirstVertexShader; i <= (int32)ERepresentativeShader::LastVertexShader; ++i)
807   Если (UsedShaders[i])
809     Объявляет — bool bFirstShader = !VertexShaderRows.Num();
811     Объявляет — TSharedPtr<FStatsGridRow> VertShaderRow = MakeShareable(new FStatsGridRow_Shaders((ERepresentativeShader)i, bFirstShader, true));
812     Вызывает VertShaderRow->CreateRow(StatsManager)
814     Вызывает VertexShaderRows.Add(VertShaderRow)
816     Объявляет — TSharedPtr<FStatsGridRow> VertShaderRow2 = MakeShareable(new FStatsGridRow_Shaders((ERepresentativeShader)i, false, false));
817     Вызывает VertShaderRow2->CreateRow(StatsManager)
819     Вызывает VertexShaderRows.Add(VertShaderRow2)
```

<a id="sym-1059115"></a>

## FMaterialStatsGrid::BuildColumnInfo

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.cpp, строка 824 · function

```
void FMaterialStatsGrid::BuildColumnInfo()
```

AST · строки 824–864

```
826 Вызывает GridColumnContent.Empty()
827 Вызывает GridColumnContent.Add(DescriptorColumnName, FColumnInfo())
828 Вызывает GridColumnContent.Add(ShaderColumnName, FColumnInfo())
829 Вызывает GridColumnContent.Add(ShaderStatisticColumnName, FColumnInfo())
831 Объявляет — TSharedPtr<FMaterialStats> StatsManager = StatsManagerWPtr.Pin();
832 Если (!StatsManager.IsValid())
834   Завершает вызов без значения
837 Объявляет — const auto& PlatformDB = StatsManager->GetPlatformsDB();
838 Перебор — for (auto PlatformPair : PlatformDB)
840   Если (!PlatformPair.Value->IsPresentInGrid())
842     Переходит к следующей итерации — continue;
845   Цикл — for (int32 q = 0; q < EMaterialQualityLevel::Num; ++q)
847     Объявляет — auto QualityLevel = static_cast<EMaterialQualityLevel::Type>(q);
849     Если (!StatsManager->GetStatsQualityFlag(QualityLevel))
851       Переходит к следующей итерации — continue;
854     Объявляет — const int32 NumInstances = PlatformPair.Value->GetPlatformData(QualityLevel).Instances.Num();
856     Объявляет — const int32 IterateForNum = StatsManager->GetMaterialStatsDerivedMIOption() == EMaterialStatsDerivedMIOption::ShowStats ? NumInstances : FMath::Min(1, NumInstances);
858     Цикл — for (int32 InstanceIndex = 0; InstanceIndex < IterateForNum; ++InstanceIndex)
860       Вызывает AddColumnInfo(PlatformPair.Value, QualityLevel, InstanceIndex)
```

<a id="sym-1059116"></a>

## FMaterialStatsGrid::BuildGrid

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.cpp, строка 866 · function

```
void FMaterialStatsGrid::BuildGrid()
```

AST · строки 866–876

```
868 Вызывает CollectShaderInfo()
870 Вызывает BuildStaticRows()
871 Вызывает BuildShaderRows()
872 Вызывает BuildColumnInfo()
873 Вызывает CheckForErrors()
875 Вызывает BuildRowIds()
```

<a id="sym-1059117"></a>

## FMaterialStatsGrid::AddColumnInfo

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.cpp, строка 878 · function

```
void FMaterialStatsGrid::AddColumnInfo(TSharedPtr<FShaderPlatformSettings> PlatformPtr,const EMaterialQualityLevel::Type QualityLevel,const int32 InstanceIndex)
```

AST · строки 878–888

```
880 Объявляет — FColumnInfo Info;
882 Записывает в Info.Color значение FMaterialStatsUtils::PlatformTypeColor(PlatformPtr->GetCategoryType())
883 Записывает в Info.Content значение PlatformPtr->GetPlatformName().ToString()
884 Записывает в Info.ContentLong значение PlatformPtr->GetPlatformDescription()
886 Объявляет — const FName ColumnName = MakePlatformColumnName(PlatformPtr, QualityLevel, InstanceIndex);
887 Вызывает GridColumnContent.Add(ColumnName, Info)
```

<a id="sym-1059118"></a>

## FMaterialStatsGrid::RemoveColumnInfo

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.cpp, строка 890 · function

```
void FMaterialStatsGrid::RemoveColumnInfo(TSharedPtr<FShaderPlatformSettings> PlatformPtr,const EMaterialQualityLevel::Type QualityLevel,const int32 InstanceIndex)
```

AST · строки 890–894

```
892 Объявляет — const FName ColumnName = MakePlatformColumnName(PlatformPtr, QualityLevel, InstanceIndex);
893 Вызывает GridColumnContent.Remove(ColumnName)
```

<a id="sym-1059119"></a>

## FMaterialStatsGrid::AddOrRemovePlatform

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.cpp, строка 896 · function

```
void FMaterialStatsGrid::AddOrRemovePlatform(TSharedPtr<FShaderPlatformSettings> PlatformPtr,const bool bAdd,const EMaterialQualityLevel::Type QualityLevel,const int32 InstanceIndex)
```

AST · строки 896–949

```
898 Объявляет — TSharedPtr<FMaterialStats> StatsManager = StatsManagerWPtr.Pin();
899 Если (!StatsManager.IsValid())
901   Завершает вызов без значения
905 Если (bAdd)
907   Вызывает AddColumnInfo(PlatformPtr, QualityLevel, InstanceIndex)
909 Иначе
911   Вызывает RemoveColumnInfo(PlatformPtr, QualityLevel, InstanceIndex)
914 Перебор — for (auto RowPair : StaticRows)
916   Если (bAdd)
918     Вызывает RowPair.Value->AddPlatform(StatsManager, PlatformPtr, QualityLevel, InstanceIndex)
920   Иначе
922     Вызывает RowPair.Value->RemovePlatform(StatsManager, PlatformPtr, QualityLevel, InstanceIndex)
926 Цикл — for (int32 i = 0; i < VertexShaderRows.Num(); ++i)
928   Если (bAdd)
930     Вызывает VertexShaderRows[i]->AddPlatform(StatsManager, PlatformPtr, QualityLevel, InstanceIndex)
932   Иначе
934     Вызывает VertexShaderRows[i]->RemovePlatform(StatsManager, PlatformPtr, QualityLevel, InstanceIndex)
938 Цикл — for (int32 i = 0; i < FragmentShaderRows.Num(); ++i)
940   Если (bAdd)
942     Вызывает FragmentShaderRows[i]->AddPlatform(StatsManager, PlatformPtr, QualityLevel, InstanceIndex)
944   Иначе
946     Вызывает FragmentShaderRows[i]->RemovePlatform(StatsManager, PlatformPtr, QualityLevel, InstanceIndex)
```

<a id="sym-1059120"></a>

## FMaterialStatsGrid::OnAddOrRemovePlatform

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.cpp, строка 951 · function

```
void FMaterialStatsGrid::OnAddOrRemovePlatform(TSharedPtr<FShaderPlatformSettings> PlatformPtr)
```

AST · строки 951–978

```
953 Объявляет — bool bAdded = PlatformPtr->IsPresentInGrid();
955 Объявляет — TSharedPtr<FMaterialStats> StatsManager = StatsManagerWPtr.Pin();
956 Если (!StatsManager.IsValid())
958   Завершает вызов без значения
961 Цикл — for (int32 q = 0; q < EMaterialQualityLevel::Num; ++q)
963   Объявляет — auto QualityLevel = static_cast<EMaterialQualityLevel::Type>(q);
965   Если (!StatsManager->GetStatsQualityFlag(QualityLevel))
967     Переходит к следующей итерации — continue;
970   Цикл — for (int32 InstanceIndex = 0; InstanceIndex < PlatformPtr->GetPlatformData(QualityLevel).Instances.Num(); ++InstanceIndex)
972     Вызывает AddOrRemovePlatform(PlatformPtr, bAdded, QualityLevel, InstanceIndex)
977 Вызывает OnShaderChanged()
```

<a id="sym-1059121"></a>

## FMaterialStatsGrid::OnQualitySettingChanged

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.cpp, строка 980 · function

```
void FMaterialStatsGrid::OnQualitySettingChanged(const EMaterialQualityLevel::Type QualityLevel)
```

AST · строки 980–1002

```
982 Объявляет — TSharedPtr<FMaterialStats> StatsManager = StatsManagerWPtr.Pin();
983 Если (!StatsManager.IsValid())
984   Завершает вызов без значения
986 Объявляет — const bool bQualityOn = StatsManager->GetStatsQualityFlag(QualityLevel);
988 Объявляет — const auto& PlatformDB = StatsManager->GetPlatformsDB();
989 Перебор — for (auto PlatformPair : PlatformDB)
991   Если (PlatformPair.Value->IsPresentInGrid())
993     Цикл — for (int32 InstanceIndex = 0; InstanceIndex < PlatformPair.Value->GetPlatformData(QualityLevel).Instances.Num(); ++InstanceIndex)
995       Вызывает AddOrRemovePlatform(PlatformPair.Value, bQualityOn, QualityLevel, InstanceIndex)
1001 Вызывает OnShaderChanged()
```

<a id="sym-1059122"></a>

## FMaterialStatsGrid::MakePlatformColumnName

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.cpp, строка 1004 · function

```
FName FMaterialStatsGrid::MakePlatformColumnName(const TSharedPtr<FShaderPlatformSettings> & Platform,const EMaterialQualityLevel::Type Quality,const int32 InstanceIndex)
```

AST · строки 1004–1008

```
1006 Объявляет — FName RetName = *(Platform->GetPlatformID().ToString() + "_" + FMaterialStatsUtils::MaterialQualityToString(Quality) + "_" + FString::FromInt(InstanceIndex));
1007 Возвращает RetName
```

<a id="sym-1059123"></a>

## FGridCell::FGridCell

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.cpp, строка 1016 · function

```
FGridCell::FGridCell()
```

Выполняет присваивание CellColor из FStyleColors::Foreground. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1016–1019

```
1018 Записывает в CellColor значение FStyleColors::Foreground
```

<a id="sym-1059124"></a>

## FGridCell_Empty::GetCellContent

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.cpp, строка 1021 · function

```
FString FGridCell_Empty::GetCellContent()
```

Возвращает результат TEXT с аргументами "". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1021–1024

```
1023 Возвращает TEXT("")
```

<a id="sym-1059125"></a>

## FGridCell_Empty::GetCellContentLong

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.cpp, строка 1026 · function

```
FString FGridCell_Empty::GetCellContentLong()
```

Возвращает результат TEXT с аргументами "". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1026–1029

```
1028 Возвращает TEXT("")
```

<a id="sym-1059126"></a>

## FGridCell_StaticString::FGridCell_StaticString

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.cpp, строка 1031 · function

```
FGridCell_StaticString::FGridCell_StaticString(const FString & _Content,const FString & _ContentLong)
```

AST · строки 1031–1035

```
1033 Записывает в Content значение _Content
1034 Записывает в ContentLong значение _ContentLong
```

<a id="sym-1059127"></a>

## FGridCell_StaticString::GetCellContent

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.cpp, строка 1037 · function

```
FString FGridCell_StaticString::GetCellContent()
```

AST · строки 1037–1040

```
1039 Возвращает Content
```

<a id="sym-1059128"></a>

## FGridCell_StaticString::GetCellContentLong

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.cpp, строка 1042 · function

```
FString FGridCell_StaticString::GetCellContentLong()
```

AST · строки 1042–1045

```
1044 Возвращает ContentLong
```

<a id="sym-1059129"></a>

## FGridCell_ShaderValue::FGridCell_ShaderValue

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.cpp, строка 1047 · function

```
FGridCell_ShaderValue::FGridCell_ShaderValue(const TWeakPtr<FMaterialStats> & _MaterialStatsWPtr,const EShaderInfoType _InfoType,const ERepresentativeShader _ShaderType,const EMaterialQualityLevel::Type _QualityLevel,const EShaderPlatform _PlatformType,const int32 _InstanceIndex)
```

AST · строки 1047–1057

```
1050 Записывает в MaterialStatsWPtr значение _MaterialStatsWPtr
1052 Записывает в InfoType значение _InfoType
1053 Записывает в ShaderType значение _ShaderType
1054 Записывает в QualityLevel значение _QualityLevel
1055 Записывает в PlatformType значение _PlatformType
1056 Записывает в InstanceIndex значение _InstanceIndex
```

<a id="sym-1059130"></a>

## FGridCell_ShaderValue::InternalGetContent

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.cpp, строка 1059 · function

```
FString FGridCell_ShaderValue::InternalGetContent(bool bLongContent)
```

AST · строки 1059–1126

```
1061 Объявляет — auto MaterialStats = MaterialStatsWPtr.Pin();
1062 Если (!MaterialStats.IsValid())
1064   Возвращает TEXT("")
1067 Объявляет — auto Platform = MaterialStats->GetPlatformSettings(PlatformType);
1068 Если (!Platform.IsValid() || Platform->GetPlatformData(QualityLevel).Instances.Num() <= InstanceIndex)
1070   Возвращает TEXT("")
1073 Объявляет — const auto& InstanceData = Platform->GetInstanceData(QualityLevel, InstanceIndex);
1075 Выбор ветви — switch (InfoType)
1077   Ветка EShaderInfoType::Name
1078     Возвращает MaterialStats->GetMaterialName(InstanceIndex)
1080   Ветка EShaderInfoType::InstructionsCount
1082     Объявляет — auto* Count = InstanceData.ShaderStatsInfo.ShaderInstructionCount.Find(ShaderType);
1083     Если (Count)
1085       Возвращает bLongContent ? Count->StrDescriptionLong : Count->StrDescription
1088     Выходит из ближайшего цикла или switch — break;
1090   Ветка EShaderInfoType::GenericShaderStatistics
1092     Объявляет — auto* Count = InstanceData.ShaderStatsInfo.GenericShaderStatistics.Find(ShaderType);
1093     Если (Count)
1095       Возвращает bLongContent ? Count->StrDescriptionLong : Count->StrDescription
1098     Выходит из ближайшего цикла или switch — break;
1100   Ветка EShaderInfoType::InterpolatorsCount
1101     Возвращает bLongContent ? InstanceData.ShaderStatsInfo.InterpolatorsCount.StrDescriptionLong : InstanceData.ShaderStatsInfo.InterpolatorsCount.StrDescription
1103   Ветка EShaderInfoType::TextureSampleCount
1104     Возвращает bLongContent ? InstanceData.ShaderStatsInfo.TextureSampleCount.StrDescriptionLong : InstanceData.ShaderStatsInfo.TextureSampleCount.StrDescription
1106   Ветка EShaderInfoType::SamplersCount
1107     Возвращает bLongContent ? InstanceData.ShaderStatsInfo.SamplersCount.StrDescriptionLong : InstanceData.ShaderStatsInfo.SamplersCount.StrDescription
1109   Ветка EShaderInfoType::VirtualTextureLookupCount
1110     Возвращает bLongContent ? InstanceData.ShaderStatsInfo.VirtualTextureLookupCount.StrDescriptionLong : InstanceData.ShaderStatsInfo.VirtualTextureLookupCount.StrDescription
1112   Ветка EShaderInfoType::VirtualTextureStackCount
1113     Возвращает bLongContent ? InstanceData.ShaderStatsInfo.VirtualTextureStackCount.StrDescriptionLong : InstanceData.ShaderStatsInfo.VirtualTextureStackCount.StrDescription
1115   Ветка EShaderInfoType::ShaderCount
1116     Возвращает bLongContent ? InstanceData.ShaderStatsInfo.ShaderCount.StrDescriptionLong : InstanceData.ShaderStatsInfo.ShaderCount.StrDescription
1118   Ветка EShaderInfoType::PreShaderCount
1119     Возвращает bLongContent ? InstanceData.ShaderStatsInfo.PreShaderCount.StrDescriptionLong : InstanceData.ShaderStatsInfo.PreShaderCount.StrDescription
1121   Ветка EShaderInfoType::LWCUsage
1122     Возвращает bLongContent ? InstanceData.ShaderStatsInfo.LWCUsage.StrDescriptionLong : InstanceData.ShaderStatsInfo.LWCUsage.StrDescription
1125 Возвращает TEXT("")
```

<a id="sym-1059131"></a>

## FGridCell_ShaderValue::GetCellContent

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.cpp, строка 1128 · function

```
FString FGridCell_ShaderValue::GetCellContent()
```

Возвращает результат InternalGetContent с аргументами false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1128–1131

```
1130 Возвращает InternalGetContent(false)
```

<a id="sym-1059132"></a>

## FGridCell_ShaderValue::GetCellContentLong

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.cpp, строка 1133 · function

```
FString FGridCell_ShaderValue::GetCellContentLong()
```

Возвращает результат InternalGetContent с аргументами true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1133–1136

```
1135 Возвращает InternalGetContent(true)
```

<a id="sym-1059133"></a>

## FGridCell_ShaderValue::GetIcon

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.cpp, строка 1138 · function

```
FGridCell::EIcon FGridCell_ShaderValue::GetIcon() const
```

AST · строки 1138–1160

```
1140 Объявляет — auto MaterialStats = MaterialStatsWPtr.Pin();
1141 Если (!MaterialStats.IsValid())
1143   Возвращает EIcon::None
1146 Объявляет — auto Platform = MaterialStats->GetPlatformSettings(PlatformType);
1147 Если (!Platform.IsValid() || Platform->GetPlatformData(QualityLevel).Instances.Num() <= InstanceIndex)
1149   Возвращает EIcon::None
1152 Объявляет — const auto& InstanceData = Platform->GetInstanceData(QualityLevel, InstanceIndex);
1153 Выбор ветви — switch (InfoType)
1155   Ветка EShaderInfoType::Name
1156     Возвращает InstanceData.MaterialResourcesStats->GetCompileErrors().Num() > 0 ? EIcon::Error : EIcon::None
1157   Ветка default
1158     Возвращает EIcon::None
```

<a id="sym-1059134"></a>

## FGridCell::FGridCell

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.h, строка 33 · prototype

```
FGridCell::FGridCell()
```

[Разбор связанной реализации](symbols-1060.md#sym-1059123)

<a id="sym-1059135"></a>

## FGridCell::~FGridCell

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.h, строка 34 · prototype

```
FGridCell::~FGridCell()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1059136"></a>

## FGridCell::GetCellContent

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.h, строка 37 · prototype

```
FString FGridCell::GetCellContent()
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1059137"></a>

## FGridCell::GetCellContentLong

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.h, строка 39 · prototype

```
FString FGridCell::GetCellContentLong()
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1059138"></a>

## FGridCell::GetColor

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.h, строка 41 · prototype

```
FSlateColor FGridCell::GetColor() const
```

[Разбор связанной реализации](symbols-1060.md#sym-1059224)

<a id="sym-1059139"></a>

## FGridCell::SetColor

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.h, строка 42 · prototype

```
void FGridCell::SetColor(const FSlateColor & Color)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059225)

<a id="sym-1059140"></a>

## FGridCell::IsContentBold

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.h, строка 44 · prototype

```
bool FGridCell::IsContentBold() const
```

[Разбор связанной реализации](symbols-1060.md#sym-1059226)

<a id="sym-1059141"></a>

## FGridCell::SetContentBold

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.h, строка 45 · prototype

```
void FGridCell::SetContentBold(bool bValue)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059227)

<a id="sym-1059142"></a>

## FGridCell::GetHorizontalAlignment

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.h, строка 47 · prototype

```
EHorizontalAlignment FGridCell::GetHorizontalAlignment()
```

[Разбор связанной реализации](symbols-1060.md#sym-1059228)

<a id="sym-1059143"></a>

## FGridCell::SetHorizontalAlignment

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.h, строка 48 · prototype

```
void FGridCell::SetHorizontalAlignment(EHorizontalAlignment Align)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059229)

<a id="sym-1059144"></a>

## FGridCell::GetVerticalAlignment

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.h, строка 50 · prototype

```
EVerticalAlignment FGridCell::GetVerticalAlignment() const
```

[Разбор связанной реализации](symbols-1060.md#sym-1059230)

<a id="sym-1059145"></a>

## FGridCell::SetVerticalAlignment

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.h, строка 51 · prototype

```
void FGridCell::SetVerticalAlignment(EVerticalAlignment Align)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059231)

<a id="sym-1059146"></a>

## FGridCell::GetIcon

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.h, строка 53 · function

```
EIcon FGridCell::GetIcon() const
```

AST · строки 53–56

```
55 Возвращает EIcon::None
```

<a id="sym-1059147"></a>

## FGridCell_Empty::GetCellContent

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.h, строка 63 · prototype

```
FString FGridCell_Empty::GetCellContent()
```

[Разбор связанной реализации](symbols-1060.md#sym-1059124)

<a id="sym-1059148"></a>

## FGridCell_Empty::GetCellContentLong

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.h, строка 64 · prototype

```
FString FGridCell_Empty::GetCellContentLong()
```

[Разбор связанной реализации](symbols-1060.md#sym-1059125)

<a id="sym-1059149"></a>

## FGridCell_StaticString::FGridCell_StaticString

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.h, строка 74 · prototype

```
FGridCell_StaticString::FGridCell_StaticString(const FString & _Content,const FString & _ContentLong)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059126)

<a id="sym-1059150"></a>

## FGridCell_StaticString::GetCellContent

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.h, строка 76 · prototype

```
FString FGridCell_StaticString::GetCellContent()
```

[Разбор связанной реализации](symbols-1060.md#sym-1059127)

<a id="sym-1059151"></a>

## FGridCell_StaticString::GetCellContentLong

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.h, строка 77 · prototype

```
FString FGridCell_StaticString::GetCellContentLong()
```

[Разбор связанной реализации](symbols-1060.md#sym-1059128)

<a id="sym-1059152"></a>

## FGridCell_ShaderValue::InternalGetContent

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.h, строка 108 · prototype

```
FString FGridCell_ShaderValue::InternalGetContent(bool bLongContent)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059130)

<a id="sym-1059153"></a>

## FGridCell_ShaderValue::FGridCell_ShaderValue

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.h, строка 111 · prototype

```
FGridCell_ShaderValue::FGridCell_ShaderValue(const TWeakPtr<FMaterialStats> & _MaterialStatsWPtr,const EShaderInfoType _InfoType,const ERepresentativeShader _ShaderType,const EMaterialQualityLevel::Type _QualityLevel,const EShaderPlatform _PlatformType,const int32 _InstanceIndex)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059129)

<a id="sym-1059154"></a>

## FGridCell_ShaderValue::GetCellContent

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.h, строка 114 · prototype

```
FString FGridCell_ShaderValue::GetCellContent()
```

[Разбор связанной реализации](symbols-1060.md#sym-1059131)

<a id="sym-1059155"></a>

## FGridCell_ShaderValue::GetCellContentLong

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.h, строка 115 · prototype

```
FString FGridCell_ShaderValue::GetCellContentLong()
```

[Разбор связанной реализации](symbols-1060.md#sym-1059132)

<a id="sym-1059156"></a>

## FGridCell_ShaderValue::GetIcon

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.h, строка 116 · prototype

```
EIcon FGridCell_ShaderValue::GetIcon() const
```

[Разбор связанной реализации](symbols-1060.md#sym-1059133)

<a id="sym-1059157"></a>

## FStatsGridRow::AddCell

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.h, строка 127 · prototype

```
void FStatsGridRow::AddCell(FName ColumnName,TSharedPtr<FGridCell> Cell)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059069)

<a id="sym-1059158"></a>

## FStatsGridRow::RemoveCell

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.h, строка 128 · prototype

```
void FStatsGridRow::RemoveCell(FName ColumnName)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059070)

<a id="sym-1059159"></a>

## FStatsGridRow::FillPlatformCellsHelper

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.h, строка 131 · prototype

```
void FStatsGridRow::FillPlatformCellsHelper(TSharedPtr<FMaterialStats> StatsManager)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059073)

Комментарий исходника

```
helper function that will loop through all platforms present in the grid and attempt to build their columns by calling AddPlatform() function
```

<a id="sym-1059160"></a>

## FStatsGridRow::FStatsGridRow

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.h, строка 134 · function

```
FStatsGridRow::FStatsGridRow()
```

AST · строки 134–134

```
134 Пустое тело функции.
```

<a id="sym-1059161"></a>

## FStatsGridRow::~FStatsGridRow

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.h, строка 135 · prototype

```
FStatsGridRow::~FStatsGridRow()
```

Явное объявление · строки 135–135

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1059162"></a>

## FStatsGridRow::CreateRow

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.h, строка 138 · prototype

```
void FStatsGridRow::CreateRow(TSharedPtr<FMaterialStats> StatsManager)
```

Явное объявление · строки 138–138

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1059163"></a>

## FStatsGridRow::AddPlatform

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.h, строка 141 · prototype

```
void FStatsGridRow::AddPlatform(TSharedPtr<FMaterialStats> StatsManager,const TSharedPtr<FShaderPlatformSettings> PlatformPtr,const EMaterialQualityLevel::Type QualityLevel,const int32 InstanceIndex)
```

Явное объявление · строки 141–141

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1059164"></a>

## FStatsGridRow::RemovePlatform

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.h, строка 142 · prototype

```
void FStatsGridRow::RemovePlatform(TSharedPtr<FMaterialStats> StatsManager,const TSharedPtr<FShaderPlatformSettings> PlatformPtr,const EMaterialQualityLevel::Type QualityLevel,const int32 InstanceIndex)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059072)

<a id="sym-1059165"></a>

## FStatsGridRow::GetCell

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.h, строка 144 · prototype

```
TSharedPtr<FGridCell> FStatsGridRow::GetCell(const FName ColumnName)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059071)

<a id="sym-1059166"></a>

## FStatsGridRow::RemoveAll

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.h, строка 146 · function

```
void FStatsGridRow::RemoveAll()
```

Передаёт управление RowCells.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 146–149

```
148 Вызывает RowCells.Empty()
```

<a id="sym-1059167"></a>

## FStatsGridRow_Empty::CreateRow

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.h, строка 156 · prototype

```
void FStatsGridRow_Empty::CreateRow(TSharedPtr<FMaterialStats> StatsManager)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059074)

<a id="sym-1059168"></a>

## FStatsGridRow_Empty::AddPlatform

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.h, строка 158 · prototype

```
void FStatsGridRow_Empty::AddPlatform(TSharedPtr<FMaterialStats> StatsManager,const TSharedPtr<FShaderPlatformSettings> Platform,const EMaterialQualityLevel::Type QualityLevel,const int32 InstanceIndex)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059075)

<a id="sym-1059169"></a>

## FStatsGridRow_Name::CreateRow

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.h, строка 165 · prototype

```
void FStatsGridRow_Name::CreateRow(TSharedPtr<FMaterialStats> StatsManager)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059076)

<a id="sym-1059170"></a>

## FStatsGridRow_Name::AddPlatform

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.h, строка 167 · prototype

```
void FStatsGridRow_Name::AddPlatform(TSharedPtr<FMaterialStats> StatsManager,const TSharedPtr<FShaderPlatformSettings> Platform,const EMaterialQualityLevel::Type QualityLevel,const int32 InstanceIndex)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059077)

<a id="sym-1059171"></a>

## FStatsGridRow_Quality::CreateRow

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.h, строка 174 · prototype

```
void FStatsGridRow_Quality::CreateRow(TSharedPtr<FMaterialStats> StatsManager)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059078)

<a id="sym-1059172"></a>

## FStatsGridRow_Quality::AddPlatform

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.h, строка 176 · prototype

```
void FStatsGridRow_Quality::AddPlatform(TSharedPtr<FMaterialStats> StatsManager,const TSharedPtr<FShaderPlatformSettings> Platform,const EMaterialQualityLevel::Type QualityLevel,const int32 InstanceIndex)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059079)

<a id="sym-1059173"></a>

## FStatsGridRow_Shaders::GetShaderClass

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.h, строка 199 · prototype

```
EShaderClass FStatsGridRow_Shaders::GetShaderClass(const ERepresentativeShader Shader)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059081)

<a id="sym-1059174"></a>

## FStatsGridRow_Shaders::FStatsGridRow_Shaders

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.h, строка 202 · prototype

```
FStatsGridRow_Shaders::FStatsGridRow_Shaders(ERepresentativeShader RepresentativeShader,bool bHeader,bool bInstructionRow)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059080)

<a id="sym-1059175"></a>

## FStatsGridRow_Shaders::CreateRow

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.h, строка 204 · prototype

```
void FStatsGridRow_Shaders::CreateRow(TSharedPtr<FMaterialStats> StatsManager)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059082)

<a id="sym-1059176"></a>

## FStatsGridRow_Shaders::AddPlatform

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.h, строка 206 · prototype

```
void FStatsGridRow_Shaders::AddPlatform(TSharedPtr<FMaterialStats> StatsManager,const TSharedPtr<FShaderPlatformSettings> Platform,const EMaterialQualityLevel::Type QualityLevel,const int32 InstanceIndex)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059083)

<a id="sym-1059177"></a>

## FStatsGridRow_Samplers::CreateRow

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.h, строка 213 · prototype

```
void FStatsGridRow_Samplers::CreateRow(TSharedPtr<FMaterialStats> StatsManager)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059084)

<a id="sym-1059178"></a>

## FStatsGridRow_Samplers::AddPlatform

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.h, строка 215 · prototype

```
void FStatsGridRow_Samplers::AddPlatform(TSharedPtr<FMaterialStats> StatsManager,const TSharedPtr<FShaderPlatformSettings> Platform,const EMaterialQualityLevel::Type QualityLevel,const int32 InstanceIndex)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059085)

<a id="sym-1059179"></a>

## FStatsGridRow_Interpolators::CreateRow

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.h, строка 222 · prototype

```
void FStatsGridRow_Interpolators::CreateRow(TSharedPtr<FMaterialStats> StatsManager)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059086)

<a id="sym-1059180"></a>

## FStatsGridRow_Interpolators::AddPlatform

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.h, строка 224 · prototype

```
void FStatsGridRow_Interpolators::AddPlatform(TSharedPtr<FMaterialStats> StatsManager,const TSharedPtr<FShaderPlatformSettings> Platform,const EMaterialQualityLevel::Type QualityLevel,const int32 InstanceIndex)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059087)

<a id="sym-1059181"></a>

## FStatsGridRow_NumTextureSamples::CreateRow

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.h, строка 231 · prototype

```
void FStatsGridRow_NumTextureSamples::CreateRow(TSharedPtr<FMaterialStats> StatsManager)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059088)

<a id="sym-1059182"></a>

## FStatsGridRow_NumTextureSamples::AddPlatform

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.h, строка 233 · prototype

```
void FStatsGridRow_NumTextureSamples::AddPlatform(TSharedPtr<FMaterialStats> StatsManager,const TSharedPtr<FShaderPlatformSettings> Platform,const EMaterialQualityLevel::Type QualityLevel,const int32 InstanceIndex)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059089)

<a id="sym-1059183"></a>

## FStatsGridRow_NumVirtualTextureLookups::CreateRow

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.h, строка 240 · prototype

```
void FStatsGridRow_NumVirtualTextureLookups::CreateRow(TSharedPtr<FMaterialStats> StatsManager)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059090)

<a id="sym-1059184"></a>

## FStatsGridRow_NumVirtualTextureLookups::AddPlatform

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.h, строка 242 · prototype

```
void FStatsGridRow_NumVirtualTextureLookups::AddPlatform(TSharedPtr<FMaterialStats> StatsManager,const TSharedPtr<FShaderPlatformSettings> Platform,const EMaterialQualityLevel::Type QualityLevel,const int32 InstanceIndex)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059091)

<a id="sym-1059185"></a>

## FStatsGridRow_NumVirtualTextureStacks::CreateRow

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.h, строка 249 · prototype

```
void FStatsGridRow_NumVirtualTextureStacks::CreateRow(TSharedPtr<FMaterialStats> StatsManager)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059092)

<a id="sym-1059186"></a>

## FStatsGridRow_NumVirtualTextureStacks::AddPlatform

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.h, строка 251 · prototype

```
void FStatsGridRow_NumVirtualTextureStacks::AddPlatform(TSharedPtr<FMaterialStats> StatsManager,const TSharedPtr<FShaderPlatformSettings> Platform,const EMaterialQualityLevel::Type QualityLevel,const int32 InstanceIndex)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059093)

<a id="sym-1059187"></a>

## FStatsGridRow_NumShaders::CreateRow

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.h, строка 258 · prototype

```
void FStatsGridRow_NumShaders::CreateRow(TSharedPtr<FMaterialStats> StatsManager)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059094)

<a id="sym-1059188"></a>

## FStatsGridRow_NumShaders::AddPlatform

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.h, строка 260 · prototype

```
void FStatsGridRow_NumShaders::AddPlatform(TSharedPtr<FMaterialStats> StatsManager,const TSharedPtr<FShaderPlatformSettings> Platform,const EMaterialQualityLevel::Type QualityLevel,const int32 InstanceIndex)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059095)

<a id="sym-1059189"></a>

## FStatsGridRow_NumPreshaders::CreateRow

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.h, строка 267 · prototype

```
void FStatsGridRow_NumPreshaders::CreateRow(TSharedPtr<FMaterialStats> StatsManager)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059096)

<a id="sym-1059190"></a>

## FStatsGridRow_NumPreshaders::AddPlatform

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.h, строка 269 · prototype

```
void FStatsGridRow_NumPreshaders::AddPlatform(TSharedPtr<FMaterialStats> StatsManager,const TSharedPtr<FShaderPlatformSettings> Platform,const EMaterialQualityLevel::Type QualityLevel,const int32 InstanceIndex)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059097)

<a id="sym-1059191"></a>

## FStatsGridRow_LWCUsage::CreateRow

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.h, строка 276 · prototype

```
void FStatsGridRow_LWCUsage::CreateRow(TSharedPtr<FMaterialStats> StatsManager)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059098)

<a id="sym-1059192"></a>

## FStatsGridRow_LWCUsage::AddPlatform

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.h, строка 278 · prototype

```
void FStatsGridRow_LWCUsage::AddPlatform(TSharedPtr<FMaterialStats> StatsManager,const TSharedPtr<FShaderPlatformSettings> Platform,const EMaterialQualityLevel::Type QualityLevel,const int32 InstanceIndex)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059099)

<a id="sym-1059193"></a>

## FMaterialStatsGrid::AddColumnInfo

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.h, строка 353 · prototype

```
void FMaterialStatsGrid::AddColumnInfo(TSharedPtr<FShaderPlatformSettings> PlatformPtr,const EMaterialQualityLevel::Type QualityLevel,const int32 InstanceIndex)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059117)

<a id="sym-1059194"></a>

## FMaterialStatsGrid::RemoveColumnInfo

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.h, строка 354 · prototype

```
void FMaterialStatsGrid::RemoveColumnInfo(TSharedPtr<FShaderPlatformSettings> PlatformPtr,const EMaterialQualityLevel::Type QualityLevel,const int32 InstanceIndex)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059118)

<a id="sym-1059195"></a>

## FMaterialStatsGrid::BuildColumnInfo

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.h, строка 357 · prototype

```
void FMaterialStatsGrid::BuildColumnInfo()
```

[Разбор связанной реализации](symbols-1060.md#sym-1059115)

Комментарий исходника

```
this function will go through all available shader platforms and will call build the content of GridColumnContent
```

<a id="sym-1059196"></a>

## FMaterialStatsGrid::BuildShaderRows

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.h, строка 361 · prototype

```
void FMaterialStatsGrid::BuildShaderRows()
```

[Разбор связанной реализации](symbols-1060.md#sym-1059114)

Комментарий исходника

```
BuildShaderRows will be called after each shader compilation
```

<a id="sym-1059197"></a>

## FMaterialStatsGrid::BuildStaticRows

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.h, строка 362 · prototype

```
void FMaterialStatsGrid::BuildStaticRows()
```

[Разбор связанной реализации](symbols-1060.md#sym-1059113)

<a id="sym-1059198"></a>

## FMaterialStatsGrid::CheckForErrors

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.h, строка 364 · prototype

```
void FMaterialStatsGrid::CheckForErrors()
```

[Разбор связанной реализации](symbols-1060.md#sym-1059109)

<a id="sym-1059199"></a>

## FMaterialStatsGrid::CollectShaderInfo

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.h, строка 367 · prototype

```
void FMaterialStatsGrid::CollectShaderInfo(const TSharedPtr<FShaderPlatformSettings> & PlatformPtr,const EMaterialQualityLevel::Type QualityLevel,const int32 InstanceIndex)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059103)

Комментарий исходника

```
this functions will build the content of UsedShaders array
```

<a id="sym-1059200"></a>

## FMaterialStatsGrid::CollectShaderInfo

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.h, строка 368 · prototype

```
void FMaterialStatsGrid::CollectShaderInfo()
```

[Разбор связанной реализации](symbols-1060.md#sym-1059104)

<a id="sym-1059201"></a>

## FMaterialStatsGrid::BuildKeyAndInsert

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.h, строка 371 · prototype

```
void FMaterialStatsGrid::BuildKeyAndInsert(const ERowType RowType,int16 Index=0)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059108)

Комментарий исходника

```
functions that build the row ids array used by GridStatsWidget to identify available rows inside this logical grid
```

<a id="sym-1059202"></a>

## FMaterialStatsGrid::BuildRowIds

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.h, строка 372 · prototype

```
void FMaterialStatsGrid::BuildRowIds()
```

[Разбор связанной реализации](symbols-1060.md#sym-1059110)

<a id="sym-1059203"></a>

## FMaterialStatsGrid::AssembleRowKey

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.h, строка 375 · prototype

```
int32 FMaterialStatsGrid::AssembleRowKey(const ERowType RowType,const int16 Index)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059221)

Комментарий исходника

```
helper functions to create an ID for each row
```

<a id="sym-1059204"></a>

## FMaterialStatsGrid::DissasambleRowKey

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.h, строка 376 · prototype

```
void FMaterialStatsGrid::DissasambleRowKey(ERowType & RowType,int32 & Index,const int32 Key)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059222)

<a id="sym-1059205"></a>

## FMaterialStatsGrid::AddOrRemovePlatform

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.h, строка 378 · prototype

```
void FMaterialStatsGrid::AddOrRemovePlatform(TSharedPtr<FShaderPlatformSettings> PlatformPtr,const bool bAdd,const EMaterialQualityLevel::Type QualityLevel,const int32 InstanceIndex)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059119)

<a id="sym-1059206"></a>

## FMaterialStatsGrid::FMaterialStatsGrid

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.h, строка 381 · prototype

```
FMaterialStatsGrid::FMaterialStatsGrid(TWeakPtr<FMaterialStats> _StatsManager)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059100)

<a id="sym-1059207"></a>

## FMaterialStatsGrid::~FMaterialStatsGrid

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.h, строка 382 · prototype

```
FMaterialStatsGrid::~FMaterialStatsGrid()
```

[Разбор связанной реализации](symbols-1060.md#sym-1059101)

<a id="sym-1059208"></a>

## FMaterialStatsGrid::GetCell

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.h, строка 384 · prototype

```
TSharedPtr<FGridCell> FMaterialStatsGrid::GetCell(int32 RowID,FName ColumnName)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059102)

<a id="sym-1059209"></a>

## FMaterialStatsGrid::GetGridRowIDs

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.h, строка 386 · prototype

```
const TArray<TSharedPtr<int32>> * FMaterialStatsGrid::GetGridRowIDs() const
```

[Разбор связанной реализации](symbols-1060.md#sym-1059220)

<a id="sym-1059210"></a>

## FMaterialStatsGrid::GetVisibleColumnNames

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.h, строка 388 · prototype

```
TArray<FName> FMaterialStatsGrid::GetVisibleColumnNames() const
```

[Разбор связанной реализации](symbols-1060.md#sym-1059223)

<a id="sym-1059211"></a>

## FMaterialStatsGrid::OnShaderChanged

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.h, строка 390 · prototype

```
void FMaterialStatsGrid::OnShaderChanged()
```

[Разбор связанной реализации](symbols-1060.md#sym-1059111)

<a id="sym-1059212"></a>

## FMaterialStatsGrid::OnColumnNumChanged

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.h, строка 391 · prototype

```
void FMaterialStatsGrid::OnColumnNumChanged()
```

[Разбор связанной реализации](symbols-1060.md#sym-1059112)

<a id="sym-1059213"></a>

## FMaterialStatsGrid::OnAddOrRemovePlatform

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.h, строка 393 · prototype

```
void FMaterialStatsGrid::OnAddOrRemovePlatform(TSharedPtr<FShaderPlatformSettings> PlatformPtr)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059120)

<a id="sym-1059214"></a>

## FMaterialStatsGrid::OnQualitySettingChanged

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.h, строка 394 · prototype

```
void FMaterialStatsGrid::OnQualitySettingChanged(const EMaterialQualityLevel::Type QualityLevel)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059121)

<a id="sym-1059215"></a>

## FMaterialStatsGrid::BuildGrid

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.h, строка 397 · prototype

```
void FMaterialStatsGrid::BuildGrid()
```

[Разбор связанной реализации](symbols-1060.md#sym-1059116)

Комментарий исходника

```
call to build the content of this grid
```

<a id="sym-1059216"></a>

## FMaterialStatsGrid::GetColumnContent

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.h, строка 399 · prototype

```
FString FMaterialStatsGrid::GetColumnContent(const FName ColumnName) const
```

[Разбор связанной реализации](symbols-1060.md#sym-1059105)

<a id="sym-1059217"></a>

## FMaterialStatsGrid::GetColumnContentLong

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.h, строка 400 · prototype

```
FString FMaterialStatsGrid::GetColumnContentLong(const FName ColumnName) const
```

[Разбор связанной реализации](symbols-1060.md#sym-1059106)

<a id="sym-1059218"></a>

## FMaterialStatsGrid::GetColumnColor

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.h, строка 401 · prototype

```
FSlateColor FMaterialStatsGrid::GetColumnColor(const FName ColumnName) const
```

[Разбор связанной реализации](symbols-1060.md#sym-1059107)

<a id="sym-1059219"></a>

## FMaterialStatsGrid::MakePlatformColumnName

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.h, строка 404 · prototype

```
FName FMaterialStatsGrid::MakePlatformColumnName(const TSharedPtr<FShaderPlatformSettings> & Platform,const EMaterialQualityLevel::Type Quality,const int32 InstanceIndex)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059122)

Комментарий исходника

```
helper function that will assemble a column name from the given arguments
```

<a id="sym-1059220"></a>

## FMaterialStatsGrid::GetGridRowIDs

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.h, строка 409 · function

```
const TArray<TSharedPtr<int32>> * FMaterialStatsGrid::GetGridRowIDs() const
```

Применяет унарный оператор & к RowIDs и возвращает результат.

AST · строки 409–412

```
411 Возвращает &RowIDs
```

<a id="sym-1059221"></a>

## FMaterialStatsGrid::AssembleRowKey

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.h, строка 414 · function

```
int32 FMaterialStatsGrid::AssembleRowKey(const ERowType RowType,const int16 Index)
```

AST · строки 414–418

```
416 Объявляет — int32 Key = ((int32)Index << 16) | (int32)RowType;
417 Возвращает Key
```

<a id="sym-1059222"></a>

## FMaterialStatsGrid::DissasambleRowKey

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.h, строка 420 · function

```
void FMaterialStatsGrid::DissasambleRowKey(ERowType & RowType,int32 & Index,const int32 Key)
```

AST · строки 420–424

```
422 Записывает в RowType значение (ERowType)(Key & 0xffff)
423 Записывает в Index значение Key >> 16
```

<a id="sym-1059223"></a>

## FMaterialStatsGrid::GetVisibleColumnNames

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.h, строка 426 · function

```
TArray<FName> FMaterialStatsGrid::GetVisibleColumnNames() const
```

Границы Ctags · строки 426–432

```
428 Объявляет — TArray<FName> ColumnList;
429 Вызывает GridColumnContent.GenerateKeyArray(ColumnList)
431 Возвращает ColumnList
```

<a id="sym-1059224"></a>

## FGridCell::GetColor

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.h, строка 435 · function

```
FSlateColor FGridCell::GetColor() const
```

AST · строки 435–438

```
437 Возвращает CellColor
```

<a id="sym-1059225"></a>

## FGridCell::SetColor

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.h, строка 440 · function

```
void FGridCell::SetColor(const FSlateColor & Color)
```

Выполняет присваивание CellColor из Color. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 440–443

```
442 Записывает в CellColor значение Color
```

<a id="sym-1059226"></a>

## FGridCell::IsContentBold

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.h, строка 445 · function

```
bool FGridCell::IsContentBold() const
```

AST · строки 445–448

```
447 Возвращает bBoldContent
```

<a id="sym-1059227"></a>

## FGridCell::SetContentBold

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.h, строка 450 · function

```
void FGridCell::SetContentBold(bool bValue)
```

Выполняет присваивание bBoldContent из bValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 450–453

```
452 Записывает в bBoldContent значение bValue
```

<a id="sym-1059228"></a>

## FGridCell::GetHorizontalAlignment

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.h, строка 455 · function

```
EHorizontalAlignment FGridCell::GetHorizontalAlignment()
```

AST · строки 455–458

```
457 Возвращает HAlignment
```

<a id="sym-1059229"></a>

## FGridCell::SetHorizontalAlignment

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.h, строка 460 · function

```
void FGridCell::SetHorizontalAlignment(EHorizontalAlignment Align)
```

Выполняет присваивание HAlignment из Align. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 460–463

```
462 Записывает в HAlignment значение Align
```

<a id="sym-1059230"></a>

## FGridCell::GetVerticalAlignment

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.h, строка 465 · function

```
EVerticalAlignment FGridCell::GetVerticalAlignment() const
```

AST · строки 465–468

```
467 Возвращает VAlignment
```

<a id="sym-1059231"></a>

## FGridCell::SetVerticalAlignment

Source/Editor/MaterialEditor/Private/MaterialStatsGrid.h, строка 470 · function

```
void FGridCell::SetVerticalAlignment(EVerticalAlignment Align)
```

Выполняет присваивание VAlignment из Align. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 470–473

```
472 Записывает в VAlignment значение Align
```

<a id="sym-1059232"></a>

## SCustomPrimitiveDataRow::SLATE_BEGIN_ARGS

Source/Editor/MaterialEditor/Private/SMaterialEditorCustomPrimitiveDataWidget.cpp, строка 22 · function

```
SCustomPrimitiveDataRow::SLATE_BEGIN_ARGS(SCustomPrimitiveDataRow)
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-1059233"></a>

## SCustomPrimitiveDataRow::SLATE_ARGUMENT

Source/Editor/MaterialEditor/Private/SMaterialEditorCustomPrimitiveDataWidget.cpp, строка 23 · function

```
SCustomPrimitiveDataRow::SLATE_ARGUMENT(TSharedPtr<FCustomPrimitiveDataRowData>,Entry)
```

Границы Ctags · строки 23–37

```
29 Записывает в RowData значение Args._Entry
30 Записывает в OnValueChangedDelegate значение Args._OnValueChanged
32 Вызывает FSuperRowType::Construct( FSuperRowType::FArguments() .Padding(1.0f), OwnerTableView )
```

<a id="sym-1059234"></a>

## SCustomPrimitiveDataRow::GenerateWidgetForColumn

Source/Editor/MaterialEditor/Private/SMaterialEditorCustomPrimitiveDataWidget.cpp, строка 40 · function

```
TSharedRef<SWidget> SCustomPrimitiveDataRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 40–76

```
42 Объявляет — TSharedRef<STextBlock> TextBlock = SNew(STextBlock);
43 Если (RowData->bIsDuplicate)
45   Вызывает TextBlock->SetToolTip(SNew(SToolTip).Text(FText::FromString("This slot is potentially incorrectly overlapping")).BorderImage(FCoreStyle::Get().GetBrush("ToolTip.BrightBackground")))
46   Вызывает TextBlock->SetColorAndOpacity(FSlateColor(FLinearColor::Red))
49 Если (ColumnName == "Slot")
51   Вызывает TextBlock->SetText(FText::FromString(FString::FormatAsNumber(RowData->Slot)))
52   Возвращает TextBlock
54 Иначе
54   Если (ColumnName == "Name")
56     Вызывает TextBlock->SetText(FText::FromString(RowData->Name))
57     Возвращает TextBlock
59   Иначе
59     Если (ColumnName == "PreviewValue")
61       Объявляет — TSharedRef<SSpinBox<float>> SpinBox = SNew(SSpinBox<float>) .Font(FAppStyle::GetFontStyle(TEXT("MenuItem.Font"))) .IsEnabled(RowData->bIsDuplicate == false) .Value_Lambda([this]() { return RowData->PreviewValue; }) .OnValueChanged_Lambda([this](float InValue) { RowData->PreviewValue = InValue; OnValueChangedDelegate.ExecuteIfBound(); } );
72       Возвращает SpinBox
75 Возвращает SNullWidget::NullWidget
```

<a id="sym-1059235"></a>

## SCustomPrimitiveDataRow::GenerateWidgetForColumn::__anon7903dab60102

Source/Editor/MaterialEditor/Private/SMaterialEditorCustomPrimitiveDataWidget.cpp, строка 64 · function

```
SCustomPrimitiveDataRow::GenerateWidgetForColumn::__anon7903dab60102()
```

Лямбда AST · строки 64–64

```
64 Захват лямбды — [this]
64 Возвращает RowData->PreviewValue
```

<a id="sym-1059236"></a>

## SCustomPrimitiveDataRow::GenerateWidgetForColumn::__anon7903dab60202

Source/Editor/MaterialEditor/Private/SMaterialEditorCustomPrimitiveDataWidget.cpp, строка 66 · function

```
SCustomPrimitiveDataRow::GenerateWidgetForColumn::__anon7903dab60202(float InValue)
```

Лямбда AST · строки 66–69

```
65 Захват лямбды — [this]
67 Записывает в RowData->PreviewValue значение InValue
68 Вызывает OnValueChangedDelegate.ExecuteIfBound()
```

<a id="sym-1059237"></a>

## SMaterialCustomPrimitiveDataPanel::Refresh

Source/Editor/MaterialEditor/Private/SMaterialEditorCustomPrimitiveDataWidget.cpp, строка 83 · function

```
void SMaterialCustomPrimitiveDataPanel::Refresh()
```

AST · строки 83–146

```
85 Если (MaterialEditorInstance && MaterialEditorInstance->PreviewMaterial)
87   Объявляет — const TArray<float> CustomFloats = MakeCustomPrimitiveFloatData();
89   Вызывает Items.Empty()
91   Объявляет — TArray<UMaterialExpressionScalarParameter*> Scalars;
92   Вызывает MaterialEditorInstance->PreviewMaterial->GetAllExpressionsInMaterialAndFunctionsOfType<UMaterialExpressionScalarParameter>(Scalars)
94   Перебор — for (const UMaterialExpressionScalarParameter* Expr : Scalars)
96     Если (Expr->bUseCustomPrimitiveData)
98       Объявляет — const int32 SlotIndex = (int32)Expr->PrimitiveDataIndex;
99       Объявляет — const float PreviewValue = CustomFloats.IsValidIndex(SlotIndex) ? CustomFloats[SlotIndex] : 0.0f;
100       Вызывает Items.Emplace(MakeShared<FCustomPrimitiveDataRowData>(SlotIndex, Expr->GetParameterName().ToString(), PreviewValue))
104   Объявляет — TArray<UMaterialExpressionVectorParameter*> Vectors;
105   Вызывает MaterialEditorInstance->PreviewMaterial->GetAllExpressionsInMaterialAndFunctionsOfType<UMaterialExpressionVectorParameter>(Vectors)
107   Перебор — for (const UMaterialExpressionVectorParameter* Expr : Vectors)
109     Если (Expr->bUseCustomPrimitiveData)
111       Объявляет — TArray<FString> Elements({".r", ".g" , ".b", ".a" });
112       Цикл — for (int32 i = 0; i < 4; i++)
114         Объявляет — const int32 SlotIndex = (int32)Expr->PrimitiveDataIndex + i;
115         Объявляет — const float PreviewValue = CustomFloats.IsValidIndex(SlotIndex) ? CustomFloats[SlotIndex] : 0.0f;
116         Вызывает Items.Emplace(MakeShared<FCustomPrimitiveDataRowData>(SlotIndex, Expr->GetParameterName().ToString() + Elements[i], PreviewValue))
122   Вызывает Items.StableSort([](const TSharedPtr<FCustomPrimitiveDataRowData>& A, const TSharedPtr<FCustomPrimitiveDataRowData>& B) { int32 SlotA = A->Slot; int32 SlotB = B->Slot; if (SlotA == SlotB) { return A->Name < B->Name; } return SlotA < SlotB; })
133   Цикл — for ( int32 i=0; i < Items.Num() - 1; ++i )
135     Если (Items[i]->Slot == Items[i + 1]->Slot)
137       Записывает в Items[i]->bIsDuplicate значение true
138       Записывает в Items[i + 1]->bIsDuplicate значение true
142   Вызывает RefreshCustomPrimitiveData()
145 Вызывает ListViewWidget->RequestListRefresh()
```

<a id="sym-1059238"></a>

## SMaterialCustomPrimitiveDataPanel::Refresh::__anon7903dab60302

Source/Editor/MaterialEditor/Private/SMaterialEditorCustomPrimitiveDataWidget.cpp, строка 122 · function

```
SMaterialCustomPrimitiveDataPanel::Refresh::__anon7903dab60302(const TSharedPtr<FCustomPrimitiveDataRowData>& A, const TSharedPtr<FCustomPrimitiveDataRowData>& B)
```

Лямбда AST · строки 122–130

```
122 Захват лямбды — []
123 Объявляет — int32 SlotA = A->Slot;
124 Объявляет — int32 SlotB = B->Slot;
125 Если (SlotA == SlotB)
127   Возвращает A->Name < B->Name
129 Возвращает SlotA < SlotB
```

<a id="sym-1059239"></a>

## SMaterialCustomPrimitiveDataPanel::RefreshCustomPrimitiveData

Source/Editor/MaterialEditor/Private/SMaterialEditorCustomPrimitiveDataWidget.cpp, строка 148 · function

```
void SMaterialCustomPrimitiveDataPanel::RefreshCustomPrimitiveData()
```

AST · строки 148–160

```
150 Если (MaterialEditor)
152   Объявляет — TArray<float> CustomFloats;
153   Если (bUsePreviewValues)
155     Записывает в CustomFloats значение MakeCustomPrimitiveFloatData()
158   Вызывает MaterialEditor->SetCustomPrimitiveData(CustomFloats)
```

<a id="sym-1059240"></a>

## SMaterialCustomPrimitiveDataPanel::MakeCustomPrimitiveFloatData

Source/Editor/MaterialEditor/Private/SMaterialEditorCustomPrimitiveDataWidget.cpp, строка 162 · function

```
TArray<float> SMaterialCustomPrimitiveDataPanel::MakeCustomPrimitiveFloatData() const
```

AST · строки 162–178

```
164 Объявляет — TArray<float> CustomFloats;
166 Объявляет — int32 SlotMax = 0;
167 Перебор — for (const TSharedPtr<FCustomPrimitiveDataRowData>& Item : Items)
169   Записывает в SlotMax значение FMath::Max(SlotMax, Item->Slot)
172 Вызывает CustomFloats.AddZeroed(SlotMax + 1)
173 Перебор — for (const TSharedPtr<FCustomPrimitiveDataRowData>& Item : Items)
175   Записывает в CustomFloats[Item->Slot] значение Item->PreviewValue
177 Возвращает CustomFloats
```

<a id="sym-1059241"></a>

## SMaterialCustomPrimitiveDataPanel::Construct

Source/Editor/MaterialEditor/Private/SMaterialEditorCustomPrimitiveDataWidget.cpp, строка 180 · function

```
void SMaterialCustomPrimitiveDataPanel::Construct(const FArguments & InArgs,IMaterialEditor * InMaterialEditor,UMaterialEditorPreviewParameters * InMaterialEditorInstance)
```

AST · строки 180–257

```
182 Операция — this->ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("DetailsView.CategoryTop_Hovered")) .Padding(FMargin(4.0f)) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(FMargin(3.0f, 4.0f)) .HAlign(HAlign_Left) .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(FText::FromString("Custom Primitive Data Parameters")) .Font(FAppStyle::GetFontStyle("DetailsView.CategoryFontStyle")) .ShadowOffset(FVector2D(1.0f, 1.0f)) ] + SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .Padding(FMargin(8.0f, 4.0f, 3.0f, 4.0f)) [ SNew(SCheckBox) .IsChecked_Lambda([this]() { return bUsePreviewValues ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([this](ECheckBoxState NewState) { bUsePreviewValues = (NewState == ECheckBoxState::Checked); RefreshCustomPrimitiveData(); }) [ SNew(STextBlock) .Text(FText::FromString("Use Preview Values")) .Font(FAppStyle::GetFontStyle("DetailsView.CategoryFontStyle")) ] ] ] + SVerticalBox::Slot() .Padding(FMargin(3.0f, 2.0f, 3.0f, 3.0f)) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("DetailsView.CategoryTop")) .OnMouseButtonDown(this, &SMaterialCustomPrimitiveDataPanel::OnMouseButtonDown) [ SNew(SScrollBox) + SScrollBox::Slot() [ SAssignNew(ListViewWidget, SListView<TSharedPtr<FCustomPrimitiveDataRowData>>) .ListItemsSource(&Items) .OnGenerateRow(this, &SMaterialCustomPrimitiveDataPanel::OnGenerateRowForList) .SelectionMode(ESelectionMode::None) .HeaderRow ( SAssignNew(HeaderRow, SHeaderRow) + SHeaderRow::Column("Slot").DefaultLabel(FText::FromString("Slot")).ManualWidth(48.0f) + SHeaderRow::Column("Name").DefaultLabel(FText::FromString("Name")) + SHeaderRow::Column("PreviewValue").DefaultLabel(FText::FromString("Preview Value")) ) ] ] ] ] ] ]
254 Записывает в MaterialEditor значение InMaterialEditor
255 Записывает в MaterialEditorInstance значение InMaterialEditorInstance
256 Вызывает Refresh()
```

<a id="sym-1059242"></a>

## SMaterialCustomPrimitiveDataPanel::Construct::__anon7903dab60402

Source/Editor/MaterialEditor/Private/SMaterialEditorCustomPrimitiveDataWidget.cpp, строка 213 · function

```
SMaterialCustomPrimitiveDataPanel::Construct::__anon7903dab60402()
```

Лямбда AST · строки 213–213

```
213 Захват лямбды — [this]
213 Возвращает bUsePreviewValues ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1059243"></a>

## SMaterialCustomPrimitiveDataPanel::Construct::__anon7903dab60502

Source/Editor/MaterialEditor/Private/SMaterialEditorCustomPrimitiveDataWidget.cpp, строка 215 · function

```
SMaterialCustomPrimitiveDataPanel::Construct::__anon7903dab60502(ECheckBoxState NewState)
```

Лямбда AST · строки 215–218

```
214 Захват лямбды — [this]
216 Записывает в bUsePreviewValues значение (NewState == ECheckBoxState::Checked)
217 Вызывает RefreshCustomPrimitiveData()
```

<a id="sym-1059244"></a>

## SMaterialCustomPrimitiveDataPanel::OnGenerateRowForList

Source/Editor/MaterialEditor/Private/SMaterialEditorCustomPrimitiveDataWidget.cpp, строка 259 · function

```
TSharedRef<ITableRow> SMaterialCustomPrimitiveDataPanel::OnGenerateRowForList(TSharedPtr<FCustomPrimitiveDataRowData> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 259–264

```
261 Возвращает SNew(SCustomPrimitiveDataRow, OwnerTable) .Entry(Item) .OnValueChanged(FSimpleDelegate::CreateSP(this, &SMaterialCustomPrimitiveDataPanel::RefreshCustomPrimitiveData))
```

<a id="sym-1059245"></a>

## SMaterialCustomPrimitiveDataPanel::OnMouseButtonDown

Source/Editor/MaterialEditor/Private/SMaterialEditorCustomPrimitiveDataWidget.cpp, строка 266 · function

```
FReply SMaterialCustomPrimitiveDataPanel::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 266–299

```
268 Если (MouseEvent.GetEffectingButton() == EKeys::RightMouseButton)
270   Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
271   Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("PreviewValues", "Preview Values"))
273   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("PreviewValues_Clear", "Clear Values"), LOCTEXT("PreviewValues_ClearTooltip", "Clears all the preview values back to 0.0"), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &SMaterialCustomPrimitiveDataPanel::ClearPreviewValues)) )
280   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("PreviewValues_CopyDefaults", "Copy Defaults to Values"), LOCTEXT("PreviewValues_CopyDefaultsTooltip", "Copies the default values from the material nodes to the preview values"), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &SMaterialCustomPrimitiveDataPanel::CopyDefaultToPreviewValues)) )
287   Вызывает MenuBuilder.EndSection()
289   Вызывает FSlateApplication::Get().PushMenu( AsShared(), *MouseEvent.GetEventPath(), MenuBuilder.MakeWidget(), MouseEvent.GetScreenSpacePosition(), FPopupTransitionEffect(FPopupTransitionEffect::ContextMenu) )
296   Возвращает FReply::Handled()
298 Возвращает FReply::Unhandled()
```

<a id="sym-1059246"></a>

## SMaterialCustomPrimitiveDataPanel::ClearPreviewValues

Source/Editor/MaterialEditor/Private/SMaterialEditorCustomPrimitiveDataWidget.cpp, строка 301 · function

```
void SMaterialCustomPrimitiveDataPanel::ClearPreviewValues()
```

AST · строки 301–309

```
303 Перебор — for (const TSharedPtr<FCustomPrimitiveDataRowData>& Item : Items)
305   Записывает в Item->PreviewValue значение 0.0f
308 Вызывает RefreshCustomPrimitiveData()
```

<a id="sym-1059247"></a>

## SMaterialCustomPrimitiveDataPanel::CopyDefaultToPreviewValues

Source/Editor/MaterialEditor/Private/SMaterialEditorCustomPrimitiveDataWidget.cpp, строка 311 · function

```
void SMaterialCustomPrimitiveDataPanel::CopyDefaultToPreviewValues()
```

AST · строки 311–355

```
313 Объявляет — TMap<int32, float> DefaultValues;
315 Если (MaterialEditorInstance && MaterialEditorInstance->PreviewMaterial)
319   Объявляет — TArray<UMaterialExpressionScalarParameter*> Scalars;
320   Вызывает MaterialEditorInstance->PreviewMaterial->GetAllExpressionsInMaterialAndFunctionsOfType<UMaterialExpressionScalarParameter>(Scalars)
322   Перебор — for (const UMaterialExpressionScalarParameter* Expr : Scalars)
324     Если (Expr->bUseCustomPrimitiveData)
326       Вызывает DefaultValues.FindOrAdd((int32)Expr->PrimitiveDataIndex, Expr->DefaultValue)
333   Объявляет — TArray<UMaterialExpressionVectorParameter*> Vectors;
334   Вызывает MaterialEditorInstance->PreviewMaterial->GetAllExpressionsInMaterialAndFunctionsOfType<UMaterialExpressionVectorParameter>(Vectors)
336   Перебор — for (const UMaterialExpressionVectorParameter* Expr : Vectors)
338     Если (Expr->bUseCustomPrimitiveData)
340       Цикл — for (int32 i = 0; i < 4; i++)
342         Вызывает DefaultValues.FindOrAdd((int32)Expr->PrimitiveDataIndex + i, Expr->DefaultValue.Component(i))
349 Перебор — for (const TSharedPtr<FCustomPrimitiveDataRowData>& Item : Items)
351   Записывает в Item->PreviewValue значение DefaultValues.FindRef(Item->Slot)
354 Вызывает RefreshCustomPrimitiveData()
```

<a id="sym-1059248"></a>

## FCustomPrimitiveDataRowData::FCustomPrimitiveDataRowData

Source/Editor/MaterialEditor/Private/SMaterialEditorCustomPrimitiveDataWidget.h, строка 23 · function

```
FCustomPrimitiveDataRowData::FCustomPrimitiveDataRowData(int32 InSlot,FString InName,float InPreviewValue,bool bInIsDuplicate=false)
```

AST · строки 23–23

```
23 Инициализирует — : Slot(InSlot), Name(InName), PreviewValue(InPreviewValue), bIsDuplicate(bInIsDuplicate)
23 Пустое тело функции.
```

<a id="sym-1059249"></a>

## SMaterialCustomPrimitiveDataPanel::SLATE_BEGIN_ARGS

Source/Editor/MaterialEditor/Private/SMaterialEditorCustomPrimitiveDataWidget.h, строка 34 · function

```
SMaterialCustomPrimitiveDataPanel::SLATE_BEGIN_ARGS(SMaterialCustomPrimitiveDataPanel)
```

AST · строки 34–34

```
34 Пустое тело функции.
```

<a id="sym-1059250"></a>

## SMaterialCustomPrimitiveDataPanel::SLATE_END_ARGS

Source/Editor/MaterialEditor/Private/SMaterialEditorCustomPrimitiveDataWidget.h, строка 35 · prototype

```
SMaterialCustomPrimitiveDataPanel::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1059251"></a>

## SMaterialCustomPrimitiveDataPanel::SetEditorInstance

Source/Editor/MaterialEditor/Private/SMaterialEditorCustomPrimitiveDataWidget.h, строка 39 · function

```
void SMaterialCustomPrimitiveDataPanel::SetEditorInstance(UMaterialEditorPreviewParameters * InMaterialEditorInstance)
```

AST · строки 39–39

```
39 Записывает в MaterialEditorInstance значение InMaterialEditorInstance
39 Вызывает Refresh()
```

<a id="sym-1059252"></a>

## SMaterialCustomPrimitiveDataPanel::Refresh

Source/Editor/MaterialEditor/Private/SMaterialEditorCustomPrimitiveDataWidget.h, строка 43 · prototype

```
void SMaterialCustomPrimitiveDataPanel::Refresh()
```

[Разбор связанной реализации](symbols-1060.md#sym-1059237)

<a id="sym-1059253"></a>

## SMaterialCustomPrimitiveDataPanel::RefreshCustomPrimitiveData

Source/Editor/MaterialEditor/Private/SMaterialEditorCustomPrimitiveDataWidget.h, строка 45 · prototype

```
void SMaterialCustomPrimitiveDataPanel::RefreshCustomPrimitiveData()
```

[Разбор связанной реализации](symbols-1060.md#sym-1059239)

<a id="sym-1059254"></a>

## SMaterialCustomPrimitiveDataPanel::MakeCustomPrimitiveFloatData

Source/Editor/MaterialEditor/Private/SMaterialEditorCustomPrimitiveDataWidget.h, строка 47 · prototype

```
TArray<float> SMaterialCustomPrimitiveDataPanel::MakeCustomPrimitiveFloatData() const
```

[Разбор связанной реализации](symbols-1060.md#sym-1059240)

<a id="sym-1059255"></a>

## SMaterialCustomPrimitiveDataPanel::OnGenerateRowForList

Source/Editor/MaterialEditor/Private/SMaterialEditorCustomPrimitiveDataWidget.h, строка 50 · prototype

```
TSharedRef<ITableRow> SMaterialCustomPrimitiveDataPanel::OnGenerateRowForList(TSharedPtr<FCustomPrimitiveDataRowData> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059244)

Комментарий исходника

```
Adds a new textbox with the string to the list
```

<a id="sym-1059256"></a>

## SMaterialCustomPrimitiveDataPanel::OnMouseButtonDown

Source/Editor/MaterialEditor/Private/SMaterialEditorCustomPrimitiveDataWidget.h, строка 53 · prototype

```
FReply SMaterialCustomPrimitiveDataPanel::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059245)

Комментарий исходника

```
Called when a mouse button is down in the table area
```

<a id="sym-1059257"></a>

## SMaterialCustomPrimitiveDataPanel::ClearPreviewValues

Source/Editor/MaterialEditor/Private/SMaterialEditorCustomPrimitiveDataWidget.h, строка 56 · prototype

```
void SMaterialCustomPrimitiveDataPanel::ClearPreviewValues()
```

[Разбор связанной реализации](symbols-1060.md#sym-1059246)

Комментарий исходника

```
Clears all the preview values
```

<a id="sym-1059258"></a>

## SMaterialCustomPrimitiveDataPanel::CopyDefaultToPreviewValues

Source/Editor/MaterialEditor/Private/SMaterialEditorCustomPrimitiveDataWidget.h, строка 59 · prototype

```
void SMaterialCustomPrimitiveDataPanel::CopyDefaultToPreviewValues()
```

[Разбор связанной реализации](symbols-1060.md#sym-1059247)

Комментарий исходника

```
Copies all the default node values to the preview values.
```

<a id="sym-1059259"></a>

## SMaterialStatsViewRow::SLATE_BEGIN_ARGS

Source/Editor/MaterialEditor/Private/SMaterialEditorStatsWidget.cpp, строка 36 · function

```
SMaterialStatsViewRow::SLATE_BEGIN_ARGS(SMaterialStatsViewRow)
```

AST · строки 36–36

```
36 Пустое тело функции.
```

<a id="sym-1059260"></a>

## SMaterialStatsViewRow::SLATE_ARGUMENT

Source/Editor/MaterialEditor/Private/SMaterialEditorStatsWidget.cpp, строка 38 · function

```
SMaterialStatsViewRow::SLATE_ARGUMENT(TSharedPtr<int32>,PtrRowID)
```

Границы Ctags · строки 38–53

```
45 Записывает в PtrRowID значение InArgs._PtrRowID
46 Записывает в MaterialStatsWPtr значение InArgs._MaterialStatsWPtr
48 Вызывает SMultiColumnTableRow<TSharedPtr<int32>>::Construct( FSuperRowType::FArguments() .Style(FAppStyle::Get(), "TableView.Row"), InOwnerTableView )
```

<a id="sym-1059261"></a>

## SMaterialStatsViewRow::GenerateWidgetForColumn

Source/Editor/MaterialEditor/Private/SMaterialEditorStatsWidget.cpp, строка 56 · prototype

```
TSharedRef<SWidget> SMaterialStatsViewRow::GenerateWidgetForColumn(const FName & ColumnName)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059268)

Комментарий исходника

```
Overridden from SMultiColumnTableRow.  Generates a widget for this column of the list view.
```

<a id="sym-1059262"></a>

## SMaterialStatsViewRow::GetTextForCell

Source/Editor/MaterialEditor/Private/SMaterialEditorStatsWidget.cpp, строка 58 · prototype

```
FText SMaterialStatsViewRow::GetTextForCell(const FName Name,const bool bToolTip) const
```

[Разбор связанной реализации](symbols-1060.md#sym-1059269)

<a id="sym-1059263"></a>

## SMaterialStatsViewRow::GetIconForCell

Source/Editor/MaterialEditor/Private/SMaterialEditorStatsWidget.cpp, строка 59 · prototype

```
const FSlateBrush * SMaterialStatsViewRow::GetIconForCell(const FGridCell::EIcon Icon)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059270)

<a id="sym-1059264"></a>

## SMaterialStatsViewRow::GetIconForCell

Source/Editor/MaterialEditor/Private/SMaterialEditorStatsWidget.cpp, строка 60 · prototype

```
const FSlateBrush * SMaterialStatsViewRow::GetIconForCell(const FName Name) const
```

[Разбор связанной реализации](symbols-1060.md#sym-1059271)

<a id="sym-1059265"></a>

## SMaterialStatsViewRow::GetColorForCell

Source/Editor/MaterialEditor/Private/SMaterialEditorStatsWidget.cpp, строка 61 · prototype

```
FSlateColor SMaterialStatsViewRow::GetColorForCell(const FName Name) const
```

[Разбор связанной реализации](symbols-1060.md#sym-1059272)

<a id="sym-1059266"></a>

## SMaterialStatsViewRow::GetHAlignForCell

Source/Editor/MaterialEditor/Private/SMaterialEditorStatsWidget.cpp, строка 62 · prototype

```
EHorizontalAlignment SMaterialStatsViewRow::GetHAlignForCell(const FName Name) const
```

[Разбор связанной реализации](symbols-1060.md#sym-1059273)

<a id="sym-1059267"></a>

## SMaterialStatsViewRow::GetVAlignForCell

Source/Editor/MaterialEditor/Private/SMaterialEditorStatsWidget.cpp, строка 63 · prototype

```
EVerticalAlignment SMaterialStatsViewRow::GetVAlignForCell(const FName Name) const
```

[Разбор связанной реализации](symbols-1060.md#sym-1059274)

<a id="sym-1059268"></a>

## SMaterialStatsViewRow::GenerateWidgetForColumn

Source/Editor/MaterialEditor/Private/SMaterialEditorStatsWidget.cpp, строка 72 · function

```
TSharedRef<SWidget> SMaterialStatsViewRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 72–115

```
74 Объявляет — EHorizontalAlignment HAlign = EHorizontalAlignment::HAlign_Fill;
75 Объявляет — EVerticalAlignment VALign = EVerticalAlignment::VAlign_Top;
77 Объявляет — FName UsedFontStyle = SMaterialEditorStatsWidget::GetRegularFontStyleName();
79 Объявляет — auto StatsPtr = MaterialStatsWPtr.Pin();
80 Если (StatsPtr.IsValid() && PtrRowID.IsValid())
82   Объявляет — const int32 RowID = *PtrRowID;
84   Объявляет — auto Cell = StatsPtr->GetStatsGrid()->GetCell(RowID, ColumnName);
86   Записывает в UsedFontStyle значение Cell->IsContentBold() ? SMaterialEditorStatsWidget::GetBoldFontStyleName() : SMaterialEditorStatsWidget::GetRegularFontStyleName()
87   Записывает в HAlign значение Cell->GetHorizontalAlignment()
88   Записывает в VALign значение Cell->GetVerticalAlignment()
91 Возвращает SNew(SBox) .Padding(FMargin(4, 2, 4, 2)) .HAlign(HAlign) .VAlign(VALign) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SImage) .Image(this, &SMaterialStatsViewRow::GetIconForCell, ColumnName) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), UsedFontStyle) .Text(this, &SMaterialStatsViewRow::GetTextForCell, ColumnName, false) .ToolTipText(this, &SMaterialStatsViewRow::GetTextForCell, ColumnName, true) .AutoWrapText(true) ] ]
```

<a id="sym-1059269"></a>

## SMaterialStatsViewRow::GetTextForCell

Source/Editor/MaterialEditor/Private/SMaterialEditorStatsWidget.cpp, строка 117 · function

```
FText SMaterialStatsViewRow::GetTextForCell(const FName Name,const bool bToolTip) const
```

AST · строки 117–135

```
119 Объявляет — FString CellContent;
121 Объявляет — auto StatsPtr = MaterialStatsWPtr.Pin();
122 Если (StatsPtr.IsValid() && PtrRowID.IsValid())
124   Объявляет — const int32 RowID = *PtrRowID;
126   Объявляет — auto Cell = StatsPtr->GetStatsGrid()->GetCell(RowID, Name);
127   Если (Cell.IsValid())
129     Записывает в CellContent значение bToolTip ? Cell->GetCellContentLong() : Cell->GetCellContent()
133 Объявляет — FText FinalText = CellContent.Len() > 0 ? FText::FromString(CellContent) : FText::FromString(TEXT(""));
134 Возвращает FinalText
```

<a id="sym-1059270"></a>

## SMaterialStatsViewRow::GetIconForCell

Source/Editor/MaterialEditor/Private/SMaterialEditorStatsWidget.cpp, строка 137 · function

```
const FSlateBrush * SMaterialStatsViewRow::GetIconForCell(const FGridCell::EIcon Icon)
```

AST · строки 137–146

```
139 Выбор ветви — switch(Icon)
141   Ветка FGridCell::EIcon::Error
142     Возвращает FAppStyle::GetBrush(TEXT("MessageLog.Error"))
143   Ветка default
144     Возвращает nullptr
```

<a id="sym-1059271"></a>

## SMaterialStatsViewRow::GetIconForCell

Source/Editor/MaterialEditor/Private/SMaterialEditorStatsWidget.cpp, строка 148 · function

```
const FSlateBrush * SMaterialStatsViewRow::GetIconForCell(const FName Name) const
```

AST · строки 148–165

```
150 Объявляет — FGridCell::EIcon CellContent = FGridCell::EIcon::None;
152 Объявляет — const auto StatsPtr = MaterialStatsWPtr.Pin();
153 Если (StatsPtr.IsValid() && PtrRowID.IsValid())
155   Объявляет — const int32 RowID = *PtrRowID;
157   Объявляет — const auto Cell = StatsPtr->GetStatsGrid()->GetCell(RowID, Name);
158   Если (Cell.IsValid())
160     Записывает в CellContent значение Cell->GetIcon()
164 Возвращает GetIconForCell(CellContent)
```

<a id="sym-1059272"></a>

## SMaterialStatsViewRow::GetColorForCell

Source/Editor/MaterialEditor/Private/SMaterialEditorStatsWidget.cpp, строка 167 · function

```
FSlateColor SMaterialStatsViewRow::GetColorForCell(const FName Name) const
```

AST · строки 167–170

```
169 Возвращает FStyleColors::Foreground
```

<a id="sym-1059273"></a>

## SMaterialStatsViewRow::GetHAlignForCell

Source/Editor/MaterialEditor/Private/SMaterialEditorStatsWidget.cpp, строка 172 · function

```
EHorizontalAlignment SMaterialStatsViewRow::GetHAlignForCell(const FName Name) const
```

AST · строки 172–187

```
174 Объявляет — EHorizontalAlignment Align = HAlign_Center;
176 Объявляет — auto StatsPtr = MaterialStatsWPtr.Pin();
177 Если (StatsPtr.IsValid() && PtrRowID.IsValid())
179   Объявляет — const int32 RowID = *PtrRowID;
181   Объявляет — const auto Cell = StatsPtr->GetStatsGrid()->GetCell(RowID, Name);
183   Записывает в Align значение Cell->GetHorizontalAlignment()
186 Возвращает Align
```

<a id="sym-1059274"></a>

## SMaterialStatsViewRow::GetVAlignForCell

Source/Editor/MaterialEditor/Private/SMaterialEditorStatsWidget.cpp, строка 189 · function

```
EVerticalAlignment SMaterialStatsViewRow::GetVAlignForCell(const FName Name) const
```

AST · строки 189–204

```
191 Объявляет — EVerticalAlignment Align = VAlign_Center;
193 Объявляет — auto StatsPtr = MaterialStatsWPtr.Pin();
194 Если (StatsPtr.IsValid() && PtrRowID.IsValid())
196   Объявляет — const int32 RowID = *PtrRowID;
198   Объявляет — const auto Cell = StatsPtr->GetStatsGrid()->GetCell(RowID, Name);
200   Записывает в Align значение Cell->GetVerticalAlignment()
203 Возвращает Align
```

<a id="sym-1059275"></a>

## SMaterialEditorStatsWidget::GetColumnSize

Source/Editor/MaterialEditor/Private/SMaterialEditorStatsWidget.cpp, строка 206 · function

```
float SMaterialEditorStatsWidget::GetColumnSize(const FName ColumnName) const
```

AST · строки 206–251

```
208 Объявляет — float ColumnSize = ColumnSizeSmall;
210 Если (ColumnName == FMaterialStatsGrid::DescriptorColumnName)
212   Записывает в ColumnSize значение ColumnSizeMedium
214 Иначе
214   Если (ColumnName == FMaterialStatsGrid::ShaderColumnName)
216     Записывает в ColumnSize значение ColumnSizeLarge
218   Иначе
218     Если (ColumnName == FMaterialStatsGrid::ShaderStatisticColumnName)
220       Записывает в ColumnSize значение ColumnSizeMedium
222     Иначе
224       Объявляет — auto StatsPtr = MaterialStatsWPtr.Pin();
225       Если (StatsPtr.IsValid())
227         Объявляет — TSharedRef<FSlateFontMeasure> FontMeasureService = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
228         Объявляет — FSlateFontInfo FontInfo = FAppStyle::GetFontStyle(BoldFontStyle);
230         Объявляет — auto ArrRowIds = *StatsPtr->GetStatsGrid()->GetGridRowIDs();
232         Цикл — for (int32 i = 0; i < ArrRowIds.Num(); ++i)
234           Если (ArrRowIds[i].IsValid())
236             Объявляет — const auto Cell = StatsPtr->GetStatsGrid()->GetCell(*ArrRowIds[i], ColumnName);
238             Объявляет — const FString Content = Cell->GetCellContent();
239             Объявляет — const FSlateBrush* Icon = SMaterialStatsViewRow::GetIconForCell(Cell->GetIcon());
241             Объявляет — FVector2D FontMeasure = FontMeasureService->Measure(Content, FontInfo);
242             Объявляет — const float IconSize = Icon != nullptr ? Icon->GetImageSize().X : 0.0f;
244             Записывает в ColumnSize значение FMath::Clamp(FontMeasure.X + IconSize, ColumnSize, ColumnSizeExtraLarge)
250 Возвращает ColumnSize
```

<a id="sym-1059276"></a>

## SMaterialEditorStatsWidget::CreateColumnArgs

Source/Editor/MaterialEditor/Private/SMaterialEditorStatsWidget.cpp, строка 253 · function

```
SHeaderRow::FColumn::FArguments SMaterialEditorStatsWidget::CreateColumnArgs(const FName ColumnName)
```

AST · строки 253–280

```
255 Объявляет — FSlateColor Color = FStyleColors::AccentGreen;
256 Объявляет — FString Content;
257 Объявляет — FString ContentLong;
258 Объявляет — auto StatsPtr = MaterialStatsWPtr.Pin();
259 Если (StatsPtr.IsValid())
261   Записывает в Content значение StatsPtr->GetStatsGrid()->GetColumnContent(ColumnName)
262   Записывает в ContentLong значение StatsPtr->GetStatsGrid()->GetColumnContentLong(ColumnName)
263   Записывает в Color значение StatsPtr->GetStatsGrid()->GetColumnColor(ColumnName)
266 Объявляет — const auto ColumnArgs = SHeaderRow::Column(ColumnName) .DefaultLabel(FText::FromString(Content)) .HAlignHeader(EHorizontalAlignment::HAlign_Center) .ManualWidth(this, &SMaterialEditorStatsWidget::GetColumnSize, ColumnName) .HeaderContent() [ SNew(STextBlock) .Margin(4.0f) .ColorAndOpacity(Color) .Text(FText::FromString(Content)) .ToolTipText(FText::FromString(ContentLong)) ];
279 Возвращает ColumnArgs
```

<a id="sym-1059277"></a>

## SMaterialEditorStatsWidget::InsertColumnAfter

Source/Editor/MaterialEditor/Private/SMaterialEditorStatsWidget.cpp, строка 282 · function

```
void SMaterialEditorStatsWidget::InsertColumnAfter(const FName ColumnName,const FName PreviousColumn)
```

AST · строки 282–304

```
284 Объявляет — int32 InsertIndex = -1;
286 Объявляет — auto& ColumnArray = PlatformColumnHeader->GetColumns();
287 Объявляет — auto Iterator = ColumnArray.CreateConstIterator();
288 Цикл с условием — while (Iterator)
290   Если (Iterator->ColumnId == PreviousColumn)
292     Записывает в InsertIndex значение Iterator.GetIndex() + 1
293     Выходит из ближайшего цикла или switch — break;
296   Операция — ++Iterator
299 Если (InsertIndex != -1)
301   Объявляет — const auto Column = CreateColumnArgs(ColumnName);
302   Вызывает PlatformColumnHeader->InsertColumn(Column, InsertIndex)
```

<a id="sym-1059278"></a>

## SMaterialEditorStatsWidget::AddColumn

Source/Editor/MaterialEditor/Private/SMaterialEditorStatsWidget.cpp, строка 306 · function

```
void SMaterialEditorStatsWidget::AddColumn(const FName ColumnName)
```

AST · строки 306–310

```
308 Объявляет — const auto Column = CreateColumnArgs(ColumnName);
309 Вызывает PlatformColumnHeader->AddColumn(Column)
```

<a id="sym-1059279"></a>

## SMaterialEditorStatsWidget::RemoveColumn

Source/Editor/MaterialEditor/Private/SMaterialEditorStatsWidget.cpp, строка 312 · function

```
void SMaterialEditorStatsWidget::RemoveColumn(const FName ColumnName)
```

Передаёт управление PlatformColumnHeader->RemoveColumn с аргументами ColumnName. Сам вызов записан как отдельная инструкция.

AST · строки 312–315

```
314 Вызывает PlatformColumnHeader->RemoveColumn(ColumnName)
```

<a id="sym-1059280"></a>

## SMaterialEditorStatsWidget::RebuildColumns

Source/Editor/MaterialEditor/Private/SMaterialEditorStatsWidget.cpp, строка 317 · function

```
void SMaterialEditorStatsWidget::RebuildColumns()
```

AST · строки 317–336

```
319 Вызывает PlatformColumnHeader->ClearColumns()
321 Объявляет — auto StatsManager = MaterialStatsWPtr.Pin();
322 Если (StatsManager.IsValid())
324   Объявляет — auto Grid = StatsManager->GetStatsGrid();
326   Если (Grid.IsValid())
328     Объявляет — auto ColumnNames = Grid->GetVisibleColumnNames();
330     Цикл — for (int32 i = 0; i < ColumnNames.Num(); ++i)
332       Вызывает AddColumn(ColumnNames[i])
```

<a id="sym-1059281"></a>

## SMaterialEditorStatsWidget::CountSubPlatforms

Source/Editor/MaterialEditor/Private/SMaterialEditorStatsWidget.cpp, строка 338 · function

```
uint32 SMaterialEditorStatsWidget::CountSubPlatforms(EPlatformCategoryType Category) const
```

AST · строки 338–370

```
340 Объявляет — uint32 PlatformCount = 0;
341 Объявляет — const auto StatsPtr = MaterialStatsWPtr.Pin();
343 Если (!StatsPtr.IsValid())
345   Возвращает 0
348 Объявляет — auto& PlatformsDB = StatsPtr->GetPlatformsTypeDB();
349 Объявляет — auto* ArrPlaformsPtr = PlatformsDB.Find(Category);
350 Если (ArrPlaformsPtr == nullptr)
352   Возвращает 0
355 Объявляет — auto& ArrPlatforms = *ArrPlaformsPtr;
357 Цикл — for (int32 i = 0; i < ArrPlatforms.Num(); ++i)
359   Объявляет — auto PlatformPtr = ArrPlatforms[i];
360   Если (!PlatformPtr.IsValid())
362     Переходит к следующей итерации — continue;
365   Операция — PlatformCount++
368 Возвращает PlatformCount
```

<a id="sym-1059282"></a>

## SMaterialEditorStatsWidget::CreatePlatformMenus

Source/Editor/MaterialEditor/Private/SMaterialEditorStatsWidget.cpp, строка 372 · function

```
void SMaterialEditorStatsWidget::CreatePlatformMenus(FMenuBuilder & Builder,EPlatformCategoryType Category)
```

AST · строки 372–443

```
374 Объявляет — const auto StatsPtr = MaterialStatsWPtr.Pin();
376 Если (!StatsPtr.IsValid())
378   Завершает вызов без значения
381 Объявляет — auto& PlatformsDB = StatsPtr->GetPlatformsTypeDB();
382 Объявляет — auto* ArrPlaformsPtr = PlatformsDB.Find(Category);
383 Если (ArrPlaformsPtr == nullptr)
385   Завершает вызов без значения
388 Объявляет — auto& ArrPlatforms = *ArrPlaformsPtr;
390 Цикл — for (int32 i = 0; i < ArrPlatforms.Num(); ++i)
392   Объявляет — auto PlatformPtr = ArrPlatforms[i];
393   Если (!PlatformPtr.IsValid())
395     Переходит к следующей итерации — continue;
398   Объявляет — const FName PlatformName = PlatformPtr->GetPlatformName();
401   Объявляет — auto Lamda_PlatformCheckState = [PlatformPtr = PlatformPtr]() { if (PlatformPtr.IsValid()) { return PlatformPtr->IsPresentInGrid() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; } return ECheckBoxState::Unchecked; };
412   Объявляет — auto Lamda_PlatformEnableState = [PlatformPtr = PlatformPtr]() { return PlatformPtr.IsValid() && !PlatformPtr->IsAlwaysOn() && PlatformPtr->IsStatsGridPresenceAllowed(); };
418   Объявляет — auto Lamda_PlatformFlipState = [WidgetPtr = this, PlatformPtr = PlatformPtr](const ECheckBoxState NewState) { auto MaterialStats = WidgetPtr->MaterialStatsWPtr.Pin(); if (PlatformPtr.IsValid() && MaterialStats.IsValid()) { MaterialStats->SwitchShaderPlatformUseStats(PlatformPtr->GetPlatformShaderType()); WidgetPtr->OnColumnNumChanged(); } WidgetPtr->RequestRefresh(); };
430   Объявляет — auto PlatformWidget = SNew(SCheckBox) .OnCheckStateChanged_Lambda(Lamda_PlatformFlipState) .IsChecked_Lambda(Lamda_PlatformCheckState) .IsEnabled_Lambda(Lamda_PlatformEnableState) .Content() [ SNew(STextBlock) .Text(FText::FromName(PlatformName)) .Margin(FMargin(2.0f, 2.0f, 4.0f, 2.0f)) ];
441   Вызывает Builder.AddMenuEntry(FUIAction(), PlatformWidget)
```

<a id="sym-1059283"></a>

## SMaterialEditorStatsWidget::CreatePlatformMenus::__anona81652370102

Source/Editor/MaterialEditor/Private/SMaterialEditorStatsWidget.cpp, строка 402 · function

```
SMaterialEditorStatsWidget::CreatePlatformMenus::__anona81652370102()
```

Лямбда AST · строки 402–409

```
401 Захват лямбды — [PlatformPtr = PlatformPtr]
403 Если (PlatformPtr.IsValid())
405   Возвращает PlatformPtr->IsPresentInGrid() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
408 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-1059284"></a>

## SMaterialEditorStatsWidget::CreatePlatformMenus::__anona81652370202

Source/Editor/MaterialEditor/Private/SMaterialEditorStatsWidget.cpp, строка 413 · function

```
SMaterialEditorStatsWidget::CreatePlatformMenus::__anona81652370202()
```

Лямбда AST · строки 413–415

```
412 Захват лямбды — [PlatformPtr = PlatformPtr]
414 Возвращает PlatformPtr.IsValid() && !PlatformPtr->IsAlwaysOn() && PlatformPtr->IsStatsGridPresenceAllowed()
```

<a id="sym-1059285"></a>

## SMaterialEditorStatsWidget::CreatePlatformMenus::__anona81652370302

Source/Editor/MaterialEditor/Private/SMaterialEditorStatsWidget.cpp, строка 419 · function

```
SMaterialEditorStatsWidget::CreatePlatformMenus::__anona81652370302(const ECheckBoxState NewState)
```

Лямбда AST · строки 419–428

```
418 Захват лямбды — [WidgetPtr = this, PlatformPtr = PlatformPtr]
420 Объявляет — auto MaterialStats = WidgetPtr->MaterialStatsWPtr.Pin();
421 Если (PlatformPtr.IsValid() && MaterialStats.IsValid())
423   Вызывает MaterialStats->SwitchShaderPlatformUseStats(PlatformPtr->GetPlatformShaderType())
424   Вызывает WidgetPtr->OnColumnNumChanged()
427 Вызывает WidgetPtr->RequestRefresh()
```

<a id="sym-1059286"></a>

## SMaterialEditorStatsWidget::CreatePlatformCategoryMenus

Source/Editor/MaterialEditor/Private/SMaterialEditorStatsWidget.cpp, строка 445 · function

```
void SMaterialEditorStatsWidget::CreatePlatformCategoryMenus(FMenuBuilder & Builder)
```

AST · строки 445–459

```
447 Цикл — for (int32 i = 0; i < (int32)EPlatformCategoryType::Num; ++i)
449   Объявляет — const EPlatformCategoryType PlatformType = static_cast<EPlatformCategoryType>(i);
451   Если (CountSubPlatforms(PlatformType) > 0)
453     Объявляет — auto PlatformTypeWidget = SNew(STextBlock) .Text(FText::FromString(FMaterialStatsUtils::GetPlatformTypeName(PlatformType)));
456     Вызывает Builder.AddSubMenu(PlatformTypeWidget, FNewMenuDelegate::CreateSP(this, &SMaterialEditorStatsWidget::CreatePlatformMenus, PlatformType))
```

<a id="sym-1059287"></a>

## SMaterialEditorStatsWidget::OnFlipQualityState

Source/Editor/MaterialEditor/Private/SMaterialEditorStatsWidget.cpp, строка 461 · function

```
void SMaterialEditorStatsWidget::OnFlipQualityState(const ECheckBoxState NewState,const EMaterialQualityLevel::Type QualityLevel)
```

AST · строки 461–474

```
463 Объявляет — auto StatsPtr = MaterialStatsWPtr.Pin();
464 Если (StatsPtr.IsValid())
466   Вызывает StatsPtr->SwitchStatsQualityFlag(QualityLevel)
468   Вызывает StatsPtr->GetStatsGrid()->OnQualitySettingChanged(QualityLevel)
470   Вызывает OnColumnNumChanged()
472   Вызывает RequestRefresh()
```

<a id="sym-1059288"></a>

## SMaterialEditorStatsWidget::CreateQualityMenus

Source/Editor/MaterialEditor/Private/SMaterialEditorStatsWidget.cpp, строка 476 · function

```
void SMaterialEditorStatsWidget::CreateQualityMenus(FMenuBuilder & Builder)
```

AST · строки 476–513

```
478 Цикл — for (int32 i = 0; i < EMaterialQualityLevel::Num; ++i)
480   Объявляет — auto QualityLevel = static_cast<EMaterialQualityLevel::Type>(i);
482   Объявляет — auto Lamda_QualityCheckState = [QualityType = (EMaterialQualityLevel::Type)i, MaterialStatsWPtr = MaterialStatsWPtr]() { const auto StatsPtr = MaterialStatsWPtr.Pin(); if (StatsPtr.IsValid()) { return StatsPtr->GetStatsQualityFlag(QualityType) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; } return ECheckBoxState::Unchecked; };
493   Объявляет — auto Lamba_QualityCheckAlwaysOn = [QualityType = (EMaterialQualityLevel::Type)i, MaterialStatsWPtr = MaterialStatsWPtr]() { const auto StatsPtr = MaterialStatsWPtr.Pin(); return StatsPtr.IsValid() && !StatsPtr->GetStatsQualityFlagAlwaysOn(QualityType); };
499   Объявляет — const FText QualitySettingName = FText::FromString(FMaterialStatsUtils::MaterialQualityToString(QualityLevel));
501   Объявляет — auto QualityWidget = SNew(SCheckBox) .OnCheckStateChanged(this, &SMaterialEditorStatsWidget::OnFlipQualityState, QualityLevel) .IsChecked_Lambda(Lamda_QualityCheckState) .IsEnabled_Lambda(Lamba_QualityCheckAlwaysOn) .Content() [ SNew(STextBlock) .Text(QualitySettingName) ];
511   Вызывает Builder.AddMenuEntry(FUIAction(), QualityWidget)
```

<a id="sym-1059289"></a>

## SMaterialEditorStatsWidget::CreateQualityMenus::__anona81652370402

Source/Editor/MaterialEditor/Private/SMaterialEditorStatsWidget.cpp, строка 483 · function

```
SMaterialEditorStatsWidget::CreateQualityMenus::__anona81652370402()
```

Лямбда AST · строки 483–491

```
482 Захват лямбды — [QualityType = (EMaterialQualityLevel::Type)i, MaterialStatsWPtr = MaterialStatsWPtr]
484 Объявляет — const auto StatsPtr = MaterialStatsWPtr.Pin();
485 Если (StatsPtr.IsValid())
487   Возвращает StatsPtr->GetStatsQualityFlag(QualityType) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
490 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-1059290"></a>

## SMaterialEditorStatsWidget::CreateQualityMenus::__anona81652370502

Source/Editor/MaterialEditor/Private/SMaterialEditorStatsWidget.cpp, строка 494 · function

```
SMaterialEditorStatsWidget::CreateQualityMenus::__anona81652370502()
```

Лямбда AST · строки 494–497

```
493 Захват лямбды — [QualityType = (EMaterialQualityLevel::Type)i, MaterialStatsWPtr = MaterialStatsWPtr]
495 Объявляет — const auto StatsPtr = MaterialStatsWPtr.Pin();
496 Возвращает StatsPtr.IsValid() && !StatsPtr->GetStatsQualityFlagAlwaysOn(QualityType)
```

<a id="sym-1059291"></a>

## SMaterialEditorStatsWidget::MaterialStatsDerivedMIOptionToDescription

Source/Editor/MaterialEditor/Private/SMaterialEditorStatsWidget.cpp, строка 515 · function

```
FText SMaterialEditorStatsWidget::MaterialStatsDerivedMIOptionToDescription(const EMaterialStatsDerivedMIOption Option)
```

AST · строки 515–525

```
517 Операция — static_assert(static_cast<int32>(EMaterialStatsDerivedMIOption::InvalidOrMax) == 3, "Not all cases are handled in switch below!?");
518 Выбор ветви — switch (Option)
520   Ветка EMaterialStatsDerivedMIOption::Ignore
520     Возвращает LOCTEXT("MaterialPlatformStats_IgnoreMIs", "Ignore derived material instances")
521   Ветка EMaterialStatsDerivedMIOption::CompileOnly
521     Возвращает LOCTEXT("MaterialPlatformStats_CompileMIs", "Compile derived material instances")
522   Ветка EMaterialStatsDerivedMIOption::ShowStats
522     Возвращает LOCTEXT("MaterialPlatformStats_ShowMIs", "Show stats for derived material instances")
523   Ветка default
523     Возвращает LOCTEXT("InvalidOrMax", "InvalidOrMax")
```

<a id="sym-1059292"></a>

## SMaterialEditorStatsWidget::CreateDerivedMaterialsMenu

Source/Editor/MaterialEditor/Private/SMaterialEditorStatsWidget.cpp, строка 527 · function

```
void SMaterialEditorStatsWidget::CreateDerivedMaterialsMenu(class FMenuBuilder & Builder)
```

AST · строки 527–574

```
529 Вызывает DerivedMaterialInstancesComboBoxItems.SetNum(static_cast<int32>(EMaterialStatsDerivedMIOption::InvalidOrMax))
530 Объявляет — auto AddOption = [&](EMaterialStatsDerivedMIOption Option) { DerivedMaterialInstancesComboBoxItems[static_cast<int32>(Option)] = MakeShared<EMaterialStatsDerivedMIOption>(Option); };
534 Если (bAllowIgnoringCompilationErrors)
536   Вызывает AddOption(EMaterialStatsDerivedMIOption::Ignore)
538 Вызывает AddOption(EMaterialStatsDerivedMIOption::CompileOnly)
539 Вызывает AddOption(EMaterialStatsDerivedMIOption::ShowStats)
541 Объявляет — auto PlatformWidget = SNew(SComboBox<TSharedPtr<EMaterialStatsDerivedMIOption>>) .OptionsSource(&DerivedMaterialInstancesComboBoxItems) .OnGenerateWidget_Lambda([](TSharedPtr<EMaterialStatsDerivedMIOption> Option) { return SNew(STextBlock) .Text(Option.IsValid() ? MaterialStatsDerivedMIOptionToDescription(*Option) : MaterialStatsDerivedMIOptionToDescription(EMaterialStatsDerivedMIOption::InvalidOrMax)); }) .OnSelectionChanged_Lambda([WidgetPtr = this](TSharedPtr<EMaterialStatsDerivedMIOption> Option, ESelectInfo::Type InSelectType) { auto MaterialStats = WidgetPtr->MaterialStatsWPtr.Pin(); if (MaterialStats.IsValid() && Option.IsValid()) { MaterialStats->SetMaterialStatsDerivedMIOption(*Option); } }) [ SNew(STextBlock) .Text_Lambda([WidgetPtr = this]() { auto MaterialStats = WidgetPtr->MaterialStatsWPtr.Pin(); if (MaterialStats.IsValid()) { return MaterialStatsDerivedMIOptionToDescription(MaterialStats->GetMaterialStatsDerivedMIOption()); } else { return MaterialStatsDerivedMIOptionToDescription(EMaterialStatsDerivedMIOption::InvalidOrMax); } }) ] ;
573 Вызывает Builder.AddMenuEntry(FUIAction(), PlatformWidget)
```

<a id="sym-1059293"></a>

## SMaterialEditorStatsWidget::CreateDerivedMaterialsMenu::__anona81652370602

Source/Editor/MaterialEditor/Private/SMaterialEditorStatsWidget.cpp, строка 531 · function

```
SMaterialEditorStatsWidget::CreateDerivedMaterialsMenu::__anona81652370602(EMaterialStatsDerivedMIOption Option)
```

Лямбда AST · строки 531–533

```
530 Захват лямбды — [&]
532 Записывает в DerivedMaterialInstancesComboBoxItems[static_cast<int32>(Option)] значение MakeShared<EMaterialStatsDerivedMIOption>(Option)
```

<a id="sym-1059294"></a>

## SMaterialEditorStatsWidget::CreateDerivedMaterialsMenu::__anona81652370702

Source/Editor/MaterialEditor/Private/SMaterialEditorStatsWidget.cpp, строка 544 · function

```
SMaterialEditorStatsWidget::CreateDerivedMaterialsMenu::__anona81652370702(TSharedPtr<EMaterialStatsDerivedMIOption> Option)
```

Лямбда AST · строки 544–547

```
543 Захват лямбды — []
545 Возвращает SNew(STextBlock) .Text(Option.IsValid() ? MaterialStatsDerivedMIOptionToDescription(*Option) : MaterialStatsDerivedMIOptionToDescription(EMaterialStatsDerivedMIOption::InvalidOrMax))
```

<a id="sym-1059295"></a>

## SMaterialEditorStatsWidget::CreateDerivedMaterialsMenu::__anona81652370802

Source/Editor/MaterialEditor/Private/SMaterialEditorStatsWidget.cpp, строка 549 · function

```
SMaterialEditorStatsWidget::CreateDerivedMaterialsMenu::__anona81652370802(TSharedPtr<EMaterialStatsDerivedMIOption> Option, ESelectInfo::Type InSelectType)
```

Лямбда AST · строки 549–555

```
548 Захват лямбды — [WidgetPtr = this]
550 Объявляет — auto MaterialStats = WidgetPtr->MaterialStatsWPtr.Pin();
551 Если (MaterialStats.IsValid() && Option.IsValid())
553   Вызывает MaterialStats->SetMaterialStatsDerivedMIOption(*Option)
```

<a id="sym-1059296"></a>

## SMaterialEditorStatsWidget::CreateDerivedMaterialsMenu::__anona81652370902

Source/Editor/MaterialEditor/Private/SMaterialEditorStatsWidget.cpp, строка 559 · function

```
SMaterialEditorStatsWidget::CreateDerivedMaterialsMenu::__anona81652370902()
```

Лямбда AST · строки 559–569

```
558 Захват лямбды — [WidgetPtr = this]
560 Объявляет — auto MaterialStats = WidgetPtr->MaterialStatsWPtr.Pin();
561 Если (MaterialStats.IsValid())
563   Возвращает MaterialStatsDerivedMIOptionToDescription(MaterialStats->GetMaterialStatsDerivedMIOption())
565 Иначе
567   Возвращает MaterialStatsDerivedMIOptionToDescription(EMaterialStatsDerivedMIOption::InvalidOrMax)
```

<a id="sym-1059297"></a>

## SMaterialEditorStatsWidget::CreateGlobalQualityMenu

Source/Editor/MaterialEditor/Private/SMaterialEditorStatsWidget.cpp, строка 576 · function

```
void SMaterialEditorStatsWidget::CreateGlobalQualityMenu(class FMenuBuilder & Builder)
```

AST · строки 576–582

```
578 Объявляет — auto GlobalQualityWidget = SNew(STextBlock) .Text(LOCTEXT("GlobalQualitySettings", "Global Quality Settings"));
581 Вызывает Builder.AddSubMenu(GlobalQualityWidget, FNewMenuDelegate::CreateSP(this, &SMaterialEditorStatsWidget::CreateQualityMenus))
```

<a id="sym-1059298"></a>

## SMaterialEditorStatsWidget::GetSettingsButtonContent

Source/Editor/MaterialEditor/Private/SMaterialEditorStatsWidget.cpp, строка 584 · function

```
TSharedRef<SWidget> SMaterialEditorStatsWidget::GetSettingsButtonContent()
```

AST · строки 584–598

```
586 Объявляет — FMenuBuilder Builder(false, nullptr);
588 Вызывает CreatePlatformCategoryMenus(Builder)
589 Если (bShowMaterialInstancesMenu)
591   Вызывает Builder.AddMenuSeparator()
592   Вызывает CreateDerivedMaterialsMenu(Builder)
594 Вызывает Builder.AddMenuSeparator()
595 Вызывает CreateGlobalQualityMenu(Builder)
597 Возвращает Builder.MakeWidget()
```

<a id="sym-1059299"></a>

## SMaterialEditorStatsWidget::BuildMessageArea

Source/Editor/MaterialEditor/Private/SMaterialEditorStatsWidget.cpp, строка 600 · function

```
TSharedPtr<SWidget> SMaterialEditorStatsWidget::BuildMessageArea()
```

AST · строки 600–607

```
602 Записывает в MessageBoxWidget значение SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight()
606 Возвращает MessageBoxWidget
```

<a id="sym-1059300"></a>

## SMaterialEditorStatsWidget::AddMessage

Source/Editor/MaterialEditor/Private/SMaterialEditorStatsWidget.cpp, строка 609 · function

```
void SMaterialEditorStatsWidget::AddMessage(const FString & Message,const bool bIsError)
```

AST · строки 609–639

```
611 Операция — MessageBoxWidget->AddSlot() .AutoHeight() .Padding(2.5, 2.5) [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush(TEXT("Brushes.Recessed"))) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SImage) .Image(FAppStyle::GetBrush(bIsError ? "MessageLog.Error" : "MessageLog.Warning")) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SEditableText) .Style(FAppStyle::Get(), TEXT("RichTextBlock.Bold")) .ColorAndOpacity(bIsError ? FStyleColors::Error : FStyleColors::Warning) .Text(FText::FromString(Message)) .ToolTipText(FText::FromString(Message)) .IsReadOnly(true) ] ] ]
```

<a id="sym-1059301"></a>

## SMaterialEditorStatsWidget::ClearMessages

Source/Editor/MaterialEditor/Private/SMaterialEditorStatsWidget.cpp, строка 641 · function

```
void SMaterialEditorStatsWidget::ClearMessages()
```

Передаёт управление MessageBoxWidget->ClearChildren без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 641–644

```
643 Вызывает MessageBoxWidget->ClearChildren()
```

<a id="sym-1059302"></a>

## SMaterialEditorStatsWidget::OnButtonClick

Source/Editor/MaterialEditor/Private/SMaterialEditorStatsWidget.cpp, строка 646 · function

```
FReply SMaterialEditorStatsWidget::OnButtonClick(EAppReturnType::Type ButtonID)
```

AST · строки 646–658

```
648 Объявляет — auto MaterialStats = MaterialStatsWPtr.Pin();
649 Если (!MaterialStats.IsValid())
651   Возвращает FReply::Handled()
654 Объявляет — FString ShadersStats = MaterialStats->GetShadersStats();
655 Вызывает FPlatformApplicationMisc::ClipboardCopy(*ShadersStats)
657 Возвращает FReply::Handled()
```

<a id="sym-1059303"></a>

## SMaterialEditorStatsWidget::Construct

Source/Editor/MaterialEditor/Private/SMaterialEditorStatsWidget.cpp, строка 660 · function

```
void SMaterialEditorStatsWidget::Construct(const FArguments & InArgs)
```

AST · строки 660–797

```
662 Записывает в MaterialStatsWPtr значение InArgs._MaterialStatsWPtr
663 Записывает в bShowMaterialInstancesMenu значение InArgs._ShowMaterialInstancesMenu
664 Записывает в bAllowIgnoringCompilationErrors значение InArgs._AllowIgnoringCompilationErrors
666 Объявляет — const auto StatsPtr = MaterialStatsWPtr.Pin();
668 Если (!StatsPtr.IsValid())
670   Завершает вызов без значения
673 Объявляет — auto MessageArea = BuildMessageArea();
675 Вызывает SetVisibility(EVisibility::SelfHitTestInvisible)
678 Записывает в PlatformColumnHeader значение SNew(SHeaderRow)
679 Вызывает RebuildColumns()
681 Объявляет — const auto VerticalScrollbar = SNew(SScrollBar) .Orientation(Orient_Vertical) .Thickness(FVector2D(11.0f, 11.0f));
685 Объявляет — const auto HorizontalScrollbar = SNew(SScrollBar) .Orientation(Orient_Horizontal) .Thickness(FVector2D(11.0f, 11.0f));
689 Операция — this->ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() // this will contain the tool bar .Padding(0.0f) .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1.0) [ SNullWidget::NullWidget ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .HAlign(HAlign_Center) .ContentPadding(0) .Text(LOCTEXT("CopyStats", "CopyStats")) .ToolTipText(LOCTEXT("CopyStatsTooltip", "Copy all stats to the clipboard")) .OnClicked(this, &SMaterialEditorStatsWidget::OnButtonClick, EAppReturnType::Cancel) ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(SComboButton) .ComboButtonStyle(FAppStyle::Get(), "SimpleComboButton") .ForegroundColor(FSlateColor::UseStyle()) .ContentPadding(0) .OnGetMenuContent(this, &SMaterialEditorStatsWidget::GetSettingsButtonContent) .HasDownArrow(true) .ButtonContent() [ SNew(SHorizontalBox) // Icon + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("LevelEditor.GameSettings")) ] // Text + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(2, 0, 2, 0) [ SNew(STextBlock) .Text(LOCTEXT("SettingsButton", "Settings")) ] ] ] ] + SVerticalBox::Slot() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush(TEXT("Brushes.Recessed"))) .Padding(0.0f) .HAlign(HAlign_Fill) [ SNew(SScrollBox) .Orientation(Orient_Vertical) .ExternalScrollbar(VerticalScrollbar) + SScrollBox::Slot() [ SNew(SBorder) .Padding(0.0f) .HAlign(HAlign_Fill) .BorderImage(FAppStyle::Get().GetBrush(TEXT("Brushes.Recessed"))) [ MessageArea.ToSharedRef() ] ] + SScrollBox::Slot() [ SNew(SScrollBox) .Orientation(Orient_Horizontal) .ExternalScrollbar(HorizontalScrollbar) + SScrollBox::Slot() [ SAssignNew(MaterialInfoList, SListView<TSharedPtr<int32>>) .ExternalScrollbar(VerticalScrollbar) .ListItemsSource(StatsPtr->GetStatsGrid()->GetGridRowIDs()) .OnGenerateRow(this, &SMaterialEditorStatsWidget::MakeMaterialInfoWidget) .Visibility(EVisibility::Visible) .SelectionMode(ESelectionMode::Single) .HeaderRow(PlatformColumnHeader) ] ] ] ] + SHorizontalBox::Slot() .AutoWidth() [ VerticalScrollbar ] ] + SVerticalBox::Slot() .AutoHeight() [ HorizontalScrollbar ] ]
```

<a id="sym-1059304"></a>

## SMaterialEditorStatsWidget::MakeMaterialInfoWidget

Source/Editor/MaterialEditor/Private/SMaterialEditorStatsWidget.cpp, строка 799 · function

```
TSharedRef<ITableRow> SMaterialEditorStatsWidget::MakeMaterialInfoWidget(const TSharedPtr<int32> PtrRowID,const TSharedRef<STableViewBase> & OwnerTable) const
```

AST · строки 799–804

```
801 Возвращает SNew(SMaterialStatsViewRow, OwnerTable) .PtrRowID(PtrRowID) .MaterialStatsWPtr(MaterialStatsWPtr)
```

<a id="sym-1059305"></a>

## SMaterialEditorStatsWidget::RequestRefresh

Source/Editor/MaterialEditor/Private/SMaterialEditorStatsWidget.cpp, строка 806 · function

```
void SMaterialEditorStatsWidget::RequestRefresh()
```

Передаёт управление MaterialInfoList->RequestListRefresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 806–809

```
808 Вызывает MaterialInfoList->RequestListRefresh()
```

<a id="sym-1059306"></a>

## SMaterialEditorStatsWidget::GetRegularFontStyleName

Source/Editor/MaterialEditor/Private/SMaterialEditorStatsWidget.cpp, строка 811 · function

```
FName SMaterialEditorStatsWidget::GetRegularFontStyleName()
```

AST · строки 811–814

```
813 Возвращает RegularFontStyle
```

<a id="sym-1059307"></a>

## SMaterialEditorStatsWidget::GetBoldFontStyleName

Source/Editor/MaterialEditor/Private/SMaterialEditorStatsWidget.cpp, строка 816 · function

```
FName SMaterialEditorStatsWidget::GetBoldFontStyleName()
```

AST · строки 816–819

```
818 Возвращает BoldFontStyle
```

<a id="sym-1059308"></a>

## SMaterialEditorStatsWidget::OnColumnNumChanged

Source/Editor/MaterialEditor/Private/SMaterialEditorStatsWidget.cpp, строка 821 · function

```
void SMaterialEditorStatsWidget::OnColumnNumChanged()
```

AST · строки 821–829

```
823 Объявляет — auto StatsPtr = MaterialStatsWPtr.Pin();
824 Если (StatsPtr.IsValid() && StatsPtr->GetStatsGrid().IsValid())
826   Вызывает StatsPtr->GetStatsGrid()->OnColumnNumChanged()
827   Вызывает RebuildColumns()
```

<a id="sym-1059309"></a>

## SMaterialEditorStatsWidget::SLATE_BEGIN_ARGS

Source/Editor/MaterialEditor/Private/SMaterialEditorStatsWidget.h, строка 20 · function

```
SMaterialEditorStatsWidget::SLATE_BEGIN_ARGS(SMaterialEditorStatsWidget)
```

AST · строки 20–24

```
21 Инициализирует — : _MaterialStatsWPtr(nullptr) , _ShowMaterialInstancesMenu(true) , _AllowIgnoringCompilationErrors(true)
24 Пустое тело функции.
```

<a id="sym-1059310"></a>

## SMaterialEditorStatsWidget::SLATE_ARGUMENT

Source/Editor/MaterialEditor/Private/SMaterialEditorStatsWidget.h, строка 26 · prototype

```
SMaterialEditorStatsWidget::SLATE_ARGUMENT(TWeakPtr<FMaterialStats>,MaterialStatsWPtr)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1059311"></a>

## SMaterialEditorStatsWidget::MakeMaterialInfoWidget

Source/Editor/MaterialEditor/Private/SMaterialEditorStatsWidget.h, строка 34 · prototype

```
TSharedRef<ITableRow> SMaterialEditorStatsWidget::MakeMaterialInfoWidget(const TSharedPtr<int32> Item,const TSharedRef<STableViewBase> & OwnerTable) const
```

[Разбор связанной реализации](symbols-1060.md#sym-1059304)

Комментарий исходника

```
Callback used to populate SListView
```

<a id="sym-1059312"></a>

## SMaterialEditorStatsWidget::RequestRefresh

Source/Editor/MaterialEditor/Private/SMaterialEditorStatsWidget.h, строка 37 · prototype

```
void SMaterialEditorStatsWidget::RequestRefresh()
```

[Разбор связанной реализации](symbols-1060.md#sym-1059305)

Комментарий исходника

```
Request a refresh of the list view
```

<a id="sym-1059313"></a>

## SMaterialEditorStatsWidget::AddMessage

Source/Editor/MaterialEditor/Private/SMaterialEditorStatsWidget.h, строка 39 · prototype

```
void SMaterialEditorStatsWidget::AddMessage(const FString & Message,const bool bIsError)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059300)

<a id="sym-1059314"></a>

## SMaterialEditorStatsWidget::ClearMessages

Source/Editor/MaterialEditor/Private/SMaterialEditorStatsWidget.h, строка 40 · prototype

```
void SMaterialEditorStatsWidget::ClearMessages()
```

[Разбор связанной реализации](symbols-1060.md#sym-1059301)

<a id="sym-1059315"></a>

## SMaterialEditorStatsWidget::FillWarningMessages

Source/Editor/MaterialEditor/Private/SMaterialEditorStatsWidget.h, строка 42 · prototype

```
void SMaterialEditorStatsWidget::FillWarningMessages()
```

Реализация для этой записи пока не установлена.

<a id="sym-1059316"></a>

## SMaterialEditorStatsWidget::GetRegularFontStyleName

Source/Editor/MaterialEditor/Private/SMaterialEditorStatsWidget.h, строка 44 · prototype

```
FName SMaterialEditorStatsWidget::GetRegularFontStyleName()
```

[Разбор связанной реализации](symbols-1060.md#sym-1059306)

<a id="sym-1059317"></a>

## SMaterialEditorStatsWidget::GetBoldFontStyleName

Source/Editor/MaterialEditor/Private/SMaterialEditorStatsWidget.h, строка 45 · prototype

```
FName SMaterialEditorStatsWidget::GetBoldFontStyleName()
```

[Разбор связанной реализации](symbols-1060.md#sym-1059307)

<a id="sym-1059318"></a>

## SMaterialEditorStatsWidget::OnColumnNumChanged

Source/Editor/MaterialEditor/Private/SMaterialEditorStatsWidget.h, строка 47 · prototype

```
void SMaterialEditorStatsWidget::OnColumnNumChanged()
```

[Разбор связанной реализации](symbols-1060.md#sym-1059308)

<a id="sym-1059319"></a>

## SMaterialEditorStatsWidget::RebuildColumns

Source/Editor/MaterialEditor/Private/SMaterialEditorStatsWidget.h, строка 50 · prototype

```
void SMaterialEditorStatsWidget::RebuildColumns()
```

[Разбор связанной реализации](symbols-1060.md#sym-1059280)

<a id="sym-1059320"></a>

## SMaterialEditorStatsWidget::CountSubPlatforms

Source/Editor/MaterialEditor/Private/SMaterialEditorStatsWidget.h, строка 51 · prototype

```
uint32 SMaterialEditorStatsWidget::CountSubPlatforms(EPlatformCategoryType Category) const
```

[Разбор связанной реализации](symbols-1060.md#sym-1059281)

<a id="sym-1059321"></a>

## SMaterialEditorStatsWidget::AddColumn

Source/Editor/MaterialEditor/Private/SMaterialEditorStatsWidget.h, строка 52 · prototype

```
void SMaterialEditorStatsWidget::AddColumn(const FName ColumnName)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059278)

<a id="sym-1059322"></a>

## SMaterialEditorStatsWidget::InsertColumnAfter

Source/Editor/MaterialEditor/Private/SMaterialEditorStatsWidget.h, строка 53 · prototype

```
void SMaterialEditorStatsWidget::InsertColumnAfter(const FName ColumnName,const FName PreviousColumn)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059277)

<a id="sym-1059323"></a>

## SMaterialEditorStatsWidget::RemoveColumn

Source/Editor/MaterialEditor/Private/SMaterialEditorStatsWidget.h, строка 54 · prototype

```
void SMaterialEditorStatsWidget::RemoveColumn(const FName ColumnName)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059279)

<a id="sym-1059324"></a>

## SMaterialEditorStatsWidget::CreateColumnArgs

Source/Editor/MaterialEditor/Private/SMaterialEditorStatsWidget.h, строка 56 · prototype

```
SHeaderRow::FColumn::FArguments SMaterialEditorStatsWidget::CreateColumnArgs(const FName ColumnName)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059276)

<a id="sym-1059325"></a>

## SMaterialEditorStatsWidget::GetColumnSize

Source/Editor/MaterialEditor/Private/SMaterialEditorStatsWidget.h, строка 58 · prototype

```
float SMaterialEditorStatsWidget::GetColumnSize(const FName ColumnName) const
```

[Разбор связанной реализации](symbols-1060.md#sym-1059275)

<a id="sym-1059326"></a>

## SMaterialEditorStatsWidget::GetSettingsButtonContent

Source/Editor/MaterialEditor/Private/SMaterialEditorStatsWidget.h, строка 60 · prototype

```
TSharedRef<SWidget> SMaterialEditorStatsWidget::GetSettingsButtonContent()
```

[Разбор связанной реализации](symbols-1060.md#sym-1059298)

<a id="sym-1059327"></a>

## SMaterialEditorStatsWidget::CreatePlatformMenus

Source/Editor/MaterialEditor/Private/SMaterialEditorStatsWidget.h, строка 62 · prototype

```
void SMaterialEditorStatsWidget::CreatePlatformMenus(class FMenuBuilder & Builder,EPlatformCategoryType Category)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059282)

<a id="sym-1059328"></a>

## SMaterialEditorStatsWidget::CreatePlatformCategoryMenus

Source/Editor/MaterialEditor/Private/SMaterialEditorStatsWidget.h, строка 63 · prototype

```
void SMaterialEditorStatsWidget::CreatePlatformCategoryMenus(class FMenuBuilder & Builder)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059286)

<a id="sym-1059329"></a>

## SMaterialEditorStatsWidget::MaterialStatsDerivedMIOptionToDescription

Source/Editor/MaterialEditor/Private/SMaterialEditorStatsWidget.h, строка 65 · prototype

```
FText SMaterialEditorStatsWidget::MaterialStatsDerivedMIOptionToDescription(const EMaterialStatsDerivedMIOption Option)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059291)

<a id="sym-1059330"></a>

## SMaterialEditorStatsWidget::CreateQualityMenus

Source/Editor/MaterialEditor/Private/SMaterialEditorStatsWidget.h, строка 67 · prototype

```
void SMaterialEditorStatsWidget::CreateQualityMenus(class FMenuBuilder & Builder)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059288)

<a id="sym-1059331"></a>

## SMaterialEditorStatsWidget::CreateDerivedMaterialsMenu

Source/Editor/MaterialEditor/Private/SMaterialEditorStatsWidget.h, строка 68 · prototype

```
void SMaterialEditorStatsWidget::CreateDerivedMaterialsMenu(class FMenuBuilder & Builder)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059292)

<a id="sym-1059332"></a>

## SMaterialEditorStatsWidget::CreateGlobalQualityMenu

Source/Editor/MaterialEditor/Private/SMaterialEditorStatsWidget.h, строка 69 · prototype

```
void SMaterialEditorStatsWidget::CreateGlobalQualityMenu(class FMenuBuilder & Builder)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059297)

<a id="sym-1059333"></a>

## SMaterialEditorStatsWidget::OnFlipQualityState

Source/Editor/MaterialEditor/Private/SMaterialEditorStatsWidget.h, строка 71 · prototype

```
void SMaterialEditorStatsWidget::OnFlipQualityState(const ECheckBoxState NewState,const EMaterialQualityLevel::Type QualitySetting)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059287)

<a id="sym-1059334"></a>

## SMaterialEditorStatsWidget::BuildMessageArea

Source/Editor/MaterialEditor/Private/SMaterialEditorStatsWidget.h, строка 73 · prototype

```
TSharedPtr<SWidget> SMaterialEditorStatsWidget::BuildMessageArea()
```

[Разбор связанной реализации](symbols-1060.md#sym-1059299)

<a id="sym-1059335"></a>

## SMaterialEditorStatsWidget::OnButtonClick

Source/Editor/MaterialEditor/Private/SMaterialEditorStatsWidget.h, строка 75 · prototype

```
FReply SMaterialEditorStatsWidget::OnButtonClick(EAppReturnType::Type ButtonID)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059302)

<a id="sym-1059336"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Editor/MaterialEditor/Private/SMaterialEditorSubstrateWidget.cpp, строка 23 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogMaterialEditorSubstrateWidget,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1059337"></a>

## SMaterialEditorSubstrateWidget::Construct

Source/Editor/MaterialEditor/Private/SMaterialEditorSubstrateWidget.cpp, строка 25 · function

```
void SMaterialEditorSubstrateWidget::Construct(const FArguments & InArgs,TWeakPtr<IMaterialEditor> InMaterialEditorPtr)
```

AST · строки 25–488

```
27 Записывает в MaterialEditorPtr значение InMaterialEditorPtr
29 Записывает в ButtonApplyToPreview значение SNew(SButton) .HAlign(HAlign_Center) .OnClicked(this, &SMaterialEditorSubstrateWidget::OnButtonApplyToPreview) .Text(LOCTEXT("ButtonApplyToPreview", "Apply to preview"))
34 Записывает в CheckBoxForceFullSimplification значение SNew(SCheckBox) .Padding(5.0f) .ToolTipText(LOCTEXT("CheckBoxForceFullSimplificationToolTip", "This will force full simplification of the material."))
38 Записывает в MaterialBudgetTextBlock значение SNew(STextBlock) .TextStyle(FAppStyle::Get(), "Log.Normal") .ColorAndOpacity(FLinearColor::White) .ShadowColorAndOpacity(FLinearColor::Black) .ShadowOffset(FVector2D::UnitVector) .Text(LOCTEXT("DescriptionTextBlock_Default", "Shader is compiling"))
45 Записывает в MaterialFeatures0TextBlock значение SNew(STextBlock) .TextStyle(FAppStyle::Get(), "Log.Normal") .ColorAndOpacity(FLinearColor::White) .ShadowColorAndOpacity(FLinearColor::Black) .ShadowOffset(FVector2D::UnitVector) .Text(LOCTEXT("DescriptionTextBlock_Default", "Shader is compiling"))
52 Записывает в MaterialFeatures1TextBlock значение SNew(STextBlock) .TextStyle(FAppStyle::Get(), "Log.Normal") .ColorAndOpacity(FLinearColor::White) .ShadowColorAndOpacity(FLinearColor::Black) .ShadowOffset(FVector2D::UnitVector) .Text(LOCTEXT("DescriptionTextBlock_Default", "Shader is compiling"))
59 Записывает в MaterialFeatures2TextBlock значение SNew(STextBlock) .TextStyle(FAppStyle::Get(), "Log.Normal") .ColorAndOpacity(FLinearColor::White) .ShadowColorAndOpacity(FLinearColor::Black) .ShadowOffset(FVector2D::UnitVector) .Text(LOCTEXT("DescriptionTextBlock_Default", "Shader is compiling"))
66 Записывает в DescriptionTextBlock значение SNew(STextBlock) .TextStyle(FAppStyle::Get(), "Log.Normal") .ColorAndOpacity(FLinearColor::White) .ShadowColorAndOpacity(FLinearColor::Black) .ShadowOffset(FVector2D::UnitVector) .Text(LOCTEXT("DescriptionTextBlock_Default", "Shader is compiling"))
73 Записывает в BytesPerPixelOverride значение Substrate::GetBytePerPixel(SP_PCD3D_SM5)
74 Записывает в BytesPerPixelOverrideInput значение SNew(SNumericEntryBox<uint32>) .MinDesiredValueWidth(150.0f) .MinValue(12) .MaxValue(BytesPerPixelOverride) .MinSliderValue(12) .MaxSliderValue(BytesPerPixelOverride) .OnBeginSliderMovement(this, &SMaterialEditorSubstrateWidget::OnBeginBytesPerPixelSliderMovement) .OnEndSliderMovement(this, &SMaterialEditorSubstrateWidget::OnEndBytesPerPixelSliderMovement) .AllowSpin(true) .OnValueChanged(this, &SMaterialEditorSubstrateWidget::OnBytesPerPixelChanged) .OnValueCommitted(this, &SMaterialEditorSubstrateWidget::OnBytesPerPixelCommitted) .Value(this, &SMaterialEditorSubstrateWidget::GetBytesPerPixelValue) .IsEnabled(false)
88 Записывает в CheckBoxBytesPerPixelOverride значение SNew(SCheckBox) .Padding(5.0f) .ToolTipText(LOCTEXT("CheckBoxBytesPerPixelOverride", "This will force the byte per pixel count for the preview material. It cannot go higher than the current project setting.")) .OnCheckStateChanged(this, &SMaterialEditorSubstrateWidget::OnCheckBoxBytesPerPixelChanged)
93 Записывает в ClosuresPerPixelOverride значение Substrate::GetClosurePerPixel(SP_PCD3D_SM5, Substrate::IgnoreMaterialQualityLevelsForClosurePerPixel)
94 Записывает в ClosuresPerPixelOverrideInput значение SNew(SNumericEntryBox<uint32>) .MinDesiredValueWidth(150.0f) .MinValue(1) .MaxValue(ClosuresPerPixelOverride) .MinSliderValue(1) .MaxSliderValue(ClosuresPerPixelOverride) .OnBeginSliderMovement(this, &SMaterialEditorSubstrateWidget::OnBeginClosuresPerPixelSliderMovement) .OnEndSliderMovement(this, &SMaterialEditorSubstrateWidget::OnEndClosuresPerPixelSliderMovement) .AllowSpin(true) .OnValueChanged(this, &SMaterialEditorSubstrateWidget::OnClosuresPerPixelChanged) .OnValueCommitted(this, &SMaterialEditorSubstrateWidget::OnClosuresPerPixelCommitted) .Value(this, &SMaterialEditorSubstrateWidget::GetClosuresPerPixelValue) .IsEnabled(false)
108 Записывает в CheckBoxClosuresPerPixelOverride значение SNew(SCheckBox) .Padding(5.0f) .ToolTipText(LOCTEXT("CheckBoxClosuresPerPixelOverride", "This will force the byte per pixel count for the preview material. It cannot go higher than the current project setting.")) .OnCheckStateChanged(this, &SMaterialEditorSubstrateWidget::OnCheckBoxClosuresPerPixelChanged)
113 Если (Substrate::IsSubstrateEnabled())
115   Операция — this->ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() //.AutoHeight() // Cannot use that otherwise scrollbars disapear. .Padding(0.0f, 0.0f, 0.0f, 0.0f) [ SNew(SScrollBox) .Orientation(Orient_Vertical) .ScrollBarAlwaysVisible(false) + SScrollBox::Slot() [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 5.0f, 0.0f, 0.0f) [ SNew(SWrapBox) .UseAllottedSize(true) + SWrapBox::Slot() .Padding(0.0f) .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(STextBlock) .ColorAndOpacity(FLinearColor::White) .ShadowColorAndOpacity(FLinearColor::Black) .ShadowOffset(FVector2D::UnitVector) .Text(LOCTEXT("MaterialSimplificationPreview", "Material Simplification Preview")) ] ] +SVerticalBox::Slot() .AutoHeight() [ SNew(SBorder) //.BorderImage(FAppStyle::GetBrush("DetailsView.CategoryTop")) //.BorderBackgroundColor(FLinearColor(0.9f, 0.6f, 0.6f, 1.0f)) .Padding(FMargin(5.0f, 5.0f, 5.0f, 5.0f)) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(SWrapBox) .UseAllottedSize(true) +SWrapBox::Slot() .Padding(20.0, 0.0, 0.0, 0.0) // Padding(float Left, float Top, float Right, float Bottom) .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ CheckBoxForceFullSimplification->AsShared() ] ] +SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f) .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(STextBlock) .ColorAndOpacity(FLinearColor::White) .ShadowColorAndOpacity(FLinearColor::Black) .ShadowOffset(FVector2D::UnitVector) .Text(LOCTEXT("FullsimplificationLabel", "Full simplification")) ] +SHorizontalBox::Slot() .AutoWidth() .Padding(20.0, 0.0, 0.0, 0.0) .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(SWrapBox) .UseAllottedSize(true) +SWrapBox::Slot() .Padding(5.0f) .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ CheckBoxBytesPerPixelOverride->AsShared() ] ] +SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f) .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(STextBlock) .ColorAndOpacity(FLinearColor::White) .ShadowColorAndOpacity(FLinearColor::Black) .ShadowOffset(FVector2D::UnitVector) .Text(LOCTEXT("OverrideBytesPerPixel", "Override bytes per pixel")) ] +SHorizontalBox::Slot() .MaxWidth(200) .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(SWrapBox) .UseAllottedSize(true) +SWrapBox::Slot() .Padding(0.0, 0.0, 0.0, 0.0) .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ BytesPerPixelOverrideInput->AsShared() ] ] +SHorizontalBox::Slot() .AutoWidth() .Padding(20.0, 0.0, 0.0, 0.0) .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(SWrapBox) .UseAllottedSize(true) +SWrapBox::Slot() .Padding(5.0f) .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ CheckBoxClosuresPerPixelOverride->AsShared() ] ] +SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f) .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(STextBlock) .ColorAndOpacity(FLinearColor::White) .ShadowColorAndOpacity(FLinearColor::Black) .ShadowOffset(FVector2D::UnitVector) .Text(LOCTEXT("OverrideClosuresPerPixel", "Override closures per pixel")) ] +SHorizontalBox::Slot() .MaxWidth(200) .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(SWrapBox) .UseAllottedSize(true) +SWrapBox::Slot() .Padding(0.0, 0.0, 0.0, 0.0) .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ ClosuresPerPixelOverrideInput->AsShared() ] ] +SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f) .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(SWrapBox) //.UseAllottedSize(true) + SWrapBox::Slot() .Padding(20.0, 0.0, 0.0, 0.0) .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ ButtonApplyToPreview->AsShared() ] ] ] // Border ] // VerticalBox +SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 15.0f, 0.0f, 0.0f) [ SNew(SWrapBox) .UseAllottedSize(true) + SWrapBox::Slot() .Padding(0.0f) .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(STextBlock) .ColorAndOpacity(FLinearColor::White) .ShadowColorAndOpacity(FLinearColor::Black) .ShadowOffset(FVector2D::UnitVector) .Text(LOCTEXT("MaterialTopologyPreview", "Material Topology Preview")) ] ] +SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 0.0f, 0.0f, 0.0f) [ SNew(SBorder) //.BorderImage(FAppStyle::GetBrush("DetailsView.CategoryTop")) //.BorderBackgroundColor(FLinearColor(0.9f, 0.6f, 0.6f, 1.0f)) .Padding(FMargin(5.0f, 5.0f, 5.0f, 5.0f)) [ SNew(SWrapBox) .UseAllottedSize(true) + SWrapBox::Slot() .Padding(10.0f) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SAssignNew(MaterialBox, SBox) ] ] ] +SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 15.0f, 0.0f, 0.0f) [ SNew(SWrapBox) .UseAllottedSize(true) + SWrapBox::Slot() .Padding(0.0f) .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(STextBlock) .ColorAndOpacity(FLinearColor::White) .ShadowColorAndOpacity(FLinearColor::Black) .ShadowOffset(FVector2D::UnitVector) .Text(LOCTEXT("MaterialBudgetTextBlock", "Material Budget")) ] ] +SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 0.0f, 0.0f, 0.0f) [ SNew(SBorder) .Padding(FMargin(5.0f, 5.0f, 5.0f, 5.0f)) [ SNew(SWrapBox) .UseAllottedSize(true) +SWrapBox::Slot() .Padding(5.0f) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ MaterialBudgetTextBlock->AsShared() ] ] ] +SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 15.0f, 0.0f, 0.0f) [ SNew(SWrapBox) .UseAllottedSize(true) + SWrapBox::Slot() .Padding(0.0f) .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(STextBlock) .ColorAndOpacity(FLinearColor::White) .ShadowColorAndOpacity(FLinearColor::Black) .ShadowOffset(FVector2D::UnitVector) .Text(LOCTEXT("MaterialFeaturesTextBlock", "Material Features")) ] ] +SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 0.0f, 0.0f, 0.0f) [ SNew(SBorder) .Padding(FMargin(5.0f, 5.0f, 5.0f, 5.0f)) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(5.0f, 0.0f, 0.0f, 0.0f)) .HAlign(HAlign_Left) .VAlign(VAlign_Top) [ MaterialFeatures0TextBlock->AsShared() ] + SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(5.0f, 0.0f, 0.0f, 0.0f)) .HAlign(HAlign_Left) .VAlign(VAlign_Top) [ MaterialFeatures1TextBlock->AsShared() ] + SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(5.0f, 0.0f, 0.0f, 0.0f)) .HAlign(HAlign_Left) .VAlign(VAlign_Top) [ MaterialFeatures2TextBlock->AsShared() ] ] ] +SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 15.0f, 0.0f, 0.0f) [ SNew(SWrapBox) .UseAllottedSize(true) + SWrapBox::Slot() .Padding(0.0f) .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(STextBlock) .ColorAndOpacity(FLinearColor::White) .ShadowColorAndOpacity(FLinearColor::Black) .ShadowOffset(FVector2D::UnitVector) .Text(LOCTEXT("MaterialAdvancedDetails", "Material Advanced Details")) ] ] +SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 0.0f, 0.0f, 0.0f) [ SNew(SBorder) //.BorderImage(FAppStyle::GetBrush("DetailsView.CategoryTop")) //.BorderBackgroundColor(FLinearColor(0.9f, 0.6f, 0.6f, 1.0f)) .Padding(FMargin(5.0f, 5.0f, 5.0f, 5.0f)) [ SNew(SWrapBox) .UseAllottedSize(true) +SWrapBox::Slot() .Padding(5.0f) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ DescriptionTextBlock->AsShared() ] ] ] ] ] ]
463 Иначе
465   Операция — this->ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 5.0f, 0.0f, 0.0f) [ SNew(SWrapBox) .UseAllottedSize(true) +SWrapBox::Slot() .Padding(5.0f) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock) .ColorAndOpacity(FLinearColor::Yellow) .ShadowColorAndOpacity(FLinearColor::Black) .ShadowOffset(FVector2D::UnitVector) .Text(LOCTEXT("SubstrateWidgetNotEnable", "Details cannot be shown: Substrate is not enabled for this project (See the project settings window, rendering settings section).")) ] ] ]
```

<a id="sym-1059338"></a>

## SMaterialEditorSubstrateWidget::GetContent

Source/Editor/MaterialEditor/Private/SMaterialEditorSubstrateWidget.cpp, строка 490 · function

```
TSharedRef<SWidget> SMaterialEditorSubstrateWidget::GetContent()
```

Возвращает результат SharedThis с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 490–493

```
492 Возвращает SharedThis(this)
```

<a id="sym-1059339"></a>

## SMaterialEditorSubstrateWidget::~SMaterialEditorSubstrateWidget

Source/Editor/MaterialEditor/Private/SMaterialEditorSubstrateWidget.cpp, строка 495 · function

```
SMaterialEditorSubstrateWidget::~SMaterialEditorSubstrateWidget()
```

AST · строки 495–497

```
496 Пустое тело функции.
```

<a id="sym-1059340"></a>

## SubstrateMaterialTypeToString

Source/Editor/MaterialEditor/Private/SMaterialEditorSubstrateWidget.cpp, строка 499 · function

```
FString SubstrateMaterialTypeToString(uint8 InMaterialType)
```

AST · строки 499–509

```
501 Выбор ветви — switch (InMaterialType)
503   Ветка SUBSTRATE_MATERIAL_TYPE_SIMPLE
503     Возвращает FString::Printf(TEXT("SIMPLE  (Diffuse, albedo, roughness)\r\n"))
504   Ветка SUBSTRATE_MATERIAL_TYPE_SINGLE
504     Возвращает FString::Printf(TEXT("SINGLE  (BSDF all features except anisotropy)\r\n"))
505   Ветка SUBSTRATE_MATERIAL_TYPE_COMPLEX
505     Возвращает FString::Printf(TEXT("COMPLEX (Anisotropy, multi-slabs, Toon)\r\n"))
506   Ветка SUBSTRATE_MATERIAL_TYPE_COMPLEX_SPECIAL
506     Возвращает FString::Printf(TEXT("COMPLEX SPECIAL (Glints)\r\n"))
507   Ветка default
507     Возвращает FString::Printf(TEXT("UNKOWN => ERROR!\r\n"))
```

<a id="sym-1059341"></a>

## SMaterialEditorSubstrateWidget::Tick

Source/Editor/MaterialEditor/Private/SMaterialEditorSubstrateWidget.cpp, строка 511 · function

```
void SMaterialEditorSubstrateWidget::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 511–764

```
513 Если (!bUpdateRequested || !Substrate::IsSubstrateEnabled())
515   Завершает вызов без значения
517 Записывает в bUpdateRequested значение false
519 Объявляет — FText SubstrateMaterialDescription;
520 Если (MaterialEditorPtr.IsValid())
522   Объявляет — TSharedPtr<IMaterialEditor> MaterialEditorPinned = MaterialEditorPtr.Pin();
523   Объявляет — FMaterialResource* MaterialResource = MaterialEditorPinned->GetMaterialInterface()->GetMaterialResource(GMaxRHIShaderPlatform);
525   Если (Cast<UMaterial>(MaterialEditorPinned->GetMaterialInterface()))
527     Объявляет — TSharedPtr<FMaterialEditor> MaterialEditor = StaticCastSharedPtr<FMaterialEditor>(MaterialEditorPinned);
528     Объявляет — UMaterial* MaterialForStats = MaterialEditor->bStatsFromPreviewMaterial ? MaterialEditor->Material : MaterialEditor->OriginalMaterial;
529     Записывает в MaterialResource значение MaterialForStats->GetMaterialResource(GMaxRHIShaderPlatform)
532   Записывает в SubstrateMaterialDescription значение FText::FromString(FString(TEXT("SubstrateMaterialDescription")))
534   Если (MaterialResource)
536     Объявляет — FString MaterialDescription;
537     Объявляет — FString MaterialBudget;
538     Объявляет — FString MaterialFeatures0;
539     Объявляет — FString MaterialFeatures1;
540     Объявляет — FString MaterialFeatures2;
542     Объявляет — bool bMaterialOutOfBudgetHasBeenSimplified = false;
543     Объявляет — FMaterialShaderMap* ShaderMap = MaterialResource->GetGameThreadShaderMap();
544     Если (ShaderMap)
546       Объявляет — const FSubstrateMaterialCompilationOutput& CompilationOutput = ShaderMap->GetSubstrateMaterialCompilationOutput();
547       Объявляет — const uint32 FinalPixelByteCount = CompilationOutput.SubstrateUintPerPixel * sizeof(uint32);
548       Объявляет — const uint32 FinalPixelClosureCount = CompilationOutput.SubstrateClosureCount;
549       Записывает в bMaterialOutOfBudgetHasBeenSimplified значение CompilationOutput.bMaterialOutOfBudgetHasBeenSimplified > 0
554       Объявляет — const ESubstrateBsdfFeature TrackedFeatures0 = ESubstrateBsdfFeature::SSS | ESubstrateBsdfFeature::Fuzz | ESubstrateBsdfFeature::SecondRoughnessOrSimpleClearCoat | ESubstrateBsdfFeature::Anisotropy;
560       Объявляет — const ESubstrateBsdfFeature TrackedFeatures1 = ESubstrateBsdfFeature::EdgeColor | ESubstrateBsdfFeature::Glint | ESubstrateBsdfFeature::SpecularProfile;
565       Объявляет — ESubstrateBsdfFeature TrackedFeatures = ESubstrateBsdfFeature::None;
566       Вызывает EnumAddFlags(TrackedFeatures, TrackedFeatures0)
567       Вызывает EnumAddFlags(TrackedFeatures, TrackedFeatures1)
573       Если (EnumHasAnyFlags(CompilationOutput.SubstrateMaterialBsdfFeatures, TrackedFeatures))
578         Объявляет — FString& PotentiallySupported = Substrate::IsSubstrateBlendableGBufferEnabled(GMaxRHIShaderPlatform) ? MaterialFeatures1 : MaterialFeatures0;
579         Объявляет — FString& PotentiallyUnsupported = Substrate::IsSubstrateBlendableGBufferEnabled(GMaxRHIShaderPlatform) ? MaterialFeatures2 : MaterialFeatures0;
581         Если (Substrate::IsSubstrateBlendableGBufferEnabled(GMaxRHIShaderPlatform))
583           Если (EnumHasAnyFlags(CompilationOutput.SubstrateMaterialBsdfFeatures, TrackedFeatures0))
585             Обновляет MaterialFeatures1 операцией += с FString::Printf(TEXT("Enabled features: \n"))
587           Если (EnumHasAnyFlags(CompilationOutput.SubstrateMaterialBsdfFeatures, TrackedFeatures1))
589             Обновляет MaterialFeatures2 операцией += с FString::Printf(TEXT("Disabled features: \n"))
592         Иначе
594           Обновляет MaterialFeatures0 операцией += с FString::Printf(TEXT("Enabled features: \n"))
597         Если (EnumHasAnyFlags(CompilationOutput.SubstrateMaterialBsdfFeatures, ESubstrateBsdfFeature::SSS ))
597           Обновляет PotentiallySupported операцией += с TEXT(" - SSS\n")
598         Если (EnumHasAnyFlags(CompilationOutput.SubstrateMaterialBsdfFeatures, ESubstrateBsdfFeature::Fuzz ))
598           Обновляет PotentiallySupported операцией += с TEXT(" - Fuzz\n")
599         Если (EnumHasAnyFlags(CompilationOutput.SubstrateMaterialBsdfFeatures, ESubstrateBsdfFeature::SecondRoughnessOrSimpleClearCoat ))
599           Обновляет PotentiallySupported операцией += с TEXT(" - ClearCoat\n")
600         Если (EnumHasAnyFlags(CompilationOutput.SubstrateMaterialBsdfFeatures, ESubstrateBsdfFeature::Anisotropy ))
600           Обновляет PotentiallySupported операцией += с TEXT(" - Anisotropy\n")
601         Если (EnumHasAnyFlags(CompilationOutput.SubstrateMaterialBsdfFeatures, ESubstrateBsdfFeature::EdgeColor ))
601           Обновляет PotentiallyUnsupported операцией += с TEXT(" - F90\n")
602         Если (EnumHasAnyFlags(CompilationOutput.SubstrateMaterialBsdfFeatures, ESubstrateBsdfFeature::Glint ))
602           Обновляет PotentiallyUnsupported операцией += с TEXT(" - Glint\n")
603         Если (EnumHasAnyFlags(CompilationOutput.SubstrateMaterialBsdfFeatures, ESubstrateBsdfFeature::SpecularProfile ))
603           Обновляет PotentiallyUnsupported операцией += с TEXT(" - Specular Profile\n")
605         Если (Substrate::IsSubstrateBlendableGBufferEnabled(GMaxRHIShaderPlatform))
607           Если (EnumHasAnyFlags(CompilationOutput.SubstrateMaterialBsdfFeatures, TrackedFeatures0))
609             Обновляет MaterialFeatures1 операцией += с FString::Printf(TEXT("\nFormat : Blendable GBuffer => Only one feature will be active, sorted by priority. The other features will be disabled.\n"))
611           Если (EnumHasAnyFlags(CompilationOutput.SubstrateMaterialBsdfFeatures, TrackedFeatures1))
613             Обновляет MaterialFeatures2 операцией += с FString::Printf(TEXT("\nFormat : Blendable GBuffer => Unsupported features.\n"))
620       Если (bMaterialOutOfBudgetHasBeenSimplified)
622         Обновляет MaterialBudget операцией += с FString::Printf(TEXT("Format: %s\n\nThe material was OUT-OF-BUDGET so it has been simplified:\n  - Requested Bytes = %i / budget = %i\n  - Requested Closures = %i / budget = %i\r\n\n"), Substrate::IsSubstrateBlendableGBufferEnabled(GMaxRHIShaderPlatform) ? TEXT("Blendable GBuffer") : TEXT("Adaptive GBuffer"), CompilationOutput.RequestedBytePerPixel, CompilationOutput.PlatformBytePerPixel, CompilationOutput.RequestedClosurePerPixel, CompilationOutput.PlatformClosurePixel)
626         Обновляет MaterialBudget операцией += с FString::Printf(TEXT("Final per pixel byte count      = %i\r\n"), FinalPixelByteCount)
627         Обновляет MaterialBudget операцией += с FString::Printf(TEXT("Final per pixel closure count   = %i\r\n"), FinalPixelClosureCount)
629       Иначе
631         Обновляет MaterialBudget операцией += с FString::Printf(TEXT("Material per pixel byte count    = %i / budget = %i\r\n"), FinalPixelByteCount, CompilationOutput.PlatformBytePerPixel)
633         Обновляет MaterialBudget операцией += с FString::Printf(TEXT("Material per pixel closure count = %i / budget = %i\r\n"), FinalPixelClosureCount, CompilationOutput.PlatformClosurePixel)
638       Обновляет MaterialDescription операцией += с FString::Printf(TEXT("Closures Count               = %i\r\n"), CompilationOutput.SubstrateClosureCount)
639       Обновляет MaterialDescription операцией += с FString::Printf(TEXT("Local bases Count            = %i\r\n"), CompilationOutput.SharedLocalBasesCount)
640       Обновляет MaterialDescription операцией += с FString::Printf(TEXT("Material complexity          = %s\r\n"), *SubstrateMaterialTypeToString(CompilationOutput.SubstrateMaterialType))
641       Обновляет MaterialDescription операцией += с FString::Printf(TEXT("Root Node Is Thin            = %i\r\n"), CompilationOutput.bIsThin)
679       Объявляет — FString MaterialType;
680       Выбор ветви — switch (CompilationOutput.MaterialType)
682         Ветка SUBSTRATE_MATERIAL_TYPE_SINGLESLAB
682           Записывает в MaterialType значение TEXT("Single Slab")
682           Выходит из ближайшего цикла или switch — break;
683         Ветка SUBSTRATE_MATERIAL_TYPE_MULTIPLESLABS
683           Записывает в MaterialType значение TEXT("Multiple Slabs")
683           Выходит из ближайшего цикла или switch — break;
684         Ветка SUBSTRATE_MATERIAL_TYPE_MULTIPLEBSDFS
684           Записывает в MaterialType значение TEXT("Multiple BSDFs")
684           Выходит из ближайшего цикла или switch — break;
685         Ветка SUBSTRATE_MATERIAL_TYPE_VOLUMETRICFOGCLOUD
685           Записывает в MaterialType значение TEXT("Volumetric (Fog or Cloud)")
685           Выходит из ближайшего цикла или switch — break;
686         Ветка SUBSTRATE_MATERIAL_TYPE_UNLIT
686           Записывает в MaterialType значение TEXT("Unlit")
686           Выходит из ближайшего цикла или switch — break;
687         Ветка SUBSTRATE_MATERIAL_TYPE_HAIR
687           Записывает в MaterialType значение TEXT("Hair")
687           Выходит из ближайшего цикла или switch — break;
688         Ветка SUBSTRATE_MATERIAL_TYPE_SINGLELAYERWATER
688           Записывает в MaterialType значение TEXT("SingleLayerWater")
688           Выходит из ближайшего цикла или switch — break;
689         Ветка SUBSTRATE_MATERIAL_TYPE_EYE
689           Записывает в MaterialType значение TEXT("Eye")
689           Выходит из ближайшего цикла или switch — break;
690         Ветка SUBSTRATE_MATERIAL_TYPE_LIGHTFUNCTION
690           Записывает в MaterialType значение TEXT("LightFunction")
690           Выходит из ближайшего цикла или switch — break;
691         Ветка SUBSTRATE_MATERIAL_TYPE_POSTPROCESS
691           Записывает в MaterialType значение TEXT("PostProcess")
691           Выходит из ближайшего цикла или switch — break;
692         Ветка SUBSTRATE_MATERIAL_TYPE_UI
692           Записывает в MaterialType значение TEXT("UI")
692           Выходит из ближайшего цикла или switch — break;
693         Ветка SUBSTRATE_MATERIAL_TYPE_DECAL
693           Записывает в MaterialType значение TEXT("Decal")
693           Выходит из ближайшего цикла или switch — break;
694         Ветка SUBSTRATE_MATERIAL_TYPE_TOON
694           Записывает в MaterialType значение TEXT("Toon")
694           Выходит из ближайшего цикла или switch — break;
697       Объявляет — FString MaterialTypeDetail;
698       Если ((CompilationOutput.MaterialType == SUBSTRATE_MATERIAL_TYPE_SINGLESLAB || CompilationOutput.MaterialType == SUBSTRATE_MATERIAL_TYPE_MULTIPLESLABS) && CompilationOutput.bIsThin)
700         Записывает в MaterialTypeDetail значение TEXT("(Thin Surface / Two-Sided Lighting)")
703       Обновляет MaterialDescription операцией += с FString::Printf(TEXT("Material Type                = %s %s\r\n"), *MaterialType, *MaterialTypeDetail)
705       Обновляет MaterialDescription операцией += с FString::Printf(TEXT(" \r\n"))
706       Обновляет MaterialDescription операцией += с FString::Printf(TEXT(" \r\n"))
707       Обновляет MaterialDescription операцией += с FString::Printf(TEXT("================================================================================\r\n"))
708       Обновляет MaterialDescription операцией += с FString::Printf(TEXT("================================Detailed Output=================================\r\n"))
709       Обновляет MaterialDescription операцией += с FString::Printf(TEXT("================================================================================\r\n"))
710       Обновляет MaterialDescription операцией += с CompilationOutput.SubstrateMaterialDescription
714       Если (CompilationOutput.bMaterialUsesLegacyGBufferDataPassThrough)
716         Объявляет — auto TreeError = SNew(SErrorText) .ErrorText(LOCTEXT("NoSubstrateTree", "No Substrate Tree - Pass Through Legacy GBuffer Data")) .BackgroundColor(FSlateColor(EStyleColor::AccentGreen));
719         Объявляет — const TSharedRef<SWidget>& TreeErrorAsShared = TreeError->AsShared();
720         Вызывает MaterialBox->SetContent(TreeErrorAsShared)
722       Иначе
722         Если (CompilationOutput.RootOperatorIndex >= 0)
724           Вызывает MaterialBox->SetContent(FSubstrateWidget::ProcessOperator(CompilationOutput))
726         Иначе
729           Объявляет — auto TreeError = SNew(SErrorText) .ErrorText(LOCTEXT("TreeError", "Tree Error")) .BackgroundColor(FSlateColor(EStyleColor::AccentRed));
732           Объявляет — const TSharedRef<SWidget>& TreeErrorAsShared = TreeError->AsShared();
733           Вызывает MaterialBox->SetContent(TreeErrorAsShared)
736     Иначе
738       Записывает в MaterialDescription значение TEXT("Shader map not found.")
739       Вызывает MaterialBox->SetContent(SNullWidget::NullWidget)
742     Если (bMaterialOutOfBudgetHasBeenSimplified)
744       Вызывает MaterialBudgetTextBlock->SetColorAndOpacity(FLinearColor(0.8f, 0.5f, 0.07f, 1.0f))
746     Иначе
748       Вызывает MaterialBudgetTextBlock->SetColorAndOpacity(FLinearColor::White)
752     Вызывает MaterialFeatures0TextBlock->SetColorAndOpacity(FLinearColor::White)
753     Вызывает MaterialFeatures1TextBlock->SetColorAndOpacity(FLinearColor(0.8f, 0.5f, 0.07f, 1.0f))
754     Вызывает MaterialFeatures2TextBlock->SetColorAndOpacity(FLinearColor(0.8f, 0.07f, 0.07f, 1.0f))
757     Вызывает MaterialBudgetTextBlock->SetText(FText::FromString(MaterialBudget))
758     Вызывает MaterialFeatures0TextBlock->SetText(FText::FromString(MaterialFeatures0))
759     Вызывает MaterialFeatures1TextBlock->SetText(FText::FromString(MaterialFeatures1))
760     Вызывает MaterialFeatures2TextBlock->SetText(FText::FromString(MaterialFeatures2))
761     Вызывает DescriptionTextBlock->SetText(FText::FromString(MaterialDescription))
```

<a id="sym-1059342"></a>

## SMaterialEditorSubstrateWidget::OnBytesPerPixelChanged

Source/Editor/MaterialEditor/Private/SMaterialEditorSubstrateWidget.cpp, строка 766 · function

```
void SMaterialEditorSubstrateWidget::OnBytesPerPixelChanged(uint32 NewValue)
```

Выполняет присваивание BytesPerPixelOverride из NewValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 766–769

```
768 Записывает в BytesPerPixelOverride значение NewValue
```

<a id="sym-1059343"></a>

## SMaterialEditorSubstrateWidget::OnBytesPerPixelCommitted

Source/Editor/MaterialEditor/Private/SMaterialEditorSubstrateWidget.cpp, строка 771 · function

```
void SMaterialEditorSubstrateWidget::OnBytesPerPixelCommitted(uint32 NewValue,ETextCommit::Type InCommitType)
```

AST · строки 771–777

```
773 Если (InCommitType == ETextCommit::OnEnter)
775   Записывает в BytesPerPixelOverride значение NewValue
```

<a id="sym-1059344"></a>

## SMaterialEditorSubstrateWidget::OnBeginBytesPerPixelSliderMovement

Source/Editor/MaterialEditor/Private/SMaterialEditorSubstrateWidget.cpp, строка 779 · function

```
void SMaterialEditorSubstrateWidget::OnBeginBytesPerPixelSliderMovement()
```

AST · строки 779–786

```
781 Если (bBytesPerPixelStartedTransaction == false)
783   Записывает в bBytesPerPixelStartedTransaction значение true
784   Вызывает GEditor->BeginTransaction(LOCTEXT("PastePoseTransation", "Paste Pose"))
```

<a id="sym-1059345"></a>

## SMaterialEditorSubstrateWidget::OnEndBytesPerPixelSliderMovement

Source/Editor/MaterialEditor/Private/SMaterialEditorSubstrateWidget.cpp, строка 787 · function

```
void SMaterialEditorSubstrateWidget::OnEndBytesPerPixelSliderMovement(uint32 NewValue)
```

AST · строки 787–795

```
789 Если (bBytesPerPixelStartedTransaction)
791   Вызывает GEditor->EndTransaction()
792   Записывает в bBytesPerPixelStartedTransaction значение false
793   Записывает в BytesPerPixelOverride значение NewValue
```

<a id="sym-1059346"></a>

## SMaterialEditorSubstrateWidget::GetBytesPerPixelValue

Source/Editor/MaterialEditor/Private/SMaterialEditorSubstrateWidget.cpp, строка 797 · function

```
TOptional<uint32> SMaterialEditorSubstrateWidget::GetBytesPerPixelValue() const
```

AST · строки 797–800

```
799 Возвращает BytesPerPixelOverride
```

<a id="sym-1059347"></a>

## SMaterialEditorSubstrateWidget::OnCheckBoxBytesPerPixelChanged

Source/Editor/MaterialEditor/Private/SMaterialEditorSubstrateWidget.cpp, строка 802 · function

```
void SMaterialEditorSubstrateWidget::OnCheckBoxBytesPerPixelChanged(ECheckBoxState InCheckBoxState)
```

Передаёт управление BytesPerPixelOverrideInput->SetEnabled с аргументами InCheckBoxState == ECheckBoxState::Checked. Сам вызов записан как отдельная инструкция.

AST · строки 802–805

```
804 Вызывает BytesPerPixelOverrideInput->SetEnabled(InCheckBoxState == ECheckBoxState::Checked)
```

<a id="sym-1059348"></a>

## SMaterialEditorSubstrateWidget::OnClosuresPerPixelChanged

Source/Editor/MaterialEditor/Private/SMaterialEditorSubstrateWidget.cpp, строка 807 · function

```
void SMaterialEditorSubstrateWidget::OnClosuresPerPixelChanged(uint32 NewValue)
```

Выполняет присваивание ClosuresPerPixelOverride из NewValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 807–810

```
809 Записывает в ClosuresPerPixelOverride значение NewValue
```

<a id="sym-1059349"></a>

## SMaterialEditorSubstrateWidget::OnClosuresPerPixelCommitted

Source/Editor/MaterialEditor/Private/SMaterialEditorSubstrateWidget.cpp, строка 812 · function

```
void SMaterialEditorSubstrateWidget::OnClosuresPerPixelCommitted(uint32 NewValue,ETextCommit::Type InCommitType)
```

AST · строки 812–818

```
814 Если (InCommitType == ETextCommit::OnEnter)
816   Записывает в ClosuresPerPixelOverride значение NewValue
```

<a id="sym-1059350"></a>

## SMaterialEditorSubstrateWidget::OnBeginClosuresPerPixelSliderMovement

Source/Editor/MaterialEditor/Private/SMaterialEditorSubstrateWidget.cpp, строка 820 · function

```
void SMaterialEditorSubstrateWidget::OnBeginClosuresPerPixelSliderMovement()
```

AST · строки 820–827

```
822 Если (bClosuresPerPixelStartedTransaction == false)
824   Записывает в bClosuresPerPixelStartedTransaction значение true
825   Вызывает GEditor->BeginTransaction(LOCTEXT("PastePoseTransation", "Paste Pose"))
```

<a id="sym-1059351"></a>

## SMaterialEditorSubstrateWidget::OnEndClosuresPerPixelSliderMovement

Source/Editor/MaterialEditor/Private/SMaterialEditorSubstrateWidget.cpp, строка 828 · function

```
void SMaterialEditorSubstrateWidget::OnEndClosuresPerPixelSliderMovement(uint32 NewValue)
```

AST · строки 828–836

```
830 Если (bClosuresPerPixelStartedTransaction)
832   Вызывает GEditor->EndTransaction()
833   Записывает в bClosuresPerPixelStartedTransaction значение false
834   Записывает в ClosuresPerPixelOverride значение NewValue
```

<a id="sym-1059352"></a>

## SMaterialEditorSubstrateWidget::GetClosuresPerPixelValue

Source/Editor/MaterialEditor/Private/SMaterialEditorSubstrateWidget.cpp, строка 838 · function

```
TOptional<uint32> SMaterialEditorSubstrateWidget::GetClosuresPerPixelValue() const
```

AST · строки 838–841

```
840 Возвращает ClosuresPerPixelOverride
```

<a id="sym-1059353"></a>

## SMaterialEditorSubstrateWidget::OnCheckBoxClosuresPerPixelChanged

Source/Editor/MaterialEditor/Private/SMaterialEditorSubstrateWidget.cpp, строка 843 · function

```
void SMaterialEditorSubstrateWidget::OnCheckBoxClosuresPerPixelChanged(ECheckBoxState InCheckBoxState)
```

Передаёт управление ClosuresPerPixelOverrideInput->SetEnabled с аргументами InCheckBoxState == ECheckBoxState::Checked. Сам вызов записан как отдельная инструкция.

AST · строки 843–846

```
845 Вызывает ClosuresPerPixelOverrideInput->SetEnabled(InCheckBoxState == ECheckBoxState::Checked)
```

<a id="sym-1059354"></a>

## SMaterialEditorSubstrateWidget::OnButtonApplyToPreview

Source/Editor/MaterialEditor/Private/SMaterialEditorSubstrateWidget.cpp, строка 848 · function

```
FReply SMaterialEditorSubstrateWidget::OnButtonApplyToPreview()
```

AST · строки 848–867

```
850 Если (MaterialEditorPtr.IsValid())
852   Объявляет — UMaterialInterface* MaterialInterface = MaterialEditorPtr.Pin()->GetMaterialInterface();
854   Объявляет — FSubstrateCompilationConfig SubstrateCompilationConfig;
855   Записывает в SubstrateCompilationConfig.bFullSimplify значение CheckBoxForceFullSimplification->IsChecked()
858   Записывает в SubstrateCompilationConfig.BytesPerPixelOverride значение CheckBoxBytesPerPixelOverride->IsChecked() ? FMath::Clamp(BytesPerPixelOverride, 12, Substrate::GetBytePerPixel(GMaxRHIShaderPlatform)) : -1
859   Записывает в SubstrateCompilationConfig.ClosuresPerPixelOverride значение CheckBoxClosuresPerPixelOverride->IsChecked() ? FMath::Clamp(ClosuresPerPixelOverride, 1, Substrate::GetClosurePerPixel(GMaxRHIShaderPlatform, Substrate::IgnoreMaterialQualityLevelsForClosurePerPixel)) : -1
861   Вызывает MaterialInterface->SetSubstrateCompilationConfig(SubstrateCompilationConfig)
863   Вызывает MaterialInterface->ForceRecompileForRendering()
866 Возвращает FReply::Handled()
```

<a id="sym-1059355"></a>

## SMaterialEditorSubstrateWidget::SLATE_BEGIN_ARGS

Source/Editor/MaterialEditor/Private/SMaterialEditorSubstrateWidget.h, строка 22 · function

```
SMaterialEditorSubstrateWidget::SLATE_BEGIN_ARGS(SMaterialEditorSubstrateWidget)
```

AST · строки 22–24

```
23 Пустое тело функции.
```

<a id="sym-1059356"></a>

## SMaterialEditorSubstrateWidget::SLATE_END_ARGS

Source/Editor/MaterialEditor/Private/SMaterialEditorSubstrateWidget.h, строка 25 · prototype

```
SMaterialEditorSubstrateWidget::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1059357"></a>

## SMaterialEditorSubstrateWidget::UpdateFromMaterial

Source/Editor/MaterialEditor/Private/SMaterialEditorSubstrateWidget.h, строка 29 · function

```
void SMaterialEditorSubstrateWidget::UpdateFromMaterial()
```

Выполняет присваивание bUpdateRequested из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 29–29

```
29 Записывает в bUpdateRequested значение true
```

<a id="sym-1059358"></a>

## SMaterialEditorSubstrateWidget::GetContent

Source/Editor/MaterialEditor/Private/SMaterialEditorSubstrateWidget.h, строка 32 · prototype

```
TSharedRef<SWidget> SMaterialEditorSubstrateWidget::GetContent()
```

[Разбор связанной реализации](symbols-1060.md#sym-1059338)

Комментарий исходника

```
Gets the widget contents of the app
```

<a id="sym-1059359"></a>

## SMaterialEditorSubstrateWidget::~SMaterialEditorSubstrateWidget

Source/Editor/MaterialEditor/Private/SMaterialEditorSubstrateWidget.h, строка 34 · prototype

```
SMaterialEditorSubstrateWidget::~SMaterialEditorSubstrateWidget()
```

[Разбор связанной реализации](symbols-1060.md#sym-1059339)

<a id="sym-1059360"></a>

## SMaterialEditorSubstrateWidget::Tick

Source/Editor/MaterialEditor/Private/SMaterialEditorSubstrateWidget.h, строка 37 · prototype

```
void SMaterialEditorSubstrateWidget::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059341)

Комментарий исходника

```
SWidget interface
```

<a id="sym-1059361"></a>

## SMaterialEditorSubstrateWidget::OnButtonApplyToPreview

Source/Editor/MaterialEditor/Private/SMaterialEditorSubstrateWidget.h, строка 58 · prototype

```
FReply SMaterialEditorSubstrateWidget::OnButtonApplyToPreview()
```

[Разбор связанной реализации](symbols-1060.md#sym-1059354)

<a id="sym-1059362"></a>

## SMaterialEditorSubstrateWidget::OnBytesPerPixelChanged

Source/Editor/MaterialEditor/Private/SMaterialEditorSubstrateWidget.h, строка 67 · prototype

```
void SMaterialEditorSubstrateWidget::OnBytesPerPixelChanged(uint32 NewValue)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059342)

<a id="sym-1059363"></a>

## SMaterialEditorSubstrateWidget::OnBytesPerPixelCommitted

Source/Editor/MaterialEditor/Private/SMaterialEditorSubstrateWidget.h, строка 68 · prototype

```
void SMaterialEditorSubstrateWidget::OnBytesPerPixelCommitted(uint32 NewValue,ETextCommit::Type InCommitType)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059343)

<a id="sym-1059364"></a>

## SMaterialEditorSubstrateWidget::OnBeginBytesPerPixelSliderMovement

Source/Editor/MaterialEditor/Private/SMaterialEditorSubstrateWidget.h, строка 69 · prototype

```
void SMaterialEditorSubstrateWidget::OnBeginBytesPerPixelSliderMovement()
```

[Разбор связанной реализации](symbols-1060.md#sym-1059344)

<a id="sym-1059365"></a>

## SMaterialEditorSubstrateWidget::OnEndBytesPerPixelSliderMovement

Source/Editor/MaterialEditor/Private/SMaterialEditorSubstrateWidget.h, строка 70 · prototype

```
void SMaterialEditorSubstrateWidget::OnEndBytesPerPixelSliderMovement(uint32 NewValue)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059345)

<a id="sym-1059366"></a>

## SMaterialEditorSubstrateWidget::GetBytesPerPixelValue

Source/Editor/MaterialEditor/Private/SMaterialEditorSubstrateWidget.h, строка 71 · prototype

```
TOptional<uint32> SMaterialEditorSubstrateWidget::GetBytesPerPixelValue() const
```

[Разбор связанной реализации](symbols-1060.md#sym-1059346)

<a id="sym-1059367"></a>

## SMaterialEditorSubstrateWidget::OnCheckBoxBytesPerPixelChanged

Source/Editor/MaterialEditor/Private/SMaterialEditorSubstrateWidget.h, строка 73 · prototype

```
void SMaterialEditorSubstrateWidget::OnCheckBoxBytesPerPixelChanged(ECheckBoxState InCheckBoxState)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059347)

<a id="sym-1059368"></a>

## SMaterialEditorSubstrateWidget::OnClosuresPerPixelChanged

Source/Editor/MaterialEditor/Private/SMaterialEditorSubstrateWidget.h, строка 77 · prototype

```
void SMaterialEditorSubstrateWidget::OnClosuresPerPixelChanged(uint32 NewValue)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059348)

<a id="sym-1059369"></a>

## SMaterialEditorSubstrateWidget::OnClosuresPerPixelCommitted

Source/Editor/MaterialEditor/Private/SMaterialEditorSubstrateWidget.h, строка 78 · prototype

```
void SMaterialEditorSubstrateWidget::OnClosuresPerPixelCommitted(uint32 NewValue,ETextCommit::Type InCommitType)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059349)

<a id="sym-1059370"></a>

## SMaterialEditorSubstrateWidget::OnBeginClosuresPerPixelSliderMovement

Source/Editor/MaterialEditor/Private/SMaterialEditorSubstrateWidget.h, строка 79 · prototype

```
void SMaterialEditorSubstrateWidget::OnBeginClosuresPerPixelSliderMovement()
```

[Разбор связанной реализации](symbols-1060.md#sym-1059350)

<a id="sym-1059371"></a>

## SMaterialEditorSubstrateWidget::OnEndClosuresPerPixelSliderMovement

Source/Editor/MaterialEditor/Private/SMaterialEditorSubstrateWidget.h, строка 80 · prototype

```
void SMaterialEditorSubstrateWidget::OnEndClosuresPerPixelSliderMovement(uint32 NewValue)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059351)

<a id="sym-1059372"></a>

## SMaterialEditorSubstrateWidget::GetClosuresPerPixelValue

Source/Editor/MaterialEditor/Private/SMaterialEditorSubstrateWidget.h, строка 81 · prototype

```
TOptional<uint32> SMaterialEditorSubstrateWidget::GetClosuresPerPixelValue() const
```

[Разбор связанной реализации](symbols-1060.md#sym-1059352)

<a id="sym-1059373"></a>

## SMaterialEditorSubstrateWidget::OnCheckBoxClosuresPerPixelChanged

Source/Editor/MaterialEditor/Private/SMaterialEditorSubstrateWidget.h, строка 83 · prototype

```
void SMaterialEditorSubstrateWidget::OnCheckBoxClosuresPerPixelChanged(ECheckBoxState InCheckBoxState)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059353)

<a id="sym-1059374"></a>

## SMaterialEditorTitleBar::Construct

Source/Editor/MaterialEditor/Private/SMaterialEditorTitleBar.cpp, строка 24 · function

```
void SMaterialEditorTitleBar::Construct(const FArguments & InArgs)
```

AST · строки 24–153

```
27 Записывает в EdGraphObj значение InArgs._EdGraphObj
28 Записывает в OnDifferentGraphCrumbClicked значение InArgs._OnDifferentGraphCrumbClicked
30 Вызывает check(EdGraphObj)
33 Объявляет — FMargin BreadcrumbTrailPadding = FMargin(4.f, 2.f);
34 Объявляет — const FSlateBrush* BreadcrumbButtonImage = FAppStyle::GetBrush("BreadcrumbTrail.Delimiter");
36 Операция — this->ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .HAlign(HAlign_Fill) .AutoHeight() [ SNew(SBorder) .BorderImage( FAppStyle::GetBrush( TEXT("Graph.TitleBackground") ) ) .HAlign(HAlign_Fill) .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("EventGraphTitleBar"))) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SSeparator) .Orientation(Orient_Vertical) ] + SHorizontalBox::Slot() .AutoWidth() [ InArgs._HistoryNavigationWidget.ToSharedRef() ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SSeparator) .Orientation(Orient_Vertical) ] // Title text/icon +SHorizontalBox::Slot() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1.f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding( 10.0f,5.0f ) .VAlign(VAlign_Center) [ SNew(SImage) .Image( this, &SMaterialEditorTitleBar::GetTypeGlyph ) ] +SHorizontalBox::Slot() .FillWidth(1.f) [ SAssignNew(BreadcrumbTrailScrollBox, SScrollBox) .Orientation(Orient_Horizontal) .ScrollBarVisibility(EVisibility::Collapsed) +SScrollBox::Slot() .Padding(0.f) .VAlign(VAlign_Center) [ SNew(SHorizontalBox) //show fake 'root' breadcrumb for the title +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(BreadcrumbTrailPadding) [ SNew(STextBlock) .Text(InArgs._TitleText) .TextStyle( FAppStyle::Get(), TEXT("GraphBreadcrumbButtonText") ) .Visibility( EVisibility::Visible ) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SImage) .Image( BreadcrumbButtonImage ) .Visibility( EVisibility::Visible ) ] // New style breadcrumb +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SAssignNew(BreadcrumbTrail, SBreadcrumbTrail<UEdGraph*>) .ButtonStyle(FAppStyle::Get(), "GraphBreadcrumbButton") .TextStyle(FAppStyle::Get(), "GraphBreadcrumbButtonText") .ButtonContentPadding( BreadcrumbTrailPadding ) .DelimiterImage( BreadcrumbButtonImage ) .PersistentBreadcrumbs( true ) .OnCrumbClicked( this, &SMaterialEditorTitleBar::OnBreadcrumbClicked ) ] ] ] ] ] ] ] +SVerticalBox::Slot() .VAlign(VAlign_Top) .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .HAlign(HAlign_Center) .AutoWidth() [ SAssignNew(MaterialInfoList, SListView<TSharedPtr<FMaterialInfo>>) .ListItemsSource(InArgs._MaterialInfoList) .OnGenerateRow(this, &SMaterialEditorTitleBar::MakeMaterialInfoWidget) .SelectionMode( ESelectionMode::None ) .Visibility(EVisibility::Collapsed) ] ] ]
151 Вызывает RebuildBreadcrumbTrail()
152 Вызывает BreadcrumbTrailScrollBox->ScrollToEnd()
```

<a id="sym-1059375"></a>

## SMaterialEditorTitleBar::MakeMaterialInfoWidget

Source/Editor/MaterialEditor/Private/SMaterialEditorTitleBar.cpp, строка 155 · function

```
TSharedRef<ITableRow> SMaterialEditorTitleBar::MakeMaterialInfoWidget(TSharedPtr<FMaterialInfo> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 155–182

```
157 Объявляет — const int32 FontSize = 9;
159 Объявляет — FMaterialInfo Info = *Item.Get();
160 Объявляет — FLinearColor TextColor = Info.Color;
161 Объявляет — FString Text = Info.Text;
163 Если ( Text.IsEmpty() )
165   Возвращает SNew(STableRow< TSharedPtr<FMaterialInfo> >, OwnerTable) [ SNew(SSpacer) ]
171 Иначе
173   Возвращает SNew(STableRow< TSharedPtr<FMaterialInfo> >, OwnerTable) [ SNew(STextBlock) .ColorAndOpacity(TextColor) .Font(FCoreStyle::GetDefaultFontStyle("Regular", FontSize)) .Text(FText::FromString(Text)) ]
```

<a id="sym-1059376"></a>

## SMaterialEditorTitleBar::RequestRefresh

Source/Editor/MaterialEditor/Private/SMaterialEditorTitleBar.cpp, строка 184 · function

```
void SMaterialEditorTitleBar::RequestRefresh()
```

AST · строки 184–192

```
186 Если (MaterialInfoList)
188   Вызывает MaterialInfoList->RequestListRefresh()
191 Вызывает RebuildBreadcrumbTrail()
```

<a id="sym-1059377"></a>

## SMaterialEditorTitleBar::GetTypeGlyph

Source/Editor/MaterialEditor/Private/SMaterialEditorTitleBar.cpp, строка 194 · function

```
const FSlateBrush * SMaterialEditorTitleBar::GetTypeGlyph() const
```

AST · строки 194–199

```
196 Вызывает check(EdGraphObj != nullptr)
197 Объявляет — UMaterialGraph* MaterialGraph = CastChecked<UMaterialGraph>(EdGraphObj);
198 Возвращает FAppStyle::GetBrush( MaterialGraph->SubgraphExpression ? TEXT("GraphEditor.SubGraph_24x") : TEXT("GraphEditor.EventGraph_24x") )
```

<a id="sym-1059378"></a>

## SMaterialEditorTitleBar::OnBreadcrumbClicked

Source/Editor/MaterialEditor/Private/SMaterialEditorTitleBar.cpp, строка 201 · function

```
void SMaterialEditorTitleBar::OnBreadcrumbClicked(UEdGraph * const & Item)
```

Передаёт управление OnDifferentGraphCrumbClicked.ExecuteIfBound с аргументами Item. Сам вызов записан как отдельная инструкция.

AST · строки 201–204

```
203 Вызывает OnDifferentGraphCrumbClicked.ExecuteIfBound(Item)
```

<a id="sym-1059379"></a>

## SMaterialEditorTitleBar::RebuildBreadcrumbTrail

Source/Editor/MaterialEditor/Private/SMaterialEditorTitleBar.cpp, строка 206 · function

```
void SMaterialEditorTitleBar::RebuildBreadcrumbTrail()
```

AST · строки 206–232

```
209 Объявляет — TArray<UEdGraph*> Stack;
210 Цикл — for (UEdGraph* OuterChain = EdGraphObj; OuterChain != nullptr; OuterChain = UEdGraph::GetOuterGraph(OuterChain))
212   Вызывает Stack.Push(OuterChain)
215 Вызывает BreadcrumbTrail->ClearCrumbs(false)
218 Объявляет — UEdGraph* LastObj = nullptr;
219 Если ( Stack.Num() > 0 )
221   Записывает в LastObj значение Stack[Stack.Num() -1]
224 Цикл с условием — while (Stack.Num() > 0)
226   Объявляет — UEdGraph* Graph = Stack.Pop();
228   Объявляет — auto TitleText = TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateStatic(&SMaterialEditorTitleBar::GetTitleForOneCrumb, (const UEdGraph*)LastObj, (const UEdGraph*)Graph));
230   Вызывает BreadcrumbTrail->PushCrumb(TitleText, Graph)
```

<a id="sym-1059380"></a>

## SMaterialEditorTitleBar::GetTitleForOneCrumb

Source/Editor/MaterialEditor/Private/SMaterialEditorTitleBar.cpp, строка 234 · function

```
FText SMaterialEditorTitleBar::GetTitleForOneCrumb(const UEdGraph * BaseGraph,const UEdGraph * CurrGraph)
```

AST · строки 234–245

```
236 Объявляет — const UEdGraphSchema* Schema = CurrGraph->GetSchema();
238 Объявляет — FGraphDisplayInfo DisplayInfo;
239 Вызывает Schema->GetGraphDisplayInformation(*CurrGraph, /*out*/ DisplayInfo)
241 Объявляет — FFormatNamedArguments Args;
242 Вызывает Args.Add(TEXT("BreadcrumbDisplayName"), BaseGraph == CurrGraph ? LOCTEXT("BaseMaterialGraph", "Material Graph") : DisplayInfo.DisplayName)
243 Вызывает Args.Add(TEXT("BreadcrumbNotes"), FText::FromString(DisplayInfo.GetNotesAsString()))
244 Возвращает FText::Format(LOCTEXT("BreadcrumbTitle", "{BreadcrumbDisplayName} {BreadcrumbNotes}"), Args)
```

<a id="sym-1059381"></a>

## SMaterialEditorTitleBar::SLATE_BEGIN_ARGS

Source/Editor/MaterialEditor/Private/SMaterialEditorTitleBar.h, строка 22 · function

```
SMaterialEditorTitleBar::SLATE_BEGIN_ARGS(SMaterialEditorTitleBar)
```

AST · строки 22–26

```
23 Инициализирует — : _TitleText() , _EdGraphObj(nullptr) , _MaterialInfoList(nullptr)
26 Пустое тело функции.
```

<a id="sym-1059382"></a>

## SMaterialEditorTitleBar::SLATE_ATTRIBUTE

Source/Editor/MaterialEditor/Private/SMaterialEditorTitleBar.h, строка 28 · prototype

```
SMaterialEditorTitleBar::SLATE_ATTRIBUTE(FText,TitleText)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-1059383"></a>

## SMaterialEditorTitleBar::MakeMaterialInfoWidget

Source/Editor/MaterialEditor/Private/SMaterialEditorTitleBar.h, строка 38 · prototype

```
TSharedRef<ITableRow> SMaterialEditorTitleBar::MakeMaterialInfoWidget(TSharedPtr<FMaterialInfo> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059375)

Комментарий исходника

```
Callback used to populate SListView
```

<a id="sym-1059384"></a>

## SMaterialEditorTitleBar::RequestRefresh

Source/Editor/MaterialEditor/Private/SMaterialEditorTitleBar.h, строка 41 · prototype

```
void SMaterialEditorTitleBar::RequestRefresh()
```

[Разбор связанной реализации](symbols-1060.md#sym-1059376)

Комментарий исходника

```
Request a refresh of the list view
```

<a id="sym-1059385"></a>

## SMaterialEditorTitleBar::GetTypeGlyph

Source/Editor/MaterialEditor/Private/SMaterialEditorTitleBar.h, строка 60 · prototype

```
const FSlateBrush * SMaterialEditorTitleBar::GetTypeGlyph() const
```

[Разбор связанной реализации](symbols-1060.md#sym-1059377)

Комментарий исходника

```
Get the icon to use
```

<a id="sym-1059386"></a>

## SMaterialEditorTitleBar::GetOuterGraph

Source/Editor/MaterialEditor/Private/SMaterialEditorTitleBar.h, строка 63 · prototype

```
UEdGraph * SMaterialEditorTitleBar::GetOuterGraph(UObject * Obj)
```

Комментарий исходника

```
Function to fetch outer class which is of type UEGraph.
```

<a id="sym-1059387"></a>

## SMaterialEditorTitleBar::OnBreadcrumbClicked

Source/Editor/MaterialEditor/Private/SMaterialEditorTitleBar.h, строка 66 · prototype

```
void SMaterialEditorTitleBar::OnBreadcrumbClicked(UEdGraph * const & Item)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059378)

Комментарий исходника

```
Helper methods
```

<a id="sym-1059388"></a>

## SMaterialEditorTitleBar::RebuildBreadcrumbTrail

Source/Editor/MaterialEditor/Private/SMaterialEditorTitleBar.h, строка 67 · prototype

```
void SMaterialEditorTitleBar::RebuildBreadcrumbTrail()
```

[Разбор связанной реализации](symbols-1060.md#sym-1059379)

<a id="sym-1059389"></a>

## SMaterialEditorTitleBar::GetTitleForOneCrumb

Source/Editor/MaterialEditor/Private/SMaterialEditorTitleBar.h, строка 68 · prototype

```
FText SMaterialEditorTitleBar::GetTitleForOneCrumb(const UEdGraph * BaseGraph,const UEdGraph * CurrGraph)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059380)

<a id="sym-1059390"></a>

## SMaterialEditorTopologyWidget::Construct

Source/Editor/MaterialEditor/Private/SMaterialEditorTopologyWidget.cpp, строка 27 · function

```
void SMaterialEditorTopologyWidget::Construct(const FArguments & InArgs,TWeakPtr<IMaterialEditor> InMaterialEditorPtr)
```

AST · строки 27–94

```
29 Записывает в MaterialEditorPtr значение InMaterialEditorPtr
32 Если (Substrate::IsSubstrateEnabled())
34   Операция — this->ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("ActionableMessage.Border")) .BorderBackgroundColor(FLinearColor(0.22f, 0.22f, 0.22f, 0.75f)) .Padding(FMargin(5.0f, 5.0f, 5.0f, 5.0f)) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Center) [ SNew(STextBlock) .ColorAndOpacity(FLinearColor::White) .ShadowColorAndOpacity(FLinearColor::Black) .ShadowOffset(FVector2D::UnitVector) .Text(LOCTEXT("MaterialTopology", "Material Topology")) ] +SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 5.0f, 0.0f, 0.0f) [ SNew(SWrapBox) .UseAllottedSize(true) + SWrapBox::Slot() .Padding(10.0f) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SAssignNew(MaterialBox, SBox) ] ] ] ]
69 Иначе
71   Операция — this->ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 5.0f, 0.0f, 0.0f) [ SNew(SWrapBox) .UseAllottedSize(true) +SWrapBox::Slot() .Padding(5.0f) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock) .ColorAndOpacity(FLinearColor::Yellow) .ShadowColorAndOpacity(FLinearColor::Black) .ShadowOffset(FVector2D::UnitVector) .Text(LOCTEXT("SubstrateWidgetNotEnable", "Details cannot be shown: Substrate is not enabled for this project (See the project settings window, rendering settings section).")) ] ] ]
```

<a id="sym-1059391"></a>

## SMaterialEditorTopologyWidget::GetContent

Source/Editor/MaterialEditor/Private/SMaterialEditorTopologyWidget.cpp, строка 96 · function

```
TSharedRef<SWidget> SMaterialEditorTopologyWidget::GetContent()
```

Возвращает результат SharedThis с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–99

```
98 Возвращает SharedThis(this)
```

<a id="sym-1059392"></a>

## SMaterialEditorTopologyWidget::~SMaterialEditorTopologyWidget

Source/Editor/MaterialEditor/Private/SMaterialEditorTopologyWidget.cpp, строка 101 · function

```
SMaterialEditorTopologyWidget::~SMaterialEditorTopologyWidget()
```

AST · строки 101–103

```
102 Пустое тело функции.
```

<a id="sym-1059393"></a>

## SMaterialEditorTopologyWidget::Tick

Source/Editor/MaterialEditor/Private/SMaterialEditorTopologyWidget.cpp, строка 106 · function

```
void SMaterialEditorTopologyWidget::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 106–168

```
108 Если (!bUpdateRequested || !Substrate::IsSubstrateEnabled())
110   Завершает вызов без значения
112 Записывает в bUpdateRequested значение false
114 Объявляет — FText SubstrateMaterialDescription;
115 Если (MaterialEditorPtr.IsValid())
117   Объявляет — TSharedPtr<IMaterialEditor> MaterialEditorPinned = MaterialEditorPtr.Pin();
118   Объявляет — FMaterialResource* MaterialResource = MaterialEditorPinned->GetMaterialInterface()->GetMaterialResource(GMaxRHIShaderPlatform);
120   Если (Cast<UMaterial>(MaterialEditorPinned->GetMaterialInterface()))
122     Объявляет — TSharedPtr<FMaterialEditor> MaterialEditor = StaticCastSharedPtr<FMaterialEditor>(MaterialEditorPinned);
123     Объявляет — UMaterial* MaterialForStats = MaterialEditor->bStatsFromPreviewMaterial ? MaterialEditor->Material : MaterialEditor->OriginalMaterial;
124     Записывает в MaterialResource значение MaterialForStats->GetMaterialResource(GMaxRHIShaderPlatform)
127   Записывает в SubstrateMaterialDescription значение FText::FromString(FString(TEXT("SubstrateMaterialDescription")))
129   Если (MaterialResource)
131     Объявляет — FString MaterialDescription;
132     Объявляет — FString MaterialBudget;
134     Объявляет — bool bMaterialOutOfBudgetHasBeenSimplified = false;
135     Объявляет — FMaterialShaderMap* ShaderMap = MaterialResource->GetGameThreadShaderMap();
136     Если (ShaderMap)
138       Объявляет — const FSubstrateMaterialCompilationOutput& CompilationOutput = ShaderMap->GetSubstrateMaterialCompilationOutput();
139       Объявляет — const uint32 FinalPixelByteCount = CompilationOutput.SubstrateUintPerPixel * sizeof(uint32);
140       Объявляет — const uint32 FinalPixelClosureCount = CompilationOutput.SubstrateClosureCount;
141       Записывает в bMaterialOutOfBudgetHasBeenSimplified значение CompilationOutput.bMaterialOutOfBudgetHasBeenSimplified > 0
144       Если (CompilationOutput.RootOperatorIndex >= 0)
146         Объявляет — const FMaterialLayersFunctions* LayersFunctions = MaterialResource->GetMaterialLayers();
147         Вызывает MaterialBox->SetContent(ProcessOperatorAsThumbnails(CompilationOutput, LayersFunctions))
149       Иначе
152         Объявляет — auto TreeError = SNew(SErrorText) .ErrorText(LOCTEXT("TreeError", "Tree Error")) .BackgroundColor(FSlateColor(EStyleColor::AccentRed));
155         Объявляет — const TSharedRef<SWidget>& TreeErrorAsShared = TreeError->AsShared();
156         Вызывает MaterialBox->SetContent(TreeErrorAsShared)
159     Иначе
161       Записывает в MaterialDescription значение TEXT("Shader map not found.")
162       Вызывает MaterialBox->SetContent(SNullWidget::NullWidget)
```

<a id="sym-1059394"></a>

## InternalProcessOperatorAsThumbnails

Source/Editor/MaterialEditor/Private/SMaterialEditorTopologyWidget.cpp, строка 170 · function

```
const TSharedRef<SWidget> InternalProcessOperatorAsThumbnails(const FSubstrateMaterialCompilationOutput & CompilationOutput,const FSubstrateOperator & Op,const TArray<FGuid> & InGuid,const FMaterialLayersFunctions * LayersFunctions,EStyleColor OverrideColor)
```

AST · строки 170–268

```
177 Объявляет — const bool bIsCurrent = false;
178 Объявляет — const EStyleColor Color0 = OverrideColor;
179 Объявляет — const EStyleColor Color1 = OverrideColor;
180 Выбор ветви — switch (Op.OperatorType)
182   Ветка SUBSTRATE_OPERATOR_WEIGHT
184     Объявляет — const EStyleColor Color = bIsCurrent ? EStyleColor::AccentGreen : OverrideColor;
185     Возвращает InternalProcessOperatorAsThumbnails(CompilationOutput, CompilationOutput.Operators[Op.LeftIndex], InGuid, LayersFunctions, Color)
187   Ветка SUBSTRATE_OPERATOR_VERTICAL
189     Объявляет — auto VerticalOperator = SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Fill) .HAlign(HAlign_Fill) [ InternalProcessOperatorAsThumbnails(CompilationOutput, CompilationOutput.Operators[Op.LeftIndex], InGuid, LayersFunctions, Color0) ] + SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Fill) .HAlign(HAlign_Fill) [ InternalProcessOperatorAsThumbnails(CompilationOutput, CompilationOutput.Operators[Op.RightIndex], InGuid, LayersFunctions, Color1) ];
204     Возвращает VerticalOperator->AsShared()
206   Ветка SUBSTRATE_OPERATOR_HORIZONTAL
207   Ветка SUBSTRATE_OPERATOR_SELECT
209     Объявляет — auto HorizontalOperator = SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Fill) .HAlign(HAlign_Fill) [ InternalProcessOperatorAsThumbnails(CompilationOutput, CompilationOutput.Operators[Op.LeftIndex], InGuid, LayersFunctions, Color0) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Fill) .HAlign(HAlign_Fill) [ InternalProcessOperatorAsThumbnails(CompilationOutput, CompilationOutput.Operators[Op.RightIndex], InGuid, LayersFunctions, Color1) ];
224     Возвращает HorizontalOperator->AsShared()
226   Ветка SUBSTRATE_OPERATOR_ADD
228     Объявляет — auto HorizontalOperator = SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Fill) .HAlign(HAlign_Fill) [ InternalProcessOperatorAsThumbnails(CompilationOutput, CompilationOutput.Operators[Op.LeftIndex], InGuid, LayersFunctions, Color0) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Fill) .HAlign(HAlign_Fill) [ InternalProcessOperatorAsThumbnails(CompilationOutput, CompilationOutput.Operators[Op.RightIndex], InGuid, LayersFunctions, Color1) ];
243     Возвращает HorizontalOperator->AsShared()
245   Ветка SUBSTRATE_OPERATOR_BSDF_LEGACY
246   Ветка SUBSTRATE_OPERATOR_BSDF
248     Объявляет — int32 ExpressionIndex = INDEX_NONE;
249     Объявляет — const float ThumbnailSize = 40.0f;
250     Объявляет — UObject* ThumbnailObject = nullptr;
252     Объявляет — const TSharedPtr<FAssetThumbnail> AssetThumbnail = MakeShareable(new FAssetThumbnail(ThumbnailObject, ThumbnailSize, ThumbnailSize, UThumbnailManager::Get().GetSharedThumbnailPool()));
253     Объявляет — TSharedRef<SWidget> ThumbnailWidget = SNew(SBorder) .Padding(2.0f) [ AssetThumbnail->MakeThumbnailWidget() ];
258     Вызывает AssetThumbnail->SetRealTime(true)
259     Возвращает ThumbnailWidget
263 Объявляет — static FString NoVisualization = FString(TEXT("Tree Operator Error"));
264 Объявляет — auto TreeOperatorError = SNew(SErrorText) .ErrorText(FText::FromString(NoVisualization)) .BackgroundColor(FSlateColor(EStyleColor::AccentRed));
267 Возвращает TreeOperatorError->AsShared()
```

<a id="sym-1059395"></a>

## SMaterialEditorTopologyWidget::ProcessOperatorAsThumbnails

Source/Editor/MaterialEditor/Private/SMaterialEditorTopologyWidget.cpp, строка 270 · function

```
const TSharedRef<SWidget> SMaterialEditorTopologyWidget::ProcessOperatorAsThumbnails(const FSubstrateMaterialCompilationOutput & CompilationOutput,const FMaterialLayersFunctions * LayersFunctions)
```

AST · строки 270–273

```
272 Возвращает InternalProcessOperatorAsThumbnails(CompilationOutput, CompilationOutput.Operators[CompilationOutput.RootOperatorIndex], TArray<FGuid>(), LayersFunctions, EStyleColor::MAX)
```

<a id="sym-1059396"></a>

## SMaterialEditorTopologyWidget::SLATE_BEGIN_ARGS

Source/Editor/MaterialEditor/Private/SMaterialEditorTopologyWidget.h, строка 23 · function

```
SMaterialEditorTopologyWidget::SLATE_BEGIN_ARGS(SMaterialEditorTopologyWidget)
```

AST · строки 23–25

```
24 Пустое тело функции.
```

<a id="sym-1059397"></a>

## SMaterialEditorTopologyWidget::SLATE_END_ARGS

Source/Editor/MaterialEditor/Private/SMaterialEditorTopologyWidget.h, строка 26 · prototype

```
SMaterialEditorTopologyWidget::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1059398"></a>

## SMaterialEditorTopologyWidget::UpdateFromMaterial

Source/Editor/MaterialEditor/Private/SMaterialEditorTopologyWidget.h, строка 30 · function

```
void SMaterialEditorTopologyWidget::UpdateFromMaterial()
```

Выполняет присваивание bUpdateRequested из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 30–30

```
30 Записывает в bUpdateRequested значение true
```

<a id="sym-1059399"></a>

## SMaterialEditorTopologyWidget::GetContent

Source/Editor/MaterialEditor/Private/SMaterialEditorTopologyWidget.h, строка 33 · prototype

```
TSharedRef<SWidget> SMaterialEditorTopologyWidget::GetContent()
```

[Разбор связанной реализации](symbols-1060.md#sym-1059391)

Комментарий исходника

```
Gets the widget contents of the app
```

<a id="sym-1059400"></a>

## SMaterialEditorTopologyWidget::~SMaterialEditorTopologyWidget

Source/Editor/MaterialEditor/Private/SMaterialEditorTopologyWidget.h, строка 35 · prototype

```
SMaterialEditorTopologyWidget::~SMaterialEditorTopologyWidget()
```

[Разбор связанной реализации](symbols-1060.md#sym-1059392)

<a id="sym-1059401"></a>

## SMaterialEditorTopologyWidget::Tick

Source/Editor/MaterialEditor/Private/SMaterialEditorTopologyWidget.h, строка 38 · prototype

```
void SMaterialEditorTopologyWidget::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059393)

Комментарий исходника

```
SWidget interface
```

<a id="sym-1059402"></a>

## SMaterialEditorTopologyWidget::ProcessOperatorAsThumbnails

Source/Editor/MaterialEditor/Private/SMaterialEditorTopologyWidget.h, строка 40 · prototype

```
const TSharedRef<SWidget> SMaterialEditorTopologyWidget::ProcessOperatorAsThumbnails(const struct FSubstrateMaterialCompilationOutput & CompilationOutput,const struct FMaterialLayersFunctions * LayersFunctions)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059395)

<a id="sym-1059403"></a>

## FMaterialEditorViewportClient::FMaterialEditorViewportClient

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 68 · prototype

```
FMaterialEditorViewportClient::FMaterialEditorViewportClient(TWeakPtr<IMaterialEditor> InMaterialEditor,FAdvancedPreviewScene & InPreviewScene,const TSharedRef<SMaterialEditor3DPreviewViewport> & InMaterialEditorViewport)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059411)

<a id="sym-1059404"></a>

## FMaterialEditorViewportClient::InputKey

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 71 · prototype

```
bool FMaterialEditorViewportClient::InputKey(const FInputKeyEventArgs & EventArgs)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059415)

Комментарий исходника

```
FEditorViewportClient interface
```

<a id="sym-1059405"></a>

## FMaterialEditorViewportClient::InputAxis

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 72 · prototype

```
bool FMaterialEditorViewportClient::InputAxis(const FInputKeyEventArgs & Args)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059416)

<a id="sym-1059406"></a>

## FMaterialEditorViewportClient::GetBackgroundColor

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 73 · prototype

```
FLinearColor FMaterialEditorViewportClient::GetBackgroundColor() const
```

[Разбор связанной реализации](symbols-1060.md#sym-1059417)

<a id="sym-1059407"></a>

## FMaterialEditorViewportClient::Tick

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 74 · prototype

```
void FMaterialEditorViewportClient::Tick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059412)

<a id="sym-1059408"></a>

## FMaterialEditorViewportClient::Draw

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 75 · prototype

```
void FMaterialEditorViewportClient::Draw(FViewport * Viewport,FCanvas * Canvas)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059413)

<a id="sym-1059409"></a>

## FMaterialEditorViewportClient::ShouldOrbitCamera

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 76 · prototype

```
bool FMaterialEditorViewportClient::ShouldOrbitCamera() const
```

[Разбор связанной реализации](symbols-1060.md#sym-1059414)

<a id="sym-1059410"></a>

## FMaterialEditorViewportClient::FocusViewportOnBounds

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 84 · prototype

```
void FMaterialEditorViewportClient::FocusViewportOnBounds(const FBoxSphereBounds Bounds,bool bInstant=false)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059418)

Комментарий исходника

```
Focuses the viewport to the center of the bounding box/sphere ensuring that the entire bounds are in view

@param Bounds   The bounds to focus
@param bInstant Whether or not to focus the viewport instantly or over time
```

<a id="sym-1059411"></a>

## FMaterialEditorViewportClient::FMaterialEditorViewportClient

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 95 · function

```
FMaterialEditorViewportClient::FMaterialEditorViewportClient(TWeakPtr<IMaterialEditor> InMaterialEditor,FAdvancedPreviewScene & InPreviewScene,const TSharedRef<SMaterialEditor3DPreviewViewport> & InMaterialEditorViewport)
```

AST · строки 95–123

```
96 Инициализирует — : FEditorViewportClient(nullptr, &InPreviewScene, StaticCastSharedRef<SEditorViewport>(InMaterialEditorViewport)) , MaterialEditorPtr(InMaterialEditor)
100 Записывает в DrawHelper.bDrawPivot значение false
101 Записывает в DrawHelper.bDrawWorldBox значение false
102 Записывает в DrawHelper.bDrawKillZ значение false
103 Записывает в DrawHelper.bDrawGrid значение false
104 Записывает в DrawHelper.GridColorAxis значение FColor(80,80,80)
105 Записывает в DrawHelper.GridColorMajor значение FColor(72,72,72)
106 Записывает в DrawHelper.GridColorMinor значение FColor(64,64,64)
107 Записывает в DrawHelper.PerspectiveGridSize значение UE_OLD_HALF_WORLD_MAX1
109 Вызывает SetViewMode(VMI_Lit)
111 Вызывает EngineShowFlags.DisableAdvancedFeatures()
112 Вызывает EngineShowFlags.SetSnap(0)
113 Вызывает EngineShowFlags.SetSeparateTranslucency(true)
115 Вызывает OverrideNearClipPlane(1.0f)
116 Записывает в bUsingOrbitCamera значение true
119 Вызывает Widget->SetDefaultVisibility(false)
121 Записывает в AdvancedPreviewScene значение &InPreviewScene
```

<a id="sym-1059412"></a>

## FMaterialEditorViewportClient::Tick

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 127 · function

```
void FMaterialEditorViewportClient::Tick(float DeltaSeconds)
```

AST · строки 127–133

```
129 Вызывает FEditorViewportClient::Tick(DeltaSeconds)
132 Вызывает PreviewScene->GetWorld()->Tick(LEVELTICK_All, DeltaSeconds)
```

<a id="sym-1059413"></a>

## FMaterialEditorViewportClient::Draw

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 136 · function

```
void FMaterialEditorViewportClient::Draw(FViewport * InViewport,FCanvas * Canvas)
```

AST · строки 136–144

```
138 Вызывает FEditorViewportClient::Draw(InViewport, Canvas)
140 Если (MaterialEditorPtr.IsValid())
142   Вызывает MaterialEditorPtr.Pin()->DrawMessages(InViewport, Canvas)
```

<a id="sym-1059414"></a>

## FMaterialEditorViewportClient::ShouldOrbitCamera

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 146 · function

```
bool FMaterialEditorViewportClient::ShouldOrbitCamera() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 146–150

```
149 Возвращает true
```

<a id="sym-1059415"></a>

## FMaterialEditorViewportClient::InputKey

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 152 · function

```
bool FMaterialEditorViewportClient::InputKey(const FInputKeyEventArgs & EventArgs)
```

AST · строки 152–162

```
154 Объявляет — bool bHandled = FEditorViewportClient::InputKey(EventArgs);
157 Обновляет bHandled операцией |= с InputTakeScreenshot(EventArgs.Viewport, EventArgs.Key, EventArgs.Event)
159 Обновляет bHandled операцией |= с AdvancedPreviewScene->HandleInputKey(EventArgs)
161 Возвращает bHandled
```

<a id="sym-1059416"></a>

## FMaterialEditorViewportClient::InputAxis

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 164 · function

```
bool FMaterialEditorViewportClient::InputAxis(const FInputKeyEventArgs & Args)
```

AST · строки 164–182

```
166 Объявляет — bool bResult = true;
168 Если (!bDisableInput)
170   Записывает в bResult значение AdvancedPreviewScene->HandleViewportInput(Args.Viewport, Args.InputDevice, Args.Key, Args.AmountDepressed, Args.DeltaTime, Args.NumSamples, Args.IsGamepad())
171   Если (bResult)
173     Вызывает Invalidate()
175   Иначе
177     Записывает в bResult значение FEditorViewportClient::InputAxis(Args)
181 Возвращает bResult
```

<a id="sym-1059417"></a>

## FMaterialEditorViewportClient::GetBackgroundColor

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 184 · function

```
FLinearColor FMaterialEditorViewportClient::GetBackgroundColor() const
```

AST · строки 184–211

```
186 Если (AdvancedPreviewScene != nullptr)
188   Возвращает AdvancedPreviewScene->GetBackgroundColor()
190 Иначе
192   Объявляет — FLinearColor BackgroundColor = FLinearColor::Black;
193   Если (MaterialEditorPtr.IsValid())
195     Объявляет — UMaterialInterface* MaterialInterface = MaterialEditorPtr.Pin()->GetMaterialInterface();
196     Если (MaterialInterface)
198       Объявляет — const EBlendMode PreviewBlendMode = (EBlendMode)MaterialInterface->GetBlendMode();
199       Если (IsModulateBlendMode(*MaterialInterface))
201         Записывает в BackgroundColor значение FLinearColor::White
203       Иначе
203         Если (IsTranslucentOnlyBlendMode(*MaterialInterface) || IsAlphaCompositeBlendMode(*MaterialInterface) || IsAlphaHoldoutBlendMode(*MaterialInterface))
205           Записывает в BackgroundColor значение FColor(64, 64, 64)
209   Возвращает BackgroundColor
```

<a id="sym-1059418"></a>

## FMaterialEditorViewportClient::FocusViewportOnBounds

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 213 · function

```
void FMaterialEditorViewportClient::FocusViewportOnBounds(const FBoxSphereBounds Bounds,bool bInstant)
```

AST · строки 213–254

```
215 Объявляет — const FVector Position = Bounds.Origin;
216 Объявляет — float Radius = Bounds.SphereRadius;
218 Объявляет — float AspectToUse = AspectRatio;
219 Объявляет — FIntPoint ViewportSize = Viewport->GetSizeXY();
220 Если (!bUseControllingActorViewInfo && ViewportSize.X > 0 && ViewportSize.Y > 0)
222   Записывает в AspectToUse значение Viewport->GetDesiredAspectRatio()
225 Объявляет — const bool bEnable = false;
226 Вызывает ToggleOrbitCamera(bEnable)
233 Если (AspectToUse > 1.0f)
235   Обновляет Radius операцией *= с AspectToUse
244 Объявляет — const float HalfFOVRadians = FMath::DegreesToRadians(ViewFOV / 2.0f);
245 Объявляет — const float DistanceFromSphere = Radius / FMath::Sin(HalfFOVRadians);
246 Объявляет — FViewportCameraTransform& ViewTransform = GetViewTransform();
247 Объявляет — FVector CameraOffsetVector = ViewTransform.GetRotation().Vector() * -DistanceFromSphere;
249 Вызывает ViewTransform.SetLookAt(Position)
250 Вызывает ViewTransform.TransitionToLocation(Position + CameraOffsetVector, EditorViewportWidget, bInstant)
253 Вызывает Invalidate()
```

<a id="sym-1059419"></a>

## SMaterialEditor3DPreviewViewport::Construct

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 256 · function

```
void SMaterialEditor3DPreviewViewport::Construct(const FArguments & InArgs)
```

AST · строки 256–301

```
258 Записывает в MaterialEditorPtr значение InArgs._MaterialEditor
259 Записывает в PreviewMaterialPtr значение InArgs._PreviewMaterial
261 Записывает в AdvancedPreviewScene значение MakeShareable(new FAdvancedPreviewScene(FPreviewScene::ConstructionValues()))
264 Объявляет — UWorld* PreviewWorld = AdvancedPreviewScene->GetWorld();
265 Если (PreviewWorld != nullptr && GWorld != nullptr && GWorld->Scene != nullptr)
267   Вызывает PreviewWorld->ShaderPlatformChanged(GWorld->Scene->GetShaderPlatform())
270 Объявляет — UEditorEngine* Editor = CastChecked<UEditorEngine>(GEngine);
271 Записывает в PreviewFeatureLevelChangedHandle значение Editor->OnPreviewShaderPlatformChanged().AddLambda([this](EShaderPlatform NewShaderPlatform) { AdvancedPreviewScene->GetWorld()->ShaderPlatformChanged(NewShaderPlatform); })
277 Записывает в PreviewPrimType значение TPT_None
279 Вызывает SEditorViewport::Construct( SEditorViewport::FArguments() )
281 Записывает в PreviewMaterial значение nullptr
282 Записывает в PreviewMeshComponent значение nullptr
283 Записывает в PostProcessVolumeActor значение nullptr
285 Объявляет — UMaterialInterface* Material = GetPreviewingMaterialInterface();
286 Если (Material)
288   Вызывает SetPreviewMaterial(Material)
292 Если (const UMaterialEditorOptions* MaterialEditorOptions = UMaterialEditorOptions::Get())
294   Вызывает SetPreviewAsset(MaterialEditorOptions->GetPreviewMesh())
297 Записывает в OnPropertyChangedHandle значение FCoreUObjectDelegates::FOnObjectPropertyChanged::FDelegate::CreateRaw(this, &SMaterialEditor3DPreviewViewport::OnPropertyChanged)
298 Записывает в OnPropertyChangedHandleDelegateHandle значение FCoreUObjectDelegates::OnObjectPropertyChanged.Add(OnPropertyChangedHandle)
300 Вызывает UE::AdvancedPreviewScene::BindDefaultOnSettingsChangedHandler(AdvancedPreviewScene, EditorViewportClient)
```

<a id="sym-1059420"></a>

## SMaterialEditor3DPreviewViewport::Construct::__anon0f18ef640102

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 272 · function

```
SMaterialEditor3DPreviewViewport::Construct::__anon0f18ef640102(EShaderPlatform NewShaderPlatform)
```

Лямбда AST · строки 272–274

```
271 Захват лямбды — [this]
273 Вызывает AdvancedPreviewScene->GetWorld()->ShaderPlatformChanged(NewShaderPlatform)
```

<a id="sym-1059421"></a>

## SMaterialEditor3DPreviewViewport::~SMaterialEditor3DPreviewViewport

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 303 · function

```
SMaterialEditor3DPreviewViewport::~SMaterialEditor3DPreviewViewport()
```

AST · строки 303–315

```
305 Вызывает CastChecked<UEditorEngine>(GEngine)->OnPreviewShaderPlatformChanged().Remove(PreviewFeatureLevelChangedHandle)
307 Если (PreviewMeshComponent != nullptr)
309   Вызывает PreviewMeshComponent->OverrideMaterials.Empty()
312 Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.Remove(OnPropertyChangedHandleDelegateHandle)
314 Записывает в PostProcessVolumeActor значение nullptr
```

<a id="sym-1059422"></a>

## SMaterialEditor3DPreviewViewport::AddReferencedObjects

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 317 · function

```
void SMaterialEditor3DPreviewViewport::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 317–322

```
319 Вызывает Collector.AddReferencedObject( PreviewMeshComponent )
320 Вызывает Collector.AddReferencedObject( PreviewMaterial )
321 Вызывает Collector.AddReferencedObject( PostProcessVolumeActor )
```

<a id="sym-1059423"></a>

## SMaterialEditor3DPreviewViewport::RefreshViewport

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 324 · function

```
void SMaterialEditor3DPreviewViewport::RefreshViewport()
```

AST · строки 324–351

```
327 Если (PreviewMeshComponent != nullptr)
329   Вызывает PreviewMeshComponent->MarkRenderStateDirty()
331 Вызывает SceneViewport->InvalidateDisplay()
333 Если (EditorViewportClient.IsValid() && AdvancedPreviewScene.IsValid())
335   Объявляет — UAssetViewerSettings* Settings = UAssetViewerSettings::Get();
336   Объявляет — const int32 ProfileIndex = AdvancedPreviewScene->GetCurrentProfileIndex();
337   Если (Settings->Profiles.IsValidIndex(ProfileIndex))
339     Вызывает AdvancedPreviewScene->UpdateScene(Settings->Profiles[ProfileIndex])
340     Если (Settings->Profiles[ProfileIndex].bRotateLightingRig && !EditorViewportClient->IsRealtime())
342       Вызывает EditorViewportClient->SetRealtime(true)
348 Если (SubstrateWidget)
349   Вызывает SubstrateWidget->UpdateFromMaterial()
```

<a id="sym-1059424"></a>

## SMaterialEditor3DPreviewViewport::SetPreviewAsset

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 353 · function

```
bool SMaterialEditor3DPreviewViewport::SetPreviewAsset(UObject * InAsset)
```

AST · строки 353–513

```
355 Объявляет — UMaterialEditorOptions* MaterialEditorOptions = UMaterialEditorOptions::Get();
356 Если (MaterialEditorPtr.IsValid() && !MaterialEditorPtr.Pin()->ApproveSetPreviewAsset(InAsset))
359   Если (MaterialEditorOptions)
361     Записывает в InAsset значение MaterialEditorOptions->GetPreviewMesh()
363   Иначе
365     Записывает в InAsset значение GUnrealEd->GetThumbnailManager()->EditorSphere
369 Если (InAsset == nullptr)
372   Возвращает true
376 Если (PreviewMeshComponent == InAsset)
379   Возвращает true
382 Если (PreviewMeshComponent && FComponentAssetBrokerage::GetAssetFromComponent(PreviewMeshComponent) == InAsset)
385   Возвращает true
389 Если (PreviewMeshComponent != nullptr)
391   Вызывает AdvancedPreviewScene->RemoveComponent(PreviewMeshComponent)
392   Записывает в PreviewMeshComponent значение nullptr
395 Объявляет — FTransform Transform = FTransform::Identity;
397 Если (UStaticMesh* StaticMesh = Cast<UStaticMesh>(InAsset))
400   Объявляет — UStaticMeshComponent* NewSMComponent = NewObject<UMaterialEditorMeshComponent>(GetTransientPackage(), NAME_None, RF_Transient);
401   Вызывает NewSMComponent->SetStaticMesh(StaticMesh)
403   Записывает в PreviewMeshComponent значение NewSMComponent
406   Если (StaticMesh == GUnrealEd->GetThumbnailManager()->EditorCylinder)
408     Записывает в PreviewPrimType значение TPT_Cylinder
410   Иначе
410     Если (StaticMesh == GUnrealEd->GetThumbnailManager()->EditorCube)
412       Записывает в PreviewPrimType значение TPT_Cube
414     Иначе
414       Если (StaticMesh == GUnrealEd->GetThumbnailManager()->EditorSphere)
416         Записывает в PreviewPrimType значение TPT_Sphere
418       Иначе
418         Если (StaticMesh == GUnrealEd->GetThumbnailManager()->EditorPlane)
420           Записывает в PreviewPrimType значение TPT_Plane
422           Объявляет — const FRotator PlaneRotation(0.0f, 180.0f, 0.0f);
423           Вызывает Transform.SetRotation(FQuat(PlaneRotation))
425         Иначе
425           Если (StaticMesh == GUnrealEd->GetThumbnailManager()->EditorShaderBall)
427             Записывает в PreviewPrimType значение TPT_ShaderBall
429           Иначе
431             Записывает в PreviewPrimType значение TPT_None
434 Иначе
434   Если (InAsset != nullptr)
437     Если (TSubclassOf<UActorComponent> ComponentClass = FComponentAssetBrokerage::GetPrimaryComponentForAsset(InAsset->GetClass()))
439       Если (ComponentClass->IsChildOf(UMeshComponent::StaticClass()))
441         Записывает в PreviewMeshComponent значение NewObject<UMeshComponent>(GetTransientPackage(), ComponentClass, NAME_None, RF_Transient)
443         Вызывает FComponentAssetBrokerage::AssignAssetToComponent(PreviewMeshComponent, InAsset)
445         Записывает в PreviewPrimType значение TPT_None
451 Если (PreviewMeshComponent != nullptr)
453   Если (GEditor->PreviewPlatform.GetEffectivePreviewFeatureLevel() <= ERHIFeatureLevel::ES3_1)
455     Вызывает PreviewMeshComponent->SetMobility(EComponentMobility::Static)
457   Вызывает AdvancedPreviewScene->AddComponent(PreviewMeshComponent, Transform)
458   Вызывает AdvancedPreviewScene->SetFloorOffset(-PreviewMeshComponent->Bounds.Origin.Z + PreviewMeshComponent->Bounds.BoxExtent.Z)
461   Вызывает MaterialSlots.Empty()
462   Объявляет — bool bValidMesh = false;
463   Если (UStaticMesh* SM = Cast<UStaticMesh>(InAsset))
465     Объявляет — const TArray<FStaticMaterial>& StaticMatInfos = SM->GetStaticMaterials();
466     Перебор — for (const TConstEnumerateRef<FStaticMaterial> Slot : EnumerateRange(StaticMatInfos))
468       Объявляет — const bool bEnabled = MaterialEditorOptions ? MaterialEditorOptions->PreviewMeshMaterialSlots.Contains(Slot.GetIndex()) : true;
469       Вызывает MaterialSlots.Add({ Slot->MaterialSlotName, Slot->MaterialInterface, bEnabled})
471     Записывает в bValidMesh значение true
473   Иначе
473     Если (USkeletalMesh* SK = Cast<USkeletalMesh>(InAsset))
475       Объявляет — const TArray<FSkeletalMaterial>& SkeletalMatInfos = SK->GetMaterials();
476       Перебор — for (const TConstEnumerateRef<FSkeletalMaterial> Slot : EnumerateRange(SkeletalMatInfos))
478         Объявляет — const bool bEnabled = MaterialEditorOptions ? MaterialEditorOptions->PreviewMeshMaterialSlots.Contains(Slot.GetIndex()) : true;
479         Вызывает MaterialSlots.Add({ Slot->MaterialSlotName, Slot->MaterialInterface, bEnabled })
481       Записывает в bValidMesh значение true
484   Если (bValidMesh)
486     Если (PreviewPrimType != TPT_None)
488       Если (PreviewMaterial)
490         Записывает в PreviewMaterial->PreviewMesh значение nullptr
493     Иначе
495       Если (PreviewMaterial)
497         Записывает в PreviewMaterial->PreviewMesh значение InAsset->GetPathName()
502     Если (MaterialEditorOptions)
504       Вызывает MaterialEditorOptions->SetPreviewMesh(InAsset)
510 Вызывает SetPreviewMaterial(PreviewMaterial)
512 Возвращает (PreviewMeshComponent != nullptr)
```

<a id="sym-1059425"></a>

## SMaterialEditor3DPreviewViewport::SetPreviewAssetByName

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 515 · function

```
bool SMaterialEditor3DPreviewViewport::SetPreviewAssetByName(const TCHAR * InAssetName)
```

AST · строки 515–526

```
517 Объявляет — bool bSuccess = false;
518 Если ((InAssetName != nullptr) && (*InAssetName != 0))
520   Если (UObject* Asset = LoadObject<UObject>(nullptr, InAssetName))
522     Записывает в bSuccess значение SetPreviewAsset(Asset)
525 Возвращает bSuccess
```

<a id="sym-1059426"></a>

## GetUserSceneTextureInputs

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 529 · function

```
void GetUserSceneTextureInputs(UMaterialInterface * Material,TSet<FName> & OutUserSceneTextures)
```

AST · строки 529–582

```
531 Объявляет — UMaterial* BaseMaterial = Material->GetBaseMaterial();
532 Если (BaseMaterial)
535   Объявляет — TMap<FName, FName> NewInputs;
536   Объявляет — TArray<const UMaterialExpressionUserSceneTexture*> UserSceneTextureExpressions;
537   Вызывает BaseMaterial->GetAllExpressionsInMaterialAndFunctionsOfType(UserSceneTextureExpressions)
539   Перебор — for (const UMaterialExpressionUserSceneTexture* UserSceneTextureExpression : UserSceneTextureExpressions)
541     Если (!UserSceneTextureExpression->UserSceneTexture.IsNone())
543       Вызывает NewInputs.Add(UserSceneTextureExpression->UserSceneTexture, NAME_None)
548   Объявляет — TSet<UMaterialInterface*> MaterialDependencies;
549   Вызывает Material->GetDependencies(MaterialDependencies)
551   Перебор — for (UMaterialInterface* MaterialDependency : MaterialDependencies)
553     Объявляет — UMaterialInstanceConstant* MaterialInstance = Cast<UMaterialInstanceConstant>(MaterialDependency);
554     Если (MaterialInstance)
556       Перебор — for (FUserSceneTextureOverride& Override : MaterialInstance->UserSceneTextureOverrides)
558         Объявляет — FName* FoundInput = NewInputs.Find(Override.Key);
561         Если (FoundInput && FoundInput->IsNone())
563           Записывает в *FoundInput значение Override.Value
570   Перебор — for (auto NewInputIterator : NewInputs)
572     Если (!NewInputIterator.Value.IsNone())
574       Вызывает OutUserSceneTextures.Add(NewInputIterator.Value)
576     Иначе
578       Вызывает OutUserSceneTextures.Add(NewInputIterator.Key)
```

<a id="sym-1059427"></a>

## IsParentOfEditedMaterialInstance

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 584 · function

```
bool IsParentOfEditedMaterialInstance(const FMaterialEditor * MaterialEditor,const TArray<UMaterialInstanceConstant * > & EditedMaterialInstances)
```

AST · строки 584–595

```
586 Перебор — for (UMaterialInstanceConstant* OtherInstance : EditedMaterialInstances)
588   Объявляет — UMaterial* BaseMaterial = OtherInstance->GetBaseMaterial();
589   Если (BaseMaterial == MaterialEditor->Material || BaseMaterial == MaterialEditor->OriginalMaterial)
591     Возвращает true
594 Возвращает false
```

<a id="sym-1059428"></a>

## IsParentOfEditedMaterialInstance

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 597 · function

```
bool IsParentOfEditedMaterialInstance(UMaterialInstanceConstant * EditedMaterialInstance,const TArray<UMaterialInstanceConstant * > & EditedMaterialInstances)
```

AST · строки 597–613

```
599 Перебор — for (UMaterialInstanceConstant* OtherInstance : EditedMaterialInstances)
601   Если (OtherInstance != EditedMaterialInstance)
603     Объявляет — FMaterialInheritanceChain OtherInheritanceChain;
604     Вызывает OtherInstance->GetMaterialInheritanceChain(OtherInheritanceChain)
606     Если (OtherInheritanceChain.MaterialInstances.Contains(EditedMaterialInstance))
608       Возвращает true
612 Возвращает false
```

<a id="sym-1059429"></a>

## GetUserSceneTextureDependencies

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 617 · function

```
void GetUserSceneTextureDependencies(UMaterialInterface * Material,TSet<UMaterialInterface * > & OutDependencies,TSet<FName> & OutMissingInputs)
```

AST · строки 617–716

```
620 Объявляет — TSet<FName> InputsToProcess;
621 Вызывает GetUserSceneTextureInputs(Material, InputsToProcess)
622 Если (InputsToProcess.IsEmpty())
624   Завершает вызов без значения
628 Объявляет — TMap<FName, TSet<UMaterialInterface*>> MaterialsByUserSceneTextureOutput;
630 Объявляет — UAssetEditorSubsystem* AssetEditorSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>();
631 Объявляет — TArray<UObject*> EditedAssets = AssetEditorSubsystem->GetAllEditedAssets();
634 Объявляет — TArray<UMaterialInstanceConstant*> EditedMaterialInstances;
635 Перебор — for (UObject* EditedAsset : EditedAssets)
637   Объявляет — UMaterialInstanceConstant* EditedMaterialInstance = Cast<UMaterialInstanceConstant>(EditedAsset);
638   Если (EditedMaterialInstance)
640     Вызывает EditedMaterialInstances.Add(EditedMaterialInstance)
644 Перебор — for (UObject* EditedAsset : EditedAssets)
646   Объявляет — UPreviewMaterial* EditedMaterial = Cast<UPreviewMaterial>(EditedAsset);
648   Если (EditedMaterial && EditedMaterial != Material && EditedMaterial->IsPostProcessMaterial() && !EditedMaterial->UserSceneTexture.IsNone())
650     Объявляет — TArray<IAssetEditorInstance*> Editors = AssetEditorSubsystem->FindEditorsForAsset(EditedAsset);
651     Если (!Editors.IsEmpty() && Editors[0]->GetEditorName() == FName("MaterialEditor"))
653       Объявляет — const FMaterialEditor* MaterialEditor = (const FMaterialEditor*)Editors[0];
658       Если (!MaterialEditor->bDestructing && !IsParentOfEditedMaterialInstance(MaterialEditor, EditedMaterialInstances))
660         Вызывает MaterialsByUserSceneTextureOutput.FindOrAdd(EditedMaterial->UserSceneTexture).Add(EditedMaterial)
665   Объявляет — UMaterialInstanceConstant* EditedMaterialInstance = Cast<UMaterialInstanceConstant>(EditedAsset);
668   Если (EditedMaterialInstance && EditedMaterialInstance != Material && !IsParentOfEditedMaterialInstance(EditedMaterialInstance, EditedMaterialInstances))
670     Объявляет — UMaterial* BaseMaterial = EditedMaterialInstance->GetMaterial();
672     Если (BaseMaterial->IsPostProcessMaterial())
674       Объявляет — FName UserSceneTextureOutput = EditedMaterialInstance->GetUserSceneTextureOutput(BaseMaterial);
675       Если (UserSceneTextureOutput != NAME_None)
677         Объявляет — TArray<IAssetEditorInstance*> Editors = AssetEditorSubsystem->FindEditorsForAsset(EditedAsset);
678         Если (!Editors.IsEmpty() && Editors[0]->GetEditorName() == FName("MaterialInstanceEditor"))
680           Объявляет — const FMaterialInstanceEditor* MaterialInstanceEditor = (const FMaterialInstanceEditor*)Editors[0];
682           Если (!MaterialInstanceEditor->IsDestructing())
684             Вызывает MaterialsByUserSceneTextureOutput.FindOrAdd(UserSceneTextureOutput).Add(EditedMaterialInstance)
694 Цикл — for (int32 ElementIndex = 0; ElementIndex < InputsToProcess.Num(); ++ElementIndex)
697   Объявляет — FName Input = InputsToProcess[FSetElementId::FromInteger(ElementIndex)];
698   Объявляет — TSet<UMaterialInterface*>* MaterialsGeneratingInput = MaterialsByUserSceneTextureOutput.Find(Input);
700   Если (MaterialsGeneratingInput)
703     Вызывает OutDependencies.Append(*MaterialsGeneratingInput)
706     Перебор — for (UMaterialInterface* MaterialGeneratingOutput : *MaterialsGeneratingInput)
708       Вызывает GetUserSceneTextureInputs(MaterialGeneratingOutput, InputsToProcess)
711   Иначе
713     Вызывает OutMissingInputs.Add(Input)
```

<a id="sym-1059430"></a>

## SMaterialEditor3DPreviewViewport::SetPreviewMaterial

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 718 · function

```
void SMaterialEditor3DPreviewViewport::SetPreviewMaterial(UMaterialInterface * InMaterialInterface)
```

AST · строки 718–812

```
720 Если (!InMaterialInterface)
722   Завершает вызов без значения
725 Записывает в PreviewMaterial значение InMaterialInterface
728 Если (PreviewMaterial->GetMaterial()->IsPostProcessMaterial())
730   Если (PostProcessVolumeActor == nullptr)
732     Записывает в PostProcessVolumeActor значение GetWorld()->SpawnActor<APostProcessVolume>(APostProcessVolume::StaticClass(), FTransform::Identity)
734     Вызывает GetViewportClient()->EngineShowFlags.SetPostProcessing(true)
735     Вызывает GetViewportClient()->EngineShowFlags.SetPostProcessMaterial(true)
739   Вызывает PostProcessVolumeActor->Settings.WeightedBlendables.Array.Empty(1)
744   Объявляет — TSet<UMaterialInterface*> UserSceneTextureDependencies;
745   Объявляет — TSet<FName> UserSceneTextureMissingInputs;
747   Вызывает GetUserSceneTextureDependencies(PreviewMaterial, UserSceneTextureDependencies, UserSceneTextureMissingInputs)
752   Цикл — for (int32 DependencyIndex = UserSceneTextureDependencies.Num() - 1; DependencyIndex >= 0; --DependencyIndex)
754     Объявляет — UMaterialInterface* Dependency = UserSceneTextureDependencies[FSetElementId::FromInteger(DependencyIndex)];
755     Вызывает PostProcessVolumeActor->AddOrUpdateBlendable(Dependency)
759   Вызывает check (PreviewMaterial != nullptr)
760   Вызывает PostProcessVolumeActor->AddOrUpdateBlendable(PreviewMaterial)
761   Записывает в PostProcessVolumeActor->bEnabled значение true
762   Записывает в PostProcessVolumeActor->BlendWeight значение 1.0f
763   Записывает в PostProcessVolumeActor->bUnbound значение true
766   Записывает в PostProcessVolumeActor->Settings.PreviewBlendable значение PreviewMaterial
769   Если (PreviewMeshComponent != nullptr)
771     Вызывает PreviewMeshComponent->OverrideMaterials.Empty()
772     Вызывает PreviewMeshComponent->MarkRenderStateDirty()
775   Вызывает GetViewportClient()->RedrawRequested(GetSceneViewport().Get())
777 Иначе
780   Если (PreviewMeshComponent != nullptr)
782     Объявляет — int32 NumMaterialSlots = PreviewMeshComponent->GetNumMaterials();
783     Если (NumMaterialSlots == MaterialSlots.Num())
786       Вызывает PreviewMeshComponent->OverrideMaterials.SetNum(NumMaterialSlots, EAllowShrinking::Yes)
787       Цикл — for (int32 SlotIndex = 0; SlotIndex < NumMaterialSlots; SlotIndex++)
789         Записывает в PreviewMeshComponent->OverrideMaterials[SlotIndex] значение MaterialSlots[SlotIndex].bSlotEnabled ? PreviewMaterial : nullptr
791         Если (UMaterialEditorOptions* MaterialEditorOptions = UMaterialEditorOptions::Get())
793           Если (MaterialSlots[SlotIndex].bSlotEnabled)
795             Вызывает MaterialEditorOptions->PreviewMeshMaterialSlots.Add(SlotIndex)
797           Иначе
799             Вызывает MaterialEditorOptions->PreviewMeshMaterialSlots.Remove(SlotIndex)
803       Вызывает PreviewMeshComponent->MarkRenderStateDirty()
807   Записывает в PostProcessVolumeActor значение nullptr
810 Вызывает FMaterialEditor::UpdateThumbnailInfoPreviewMesh(PreviewMaterial)
811 Вызывает RefreshViewport()
```

<a id="sym-1059431"></a>

## SMaterialEditor3DPreviewViewport::OnAddedToTab

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 814 · function

```
void SMaterialEditor3DPreviewViewport::OnAddedToTab(const TSharedRef<SDockTab> & OwnerTab)
```

Выполняет присваивание ParentTab из OwnerTab. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 814–817

```
816 Записывает в ParentTab значение OwnerTab
```

<a id="sym-1059432"></a>

## SMaterialEditor3DPreviewViewport::IsVisible

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 819 · function

```
bool SMaterialEditor3DPreviewViewport::IsVisible() const
```

AST · строки 819–822

```
821 Возвращает ViewportWidget.IsValid() && (!ParentTab.IsValid() || ParentTab.Pin()->IsForeground()) && SEditorViewport::IsVisible()
```

<a id="sym-1059433"></a>

## SMaterialEditor3DPreviewViewport::BindCommands

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 824 · function

```
void SMaterialEditor3DPreviewViewport::BindCommands()
```

AST · строки 824–883

```
826 Вызывает SEditorViewport::BindCommands()
828 Объявляет — const FMaterialEditorCommands& Commands = FMaterialEditorCommands::Get();
830 Если (MaterialEditorPtr.IsValid())
832   Вызывает CommandList->Append(MaterialEditorPtr.Pin()->GetToolkitCommands())
836 Вызывает CommandList->MapAction( Commands.SetCylinderPreview, FExecuteAction::CreateSP( this, &SMaterialEditor3DPreviewViewport::OnSetPreviewPrimitive, TPT_Cylinder), FCanExecuteAction(), FIsActionChecked::CreateSP( this, &SMaterialEditor3DPreviewViewport::IsPreviewPrimitiveChecked, TPT_Cylinder ) )
842 Вызывает CommandList->MapAction( Commands.SetSpherePreview, FExecuteAction::CreateSP( this, &SMaterialEditor3DPreviewViewport::OnSetPreviewPrimitive, TPT_Sphere), FCanExecuteAction(), FIsActionChecked::CreateSP( this, &SMaterialEditor3DPreviewViewport::IsPreviewPrimitiveChecked, TPT_Sphere ) )
848 Вызывает CommandList->MapAction( Commands.SetPlanePreview, FExecuteAction::CreateSP( this, &SMaterialEditor3DPreviewViewport::OnSetPreviewPrimitive, TPT_Plane), FCanExecuteAction(), FIsActionChecked::CreateSP( this, &SMaterialEditor3DPreviewViewport::IsPreviewPrimitiveChecked, TPT_Plane ) )
854 Вызывает CommandList->MapAction( Commands.SetCubePreview, FExecuteAction::CreateSP( this, &SMaterialEditor3DPreviewViewport::OnSetPreviewPrimitive, TPT_Cube), FCanExecuteAction(), FIsActionChecked::CreateSP( this, &SMaterialEditor3DPreviewViewport::IsPreviewPrimitiveChecked, TPT_Cube ) )
860 Вызывает CommandList->MapAction( Commands.SetShaderBallPreview, FExecuteAction::CreateSP( this, &SMaterialEditor3DPreviewViewport::OnSetPreviewPrimitive, TPT_ShaderBall), FCanExecuteAction(), FIsActionChecked::CreateSP( this, &SMaterialEditor3DPreviewViewport::IsPreviewPrimitiveChecked, TPT_ShaderBall ) )
866 Вызывает CommandList->MapAction( Commands.SetPreviewMeshFromSelection, FExecuteAction::CreateSP( this, &SMaterialEditor3DPreviewViewport::OnSetPreviewMeshFromSelection ), FCanExecuteAction(), FIsActionChecked::CreateSP( this, &SMaterialEditor3DPreviewViewport::IsPreviewMeshFromSelectionChecked ) )
872 Вызывает CommandList->MapAction( Commands.SelectPreviewMeshMaterialSlots, FExecuteAction::CreateSP(this, &SMaterialEditor3DPreviewViewport::OnSetPreviewMeshMaterialSlots), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SMaterialEditor3DPreviewViewport::DoesPreviewMeshContainSlots))
878 Вызывает CommandList->MapAction( Commands.TogglePreviewBackground, FExecuteAction::CreateSP( this, &SMaterialEditor3DPreviewViewport::TogglePreviewBackground ), FCanExecuteAction(), FIsActionChecked::CreateSP( this, &SMaterialEditor3DPreviewViewport::IsTogglePreviewBackgroundChecked ) )
```

<a id="sym-1059434"></a>

## SMaterialEditor3DPreviewViewport::OnFocusViewportToSelection

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 885 · function

```
void SMaterialEditor3DPreviewViewport::OnFocusViewportToSelection()
```

AST · строки 885–891

```
887 Если ( PreviewMeshComponent != nullptr )
889   Вызывает EditorViewportClient->FocusViewportOnBounds( PreviewMeshComponent->Bounds )
```

<a id="sym-1059435"></a>

## SMaterialEditor3DPreviewViewport::OnDrop

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 893 · function

```
FReply SMaterialEditor3DPreviewViewport::OnDrop(const FGeometry & InGeometry,const FDragDropEvent & InEvent)
```

AST · строки 893–932

```
895 Если (const TSharedPtr<FContentBrowserDataDragDropOp> ContentBrowserAsset = InEvent.GetOperationAs<FContentBrowserDataDragDropOp>())
897   Если (!ContentBrowserAsset->GetDraggedFiles().IsEmpty())
899     Перебор — for (const FContentBrowserItem& Item : ContentBrowserAsset->GetDraggedFiles())
901       Объявляет — FAssetData AssetData;
902       Если (Item.Legacy_TryGetAssetData(AssetData))
905         Если (const UClass* Class = AssetData.GetClass(EResolveClass::Yes))
907           Если (Class->IsChildOf<UStaticMesh>() || Class->IsChildOf<USkeletalMesh>())
910             Если (UObject* Asset = AssetData.GetAsset())
912               Вызывает SetPreviewAsset(Asset)
915               Если (UMaterialEditorOptions* MaterialEditorOptions = UMaterialEditorOptions::Get())
917                 Вызывает MaterialEditorOptions->SetPreviewMesh(Asset)
921               Вызывает RefreshViewport()
923               Возвращает FReply::Handled()
931 Возвращает FReply::Unhandled()
```

<a id="sym-1059436"></a>

## SMaterialEditor3DPreviewViewport::GetPreviewingMaterialInterface

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 934 · function

```
UMaterialInterface * SMaterialEditor3DPreviewViewport::GetPreviewingMaterialInterface()
```

AST · строки 934–937

```
936 Возвращает MaterialEditorPtr.IsValid() ? MaterialEditorPtr.Pin()->GetMaterialInterface() : PreviewMaterialPtr.Get()
```

<a id="sym-1059437"></a>

## SMaterialEditor3DPreviewViewport::OnSetPreviewPrimitive

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 939 · function

```
void SMaterialEditor3DPreviewViewport::OnSetPreviewPrimitive(EThumbnailPrimType PrimType)
```

AST · строки 939–971

```
941 Если (SceneViewport.IsValid())
943   Объявляет — UObject* Primitive = nullptr;
944   Выбор ветви — switch (PrimType)
946     Ветка TPT_None
948       Если (const UMaterialEditorOptions* MaterialEditorOptions = UMaterialEditorOptions::Get())
950         Записывает в Primitive значение MaterialEditorOptions->GetPreviewMesh()
953         Если (!!Primitive)
955           Выходит из ближайшего цикла или switch — break;
959     Ветка TPT_Sphere
959       Записывает в Primitive значение GUnrealEd->GetThumbnailManager()->EditorSphere
959       Выходит из ближайшего цикла или switch — break;
960     Ветка TPT_Cube
960       Записывает в Primitive значение GUnrealEd->GetThumbnailManager()->EditorCube
960       Выходит из ближайшего цикла или switch — break;
961     Ветка TPT_Plane
961       Записывает в Primitive значение GUnrealEd->GetThumbnailManager()->EditorPlane
961       Выходит из ближайшего цикла или switch — break;
962     Ветка TPT_Cylinder
962       Записывает в Primitive значение GUnrealEd->GetThumbnailManager()->EditorCylinder
962       Выходит из ближайшего цикла или switch — break;
963     Ветка TPT_ShaderBall
963       Записывает в Primitive значение GUnrealEd->GetThumbnailManager()->EditorShaderBall
963       Выходит из ближайшего цикла или switch — break;
966   Если (Primitive != nullptr)
968     Вызывает SetPreviewAsset(Primitive)
```

<a id="sym-1059438"></a>

## SMaterialEditor3DPreviewViewport::IsPreviewPrimitiveChecked

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 973 · function

```
bool SMaterialEditor3DPreviewViewport::IsPreviewPrimitiveChecked(EThumbnailPrimType PrimType) const
```

Результат определяет оператор == для левого операнда PreviewPrimType и правого операнда PrimType.

AST · строки 973–976

```
975 Возвращает PreviewPrimType == PrimType
```

<a id="sym-1059439"></a>

## SMaterialEditor3DPreviewViewport::OnSetPreviewMeshFromSelection

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 978 · function

```
void SMaterialEditor3DPreviewViewport::OnSetPreviewMeshFromSelection()
```

AST · строки 978–1051

```
980 Объявляет — UMaterialInterface* MaterialInterface = GetPreviewingMaterialInterface();
981 Если (!MaterialInterface)
983   Завершает вызов без значения
986 Вызывает FEditorDelegates::LoadSelectedAssetsIfNeeded.Broadcast()
987 Объявляет — UObject* InitialSelection = nullptr;
989 Цикл — for (FSelectionIterator SelectionIt(*GEditor->GetSelectedObjects()); SelectionIt; ++SelectionIt)
991   Объявляет — UObject* TestAsset = *SelectionIt;
992   Если (TestAsset && (TestAsset->IsA<UStaticMesh>() || TestAsset->IsA<USkeletalMesh>()))
994     Записывает в InitialSelection значение TestAsset
995     Выходит из ближайшего цикла или switch — break;
999 Если (InitialSelection)
1001   Вызывает SetPreviewAsset(InitialSelection)
1004 Объявляет — FContentBrowserModule& CBModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
1007 Объявляет — FAssetPickerConfig PickerConfig;
1010 Вызывает PickerConfig.Filter.ClassPaths.Add(UStaticMesh::StaticClass()->GetClassPathName())
1011 Вызывает PickerConfig.Filter.ClassPaths.Add(USkeletalMesh::StaticClass()->GetClassPathName())
1013 Записывает в PickerConfig.InitialAssetSelection значение InitialSelection
1014 Записывает в PickerConfig.bAllowNullSelection значение false
1015 Записывает в PickerConfig.bFocusSearchBoxWhenOpened значение true
1016 Записывает в PickerConfig.InitialAssetViewType значение EAssetViewType::Tile
1018 Записывает в PickerConfig.OnAssetSelected значение FOnAssetSelected::CreateLambda( [this, MaterialInterface](const FAssetData& AssetData) { if (UObject* SelectedAsset = AssetData.GetAsset()) { SetPreviewAsset(SelectedAsset); } } )
1028 Объявляет — TSharedRef<SWidget> AssetPicker = CBModule.Get().CreateAssetPicker(PickerConfig);
1031 Объявляет — TSharedRef<SWidget> WrappedPicker = SNew(SBorder) .Padding(FMargin(6.f)) .BorderImage(FAppStyle::Get().GetBrush("Menu.Background")) [ SNew(SBox) .WidthOverride(400.0f) .HeightOverride(400.0f) [ AssetPicker ] ];
1044 Объявляет — const FVector2D ScreenPos = FSlateApplication::Get().GetCursorPos();
1045 Вызывает FSlateApplication::Get().PushMenu( AsShared(), FWidgetPath(), WrappedPicker, ScreenPos, FPopupTransitionEffect(FPopupTransitionEffect::SubMenu))
```

<a id="sym-1059440"></a>

## SMaterialEditor3DPreviewViewport::OnSetPreviewMeshFromSelection::__anon0f18ef640202

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 1020 · function

```
SMaterialEditor3DPreviewViewport::OnSetPreviewMeshFromSelection::__anon0f18ef640202(const FAssetData& AssetData)
```

Лямбда AST · строки 1020–1025

```
1019 Захват лямбды — [this, MaterialInterface]
1021 Если (UObject* SelectedAsset = AssetData.GetAsset())
1023   Вызывает SetPreviewAsset(SelectedAsset)
```

<a id="sym-1059441"></a>

## SMaterialEditor3DPreviewViewport::IsPreviewMeshFromSelectionChecked

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 1053 · function

```
bool SMaterialEditor3DPreviewViewport::IsPreviewMeshFromSelectionChecked() const
```

AST · строки 1053–1056

```
1055 Возвращает (PreviewPrimType == TPT_None && PreviewMeshComponent != nullptr)
```

<a id="sym-1059442"></a>

## SMaterialEditor3DPreviewViewport::OnSetPreviewMeshMaterialSlots

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 1058 · function

```
void SMaterialEditor3DPreviewViewport::OnSetPreviewMeshMaterialSlots()
```

AST · строки 1058–1072

```
1060 Объявляет — TSharedRef<SWidget> MenuContent = GenerateMaterialSlotMenu();
1061 Объявляет — TSharedRef<SWidget> OwnerWidget = AsShared();
1063 Объявляет — const FVector2D ScreenPos = FSlateApplication::Get().GetCursorPos();
1065 Вызывает FSlateApplication::Get().PushMenu( OwnerWidget, FWidgetPath(), MenuContent, ScreenPos, FPopupTransitionEffect(FPopupTransitionEffect::SubMenu) )
```

<a id="sym-1059443"></a>

## SMaterialEditor3DPreviewViewport::DoesPreviewMeshContainSlots

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 1074 · function

```
bool SMaterialEditor3DPreviewViewport::DoesPreviewMeshContainSlots() const
```

AST · строки 1074–1077

```
1076 Возвращает PreviewMeshComponent != nullptr && PreviewMeshComponent->GetNumMaterials() > 0
```

<a id="sym-1059444"></a>

## SMaterialEditor3DPreviewViewport::TogglePreviewBackground

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 1079 · function

```
void SMaterialEditor3DPreviewViewport::TogglePreviewBackground()
```

AST · строки 1079–1088

```
1081 Объявляет — UAssetViewerSettings* Settings = UAssetViewerSettings::Get();
1082 Объявляет — const int32 ProfileIndex = AdvancedPreviewScene->GetCurrentProfileIndex();
1083 Если (Settings->Profiles.IsValidIndex(ProfileIndex))
1085   Вызывает AdvancedPreviewScene->SetEnvironmentVisibility(!Settings->Profiles[ProfileIndex].bShowEnvironment)
1087 Вызывает RefreshViewport()
```

<a id="sym-1059445"></a>

## SMaterialEditor3DPreviewViewport::IsTogglePreviewBackgroundChecked

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 1090 · function

```
bool SMaterialEditor3DPreviewViewport::IsTogglePreviewBackgroundChecked() const
```

AST · строки 1090–1099

```
1092 Объявляет — UAssetViewerSettings* Settings = UAssetViewerSettings::Get();
1093 Объявляет — const int32 ProfileIndex = AdvancedPreviewScene->GetCurrentProfileIndex();
1094 Если (Settings->Profiles.IsValidIndex(ProfileIndex))
1096   Возвращает Settings->Profiles[ProfileIndex].bShowEnvironment
1098 Возвращает false
```

<a id="sym-1059446"></a>

## SMaterialEditor3DPreviewViewport::GetViewportWidget

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 1101 · function

```
TSharedRef<class SEditorViewport> SMaterialEditor3DPreviewViewport::GetViewportWidget()
```

Возвращает результат SharedThis с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1101–1104

```
1103 Возвращает SharedThis(this)
```

<a id="sym-1059447"></a>

## SMaterialEditor3DPreviewViewport::GetExtenders

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 1106 · function

```
TSharedPtr<FExtender> SMaterialEditor3DPreviewViewport::GetExtenders() const
```

AST · строки 1106–1110

```
1108 Объявляет — TSharedPtr<FExtender> Result(MakeShareable(new FExtender));
1109 Возвращает Result
```

<a id="sym-1059448"></a>

## SMaterialEditor3DPreviewViewport::OnFloatingButtonClicked

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 1112 · function

```
void SMaterialEditor3DPreviewViewport::OnFloatingButtonClicked()
```

AST · строки 1112–1114

```
1113 Пустое тело функции.
```

<a id="sym-1059449"></a>

## SMaterialEditor3DPreviewViewport::MakeEditorViewportClient

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 1116 · function

```
TSharedRef<FEditorViewportClient> SMaterialEditor3DPreviewViewport::MakeEditorViewportClient()
```

AST · строки 1116–1131

```
1118 Записывает в EditorViewportClient значение MakeShareable( new FMaterialEditorViewportClient(MaterialEditorPtr, *AdvancedPreviewScene.Get(), SharedThis(this)) )
1119 Вызывает EditorViewportClient->SetViewLocation( FVector::ZeroVector )
1120 Вызывает EditorViewportClient->SetViewRotation( FRotator(-15.0f, -90.0f, 0.0f) )
1121 Вызывает EditorViewportClient->SetViewLocationForOrbiting( FVector::ZeroVector )
1122 Записывает в EditorViewportClient->bSetListenerPosition значение false
1123 Вызывает EditorViewportClient->EngineShowFlags.EnableAdvancedFeatures()
1124 Вызывает EditorViewportClient->EngineShowFlags.SetLighting(true)
1125 Вызывает EditorViewportClient->EngineShowFlags.SetIndirectLightingCache(true)
1126 Вызывает EditorViewportClient->EngineShowFlags.SetPostProcessing(true)
1127 Вызывает EditorViewportClient->Invalidate()
1128 Вызывает EditorViewportClient->VisibilityDelegate.BindSP( this, &SMaterialEditor3DPreviewViewport::IsVisible )
1130 Возвращает EditorViewportClient.ToSharedRef()
```

<a id="sym-1059450"></a>

## SMaterialEditor3DPreviewViewport::BuildViewportToolbar

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 1133 · function

```
TSharedPtr<SWidget> SMaterialEditor3DPreviewViewport::BuildViewportToolbar()
```

AST · строки 1133–1205

```
1135 Объявляет — const FName ViewportToolbarName = "MaterialEditor.ViewportToolbar";
1138 Если (!UToolMenus::Get()->IsMenuRegistered(ViewportToolbarName))
1140   Объявляет — UToolMenu* const ViewportToolbarMenu = UToolMenus::Get()->RegisterMenu( ViewportToolbarName, NAME_None /* parent */, EMultiBoxType::SlimHorizontalToolBar );
1144   Записывает в ViewportToolbarMenu->StyleName значение "ViewportToolbar"
1148   Объявляет — FToolMenuSection& LeftSection = ViewportToolbarMenu->AddSection("Left");
1153   Объявляет — FToolMenuSection& RightSection = ViewportToolbarMenu->AddSection("Right");
1154   Записывает в RightSection.Alignment значение EToolMenuSectionAlign::Last
1157   Вызывает RightSection.AddEntry(UE::UnrealEd::CreateCameraSubmenu(UE::UnrealEd::FViewportCameraMenuOptions().ShowLensControls()))
1159   Вызывает RightSection.AddEntry(UE::UnrealEd::CreateViewModesSubmenu())
1160   Вызывает RightSection.AddEntry(UE::UnrealEd::CreatePerformanceAndScalabilitySubmenu())
1164   Объявляет — const FName AssetViewerProfileMenuName = "MaterialEditor.ViewportToolbar.AssetViewerProfile";
1165   Вызывает RightSection.AddEntry(UE::UnrealEd::CreateAssetViewerProfileSubmenu())
1166   Вызывает UE::MaterialEditor::ExtendPreviewSceneSettingsSubmenu(AssetViewerProfileMenuName)
1167   Вызывает UE::AdvancedPreviewScene::Menus::ExtendAdvancedPreviewSceneSettings( AssetViewerProfileMenuName, UE::AdvancedPreviewScene::Menus::FSettingsOptions() )
1171   Вызывает UE::UnrealEd::ExtendPreviewSceneSettingsWithTabEntry(AssetViewerProfileMenuName)
1176 Объявляет — FToolMenuContext ViewportToolbarContext;
1178 Вызывает ViewportToolbarContext.AppendCommandList(AdvancedPreviewScene->GetCommandList())
1179 Вызывает ViewportToolbarContext.AppendCommandList(GetCommandList())
1183 Объявляет — UUnrealEdViewportToolbarContext* const ContextObject = UE::UnrealEd::CreateViewportToolbarDefaultContext(SharedThis(this));
1186 Если (TSharedPtr<IMaterialEditor> MaterialEditorPinned = MaterialEditorPtr.Pin())
1188   Если (Cast<UMaterial>(MaterialEditorPinned->GetMaterialInterface()))
1190     Записывает в ContextObject->PreviewSettingsTabId значение FMaterialEditorTabs::PreviewSettingsTabId
1192   Иначе
1192     Если (Cast<UMaterialInstance>(MaterialEditorPinned->GetMaterialInterface()))
1194       Записывает в ContextObject->PreviewSettingsTabId значение FMaterialInstanceEditorTabs::PreviewSettingsTabId
1197   Записывает в ContextObject->AssetEditorToolkit значение MaterialEditorPinned
1200 Вызывает ViewportToolbarContext.AddObject(ContextObject)
1204 Возвращает UToolMenus::Get()->GenerateWidget(ViewportToolbarName, ViewportToolbarContext)
```

<a id="sym-1059451"></a>

## SMaterialEditor3DPreviewViewport::CreatePreviewProfileController

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 1207 · function

```
TSharedPtr<IPreviewProfileController> SMaterialEditor3DPreviewViewport::CreatePreviewProfileController()
```

AST · строки 1207–1210

```
1209 Возвращает MakeShared<FPreviewProfileController>()
```

<a id="sym-1059452"></a>

## SMaterialEditor3DPreviewViewport::ApplyStateToAllSlots

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 1212 · function

```
void SMaterialEditor3DPreviewViewport::ApplyStateToAllSlots(bool bState)
```

AST · строки 1212–1220

```
1214 Перебор — for (const MaterialSlotPreviewInfo& SlotInfo : MaterialSlots)
1216   Записывает в SlotInfo.bSlotEnabled значение bState
1219 Вызывает SetPreviewMaterial(PreviewMaterial)
```

<a id="sym-1059453"></a>

## SMaterialEditor3DPreviewViewport::OnSelectAllSlots

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 1222 · function

```
void SMaterialEditor3DPreviewViewport::OnSelectAllSlots()
```

Передаёт управление ApplyStateToAllSlots с аргументами true. Сам вызов записан как отдельная инструкция.

AST · строки 1222–1225

```
1224 Вызывает ApplyStateToAllSlots(true)
```

<a id="sym-1059454"></a>

## SMaterialEditor3DPreviewViewport::OnSelectNoSlots

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 1227 · function

```
void SMaterialEditor3DPreviewViewport::OnSelectNoSlots()
```

Передаёт управление ApplyStateToAllSlots с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 1227–1230

```
1229 Вызывает ApplyStateToAllSlots(false)
```

<a id="sym-1059455"></a>

## SMaterialEditor3DPreviewViewport::OnMaterialSlotCheckStateChanged

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 1232 · function

```
void SMaterialEditor3DPreviewViewport::OnMaterialSlotCheckStateChanged(ECheckBoxState NewState,int32 SlotIndex)
```

AST · строки 1232–1239

```
1234 Если (MaterialSlots.IsValidIndex(SlotIndex))
1236   Записывает в MaterialSlots[SlotIndex].bSlotEnabled значение NewState == ECheckBoxState::Checked
1237   Вызывает SetPreviewMaterial(PreviewMaterial)
```

<a id="sym-1059456"></a>

## SMaterialEditor3DPreviewViewport::IsMaterialSlotChecked

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 1241 · function

```
ECheckBoxState SMaterialEditor3DPreviewViewport::IsMaterialSlotChecked(int32 SlotIndex) const
```

AST · строки 1241–1244

```
1243 Возвращает MaterialSlots.IsValidIndex(SlotIndex) && MaterialSlots[SlotIndex].bSlotEnabled ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1059457"></a>

## SMaterialEditor3DPreviewViewport::GenerateMaterialSlotMenu

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 1246 · function

```
TSharedRef<SWidget> SMaterialEditor3DPreviewViewport::GenerateMaterialSlotMenu()
```

AST · строки 1246–1319

```
1248 Объявляет — FMenuBuilder MenuBuilder(/*bInShouldCloseWindowAfterMenuSelection*/ false, nullptr);
1250 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("SelectAllSlots", "All Slots"), LOCTEXT("SelectAllSlots_Tooltip", "Apply the preview material to all slots."), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &SMaterialEditor3DPreviewViewport::OnSelectAllSlots)) )
1257 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("SelectNoSlots", "None"), LOCTEXT("SelectNoSlots_Tooltip", "Apply the preview material to no slots."), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &SMaterialEditor3DPreviewViewport::OnSelectNoSlots)) )
1264 Вызывает MenuBuilder.AddSeparator()
1266 Объявляет — TSharedPtr<FAssetThumbnailPool> ThumbnailPool = UThumbnailManager::Get().GetSharedThumbnailPool();
1267 Объявляет — TArray<TSharedPtr<FAssetThumbnail>> SlotThumbnails;
1268 Объявляет — const int32 ThumbSize = 40;
1269 Цикл — for (int32 SlotIndex = 0; SlotIndex < MaterialSlots.Num(); SlotIndex++)
1271   Вызывает SlotThumbnails.Add( MakeShareable(new FAssetThumbnail(MaterialSlots[SlotIndex].OriginalMaterial, ThumbSize, ThumbSize, ThumbnailPool)) )
1275   Объявляет — const FText SlotLabel = FText::Format( LOCTEXT("SlotLabelFmt", "{0}: {1}"), FText::AsNumber(SlotIndex), FText::FromName(MaterialSlots[SlotIndex].SlotName) );
1281   Объявляет — TSharedRef<SHorizontalBox> Row = SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(2.f, 0.f) [ SNew(SBox) .WidthOverride(40.f) .HeightOverride(40.f) [ SlotThumbnails.IsValidIndex(SlotIndex) ? SlotThumbnails[SlotIndex]->MakeThumbnailWidget() : SNullWidget::NullWidget ] ] + SHorizontalBox::Slot() .FillWidth(1.f) .VAlign(VAlign_Center) .Padding(4.f, 0.f) [ SNew(SCheckBox) .IsChecked(this, &SMaterialEditor3DPreviewViewport::IsMaterialSlotChecked, SlotIndex) .OnCheckStateChanged(this, &SMaterialEditor3DPreviewViewport::OnMaterialSlotCheckStateChanged, SlotIndex) [ SNew(STextBlock) .Text(SlotLabel) ] ];
1312   Вызывает MenuBuilder.AddWidget( Row, FText::GetEmpty() )
1318 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1059458"></a>

## SMaterialEditor3DPreviewViewport::PopulateViewportOverlays

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 1321 · function

```
void SMaterialEditor3DPreviewViewport::PopulateViewportOverlays(TSharedRef<class SOverlay> Overlay)
```

AST · строки 1321–1331

```
1324 Операция — Overlay->AddSlot() .VAlign(VAlign_Top) .HAlign(HAlign_Right) .Padding(5.0f) [ BuildShaderPlatformWidget() ]
```

<a id="sym-1059459"></a>

## SMaterialEditor3DPreviewViewport::OnGetViewportContentVisibility

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 1333 · function

```
EVisibility SMaterialEditor3DPreviewViewport::OnGetViewportContentVisibility() const
```

AST · строки 1333–1341

```
1335 Объявляет — EVisibility BaseVisibility = SEditorViewport::OnGetViewportContentVisibility();
1336 Если (BaseVisibility != EVisibility::Visible)
1338   Возвращает BaseVisibility
1340 Возвращает IsVisible() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1059460"></a>

## SMaterialEditor3DPreviewViewport::OnPropertyChanged

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 1343 · function

```
void SMaterialEditor3DPreviewViewport::OnPropertyChanged(UObject * ObjectBeingModified,FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 1343–1367

```
1345 Объявляет — FProperty* PropertyThatChanged = PropertyChangedEvent.Property;
1346 Объявляет — static const FString MaterialDomain = TEXT("MaterialDomain");
1347 Объявляет — static const FString UserSceneTexture = TEXT("UserSceneTexture");
1348 Объявляет — static const FString PostProcessOverrides = TEXT("PostProcessOverrides");
1356 Если (ObjectBeingModified != nullptr && PropertyThatChanged != nullptr && PreviewMaterial)
1358   Если ((ObjectBeingModified == PreviewMaterial && PropertyThatChanged->GetName() == MaterialDomain) || (PreviewMaterial->GetMaterial()->IsPostProcessMaterial() && (PropertyThatChanged->GetName() == MaterialDomain || PropertyThatChanged->GetName() == UserSceneTexture || (PropertyThatChanged->IsA<FNameProperty>() && PropertyChangedEvent.MemberProperty && PropertyChangedEvent.MemberProperty->GetName() == PostProcessOverrides))))
1364     Вызывает SetPreviewMaterial(PreviewMaterial)
```

<a id="sym-1059461"></a>

## SMaterialEditorUIPreviewZoomer::SLATE_BEGIN_ARGS

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 1374 · function

```
SMaterialEditorUIPreviewZoomer::SLATE_BEGIN_ARGS(SMaterialEditorUIPreviewZoomer)
```

AST · строки 1374–1379

```
1375 Инициализирует — : _OnContextMenuRequested() , _OnZoomed() , _InitialPreviewSize(FVector2D(250.f)) , _BackgroundSettings()
1379 Пустое тело функции.
```

<a id="sym-1059462"></a>

## SMaterialEditorUIPreviewZoomer::SLATE_EVENT

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 1380 · function

```
SMaterialEditorUIPreviewZoomer::SLATE_EVENT(FNoReplyPointerEventHandler,OnContextMenuRequested)
```

Границы Ctags · строки 1380–1393

```
1392 Пустое тело функции.
```

<a id="sym-1059463"></a>

## SMaterialEditorUIPreviewZoomer::Construct

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 1395 · prototype

```
void SMaterialEditorUIPreviewZoomer::Construct(const FArguments & InArgs,UMaterialInterface * InPreviewMaterial)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059498)

<a id="sym-1059464"></a>

## SMaterialEditorUIPreviewZoomer::OnArrangeChildren

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 1397 · prototype

```
void SMaterialEditorUIPreviewZoomer::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

[Разбор связанной реализации](symbols-1060.md#sym-1059503)

<a id="sym-1059465"></a>

## SMaterialEditorUIPreviewZoomer::ComputeDesiredSize

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 1398 · prototype

```
FVector2D SMaterialEditorUIPreviewZoomer::ComputeDesiredSize(float) const
```

[Разбор связанной реализации](symbols-1060.md#sym-1059504)

<a id="sym-1059466"></a>

## SMaterialEditorUIPreviewZoomer::GetChildren

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 1399 · prototype

```
FChildren * SMaterialEditorUIPreviewZoomer::GetChildren()
```

[Разбор связанной реализации](symbols-1060.md#sym-1059506)

<a id="sym-1059467"></a>

## SMaterialEditorUIPreviewZoomer::OnPaint

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 1400 · prototype

```
int32 SMaterialEditorUIPreviewZoomer::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1060.md#sym-1059507)

<a id="sym-1059468"></a>

## SMaterialEditorUIPreviewZoomer::Tick

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 1403 · prototype

```
void SMaterialEditorUIPreviewZoomer::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059519)

Комментарий исходника

```
Begin SWidget Interface
```

<a id="sym-1059469"></a>

## SMaterialEditorUIPreviewZoomer::OnMouseButtonDown

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 1404 · prototype

```
FReply SMaterialEditorUIPreviewZoomer::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059520)

<a id="sym-1059470"></a>

## SMaterialEditorUIPreviewZoomer::OnMouseButtonUp

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 1405 · prototype

```
FReply SMaterialEditorUIPreviewZoomer::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059521)

<a id="sym-1059471"></a>

## SMaterialEditorUIPreviewZoomer::OnMouseMove

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 1406 · prototype

```
FReply SMaterialEditorUIPreviewZoomer::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059522)

<a id="sym-1059472"></a>

## SMaterialEditorUIPreviewZoomer::OnMouseLeave

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 1407 · prototype

```
void SMaterialEditorUIPreviewZoomer::OnMouseLeave(const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059523)

<a id="sym-1059473"></a>

## SMaterialEditorUIPreviewZoomer::OnMouseWheel

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 1408 · prototype

```
FReply SMaterialEditorUIPreviewZoomer::OnMouseWheel(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059524)

<a id="sym-1059474"></a>

## SMaterialEditorUIPreviewZoomer::OnCursorQuery

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 1409 · prototype

```
FCursorReply SMaterialEditorUIPreviewZoomer::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

[Разбор связанной реализации](symbols-1060.md#sym-1059525)

<a id="sym-1059475"></a>

## SMaterialEditorUIPreviewZoomer::ScrollBy

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 1413 · prototype

```
bool SMaterialEditorUIPreviewZoomer::ScrollBy(const FVector2D & Offset)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059526)

Комментарий исходника

```
Begin IScrollableZoomable Interface
```

<a id="sym-1059476"></a>

## SMaterialEditorUIPreviewZoomer::ZoomBy

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 1416 · prototype

```
bool SMaterialEditorUIPreviewZoomer::ZoomBy(const float Amount)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059509)

<a id="sym-1059477"></a>

## SMaterialEditorUIPreviewZoomer::GetZoomLevel

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 1417 · prototype

```
float SMaterialEditorUIPreviewZoomer::GetZoomLevel() const
```

[Разбор связанной реализации](symbols-1060.md#sym-1059510)

<a id="sym-1059478"></a>

## SMaterialEditorUIPreviewZoomer::SetZoomLevel

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 1418 · prototype

```
bool SMaterialEditorUIPreviewZoomer::SetZoomLevel(float Level)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059511)

<a id="sym-1059479"></a>

## SMaterialEditorUIPreviewZoomer::ComputeZoomedPreviewSize

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 1419 · prototype

```
FVector2D SMaterialEditorUIPreviewZoomer::ComputeZoomedPreviewSize() const
```

[Разбор связанной реализации](symbols-1060.md#sym-1059505)

<a id="sym-1059480"></a>

## SMaterialEditorUIPreviewZoomer::HandleScrollEvent

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 1421 · prototype

```
FReply SMaterialEditorUIPreviewZoomer::HandleScrollEvent(const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059527)

<a id="sym-1059481"></a>

## SMaterialEditorUIPreviewZoomer::IsCurrentlyScrollable

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 1422 · prototype

```
bool SMaterialEditorUIPreviewZoomer::IsCurrentlyScrollable() const
```

[Разбор связанной реализации](symbols-1060.md#sym-1059508)

<a id="sym-1059482"></a>

## SMaterialEditorUIPreviewZoomer::ScrollToCenter

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 1423 · prototype

```
void SMaterialEditorUIPreviewZoomer::ScrollToCenter()
```

[Разбор связанной реализации](symbols-1060.md#sym-1059528)

<a id="sym-1059483"></a>

## SMaterialEditorUIPreviewZoomer::IsCentered

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 1424 · prototype

```
bool SMaterialEditorUIPreviewZoomer::IsCentered() const
```

[Разбор связанной реализации](symbols-1060.md#sym-1059529)

<a id="sym-1059484"></a>

## SMaterialEditorUIPreviewZoomer::SetPreviewSize

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 1426 · prototype

```
void SMaterialEditorUIPreviewZoomer::SetPreviewSize(const FVector2D PreviewSize)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059512)

<a id="sym-1059485"></a>

## SMaterialEditorUIPreviewZoomer::SetPreviewMaterial

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 1427 · prototype

```
void SMaterialEditorUIPreviewZoomer::SetPreviewMaterial(UMaterialInterface * InPreviewMaterial)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059513)

<a id="sym-1059486"></a>

## SMaterialEditorUIPreviewZoomer::SetBackgroundSettings

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 1429 · prototype

```
void SMaterialEditorUIPreviewZoomer::SetBackgroundSettings(const FPreviewBackgroundSettings & NewSettings)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059514)

<a id="sym-1059487"></a>

## SMaterialEditorUIPreviewZoomer::GetBorderColor

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 1430 · prototype

```
FSlateColor SMaterialEditorUIPreviewZoomer::GetBorderColor() const
```

[Разбор связанной реализации](symbols-1060.md#sym-1059499)

<a id="sym-1059488"></a>

## SMaterialEditorUIPreviewZoomer::GetBorderPadding

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 1431 · prototype

```
FMargin SMaterialEditorUIPreviewZoomer::GetBorderPadding() const
```

[Разбор связанной реализации](symbols-1060.md#sym-1059500)

<a id="sym-1059489"></a>

## SMaterialEditorUIPreviewZoomer::AddReferencedObjects

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 1434 · prototype

```
void SMaterialEditorUIPreviewZoomer::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059518)

Комментарий исходника

```
Begin FGCObject Interface
```

<a id="sym-1059490"></a>

## SMaterialEditorUIPreviewZoomer::GetReferencerName

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 1435 · function

```
FString SMaterialEditorUIPreviewZoomer::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "SMaterialEditorUIPreviewZoomer". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1435–1438

```
1437 Возвращает TEXT("SMaterialEditorUIPreviewZoomer")
```

<a id="sym-1059491"></a>

## SMaterialEditorUIPreviewZoomer::ModifyCheckerboardTextureColors

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 1445 · prototype

```
void SMaterialEditorUIPreviewZoomer::ModifyCheckerboardTextureColors(const FCheckerboardSettings & Checkerboard)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059515)

<a id="sym-1059492"></a>

## SMaterialEditorUIPreviewZoomer::SetupCheckerboardTexture

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 1446 · prototype

```
void SMaterialEditorUIPreviewZoomer::SetupCheckerboardTexture(const FColor & ColorOne,const FColor & ColorTwo,int32 CheckerSize)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059516)

<a id="sym-1059493"></a>

## SMaterialEditorUIPreviewZoomer::DestroyCheckerboardTexture

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 1447 · prototype

```
void SMaterialEditorUIPreviewZoomer::DestroyCheckerboardTexture()
```

[Разбор связанной реализации](symbols-1060.md#sym-1059517)

<a id="sym-1059494"></a>

## SMaterialEditorUIPreviewZoomer::GetSolidBackgroundColor

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 1449 · prototype

```
FSlateColor SMaterialEditorUIPreviewZoomer::GetSolidBackgroundColor() const
```

[Разбор связанной реализации](symbols-1060.md#sym-1059501)

<a id="sym-1059495"></a>

## SMaterialEditorUIPreviewZoomer::GetVisibilityForBackgroundType

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 1450 · prototype

```
EVisibility SMaterialEditorUIPreviewZoomer::GetVisibilityForBackgroundType(EBackgroundType BackgroundType) const
```

[Разбор связанной реализации](symbols-1060.md#sym-1059502)

<a id="sym-1059496"></a>

## SMaterialEditorUIPreviewZoomer::ClampViewOffset

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 1452 · prototype

```
void SMaterialEditorUIPreviewZoomer::ClampViewOffset(const FVector2D & ZoomedPreviewSize,const FVector2D & LocalSize)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059530)

<a id="sym-1059497"></a>

## SMaterialEditorUIPreviewZoomer::ClampViewOffsetAxis

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 1453 · prototype

```
float SMaterialEditorUIPreviewZoomer::ClampViewOffsetAxis(const float ZoomedPreviewSize,const float LocalSize,const float CurrentOffset)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059531)

<a id="sym-1059498"></a>

## SMaterialEditorUIPreviewZoomer::Construct

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 1471 · function

```
void SMaterialEditorUIPreviewZoomer::Construct(const FArguments & InArgs,UMaterialInterface * InPreviewMaterial)
```

AST · строки 1471–1522

```
1473 Записывает в OnContextMenuRequested значение InArgs._OnContextMenuRequested
1474 Записывает в OnZoomed значение InArgs._OnZoomed
1476 Записывает в ZoomLevel значение 1.0f
1477 Записывает в bCenterInFrame значение true
1479 Записывает в BackgroundSettings значение InArgs._BackgroundSettings
1480 Вызывает ModifyCheckerboardTextureColors(BackgroundSettings.Checkerboard)
1482 Если (InPreviewMaterial)
1484   Записывает в PreviewBrush значение MakeShared<FSlateMaterialBrush>(*InPreviewMaterial, InArgs._InitialPreviewSize)
1486 Иначе
1488   Записывает в PreviewBrush значение MakeShared<FSlateMaterialBrush>(InArgs._InitialPreviewSize)
1491 Операция — ChildSlot [ SNew(SBorder) .BorderImage(FCoreStyle::Get().GetBrush("WhiteBrush")) .BorderBackgroundColor(this, &SMaterialEditorUIPreviewZoomer::GetBorderColor) .Padding(this, &SMaterialEditorUIPreviewZoomer::GetBorderPadding) // Leave space for our border (drawn in OnPaint) to remain visible when scrolled to the edges [ SNew(SBorder) .BorderImage(FCoreStyle::Get().GetBrush("WhiteBrush")) .BorderBackgroundColor(this, &SMaterialEditorUIPreviewZoomer::GetSolidBackgroundColor) .Padding(0) [ SNew(SOverlay) + SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SNew(SImage) .Image(CheckerboardBrush.Get()) .Visibility(this, &SMaterialEditorUIPreviewZoomer::GetVisibilityForBackgroundType, EBackgroundType::Checkered) ] + SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SAssignNew(ImageWidget, SImage) .Image(PreviewBrush.Get()) ] ] ] ]
```

<a id="sym-1059499"></a>

## SMaterialEditorUIPreviewZoomer::GetBorderColor

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 1524 · function

```
FSlateColor SMaterialEditorUIPreviewZoomer::GetBorderColor() const
```

Возвращает результат FLinearColor с аргументами BackgroundSettings.BorderColor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1524–1527

```
1526 Возвращает FLinearColor(BackgroundSettings.BorderColor)
```

<a id="sym-1059500"></a>

## SMaterialEditorUIPreviewZoomer::GetBorderPadding

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 1529 · function

```
FMargin SMaterialEditorUIPreviewZoomer::GetBorderPadding() const
```

Возвращает результат FMargin с аргументами BackgroundSettings.bShowBorder ? 1.f : 0.f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1529–1532

```
1531 Возвращает FMargin(BackgroundSettings.bShowBorder ? 1.f : 0.f)
```

<a id="sym-1059501"></a>

## SMaterialEditorUIPreviewZoomer::GetSolidBackgroundColor

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 1534 · function

```
FSlateColor SMaterialEditorUIPreviewZoomer::GetSolidBackgroundColor() const
```

Возвращает результат FLinearColor с аргументами BackgroundSettings.BackgroundColor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1534–1537

```
1536 Возвращает FLinearColor(BackgroundSettings.BackgroundColor)
```

<a id="sym-1059502"></a>

## SMaterialEditorUIPreviewZoomer::GetVisibilityForBackgroundType

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 1539 · function

```
EVisibility SMaterialEditorUIPreviewZoomer::GetVisibilityForBackgroundType(EBackgroundType BackgroundType) const
```

AST · строки 1539–1542

```
1541 Возвращает BackgroundSettings.BackgroundType == BackgroundType ? EVisibility::HitTestInvisible : EVisibility::Collapsed
```

<a id="sym-1059503"></a>

## SMaterialEditorUIPreviewZoomer::OnArrangeChildren

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 1544 · function

```
void SMaterialEditorUIPreviewZoomer::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

AST · строки 1544–1567

```
1546 Записывает в CachedSize значение AllottedGeometry.GetLocalSize()
1548 Объявляет — const TSharedRef<SWidget>& ChildWidget = ChildSlot.GetWidget();
1549 Если ( ChildWidget->GetVisibility() != EVisibility::Collapsed )
1551   Объявляет — SMaterialEditorUIPreviewZoomer* const MutableThis = const_cast<SMaterialEditorUIPreviewZoomer*>(this);
1553   Объявляет — FVector2D SizeWithBorder = GetDesiredSize();
1556   Если (bCenterInFrame)
1558     Записывает в MutableThis->PhysicalOffset значение ((CachedSize - SizeWithBorder) * 0.5f).RoundToVector()
1562   Вызывает MutableThis->ClampViewOffset(SizeWithBorder, CachedSize)
1565   Вызывает ArrangedChildren.AddWidget(AllottedGeometry.MakeChild(ChildWidget, PhysicalOffset, SizeWithBorder))
```

<a id="sym-1059504"></a>

## SMaterialEditorUIPreviewZoomer::ComputeDesiredSize

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 1569 · function

```
FVector2D SMaterialEditorUIPreviewZoomer::ComputeDesiredSize(float) const
```

AST · строки 1569–1580

```
1571 Объявляет — FVector2D ThisDesiredSize = FVector2D::ZeroVector;
1573 Объявляет — const TSharedRef<SWidget>& ChildWidget = ChildSlot.GetWidget();
1574 Если ( ChildWidget->GetVisibility() != EVisibility::Collapsed )
1576   Записывает в ThisDesiredSize значение ComputeZoomedPreviewSize() + GetBorderPadding().GetDesiredSize()
1579 Возвращает ThisDesiredSize
```

<a id="sym-1059505"></a>

## SMaterialEditorUIPreviewZoomer::ComputeZoomedPreviewSize

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 1582 · function

```
FVector2D SMaterialEditorUIPreviewZoomer::ComputeZoomedPreviewSize() const
```

AST · строки 1582–1586

```
1585 Возвращает (ImageWidget->GetDesiredSize() * ZoomLevel).RoundToVector()
```

<a id="sym-1059506"></a>

## SMaterialEditorUIPreviewZoomer::GetChildren

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 1588 · function

```
FChildren * SMaterialEditorUIPreviewZoomer::GetChildren()
```

Применяет унарный оператор & к ChildSlot и возвращает результат.

AST · строки 1588–1591

```
1590 Возвращает &ChildSlot
```

<a id="sym-1059507"></a>

## SMaterialEditorUIPreviewZoomer::OnPaint

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 1593 · function

```
int32 SMaterialEditorUIPreviewZoomer::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 1593–1609

```
1595 Записывает в LayerId значение SPanel::OnPaint(Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled)
1598 Если (SWindow* ParentWindow = OutDrawElements.GetPaintWindow())
1600   Вызывает ParentWindow->SetViewportScaleUIOverride(ZoomLevel)
1603 Если (IsCurrentlyScrollable())
1605   Записывает в LayerId значение ScrollyZoomy.PaintSoftwareCursorIfNeeded(AllottedGeometry, MyCullingRect, OutDrawElements, LayerId)
1608 Возвращает LayerId
```

<a id="sym-1059508"></a>

## SMaterialEditorUIPreviewZoomer::IsCurrentlyScrollable

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 1611 · function

```
bool SMaterialEditorUIPreviewZoomer::IsCurrentlyScrollable() const
```

AST · строки 1611–1616

```
1613 Объявляет — FVector2D ContentSize = GetDesiredSize();
1614 Объявляет — bool bCanScroll = ContentSize.X > CachedSize.X || ContentSize.Y > CachedSize.Y;
1615 Возвращает bCanScroll
```

<a id="sym-1059509"></a>

## SMaterialEditorUIPreviewZoomer::ZoomBy

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 1618 · function

```
bool SMaterialEditorUIPreviewZoomer::ZoomBy(const float Amount)
```

AST · строки 1618–1621

```
1620 Возвращает SetZoomLevel(ZoomLevel + (Amount * 0.05f))
```

<a id="sym-1059510"></a>

## SMaterialEditorUIPreviewZoomer::GetZoomLevel

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 1623 · function

```
float SMaterialEditorUIPreviewZoomer::GetZoomLevel() const
```

AST · строки 1623–1626

```
1625 Возвращает ZoomLevel
```

<a id="sym-1059511"></a>

## SMaterialEditorUIPreviewZoomer::SetZoomLevel

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 1628 · function

```
bool SMaterialEditorUIPreviewZoomer::SetZoomLevel(float NewLevel)
```

AST · строки 1628–1642

```
1630 Объявляет — static const float MinZoomLevel = 0.2f;
1631 Объявляет — static const float MaxZoomLevel = 4.0f;
1633 Объявляет — const float PrevZoomLevel = ZoomLevel;
1634 Записывает в ZoomLevel значение FMath::Clamp(NewLevel, MinZoomLevel, MaxZoomLevel)
1638 Вызывает OnZoomed.ExecuteIfBound()
1640 Объявляет — const bool bZoomChanged = ZoomLevel != PrevZoomLevel;
1641 Возвращает bZoomChanged
```

<a id="sym-1059512"></a>

## SMaterialEditorUIPreviewZoomer::SetPreviewSize

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 1644 · function

```
void SMaterialEditorUIPreviewZoomer::SetPreviewSize(const FVector2D PreviewSize)
```

Выполняет присваивание PreviewBrush->ImageSize из PreviewSize. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1644–1647

```
1646 Записывает в PreviewBrush->ImageSize значение PreviewSize
```

<a id="sym-1059513"></a>

## SMaterialEditorUIPreviewZoomer::SetPreviewMaterial

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 1649 · function

```
void SMaterialEditorUIPreviewZoomer::SetPreviewMaterial(UMaterialInterface * InPreviewMaterial)
```

AST · строки 1649–1661

```
1652 Если (InPreviewMaterial)
1654   Записывает в PreviewBrush значение MakeShared<FSlateMaterialBrush>(*InPreviewMaterial, PreviewBrush->ImageSize)
1656 Иначе
1658   Записывает в PreviewBrush значение MakeShared<FSlateMaterialBrush>(PreviewBrush->ImageSize)
1660 Вызывает ImageWidget->SetImage(PreviewBrush.Get())
```

<a id="sym-1059514"></a>

## SMaterialEditorUIPreviewZoomer::SetBackgroundSettings

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 1663 · function

```
void SMaterialEditorUIPreviewZoomer::SetBackgroundSettings(const FPreviewBackgroundSettings & NewSettings)
```

AST · строки 1663–1673

```
1665 Объявляет — const bool bCheckerboardChanged = NewSettings.Checkerboard != BackgroundSettings.Checkerboard;
1667 Записывает в BackgroundSettings значение NewSettings
1669 Если (bCheckerboardChanged)
1671   Вызывает ModifyCheckerboardTextureColors(BackgroundSettings.Checkerboard)
```

<a id="sym-1059515"></a>

## SMaterialEditorUIPreviewZoomer::ModifyCheckerboardTextureColors

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 1675 · function

```
void SMaterialEditorUIPreviewZoomer::ModifyCheckerboardTextureColors(const FCheckerboardSettings & Checkerboard)
```

AST · строки 1675–1690

```
1677 Вызывает DestroyCheckerboardTexture()
1678 Вызывает SetupCheckerboardTexture(Checkerboard.ColorOne, Checkerboard.ColorTwo, Checkerboard.Size)
1680 Если (!CheckerboardBrush.IsValid())
1682   Записывает в CheckerboardBrush значение MakeShared<FSlateImageBrush>(CheckerboardTexture, FVector2D(Checkerboard.Size), FLinearColor::White, ESlateBrushTileType::Both)
1684 Иначе
1687   Вызывает CheckerboardBrush->SetResourceObject(CheckerboardTexture)
1688   Вызывает CheckerboardBrush->SetImageSize(FVector2D(Checkerboard.Size))
```

<a id="sym-1059516"></a>

## SMaterialEditorUIPreviewZoomer::SetupCheckerboardTexture

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 1692 · function

```
void SMaterialEditorUIPreviewZoomer::SetupCheckerboardTexture(const FColor & ColorOne,const FColor & ColorTwo,int32 CheckerSize)
```

AST · строки 1692–1698

```
1694 Если (CheckerboardTexture == nullptr)
1696   Записывает в CheckerboardTexture значение FImageUtils::CreateCheckerboardTexture(ColorOne, ColorTwo, CheckerSize)
```

<a id="sym-1059517"></a>

## SMaterialEditorUIPreviewZoomer::DestroyCheckerboardTexture

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 1700 · function

```
void SMaterialEditorUIPreviewZoomer::DestroyCheckerboardTexture()
```

AST · строки 1700–1711

```
1702 Если (CheckerboardTexture)
1704   Если (CheckerboardTexture->GetResource())
1706     Вызывает CheckerboardTexture->ReleaseResource()
1708   Вызывает CheckerboardTexture->MarkAsGarbage()
1709   Записывает в CheckerboardTexture значение nullptr
```

<a id="sym-1059518"></a>

## SMaterialEditorUIPreviewZoomer::AddReferencedObjects

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 1713 · function

```
void SMaterialEditorUIPreviewZoomer::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 1713–1719

```
1715 Если (CheckerboardTexture != nullptr)
1717   Вызывает Collector.AddReferencedObject(CheckerboardTexture)
```

<a id="sym-1059519"></a>

## SMaterialEditorUIPreviewZoomer::Tick

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 1721 · function

```
void SMaterialEditorUIPreviewZoomer::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

Передаёт управление ScrollyZoomy.Tick с аргументами InDeltaTime, *this. Сам вызов записан как отдельная инструкция.

AST · строки 1721–1724

```
1723 Вызывает ScrollyZoomy.Tick(InDeltaTime, *this)
```

<a id="sym-1059520"></a>

## SMaterialEditorUIPreviewZoomer::OnMouseButtonDown

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 1726 · function

```
FReply SMaterialEditorUIPreviewZoomer::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Возвращает результат ScrollyZoomy.OnMouseButtonDown с аргументами MouseEvent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1726–1729

```
1728 Возвращает ScrollyZoomy.OnMouseButtonDown(MouseEvent)
```

<a id="sym-1059521"></a>

## SMaterialEditorUIPreviewZoomer::OnMouseButtonUp

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 1731 · function

```
FReply SMaterialEditorUIPreviewZoomer::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 1731–1745

```
1733 Если (MouseEvent.GetEffectingButton() == EKeys::RightMouseButton)
1737   Объявляет — bool bWasPanning = ScrollyZoomy.IsRightClickScrolling();
1738   Если (!bWasPanning)
1740     Вызывает OnContextMenuRequested.ExecuteIfBound(MyGeometry, MouseEvent)
1744 Возвращает ScrollyZoomy.OnMouseButtonUp(AsShared(), MyGeometry, MouseEvent)
```

<a id="sym-1059522"></a>

## SMaterialEditorUIPreviewZoomer::OnMouseMove

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 1747 · function

```
FReply SMaterialEditorUIPreviewZoomer::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 1747–1756

```
1750 Если (IsCurrentlyScrollable())
1752   Возвращает ScrollyZoomy.OnMouseMove(AsShared(), *this, MyGeometry, MouseEvent)
1755 Возвращает FReply::Unhandled()
```

<a id="sym-1059523"></a>

## SMaterialEditorUIPreviewZoomer::OnMouseLeave

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 1758 · function

```
void SMaterialEditorUIPreviewZoomer::OnMouseLeave(const FPointerEvent & MouseEvent)
```

AST · строки 1758–1761

```
1760 Вызывает ScrollyZoomy.OnMouseLeave(AsShared(), MouseEvent)
```

<a id="sym-1059524"></a>

## SMaterialEditorUIPreviewZoomer::OnMouseWheel

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 1763 · function

```
FReply SMaterialEditorUIPreviewZoomer::OnMouseWheel(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Возвращает результат HandleScrollEvent с аргументами MouseEvent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1763–1766

```
1765 Возвращает HandleScrollEvent(MouseEvent)
```

<a id="sym-1059525"></a>

## SMaterialEditorUIPreviewZoomer::OnCursorQuery

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 1768 · function

```
FCursorReply SMaterialEditorUIPreviewZoomer::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

AST · строки 1768–1777

```
1771 Если (IsCurrentlyScrollable())
1773   Возвращает ScrollyZoomy.OnCursorQuery()
1776 Возвращает FCursorReply::Unhandled()
```

<a id="sym-1059526"></a>

## SMaterialEditorUIPreviewZoomer::ScrollBy

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 1779 · function

```
bool SMaterialEditorUIPreviewZoomer::ScrollBy(const FVector2D & Offset)
```

AST · строки 1779–1790

```
1781 Объявляет — const FVector2D PrevPhysicalOffset = PhysicalOffset;
1783 Обновляет PhysicalOffset операцией += с Offset.RoundToVector()
1785 Записывает в bCenterInFrame значение false
1787 Вызывает ClampViewOffset(GetDesiredSize(), CachedSize)
1789 Возвращает PhysicalOffset != PrevPhysicalOffset
```

<a id="sym-1059527"></a>

## SMaterialEditorUIPreviewZoomer::HandleScrollEvent

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 1792 · function

```
FReply SMaterialEditorUIPreviewZoomer::HandleScrollEvent(const FPointerEvent & MouseEvent)
```

Возвращает результат ScrollyZoomy.OnMouseWheel с аргументами MouseEvent, *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1792–1795

```
1794 Возвращает ScrollyZoomy.OnMouseWheel(MouseEvent, *this)
```

<a id="sym-1059528"></a>

## SMaterialEditorUIPreviewZoomer::ScrollToCenter

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 1797 · function

```
void SMaterialEditorUIPreviewZoomer::ScrollToCenter()
```

Выполняет присваивание bCenterInFrame из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1797–1800

```
1799 Записывает в bCenterInFrame значение true
```

<a id="sym-1059529"></a>

## SMaterialEditorUIPreviewZoomer::IsCentered

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 1802 · function

```
bool SMaterialEditorUIPreviewZoomer::IsCentered() const
```

AST · строки 1802–1805

```
1804 Возвращает bCenterInFrame
```

<a id="sym-1059530"></a>

## SMaterialEditorUIPreviewZoomer::ClampViewOffset

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 1807 · function

```
void SMaterialEditorUIPreviewZoomer::ClampViewOffset(const FVector2D & ZoomedPreviewSize,const FVector2D & LocalSize)
```

AST · строки 1807–1811

```
1809 Записывает в PhysicalOffset.X значение ClampViewOffsetAxis(ZoomedPreviewSize.X, LocalSize.X, PhysicalOffset.X)
1810 Записывает в PhysicalOffset.Y значение ClampViewOffsetAxis(ZoomedPreviewSize.Y, LocalSize.Y, PhysicalOffset.Y)
```

<a id="sym-1059531"></a>

## SMaterialEditorUIPreviewZoomer::ClampViewOffsetAxis

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 1813 · function

```
float SMaterialEditorUIPreviewZoomer::ClampViewOffsetAxis(const float ZoomedPreviewSize,const float LocalSize,const float CurrentOffset)
```

AST · строки 1813–1839

```
1815 Если (ZoomedPreviewSize <= LocalSize)
1818   Возвращает 0.0f
1823 Объявляет — const float MaxScrollOffset = LocalSize - ZoomedPreviewSize;
1824 Объявляет — const float MinScrollOffset = 0.f;
1827 Если (CurrentOffset < MaxScrollOffset)
1829   Возвращает MaxScrollOffset
1833 Если (CurrentOffset > MinScrollOffset)
1835   Возвращает MinScrollOffset
1838 Возвращает CurrentOffset
```

<a id="sym-1059532"></a>

## SMaterialEditorUIPreviewViewport::Construct

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 1841 · function

```
void SMaterialEditorUIPreviewViewport::Construct(const FArguments & InArgs,UMaterialInterface * PreviewMaterial)
```

AST · строки 1841–1984

```
1843 Записывает в ZoomLevelFade значение FCurveSequence(0.0f, 1.0f)
1844 Вызывает ZoomLevelFade.JumpToEnd()
1846 Объявляет — UMaterialEditorSettings* Settings = GetMutableDefault<UMaterialEditorSettings>();
1847 Записывает в PreviewSize значение Settings->GetPreviewViewportStartingSize()
1850 Записывает в BackgroundSettings значение Settings->PreviewBackground
1851 Вызывает Settings->OnPostEditChange.AddSP(this, &SMaterialEditorUIPreviewViewport::HandleSettingsChanged)
1853 Операция — ChildSlot [ SNew( SVerticalBox ) + SVerticalBox::Slot() .AutoHeight() [ SNew( SBorder ) .HAlign(HAlign_Fill) .VAlign(VAlign_Top) .BorderImage( FAppStyle::GetBrush("ToolPanel.GroupBorder") ) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding( 3.f ) .AutoWidth() [ SNew( STextBlock ) .Text( LOCTEXT("PreviewSize", "Preview Size" ) ) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding( 3.f ) .MaxWidth( 75 ) [ SNew( SNumericEntryBox<int32> ) .AllowSpin( true ) .MinValue(1) .MaxSliderValue( 4096 ) .OnValueChanged( this, &SMaterialEditorUIPreviewViewport::OnPreviewXChanged ) .OnValueCommitted( this, &SMaterialEditorUIPreviewViewport::OnPreviewXCommitted ) .Value( this, &SMaterialEditorUIPreviewViewport::OnGetPreviewXValue ) .MinDesiredValueWidth( 75 ) .Label() [ SNew( SBox ) .VAlign( VAlign_Center ) [ SNew( STextBlock ) .Text( LOCTEXT("PreviewSize_X", "X") ) ] ] ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding( 3.f ) .MaxWidth( 75 ) [ SNew( SNumericEntryBox<int32> ) .AllowSpin( true ) .MinValue(1) .MaxSliderValue( 4096 ) .MinDesiredValueWidth( 75 ) .OnValueChanged( this, &SMaterialEditorUIPreviewViewport::OnPreviewYChanged ) .OnValueCommitted( this, &SMaterialEditorUIPreviewViewport::OnPreviewYCommitted ) .Value( this, &SMaterialEditorUIPreviewViewport::OnGetPreviewYValue ) .Label() [ SNew( SBox ) .VAlign( VAlign_Center ) [ SNew( STextBlock ) .Text( LOCTEXT("PreviewSize_Y", "Y") ) ] ] ] ] + SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .AutoWidth() [ SNew( SHorizontalBox ) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() .Padding(FMargin(0.f, 0.f, 4.f, 0.f)) [ SNew(STextBlock) .Text(this, &SMaterialEditorUIPreviewViewport::GetZoomText) .ColorAndOpacity(this, &SMaterialEditorUIPreviewViewport::GetZoomTextColorAndOpacity) //.Visibility(EVisibility::SelfHitTestInvisible) .ToolTip(SNew(SToolTip).Text(this, &SMaterialEditorUIPreviewViewport::GetDisplayedAtSizeText)) ] + SHorizontalBox::Slot() .HAlign(HAlign_Right) .AutoWidth() [ SNew( SComboButton ) .ContentPadding(0) .ForegroundColor( FSlateColor::UseForeground() ) .ButtonStyle( FAppStyle::Get(), "ToggleButton" ) .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("ViewOptions"))) .MenuContent() [ BuildViewOptionsMenu().MakeWidget() ] .ButtonContent() [ SNew(SImage) .Image( FAppStyle::GetBrush("GenericViewButton") ) ] ] ] ] ] + SVerticalBox::Slot() [ SAssignNew( PreviewArea, SBorder ) .Padding(0.f) .HAlign( HAlign_Center ) .VAlign( VAlign_Center ) .OnMouseButtonUp(this, &SMaterialEditorUIPreviewViewport::OnViewportClicked) .BorderImage( FAppStyle::GetBrush("BlackBrush") ) .Clipping(EWidgetClipping::ClipToBounds) [ SAssignNew( PreviewZoomer, SMaterialEditorUIPreviewZoomer, PreviewMaterial ) .OnContextMenuRequested(this, &SMaterialEditorUIPreviewViewport::ShowContextMenu) .OnZoomed(this, &SMaterialEditorUIPreviewViewport::HandleDidZoom) .InitialPreviewSize(FVector2D(PreviewSize)) .BackgroundSettings(BackgroundSettings) ] ] ]
```

<a id="sym-1059533"></a>

## SMaterialEditorUIPreviewViewport::~SMaterialEditorUIPreviewViewport

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 1986 · function

```
SMaterialEditorUIPreviewViewport::~SMaterialEditorUIPreviewViewport()
```

AST · строки 1986–1990

```
1988 Объявляет — UMaterialEditorSettings* Settings = GetMutableDefault<UMaterialEditorSettings>();
1989 Вызывает Settings->OnPostEditChange.RemoveAll(this)
```

<a id="sym-1059534"></a>

## SMaterialEditorUIPreviewViewport::GetDisplayedAtSizeText

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 1992 · function

```
FText SMaterialEditorUIPreviewViewport::GetDisplayedAtSizeText() const
```

AST · строки 1992–1996

```
1994 Объявляет — FVector2D DisplayedSize = PreviewZoomer->ComputeZoomedPreviewSize().RoundToVector();
1995 Возвращает FText::Format(LOCTEXT("DisplayedAtSize", "Currently displayed at: {0}x{1}"), FText::AsNumber(DisplayedSize.X), FText::AsNumber(DisplayedSize.Y))
```

<a id="sym-1059535"></a>

## SMaterialEditorUIPreviewViewport::GetZoomText

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 1998 · function

```
FText SMaterialEditorUIPreviewViewport::GetZoomText() const
```

AST · строки 1998–2004

```
2000 Объявляет — static FText ZoomLevelFormat = LOCTEXT("ZoomLevelFormat", "Zoom: {0}");
2002 Объявляет — FText ZoomLevelPercent = FText::AsPercent(PreviewZoomer->GetZoomLevel());
2003 Возвращает FText::FormatOrdered(FTextFormat(ZoomLevelFormat), ZoomLevelPercent)
```

<a id="sym-1059536"></a>

## SMaterialEditorUIPreviewViewport::HandleDidZoom

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 2006 · function

```
void SMaterialEditorUIPreviewViewport::HandleDidZoom()
```

AST · строки 2006–2009

```
2008 Вызывает ZoomLevelFade.Play(this->AsShared())
```

<a id="sym-1059537"></a>

## SMaterialEditorUIPreviewViewport::ExecuteZoomToActual

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 2011 · function

```
void SMaterialEditorUIPreviewViewport::ExecuteZoomToActual()
```

AST · строки 2011–2015

```
2013 Вызывает PreviewZoomer->SetZoomLevel(1.f)
2014 Вызывает PreviewZoomer->ScrollToCenter()
```

<a id="sym-1059538"></a>

## SMaterialEditorUIPreviewViewport::CanZoomToActual

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 2017 · function

```
bool SMaterialEditorUIPreviewViewport::CanZoomToActual() const
```

AST · строки 2017–2020

```
2019 Возвращает !FMath::IsNearlyEqual(PreviewZoomer->GetZoomLevel(), 1.f, 0.01f) || !PreviewZoomer->IsCentered()
```

<a id="sym-1059539"></a>

## SMaterialEditorUIPreviewViewport::GetZoomTextColorAndOpacity

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 2022 · function

```
FSlateColor SMaterialEditorUIPreviewViewport::GetZoomTextColorAndOpacity() const
```

AST · строки 2022–2025

```
2024 Возвращает FLinearColor(1, 1, 1, 1.25f - ZoomLevelFade.GetLerp() * 0.75f)
```

<a id="sym-1059540"></a>

## SMaterialEditorUIPreviewViewport::HandleSettingsChanged

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 2027 · function

```
void SMaterialEditorUIPreviewViewport::HandleSettingsChanged()
```

AST · строки 2027–2037

```
2029 Объявляет — const UMaterialEditorSettings& Settings = *GetDefault<UMaterialEditorSettings>();
2032 Записывает в BackgroundSettings.Checkerboard значение Settings.PreviewBackground.Checkerboard
2033 Записывает в BackgroundSettings.BackgroundColor значение Settings.PreviewBackground.BackgroundColor
2034 Записывает в BackgroundSettings.BorderColor значение Settings.PreviewBackground.BorderColor
2036 Вызывает PreviewZoomer->SetBackgroundSettings(BackgroundSettings)
```

<a id="sym-1059541"></a>

## SMaterialEditorUIPreviewViewport::SetPreviewMaterial

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 2039 · function

```
void SMaterialEditorUIPreviewViewport::SetPreviewMaterial(UMaterialInterface * InMaterialInterface)
```

Передаёт управление PreviewZoomer->SetPreviewMaterial с аргументами InMaterialInterface. Сам вызов записан как отдельная инструкция.

AST · строки 2039–2042

```
2041 Вызывает PreviewZoomer->SetPreviewMaterial(InMaterialInterface)
```

<a id="sym-1059542"></a>

## SMaterialEditorUIPreviewViewport::OnViewportClicked

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 2044 · function

```
FReply SMaterialEditorUIPreviewViewport::OnViewportClicked(const FGeometry & Geometry,const FPointerEvent & MouseEvent)
```

AST · строки 2044–2055

```
2046 Если (MouseEvent.GetEffectingButton() == EKeys::RightMouseButton)
2048   Вызывает ShowContextMenu(Geometry, MouseEvent)
2049   Возвращает FReply::Handled()
2051 Иначе
2053   Возвращает FReply::Unhandled()
```

<a id="sym-1059543"></a>

## SMaterialEditorUIPreviewViewport::ShowContextMenu

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 2057 · function

```
void SMaterialEditorUIPreviewViewport::ShowContextMenu(const FGeometry & Geometry,const FPointerEvent & MouseEvent)
```

AST · строки 2057–2061

```
2059 Объявляет — FWidgetPath WidgetPath = MouseEvent.GetEventPath() != nullptr ? *MouseEvent.GetEventPath() : FWidgetPath();
2060 Вызывает FSlateApplication::Get().PushMenu(AsShared(), WidgetPath, BuildViewOptionsMenu(/* bForContextMenu */ true).MakeWidget(), FSlateApplication::Get().GetCursorPos(), FPopupTransitionEffect::ContextMenu)
```

<a id="sym-1059544"></a>

## SMaterialEditorUIPreviewViewport::OnMouseWheel

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 2063 · function

```
FReply SMaterialEditorUIPreviewViewport::OnMouseWheel(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 2063–2072

```
2066 Если (PreviewArea->IsHovered())
2068   Возвращает PreviewZoomer->HandleScrollEvent(MouseEvent)
2071 Возвращает FReply::Unhandled()
```

<a id="sym-1059545"></a>

## SMaterialEditorUIPreviewViewport::BuildViewOptionsMenu

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 2074 · function

```
FMenuBuilder SMaterialEditorUIPreviewViewport::BuildViewOptionsMenu(bool bForContextMenu)
```

AST · строки 2074–2161

```
2076 Объявляет — auto GenerateBackgroundMenuContent = [this](FMenuBuilder& MenuBuilder) { // Not bothering to create commands for these since they'll probably be rarely changed, // and would mean needing to duplicate your bindings between texture editor and material editor MenuBuilder.AddMenuEntry( LOCTEXT("SolidBackground", "Solid Color"), LOCTEXT("SolidBackground_ToolTip", "Displays a solid background color behind the preview."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SMaterialEditorUIPreviewViewport::SetBackgroundType, EBackgroundType::SolidColor), FCanExecuteAction::CreateLambda([]() { return true; }), FIsActionChecked::CreateSP(this, &SMaterialEditorUIPreviewViewport::IsBackgroundTypeChecked, EBackgroundType::SolidColor) ), NAME_None, EUserInterfaceActionType::RadioButton); MenuBuilder.AddMenuEntry( LOCTEXT("CheckeredBackground", "Checkerboard"), LOCTEXT("CheckeredBackground_ToolTip", "Displays a checkerboard behind the preview."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SMaterialEditorUIPreviewViewport::SetBackgroundType, EBackgroundType::Checkered), FCanExecuteAction::CreateLambda([]() { return true; }), FIsActionChecked::CreateSP(this, &SMaterialEditorUIPreviewViewport::IsBackgroundTypeChecked, EBackgroundType::Checkered) ), NAME_None, EUserInterfaceActionType::RadioButton); };
2105 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
2107 Вызывает MenuBuilder.BeginSection("ZoomSection", LOCTEXT("ZoomSectionHeader", "Zoom"))
2109 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ZoomToActual", "Zoom to 100%"), LOCTEXT("ZoomToActual_Tooltip", "Resets the zoom to 100% and centers the preview."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SMaterialEditorUIPreviewViewport::ExecuteZoomToActual), FCanExecuteAction::CreateSP(this, &SMaterialEditorUIPreviewViewport::CanZoomToActual) ) )
2119 Вызывает MenuBuilder.EndSection()
2122 Вызывает MenuBuilder.BeginSection("ViewportSection", LOCTEXT("ViewportSectionHeader", "Viewport Options"))
2124 Вызывает MenuBuilder.AddSubMenu( LOCTEXT("Background", "Background"), LOCTEXT("BackgroundTooltip", "Configure the preview's background."), FNewMenuDelegate::CreateLambda(GenerateBackgroundMenuContent) )
2130 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ShowBorder", "Show Border"), LOCTEXT("ShowBorder_Tooltip", "Displays a border around the preview bounds."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SMaterialEditorUIPreviewViewport::ToggleShowBorder), FCanExecuteAction::CreateLambda([]() { return true; }), FIsActionChecked::CreateSP(this, &SMaterialEditorUIPreviewViewport::IsShowBorderChecked) ), NAME_None, EUserInterfaceActionType::ToggleButton)
2142 Вызывает MenuBuilder.EndSection()
2145 Если (!bForContextMenu)
2147   Вызывает MenuBuilder.AddMenuSeparator()
2149   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("Settings", "Settings"), LOCTEXT("Settings_Tooltip", "Opens the material editor preferences pane."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SMaterialEditorUIPreviewViewport::HandleSettingsActionExecute) ), NAME_None, EUserInterfaceActionType::Button)
2160 Возвращает MenuBuilder
```

<a id="sym-1059546"></a>

## SMaterialEditorUIPreviewViewport::BuildViewOptionsMenu::__anon0f18ef640302

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 2077 · function

```
SMaterialEditorUIPreviewViewport::BuildViewOptionsMenu::__anon0f18ef640302(FMenuBuilder& MenuBuilder)
```

Лямбда AST · строки 2077–2103

```
2076 Захват лямбды — [this]
2080 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("SolidBackground", "Solid Color"), LOCTEXT("SolidBackground_ToolTip", "Displays a solid background color behind the preview."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SMaterialEditorUIPreviewViewport::SetBackgroundType, EBackgroundType::SolidColor), FCanExecuteAction::CreateLambda([]() { return true; }), FIsActionChecked::CreateSP(this, &SMaterialEditorUIPreviewViewport::IsBackgroundTypeChecked, EBackgroundType::SolidColor) ), NAME_None, EUserInterfaceActionType::RadioButton)
2092 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("CheckeredBackground", "Checkerboard"), LOCTEXT("CheckeredBackground_ToolTip", "Displays a checkerboard behind the preview."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SMaterialEditorUIPreviewViewport::SetBackgroundType, EBackgroundType::Checkered), FCanExecuteAction::CreateLambda([]() { return true; }), FIsActionChecked::CreateSP(this, &SMaterialEditorUIPreviewViewport::IsBackgroundTypeChecked, EBackgroundType::Checkered) ), NAME_None, EUserInterfaceActionType::RadioButton)
```

<a id="sym-1059547"></a>

## SMaterialEditorUIPreviewViewport::BuildViewOptionsMenu::__anon0f18ef640302::__anon0f18ef640402

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 2086 · function

```
SMaterialEditorUIPreviewViewport::BuildViewOptionsMenu::__anon0f18ef640302::__anon0f18ef640402()
```

Лямбда AST · строки 2086–2086

```
2086 Захват лямбды — []
2086 Возвращает true
```

<a id="sym-1059548"></a>

## SMaterialEditorUIPreviewViewport::BuildViewOptionsMenu::__anon0f18ef640302::__anon0f18ef640502

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 2098 · function

```
SMaterialEditorUIPreviewViewport::BuildViewOptionsMenu::__anon0f18ef640302::__anon0f18ef640502()
```

Лямбда AST · строки 2098–2098

```
2098 Захват лямбды — []
2098 Возвращает true
```

<a id="sym-1059549"></a>

## SMaterialEditorUIPreviewViewport::BuildViewOptionsMenu::__anon0f18ef640602

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 2136 · function

```
SMaterialEditorUIPreviewViewport::BuildViewOptionsMenu::__anon0f18ef640602()
```

Лямбда AST · строки 2136–2136

```
2136 Захват лямбды — []
2136 Возвращает true
```

<a id="sym-1059550"></a>

## SMaterialEditorUIPreviewViewport::HandleSettingsActionExecute

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 2163 · function

```
void SMaterialEditorUIPreviewViewport::HandleSettingsActionExecute()
```

AST · строки 2163–2166

```
2165 Вызывает FModuleManager::LoadModuleChecked<ISettingsModule>("Settings").ShowViewer("Editor", "ContentEditors", "Material Editor")
```

<a id="sym-1059551"></a>

## SMaterialEditorUIPreviewViewport::OnPreviewXChanged

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 2168 · function

```
void SMaterialEditorUIPreviewViewport::OnPreviewXChanged(int32 NewValue)
```

AST · строки 2168–2172

```
2170 Записывает в PreviewSize.X значение NewValue
2171 Вызывает PreviewZoomer->SetPreviewSize( FVector2D( PreviewSize ) )
```

<a id="sym-1059552"></a>

## SMaterialEditorUIPreviewViewport::OnPreviewXCommitted

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 2174 · function

```
void SMaterialEditorUIPreviewViewport::OnPreviewXCommitted(int32 NewValue,ETextCommit::Type)
```

Передаёт управление OnPreviewXChanged с аргументами  NewValue . Сам вызов записан как отдельная инструкция.

AST · строки 2174–2177

```
2176 Вызывает OnPreviewXChanged( NewValue )
```

<a id="sym-1059553"></a>

## SMaterialEditorUIPreviewViewport::OnPreviewYChanged

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 2179 · function

```
void SMaterialEditorUIPreviewViewport::OnPreviewYChanged(int32 NewValue)
```

AST · строки 2179–2183

```
2181 Записывает в PreviewSize.Y значение NewValue
2182 Вызывает PreviewZoomer->SetPreviewSize( FVector2D( PreviewSize ) )
```

<a id="sym-1059554"></a>

## SMaterialEditorUIPreviewViewport::OnPreviewYCommitted

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 2185 · function

```
void SMaterialEditorUIPreviewViewport::OnPreviewYCommitted(int32 NewValue,ETextCommit::Type)
```

Передаёт управление OnPreviewYChanged с аргументами  NewValue . Сам вызов записан как отдельная инструкция.

AST · строки 2185–2188

```
2187 Вызывает OnPreviewYChanged( NewValue )
```

<a id="sym-1059555"></a>

## SMaterialEditorUIPreviewViewport::IsBackgroundTypeChecked

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 2190 · function

```
bool SMaterialEditorUIPreviewViewport::IsBackgroundTypeChecked(EBackgroundType BackgroundType) const
```

Результат определяет оператор == для левого операнда BackgroundSettings.BackgroundType и правого операнда BackgroundType.

AST · строки 2190–2193

```
2192 Возвращает BackgroundSettings.BackgroundType == BackgroundType
```

<a id="sym-1059556"></a>

## SMaterialEditorUIPreviewViewport::IsShowBorderChecked

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 2195 · function

```
bool SMaterialEditorUIPreviewViewport::IsShowBorderChecked() const
```

AST · строки 2195–2198

```
2197 Возвращает BackgroundSettings.bShowBorder
```

<a id="sym-1059557"></a>

## SMaterialEditorUIPreviewViewport::SetBackgroundType

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 2200 · function

```
void SMaterialEditorUIPreviewViewport::SetBackgroundType(EBackgroundType NewBackgroundType)
```

AST · строки 2200–2207

```
2202 Записывает в BackgroundSettings.BackgroundType значение NewBackgroundType
2203 Вызывает PreviewZoomer->SetBackgroundSettings(BackgroundSettings)
2206 Записывает в GetMutableDefault<UMaterialEditorSettings>()->PreviewBackground.BackgroundType значение BackgroundSettings.BackgroundType
```

<a id="sym-1059558"></a>

## SMaterialEditorUIPreviewViewport::ToggleShowBorder

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.cpp, строка 2209 · function

```
void SMaterialEditorUIPreviewViewport::ToggleShowBorder()
```

AST · строки 2209–2216

```
2211 Записывает в BackgroundSettings.bShowBorder значение !BackgroundSettings.bShowBorder
2212 Вызывает PreviewZoomer->SetBackgroundSettings(BackgroundSettings)
2215 Записывает в GetMutableDefault<UMaterialEditorSettings>()->PreviewBackground.bShowBorder значение BackgroundSettings.bShowBorder
```

<a id="sym-1059559"></a>

## SMaterialEditor3DPreviewViewport::SLATE_BEGIN_ARGS

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.h, строка 39 · function

```
SMaterialEditor3DPreviewViewport::SLATE_BEGIN_ARGS(SMaterialEditor3DPreviewViewport)
```

AST · строки 39–40

```
40 Инициализирует — : _PreviewMaterial(nullptr)
40 Пустое тело функции.
```

<a id="sym-1059560"></a>

## SMaterialEditor3DPreviewViewport::SLATE_ARGUMENT

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.h, строка 41 · prototype

```
SMaterialEditor3DPreviewViewport::SLATE_ARGUMENT(TWeakPtr<IMaterialEditor>,MaterialEditor)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1059561"></a>

## SMaterialEditor3DPreviewViewport::~SMaterialEditor3DPreviewViewport

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.h, строка 46 · prototype

```
SMaterialEditor3DPreviewViewport::~SMaterialEditor3DPreviewViewport()
```

[Разбор связанной реализации](symbols-1060.md#sym-1059421)

<a id="sym-1059562"></a>

## SMaterialEditor3DPreviewViewport::AddReferencedObjects

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.h, строка 48 · prototype

```
void SMaterialEditor3DPreviewViewport::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059422)

<a id="sym-1059563"></a>

## SMaterialEditor3DPreviewViewport::GetReferencerName

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.h, строка 49 · function

```
FString SMaterialEditor3DPreviewViewport::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "SMaterialEditor3DPreviewViewport". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–52

```
51 Возвращает TEXT("SMaterialEditor3DPreviewViewport")
```

<a id="sym-1059564"></a>

## SMaterialEditor3DPreviewViewport::RefreshViewport

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.h, строка 54 · prototype

```
void SMaterialEditor3DPreviewViewport::RefreshViewport()
```

[Разбор связанной реализации](symbols-1060.md#sym-1059423)

<a id="sym-1059565"></a>

## SMaterialEditor3DPreviewViewport::SetPreviewAsset

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.h, строка 62 · prototype

```
bool SMaterialEditor3DPreviewViewport::SetPreviewAsset(UObject * InAsset)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059424)

Комментарий исходника

```
Sets the mesh on which to preview the material.  One of either InStaticMesh or InSkeletalMesh must be non-NULL!
Does nothing if a skeletal mesh was specified but the material has bUsedWithSkeletalMesh=false.

@return	true if a mesh was set successfully, false otherwise.
```

<a id="sym-1059566"></a>

## SMaterialEditor3DPreviewViewport::SetPreviewAssetByName

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.h, строка 71 · prototype

```
bool SMaterialEditor3DPreviewViewport::SetPreviewAssetByName(const TCHAR * InAssetName)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059425)

Комментарий исходника

```
Sets the preview asset to the named asset, if it can be found and is convertible into a UMeshComponent subclass.
Does nothing if the named asset is not found or if the named asset is a skeletal mesh but the material has
bUsedWithSkeletalMesh=false.

@return	true if the named asset was found and set successfully, false otherwise.
```

<a id="sym-1059567"></a>

## SMaterialEditor3DPreviewViewport::SetPreviewMaterial

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.h, строка 73 · prototype

```
void SMaterialEditor3DPreviewViewport::SetPreviewMaterial(UMaterialInterface * InMaterialInterface)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059430)

<a id="sym-1059568"></a>

## SMaterialEditor3DPreviewViewport::OnAddedToTab

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.h, строка 85 · prototype

```
void SMaterialEditor3DPreviewViewport::OnAddedToTab(const TSharedRef<SDockTab> & OwnerTab)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059431)

Комментарий исходника

```
The material editor has been added to a tab
```

<a id="sym-1059569"></a>

## SMaterialEditor3DPreviewViewport::GetPreviewScene

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.h, строка 87 · function

```
TSharedRef<class FAdvancedPreviewScene> SMaterialEditor3DPreviewViewport::GetPreviewScene()
```

Возвращает результат AdvancedPreviewScene.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–87

```
87 Возвращает AdvancedPreviewScene.ToSharedRef()
```

<a id="sym-1059570"></a>

## SMaterialEditor3DPreviewViewport::OnSetPreviewPrimitive

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.h, строка 90 · prototype

```
void SMaterialEditor3DPreviewViewport::OnSetPreviewPrimitive(EThumbnailPrimType PrimType)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059437)

Комментарий исходника

```
Event handlers
```

<a id="sym-1059571"></a>

## SMaterialEditor3DPreviewViewport::IsPreviewPrimitiveChecked

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.h, строка 91 · prototype

```
bool SMaterialEditor3DPreviewViewport::IsPreviewPrimitiveChecked(EThumbnailPrimType PrimType) const
```

[Разбор связанной реализации](symbols-1060.md#sym-1059438)

<a id="sym-1059572"></a>

## SMaterialEditor3DPreviewViewport::OnSetPreviewMeshFromSelection

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.h, строка 92 · prototype

```
void SMaterialEditor3DPreviewViewport::OnSetPreviewMeshFromSelection()
```

[Разбор связанной реализации](symbols-1060.md#sym-1059439)

<a id="sym-1059573"></a>

## SMaterialEditor3DPreviewViewport::IsPreviewMeshFromSelectionChecked

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.h, строка 93 · prototype

```
bool SMaterialEditor3DPreviewViewport::IsPreviewMeshFromSelectionChecked() const
```

[Разбор связанной реализации](symbols-1060.md#sym-1059441)

<a id="sym-1059574"></a>

## SMaterialEditor3DPreviewViewport::OnSetPreviewMeshMaterialSlots

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.h, строка 94 · prototype

```
void SMaterialEditor3DPreviewViewport::OnSetPreviewMeshMaterialSlots()
```

[Разбор связанной реализации](symbols-1060.md#sym-1059442)

<a id="sym-1059575"></a>

## SMaterialEditor3DPreviewViewport::DoesPreviewMeshContainSlots

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.h, строка 95 · prototype

```
bool SMaterialEditor3DPreviewViewport::DoesPreviewMeshContainSlots() const
```

[Разбор связанной реализации](symbols-1060.md#sym-1059443)

<a id="sym-1059576"></a>

## SMaterialEditor3DPreviewViewport::TogglePreviewBackground

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.h, строка 97 · prototype

```
void SMaterialEditor3DPreviewViewport::TogglePreviewBackground()
```

[Разбор связанной реализации](symbols-1060.md#sym-1059444)

<a id="sym-1059577"></a>

## SMaterialEditor3DPreviewViewport::IsTogglePreviewBackgroundChecked

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.h, строка 98 · prototype

```
bool SMaterialEditor3DPreviewViewport::IsTogglePreviewBackgroundChecked() const
```

[Разбор связанной реализации](symbols-1060.md#sym-1059445)

<a id="sym-1059578"></a>

## SMaterialEditor3DPreviewViewport::GetViewportWidget

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.h, строка 101 · prototype

```
TSharedRef<class SEditorViewport> SMaterialEditor3DPreviewViewport::GetViewportWidget()
```

[Разбор связанной реализации](symbols-1060.md#sym-1059446)

Комментарий исходника

```
ICommonEditorViewportToolbarInfoProvider interface
```

<a id="sym-1059579"></a>

## SMaterialEditor3DPreviewViewport::GetExtenders

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.h, строка 102 · prototype

```
TSharedPtr<FExtender> SMaterialEditor3DPreviewViewport::GetExtenders() const
```

[Разбор связанной реализации](symbols-1060.md#sym-1059447)

<a id="sym-1059580"></a>

## SMaterialEditor3DPreviewViewport::OnFloatingButtonClicked

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.h, строка 103 · prototype

```
void SMaterialEditor3DPreviewViewport::OnFloatingButtonClicked()
```

[Разбор связанной реализации](symbols-1060.md#sym-1059448)

<a id="sym-1059581"></a>

## SMaterialEditor3DPreviewViewport::MakeEditorViewportClient

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.h, строка 108 · prototype

```
TSharedRef<FEditorViewportClient> SMaterialEditor3DPreviewViewport::MakeEditorViewportClient()
```

[Разбор связанной реализации](symbols-1060.md#sym-1059449)

Комментарий исходника

```
SEditorViewport interface
```

<a id="sym-1059582"></a>

## SMaterialEditor3DPreviewViewport::BuildViewportToolbar

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.h, строка 109 · prototype

```
TSharedPtr<SWidget> SMaterialEditor3DPreviewViewport::BuildViewportToolbar()
```

[Разбор связанной реализации](symbols-1060.md#sym-1059450)

<a id="sym-1059583"></a>

## SMaterialEditor3DPreviewViewport::CreatePreviewProfileController

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.h, строка 110 · prototype

```
TSharedPtr<IPreviewProfileController> SMaterialEditor3DPreviewViewport::CreatePreviewProfileController()
```

[Разбор связанной реализации](symbols-1060.md#sym-1059451)

<a id="sym-1059584"></a>

## SMaterialEditor3DPreviewViewport::GenerateMaterialSlotMenu

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.h, строка 111 · prototype

```
TSharedRef<SWidget> SMaterialEditor3DPreviewViewport::GenerateMaterialSlotMenu()
```

[Разбор связанной реализации](symbols-1060.md#sym-1059457)

<a id="sym-1059585"></a>

## SMaterialEditor3DPreviewViewport::PopulateViewportOverlays

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.h, строка 113 · prototype

```
void SMaterialEditor3DPreviewViewport::PopulateViewportOverlays(TSharedRef<class SOverlay> Overlay)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059458)

<a id="sym-1059586"></a>

## SMaterialEditor3DPreviewViewport::OnGetViewportContentVisibility

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.h, строка 114 · prototype

```
EVisibility SMaterialEditor3DPreviewViewport::OnGetViewportContentVisibility() const
```

[Разбор связанной реализации](symbols-1060.md#sym-1059459)

<a id="sym-1059587"></a>

## SMaterialEditor3DPreviewViewport::BindCommands

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.h, строка 115 · prototype

```
void SMaterialEditor3DPreviewViewport::BindCommands()
```

[Разбор связанной реализации](symbols-1060.md#sym-1059433)

<a id="sym-1059588"></a>

## SMaterialEditor3DPreviewViewport::OnFocusViewportToSelection

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.h, строка 116 · prototype

```
void SMaterialEditor3DPreviewViewport::OnFocusViewportToSelection()
```

[Разбор связанной реализации](symbols-1060.md#sym-1059434)

<a id="sym-1059589"></a>

## SMaterialEditor3DPreviewViewport::OnDrop

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.h, строка 119 · prototype

```
FReply SMaterialEditor3DPreviewViewport::OnDrop(const FGeometry & InGeometry,const FDragDropEvent & InEvent)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059435)

Комментарий исходника

```
~ Begin SWidget
```

<a id="sym-1059590"></a>

## SMaterialEditor3DPreviewViewport::GetPreviewingMaterialInterface

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.h, строка 124 · prototype

```
UMaterialInterface * SMaterialEditor3DPreviewViewport::GetPreviewingMaterialInterface()
```

[Разбор связанной реализации](symbols-1060.md#sym-1059436)

Комментарий исходника

```
If we have a MaterialEditor, it will look up the preview material from that. Otherwise it will fallback to previewing this material
```

<a id="sym-1059591"></a>

## SMaterialEditor3DPreviewViewport::OnPropertyChanged

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.h, строка 126 · prototype

```
void SMaterialEditor3DPreviewViewport::OnPropertyChanged(UObject * ObjectBeingModified,FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059460)

<a id="sym-1059592"></a>

## SMaterialEditor3DPreviewViewport::ApplyStateToAllSlots

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.h, строка 129 · prototype

```
void SMaterialEditor3DPreviewViewport::ApplyStateToAllSlots(bool bState)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059452)

Комментарий исходника

```
Helper function for applying state logic to all material slots + updates
```

<a id="sym-1059593"></a>

## SMaterialEditor3DPreviewViewport::OnSelectAllSlots

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.h, строка 132 · prototype

```
void SMaterialEditor3DPreviewViewport::OnSelectAllSlots()
```

[Разбор связанной реализации](symbols-1060.md#sym-1059453)

Комментарий исходника

```
Set true for usage to all material slots
```

<a id="sym-1059594"></a>

## SMaterialEditor3DPreviewViewport::OnSelectNoSlots

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.h, строка 135 · prototype

```
void SMaterialEditor3DPreviewViewport::OnSelectNoSlots()
```

[Разбор связанной реализации](symbols-1060.md#sym-1059454)

Комментарий исходника

```
Set false for usage to all material slots
```

<a id="sym-1059595"></a>

## SMaterialEditor3DPreviewViewport::OnMaterialSlotCheckStateChanged

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.h, строка 138 · prototype

```
void SMaterialEditor3DPreviewViewport::OnMaterialSlotCheckStateChanged(ECheckBoxState NewState,int32 SlotIndex)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059455)

Комментарий исходника

```
Updates the scene preview mesh when a checkbox state changes
```

<a id="sym-1059596"></a>

## SMaterialEditor3DPreviewViewport::IsMaterialSlotChecked

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.h, строка 141 · prototype

```
ECheckBoxState SMaterialEditor3DPreviewViewport::IsMaterialSlotChecked(int32 SlotIndex) const
```

[Разбор связанной реализации](symbols-1060.md#sym-1059456)

Комментарий исходника

```
Returns if a material slot is checked/should show the preview material
```

<a id="sym-1059597"></a>

## SMaterialEditor3DPreviewViewport::IsVisible

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.h, строка 149 · prototype

```
bool SMaterialEditor3DPreviewViewport::IsVisible() const
```

[Разбор связанной реализации](symbols-1060.md#sym-1059432)

<a id="sym-1059598"></a>

## SMaterialEditorUIPreviewViewport::SLATE_BEGIN_ARGS

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.h, строка 185 · function

```
SMaterialEditorUIPreviewViewport::SLATE_BEGIN_ARGS(SMaterialEditorUIPreviewViewport)
```

AST · строки 185–185

```
185 Пустое тело функции.
```

<a id="sym-1059599"></a>

## SMaterialEditorUIPreviewViewport::SLATE_END_ARGS

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.h, строка 186 · prototype

```
SMaterialEditorUIPreviewViewport::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1059600"></a>

## SMaterialEditorUIPreviewViewport::~SMaterialEditorUIPreviewViewport

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.h, строка 189 · prototype

```
SMaterialEditorUIPreviewViewport::~SMaterialEditorUIPreviewViewport()
```

[Разбор связанной реализации](symbols-1060.md#sym-1059533)

<a id="sym-1059601"></a>

## SMaterialEditorUIPreviewViewport::SetPreviewMaterial

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.h, строка 191 · prototype

```
void SMaterialEditorUIPreviewViewport::SetPreviewMaterial(UMaterialInterface * InMaterialInterface)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059541)

<a id="sym-1059602"></a>

## SMaterialEditorUIPreviewViewport::OnPreviewXChanged

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.h, строка 194 · prototype

```
void SMaterialEditorUIPreviewViewport::OnPreviewXChanged(int32 NewValue)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059551)

<a id="sym-1059603"></a>

## SMaterialEditorUIPreviewViewport::OnPreviewXCommitted

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.h, строка 195 · prototype

```
void SMaterialEditorUIPreviewViewport::OnPreviewXCommitted(int32 NewValue,ETextCommit::Type)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059552)

<a id="sym-1059604"></a>

## SMaterialEditorUIPreviewViewport::OnPreviewYChanged

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.h, строка 196 · prototype

```
void SMaterialEditorUIPreviewViewport::OnPreviewYChanged(int32 NewValue)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059553)

<a id="sym-1059605"></a>

## SMaterialEditorUIPreviewViewport::OnPreviewYCommitted

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.h, строка 197 · prototype

```
void SMaterialEditorUIPreviewViewport::OnPreviewYCommitted(int32 NewValue,ETextCommit::Type)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059554)

<a id="sym-1059606"></a>

## SMaterialEditorUIPreviewViewport::OnGetPreviewXValue

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.h, строка 198 · function

```
TOptional<int32> SMaterialEditorUIPreviewViewport::OnGetPreviewXValue() const
```

AST · строки 198–198

```
198 Возвращает PreviewSize.X
```

<a id="sym-1059607"></a>

## SMaterialEditorUIPreviewViewport::OnGetPreviewYValue

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.h, строка 199 · function

```
TOptional<int32> SMaterialEditorUIPreviewViewport::OnGetPreviewYValue() const
```

AST · строки 199–199

```
199 Возвращает PreviewSize.Y
```

<a id="sym-1059608"></a>

## SMaterialEditorUIPreviewViewport::IsBackgroundTypeChecked

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.h, строка 201 · prototype

```
bool SMaterialEditorUIPreviewViewport::IsBackgroundTypeChecked(EBackgroundType BackgroundType) const
```

[Разбор связанной реализации](symbols-1060.md#sym-1059555)

<a id="sym-1059609"></a>

## SMaterialEditorUIPreviewViewport::IsShowBorderChecked

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.h, строка 202 · prototype

```
bool SMaterialEditorUIPreviewViewport::IsShowBorderChecked() const
```

[Разбор связанной реализации](symbols-1060.md#sym-1059556)

<a id="sym-1059610"></a>

## SMaterialEditorUIPreviewViewport::SetBackgroundType

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.h, строка 204 · prototype

```
void SMaterialEditorUIPreviewViewport::SetBackgroundType(EBackgroundType NewBackgroundType)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059557)

<a id="sym-1059611"></a>

## SMaterialEditorUIPreviewViewport::ToggleShowBorder

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.h, строка 205 · prototype

```
void SMaterialEditorUIPreviewViewport::ToggleShowBorder()
```

[Разбор связанной реализации](symbols-1060.md#sym-1059558)

<a id="sym-1059612"></a>

## SMaterialEditorUIPreviewViewport::BuildViewOptionsMenu

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.h, строка 207 · prototype

```
FMenuBuilder SMaterialEditorUIPreviewViewport::BuildViewOptionsMenu(bool bForContextMenu=false)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059545)

<a id="sym-1059613"></a>

## SMaterialEditorUIPreviewViewport::OnViewportClicked

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.h, строка 208 · prototype

```
FReply SMaterialEditorUIPreviewViewport::OnViewportClicked(const FGeometry & Geometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059542)

<a id="sym-1059614"></a>

## SMaterialEditorUIPreviewViewport::ShowContextMenu

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.h, строка 209 · prototype

```
void SMaterialEditorUIPreviewViewport::ShowContextMenu(const FGeometry & Geometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059543)

<a id="sym-1059615"></a>

## SMaterialEditorUIPreviewViewport::OnMouseWheel

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.h, строка 211 · prototype

```
FReply SMaterialEditorUIPreviewViewport::OnMouseWheel(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059544)

<a id="sym-1059616"></a>

## SMaterialEditorUIPreviewViewport::HandleSettingsActionExecute

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.h, строка 212 · prototype

```
void SMaterialEditorUIPreviewViewport::HandleSettingsActionExecute()
```

[Разбор связанной реализации](symbols-1060.md#sym-1059550)

<a id="sym-1059617"></a>

## SMaterialEditorUIPreviewViewport::HandleSettingsChanged

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.h, строка 213 · prototype

```
void SMaterialEditorUIPreviewViewport::HandleSettingsChanged()
```

[Разбор связанной реализации](symbols-1060.md#sym-1059540)

<a id="sym-1059618"></a>

## SMaterialEditorUIPreviewViewport::HandleDidZoom

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.h, строка 215 · prototype

```
void SMaterialEditorUIPreviewViewport::HandleDidZoom()
```

[Разбор связанной реализации](symbols-1060.md#sym-1059536)

<a id="sym-1059619"></a>

## SMaterialEditorUIPreviewViewport::ExecuteZoomToActual

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.h, строка 216 · prototype

```
void SMaterialEditorUIPreviewViewport::ExecuteZoomToActual()
```

[Разбор связанной реализации](symbols-1060.md#sym-1059537)

<a id="sym-1059620"></a>

## SMaterialEditorUIPreviewViewport::CanZoomToActual

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.h, строка 217 · prototype

```
bool SMaterialEditorUIPreviewViewport::CanZoomToActual() const
```

[Разбор связанной реализации](symbols-1060.md#sym-1059538)

<a id="sym-1059621"></a>

## SMaterialEditorUIPreviewViewport::GetZoomTextColorAndOpacity

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.h, строка 218 · prototype

```
FSlateColor SMaterialEditorUIPreviewViewport::GetZoomTextColorAndOpacity() const
```

[Разбор связанной реализации](symbols-1060.md#sym-1059539)

<a id="sym-1059622"></a>

## SMaterialEditorUIPreviewViewport::GetZoomText

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.h, строка 219 · prototype

```
FText SMaterialEditorUIPreviewViewport::GetZoomText() const
```

[Разбор связанной реализации](symbols-1060.md#sym-1059535)

<a id="sym-1059623"></a>

## SMaterialEditorUIPreviewViewport::GetDisplayedAtSizeText

Source/Editor/MaterialEditor/Private/SMaterialEditorViewport.h, строка 220 · prototype

```
FText SMaterialEditorUIPreviewViewport::GetDisplayedAtSizeText() const
```

[Разбор связанной реализации](symbols-1060.md#sym-1059534)

<a id="sym-1059624"></a>

## SCustomSharedSamplerRow::SLATE_BEGIN_ARGS

Source/Editor/MaterialEditor/Private/SMaterialExpressionsOverviewWidget.cpp, строка 11 · function

```
SCustomSharedSamplerRow::SLATE_BEGIN_ARGS(SCustomSharedSamplerRow)
```

AST · строки 11–11

```
11 Пустое тело функции.
```

<a id="sym-1059625"></a>

## SCustomSharedSamplerRow::SLATE_ARGUMENT

Source/Editor/MaterialEditor/Private/SMaterialExpressionsOverviewWidget.cpp, строка 12 · function

```
SCustomSharedSamplerRow::SLATE_ARGUMENT(TSharedPtr<FSharedSamplerDataRowData>,Entry)
```

Границы Ctags · строки 12–24

```
17 Записывает в RowData значение Args._Entry
19 Вызывает FSuperRowType::Construct( FSuperRowType::FArguments() .Padding(1.0f), OwnerTableView )
```

<a id="sym-1059626"></a>

## SCustomSharedSamplerRow::GenerateWidgetForColumn

Source/Editor/MaterialEditor/Private/SMaterialExpressionsOverviewWidget.cpp, строка 27 · function

```
TSharedRef<SWidget> SCustomSharedSamplerRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 27–49

```
29 Объявляет — TSharedRef<STextBlock> TextBlock = SNew(STextBlock);
31 Если (RowData->bIsDuplicate)
33   Вызывает TextBlock->SetToolTip(SNew(SToolTip).Text(FText::FromString("This slot is potentially incorrectly overlapping")).BorderImage(FCoreStyle::Get().GetBrush("ToolTip.BrightBackground")))
34   Вызывает TextBlock->SetColorAndOpacity(FSlateColor(FLinearColor::Red))
37 Если (ColumnName == "Reference Count")
39   Вызывает TextBlock->SetText(FText::FromString(FString::FormatAsNumber(RowData->Count)))
40   Возвращает TextBlock
42 Иначе
42   Если (ColumnName == "Name")
44     Вызывает TextBlock->SetText(FText::FromString(RowData->Name))
45     Возвращает TextBlock
48 Возвращает SNullWidget::NullWidget
```

<a id="sym-1059627"></a>

## SMaterialExpressionsOverviewPanel::Construct

Source/Editor/MaterialEditor/Private/SMaterialExpressionsOverviewWidget.cpp, строка 55 · function

```
void SMaterialExpressionsOverviewPanel::Construct(const FArguments & InArgs)
```

AST · строки 55–109

```
57 Операция — this->ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() [ SNew(SBorder) .Padding(FMargin(4.0f)) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(FMargin(3.0f, 4.0f)) .HAlign(HAlign_Left) .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(FText::FromString("Textures")) ] ] + SVerticalBox::Slot() .Padding(FMargin(3.0f, 2.0f, 3.0f, 3.0f)) [ SNew(SBorder) [ SNew(SScrollBox) + SScrollBox::Slot() [ SAssignNew(ListViewWidget, SListView<TSharedPtr<FSharedSamplerDataRowData>>) .ListItemsSource(&Items) .OnGenerateRow(this, &SMaterialExpressionsOverviewPanel::OnGenerateRowForList) .OnMouseButtonClick(this, &SMaterialExpressionsOverviewPanel::OnMouseButtonClick) .SelectionMode(ESelectionMode::Single) .HeaderRow ( SNew(SHeaderRow) + SHeaderRow::Column("Name").DefaultLabel(FText::FromString("Name")) + SHeaderRow::Column("Reference Count").DefaultLabel(FText::FromString("Reference Count")) ) ] ] ] ] ] ]
106 Записывает в MaterialEditorInstance значение InArgs._InMaterialEditorInstance
107 Записывает в MaterialDetailsView значение InArgs._InMaterialDetailsView
108 Вызывает Refresh()
```

<a id="sym-1059628"></a>

## SMaterialExpressionsOverviewPanel::SetEditorInstance

Source/Editor/MaterialEditor/Private/SMaterialExpressionsOverviewWidget.cpp, строка 111 · function

```
void SMaterialExpressionsOverviewPanel::SetEditorInstance(UMaterialEditorPreviewParameters * InMaterialEditorInstance)
```

AST · строки 111–115

```
113 Записывает в MaterialEditorInstance значение InMaterialEditorInstance
114 Вызывает Refresh()
```

<a id="sym-1059629"></a>

## SMaterialExpressionsOverviewPanel::Refresh

Source/Editor/MaterialEditor/Private/SMaterialExpressionsOverviewWidget.cpp, строка 117 · function

```
void SMaterialExpressionsOverviewPanel::Refresh()
```

AST · строки 117–156

```
119 Если (!MaterialEditorInstance)
122   Завершает вызов без значения
125 Объявляет — TMap<FString, int32> SamplerPairs;
126 Объявляет — TArray<UMaterialExpressionTextureSample*> TextureSamples;
127 Вызывает MaterialEditorInstance->PreviewMaterial->GetAllExpressionsInMaterialAndFunctionsOfType<UMaterialExpressionTextureSample>(TextureSamples)
129 Перебор — for (const UMaterialExpressionTextureSample* Expr : TextureSamples)
131   Объявляет — const FString TextureName = Expr->GetReferencedTexture() != nullptr ? Expr->GetReferencedTexture()->GetName() : Expr->GetName();
132   Объявляет — int32 Sampler = SamplerPairs.FindOrAdd(TextureName);
133   Вызывает SamplerPairs.Add(TextureName, ++Sampler)
136 Вызывает Items.Empty()
139 Перебор — for (const auto& Params : SamplerPairs)
141   Вызывает Items.Add(MakeShareable(new FSharedSamplerDataRowData(Params.Key, Params.Value)))
145 Вызывает Items.StableSort([](const TSharedPtr<FSharedSamplerDataRowData>& A, const TSharedPtr<FSharedSamplerDataRowData>& B) { int32 CountA = A->Count; int32 CountB = B->Count; if (CountA == CountB) { return A->Name < B->Name; } return CountA < CountB; })
155 Вызывает ListViewWidget->RequestListRefresh()
```

<a id="sym-1059630"></a>

## SMaterialExpressionsOverviewPanel::Refresh::__anona085921b0102

Source/Editor/MaterialEditor/Private/SMaterialExpressionsOverviewWidget.cpp, строка 145 · function

```
SMaterialExpressionsOverviewPanel::Refresh::__anona085921b0102(const TSharedPtr<FSharedSamplerDataRowData>& A, const TSharedPtr<FSharedSamplerDataRowData>& B)
```

Лямбда AST · строки 145–153

```
145 Захват лямбды — []
146 Объявляет — int32 CountA = A->Count;
147 Объявляет — int32 CountB = B->Count;
148 Если (CountA == CountB)
150   Возвращает A->Name < B->Name
152 Возвращает CountA < CountB
```

<a id="sym-1059631"></a>

## SMaterialExpressionsOverviewPanel::OnGenerateRowForList

Source/Editor/MaterialEditor/Private/SMaterialExpressionsOverviewWidget.cpp, строка 158 · function

```
TSharedRef<ITableRow> SMaterialExpressionsOverviewPanel::OnGenerateRowForList(TSharedPtr<FSharedSamplerDataRowData> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 158–161

```
160 Возвращает SNew(SCustomSharedSamplerRow, OwnerTable).Entry(Item)
```

<a id="sym-1059632"></a>

## SMaterialExpressionsOverviewPanel::OnMouseButtonClick

Source/Editor/MaterialEditor/Private/SMaterialExpressionsOverviewWidget.cpp, строка 163 · function

```
void SMaterialExpressionsOverviewPanel::OnMouseButtonClick(const TSharedPtr<FSharedSamplerDataRowData> RowData)
```

AST · строки 163–188

```
166 Если (!MaterialDetailsView)
168   Завершает вызов без значения
171 Объявляет — TArray<UMaterialExpressionTextureSample*> TextureSamples;
172 Вызывает MaterialEditorInstance->PreviewMaterial->GetAllExpressionsInMaterialAndFunctionsOfType<UMaterialExpressionTextureSample>(TextureSamples)
174 Объявляет — UObject* SelectedObject = nullptr;
175 Перебор — for (UMaterialExpressionTextureSample* Expr : TextureSamples)
177   Объявляет — const FString TextureName = Expr->GetReferencedTexture() != nullptr ? Expr->GetReferencedTexture()->GetName() : Expr->GetName();
178   Если (RowData->Name == TextureName)
180     Записывает в SelectedObject значение CastChecked<UObject>(Expr)
184 Если (SelectedObject)
186   Вызывает MaterialDetailsView->SetObject(SelectedObject, true)
```

<a id="sym-1059633"></a>

## FSharedSamplerDataRowData::FSharedSamplerDataRowData

Source/Editor/MaterialEditor/Private/SMaterialExpressionsOverviewWidget.h, строка 20 · function

```
FSharedSamplerDataRowData::FSharedSamplerDataRowData(FString InName,int32 InCount,bool bInIsDuplicate=false)
```

AST · строки 20–20

```
20 Инициализирует — : Name(InName), Count(InCount), bIsDuplicate(bInIsDuplicate)
20 Пустое тело функции.
```

<a id="sym-1059634"></a>

## SMaterialExpressionsOverviewPanel::SLATE_BEGIN_ARGS

Source/Editor/MaterialEditor/Private/SMaterialExpressionsOverviewWidget.h, строка 31 · function

```
SMaterialExpressionsOverviewPanel::SLATE_BEGIN_ARGS(SMaterialExpressionsOverviewPanel)
```

AST · строки 31–35

```
32 Инициализирует — : _InMaterialEditorInstance(nullptr) , _InGenerator() , _InMaterialDetailsView()
35 Пустое тело функции.
```

<a id="sym-1059635"></a>

## SMaterialExpressionsOverviewPanel::SLATE_ARGUMENT

Source/Editor/MaterialEditor/Private/SMaterialExpressionsOverviewWidget.h, строка 37 · prototype

```
SMaterialExpressionsOverviewPanel::SLATE_ARGUMENT(UMaterialEditorPreviewParameters *,InMaterialEditorInstance)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1059636"></a>

## SMaterialExpressionsOverviewPanel::SetEditorInstance

Source/Editor/MaterialEditor/Private/SMaterialExpressionsOverviewWidget.h, строка 45 · prototype

```
void SMaterialExpressionsOverviewPanel::SetEditorInstance(UMaterialEditorPreviewParameters * InMaterialEditorInstance)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059628)

Комментарий исходника

```
Sets the Material Editor Preview Parameters to be displayed and refreshes the UI
```

<a id="sym-1059637"></a>

## SMaterialExpressionsOverviewPanel::SetMaterialDetailsView

Source/Editor/MaterialEditor/Private/SMaterialExpressionsOverviewWidget.h, строка 48 · function

```
void SMaterialExpressionsOverviewPanel::SetMaterialDetailsView(TSharedPtr<class IDetailsView> InDetailsView)
```

Выполняет присваивание MaterialDetailsView из InDetailsView. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 48–48

```
48 Записывает в MaterialDetailsView значение InDetailsView
```

<a id="sym-1059638"></a>

## SMaterialExpressionsOverviewPanel::Refresh

Source/Editor/MaterialEditor/Private/SMaterialExpressionsOverviewWidget.h, строка 51 · prototype

```
void SMaterialExpressionsOverviewPanel::Refresh()
```

[Разбор связанной реализации](symbols-1060.md#sym-1059629)

<a id="sym-1059639"></a>

## SMaterialExpressionsOverviewPanel::OnGenerateRowForList

Source/Editor/MaterialEditor/Private/SMaterialExpressionsOverviewWidget.h, строка 54 · prototype

```
TSharedRef<ITableRow> SMaterialExpressionsOverviewPanel::OnGenerateRowForList(TSharedPtr<FSharedSamplerDataRowData> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059631)

Комментарий исходника

```
Adds a new text box with the string to the list
```

<a id="sym-1059640"></a>

## SMaterialExpressionsOverviewPanel::OnMouseButtonClick

Source/Editor/MaterialEditor/Private/SMaterialExpressionsOverviewWidget.h, строка 57 · prototype

```
void SMaterialExpressionsOverviewPanel::OnMouseButtonClick(const TSharedPtr<FSharedSamplerDataRowData> RowData)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059632)

<a id="sym-1059641"></a>

## SMaterialLayersFunctionsInstanceTreeItem::GetBorderImage

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.cpp, строка 42 · function

```
const FSlateBrush * SMaterialLayersFunctionsInstanceTreeItem::GetBorderImage() const
```

AST · строки 42–45

```
44 Возвращает FAppStyle::Get().GetBrush("DetailsView.CategoryMiddle")
```

<a id="sym-1059642"></a>

## SMaterialLayersFunctionsInstanceTreeItem::GetOuterBackgroundColor

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.cpp, строка 47 · function

```
FSlateColor SMaterialLayersFunctionsInstanceTreeItem::GetOuterBackgroundColor(TSharedPtr<FSortedParamData> InParamData) const
```

AST · строки 47–70

```
49 Если (InParamData->StackDataType == EStackDataType::Stack)
51   Если (bIsBeingDragged)
53     Возвращает FAppStyle::Get().GetSlateColor("Colors.Recessed")
55   Иначе
55     Если (bIsHoveredDragTarget)
57       Возвращает FAppStyle::Get().GetSlateColor("Colors.Highlight")
59     Иначе
61       Возвращает FAppStyle::Get().GetSlateColor("Colors.Header")
64 Иначе
64   Если (IsHovered() || InParamData->StackDataType == EStackDataType::Group)
66     Возвращает FAppStyle::Get().GetSlateColor("Colors.Header")
69 Возвращает FAppStyle::Get().GetSlateColor("Colors.Panel")
```

<a id="sym-1059643"></a>

## SMaterialLayersFunctionsInstanceTreeItem::RefreshOnRowChange

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.cpp, строка 72 · function

```
void SMaterialLayersFunctionsInstanceTreeItem::RefreshOnRowChange(const FAssetData & AssetData,SMaterialLayersFunctionsInstanceTree * InTree)
```

AST · строки 72–85

```
74 Если (SMaterialLayersFunctionsInstanceWrapper* Wrapper = InTree->GetWrapper())
76   Если (Wrapper->OnLayerPropertyChanged.IsBound())
78     Вызывает Wrapper->OnLayerPropertyChanged.Execute()
80   Иначе
82     Вызывает InTree->CreateGroupsWidget()
```

<a id="sym-1059644"></a>

## SMaterialLayersFunctionsInstanceTreeItem::GetFilterState

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.cpp, строка 87 · function

```
bool SMaterialLayersFunctionsInstanceTreeItem::GetFilterState(SMaterialLayersFunctionsInstanceTree * InTree,TSharedPtr<FSortedParamData> InStackData) const
```

AST · строки 87–98

```
89 Если (InStackData->ParameterInfo.Association == EMaterialParameterAssociation::LayerParameter)
91   Возвращает InTree->FunctionInstance->EditorOnly.RestrictToLayerRelatives[InStackData->ParameterInfo.Index]
93 Если (InStackData->ParameterInfo.Association == EMaterialParameterAssociation::BlendParameter)
95   Возвращает InTree->FunctionInstance->EditorOnly.RestrictToBlendRelatives[InStackData->ParameterInfo.Index]
97 Возвращает false
```

<a id="sym-1059645"></a>

## SMaterialLayersFunctionsInstanceTreeItem::FilterClicked

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.cpp, строка 100 · function

```
void SMaterialLayersFunctionsInstanceTreeItem::FilterClicked(const ECheckBoxState NewCheckedState,SMaterialLayersFunctionsInstanceTree * InTree,TSharedPtr<FSortedParamData> InStackData)
```

AST · строки 100–110

```
102 Если (InStackData->ParameterInfo.Association == EMaterialParameterAssociation::LayerParameter)
104   Записывает в InTree->FunctionInstance->EditorOnly.RestrictToLayerRelatives[InStackData->ParameterInfo.Index] значение !InTree->FunctionInstance->EditorOnly.RestrictToLayerRelatives[InStackData->ParameterInfo.Index]
106 Если (InStackData->ParameterInfo.Association == EMaterialParameterAssociation::BlendParameter)
108   Записывает в InTree->FunctionInstance->EditorOnly.RestrictToBlendRelatives[InStackData->ParameterInfo.Index] значение !InTree->FunctionInstance->EditorOnly.RestrictToBlendRelatives[InStackData->ParameterInfo.Index]
```

<a id="sym-1059646"></a>

## SMaterialLayersFunctionsInstanceTreeItem::GetFilterChecked

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.cpp, строка 112 · function

```
ECheckBoxState SMaterialLayersFunctionsInstanceTreeItem::GetFilterChecked(SMaterialLayersFunctionsInstanceTree * InTree,TSharedPtr<FSortedParamData> InStackData) const
```

AST · строки 112–115

```
114 Возвращает GetFilterState(InTree, InStackData) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1059647"></a>

## SMaterialLayersFunctionsInstanceTreeItem::GetLayerName

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.cpp, строка 117 · function

```
FText SMaterialLayersFunctionsInstanceTreeItem::GetLayerName(SMaterialLayersFunctionsInstanceTree * InTree,int32 Counter) const
```

Возвращает результат InTree->FunctionInstance->GetLayerName с аргументами Counter. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 117–120

```
119 Возвращает InTree->FunctionInstance->GetLayerName(Counter)
```

<a id="sym-1059648"></a>

## SMaterialLayersFunctionsInstanceTreeItem::OnNameChanged

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.cpp, строка 122 · function

```
void SMaterialLayersFunctionsInstanceTreeItem::OnNameChanged(const FText & InText,ETextCommit::Type CommitInfo,SMaterialLayersFunctionsInstanceTree * InTree,int32 Counter)
```

AST · строки 122–130

```
124 Объявляет — const FScopedTransaction Transaction(LOCTEXT("RenamedSection", "Renamed layer and blend section"));
125 Вызывает InTree->FunctionInstanceHandle->NotifyPreChange()
126 Записывает в InTree->FunctionInstance->EditorOnly.LayerNames[Counter] значение InText
127 Вызывает InTree->FunctionInstance->UnlinkLayerFromParent(Counter)
128 Вызывает InTree->MaterialEditorInstance->CopyToSourceInstance(true)
129 Вызывает InTree->FunctionInstanceHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
```

<a id="sym-1059649"></a>

## SMaterialLayersFunctionsInstanceTreeItem::OnLayerDrop

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.cpp, строка 132 · function

```
FReply SMaterialLayersFunctionsInstanceTreeItem::OnLayerDrop(const FDragDropEvent & DragDropEvent)
```

AST · строки 132–195

```
134 Если (!bIsHoveredDragTarget)
136   Возвращает FReply::Unhandled()
138 Объявляет — FScopedTransaction Transaction(NSLOCTEXT("UnrealEd", "MoveLayer", "Move Layer"));
139 Вызывает Tree->FunctionInstanceHandle->NotifyPreChange()
140 Записывает в bIsHoveredDragTarget значение false
141 Объявляет — TSharedPtr<FLayerDragDropOp> ArrayDropOp = DragDropEvent.GetOperationAs< FLayerDragDropOp >();
142 Объявляет — TSharedPtr<SMaterialLayersFunctionsInstanceTreeItem> LayerPtr = nullptr;
143 Если (ArrayDropOp.IsValid() && ArrayDropOp->OwningStack.IsValid())
145   Записывает в LayerPtr значение StaticCastWeakPtr<SMaterialLayersFunctionsInstanceTreeItem>(ArrayDropOp->OwningStack).Pin()
147 Если (!LayerPtr.IsValid())
149   Возвращает FReply::Unhandled()
152 Записывает в LayerPtr->bIsBeingDragged значение false
153 Объявляет — TSharedPtr<FSortedParamData> SwappingPropertyData = LayerPtr->StackParameterData;
154 Объявляет — TSharedPtr<FSortedParamData> SwappablePropertyData = StackParameterData;
155 Если (SwappingPropertyData.IsValid() && SwappablePropertyData.IsValid())
157   Если (SwappingPropertyData != SwappablePropertyData)
159     Объявляет — int32 OriginalIndex = SwappingPropertyData->ParameterInfo.Index;
160     Если (SwappingPropertyData->ParameterInfo.Association == EMaterialParameterAssociation::BlendParameter)
162       Операция — OriginalIndex++
165     Объявляет — int32 NewIndex = SwappablePropertyData->ParameterInfo.Index;
166     Если (SwappablePropertyData->ParameterInfo.Association == EMaterialParameterAssociation::BlendParameter)
168       Операция — NewIndex++
171     Если (OriginalIndex != NewIndex)
173       Вызывает Tree->MaterialEditorInstance->SourceInstance->SwapLayerParameterIndices(OriginalIndex, NewIndex)
176       Объявляет — const bool bOriginalSwappableExpansion = IsItemExpanded();
177       Объявляет — const bool bOriginalSwappingExpansion = LayerPtr->IsItemExpanded();
179       Объявляет — TArray<void*> StructPtrs;
180       Вызывает Tree->FunctionInstanceHandle->AccessRawData(StructPtrs)
181       Объявляет — FMaterialLayersFunctions* MaterialLayersFunctions = static_cast<FMaterialLayersFunctions*>(StructPtrs[0]);
182       Вызывает MaterialLayersFunctions->MoveBlendedLayer(OriginalIndex, NewIndex)
184       Вызывает Tree->OnExpansionChanged(SwappablePropertyData, bOriginalSwappingExpansion)
185       Вызывает Tree->OnExpansionChanged(SwappingPropertyData, bOriginalSwappableExpansion)
186       Вызывает Tree->FunctionInstanceHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
187       Вызывает Tree->CreateGroupsWidget()
188       Вызывает Tree->RequestTreeRefresh()
189       Вызывает Tree->SetParentsExpansionState()
194 Возвращает FReply::Handled()
```

<a id="sym-1059650"></a>

## SMaterialLayersFunctionsInstanceTree::IsOverriddenExpression

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.cpp, строка 198 · function

```
bool SMaterialLayersFunctionsInstanceTree::IsOverriddenExpression(class UDEditorParameterValue * Parameter,int32 InIndex)
```

AST · строки 198–201

```
200 Возвращает FMaterialPropertyHelpers::IsOverriddenExpression(Parameter) && FunctionInstance->EditorOnly.LayerStates[InIndex]
```

<a id="sym-1059651"></a>

## SMaterialLayersFunctionsInstanceTree::IsOverriddenExpression

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.cpp, строка 203 · function

```
bool SMaterialLayersFunctionsInstanceTree::IsOverriddenExpression(TObjectPtr<UDEditorParameterValue> Parameter,int32 InIndex)
```

AST · строки 203–206

```
205 Возвращает IsOverriddenExpression(Parameter.Get(), InIndex)
```

<a id="sym-1059652"></a>

## SMaterialLayersFunctionsInstanceTree::GetShowHiddenDelegate

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.cpp, строка 208 · function

```
FGetShowHiddenParameters SMaterialLayersFunctionsInstanceTree::GetShowHiddenDelegate() const
```

AST · строки 208–211

```
210 Возвращает ShowHiddenDelegate
```

<a id="sym-1059653"></a>

## SMaterialLayersFunctionsInstanceTreeItem::OnOverrideParameter

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.cpp, строка 213 · function

```
void SMaterialLayersFunctionsInstanceTreeItem::OnOverrideParameter(bool NewValue,class UDEditorParameterValue * Parameter)
```

Передаёт управление FMaterialPropertyHelpers::OnOverrideParameter с аргументами NewValue, Parameter, MaterialEditorInstance. Сам вызов записан как отдельная инструкция.

AST · строки 213–216

```
215 Вызывает FMaterialPropertyHelpers::OnOverrideParameter(NewValue, Parameter, MaterialEditorInstance)
```

<a id="sym-1059654"></a>

## SMaterialLayersFunctionsInstanceTreeItem::OnOverrideParameter

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.cpp, строка 218 · function

```
void SMaterialLayersFunctionsInstanceTreeItem::OnOverrideParameter(bool NewValue,TObjectPtr<UDEditorParameterValue> Parameter)
```

AST · строки 218–221

```
220 Вызывает OnOverrideParameter(NewValue, Parameter.Get())
```

<a id="sym-1059655"></a>

## SMaterialLayersFunctionsInstanceTreeItem::Construct

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.cpp, строка 223 · function

```
void SMaterialLayersFunctionsInstanceTreeItem::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView)
```

AST · строки 223–784

```
225 Записывает в StackParameterData значение InArgs._StackParameterData
226 Записывает в MaterialEditorInstance значение InArgs._MaterialEditorInstance
227 Записывает в Tree значение InArgs._InTree
229 Объявляет — TSharedRef<SWidget> LeftSideWidget = SNullWidget::NullWidget;
230 Объявляет — TSharedRef<SWidget> RightSideWidget = SNullWidget::NullWidget;
231 Объявляет — TSharedRef<SWidget> ResetWidget = SNullWidget::NullWidget;
232 Объявляет — FText NameOverride;
233 Объявляет — TSharedRef<SVerticalBox> WrapperWidget = SNew(SVerticalBox);
234 Объявляет — EHorizontalAlignment ValueAlignment = HAlign_Left;
235 Объявляет — FMargin RightSidePadding;
238 Если (StackParameterData->StackDataType == EStackDataType::Stack)
240   Операция — WrapperWidget->AddSlot() .Padding(0.0f) .AutoHeight() [ SNullWidget::NullWidget ]
246   Ветка препроцессора — #if WITH_EDITOR
247     Записывает в NameOverride значение Tree->FunctionInstance->GetLayerName(StackParameterData->ParameterInfo.Index)
249   Объявляет — TSharedRef<SHorizontalBox> HeaderRowWidget = SNew(SHorizontalBox);
251   Если (StackParameterData->ParameterInfo.Index != 0)
253     Объявляет — TAttribute<bool>::FGetter IsEnabledGetter = TAttribute<bool>::FGetter::CreateSP(Tree, &SMaterialLayersFunctionsInstanceTree::IsLayerVisible, StackParameterData->ParameterInfo.Index);
254     Объявляет — TAttribute<bool> IsEnabledAttribute = TAttribute<bool>::Create(IsEnabledGetter);
256     Объявляет — FOnClicked VisibilityClickedDelegate = FOnClicked::CreateSP(Tree, &SMaterialLayersFunctionsInstanceTree::ToggleLayerVisibility, StackParameterData->ParameterInfo.Index);
258     Операция — HeaderRowWidget->AddSlot() .AutoWidth() .VAlign(VAlign_Center) [ PropertyCustomizationHelpers::MakeVisibilityButton(VisibilityClickedDelegate, FText(), IsEnabledAttribute) ]
265   Объявляет — const float ThumbnailSize = 24.0f;
266   Объявляет — TArray<TSharedPtr<FSortedParamData>> AssetChildren = StackParameterData->Children;
267   Если (AssetChildren.Num() > 0)
269     Операция — HeaderRowWidget->AddSlot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding(0.0f) .AutoWidth() [ SNullWidget::NullWidget ]
278   Перебор — for (TSharedPtr<FSortedParamData> AssetChild : AssetChildren)
280     Объявляет — TSharedPtr<SBox> ThumbnailBox;
281     Объявляет — UObject* AssetObject = nullptr;
282     Вызывает AssetChild->ParameterHandle->GetValue(AssetObject)
283     Объявляет — int32 PreviewIndex = INDEX_NONE;
284     Объявляет — int32 ThumbnailIndex = INDEX_NONE;
285     Объявляет — EMaterialParameterAssociation PreviewAssociation = EMaterialParameterAssociation::GlobalParameter;
286     Если (AssetObject)
288       Если (Cast<UMaterialFunctionInterface>(AssetObject)->GetMaterialFunctionUsage() == EMaterialFunctionUsage::MaterialLayer)
290         Записывает в PreviewIndex значение StackParameterData->ParameterInfo.Index
291         Записывает в PreviewAssociation значение EMaterialParameterAssociation::LayerParameter
292         Вызывает Tree->UpdateThumbnailMaterial(PreviewAssociation, PreviewIndex)
293         Записывает в ThumbnailIndex значение PreviewIndex
295       Если (Cast<UMaterialFunctionInterface>(AssetObject)->GetMaterialFunctionUsage() == EMaterialFunctionUsage::MaterialLayerBlend)
297         Записывает в PreviewIndex значение StackParameterData->ParameterInfo.Index
298         Записывает в PreviewAssociation значение EMaterialParameterAssociation::BlendParameter
299         Вызывает Tree->UpdateThumbnailMaterial(PreviewAssociation, PreviewIndex, true)
300         Записывает в ThumbnailIndex значение PreviewIndex - 1
303     Операция — HeaderRowWidget->AddSlot() .AutoWidth() .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding(4.0f) .MaxWidth(ThumbnailSize) [ SAssignNew(ThumbnailBox, SBox) [ Tree->CreateThumbnailWidget(PreviewAssociation, ThumbnailIndex, ThumbnailSize) ] ]
315     Вызывает ThumbnailBox->SetMaxDesiredHeight(ThumbnailSize)
316     Вызывает ThumbnailBox->SetMinDesiredHeight(ThumbnailSize)
317     Вызывает ThumbnailBox->SetMinDesiredWidth(ThumbnailSize)
318     Вызывает ThumbnailBox->SetMaxDesiredWidth(ThumbnailSize)
323   Если (StackParameterData->ParameterInfo.Index != 0)
325     Операция — HeaderRowWidget->AddSlot() .VAlign(VAlign_Center) .AutoWidth() .Padding(5.0f) [ SNew(SEditableTextBox) .Text(TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateSP(this, &SMaterialLayersFunctionsInstanceTreeItem::GetLayerName, InArgs._InTree, StackParameterData->ParameterInfo.Index))) .OnTextCommitted(FOnTextCommitted::CreateSP(this, &SMaterialLayersFunctionsInstanceTreeItem::OnNameChanged, InArgs._InTree, StackParameterData->ParameterInfo.Index)) ]
335   Иначе
337     Операция — HeaderRowWidget->AddSlot() .VAlign(VAlign_Center) .AutoWidth() .Padding(5.0f) [ SNew(STextBlock) .Text(NameOverride) ]
348   Операция — HeaderRowWidget->AddSlot() .FillWidth(1.0f) .VAlign(VAlign_Center) [ SNullWidget::NullWidget ]
354   Операция — HeaderRowWidget->AddSlot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0.0f, 0.0f, 0.0f, 0.0f) [ SNew(SButton) .Text(LOCTEXT("Unlink", "Unlink")) .HAlign(HAlign_Center) .OnClicked(Tree, &SMaterialLayersFunctionsInstanceTree::UnlinkLayer, StackParameterData->ParameterInfo.Index) .ToolTipText(LOCTEXT("UnlinkLayer", "Whether or not to unlink this layer/blend combination from the parent.")) .Visibility(Tree, &SMaterialLayersFunctionsInstanceTree::GetUnlinkLayerVisibility, StackParameterData->ParameterInfo.Index) ]
368   Если (StackParameterData->ParameterInfo.Index != 0)
370     Операция — HeaderRowWidget->AddSlot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0.0f, 0.0f, 5.0f, 0.0f) [ PropertyCustomizationHelpers::MakeClearButton(FSimpleDelegate::CreateSP(InArgs._InTree, &SMaterialLayersFunctionsInstanceTree::RemoveLayer, StackParameterData->ParameterInfo.Index)) ]
378   Записывает в LeftSideWidget значение HeaderRowWidget
383 Если (StackParameterData->StackDataType == EStackDataType::Group)
385   Записывает в NameOverride значение FText::FromName(StackParameterData->Group.GroupName)
386   Записывает в LeftSideWidget значение SNew(STextBlock) .Text(NameOverride) .Font(FAppStyle::Get().GetFontStyle("PropertyWindow.BoldFont")) .TextStyle(FAppStyle::Get(), "DetailsView.CategoryTextStyle") .TransformPolicy(ETextTransformPolicy::ToUpper)
391   Объявляет — const int32 LayerStateIndex = StackParameterData->ParameterInfo.Association == EMaterialParameterAssociation::BlendParameter ? StackParameterData->ParameterInfo.Index + 1 : StackParameterData->ParameterInfo.Index;
392   Вызывает LeftSideWidget->SetEnabled(InArgs._InTree->FunctionInstance->EditorOnly.LayerStates[LayerStateIndex])
393   Вызывает RightSideWidget->SetEnabled(InArgs._InTree->FunctionInstance->EditorOnly.LayerStates[LayerStateIndex])
398 Если (StackParameterData->StackDataType == EStackDataType::Asset)
400   Записывает в ValueAlignment значение HAlign_Fill
401   Объявляет — FOnSetObject ObjectChanged = FOnSetObject::CreateSP(this, &SMaterialLayersFunctionsInstanceTreeItem::RefreshOnRowChange, Tree);
402   Вызывает StackParameterData->ParameterHandle->GetProperty()->SetMetaData(FName(TEXT("DisplayThumbnail")), TEXT("true"))
403   Объявляет — FIntPoint ThumbnailOverride;
404   Если (StackParameterData->ParameterInfo.Association == EMaterialParameterAssociation::LayerParameter)
406     Записывает в NameOverride значение FMaterialPropertyHelpers::LayerID
407     Записывает в ThumbnailOverride значение FIntPoint(64, 64)
409   Иначе
409     Если (StackParameterData->ParameterInfo.Association == EMaterialParameterAssociation::BlendParameter)
411       Записывает в NameOverride значение FMaterialPropertyHelpers::BlendID
412       Записывает в ThumbnailOverride значение FIntPoint(32, 32)
416   Объявляет — const int32 LayerStateIndex = StackParameterData->ParameterInfo.Association == EMaterialParameterAssociation::BlendParameter ? StackParameterData->ParameterInfo.Index + 1 : StackParameterData->ParameterInfo.Index;
418   Объявляет — TAttribute<bool> IsParamEnabled = TAttribute<bool>::Create(TAttribute<bool>::FGetter::CreateSP(Tree, &SMaterialLayersFunctionsInstanceTree::IsOverriddenExpression, StackParameterData->Parameter, LayerStateIndex));
419   Объявляет — TAttribute<bool> IsAssetResetVisible = TAttribute<bool>::Create(TAttribute<bool>::FGetter::CreateStatic(&FMaterialPropertyHelpers::ShouldLayerAssetShowResetToDefault, StackParameterData, MaterialEditorInstance->SourceInstance));
420   Объявляет — FSimpleDelegate ResetAssetHandler = FSimpleDelegate::CreateSP(Tree, &SMaterialLayersFunctionsInstanceTree::ResetAssetToDefault, StackParameterData);
421   Объявляет — FResetToDefaultOverride ResetAssetOverride = FResetToDefaultOverride::Create(IsAssetResetVisible, ResetAssetHandler);
423   Объявляет — IDetailTreeNode& Node = *StackParameterData->ParameterNode;
425   Записывает в ResetWidget значение SNew(SResetToDefaultPropertyEditor, Node.CreatePropertyHandle()) .IsEnabled(IsParamEnabled) .CustomResetToDefault(ResetAssetOverride)
429   Объявляет — FNodeWidgets NodeWidgets = Node.CreateNodeWidgets();
431   Записывает в LeftSideWidget значение StackParameterData->ParameterHandle->CreatePropertyNameWidget(NameOverride)
433   Вызывает StackParameterData->ParameterHandle->MarkResetToDefaultCustomized(false)
435   Объявляет — EMaterialParameterAssociation InAssociation = StackParameterData->ParameterInfo.Association;
437   Объявляет — FOnShouldFilterAsset AssetFilter = FOnShouldFilterAsset::CreateStatic(&FMaterialPropertyHelpers::FilterLayerAssets, Tree->FunctionInstance, InAssociation, StackParameterData->ParameterInfo.Index);
439   Объявляет — FOnSetObject AssetChanged = FOnSetObject::CreateSP(Tree, &SMaterialLayersFunctionsInstanceTree::RefreshOnAssetChange, StackParameterData->ParameterInfo.Index, InAssociation);
441   Объявляет — FOnClicked OnChildButtonClicked;
442   Объявляет — FOnClicked OnSiblingButtonClicked;
443   Объявляет — UMaterialFunctionInterface* LocalFunction = nullptr;
444   Объявляет — TSharedPtr<SBox> ThumbnailBox;
446   Если (StackParameterData->ParameterInfo.Association == EMaterialParameterAssociation::LayerParameter)
448     Записывает в LocalFunction значение Tree->FunctionInstance->Layers[StackParameterData->ParameterInfo.Index]
450   Иначе
450     Если (StackParameterData->ParameterInfo.Association == EMaterialParameterAssociation::BlendParameter)
452       Записывает в LocalFunction значение Tree->FunctionInstance->Blends[StackParameterData->ParameterInfo.Index]
455   Записывает в OnChildButtonClicked значение FOnClicked::CreateStatic(&FMaterialPropertyHelpers::OnClickedSaveNewLayerInstance, ImplicitConv<UMaterialFunctionInterface*>(LocalFunction), StackParameterData)
458   Объявляет — TSharedPtr<SHorizontalBox> SaveInstanceBox;
460   Записывает в RightSideWidget значение SNew(SVerticalBox) +SVerticalBox::Slot() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding(4.0f) .MaxWidth(ThumbnailOverride.X) [ SAssignNew(ThumbnailBox, SBox) [ Tree->CreateThumbnailWidget(StackParameterData->ParameterInfo.Association, StackParameterData->ParameterInfo.Index, ThumbnailOverride.X) ] ] + SHorizontalBox::Slot() .FillWidth(1.0) [ SNew(SObjectPropertyEntryBox) .AllowedClass(UMaterialFunctionInterface::StaticClass()) .ObjectPath(this, &SMaterialLayersFunctionsInstanceTreeItem::GetInstancePath, Tree) .OnShouldFilterAsset(AssetFilter) .OnObjectChanged(AssetChanged) .DisplayCompactSize(true) .NewAssetFactories(FMaterialPropertyHelpers::GetAssetFactories(InAssociation)) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(0.0f, 0.0f, 2.0f, 0.0f)) [ SNew(SCheckBox) .Type(ESlateCheckBoxType::ToggleButton) .Style(&FAppStyle::Get().GetWidgetStyle<FCheckBoxStyle>("ToggleButtonCheckboxAlt")) .OnCheckStateChanged(this, &SMaterialLayersFunctionsInstanceTreeItem::FilterClicked, InArgs._InTree, StackParameterData) .IsChecked(this, &SMaterialLayersFunctionsInstanceTreeItem::GetFilterChecked, InArgs._InTree, StackParameterData) .ToolTipText(LOCTEXT("FilterLayerAssets", "Filter asset picker to only show related layers or blends. \nStaying within the inheritance hierarchy can improve instruction count.")) .Padding(2.0f) .Content() [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Filter")) ] ] ] + SVerticalBox::Slot() .AutoHeight() [ SAssignNew(SaveInstanceBox, SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .FillWidth(1.0) [ SNullWidget::NullWidget ] ]
518   Вызывает ThumbnailBox->SetMaxDesiredHeight(ThumbnailOverride.Y)
519   Вызывает ThumbnailBox->SetMinDesiredHeight(ThumbnailOverride.Y)
520   Вызывает ThumbnailBox->SetMinDesiredWidth(ThumbnailOverride.X)
521   Вызывает ThumbnailBox->SetMaxDesiredWidth(ThumbnailOverride.X)
523   Операция — SaveInstanceBox->AddSlot() .AutoWidth() .Padding(2.0f) [ SNew(SButton) .Text(LOCTEXT("SaveChild", "Save Child")) .HAlign(HAlign_Center) .OnClicked(OnChildButtonClicked) .ToolTipText(LOCTEXT("SaveToChildInstance", "Save To Child Instance")) ]
534   Вызывает LeftSideWidget->SetEnabled(InArgs._InTree->FunctionInstance->EditorOnly.LayerStates[LayerStateIndex])
539 Если (StackParameterData->StackDataType == EStackDataType::Property)
541   Объявляет — const int32 LayerStateIndex = StackParameterData->ParameterInfo.Association == EMaterialParameterAssociation::BlendParameter ? StackParameterData->ParameterInfo.Index + 1 : StackParameterData->ParameterInfo.Index;
542   Вызывает WrapperWidget->SetVisibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateStatic(&FMaterialPropertyHelpers::ShouldShowExpression, StackParameterData->Parameter, MaterialEditorInstance, Tree->GetShowHiddenDelegate())))
545   Объявляет — FMaterialParameterPropertyRowOverrides PropertyRowOverrides;
546   Записывает в PropertyRowOverrides.EditConditionValue значение TAttribute<bool>::Create(TAttribute<bool>::FGetter::CreateSP(Tree, &SMaterialLayersFunctionsInstanceTree::IsOverriddenExpression, StackParameterData->Parameter, LayerStateIndex))
547   Записывает в PropertyRowOverrides.OnEditConditionValueChanged значение FOnBooleanValueChanged::CreateSP(this, &SMaterialLayersFunctionsInstanceTreeItem::OnOverrideParameter, StackParameterData->Parameter)
548   Записывает в PropertyRowOverrides.Visibility значение TAttribute<EVisibility>(EVisibility::Visible)
550   Объявляет — IDetailTreeNode& Node = *StackParameterData->ParameterNode;
551   Объявляет — TSharedPtr<IPropertyHandle> PropertyHandle = Node.CreatePropertyHandle();
552   Объявляет — TSharedPtr<IDetailPropertyRow> GeneratedRow = StaticCastSharedPtr<IDetailPropertyRow>(Node.GetRow());
553   Объявляет — IDetailPropertyRow& Row = *GeneratedRow.Get();
555   Вызывает FMaterialPropertyHelpers::ConfigurePropertyRowForParameter(Row, StackParameterData->Parameter, PropertyHandle, MaterialEditorInstance, PropertyRowOverrides)
556   Вызывает FMaterialPropertyHelpers::SetPropertyRowParameterWidget(Row, StackParameterData->Parameter, PropertyHandle, MaterialEditorInstance)
558   Объявляет — FNodeWidgets NodeWidgets = Node.CreateNodeWidgets();
559   Записывает в LeftSideWidget значение SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(6.0f, 0.0f, 6.0f, 0.0f) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .AutoWidth() [ NodeWidgets.EditConditionWidget.ToSharedRef() ] + SHorizontalBox::Slot() [ NodeWidgets.NameWidget.ToSharedRef() ]
572   Записывает в RightSideWidget значение NodeWidgets.ValueWidget.ToSharedRef()
574   Записывает в ResetWidget значение SNew(SResetToDefaultPropertyEditor, PropertyHandle) .IsEnabled(PropertyRowOverrides.EditConditionValue) .CustomResetToDefault(FMaterialPropertyHelpers::CreateResetToDefaultOverride(StackParameterData->Parameter, MaterialEditorInstance, PropertyHandle))
578   Вызывает PropertyHandle->SetOnPropertyValueChanged(FSimpleDelegate::CreateSP(Tree, &SMaterialLayersFunctionsInstanceTree::UpdateThumbnailMaterial, StackParameterData->ParameterInfo.Association, StackParameterData->ParameterInfo.Index, false))
579   Вызывает PropertyHandle->SetOnChildPropertyValueChanged(FSimpleDelegate::CreateSP(Tree, &SMaterialLayersFunctionsInstanceTree::UpdateThumbnailMaterial, StackParameterData->ParameterInfo.Association, StackParameterData->ParameterInfo.Index, false))
581   Вызывает LeftSideWidget->SetEnabled(InArgs._InTree->FunctionInstance->EditorOnly.LayerStates[LayerStateIndex])
583   Записывает в RightSidePadding значение FMargin(12.0f, 0.0f, 2.0f, 0.0f)
588 Если (StackParameterData->StackDataType == EStackDataType::PropertyChild)
590   Объявляет — FNodeWidgets NodeWidgets = StackParameterData->ParameterNode->CreateNodeWidgets();
591   Записывает в LeftSideWidget значение NodeWidgets.NameWidget.ToSharedRef()
592   Записывает в RightSideWidget значение NodeWidgets.ValueWidget.ToSharedRef()
594   Объявляет — const int32 LayerStateIndex = StackParameterData->ParameterInfo.Association == EMaterialParameterAssociation::BlendParameter ? StackParameterData->ParameterInfo.Index + 1 : StackParameterData->ParameterInfo.Index;
595   Вызывает LeftSideWidget->SetEnabled(InArgs._InTree->FunctionInstance->EditorOnly.LayerStates[LayerStateIndex])
597   Объявляет — TAttribute<bool> EnabledAttribute = TAttribute<bool>::Create([this, LayerStateIndex]() -> bool { return FMaterialPropertyHelpers::IsOverriddenExpression(StackParameterData->Parameter) && Tree->FunctionInstance->EditorOnly.LayerStates[LayerStateIndex]; });
601   Вызывает RightSideWidget->SetEnabled(EnabledAttribute)
603   Записывает в RightSidePadding значение FMargin(12.0f, 0.0f, 2.0f, 0.0f)
608 Если (StackParameterData->StackDataType == EStackDataType::Stack)
610   Объявляет — TSharedPtr<SHorizontalBox> FinalStack;
611   Операция — WrapperWidget->AddSlot() .AutoHeight() [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("DetailsView.GridLine")) .Padding(FMargin(0, 0, 0, 1)) [ SNew(SBorder) .BorderImage(this, &SMaterialLayersFunctionsInstanceTreeItem::GetBorderImage) .BorderBackgroundColor(this, &SMaterialLayersFunctionsInstanceTreeItem::GetOuterBackgroundColor, StackParameterData) .Padding(0.0f) [ SAssignNew(FinalStack, SHorizontalBox) ] ] ]
627   Если (StackParameterData->ParameterInfo.Index != 0)
629     Операция — FinalStack->AddSlot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding(2.5f, 0) .AutoWidth() [ FMaterialPropertyHelpers::MakeStackReorderHandle(SharedThis(this)) ]
638   Операция — FinalStack->AddSlot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(2.0f)) [ SNew(SExpanderArrow, SharedThis(this)) ]
645   Операция — FinalStack->AddSlot() .Padding(FMargin(2.0f)) .VAlign(VAlign_Center) [ LeftSideWidget ]
652 Иначе
652   Если (StackParameterData->StackDataType == EStackDataType::Group)
654     Операция — WrapperWidget->AddSlot() .AutoHeight() [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("DetailsView.GridLine")) .Padding(FMargin(0, 0, 0, 1)) [ SNew(SBorder) .Padding(0.0f) .BorderImage(this, &SMaterialLayersFunctionsInstanceTreeItem::GetBorderImage) .BorderBackgroundColor(this, &SMaterialLayersFunctionsInstanceTreeItem::GetOuterBackgroundColor, StackParameterData) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(3.0f)) [ SNew(SExpanderArrow, SharedThis(this)) ] + SHorizontalBox::Slot() .Padding(FMargin(2.0f)) .VAlign(VAlign_Center) [ LeftSideWidget ] ] ] ]
684   Иначе
686     Если (ResetWidget == SNullWidget::NullWidget)
688       Объявляет — const FSlateBrush* DiffersFromDefaultBrush = FAppStyle::GetBrush("PropertyWindow.DiffersFromDefault");
689       Записывает в ResetWidget значение SNew(SSpacer) .Size(DiffersFromDefaultBrush != nullptr ? DiffersFromDefaultBrush->ImageSize : FVector2D(8.0f, 8.0f))
693     Операция — WrapperWidget->AddSlot() .AutoHeight() [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("DetailsView.GridLine")) .Padding(FMargin(0, 0, 0, 1)) [ SNew(SBorder) .Padding(0.0f) .BorderImage(this, &SMaterialLayersFunctionsInstanceTreeItem::GetBorderImage) .BorderBackgroundColor(this, &SMaterialLayersFunctionsInstanceTreeItem::GetOuterBackgroundColor, StackParameterData) [ SNew(SBox) .MinDesiredHeight(26.0f) // Match PropertyEditorConstants::PropertyRowHeight [ SNew(SSplitter) .Style(FAppStyle::Get(), "DetailsView.Splitter") .PhysicalSplitterHandleSize(1.0f) .HitDetectionSplitterHandleSize(5.0f) .HighlightedHandleIndex(Tree->ColumnSizeData.GetHoveredSplitterIndex()) + SSplitter::Slot() .Value(Tree->ColumnSizeData.GetNameColumnWidth()) .OnSlotResized(Tree->ColumnSizeData.GetOnNameColumnResized()) .Value(0.25f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(3.0f)) [ SNew(SExpanderArrow, SharedThis(this)) ] + SHorizontalBox::Slot() .Padding(FMargin(2.0f)) .VAlign(VAlign_Center) [ LeftSideWidget ] ] + SSplitter::Slot() .Value(Tree->ColumnSizeData.GetValueColumnWidth()) .OnSlotResized(Tree->ColumnSizeData.GetOnValueColumnResized()) [ SNew(SHorizontalBox) .Clipping(EWidgetClipping::OnDemand) + SHorizontalBox::Slot() .HAlign(ValueAlignment) .VAlign(VAlign_Center) .Padding(RightSidePadding) [ RightSideWidget ] ] + SSplitter::Slot() .SizeRule(SSplitter::ESizeRule::SizeToContent) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Center) .Padding(5.0f) [ ResetWidget ] ] ] ] ] ]
766 Операция — this->ChildSlot [ WrapperWidget ]
771 Объявляет — FOnTableRowDragEnter LayerDragDelegate = FOnTableRowDragEnter::CreateSP(this, &SMaterialLayersFunctionsInstanceTreeItem::OnLayerDragEnter);
772 Объявляет — FOnTableRowDragLeave LayerDragLeaveDelegate = FOnTableRowDragLeave::CreateSP(this, &SMaterialLayersFunctionsInstanceTreeItem::OnLayerDragLeave);
773 Объявляет — FOnTableRowDrop LayerDropDelegate = FOnTableRowDrop::CreateSP(this, &SMaterialLayersFunctionsInstanceTreeItem::OnLayerDrop);
775 Вызывает STableRow< TSharedPtr<FSortedParamData> >::ConstructInternal( STableRow::FArguments() .Style(FAppStyle::Get(), "DetailsView.TreeView.TableRow") .ShowSelection(false) .OnDragEnter(LayerDragDelegate) .OnDragLeave(LayerDragLeaveDelegate) .OnDrop(LayerDropDelegate), InOwnerTableView )
```

<a id="sym-1059656"></a>

## SMaterialLayersFunctionsInstanceTreeItem::Construct::__anoneaefaa760102

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.cpp, строка 598 · function

```
bool SMaterialLayersFunctionsInstanceTreeItem::Construct::__anoneaefaa760102()
```

Лямбда AST · строки 598–600

```
597 Захват лямбды — [this, LayerStateIndex]
599 Возвращает FMaterialPropertyHelpers::IsOverriddenExpression(StackParameterData->Parameter) && Tree->FunctionInstance->EditorOnly.LayerStates[LayerStateIndex]
```

<a id="sym-1059657"></a>

## SMaterialLayersFunctionsInstanceTreeItem::GetInstancePath

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.cpp, строка 786 · function

```
FString SMaterialLayersFunctionsInstanceTreeItem::GetInstancePath(SMaterialLayersFunctionsInstanceTree * InTree) const
```

AST · строки 786–798

```
788 Объявляет — FString InstancePath;
789 Если (StackParameterData->ParameterInfo.Association == EMaterialParameterAssociation::BlendParameter && InTree->FunctionInstance->Blends.IsValidIndex(StackParameterData->ParameterInfo.Index))
791   Записывает в InstancePath значение InTree->FunctionInstance->Blends[StackParameterData->ParameterInfo.Index]->GetPathName()
793 Иначе
793   Если (StackParameterData->ParameterInfo.Association == EMaterialParameterAssociation::LayerParameter && InTree->FunctionInstance->Layers.IsValidIndex(StackParameterData->ParameterInfo.Index))
795     Записывает в InstancePath значение InTree->FunctionInstance->Layers[StackParameterData->ParameterInfo.Index]->GetPathName()
797 Возвращает InstancePath
```

<a id="sym-1059658"></a>

## SMaterialLayersFunctionsInstanceTree::Construct

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.cpp, строка 800 · function

```
void SMaterialLayersFunctionsInstanceTree::Construct(const FArguments & InArgs)
```

AST · строки 800–843

```
802 Вызывает ColumnSizeData.SetValueColumnWidth(0.5f)
804 Записывает в MaterialEditorInstance значение InArgs._InMaterialEditorInstance
805 Записывает в Wrapper значение InArgs._InWrapper
806 Записывает в ShowHiddenDelegate значение InArgs._InShowHiddenDelegate
807 Записывает в NotifyHook значение InArgs._InNotifyHook
808 Вызывает CreateGroupsWidget()
810 Ветка препроцессора — #if WITH_EDITOR
812   Если (FunctionInstance)
814     Если (FunctionInstance->Layers.Num() != FunctionInstance->EditorOnly.RestrictToLayerRelatives.Num())
816       Объявляет — int32 OriginalSize = FunctionInstance->EditorOnly.RestrictToLayerRelatives.Num();
817       Цикл — for (int32 LayerIt = 0; LayerIt < FunctionInstance->Layers.Num() - OriginalSize; LayerIt++)
819         Вызывает FunctionInstance->EditorOnly.RestrictToLayerRelatives.Add(false)
822     Если (FunctionInstance->Blends.Num() != FunctionInstance->EditorOnly.RestrictToBlendRelatives.Num())
824       Объявляет — int32 OriginalSize = FunctionInstance->EditorOnly.RestrictToBlendRelatives.Num();
825       Цикл — for (int32 BlendIt = 0; BlendIt < FunctionInstance->Blends.Num() - OriginalSize; BlendIt++)
827         Вызывает FunctionInstance->EditorOnly.RestrictToBlendRelatives.Add(false)
833 Вызывает STreeView<TSharedPtr<FSortedParamData>>::Construct( STreeView::FArguments() .TreeItemsSource(&LayerProperties) .SelectionMode(ESelectionMode::None) .OnGenerateRow(this, &SMaterialLayersFunctionsInstanceTree::OnGenerateRowMaterialLayersFunctionsTreeView) .OnGetChildren(this, &SMaterialLayersFunctionsInstanceTree::OnGetChildrenMaterialLayersFunctionsTreeView) .OnExpansionChanged(this, &SMaterialLayersFunctionsInstanceTree::OnExpansionChanged) )
842 Вызывает SetParentsExpansionState()
```

<a id="sym-1059659"></a>

## SMaterialLayersFunctionsInstanceTree::OnGenerateRowMaterialLayersFunctionsTreeView

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.cpp, строка 845 · function

```
TSharedRef<ITableRow> SMaterialLayersFunctionsInstanceTree::OnGenerateRowMaterialLayersFunctionsTreeView(TSharedPtr<FSortedParamData> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 845–852

```
847 Объявляет — TSharedRef< SMaterialLayersFunctionsInstanceTreeItem > ReturnRow = SNew(SMaterialLayersFunctionsInstanceTreeItem, OwnerTable) .StackParameterData(Item) .MaterialEditorInstance(MaterialEditorInstance) .InTree(this);
851 Возвращает ReturnRow
```

<a id="sym-1059660"></a>

## SMaterialLayersFunctionsInstanceTree::OnGetChildrenMaterialLayersFunctionsTreeView

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.cpp, строка 854 · function

```
void SMaterialLayersFunctionsInstanceTree::OnGetChildrenMaterialLayersFunctionsTreeView(TSharedPtr<FSortedParamData> InParent,TArray<TSharedPtr<FSortedParamData>> & OutChildren)
```

Выполняет присваивание OutChildren из InParent->Children. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 854–857

```
856 Записывает в OutChildren значение InParent->Children
```

<a id="sym-1059661"></a>

## SMaterialLayersFunctionsInstanceTree::OnExpansionChanged

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.cpp, строка 860 · function

```
void SMaterialLayersFunctionsInstanceTree::OnExpansionChanged(TSharedPtr<FSortedParamData> Item,bool bIsExpanded)
```

AST · строки 860–880

```
862 Объявляет — bool* ExpansionValue = MaterialEditorInstance->SourceInstance->LayerParameterExpansion.Find(Item->NodeKey);
863 Если (ExpansionValue == nullptr)
865   Вызывает MaterialEditorInstance->SourceInstance->LayerParameterExpansion.Add(Item->NodeKey, bIsExpanded)
867 Иначе
867   Если (*ExpansionValue != bIsExpanded)
869     Вызывает MaterialEditorInstance->SourceInstance->LayerParameterExpansion.Emplace(Item->NodeKey, bIsExpanded)
872 Перебор — for (auto Child : Item->Children)
874   Объявляет — bool* ChildExpansionValue = MaterialEditorInstance->SourceInstance->LayerParameterExpansion.Find(Child->NodeKey);
875   Если (ChildExpansionValue != nullptr && *ChildExpansionValue == true)
877     Вызывает SetItemExpansion(Child, true)
```

<a id="sym-1059662"></a>

## SMaterialLayersFunctionsInstanceTree::SetParentsExpansionState

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.cpp, строка 882 · function

```
void SMaterialLayersFunctionsInstanceTree::SetParentsExpansionState()
```

AST · строки 882–895

```
884 Перебор — for (const auto& Pair : LayerProperties)
886   Если (Pair->Children.Num())
888     Объявляет — bool* bIsExpanded = MaterialEditorInstance->SourceInstance->LayerParameterExpansion.Find(Pair->NodeKey);
889     Если (bIsExpanded)
891       Вызывает SetItemExpansion(Pair, *bIsExpanded)
```

<a id="sym-1059663"></a>

## SMaterialLayersFunctionsInstanceTree::RefreshOnAssetChange

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.cpp, строка 897 · function

```
void SMaterialLayersFunctionsInstanceTree::RefreshOnAssetChange(const struct FAssetData & InAssetData,int32 Index,EMaterialParameterAssociation MaterialType)
```

AST · строки 897–905

```
899 Вызывает FMaterialPropertyHelpers::OnMaterialLayerAssetChanged(InAssetData, Index, MaterialType, FunctionInstanceHandle, FunctionInstance)
901 Вызывает MaterialEditorInstance->CleanParameterStack(Index, MaterialType)
902 Вызывает CreateGroupsWidget()
903 Вызывает MaterialEditorInstance->ResetOverrides(Index, MaterialType)
904 Вызывает RequestTreeRefresh()
```

<a id="sym-1059664"></a>

## SMaterialLayersFunctionsInstanceTree::ResetAssetToDefault

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.cpp, строка 907 · function

```
void SMaterialLayersFunctionsInstanceTree::ResetAssetToDefault(TSharedPtr<FSortedParamData> InData)
```

AST · строки 907–914

```
909 Вызывает FMaterialPropertyHelpers::ResetLayerAssetToDefault(InData->Parameter, InData->ParameterInfo.Association, InData->ParameterInfo.Index, MaterialEditorInstance)
910 Вызывает UpdateThumbnailMaterial(InData->ParameterInfo.Association, InData->ParameterInfo.Index, false)
911 Вызывает MaterialEditorInstance->RegenerateArrays()
912 Вызывает CreateGroupsWidget()
913 Вызывает RequestTreeRefresh()
```

<a id="sym-1059665"></a>

## SMaterialLayersFunctionsInstanceTree::AddLayer

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.cpp, строка 916 · function

```
void SMaterialLayersFunctionsInstanceTree::AddLayer()
```

AST · строки 916–925

```
918 Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddLayerAndBlend", "Add a new Layer and a Blend into it"));
919 Вызывает FunctionInstanceHandle->NotifyPreChange()
920 Вызывает FunctionInstance->AppendBlendedLayer()
921 Вызывает FunctionInstanceHandle->NotifyPostChange(EPropertyChangeType::ArrayAdd)
922 Вызывает MaterialEditorInstance->RegenerateArrays()
923 Вызывает CreateGroupsWidget()
924 Вызывает RequestTreeRefresh()
```

<a id="sym-1059666"></a>

## SMaterialLayersFunctionsInstanceTree::RemoveLayer

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.cpp, строка 927 · function

```
void SMaterialLayersFunctionsInstanceTree::RemoveLayer(int32 Index)
```

AST · строки 927–937

```
929 Объявляет — const FScopedTransaction Transaction(LOCTEXT("RemoveLayerAndBlend", "Remove a Layer and the attached Blend"));
930 Вызывает FunctionInstanceHandle->NotifyPreChange()
931 Вызывает FunctionInstance->RemoveBlendedLayerAt(Index)
932 Вызывает MaterialEditorInstance->SourceInstance->RemoveLayerParameterIndex(Index)
933 Вызывает FunctionInstanceHandle->NotifyPostChange(EPropertyChangeType::ArrayRemove)
934 Вызывает MaterialEditorInstance->RegenerateArrays()
935 Вызывает CreateGroupsWidget()
936 Вызывает RequestTreeRefresh()
```

<a id="sym-1059667"></a>

## SMaterialLayersFunctionsInstanceTree::UnlinkLayer

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.cpp, строка 939 · function

```
FReply SMaterialLayersFunctionsInstanceTree::UnlinkLayer(int32 Index)
```

AST · строки 939–949

```
941 Объявляет — const FScopedTransaction Transaction(LOCTEXT("UnlinkLayerFromParent", "Unlink a layer from the parent"));
942 Вызывает FunctionInstanceHandle->NotifyPreChange()
943 Вызывает FunctionInstance->UnlinkLayerFromParent(Index)
944 Вызывает FunctionInstanceHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
945 Вызывает MaterialEditorInstance->RegenerateArrays()
946 Вызывает CreateGroupsWidget()
948 Возвращает FReply::Handled()
```

<a id="sym-1059668"></a>

## SMaterialLayersFunctionsInstanceTree::RelinkLayersToParent

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.cpp, строка 951 · function

```
FReply SMaterialLayersFunctionsInstanceTree::RelinkLayersToParent()
```

AST · строки 951–961

```
953 Объявляет — const FScopedTransaction Transaction(LOCTEXT("RelinkLayersToParent", "Relink layers to parent"));
954 Вызывает FunctionInstanceHandle->NotifyPreChange()
955 Вызывает FunctionInstance->RelinkLayersToParent()
956 Вызывает FunctionInstanceHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
957 Вызывает MaterialEditorInstance->RegenerateArrays()
958 Вызывает CreateGroupsWidget()
960 Возвращает FReply::Handled()
```

<a id="sym-1059669"></a>

## SMaterialLayersFunctionsInstanceTree::GetUnlinkLayerVisibility

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.cpp, строка 963 · function

```
EVisibility SMaterialLayersFunctionsInstanceTree::GetUnlinkLayerVisibility(int32 Index) const
```

AST · строки 963–970

```
965 Если (FunctionInstance->IsLayerLinkedToParent(Index))
967   Возвращает EVisibility::Visible
969 Возвращает EVisibility::Collapsed
```

<a id="sym-1059670"></a>

## SMaterialLayersFunctionsInstanceTree::GetRelinkLayersToParentVisibility

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.cpp, строка 972 · function

```
EVisibility SMaterialLayersFunctionsInstanceTree::GetRelinkLayersToParentVisibility() const
```

AST · строки 972–979

```
974 Если (FunctionInstance->HasAnyUnlinkedLayers())
976   Возвращает EVisibility::Visible
978 Возвращает EVisibility::Collapsed
```

<a id="sym-1059671"></a>

## SMaterialLayersFunctionsInstanceTree::ToggleLayerVisibility

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.cpp, строка 981 · function

```
FReply SMaterialLayersFunctionsInstanceTree::ToggleLayerVisibility(int32 Index)
```

AST · строки 981–1016

```
983 Если (!FSlateApplication::Get().GetModifierKeys().AreModifersDown(EModifierKey::Alt))
985   Записывает в bLayerIsolated значение false
986   Объявляет — const FScopedTransaction Transaction(LOCTEXT("ToggleLayerAndBlendVisibility", "Toggles visibility for a blended layer"));
987   Вызывает FunctionInstanceHandle->NotifyPreChange()
988   Вызывает FunctionInstance->ToggleBlendedLayerVisibility(Index)
990 Иначе
992   Объявляет — const FScopedTransaction Transaction(LOCTEXT("ToggleLayerAndBlendVisibility", "Toggles visibility for a blended layer"));
993   Вызывает FunctionInstanceHandle->NotifyPreChange()
994   Если (FunctionInstance->GetLayerVisibility(Index) == false)
997     Вызывает FunctionInstance->SetBlendedLayerVisibility(Index, true)
998     Записывает в bLayerIsolated значение false
1000   Цикл — for (int32 LayerIt = 1; LayerIt < FunctionInstance->EditorOnly.LayerStates.Num(); LayerIt++)
1002     Если (LayerIt != Index)
1004       Вызывает FunctionInstance->SetBlendedLayerVisibility(LayerIt, bLayerIsolated)
1008   Записывает в bLayerIsolated значение !bLayerIsolated
1011 Вызывает FunctionInstanceHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
1012 Вызывает MaterialEditorInstance->RegenerateArrays()
1013 Вызывает CreateGroupsWidget()
1015 Возвращает FReply::Handled()
```

<a id="sym-1059672"></a>

## SMaterialLayersFunctionsInstanceTree::GetTreeThumbnailPool

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.cpp, строка 1018 · function

```
TSharedPtr<class FAssetThumbnailPool> SMaterialLayersFunctionsInstanceTree::GetTreeThumbnailPool()
```

AST · строки 1018–1021

```
1020 Возвращает UThumbnailManager::Get().GetSharedThumbnailPool()
```

<a id="sym-1059673"></a>

## FindParameterGroupsNode

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.cpp, строка 1023 · function

```
TSharedPtr<IDetailTreeNode> FindParameterGroupsNode(TSharedPtr<IPropertyRowGenerator> PropertyRowGenerator)
```

AST · строки 1023–1042

```
1025 Объявляет — const TArray<TSharedRef<IDetailTreeNode>> RootNodes = PropertyRowGenerator->GetRootTreeNodes();
1026 Если (RootNodes.Num() > 0)
1028   Объявляет — TSharedPtr<IDetailTreeNode> Category = RootNodes[0];
1029   Объявляет — TArray<TSharedRef<IDetailTreeNode>> Children;
1030   Вызывает Category->GetChildren(Children)
1032   Цикл — for (int32 ChildIdx = 0; ChildIdx < Children.Num(); ChildIdx++)
1034     Объявляет — TSharedPtr<IPropertyHandle> PropertyHandle = Children[ChildIdx]->CreatePropertyHandle();
1035     Если (PropertyHandle.IsValid() && PropertyHandle->GetProperty() && PropertyHandle->GetProperty()->GetName() == "ParameterGroups")
1037       Возвращает Children[ChildIdx]
1041 Возвращает nullptr
```

<a id="sym-1059674"></a>

## SMaterialLayersFunctionsInstanceTree::CreateGroupsWidget

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.cpp, строка 1044 · function

```
void SMaterialLayersFunctionsInstanceTree::CreateGroupsWidget()
```

AST · строки 1044–1275

```
1046 Вызывает check(MaterialEditorInstance)
1048 Вызывает NonLayerProperties.Empty()
1049 Вызывает LayerProperties.Empty()
1050 Записывает в FunctionParameter значение nullptr
1051 Объявляет — FPropertyEditorModule& Module = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
1052 Если (!Generator.IsValid())
1054   Объявляет — FPropertyRowGeneratorArgs Args;
1055   Записывает в Args.NotifyHook значение NotifyHook
1057   Записывает в Generator значение Module.CreatePropertyRowGenerator(Args)
1062   Объявляет — auto ValidationLambda = ([](const FRootPropertyNodeList& PropertyNodeList) { return true; });
1063   Вызывает Generator->SetCustomValidatePropertyNodesFunction(FOnValidatePropertyRowGeneratorNodes::CreateLambda(MoveTemp(ValidationLambda)))
1065   Объявляет — TArray<UObject*> Objects;
1066   Вызывает Objects.Add(MaterialEditorInstance)
1067   Вызывает Generator->SetObjects(Objects)
1069 Иначе
1071   Объявляет — TArray<UObject*> Objects;
1072   Вызывает Objects.Add(MaterialEditorInstance)
1073   Вызывает Generator->SetObjects(Objects)
1076 Объявляет — TSharedPtr<IDetailTreeNode> ParameterGroups = FindParameterGroupsNode(Generator);
1077 Если (ParameterGroups.IsValid())
1079   Объявляет — TArray<TSharedRef<IDetailTreeNode>> Children;
1080   Вызывает ParameterGroups->GetChildren(Children)
1082   Объявляет — TArray<TSharedPtr<IPropertyHandle>> DeferredSearches;
1083   Цикл — for (int32 GroupIdx = 0; GroupIdx < Children.Num(); ++GroupIdx)
1085     Объявляет — TArray<void*> GroupPtrs;
1086     Объявляет — TSharedPtr<IPropertyHandle> ChildHandle = Children[GroupIdx]->CreatePropertyHandle();
1087     Вызывает ChildHandle->AccessRawData(GroupPtrs)
1088     Объявляет — auto GroupIt = GroupPtrs.CreateConstIterator();
1089     Объявляет — const FEditorParameterGroup* ParameterGroupPtr = reinterpret_cast<FEditorParameterGroup*>(*GroupIt);
1090     Объявляет — const FEditorParameterGroup& ParameterGroup = *ParameterGroupPtr;
1092     Цикл — for (int32 ParamIdx = 0; ParamIdx < ParameterGroup.Parameters.Num(); ParamIdx++)
1094       Объявляет — UDEditorParameterValue* Parameter = ParameterGroup.Parameters[ParamIdx];
1096       Объявляет — TSharedPtr<IPropertyHandle> ParametersArrayProperty = ChildHandle->GetChildHandle("Parameters");
1097       Объявляет — TSharedPtr<IPropertyHandle> ParameterProperty = ParametersArrayProperty->GetChildHandle(ParamIdx);
1098       Объявляет — TSharedPtr<IPropertyHandle> ParameterValueProperty = ParameterProperty->GetChildHandle("ParameterValue");
1100       Если (Cast<UDEditorMaterialLayersParameterValue>(Parameter))
1102         Если (FunctionParameter == nullptr)
1104           Записывает в FunctionParameter значение Parameter
1106         Объявляет — TArray<void*> StructPtrs;
1107         Вызывает ParameterValueProperty->AccessRawData(StructPtrs)
1108         Объявляет — auto It = StructPtrs.CreateConstIterator();
1109         Записывает в FunctionInstance значение reinterpret_cast<FMaterialLayersFunctions*>(*It)
1110         Записывает в FunctionInstanceHandle значение ParameterValueProperty
1112         Объявляет — TSharedPtr<IPropertyHandle> LayerHandle = ChildHandle->GetChildHandle("Layers").ToSharedRef();
1113         Объявляет — TSharedPtr<IPropertyHandle> BlendHandle = ChildHandle->GetChildHandle("Blends").ToSharedRef();
1114         Объявляет — uint32 LayerChildren;
1115         Вызывает LayerHandle->GetNumChildren(LayerChildren)
1116         Объявляет — uint32 BlendChildren;
1117         Вызывает BlendHandle->GetNumChildren(BlendChildren)
1118         Если (MaterialEditorInstance->StoredLayerPreviews.Num() != LayerChildren)
1120           Вызывает MaterialEditorInstance->StoredLayerPreviews.Empty()
1121           Вызывает MaterialEditorInstance->StoredLayerPreviews.AddDefaulted(LayerChildren)
1123         Если (MaterialEditorInstance->StoredBlendPreviews.Num() != BlendChildren)
1125           Вызывает MaterialEditorInstance->StoredBlendPreviews.Empty()
1126           Вызывает MaterialEditorInstance->StoredBlendPreviews.AddDefaulted(BlendChildren)
1129         Объявляет — TSharedRef<FSortedParamData> StackProperty = MakeShared<FSortedParamData>();
1130         Записывает в StackProperty->StackDataType значение EStackDataType::Stack
1131         Записывает в StackProperty->Parameter значение Parameter
1132         Записывает в StackProperty->ParameterInfo.Index значение LayerChildren - 1
1133         Записывает в StackProperty->NodeKey значение FString::FromInt(StackProperty->ParameterInfo.Index)
1136         Объявляет — TSharedRef<FSortedParamData> ChildProperty = MakeShared<FSortedParamData>();
1137         Записывает в ChildProperty->StackDataType значение EStackDataType::Asset
1138         Записывает в ChildProperty->Parameter значение Parameter
1139         Записывает в ChildProperty->ParameterHandle значение LayerHandle->AsArray()->GetElement(LayerChildren - 1)
1140         Записывает в ChildProperty->ParameterNode значение Generator->FindTreeNode(ChildProperty->ParameterHandle)
1141         Записывает в ChildProperty->ParameterInfo.Index значение LayerChildren - 1
1142         Записывает в ChildProperty->ParameterInfo.Association значение EMaterialParameterAssociation::LayerParameter
1143         Записывает в ChildProperty->NodeKey значение FString::FromInt(ChildProperty->ParameterInfo.Index) + FString::FromInt(ChildProperty->ParameterInfo.Association)
1146         Объявляет — UObject* AssetObject = nullptr;
1147         Вызывает ChildProperty->ParameterHandle->GetValue(AssetObject)
1148         Если (AssetObject)
1150           Если (MaterialEditorInstance->StoredLayerPreviews[LayerChildren - 1] == nullptr)
1152             Записывает в MaterialEditorInstance->StoredLayerPreviews[LayerChildren - 1] значение (NewObject<UMaterialInstanceConstant>(MaterialEditorInstance, NAME_None))
1154           Объявляет — UMaterialInterface* EditedMaterial = Cast<UMaterialFunctionInterface>(AssetObject)->GetPreviewMaterial();
1155           Если (MaterialEditorInstance->StoredLayerPreviews[LayerChildren - 1] && MaterialEditorInstance->StoredLayerPreviews[LayerChildren - 1]->Parent != EditedMaterial)
1157             Вызывает MaterialEditorInstance->StoredLayerPreviews[LayerChildren - 1]->SetParentEditorOnly(EditedMaterial)
1162         Вызывает StackProperty->Children.Add(ChildProperty)
1163         Вызывает LayerProperties.Add(StackProperty)
1165         Если (BlendChildren > 0 && LayerChildren > BlendChildren)
1167           Цикл — for (int32 Counter = BlendChildren - 1; Counter >= 0; Counter--)
1169             Записывает в ChildProperty значение MakeShared<FSortedParamData>()
1170             Записывает в ChildProperty->StackDataType значение EStackDataType::Asset
1171             Записывает в ChildProperty->Parameter значение Parameter
1172             Записывает в ChildProperty->ParameterHandle значение BlendHandle->AsArray()->GetElement(Counter)
1173             Записывает в ChildProperty->ParameterNode значение Generator->FindTreeNode(ChildProperty->ParameterHandle)
1174             Записывает в ChildProperty->ParameterInfo.Index значение Counter
1175             Записывает в ChildProperty->ParameterInfo.Association значение EMaterialParameterAssociation::BlendParameter
1176             Записывает в ChildProperty->NodeKey значение FString::FromInt(ChildProperty->ParameterInfo.Index) + FString::FromInt(ChildProperty->ParameterInfo.Association)
1178             Объявляет — UObject* AssetObject = nullptr;
1179             Вызывает ChildProperty->ParameterHandle->GetValue(AssetObject)
1180             Если (AssetObject)
1182               Если (MaterialEditorInstance->StoredBlendPreviews[Counter] == nullptr)
1184                 Записывает в MaterialEditorInstance->StoredBlendPreviews[Counter] значение (NewObject<UMaterialInstanceConstant>(MaterialEditorInstance, NAME_None))
1186               Объявляет — UMaterialInterface* EditedMaterial = Cast<UMaterialFunctionInterface>(AssetObject)->GetPreviewMaterial();
1187               Если (MaterialEditorInstance->StoredBlendPreviews[Counter] && MaterialEditorInstance->StoredBlendPreviews[Counter]->Parent != EditedMaterial)
1189                 Вызывает MaterialEditorInstance->StoredBlendPreviews[Counter]->SetParentEditorOnly(EditedMaterial)
1193             Вызывает LayerProperties.Last()->Children.Add(ChildProperty)
1195             Записывает в StackProperty значение MakeShared<FSortedParamData>()
1196             Записывает в StackProperty->StackDataType значение EStackDataType::Stack
1197             Записывает в StackProperty->Parameter значение Parameter
1198             Записывает в StackProperty->ParameterInfo.Index значение Counter
1199             Записывает в StackProperty->NodeKey значение FString::FromInt(StackProperty->ParameterInfo.Index)
1200             Вызывает LayerProperties.Add(StackProperty)
1202             Записывает в ChildProperty значение MakeShared<FSortedParamData>()
1203             Записывает в ChildProperty->StackDataType значение EStackDataType::Asset
1204             Записывает в ChildProperty->Parameter значение Parameter
1205             Записывает в ChildProperty->ParameterHandle значение LayerHandle->AsArray()->GetElement(Counter)
1206             Записывает в ChildProperty->ParameterNode значение Generator->FindTreeNode(ChildProperty->ParameterHandle)
1207             Записывает в ChildProperty->ParameterInfo.Index значение Counter
1208             Записывает в ChildProperty->ParameterInfo.Association значение EMaterialParameterAssociation::LayerParameter
1209             Записывает в ChildProperty->NodeKey значение FString::FromInt(ChildProperty->ParameterInfo.Index) + FString::FromInt(ChildProperty->ParameterInfo.Association)
1211             Объявляет — UObject* AssetObject = nullptr;
1212             Вызывает ChildProperty->ParameterHandle->GetValue(AssetObject)
1213             Если (AssetObject)
1215               Если (MaterialEditorInstance->StoredLayerPreviews[Counter] == nullptr)
1217                 Записывает в MaterialEditorInstance->StoredLayerPreviews[Counter] значение (NewObject<UMaterialInstanceConstant>(MaterialEditorInstance, NAME_None))
1219               Объявляет — UMaterialInterface* EditedMaterial = Cast<UMaterialFunctionInterface>(AssetObject)->GetPreviewMaterial();
1220               Если (MaterialEditorInstance->StoredLayerPreviews[Counter] && MaterialEditorInstance->StoredLayerPreviews[Counter]->Parent != EditedMaterial)
1222                 Вызывает MaterialEditorInstance->StoredLayerPreviews[Counter]->SetParentEditorOnly(EditedMaterial)
1226             Вызывает LayerProperties.Last()->Children.Add(ChildProperty)
1230       Иначе
1233         Если (!FMaterialPropertyHelpers::ShouldCreatePropertyRowForParameter(Parameter))
1235           Переходит к следующей итерации — continue;
1238         Объявляет — FUnsortedParamData NonLayerProperty;
1240         Записывает в NonLayerProperty.Parameter значение Parameter
1241         Записывает в NonLayerProperty.ParameterGroup значение ParameterGroup
1243         Вызывает DeferredSearches.Add(ParameterValueProperty)
1244         Записывает в NonLayerProperty.UnsortedName значение Parameter->ParameterInfo.Name
1246         Вызывает NonLayerProperties.Add(NonLayerProperty)
1251   Вызывает checkf(NonLayerProperties.Num() == DeferredSearches.Num(), TEXT("Internal inconsistency: number of node searches does not match the number of properties"))
1252   Объявляет — TArray<TSharedPtr<IDetailTreeNode>> DeferredResults = Generator->FindTreeNodes(DeferredSearches);
1253   Вызывает checkf(NonLayerProperties.Num() == DeferredResults.Num(), TEXT("Internal inconsistency: number of node search results does not match the number of properties"))
1255   Цикл — for (int Idx = 0, NumUnsorted = NonLayerProperties.Num(); Idx < NumUnsorted; ++Idx)
1257     Объявляет — FUnsortedParamData& NonLayerProperty = NonLayerProperties[Idx];
1258     Записывает в NonLayerProperty.ParameterNode значение DeferredResults[Idx]
1259     Записывает в NonLayerProperty.ParameterHandle значение NonLayerProperty.ParameterNode->CreatePropertyHandle()
1262   Вызывает DeferredResults.Empty()
1263   Вызывает DeferredSearches.Empty()
1265   Цикл — for (int32 LayerIdx = 0; LayerIdx < LayerProperties.Num(); LayerIdx++)
1267     Цикл — for (int32 ChildIdx = 0; ChildIdx < LayerProperties[LayerIdx]->Children.Num(); ChildIdx++)
1269       Вызывает ShowSubParameters(LayerProperties[LayerIdx]->Children[ChildIdx])
1274 Вызывает SetParentsExpansionState()
```

<a id="sym-1059675"></a>

## SMaterialLayersFunctionsInstanceTree::CreateGroupsWidget::__anoneaefaa760202

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.cpp, строка 1062 · function

```
SMaterialLayersFunctionsInstanceTree::CreateGroupsWidget::__anoneaefaa760202(const FRootPropertyNodeList& PropertyNodeList)
```

Лямбда AST · строки 1062–1062

```
1062 Захват лямбды — []
1062 Возвращает true
```

<a id="sym-1059676"></a>

## SMaterialLayersFunctionsInstanceTree::IsLayerVisible

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.cpp, строка 1277 · function

```
bool SMaterialLayersFunctionsInstanceTree::IsLayerVisible(int32 Index) const
```

AST · строки 1277–1284

```
1279 Если (FunctionParameter.IsValid())
1281   Возвращает FunctionInstance->GetLayerVisibility(Index)
1283 Возвращает false
```

<a id="sym-1059677"></a>

## SMaterialLayersFunctionsInstanceTree::CreateThumbnailWidget

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.cpp, строка 1286 · function

```
TSharedRef<SWidget> SMaterialLayersFunctionsInstanceTree::CreateThumbnailWidget(EMaterialParameterAssociation InAssociation,int32 InIndex,float InThumbnailSize)
```

AST · строки 1286–1301

```
1288 Объявляет — UObject* ThumbnailObject = nullptr;
1289 Если (InAssociation == EMaterialParameterAssociation::LayerParameter)
1291   Записывает в ThumbnailObject значение MaterialEditorInstance->StoredLayerPreviews[InIndex]
1293 Иначе
1293   Если (InAssociation == EMaterialParameterAssociation::BlendParameter)
1295     Записывает в ThumbnailObject значение MaterialEditorInstance->StoredBlendPreviews[InIndex]
1297 Объявляет — const TSharedPtr<FAssetThumbnail> AssetThumbnail = MakeShareable(new FAssetThumbnail(ThumbnailObject, InThumbnailSize, InThumbnailSize, GetTreeThumbnailPool()));
1298 Объявляет — TSharedRef<SWidget> ThumbnailWidget = AssetThumbnail->MakeThumbnailWidget();
1299 Вызывает ThumbnailWidget->SetOnMouseDoubleClick(FPointerEventHandler::CreateSP(this, &SMaterialLayersFunctionsInstanceTree::OnThumbnailDoubleClick, InAssociation, InIndex))
1300 Возвращает ThumbnailWidget
```

<a id="sym-1059678"></a>

## SMaterialLayersFunctionsInstanceTree::UpdateThumbnailMaterial

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.cpp, строка 1303 · function

```
void SMaterialLayersFunctionsInstanceTree::UpdateThumbnailMaterial(TEnumAsByte<EMaterialParameterAssociation> InAssociation,int32 InIndex,bool bAlterBlendIndex)
```

AST · строки 1303–1351

```
1306 Объявляет — TArray<TSharedPtr<FSortedParamData>> AssetChildren = LayerProperties[LayerProperties.Num() - 1 - InIndex]->Children;
1307 Объявляет — UMaterialInstanceConstant* MaterialToUpdate = nullptr;
1308 Объявляет — int32 ParameterIndex = InIndex;
1309 Если (InAssociation == EMaterialParameterAssociation::LayerParameter)
1311   Записывает в MaterialToUpdate значение MaterialEditorInstance->StoredLayerPreviews[ParameterIndex]
1313 Если (InAssociation == EMaterialParameterAssociation::BlendParameter)
1315   Если (bAlterBlendIndex)
1317     Операция — ParameterIndex--
1319   Записывает в MaterialToUpdate значение MaterialEditorInstance->StoredBlendPreviews[ParameterIndex]
1322 Объявляет — TArray<FEditorParameterGroup> ParameterGroups;
1323 Перебор — for (TSharedPtr<FSortedParamData> AssetChild : AssetChildren)
1325   Перебор — for (TSharedPtr<FSortedParamData> Group : AssetChild->Children)
1327     Если (Group->ParameterInfo.Association == InAssociation)
1329       Объявляет — FEditorParameterGroup DuplicatedGroup = FEditorParameterGroup();
1330       Записывает в DuplicatedGroup.GroupAssociation значение Group->Group.GroupAssociation
1331       Записывает в DuplicatedGroup.GroupName значение Group->Group.GroupName
1332       Записывает в DuplicatedGroup.GroupSortPriority значение Group->Group.GroupSortPriority
1333       Перебор — for (UDEditorParameterValue* Parameter : Group->Group.Parameters)
1335         Если (Parameter->ParameterInfo.Index == ParameterIndex)
1337           Вызывает DuplicatedGroup.Parameters.Add(Parameter)
1340       Вызывает ParameterGroups.Add(DuplicatedGroup)
1347 Если (MaterialToUpdate != nullptr)
1349   Вызывает FMaterialPropertyHelpers::TransitionAndCopyParameters(MaterialToUpdate, ParameterGroups, true)
```

<a id="sym-1059679"></a>

## SMaterialLayersFunctionsInstanceTree::OnThumbnailDoubleClick

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.cpp, строка 1353 · function

```
FReply SMaterialLayersFunctionsInstanceTree::OnThumbnailDoubleClick(const FGeometry & Geometry,const FPointerEvent & MouseEvent,EMaterialParameterAssociation InAssociation,int32 InIndex)
```

AST · строки 1353–1370

```
1355 Объявляет — UMaterialFunctionInterface* AssetToOpen = nullptr;
1356 Если (InAssociation == EMaterialParameterAssociation::BlendParameter)
1358   Записывает в AssetToOpen значение FunctionInstance->Blends[InIndex]
1360 Иначе
1360   Если (InAssociation == EMaterialParameterAssociation::LayerParameter)
1362     Записывает в AssetToOpen значение FunctionInstance->Layers[InIndex]
1364 Если (AssetToOpen != nullptr)
1366   Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(AssetToOpen)
1367   Возвращает FReply::Handled()
1369 Возвращает FReply::Unhandled()
```

<a id="sym-1059680"></a>

## SMaterialLayersFunctionsInstanceTree::ShowSubParameters

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.cpp, строка 1372 · function

```
void SMaterialLayersFunctionsInstanceTree::ShowSubParameters(TSharedPtr<FSortedParamData> ParentParameter)
```

AST · строки 1372–1440

```
1374 Перебор — for (FUnsortedParamData Property : NonLayerProperties)
1376   Объявляет — UDEditorParameterValue* Parameter = Property.Parameter;
1377   Если (Parameter->ParameterInfo.Index == ParentParameter->ParameterInfo.Index && Parameter->ParameterInfo.Association == ParentParameter->ParameterInfo.Association)
1380     Объявляет — FString GroupNodeKey = FString::FromInt(Parameter->ParameterInfo.Index) + FString::FromInt(Parameter->ParameterInfo.Association) + Property.ParameterGroup.GroupName.ToString();
1382     Объявляет — bool bAddNewGroup = true;
1383     Перебор — for (TSharedPtr<struct FSortedParamData> GroupChild : ParentParameter->Children)
1385       Если (GroupChild->NodeKey == GroupNodeKey)
1387         Записывает в bAddNewGroup значение false
1390     Если (bAddNewGroup)
1392       Объявляет — TSharedPtr<FSortedParamData> GroupProperty(new FSortedParamData());
1393       Записывает в GroupProperty->StackDataType значение EStackDataType::Group
1394       Записывает в GroupProperty->ParameterInfo.Index значение Parameter->ParameterInfo.Index
1395       Записывает в GroupProperty->ParameterInfo.Association значение Parameter->ParameterInfo.Association
1396       Записывает в GroupProperty->Group значение Property.ParameterGroup
1397       Записывает в GroupProperty->NodeKey значение GroupNodeKey
1399       Вызывает ParentParameter->Children.Add(GroupProperty)
1402     Объявляет — TSharedPtr<FSortedParamData> ChildProperty(new FSortedParamData());
1403     Записывает в ChildProperty->StackDataType значение EStackDataType::Property
1404     Записывает в ChildProperty->Parameter значение Parameter
1405     Записывает в ChildProperty->ParameterInfo.Index значение Parameter->ParameterInfo.Index
1406     Записывает в ChildProperty->ParameterInfo.Association значение Parameter->ParameterInfo.Association
1407     Записывает в ChildProperty->ParameterNode значение Property.ParameterNode
1408     Записывает в ChildProperty->PropertyName значение Property.UnsortedName
1409     Записывает в ChildProperty->NodeKey значение FString::FromInt(ChildProperty->ParameterInfo.Index) + FString::FromInt(ChildProperty->ParameterInfo.Association) + Property.ParameterGroup.GroupName.ToString() + Property.UnsortedName.ToString()
1412     Если (FMaterialPropertyHelpers::ShouldCreateChildPropertiesForParameter(Parameter))
1414       Объявляет — TArray<TSharedRef<IDetailTreeNode>> ParamChildren;
1415       Вызывает Property.ParameterNode->GetChildren(ParamChildren)
1416       Цикл — for (int32 ParamChildIdx = 0; ParamChildIdx < ParamChildren.Num(); ParamChildIdx++)
1418         Объявляет — TSharedPtr<FSortedParamData> ParamChildProperty(new FSortedParamData());
1419         Записывает в ParamChildProperty->StackDataType значение EStackDataType::PropertyChild
1420         Записывает в ParamChildProperty->ParameterNode значение ParamChildren[ParamChildIdx]
1421         Записывает в ParamChildProperty->ParameterHandle значение ParamChildProperty->ParameterNode->CreatePropertyHandle()
1422         Записывает в ParamChildProperty->ParameterInfo.Index значение Parameter->ParameterInfo.Index
1423         Записывает в ParamChildProperty->ParameterInfo.Association значение Parameter->ParameterInfo.Association
1424         Записывает в ParamChildProperty->Parameter значение ChildProperty->Parameter
1425         Вызывает ChildProperty->Children.Add(ParamChildProperty)
1428     Перебор — for (TSharedPtr<struct FSortedParamData> GroupChild : ParentParameter->Children)
1430       Если (GroupChild->Group.GroupName == Property.ParameterGroup.GroupName && GroupChild->ParameterInfo.Association == ChildProperty->ParameterInfo.Association && GroupChild->ParameterInfo.Index == ChildProperty->ParameterInfo.Index)
1434         Вызывает GroupChild->Children.Add(ChildProperty)
```

<a id="sym-1059681"></a>

## SMaterialLayersFunctionsInstanceWrapper::Refresh

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.cpp, строка 1442 · function

```
void SMaterialLayersFunctionsInstanceWrapper::Refresh()
```

AST с фрагментами · строки 1442–1565

```
1444 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SMaterialLayersFunctionsInstanceWrapper::Refresh)
1446 Вызывает LayerParameter.Reset()
1448 Объявляет — const bool bHasLayers = HasLayers();
1450 Если (bHasLayers)
1452   Объявляет — TSharedPtr<SHorizontalBox> HeaderBox;
1453   Вызывает NestedTree->CreateGroupsWidget()
1454   Записывает в LayerParameter значение NestedTree->GetFunctionParameter()
1455   Объявляет — FOnClicked OnChildButtonClicked = FOnClicked::CreateStatic(&FMaterialPropertyHelpers::OnClickedSaveNewMaterialInstance, MaterialEditorInstance->GetMaterialInterface(), ImplicitConv<UObject*>(MaterialEditorInstance));
1456   Объявляет — FOnClicked OnSiblingButtonClicked = FOnClicked::CreateStatic(&FMaterialPropertyHelpers::OnClickedSaveNewMaterialInstance, MaterialEditorInstance->GetParentMaterialInterface(), ImplicitConv<UObject*>(MaterialEditorInstance));
1458   Объявляет — constexpr float ThumbnailSize = 48.0f;
1459   Объявляет — TSharedRef<SWidget> ThumbnailWidget = SNullWidget::NullWidget;
1460   Объявляет — TSharedPtr<SBox> ThumbnailBox = nullptr;
1461   Объявляет — FText MaterialName = FText::GetEmpty();
1463   Если (LayerParameter != nullptr)
1466     Объявляет — FOnClicked OnRelinkToParent = FOnClicked::CreateSPLambda(this, [this]() { return NestedTree->RelinkLayersToParent(); });
1471     Записывает в HeaderBox значение SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(FMargin(4.0f, 0.0f)) .HAlign(HAlign_Left) .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("MaterialLayers", "Material Layers")) ]
1482     Операция — this->ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(FMargin(0.0f, 0.0f, 0.0f, 10.0f)) .AutoHeight() [ HeaderBox.ToSharedRef() ] + SVerticalBox::Slot() .Padding(FMargin(2.0f)) [ NestedTree.ToSharedRef() ] ]
1497     Если (FMaterialPropertyHelpers::IsOverriddenExpression(NestedTree->GetFunctionParameter()))
1499       Операция — HeaderBox->AddSlot() .HAlign(HAlign_Left) .AutoWidth() .VAlign(VAlign_Center) [ PropertyCustomizationHelpers::MakeAddButton(FSimpleDelegate::CreateSPLambda(this, [this]() { NestedTree->AddRootNodeLayer(); })) ]
1511     Операция — HeaderBox->AddSlot() .FillWidth(1.0f) [ SNullWidget::NullWidget ]
1516     Операция — HeaderBox->AddSlot() .AutoWidth() .Padding(2.0f) [ SNew(SButton) .Text(LOCTEXT("Relink", "Relink")) .HAlign(HAlign_Center) .OnClicked(OnRelinkToParent) .ToolTipText(LOCTEXT("RelinkToParentLayers", "Relink to Parent Layers and Blends")) .Visibility_Lambda([this]() { return NestedTree->GetRelinkLayersToParentVisibility(); }) ]
1530     Операция — HeaderBox->AddSlot() .AutoWidth() .Padding(2.0f) [ SNew(SButton) .Text(LOCTEXT("SaveSibling", "Save Sibling")) .HAlign(HAlign_Center) .OnClicked(OnSiblingButtonClicked) .ToolTipText(LOCTEXT("SaveToSiblingInstance", "Save to Sibling Instance")) ]
1540     Операция — HeaderBox->AddSlot() .AutoWidth() .Padding(2.0f) [ SNew(SButton) .Text(LOCTEXT("SaveChild", "Save Child")) .HAlign(HAlign_Center) .OnClicked(OnChildButtonClicked) .ToolTipText(LOCTEXT("SaveToChildInstance", "Save To Child Instance")) ]
1552 Иначе
1554   Операция — this->ChildSlot [ SNew(SBox) .Padding(FMargin(10.0f)) .HAlign(HAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("AddLayerParameterPrompt", "Add a Material Attribute Layers parameter to see it here.")) ] ]
```

<a id="sym-1059682"></a>

## SMaterialLayersFunctionsInstanceWrapper::Refresh::__anoneaefaa760302

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.cpp, строка 1467 · function

```
SMaterialLayersFunctionsInstanceWrapper::Refresh::__anoneaefaa760302()
```

Лямбда AST · строки 1467–1469

```
1466 Захват лямбды — [this]
1468 Возвращает NestedTree->RelinkLayersToParent()
```

<a id="sym-1059683"></a>

## SMaterialLayersFunctionsInstanceWrapper::Refresh::__anoneaefaa760402

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.cpp, строка 1505 · function

```
SMaterialLayersFunctionsInstanceWrapper::Refresh::__anoneaefaa760402()
```

Лямбда AST · строки 1505–1507

```
1504 Захват лямбды — [this]
1506 Вызывает NestedTree->AddRootNodeLayer()
```

<a id="sym-1059684"></a>

## SMaterialLayersFunctionsInstanceWrapper::Refresh::__anoneaefaa760502

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.cpp, строка 1526 · function

```
SMaterialLayersFunctionsInstanceWrapper::Refresh::__anoneaefaa760502()
```

Лямбда AST · строки 1526–1528

```
1525 Захват лямбды — [this]
1527 Возвращает NestedTree->GetRelinkLayersToParentVisibility()
```

<a id="sym-1059685"></a>

## SMaterialLayersFunctionsInstanceWrapper::HasLayers

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.cpp, строка 1567 · function

```
bool SMaterialLayersFunctionsInstanceWrapper::HasLayers() const
```

AST · строки 1567–1576

```
1569 Объявляет — UMaterialInterface* Material = MaterialEditorInstance->GetMaterialInterface();
1570 Объявляет — UMaterialInterface* ParentMaterial = MaterialEditorInstance->GetParentMaterialInterface();
1572 Объявляет — FMaterialLayersFunctions Layers;
1573 Объявляет — const bool bHasLayers = ParentMaterial ? ParentMaterial->GetMaterialLayers(Layers) : Material->GetMaterialLayers(Layers);
1575 Возвращает bHasLayers
```

<a id="sym-1059686"></a>

## SMaterialLayersFunctionsInstanceWrapper::Construct

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.cpp, строка 1578 · function

```
void SMaterialLayersFunctionsInstanceWrapper::Construct(const FArguments & InArgs)
```

AST · строки 1578–1591

```
1580 Записывает в NestedTree значение SNew(SMaterialLayersFunctionsInstanceTree) .InMaterialEditorInstance(Cast<UMaterialEditorInstanceConstant>(InArgs._InMaterialEditorInstance)) .InWrapper(this) .InShowHiddenDelegate(InArgs._InShowHiddenDelegate) .InNotifyHook(InArgs._InNotifyHook)
1586 Записывает в LayerParameter значение NestedTree->GetFunctionParameter()
1588 Записывает в MaterialEditorInstance значение InArgs._InMaterialEditorInstance
1590 Вызывает Refresh()
```

<a id="sym-1059687"></a>

## SMaterialLayersFunctionsInstanceWrapper::SetEditorInstance

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.cpp, строка 1593 · function

```
void SMaterialLayersFunctionsInstanceWrapper::SetEditorInstance(UMaterialEditorParameters * InMaterialEditorInstance)
```

AST · строки 1593–1603

```
1595 Вызывает NestedTree->SetMaterialEditorInstance(InMaterialEditorInstance)
1597 Объявляет — const bool bHasLayers = HasLayers();
1598 Если (bHasLayers)
1600   Вызывает MaterialEditorInstance->RegenerateArrays()
1602 Вызывает Refresh()
```

<a id="sym-1059688"></a>

## SMaterialLayersFunctionsInstanceWrapper::GetGenerator

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.cpp, строка 1605 · function

```
TSharedPtr<IPropertyRowGenerator> SMaterialLayersFunctionsInstanceWrapper::GetGenerator()
```

Возвращает результат Generator.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1605–1608

```
1607 Возвращает Generator.Pin()
```

<a id="sym-1059689"></a>

## SMaterialLayersFunctionsMaterialTreeItem::GetBorderImage

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.cpp, строка 1624 · function

```
const FSlateBrush * SMaterialLayersFunctionsMaterialTreeItem::GetBorderImage() const
```

AST · строки 1624–1627

```
1626 Возвращает FAppStyle::Get().GetBrush("DetailsView.CategoryMiddle")
```

<a id="sym-1059690"></a>

## SMaterialLayersFunctionsMaterialTreeItem::GetOuterBackgroundColor

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.cpp, строка 1629 · function

```
FSlateColor SMaterialLayersFunctionsMaterialTreeItem::GetOuterBackgroundColor(TSharedPtr<FSortedParamData> InParamData) const
```

AST · строки 1629–1641

```
1631 Если (InParamData->StackDataType == EStackDataType::Stack)
1633   Возвращает FAppStyle::Get().GetSlateColor("Colors.Header")
1635 Иначе
1635   Если (IsHovered() || InParamData->StackDataType == EStackDataType::Group)
1637     Возвращает FAppStyle::Get().GetSlateColor("Colors.Header")
1640 Возвращает FAppStyle::Get().GetSlateColor("Colors.Panel")
```

<a id="sym-1059691"></a>

## SMaterialLayersFunctionsMaterialTreeItem::RefreshOnRowChange

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.cpp, строка 1643 · function

```
void SMaterialLayersFunctionsMaterialTreeItem::RefreshOnRowChange(const FAssetData & AssetData,SMaterialLayersFunctionsMaterialTree * InTree)
```

AST · строки 1643–1649

```
1645 Если (SMaterialLayersFunctionsMaterialWrapper* Wrapper = InTree->GetWrapper())
1647   Вызывает InTree->CreateGroupsWidget()
```

<a id="sym-1059692"></a>

## SMaterialLayersFunctionsMaterialTreeItem::GetLayerName

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.cpp, строка 1651 · function

```
FText SMaterialLayersFunctionsMaterialTreeItem::GetLayerName(SMaterialLayersFunctionsMaterialTree * InTree,int32 Counter) const
```

AST · строки 1651–1658

```
1653 Если (InTree->FunctionParameter.IsValid())
1655   Возвращает InTree->FunctionInstance->GetLayerName(Counter)
1657 Возвращает FText()
```

<a id="sym-1059693"></a>

## SMaterialLayersFunctionsMaterialTreeItem::Construct

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.cpp, строка 1660 · function

```
void SMaterialLayersFunctionsMaterialTreeItem::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView)
```

AST · строки 1660–2023

```
1662 Записывает в StackParameterData значение InArgs._StackParameterData
1663 Записывает в MaterialEditorInstance значение InArgs._MaterialEditorInstance
1664 Записывает в Tree значение InArgs._InTree
1666 Объявляет — TSharedRef<SWidget> LeftSideWidget = SNullWidget::NullWidget;
1667 Объявляет — TSharedRef<SWidget> RightSideWidget = SNullWidget::NullWidget;
1668 Объявляет — FText NameOverride;
1669 Объявляет — TSharedRef<SVerticalBox> WrapperWidget = SNew(SVerticalBox);
1670 Объявляет — EHorizontalAlignment ValueAlignment = HAlign_Left;
1672 Если (StackParameterData->StackDataType == EStackDataType::Stack)
1674   Операция — WrapperWidget->AddSlot() .Padding(0.0f) .AutoHeight() [ SNullWidget::NullWidget ]
1680   Ветка препроцессора — #if WITH_EDITOR
1681     Записывает в NameOverride значение Tree->FunctionInstance->GetLayerName(StackParameterData->ParameterInfo.Index)
1683   Объявляет — TSharedRef<SHorizontalBox> HeaderRowWidget = SNew(SHorizontalBox);
1685   Объявляет — const float ThumbnailSize = 24.0f;
1686   Объявляет — TArray<TSharedPtr<FSortedParamData>> AssetChildren = StackParameterData->Children;
1687   Если (AssetChildren.Num() > 0)
1689     Операция — HeaderRowWidget->AddSlot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding(0.0f) .AutoWidth() [ SNullWidget::NullWidget ]
1698   Перебор — for (TSharedPtr<FSortedParamData> AssetChild : AssetChildren)
1700     Объявляет — TSharedPtr<SBox> ThumbnailBox;
1701     Объявляет — FAssetData AssetData;
1702     Вызывает AssetChild->ParameterHandle->GetValue(AssetData)
1703     Объявляет — int32 PreviewIndex = INDEX_NONE;
1704     Объявляет — int32 ThumbnailIndex = INDEX_NONE;
1705     Объявляет — EMaterialParameterAssociation PreviewAssociation = EMaterialParameterAssociation::GlobalParameter;
1706     Если (UObject* AssetObject = AssetData.GetAsset())
1708       Если (Cast<UMaterialFunctionInterface>(AssetObject)->GetMaterialFunctionUsage() == EMaterialFunctionUsage::MaterialLayer)
1710         Записывает в PreviewIndex значение StackParameterData->ParameterInfo.Index
1711         Записывает в PreviewAssociation значение EMaterialParameterAssociation::LayerParameter
1712         Вызывает Tree->UpdateThumbnailMaterial(PreviewAssociation, PreviewIndex)
1713         Записывает в ThumbnailIndex значение PreviewIndex
1715       Если (Cast<UMaterialFunctionInterface>(AssetObject)->GetMaterialFunctionUsage() == EMaterialFunctionUsage::MaterialLayerBlend)
1717         Записывает в PreviewIndex значение StackParameterData->ParameterInfo.Index
1718         Записывает в PreviewAssociation значение EMaterialParameterAssociation::BlendParameter
1719         Вызывает Tree->UpdateThumbnailMaterial(PreviewAssociation, PreviewIndex, true)
1720         Записывает в ThumbnailIndex значение PreviewIndex - 1
1723     Операция — HeaderRowWidget->AddSlot() .AutoWidth() .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding(4.0f) .MaxWidth(ThumbnailSize) [ SAssignNew(ThumbnailBox, SBox) [ Tree->CreateThumbnailWidget(PreviewAssociation, ThumbnailIndex, ThumbnailSize) ] ]
1735     Вызывает ThumbnailBox->SetMaxDesiredHeight(ThumbnailSize)
1736     Вызывает ThumbnailBox->SetMinDesiredHeight(ThumbnailSize)
1737     Вызывает ThumbnailBox->SetMinDesiredWidth(ThumbnailSize)
1738     Вызывает ThumbnailBox->SetMaxDesiredWidth(ThumbnailSize)
1741   Если (StackParameterData->ParameterInfo.Index != 0)
1743     Операция — HeaderRowWidget->AddSlot() .VAlign(VAlign_Center) .AutoWidth() .Padding(5.0f) [ SNew(STextBlock) .Text(this, &SMaterialLayersFunctionsMaterialTreeItem::GetLayerName, InArgs._InTree, StackParameterData->ParameterInfo.Index) ]
1751     Операция — HeaderRowWidget->AddSlot() .FillWidth(1.0f) .VAlign(VAlign_Center) [ SNullWidget::NullWidget ]
1758   Иначе
1760     Операция — HeaderRowWidget->AddSlot() .VAlign(VAlign_Center) .AutoWidth() .Padding(5.0f) [ SNew(STextBlock) .Text(NameOverride) ]
1769   Записывает в LeftSideWidget значение HeaderRowWidget
1774 Если (StackParameterData->StackDataType == EStackDataType::Group)
1776   Записывает в NameOverride значение FText::FromName(StackParameterData->Group.GroupName)
1777   Записывает в LeftSideWidget значение SNew(STextBlock) .Text(NameOverride) .Font(FAppStyle::Get().GetFontStyle("PropertyWindow.BoldFont")) .TextStyle(FAppStyle::Get(), "DetailsView.CategoryTextStyle") .TransformPolicy(ETextTransformPolicy::ToUpper)
1786 Если (StackParameterData->StackDataType == EStackDataType::Asset)
1788   Записывает в ValueAlignment значение HAlign_Fill
1789   Вызывает StackParameterData->ParameterHandle->GetProperty()->SetMetaData(FName(TEXT("DisplayThumbnail")), TEXT("true"))
1790   Объявляет — FIntPoint ThumbnailOverride;
1791   Если (StackParameterData->ParameterInfo.Association == EMaterialParameterAssociation::LayerParameter)
1793     Записывает в NameOverride значение FMaterialPropertyHelpers::LayerID
1794     Записывает в ThumbnailOverride значение FIntPoint(64, 64)
1796   Иначе
1796     Если (StackParameterData->ParameterInfo.Association == EMaterialParameterAssociation::BlendParameter)
1798       Записывает в NameOverride значение FMaterialPropertyHelpers::BlendID
1799       Записывает в ThumbnailOverride значение FIntPoint(32, 32)
1803   Объявляет — const int32 LayerStateIndex = StackParameterData->ParameterInfo.Association == EMaterialParameterAssociation::BlendParameter ? StackParameterData->ParameterInfo.Index + 1 : StackParameterData->ParameterInfo.Index;
1805   Объявляет — IDetailTreeNode& Node = *StackParameterData->ParameterNode;
1806   Объявляет — FNodeWidgets NodeWidgets = Node.CreateNodeWidgets();
1808   Записывает в LeftSideWidget значение StackParameterData->ParameterHandle->CreatePropertyNameWidget(NameOverride)
1810   Объявляет — EMaterialParameterAssociation InAssociation = StackParameterData->ParameterInfo.Association;
1811   Объявляет — UMaterialFunctionInterface* LocalFunction = nullptr;
1812   Объявляет — TSharedPtr<SBox> ThumbnailBox;
1814   Если (StackParameterData->ParameterInfo.Association == EMaterialParameterAssociation::LayerParameter)
1816     Записывает в LocalFunction значение Tree->FunctionInstance->Layers[StackParameterData->ParameterInfo.Index]
1818   Иначе
1818     Если (StackParameterData->ParameterInfo.Association == EMaterialParameterAssociation::BlendParameter)
1820       Записывает в LocalFunction значение Tree->FunctionInstance->Blends[StackParameterData->ParameterInfo.Index]
1823   Записывает в RightSideWidget значение SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(0.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding(0.0f) .MaxWidth(ThumbnailOverride.X) [ SAssignNew(ThumbnailBox, SBox) [ Tree->CreateThumbnailWidget(StackParameterData->ParameterInfo.Association, StackParameterData->ParameterInfo.Index, ThumbnailOverride.X) ] ] + SHorizontalBox::Slot() .FillWidth(1.0) [ SNew(SObjectPropertyEntryBox) .AllowedClass(UMaterialFunctionInterface::StaticClass()) .ObjectPath(this, &SMaterialLayersFunctionsMaterialTreeItem::GetInstancePath, Tree) .DisplayCompactSize(true) ] ]
1849   Вызывает ThumbnailBox->SetMaxDesiredHeight(ThumbnailOverride.Y)
1850   Вызывает ThumbnailBox->SetMinDesiredHeight(ThumbnailOverride.Y)
1851   Вызывает ThumbnailBox->SetMinDesiredWidth(ThumbnailOverride.X)
1852   Вызывает ThumbnailBox->SetMaxDesiredWidth(ThumbnailOverride.X)
1857 Если (StackParameterData->StackDataType == EStackDataType::Property)
1859   Записывает в NameOverride значение FText::FromName(StackParameterData->Parameter->ParameterInfo.Name)
1861   Объявляет — IDetailTreeNode& Node = *StackParameterData->ParameterNode;
1862   Объявляет — TSharedPtr<IPropertyHandle> PropertyHandle = Node.CreatePropertyHandle();
1863   Объявляет — TSharedPtr<IDetailPropertyRow> GeneratedRow = StaticCastSharedPtr<IDetailPropertyRow>(Node.GetRow());
1864   Объявляет — IDetailPropertyRow& Row = *GeneratedRow.Get();
1865   Вызывает Row .DisplayName(NameOverride)
1868   Вызывает FMaterialPropertyHelpers::SetPropertyRowParameterWidget(Row, StackParameterData->Parameter, PropertyHandle, MaterialEditorInstance)
1870   Объявляет — FNodeWidgets NodeWidgets = Node.CreateNodeWidgets();
1871   Записывает в LeftSideWidget значение NodeWidgets.NameWidget.ToSharedRef()
1872   Записывает в RightSideWidget значение NodeWidgets.ValueWidget.ToSharedRef()
1877 Если (StackParameterData->StackDataType == EStackDataType::PropertyChild)
1879   Объявляет — FNodeWidgets NodeWidgets = StackParameterData->ParameterNode->CreateNodeWidgets();
1880   Записывает в LeftSideWidget значение NodeWidgets.NameWidget.ToSharedRef()
1881   Записывает в RightSideWidget значение NodeWidgets.ValueWidget.ToSharedRef()
1887 Вызывает LeftSideWidget->SetEnabled(false)
1888 Вызывает RightSideWidget->SetEnabled(false)
1889 Если (StackParameterData->StackDataType == EStackDataType::Stack)
1891   Объявляет — TSharedPtr<SHorizontalBox> FinalStack;
1892   Операция — WrapperWidget->AddSlot() .AutoHeight() [ SNew(SBorder) .BorderImage(this, &SMaterialLayersFunctionsMaterialTreeItem::GetBorderImage) .BorderBackgroundColor(this, &SMaterialLayersFunctionsMaterialTreeItem::GetOuterBackgroundColor, StackParameterData) .Padding(0.0f) [ SAssignNew(FinalStack, SHorizontalBox) ] ]
1903   Операция — FinalStack->AddSlot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(2.0f)) [ SNew(SExpanderArrow, SharedThis(this)) ]
1910   Операция — FinalStack->AddSlot() .Padding(FMargin(2.0f)) .VAlign(VAlign_Center) [ LeftSideWidget ]
1917 Иначе
1917   Если (StackParameterData->StackDataType == EStackDataType::Group)
1919     Операция — WrapperWidget->AddSlot() .AutoHeight() [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("DetailsView.GridLine")) .Padding(FMargin(0, 0, 0, 1)) [ SNew(SBorder) .Padding(0.0f) .BorderImage(this, &SMaterialLayersFunctionsMaterialTreeItem::GetBorderImage) .BorderBackgroundColor(this, &SMaterialLayersFunctionsMaterialTreeItem::GetOuterBackgroundColor, StackParameterData) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(3.0f)) [ SNew(SExpanderArrow, SharedThis(this)) ] + SHorizontalBox::Slot() .Padding(FMargin(2.0f)) .VAlign(VAlign_Center) [ LeftSideWidget ] ] ] ]
1949   Иначе
1951     Операция — WrapperWidget->AddSlot() .AutoHeight() [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("DetailsView.GridLine")) .Padding(FMargin(0, 0, 0, 1)) [ SNew(SBox) .MinDesiredHeight(26.0f) // Match PropertyEditorConstants::PropertyRowHeight [ SNew(SBorder) .Padding(0.0f) .BorderImage(this, &SMaterialLayersFunctionsMaterialTreeItem::GetBorderImage) .BorderBackgroundColor(this, &SMaterialLayersFunctionsMaterialTreeItem::GetOuterBackgroundColor, StackParameterData) [ SNew(SSplitter) .Style(FAppStyle::Get(), "DetailsView.Splitter") .PhysicalSplitterHandleSize(1.0f) .HitDetectionSplitterHandleSize(5.0f) + SSplitter::Slot() .Value(Tree->ColumnSizeData.GetNameColumnWidth()) .OnSlotResized(Tree->ColumnSizeData.GetOnNameColumnResized()) .Value(0.25f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(3.0f)) [ SNew(SExpanderArrow, SharedThis(this)) ] + SHorizontalBox::Slot() .Padding(FMargin(2.0f)) .VAlign(VAlign_Center) [ LeftSideWidget ] ] + SSplitter::Slot() .Value(Tree->ColumnSizeData.GetValueColumnWidth()) .OnSlotResized(Tree->ColumnSizeData.GetOnValueColumnResized()) [ SNew(SHorizontalBox) .Clipping(EWidgetClipping::OnDemand) + SHorizontalBox::Slot() .HAlign(ValueAlignment) .VAlign(VAlign_Center) .Padding(FMargin(12.0f, 0.0f, 2.0f, 0.0f)) // Match DetailWidgetConstants::RightRowPadding [ RightSideWidget ] ] ] ] ] ]
2011 Операция — this->ChildSlot [ WrapperWidget ]
2017 Вызывает STableRow< TSharedPtr<FSortedParamData> >::ConstructInternal( STableRow::FArguments() .Style(FAppStyle::Get(), "DetailsView.TreeView.TableRow") .ShowSelection(false), InOwnerTableView )
```

<a id="sym-1059694"></a>

## SMaterialLayersFunctionsMaterialTreeItem::GetInstancePath

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.cpp, строка 2025 · function

```
FString SMaterialLayersFunctionsMaterialTreeItem::GetInstancePath(SMaterialLayersFunctionsMaterialTree * InTree) const
```

AST · строки 2025–2037

```
2027 Объявляет — FString InstancePath;
2028 Если (StackParameterData->ParameterInfo.Association == EMaterialParameterAssociation::BlendParameter && InTree->FunctionInstance->Blends.IsValidIndex(StackParameterData->ParameterInfo.Index))
2030   Записывает в InstancePath значение InTree->FunctionInstance->Blends[StackParameterData->ParameterInfo.Index]->GetPathName()
2032 Иначе
2032   Если (StackParameterData->ParameterInfo.Association == EMaterialParameterAssociation::LayerParameter && InTree->FunctionInstance->Layers.IsValidIndex(StackParameterData->ParameterInfo.Index))
2034     Записывает в InstancePath значение InTree->FunctionInstance->Layers[StackParameterData->ParameterInfo.Index]->GetPathName()
2036 Возвращает InstancePath
```

<a id="sym-1059695"></a>

## SMaterialLayersFunctionsMaterialTree::Construct

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.cpp, строка 2039 · function

```
void SMaterialLayersFunctionsMaterialTree::Construct(const FArguments & InArgs)
```

AST · строки 2039–2080

```
2041 Вызывает ColumnSizeData.SetValueColumnWidth(0.5f)
2043 Записывает в MaterialEditorInstance значение InArgs._InMaterialEditorInstance
2044 Записывает в Wrapper значение InArgs._InWrapper
2045 Вызывает CreateGroupsWidget()
2047 Ветка препроцессора — #if WITH_EDITOR
2049   Если (FunctionInstance)
2051     Если (FunctionInstance->Layers.Num() != FunctionInstance->EditorOnly.RestrictToLayerRelatives.Num())
2053       Объявляет — int32 OriginalSize = FunctionInstance->EditorOnly.RestrictToLayerRelatives.Num();
2054       Цикл — for (int32 LayerIt = 0; LayerIt < FunctionInstance->Layers.Num() - OriginalSize; LayerIt++)
2056         Вызывает FunctionInstance->EditorOnly.RestrictToLayerRelatives.Add(false)
2059     Если (FunctionInstance->Blends.Num() != FunctionInstance->EditorOnly.RestrictToBlendRelatives.Num())
2061       Объявляет — int32 OriginalSize = FunctionInstance->EditorOnly.RestrictToBlendRelatives.Num();
2062       Цикл — for (int32 BlendIt = 0; BlendIt < FunctionInstance->Blends.Num() - OriginalSize; BlendIt++)
2064         Вызывает FunctionInstance->EditorOnly.RestrictToBlendRelatives.Add(false)
2070 Вызывает STreeView<TSharedPtr<FSortedParamData>>::Construct( STreeView::FArguments() .TreeItemsSource(&LayerProperties) .SelectionMode(ESelectionMode::None) .OnGenerateRow(this, &SMaterialLayersFunctionsMaterialTree::OnGenerateRowMaterialLayersFunctionsTreeView) .OnGetChildren(this, &SMaterialLayersFunctionsMaterialTree::OnGetChildrenMaterialLayersFunctionsTreeView) .OnExpansionChanged(this, &SMaterialLayersFunctionsMaterialTree::OnExpansionChanged) )
2079 Вызывает SetParentsExpansionState()
```

<a id="sym-1059696"></a>

## SMaterialLayersFunctionsMaterialTree::OnGenerateRowMaterialLayersFunctionsTreeView

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.cpp, строка 2082 · function

```
TSharedRef<ITableRow> SMaterialLayersFunctionsMaterialTree::OnGenerateRowMaterialLayersFunctionsTreeView(TSharedPtr<FSortedParamData> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 2082–2089

```
2084 Объявляет — TSharedRef< SMaterialLayersFunctionsMaterialTreeItem > ReturnRow = SNew(SMaterialLayersFunctionsMaterialTreeItem, OwnerTable) .StackParameterData(Item) .MaterialEditorInstance(MaterialEditorInstance) .InTree(this);
2088 Возвращает ReturnRow
```

<a id="sym-1059697"></a>

## SMaterialLayersFunctionsMaterialTree::OnGetChildrenMaterialLayersFunctionsTreeView

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.cpp, строка 2091 · function

```
void SMaterialLayersFunctionsMaterialTree::OnGetChildrenMaterialLayersFunctionsTreeView(TSharedPtr<FSortedParamData> InParent,TArray<TSharedPtr<FSortedParamData>> & OutChildren)
```

Выполняет присваивание OutChildren из InParent->Children. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2091–2094

```
2093 Записывает в OutChildren значение InParent->Children
```

<a id="sym-1059698"></a>

## SMaterialLayersFunctionsMaterialTree::OnExpansionChanged

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.cpp, строка 2097 · function

```
void SMaterialLayersFunctionsMaterialTree::OnExpansionChanged(TSharedPtr<FSortedParamData> Item,bool bIsExpanded)
```

AST · строки 2097–2117

```
2099 Объявляет — bool* ExpansionValue = MaterialEditorInstance->PreviewMaterial->LayerParameterExpansion.Find(Item->NodeKey);
2100 Если (ExpansionValue == nullptr)
2102   Вызывает MaterialEditorInstance->PreviewMaterial->LayerParameterExpansion.Add(Item->NodeKey, bIsExpanded)
2104 Иначе
2104   Если (*ExpansionValue != bIsExpanded)
2106     Вызывает MaterialEditorInstance->PreviewMaterial->LayerParameterExpansion.Emplace(Item->NodeKey, bIsExpanded)
2109 Перебор — for (auto Child : Item->Children)
2111   Объявляет — bool* ChildExpansionValue = MaterialEditorInstance->PreviewMaterial->LayerParameterExpansion.Find(Child->NodeKey);
2112   Если (ChildExpansionValue != nullptr && *ChildExpansionValue == true)
2114     Вызывает SetItemExpansion(Child, true)
```

<a id="sym-1059699"></a>

## SMaterialLayersFunctionsMaterialTree::SetParentsExpansionState

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.cpp, строка 2119 · function

```
void SMaterialLayersFunctionsMaterialTree::SetParentsExpansionState()
```

AST · строки 2119–2132

```
2121 Перебор — for (const auto& Pair : LayerProperties)
2123   Если (Pair->Children.Num())
2125     Объявляет — bool* bIsExpanded = MaterialEditorInstance->PreviewMaterial->LayerParameterExpansion.Find(Pair->NodeKey);
2126     Если (bIsExpanded)
2128       Вызывает SetItemExpansion(Pair, *bIsExpanded)
```

<a id="sym-1059700"></a>

## SMaterialLayersFunctionsMaterialTree::GetTreeThumbnailPool

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.cpp, строка 2134 · function

```
TSharedPtr<class FAssetThumbnailPool> SMaterialLayersFunctionsMaterialTree::GetTreeThumbnailPool()
```

AST · строки 2134–2137

```
2136 Возвращает UThumbnailManager::Get().GetSharedThumbnailPool()
```

<a id="sym-1059701"></a>

## SMaterialLayersFunctionsMaterialTree::CreateGroupsWidget

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.cpp, строка 2139 · function

```
void SMaterialLayersFunctionsMaterialTree::CreateGroupsWidget()
```

AST · строки 2139–2367

```
2141 Вызывает check(MaterialEditorInstance)
2143 Вызывает NonLayerProperties.Empty()
2144 Вызывает LayerProperties.Empty()
2145 Записывает в FunctionParameter значение nullptr
2147 Объявляет — const TArray<TSharedRef<IDetailTreeNode>> TestData = Wrapper->GetGenerator()->GetRootTreeNodes();
2149 Если (TestData.Num() == 0)
2151   Завершает вызов без значения
2154 Объявляет — TSharedPtr<IDetailTreeNode> Category = TestData[0];
2155 Объявляет — TSharedPtr<IDetailTreeNode> ParameterGroups;
2156 Объявляет — TArray<TSharedRef<IDetailTreeNode>> Children;
2157 Вызывает Category->GetChildren(Children)
2159 Цикл — for (int32 ChildIdx = 0; ChildIdx < Children.Num(); ChildIdx++)
2161   Если (Children[ChildIdx]->CreatePropertyHandle().IsValid() && Children[ChildIdx]->CreatePropertyHandle()->GetProperty()->GetName() == "ParameterGroups")
2164     Записывает в ParameterGroups значение Children[ChildIdx]
2165     Выходит из ближайшего цикла или switch — break;
2169 Вызывает Children.Empty()
2170 Вызывает ParameterGroups->GetChildren(Children)
2172 Объявляет — TArray<TSharedPtr<IPropertyHandle>> DeferredSearches;
2173 Цикл — for (int32 GroupIdx = 0; GroupIdx < Children.Num(); ++GroupIdx)
2175   Объявляет — TArray<void*> GroupPtrs;
2176   Объявляет — TSharedPtr<IPropertyHandle> ChildHandle = Children[GroupIdx]->CreatePropertyHandle();
2177   Вызывает ChildHandle->AccessRawData(GroupPtrs)
2178   Объявляет — auto GroupIt = GroupPtrs.CreateConstIterator();
2179   Объявляет — const FEditorParameterGroup* ParameterGroupPtr = reinterpret_cast<FEditorParameterGroup*>(*GroupIt);
2180   Объявляет — const FEditorParameterGroup& ParameterGroup = *ParameterGroupPtr;
2182   Цикл — for (int32 ParamIdx = 0; ParamIdx < ParameterGroup.Parameters.Num(); ParamIdx++)
2184     Объявляет — UDEditorParameterValue* Parameter = ParameterGroup.Parameters[ParamIdx];
2186     Объявляет — TSharedPtr<IPropertyHandle> ParametersArrayProperty = ChildHandle->GetChildHandle("Parameters");
2187     Объявляет — TSharedPtr<IPropertyHandle> ParameterProperty = ParametersArrayProperty->GetChildHandle(ParamIdx);
2188     Объявляет — TSharedPtr<IPropertyHandle> ParameterValueProperty = ParameterProperty->GetChildHandle("ParameterValue");
2190     Если (Cast<UDEditorMaterialLayersParameterValue>(Parameter))
2192       Если (FunctionParameter == nullptr)
2194         Записывает в FunctionParameter значение Parameter
2196       Объявляет — TArray<void*> StructPtrs;
2197       Вызывает ParameterValueProperty->AccessRawData(StructPtrs)
2198       Объявляет — auto It = StructPtrs.CreateConstIterator();
2199       Записывает в FunctionInstance значение reinterpret_cast<FMaterialLayersFunctions*>(*It)
2200       Записывает в FunctionInstanceHandle значение ParameterValueProperty
2202       Объявляет — TSharedPtr<IPropertyHandle> LayerHandle = ChildHandle->GetChildHandle("Layers").ToSharedRef();
2203       Объявляет — TSharedPtr<IPropertyHandle> BlendHandle = ChildHandle->GetChildHandle("Blends").ToSharedRef();
2204       Объявляет — uint32 LayerChildren;
2205       Вызывает LayerHandle->GetNumChildren(LayerChildren)
2206       Если (LayerChildren > 0)
2208         Объявляет — uint32 BlendChildren;
2209         Вызывает BlendHandle->GetNumChildren(BlendChildren)
2210         Если (MaterialEditorInstance->StoredLayerPreviews.Num() != LayerChildren)
2212           Вызывает MaterialEditorInstance->StoredLayerPreviews.Empty()
2213           Вызывает MaterialEditorInstance->StoredLayerPreviews.AddDefaulted(LayerChildren)
2215         Если (MaterialEditorInstance->StoredBlendPreviews.Num() != BlendChildren)
2217           Вызывает MaterialEditorInstance->StoredBlendPreviews.Empty()
2218           Вызывает MaterialEditorInstance->StoredBlendPreviews.AddDefaulted(BlendChildren)
2221         Объявляет — TSharedRef<FSortedParamData> StackProperty = MakeShared<FSortedParamData>();
2222         Записывает в StackProperty->StackDataType значение EStackDataType::Stack
2223         Записывает в StackProperty->Parameter значение Parameter
2224         Записывает в StackProperty->ParameterInfo.Index значение LayerChildren - 1
2225         Записывает в StackProperty->NodeKey значение FString::FromInt(StackProperty->ParameterInfo.Index)
2228         Объявляет — TSharedRef<FSortedParamData> ChildProperty = MakeShared<FSortedParamData>();
2229         Записывает в ChildProperty->StackDataType значение EStackDataType::Asset
2230         Записывает в ChildProperty->Parameter значение Parameter
2231         Записывает в ChildProperty->ParameterHandle значение LayerHandle->AsArray()->GetElement(LayerChildren - 1)
2232         Записывает в ChildProperty->ParameterNode значение Wrapper->GetGenerator()->FindTreeNode(ChildProperty->ParameterHandle)
2233         Записывает в ChildProperty->ParameterInfo.Index значение LayerChildren - 1
2234         Записывает в ChildProperty->ParameterInfo.Association значение EMaterialParameterAssociation::LayerParameter
2235         Записывает в ChildProperty->NodeKey значение FString::FromInt(ChildProperty->ParameterInfo.Index) + FString::FromInt(ChildProperty->ParameterInfo.Association)
2238         Объявляет — UObject* AssetObject = nullptr;
2239         Вызывает ChildProperty->ParameterHandle->GetValue(AssetObject)
2240         Если (AssetObject)
2242           Если (MaterialEditorInstance->StoredLayerPreviews[LayerChildren - 1] == nullptr)
2244             Записывает в MaterialEditorInstance->StoredLayerPreviews[LayerChildren - 1] значение (NewObject<UMaterialInstanceConstant>(MaterialEditorInstance, NAME_None))
2246           Объявляет — UMaterialInterface* EditedMaterial = Cast<UMaterialFunctionInterface>(AssetObject)->GetPreviewMaterial();
2247           Если (MaterialEditorInstance->StoredLayerPreviews[LayerChildren - 1] && MaterialEditorInstance->StoredLayerPreviews[LayerChildren - 1]->Parent != EditedMaterial)
2249             Вызывает MaterialEditorInstance->StoredLayerPreviews[LayerChildren - 1]->SetParentEditorOnly(EditedMaterial)
2254         Вызывает StackProperty->Children.Add(ChildProperty)
2255         Вызывает LayerProperties.Add(StackProperty)
2257         Если (BlendChildren > 0 && LayerChildren > BlendChildren)
2259           Цикл — for (int32 Counter = BlendChildren - 1; Counter >= 0; Counter--)
2261             Записывает в ChildProperty значение MakeShared<FSortedParamData>()
2262             Записывает в ChildProperty->StackDataType значение EStackDataType::Asset
2263             Записывает в ChildProperty->Parameter значение Parameter
2264             Записывает в ChildProperty->ParameterHandle значение BlendHandle->AsArray()->GetElement(Counter)
2265             Записывает в ChildProperty->ParameterNode значение Wrapper->GetGenerator()->FindTreeNode(ChildProperty->ParameterHandle)
2266             Записывает в ChildProperty->ParameterInfo.Index значение Counter
2267             Записывает в ChildProperty->ParameterInfo.Association значение EMaterialParameterAssociation::BlendParameter
2268             Записывает в ChildProperty->NodeKey значение FString::FromInt(ChildProperty->ParameterInfo.Index) + FString::FromInt(ChildProperty->ParameterInfo.Association)
2270             Объявляет — UObject* AssetObject = nullptr;
2271             Вызывает ChildProperty->ParameterHandle->GetValue(AssetObject)
2272             Если (AssetObject)
2274               Если (MaterialEditorInstance->StoredBlendPreviews[Counter] == nullptr)
2276                 Записывает в MaterialEditorInstance->StoredBlendPreviews[Counter] значение (NewObject<UMaterialInstanceConstant>(MaterialEditorInstance, NAME_None))
2278               Объявляет — UMaterialInterface* EditedMaterial = Cast<UMaterialFunctionInterface>(AssetObject)->GetPreviewMaterial();
2279               Если (MaterialEditorInstance->StoredBlendPreviews[Counter] && MaterialEditorInstance->StoredBlendPreviews[Counter]->Parent != EditedMaterial)
2281                 Вызывает MaterialEditorInstance->StoredBlendPreviews[Counter]->SetParentEditorOnly(EditedMaterial)
2285             Вызывает LayerProperties.Last()->Children.Add(ChildProperty)
2287             Записывает в StackProperty значение MakeShared<FSortedParamData>()
2288             Записывает в StackProperty->StackDataType значение EStackDataType::Stack
2289             Записывает в StackProperty->Parameter значение Parameter
2290             Записывает в StackProperty->ParameterInfo.Index значение Counter
2291             Записывает в StackProperty->NodeKey значение FString::FromInt(StackProperty->ParameterInfo.Index)
2292             Вызывает LayerProperties.Add(StackProperty)
2294             Записывает в ChildProperty значение MakeShared<FSortedParamData>()
2295             Записывает в ChildProperty->StackDataType значение EStackDataType::Asset
2296             Записывает в ChildProperty->Parameter значение Parameter
2297             Записывает в ChildProperty->ParameterHandle значение LayerHandle->AsArray()->GetElement(Counter)
2298             Записывает в ChildProperty->ParameterNode значение Wrapper->GetGenerator()->FindTreeNode(ChildProperty->ParameterHandle)
2299             Записывает в ChildProperty->ParameterInfo.Index значение Counter
2300             Записывает в ChildProperty->ParameterInfo.Association значение EMaterialParameterAssociation::LayerParameter
2301             Записывает в ChildProperty->NodeKey значение FString::FromInt(ChildProperty->ParameterInfo.Index) + FString::FromInt(ChildProperty->ParameterInfo.Association)
2303             Объявляет — UObject* AssetObject = nullptr;
2304             Вызывает ChildProperty->ParameterHandle->GetValue(AssetObject)
2305             Если (AssetObject)
2307               Если (MaterialEditorInstance->StoredLayerPreviews[Counter] == nullptr)
2309                 Записывает в MaterialEditorInstance->StoredLayerPreviews[Counter] значение (NewObject<UMaterialInstanceConstant>(MaterialEditorInstance, NAME_None))
2311               Объявляет — UMaterialInterface* EditedMaterial = Cast<UMaterialFunctionInterface>(AssetObject)->GetPreviewMaterial();
2312               Если (MaterialEditorInstance->StoredLayerPreviews[Counter] && MaterialEditorInstance->StoredLayerPreviews[Counter]->Parent != EditedMaterial)
2314                 Вызывает MaterialEditorInstance->StoredLayerPreviews[Counter]->SetParentEditorOnly(EditedMaterial)
2318             Вызывает LayerProperties.Last()->Children.Add(ChildProperty)
2323     Иначе
2326       Если (!FMaterialPropertyHelpers::ShouldCreatePropertyRowForParameter(Parameter))
2328         Переходит к следующей итерации — continue;
2331       Объявляет — FUnsortedParamData NonLayerProperty;
2333       Записывает в NonLayerProperty.Parameter значение Parameter
2334       Записывает в NonLayerProperty.ParameterGroup значение ParameterGroup
2336       Вызывает DeferredSearches.Add(ParameterValueProperty)
2337       Записывает в NonLayerProperty.UnsortedName значение Parameter->ParameterInfo.Name
2339       Вызывает NonLayerProperties.Add(NonLayerProperty)
2344 Вызывает checkf(NonLayerProperties.Num() == DeferredSearches.Num(), TEXT("Internal inconsistency: number of node searches does not match the number of properties"))
2345 Объявляет — TArray<TSharedPtr<IDetailTreeNode>> DeferredResults = Wrapper->GetGenerator()->FindTreeNodes(DeferredSearches);
2346 Вызывает checkf(NonLayerProperties.Num() == DeferredResults.Num(), TEXT("Internal inconsistency: number of node search results does not match the number of properties"))
2348 Цикл — for (int Idx = 0, NumUnsorted = NonLayerProperties.Num(); Idx < NumUnsorted; ++Idx)
2350   Объявляет — FUnsortedParamData& NonLayerProperty = NonLayerProperties[Idx];
2351   Записывает в NonLayerProperty.ParameterNode значение DeferredResults[Idx]
2352   Записывает в NonLayerProperty.ParameterHandle значение NonLayerProperty.ParameterNode->CreatePropertyHandle()
2355 Вызывает DeferredResults.Empty()
2356 Вызывает DeferredSearches.Empty()
2358 Цикл — for (int32 LayerIdx = 0; LayerIdx < LayerProperties.Num(); LayerIdx++)
2360   Цикл — for (int32 ChildIdx = 0; ChildIdx < LayerProperties[LayerIdx]->Children.Num(); ChildIdx++)
2362     Вызывает ShowSubParameters(LayerProperties[LayerIdx]->Children[ChildIdx])
2366 Вызывает SetParentsExpansionState()
```

<a id="sym-1059702"></a>

## SMaterialLayersFunctionsMaterialTree::CreateThumbnailWidget

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.cpp, строка 2370 · function

```
TSharedRef<SWidget> SMaterialLayersFunctionsMaterialTree::CreateThumbnailWidget(EMaterialParameterAssociation InAssociation,int32 InIndex,float InThumbnailSize)
```

AST · строки 2370–2384

```
2372 Объявляет — UObject* ThumbnailObject = nullptr;
2373 Если (InAssociation == EMaterialParameterAssociation::LayerParameter)
2375   Записывает в ThumbnailObject значение MaterialEditorInstance->StoredLayerPreviews[InIndex]
2377 Иначе
2377   Если (InAssociation == EMaterialParameterAssociation::BlendParameter)
2379     Записывает в ThumbnailObject значение MaterialEditorInstance->StoredBlendPreviews[InIndex]
2381 Объявляет — const TSharedPtr<FAssetThumbnail> AssetThumbnail = MakeShareable(new FAssetThumbnail(ThumbnailObject, InThumbnailSize, InThumbnailSize, GetTreeThumbnailPool()));
2382 Объявляет — TSharedRef<SWidget> ThumbnailWidget = AssetThumbnail->MakeThumbnailWidget();
2383 Возвращает ThumbnailWidget
```

<a id="sym-1059703"></a>

## SMaterialLayersFunctionsMaterialTree::UpdateThumbnailMaterial

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.cpp, строка 2386 · function

```
void SMaterialLayersFunctionsMaterialTree::UpdateThumbnailMaterial(TEnumAsByte<EMaterialParameterAssociation> InAssociation,int32 InIndex,bool bAlterBlendIndex)
```

AST · строки 2386–2434

```
2389 Объявляет — TArray<TSharedPtr<FSortedParamData>> AssetChildren = LayerProperties[LayerProperties.Num() - 1 - InIndex]->Children;
2390 Объявляет — UMaterialInstanceConstant* MaterialToUpdate = nullptr;
2391 Объявляет — int32 ParameterIndex = InIndex;
2392 Если (InAssociation == EMaterialParameterAssociation::LayerParameter)
2394   Записывает в MaterialToUpdate значение MaterialEditorInstance->StoredLayerPreviews[ParameterIndex]
2396 Если (InAssociation == EMaterialParameterAssociation::BlendParameter)
2398   Если (bAlterBlendIndex)
2400     Операция — ParameterIndex--
2402   Записывает в MaterialToUpdate значение MaterialEditorInstance->StoredBlendPreviews[ParameterIndex]
2405 Объявляет — TArray<FEditorParameterGroup> ParameterGroups;
2406 Перебор — for (TSharedPtr<FSortedParamData> AssetChild : AssetChildren)
2408   Перебор — for (TSharedPtr<FSortedParamData> Group : AssetChild->Children)
2410     Если (Group->ParameterInfo.Association == InAssociation)
2412       Объявляет — FEditorParameterGroup DuplicatedGroup = FEditorParameterGroup();
2413       Записывает в DuplicatedGroup.GroupAssociation значение Group->Group.GroupAssociation
2414       Записывает в DuplicatedGroup.GroupName значение Group->Group.GroupName
2415       Записывает в DuplicatedGroup.GroupSortPriority значение Group->Group.GroupSortPriority
2416       Перебор — for (UDEditorParameterValue* Parameter : Group->Group.Parameters)
2418         Если (Parameter->ParameterInfo.Index == ParameterIndex)
2420           Вызывает DuplicatedGroup.Parameters.Add(Parameter)
2423       Вызывает ParameterGroups.Add(DuplicatedGroup)
2430 Если (MaterialToUpdate != nullptr)
2432   Вызывает FMaterialPropertyHelpers::TransitionAndCopyParameters(MaterialToUpdate, ParameterGroups, true)
```

<a id="sym-1059704"></a>

## SMaterialLayersFunctionsMaterialTree::ShowSubParameters

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.cpp, строка 2436 · function

```
void SMaterialLayersFunctionsMaterialTree::ShowSubParameters(TSharedPtr<FSortedParamData> ParentParameter)
```

AST · строки 2436–2504

```
2438 Перебор — for (FUnsortedParamData Property : NonLayerProperties)
2440   Объявляет — UDEditorParameterValue* Parameter = Property.Parameter;
2441   Если (Parameter->ParameterInfo.Index == ParentParameter->ParameterInfo.Index && Parameter->ParameterInfo.Association == ParentParameter->ParameterInfo.Association)
2444     Объявляет — FString GroupNodeKey = FString::FromInt(Parameter->ParameterInfo.Index) + FString::FromInt(Parameter->ParameterInfo.Association) + Property.ParameterGroup.GroupName.ToString();
2446     Объявляет — bool bAddNewGroup = true;
2447     Перебор — for (TSharedPtr<struct FSortedParamData> GroupChild : ParentParameter->Children)
2449       Если (GroupChild->NodeKey == GroupNodeKey)
2451         Записывает в bAddNewGroup значение false
2454     Если (bAddNewGroup)
2456       Объявляет — TSharedPtr<FSortedParamData> GroupProperty(new FSortedParamData());
2457       Записывает в GroupProperty->StackDataType значение EStackDataType::Group
2458       Записывает в GroupProperty->ParameterInfo.Index значение Parameter->ParameterInfo.Index
2459       Записывает в GroupProperty->ParameterInfo.Association значение Parameter->ParameterInfo.Association
2460       Записывает в GroupProperty->Group значение Property.ParameterGroup
2461       Записывает в GroupProperty->NodeKey значение GroupNodeKey
2463       Вызывает ParentParameter->Children.Add(GroupProperty)
2466     Объявляет — TSharedPtr<FSortedParamData> ChildProperty(new FSortedParamData());
2467     Записывает в ChildProperty->StackDataType значение EStackDataType::Property
2468     Записывает в ChildProperty->Parameter значение Parameter
2469     Записывает в ChildProperty->ParameterInfo.Index значение Parameter->ParameterInfo.Index
2470     Записывает в ChildProperty->ParameterInfo.Association значение Parameter->ParameterInfo.Association
2471     Записывает в ChildProperty->ParameterNode значение Property.ParameterNode
2472     Записывает в ChildProperty->PropertyName значение Property.UnsortedName
2473     Записывает в ChildProperty->NodeKey значение FString::FromInt(ChildProperty->ParameterInfo.Index) + FString::FromInt(ChildProperty->ParameterInfo.Association) + Property.ParameterGroup.GroupName.ToString() + Property.UnsortedName.ToString()
2476     Если (FMaterialPropertyHelpers::ShouldCreateChildPropertiesForParameter(Parameter))
2478       Объявляет — TArray<TSharedRef<IDetailTreeNode>> ParamChildren;
2479       Вызывает Property.ParameterNode->GetChildren(ParamChildren)
2480       Цикл — for (int32 ParamChildIdx = 0; ParamChildIdx < ParamChildren.Num(); ParamChildIdx++)
2482         Объявляет — TSharedPtr<FSortedParamData> ParamChildProperty(new FSortedParamData());
2483         Записывает в ParamChildProperty->StackDataType значение EStackDataType::PropertyChild
2484         Записывает в ParamChildProperty->ParameterNode значение ParamChildren[ParamChildIdx]
2485         Записывает в ParamChildProperty->ParameterHandle значение ParamChildProperty->ParameterNode->CreatePropertyHandle()
2486         Записывает в ParamChildProperty->ParameterInfo.Index значение Parameter->ParameterInfo.Index
2487         Записывает в ParamChildProperty->ParameterInfo.Association значение Parameter->ParameterInfo.Association
2488         Записывает в ParamChildProperty->Parameter значение ChildProperty->Parameter
2489         Вызывает ChildProperty->Children.Add(ParamChildProperty)
2492     Перебор — for (TSharedPtr<struct FSortedParamData> GroupChild : ParentParameter->Children)
2494       Если (GroupChild->Group.GroupName == Property.ParameterGroup.GroupName && GroupChild->ParameterInfo.Association == ChildProperty->ParameterInfo.Association && GroupChild->ParameterInfo.Index == ChildProperty->ParameterInfo.Index)
2498         Вызывает GroupChild->Children.Add(ChildProperty)
```

<a id="sym-1059705"></a>

## SMaterialLayersFunctionsMaterialWrapper::Refresh

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.cpp, строка 2506 · function

```
void SMaterialLayersFunctionsMaterialWrapper::Refresh()
```

AST · строки 2506–2558

```
2508 Записывает в LayerParameter значение nullptr
2509 Объявляет — TSharedPtr<SHorizontalBox> HeaderBox;
2510 Вызывает NestedTree->CreateGroupsWidget()
2511 Записывает в LayerParameter значение NestedTree->FunctionParameter
2513 Если (LayerParameter != nullptr)
2515   Операция — this->ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SAssignNew(HeaderBox, SHorizontalBox) + SHorizontalBox::Slot() .Padding(FMargin(3.0f, 1.0f)) .HAlign(HAlign_Left) .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("MaterialLayers", "Material Layers")) ] ] + SVerticalBox::Slot() .Padding(FMargin(0.0f)) [ NestedTree.ToSharedRef() ] ]
2539   Операция — HeaderBox->AddSlot() .FillWidth(1.0f) [ SNullWidget::NullWidget ]
2545 Иначе
2547   Операция — this->ChildSlot [ SNew(SBorder) .Padding(FMargin(10.0f)) .HAlign(HAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("AddLayerParameterPrompt", "Add a Material Attribute Layers parameter to see it here.")) ] ]
```

<a id="sym-1059706"></a>

## SMaterialLayersFunctionsMaterialWrapper::Construct

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.cpp, строка 2561 · function

```
void SMaterialLayersFunctionsMaterialWrapper::Construct(const FArguments & InArgs)
```

AST · строки 2561–2577

```
2563 Объявляет — TSharedPtr<IPropertyRowGenerator> InGenerator = InArgs._InGenerator;
2564 Записывает в Generator значение InGenerator
2567 Записывает в NestedTree значение SNew(SMaterialLayersFunctionsMaterialTree) .InMaterialEditorInstance(InArgs._InMaterialEditorInstance) .InWrapper(this)
2572 Записывает в LayerParameter значение NestedTree->FunctionParameter
2574 Записывает в MaterialEditorInstance значение InArgs._InMaterialEditorInstance
2575 Вызывает Refresh()
```

<a id="sym-1059707"></a>

## SMaterialLayersFunctionsMaterialWrapper::SetEditorInstance

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.cpp, строка 2579 · function

```
void SMaterialLayersFunctionsMaterialWrapper::SetEditorInstance(UMaterialEditorParameters * InMaterialEditorInstance)
```

AST · строки 2579–2583

```
2581 Записывает в NestedTree->MaterialEditorInstance значение dynamic_cast<UMaterialEditorPreviewParameters*>(InMaterialEditorInstance)
2582 Вызывает Refresh()
```

<a id="sym-1059708"></a>

## SMaterialLayersFunctionsMaterialWrapper::GetGenerator

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.cpp, строка 2586 · function

```
TSharedPtr<class IPropertyRowGenerator> SMaterialLayersFunctionsMaterialWrapper::GetGenerator()
```

Возвращает результат Generator.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2586–2589

```
2588 Возвращает Generator.Pin()
```

<a id="sym-1059709"></a>

## SMaterialLayersFunctionsInstanceTreeItem::SLATE_BEGIN_ARGS

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.h, строка 32 · function

```
SMaterialLayersFunctionsInstanceTreeItem::SLATE_BEGIN_ARGS(SMaterialLayersFunctionsInstanceTreeItem)
```

AST · строки 32–35

```
33 Инициализирует — : _StackParameterData(nullptr), _MaterialEditorInstance(nullptr)
35 Пустое тело функции.
```

<a id="sym-1059710"></a>

## SMaterialLayersFunctionsInstanceTreeItem::SLATE_ARGUMENT

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.h, строка 38 · prototype

```
SMaterialLayersFunctionsInstanceTreeItem::SLATE_ARGUMENT(TSharedPtr<FSortedParamData>,StackParameterData)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
The item content.
```

<a id="sym-1059711"></a>

## SMaterialLayersFunctionsInstanceTreeItem::GetBorderImage

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.h, строка 49 · prototype

```
const FSlateBrush * SMaterialLayersFunctionsInstanceTreeItem::GetBorderImage() const
```

[Разбор связанной реализации](symbols-1060.md#sym-1059641)

<a id="sym-1059712"></a>

## SMaterialLayersFunctionsInstanceTreeItem::GetOuterBackgroundColor

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.h, строка 51 · prototype

```
FSlateColor SMaterialLayersFunctionsInstanceTreeItem::GetOuterBackgroundColor(TSharedPtr<FSortedParamData> InParamData) const
```

[Разбор связанной реализации](symbols-1060.md#sym-1059642)

<a id="sym-1059713"></a>

## SMaterialLayersFunctionsInstanceTreeItem::RefreshOnRowChange

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.h, строка 54 · prototype

```
void SMaterialLayersFunctionsInstanceTreeItem::RefreshOnRowChange(const FAssetData & AssetData,SMaterialLayersFunctionsInstanceTree * InTree)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059643)

<a id="sym-1059714"></a>

## SMaterialLayersFunctionsInstanceTreeItem::GetFilterState

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.h, строка 55 · prototype

```
bool SMaterialLayersFunctionsInstanceTreeItem::GetFilterState(SMaterialLayersFunctionsInstanceTree * InTree,TSharedPtr<FSortedParamData> InStackData) const
```

[Разбор связанной реализации](symbols-1060.md#sym-1059644)

<a id="sym-1059715"></a>

## SMaterialLayersFunctionsInstanceTreeItem::FilterClicked

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.h, строка 56 · prototype

```
void SMaterialLayersFunctionsInstanceTreeItem::FilterClicked(const ECheckBoxState NewCheckedState,SMaterialLayersFunctionsInstanceTree * InTree,TSharedPtr<FSortedParamData> InStackData)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059645)

<a id="sym-1059716"></a>

## SMaterialLayersFunctionsInstanceTreeItem::GetFilterChecked

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.h, строка 57 · prototype

```
ECheckBoxState SMaterialLayersFunctionsInstanceTreeItem::GetFilterChecked(SMaterialLayersFunctionsInstanceTree * InTree,TSharedPtr<FSortedParamData> InStackData) const
```

[Разбор связанной реализации](symbols-1060.md#sym-1059646)

<a id="sym-1059717"></a>

## SMaterialLayersFunctionsInstanceTreeItem::GetLayerName

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.h, строка 58 · prototype

```
FText SMaterialLayersFunctionsInstanceTreeItem::GetLayerName(SMaterialLayersFunctionsInstanceTree * InTree,int32 Counter) const
```

[Разбор связанной реализации](symbols-1060.md#sym-1059647)

<a id="sym-1059718"></a>

## SMaterialLayersFunctionsInstanceTreeItem::OnNameChanged

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.h, строка 59 · prototype

```
void SMaterialLayersFunctionsInstanceTreeItem::OnNameChanged(const FText & InText,ETextCommit::Type CommitInfo,SMaterialLayersFunctionsInstanceTree * InTree,int32 Counter)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059648)

<a id="sym-1059719"></a>

## SMaterialLayersFunctionsInstanceTreeItem::OnLayerDragEnter

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.h, строка 62 · function

```
void SMaterialLayersFunctionsInstanceTreeItem::OnLayerDragEnter(const FDragDropEvent & DragDropEvent)
```

AST · строки 62–68

```
64 Если (StackParameterData->ParameterInfo.Index != 0)
66   Записывает в bIsHoveredDragTarget значение true
```

<a id="sym-1059720"></a>

## SMaterialLayersFunctionsInstanceTreeItem::OnLayerDragLeave

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.h, строка 70 · function

```
void SMaterialLayersFunctionsInstanceTreeItem::OnLayerDragLeave(const FDragDropEvent & DragDropEvent)
```

Выполняет присваивание bIsHoveredDragTarget из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 70–73

```
72 Записывает в bIsHoveredDragTarget значение false
```

<a id="sym-1059721"></a>

## SMaterialLayersFunctionsInstanceTreeItem::OnLayerDragDetected

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.h, строка 75 · function

```
void SMaterialLayersFunctionsInstanceTreeItem::OnLayerDragDetected()
```

Выполняет присваивание bIsBeingDragged из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 75–78

```
77 Записывает в bIsBeingDragged значение true
```

<a id="sym-1059722"></a>

## SMaterialLayersFunctionsInstanceTreeItem::OnLayerDrop

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.h, строка 80 · prototype

```
FReply SMaterialLayersFunctionsInstanceTreeItem::OnLayerDrop(const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059649)

<a id="sym-1059723"></a>

## SMaterialLayersFunctionsInstanceTreeItem::OnOverrideParameter

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.h, строка 81 · prototype

```
void SMaterialLayersFunctionsInstanceTreeItem::OnOverrideParameter(bool NewValue,class UDEditorParameterValue * Parameter)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059653)

<a id="sym-1059724"></a>

## SMaterialLayersFunctionsInstanceTreeItem::OnOverrideParameter

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.h, строка 82 · prototype

```
void SMaterialLayersFunctionsInstanceTreeItem::OnOverrideParameter(bool NewValue,TObjectPtr<UDEditorParameterValue> Parameter)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059654)

<a id="sym-1059725"></a>

## SMaterialLayersFunctionsInstanceTreeItem::Construct

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.h, строка 88 · prototype

```
void SMaterialLayersFunctionsInstanceTreeItem::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059655)

Комментарий исходника

```
Construct the widget

@param InArgs   A declaration from which to construct the widget
```

<a id="sym-1059726"></a>

## SMaterialLayersFunctionsInstanceTreeItem::GetInstancePath

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.h, строка 97 · prototype

```
FString SMaterialLayersFunctionsInstanceTreeItem::GetInstancePath(SMaterialLayersFunctionsInstanceTree * InTree) const
```

[Разбор связанной реализации](symbols-1060.md#sym-1059657)

<a id="sym-1059727"></a>

## SMaterialLayersFunctionsWrapper::SetEditorInstance

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.h, строка 103 · prototype

```
void SMaterialLayersFunctionsWrapper::SetEditorInstance(UMaterialEditorParameters * InMaterialEditorInstance)
```

Явное объявление · строки 103–103

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1059728"></a>

## SMaterialLayersFunctionsWrapper::Refresh

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.h, строка 104 · prototype

```
void SMaterialLayersFunctionsWrapper::Refresh()
```

Явное объявление · строки 104–104

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1059729"></a>

## SMaterialLayersFunctionsInstanceWrapper::SLATE_BEGIN_ARGS

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.h, строка 111 · function

```
SMaterialLayersFunctionsInstanceWrapper::SLATE_BEGIN_ARGS(SMaterialLayersFunctionsInstanceWrapper)
```

AST · строки 111–116

```
112 Инициализирует — : _InMaterialEditorInstance(nullptr), _InGenerator(nullptr), _InShowHiddenDelegate(), _InNotifyHook(nullptr)
116 Пустое тело функции.
```

<a id="sym-1059730"></a>

## SMaterialLayersFunctionsInstanceWrapper::SLATE_ARGUMENT

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.h, строка 118 · prototype

```
SMaterialLayersFunctionsInstanceWrapper::SLATE_ARGUMENT(UMaterialEditorParameters *,InMaterialEditorInstance)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1059731"></a>

## SMaterialLayersFunctionsInstanceWrapper::SetEditorInstance

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.h, строка 125 · prototype

```
void SMaterialLayersFunctionsInstanceWrapper::SetEditorInstance(UMaterialEditorParameters * InMaterialEditorInstance)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059687)

<a id="sym-1059732"></a>

## SMaterialLayersFunctionsInstanceWrapper::Refresh

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.h, строка 126 · prototype

```
void SMaterialLayersFunctionsInstanceWrapper::Refresh()
```

[Разбор связанной реализации](symbols-1060.md#sym-1059681)

<a id="sym-1059733"></a>

## SMaterialLayersFunctionsInstanceWrapper::HasLayers

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.h, строка 127 · prototype

```
bool SMaterialLayersFunctionsInstanceWrapper::HasLayers() const
```

[Разбор связанной реализации](symbols-1060.md#sym-1059685)

<a id="sym-1059734"></a>

## SMaterialLayersFunctionsInstanceWrapper::GetGenerator

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.h, строка 129 · prototype

```
TSharedPtr<class IPropertyRowGenerator> SMaterialLayersFunctionsInstanceWrapper::GetGenerator()
```

[Разбор связанной реализации](symbols-1060.md#sym-1059688)

<a id="sym-1059735"></a>

## SMaterialLayersTree::CreateGroupsWidget

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.h, строка 145 · prototype

```
void SMaterialLayersTree::CreateGroupsWidget()
```

Явное объявление · строки 145–145

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1059736"></a>

## SMaterialLayersTree::GetFunctionParameter

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.h, строка 146 · prototype

```
TWeakObjectPtr<class UDEditorParameterValue> SMaterialLayersTree::GetFunctionParameter()
```

Явное объявление · строки 146–146

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1059737"></a>

## SMaterialLayersTree::GetTreeThumbnailPool

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.h, строка 147 · prototype

```
TSharedPtr<class FAssetThumbnailPool> SMaterialLayersTree::GetTreeThumbnailPool()
```

Явное объявление · строки 147–147

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1059738"></a>

## SMaterialLayersTree::GetRelinkLayersToParentVisibility

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.h, строка 148 · prototype

```
EVisibility SMaterialLayersTree::GetRelinkLayersToParentVisibility() const
```

Явное объявление · строки 148–148

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1059739"></a>

## SMaterialLayersTree::RelinkLayersToParent

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.h, строка 149 · prototype

```
FReply SMaterialLayersTree::RelinkLayersToParent()
```

Явное объявление · строки 149–149

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1059740"></a>

## SMaterialLayersTree::SetMaterialEditorInstance

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.h, строка 150 · prototype

```
void SMaterialLayersTree::SetMaterialEditorInstance(UMaterialEditorParameters * InMaterialEditorInstance)
```

Явное объявление · строки 150–150

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1059741"></a>

## SMaterialLayersTree::UpdateThumbnailMaterial

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.h, строка 151 · prototype

```
void SMaterialLayersTree::UpdateThumbnailMaterial(TEnumAsByte<EMaterialParameterAssociation> InAssociation,int32 InIndex,bool bAlterBlendIndex=false)
```

Явное объявление · строки 151–151

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1059742"></a>

## SMaterialLayersTree::CollectAssetStackItemsRecursively

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.h, строка 152 · function

```
void SMaterialLayersTree::CollectAssetStackItemsRecursively(TSharedPtr<FSortedParamData> Item,TArray<TSharedPtr<FSortedParamData>> & OutGroupsContainer,TArray<uint32> & OutNodeIdsContainer)
```

AST · строки 152–152

```
152 Пустое тело функции.
```

<a id="sym-1059743"></a>

## SMaterialLayersTree::AddRootNodeLayer

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.h, строка 153 · function

```
void SMaterialLayersTree::AddRootNodeLayer()
```

AST · строки 153–153

```
153 Пустое тело функции.
```

<a id="sym-1059744"></a>

## SMaterialLayersFunctionsInstanceTree::SLATE_BEGIN_ARGS

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.h, строка 159 · function

```
SMaterialLayersFunctionsInstanceTree::SLATE_BEGIN_ARGS(SMaterialLayersFunctionsInstanceTree)
```

AST · строки 159–162

```
160 Инициализирует — : _InMaterialEditorInstance(nullptr) , _InNotifyHook(nullptr)
162 Пустое тело функции.
```

<a id="sym-1059745"></a>

## SMaterialLayersFunctionsInstanceTree::SLATE_ARGUMENT

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.h, строка 164 · prototype

```
SMaterialLayersFunctionsInstanceTree::SLATE_ARGUMENT(UMaterialEditorInstanceConstant *,InMaterialEditorInstance)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1059746"></a>

## SMaterialLayersFunctionsInstanceTree::OnGenerateRowMaterialLayersFunctionsTreeView

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.h, строка 172 · prototype

```
TSharedRef<ITableRow> SMaterialLayersFunctionsInstanceTree::OnGenerateRowMaterialLayersFunctionsTreeView(TSharedPtr<FSortedParamData> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059659)

<a id="sym-1059747"></a>

## SMaterialLayersFunctionsInstanceTree::OnGetChildrenMaterialLayersFunctionsTreeView

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.h, строка 173 · prototype

```
void SMaterialLayersFunctionsInstanceTree::OnGetChildrenMaterialLayersFunctionsTreeView(TSharedPtr<FSortedParamData> InParent,TArray<TSharedPtr<FSortedParamData>> & OutChildren)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059660)

<a id="sym-1059748"></a>

## SMaterialLayersFunctionsInstanceTree::OnExpansionChanged

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.h, строка 174 · prototype

```
void SMaterialLayersFunctionsInstanceTree::OnExpansionChanged(TSharedPtr<FSortedParamData> Item,bool bIsExpanded)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059661)

<a id="sym-1059749"></a>

## SMaterialLayersFunctionsInstanceTree::SetParentsExpansionState

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.h, строка 175 · prototype

```
void SMaterialLayersFunctionsInstanceTree::SetParentsExpansionState()
```

[Разбор связанной реализации](symbols-1060.md#sym-1059662)

<a id="sym-1059750"></a>

## SMaterialLayersFunctionsInstanceTree::ShowHiddenValues

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.h, строка 177 · function

```
void SMaterialLayersFunctionsInstanceTree::ShowHiddenValues(bool & bShowHiddenParameters)
```

Выполняет присваивание bShowHiddenParameters из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 177–177

```
177 Записывает в bShowHiddenParameters значение true
```

<a id="sym-1059751"></a>

## SMaterialLayersFunctionsInstanceTree::RefreshOnAssetChange

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.h, строка 181 · prototype

```
void SMaterialLayersFunctionsInstanceTree::RefreshOnAssetChange(const struct FAssetData & InAssetData,int32 Index,EMaterialParameterAssociation MaterialType)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059663)

<a id="sym-1059752"></a>

## SMaterialLayersFunctionsInstanceTree::ResetAssetToDefault

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.h, строка 182 · prototype

```
void SMaterialLayersFunctionsInstanceTree::ResetAssetToDefault(TSharedPtr<FSortedParamData> InData)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059664)

<a id="sym-1059753"></a>

## SMaterialLayersFunctionsInstanceTree::AddLayer

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.h, строка 183 · prototype

```
void SMaterialLayersFunctionsInstanceTree::AddLayer()
```

[Разбор связанной реализации](symbols-1060.md#sym-1059665)

<a id="sym-1059754"></a>

## SMaterialLayersFunctionsInstanceTree::AddRootNodeLayer

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.h, строка 184 · function

```
void SMaterialLayersFunctionsInstanceTree::AddRootNodeLayer()
```

Передаёт управление AddLayer без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 184–184

```
184 Вызывает AddLayer()
```

<a id="sym-1059755"></a>

## SMaterialLayersFunctionsInstanceTree::RemoveLayer

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.h, строка 185 · prototype

```
void SMaterialLayersFunctionsInstanceTree::RemoveLayer(int32 Index)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059666)

<a id="sym-1059756"></a>

## SMaterialLayersFunctionsInstanceTree::UnlinkLayer

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.h, строка 186 · prototype

```
FReply SMaterialLayersFunctionsInstanceTree::UnlinkLayer(int32 Index)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059667)

<a id="sym-1059757"></a>

## SMaterialLayersFunctionsInstanceTree::RelinkLayersToParent

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.h, строка 187 · prototype

```
FReply SMaterialLayersFunctionsInstanceTree::RelinkLayersToParent()
```

[Разбор связанной реализации](symbols-1060.md#sym-1059668)

<a id="sym-1059758"></a>

## SMaterialLayersFunctionsInstanceTree::GetUnlinkLayerVisibility

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.h, строка 188 · prototype

```
EVisibility SMaterialLayersFunctionsInstanceTree::GetUnlinkLayerVisibility(int32 Index) const
```

[Разбор связанной реализации](symbols-1060.md#sym-1059669)

<a id="sym-1059759"></a>

## SMaterialLayersFunctionsInstanceTree::GetRelinkLayersToParentVisibility

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.h, строка 189 · prototype

```
EVisibility SMaterialLayersFunctionsInstanceTree::GetRelinkLayersToParentVisibility() const
```

[Разбор связанной реализации](symbols-1060.md#sym-1059670)

<a id="sym-1059760"></a>

## SMaterialLayersFunctionsInstanceTree::SetMaterialEditorInstance

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.h, строка 190 · function

```
void SMaterialLayersFunctionsInstanceTree::SetMaterialEditorInstance(UMaterialEditorParameters * InMaterialEditorInstance)
```

AST · строки 190–190

```
190 Записывает в MaterialEditorInstance значение Cast<UMaterialEditorInstanceConstant>(InMaterialEditorInstance)
```

<a id="sym-1059761"></a>

## SMaterialLayersFunctionsInstanceTree::ToggleLayerVisibility

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.h, строка 191 · prototype

```
FReply SMaterialLayersFunctionsInstanceTree::ToggleLayerVisibility(int32 Index)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059671)

<a id="sym-1059762"></a>

## SMaterialLayersFunctionsInstanceTree::GetTreeThumbnailPool

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.h, строка 192 · prototype

```
TSharedPtr<class FAssetThumbnailPool> SMaterialLayersFunctionsInstanceTree::GetTreeThumbnailPool()
```

[Разбор связанной реализации](symbols-1060.md#sym-1059672)

<a id="sym-1059763"></a>

## SMaterialLayersFunctionsInstanceTree::CreateGroupsWidget

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.h, строка 198 · prototype

```
void SMaterialLayersFunctionsInstanceTree::CreateGroupsWidget()
```

[Разбор связанной реализации](symbols-1060.md#sym-1059674)

Комментарий исходника

```
Builds the custom parameter groups category
```

<a id="sym-1059764"></a>

## SMaterialLayersFunctionsInstanceTree::GetFunctionParameter

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.h, строка 199 · function

```
TWeakObjectPtr<class UDEditorParameterValue> SMaterialLayersFunctionsInstanceTree::GetFunctionParameter()
```

AST · строки 199–199

```
199 Возвращает FunctionParameter
```

<a id="sym-1059765"></a>

## SMaterialLayersFunctionsInstanceTree::IsLayerVisible

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.h, строка 201 · prototype

```
bool SMaterialLayersFunctionsInstanceTree::IsLayerVisible(int32 Index) const
```

[Разбор связанной реализации](symbols-1060.md#sym-1059676)

<a id="sym-1059766"></a>

## SMaterialLayersFunctionsInstanceTree::GetWrapper

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.h, строка 203 · function

```
SMaterialLayersFunctionsInstanceWrapper * SMaterialLayersFunctionsInstanceTree::GetWrapper()
```

AST · строки 203–203

```
203 Возвращает Wrapper
```

<a id="sym-1059767"></a>

## SMaterialLayersFunctionsInstanceTree::CreateThumbnailWidget

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.h, строка 207 · prototype

```
TSharedRef<SWidget> SMaterialLayersFunctionsInstanceTree::CreateThumbnailWidget(EMaterialParameterAssociation InAssociation,int32 InIndex,float InThumbnailSize)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059677)

<a id="sym-1059768"></a>

## SMaterialLayersFunctionsInstanceTree::UpdateThumbnailMaterial

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.h, строка 208 · prototype

```
void SMaterialLayersFunctionsInstanceTree::UpdateThumbnailMaterial(TEnumAsByte<EMaterialParameterAssociation> InAssociation,int32 InIndex,bool bAlterBlendIndex=false)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059678)

<a id="sym-1059769"></a>

## SMaterialLayersFunctionsInstanceTree::OnThumbnailDoubleClick

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.h, строка 209 · prototype

```
FReply SMaterialLayersFunctionsInstanceTree::OnThumbnailDoubleClick(const FGeometry & Geometry,const FPointerEvent & MouseEvent,EMaterialParameterAssociation InAssociation,int32 InIndex)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059679)

<a id="sym-1059770"></a>

## SMaterialLayersFunctionsInstanceTree::IsOverriddenExpression

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.h, строка 210 · prototype

```
bool SMaterialLayersFunctionsInstanceTree::IsOverriddenExpression(class UDEditorParameterValue * Parameter,int32 InIndex)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059650)

<a id="sym-1059771"></a>

## SMaterialLayersFunctionsInstanceTree::IsOverriddenExpression

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.h, строка 211 · prototype

```
bool SMaterialLayersFunctionsInstanceTree::IsOverriddenExpression(TObjectPtr<UDEditorParameterValue> Parameter,int32 InIndex)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059651)

<a id="sym-1059772"></a>

## SMaterialLayersFunctionsInstanceTree::GetShowHiddenDelegate

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.h, строка 213 · prototype

```
FGetShowHiddenParameters SMaterialLayersFunctionsInstanceTree::GetShowHiddenDelegate() const
```

[Разбор связанной реализации](symbols-1060.md#sym-1059652)

<a id="sym-1059773"></a>

## SMaterialLayersFunctionsInstanceTree::ShowSubParameters

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.h, строка 216 · prototype

```
void SMaterialLayersFunctionsInstanceTree::ShowSubParameters(TSharedPtr<FSortedParamData> ParentParameter)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059680)

<a id="sym-1059774"></a>

## SMaterialLayersFunctionsMaterialTreeItem::SLATE_BEGIN_ARGS

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.h, строка 245 · function

```
SMaterialLayersFunctionsMaterialTreeItem::SLATE_BEGIN_ARGS(SMaterialLayersFunctionsMaterialTreeItem)
```

AST · строки 245–248

```
246 Инициализирует — : _StackParameterData(nullptr), _MaterialEditorInstance(nullptr)
248 Пустое тело функции.
```

<a id="sym-1059775"></a>

## SMaterialLayersFunctionsMaterialTreeItem::SLATE_ARGUMENT

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.h, строка 251 · prototype

```
SMaterialLayersFunctionsMaterialTreeItem::SLATE_ARGUMENT(TSharedPtr<FSortedParamData>,StackParameterData)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
The item content.
```

<a id="sym-1059776"></a>

## SMaterialLayersFunctionsMaterialTreeItem::GetBorderImage

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.h, строка 261 · prototype

```
const FSlateBrush * SMaterialLayersFunctionsMaterialTreeItem::GetBorderImage() const
```

[Разбор связанной реализации](symbols-1060.md#sym-1059689)

<a id="sym-1059777"></a>

## SMaterialLayersFunctionsMaterialTreeItem::GetOuterBackgroundColor

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.h, строка 263 · prototype

```
FSlateColor SMaterialLayersFunctionsMaterialTreeItem::GetOuterBackgroundColor(TSharedPtr<FSortedParamData> InParamData) const
```

[Разбор связанной реализации](symbols-1060.md#sym-1059690)

<a id="sym-1059778"></a>

## SMaterialLayersFunctionsMaterialTreeItem::RefreshOnRowChange

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.h, строка 266 · prototype

```
void SMaterialLayersFunctionsMaterialTreeItem::RefreshOnRowChange(const FAssetData & AssetData,SMaterialLayersFunctionsMaterialTree * InTree)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059691)

<a id="sym-1059779"></a>

## SMaterialLayersFunctionsMaterialTreeItem::GetLayerName

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.h, строка 267 · prototype

```
FText SMaterialLayersFunctionsMaterialTreeItem::GetLayerName(SMaterialLayersFunctionsMaterialTree * InTree,int32 Counter) const
```

[Разбор связанной реализации](symbols-1060.md#sym-1059692)

<a id="sym-1059780"></a>

## SMaterialLayersFunctionsMaterialTreeItem::Construct

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.h, строка 274 · prototype

```
void SMaterialLayersFunctionsMaterialTreeItem::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059693)

Комментарий исходника

```
Construct the widget

@param InArgs   A declaration from which to construct the widget
```

<a id="sym-1059781"></a>

## SMaterialLayersFunctionsMaterialTreeItem::GetInstancePath

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.h, строка 283 · prototype

```
FString SMaterialLayersFunctionsMaterialTreeItem::GetInstancePath(SMaterialLayersFunctionsMaterialTree * InTree) const
```

[Разбор связанной реализации](symbols-1060.md#sym-1059694)

<a id="sym-1059782"></a>

## SMaterialLayersFunctionsMaterialWrapper::SLATE_BEGIN_ARGS

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.h, строка 289 · function

```
SMaterialLayersFunctionsMaterialWrapper::SLATE_BEGIN_ARGS(SMaterialLayersFunctionsMaterialWrapper)
```

AST · строки 289–292

```
290 Инициализирует — : _InMaterialEditorInstance(nullptr) , _InGenerator()
292 Пустое тело функции.
```

<a id="sym-1059783"></a>

## SMaterialLayersFunctionsMaterialWrapper::SLATE_ARGUMENT

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.h, строка 294 · prototype

```
SMaterialLayersFunctionsMaterialWrapper::SLATE_ARGUMENT(UMaterialEditorPreviewParameters *,InMaterialEditorInstance)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1059784"></a>

## SMaterialLayersFunctionsMaterialWrapper::Construct

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.h, строка 299 · prototype

```
void SMaterialLayersFunctionsMaterialWrapper::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059706)

<a id="sym-1059785"></a>

## SMaterialLayersFunctionsMaterialWrapper::SetEditorInstance

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.h, строка 300 · prototype

```
void SMaterialLayersFunctionsMaterialWrapper::SetEditorInstance(UMaterialEditorParameters * InMaterialEditorInstance)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059707)

<a id="sym-1059786"></a>

## SMaterialLayersFunctionsMaterialWrapper::GetGenerator

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.h, строка 301 · prototype

```
TSharedPtr<class IPropertyRowGenerator> SMaterialLayersFunctionsMaterialWrapper::GetGenerator()
```

[Разбор связанной реализации](symbols-1060.md#sym-1059708)

<a id="sym-1059787"></a>

## SMaterialLayersFunctionsMaterialTree::SLATE_BEGIN_ARGS

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.h, строка 314 · function

```
SMaterialLayersFunctionsMaterialTree::SLATE_BEGIN_ARGS(SMaterialLayersFunctionsMaterialTree)
```

AST · строки 314–316

```
315 Инициализирует — : _InMaterialEditorInstance(nullptr)
316 Пустое тело функции.
```

<a id="sym-1059788"></a>

## SMaterialLayersFunctionsMaterialTree::SLATE_ARGUMENT

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.h, строка 318 · prototype

```
SMaterialLayersFunctionsMaterialTree::SLATE_ARGUMENT(UMaterialEditorPreviewParameters *,InMaterialEditorInstance)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1059789"></a>

## SMaterialLayersFunctionsMaterialTree::OnGenerateRowMaterialLayersFunctionsTreeView

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.h, строка 324 · prototype

```
TSharedRef<ITableRow> SMaterialLayersFunctionsMaterialTree::OnGenerateRowMaterialLayersFunctionsTreeView(TSharedPtr<FSortedParamData> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059696)

<a id="sym-1059790"></a>

## SMaterialLayersFunctionsMaterialTree::OnGetChildrenMaterialLayersFunctionsTreeView

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.h, строка 325 · prototype

```
void SMaterialLayersFunctionsMaterialTree::OnGetChildrenMaterialLayersFunctionsTreeView(TSharedPtr<FSortedParamData> InParent,TArray<TSharedPtr<FSortedParamData>> & OutChildren)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059697)

<a id="sym-1059791"></a>

## SMaterialLayersFunctionsMaterialTree::OnExpansionChanged

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.h, строка 326 · prototype

```
void SMaterialLayersFunctionsMaterialTree::OnExpansionChanged(TSharedPtr<FSortedParamData> Item,bool bIsExpanded)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059698)

<a id="sym-1059792"></a>

## SMaterialLayersFunctionsMaterialTree::SetParentsExpansionState

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.h, строка 327 · prototype

```
void SMaterialLayersFunctionsMaterialTree::SetParentsExpansionState()
```

[Разбор связанной реализации](symbols-1060.md#sym-1059699)

<a id="sym-1059793"></a>

## SMaterialLayersFunctionsMaterialTree::ShowHiddenValues

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.h, строка 328 · function

```
void SMaterialLayersFunctionsMaterialTree::ShowHiddenValues(bool & bShowHiddenParameters)
```

Выполняет присваивание bShowHiddenParameters из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 328–328

```
328 Записывает в bShowHiddenParameters значение true
```

<a id="sym-1059794"></a>

## SMaterialLayersFunctionsMaterialTree::GetTreeThumbnailPool

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.h, строка 332 · prototype

```
TSharedPtr<class FAssetThumbnailPool> SMaterialLayersFunctionsMaterialTree::GetTreeThumbnailPool()
```

[Разбор связанной реализации](symbols-1060.md#sym-1059700)

<a id="sym-1059795"></a>

## SMaterialLayersFunctionsMaterialTree::CreateGroupsWidget

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.h, строка 338 · prototype

```
void SMaterialLayersFunctionsMaterialTree::CreateGroupsWidget()
```

[Разбор связанной реализации](symbols-1060.md#sym-1059701)

Комментарий исходника

```
Builds the custom parameter groups category
```

<a id="sym-1059796"></a>

## SMaterialLayersFunctionsMaterialTree::GetWrapper

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.h, строка 340 · function

```
SMaterialLayersFunctionsMaterialWrapper * SMaterialLayersFunctionsMaterialTree::GetWrapper()
```

AST · строки 340–340

```
340 Возвращает Wrapper
```

<a id="sym-1059797"></a>

## SMaterialLayersFunctionsMaterialTree::CreateThumbnailWidget

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.h, строка 342 · prototype

```
TSharedRef<SWidget> SMaterialLayersFunctionsMaterialTree::CreateThumbnailWidget(EMaterialParameterAssociation InAssociation,int32 InIndex,float InThumbnailSize)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059702)

<a id="sym-1059798"></a>

## SMaterialLayersFunctionsMaterialTree::UpdateThumbnailMaterial

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.h, строка 343 · prototype

```
void SMaterialLayersFunctionsMaterialTree::UpdateThumbnailMaterial(TEnumAsByte<EMaterialParameterAssociation> InAssociation,int32 InIndex,bool bAlterBlendIndex=false)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059703)

<a id="sym-1059799"></a>

## SMaterialLayersFunctionsMaterialTree::ShowSubParameters

Source/Editor/MaterialEditor/Private/SMaterialLayersFunctionsTree.h, строка 346 · prototype

```
void SMaterialLayersFunctionsMaterialTree::ShowSubParameters(TSharedPtr<FSortedParamData> ParentParameter)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059704)

<a id="sym-1059800"></a>

## SMaterialNamedRerouteItem::Construct

Source/Editor/MaterialEditor/Private/SMaterialNamedReroutesPanel.cpp, строка 18 · function

```
void SMaterialNamedRerouteItem::Construct(const FArguments & InArgs,FCreateWidgetForActionData * const InCreateData)
```

AST · строки 18–60

```
20 Вызывает check(InCreateData->Action.IsValid())
22 Записывает в ActionPtr значение InCreateData->Action
25 Объявляет — FLinearColor SwatchColor = FLinearColor::White;
26 Если (InCreateData->Action->GetTypeId() == FMaterialGraphSchemaAction_NewNamedRerouteUsage::StaticGetTypeId())
28   Объявляет — const TSharedPtr<FMaterialGraphSchemaAction_NewNamedRerouteUsage> RerouteAction = StaticCastSharedPtr<FMaterialGraphSchemaAction_NewNamedRerouteUsage>(InCreateData->Action);
29   Если (RerouteAction->Declaration)
31     Записывает в SwatchColor значение RerouteAction->Declaration->NodeColor
35 Объявляет — TSharedRef<SWidget> NameSlotWidget = CreateTextSlotWidget(InCreateData, false);
37 Операция — this->ChildSlot [ SNew(SHorizontalBox) // Color swatch +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(2, 0) [ SNew(SColorBlock) .Color(SwatchColor) .Size(FVector2D(12.0f, 12.0f)) .CornerRadius(FVector4(2.0f, 2.0f, 2.0f, 2.0f)) ] // Name slot +SHorizontalBox::Slot() .FillWidth(1.f) .VAlign(VAlign_Center) .Padding(3, 0) [ NameSlotWidget ] ]
```

<a id="sym-1059801"></a>

## SMaterialNamedRerouteItem::GetItemTooltip

Source/Editor/MaterialEditor/Private/SMaterialNamedReroutesPanel.cpp, строка 62 · function

```
FText SMaterialNamedRerouteItem::GetItemTooltip() const
```

AST · строки 62–65

```
64 Возвращает ActionPtr.IsValid() ? ActionPtr.Pin()->GetTooltipDescription() : FText::GetEmpty()
```

<a id="sym-1059802"></a>

## SMaterialNamedReroutesPanel::Construct

Source/Editor/MaterialEditor/Private/SMaterialNamedReroutesPanel.cpp, строка 70 · function

```
void SMaterialNamedReroutesPanel::Construct(const FArguments & InArgs,TWeakPtr<FMaterialEditor> InMaterialEditorPtr)
```

AST · строки 70–93

```
72 Записывает в MaterialEditorPtr значение InMaterialEditorPtr
74 Операция — this->ChildSlot [ SNew(SBorder) .Padding(2.0f) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SVerticalBox) +SVerticalBox::Slot() [ SAssignNew(GraphActionMenu, SGraphActionMenu) .OnActionDragged(this, &SMaterialNamedReroutesPanel::OnActionDragged) .OnCreateWidgetForAction(this, &SMaterialNamedReroutesPanel::OnCreateWidgetForAction) .OnCollectAllActions(this, &SMaterialNamedReroutesPanel::CollectAllActions) .OnActionDoubleClicked(this, &SMaterialNamedReroutesPanel::OnActionDoubleClicked) .OnContextMenuOpening(this, &SMaterialNamedReroutesPanel::OnContextMenuOpening) .AutoExpandActionMenu(true) ] ] ]
```

<a id="sym-1059803"></a>

## SMaterialNamedReroutesPanel::OnCreateWidgetForAction

Source/Editor/MaterialEditor/Private/SMaterialNamedReroutesPanel.cpp, строка 95 · function

```
TSharedRef<SWidget> SMaterialNamedReroutesPanel::OnCreateWidgetForAction(FCreateWidgetForActionData * const InCreateData)
```

Возвращает результат SNew с аргументами SMaterialNamedRerouteItem, InCreateData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–98

```
97 Возвращает SNew(SMaterialNamedRerouteItem, InCreateData)
```

<a id="sym-1059804"></a>

## SMaterialNamedReroutesPanel::CollectAllActions

Source/Editor/MaterialEditor/Private/SMaterialNamedReroutesPanel.cpp, строка 100 · function

```
void SMaterialNamedReroutesPanel::CollectAllActions(FGraphActionListBuilderBase & OutAllActions)
```

AST · строки 100–115

```
102 Объявляет — TSharedPtr<FMaterialEditor> MaterialEditor = MaterialEditorPtr.Pin();
103 Если (!MaterialEditor.IsValid())
105   Завершает вызов без значения
108 Объявляет — UMaterial* Material = MaterialEditor->Material;
109 Если (!Material || !Material->MaterialGraph)
111   Завершает вызов без значения
114 Вызывает UMaterialGraphSchema::GetNamedRerouteActionsForGraph(OutAllActions, Material->MaterialGraph)
```

<a id="sym-1059805"></a>

## SMaterialNamedReroutesPanel::OnActionDoubleClicked

Source/Editor/MaterialEditor/Private/SMaterialNamedReroutesPanel.cpp, строка 117 · function

```
void SMaterialNamedReroutesPanel::OnActionDoubleClicked(const TArray<TSharedPtr<FEdGraphSchemaAction>> & InActions)
```

AST · строки 117–136

```
119 Объявляет — TSharedPtr<FMaterialEditor> MaterialEditor = MaterialEditorPtr.Pin();
120 Если (!MaterialEditor.IsValid())
122   Завершает вызов без значения
125 Перебор — for (const TSharedPtr<FEdGraphSchemaAction>& Action : InActions)
127   Если (Action.IsValid() && Action->GetTypeId() == FMaterialGraphSchemaAction_NewNamedRerouteUsage::StaticGetTypeId())
129     Объявляет — const TSharedPtr<FMaterialGraphSchemaAction_NewNamedRerouteUsage> RerouteAction = StaticCastSharedPtr<FMaterialGraphSchemaAction_NewNamedRerouteUsage>(Action);
130     Если (RerouteAction->Declaration && RerouteAction->Declaration->GraphNode)
132       Вызывает MaterialEditor->JumpToNode(RerouteAction->Declaration->GraphNode)
```

<a id="sym-1059806"></a>

## SMaterialNamedReroutesPanel::RequestRefresh

Source/Editor/MaterialEditor/Private/SMaterialNamedReroutesPanel.cpp, строка 138 · function

```
void SMaterialNamedReroutesPanel::RequestRefresh()
```

Передаёт управление RefreshActionsList с аргументами true. Сам вызов записан как отдельная инструкция.

AST · строки 138–141

```
140 Вызывает RefreshActionsList(true)
```

<a id="sym-1059807"></a>

## SMaterialNamedReroutesPanel::OnContextMenuOpening

Source/Editor/MaterialEditor/Private/SMaterialNamedReroutesPanel.cpp, строка 143 · function

```
TSharedPtr<SWidget> SMaterialNamedReroutesPanel::OnContextMenuOpening()
```

AST · строки 143–192

```
145 Объявляет — TSharedPtr<FMaterialEditor> MaterialEditor = MaterialEditorPtr.Pin();
146 Если (!MaterialEditor.IsValid())
148   Возвращает nullptr
151 Объявляет — TArray<TSharedPtr<FEdGraphSchemaAction>> SelectedActions;
152 Вызывает GraphActionMenu->GetSelectedActions(SelectedActions)
154 Если (SelectedActions.Num() != 1 || !SelectedActions[0].IsValid())
156   Возвращает nullptr
159 Если (SelectedActions[0]->GetTypeId() != FMaterialGraphSchemaAction_NewNamedRerouteUsage::StaticGetTypeId())
161   Возвращает nullptr
164 Объявляет — TSharedPtr<FMaterialGraphSchemaAction_NewNamedRerouteUsage> RerouteAction = StaticCastSharedPtr<FMaterialGraphSchemaAction_NewNamedRerouteUsage>(SelectedActions[0]);
166 Если (!RerouteAction->Declaration)
168   Возвращает nullptr
171 Объявляет — TWeakObjectPtr<UMaterialExpressionNamedRerouteDeclaration> WeakDeclaration = RerouteAction->Declaration;
172 Объявляет — TWeakPtr<FMaterialEditor> WeakEditor = MaterialEditorPtr;
174 Объявляет — FMenuBuilder MenuBuilder(/*bInShouldCloseWindowAfterMenuSelection=*/ true, /*InCommandList=*/ nullptr);
175 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("SelectNamedRerouteUsages", "Select Named Reroute Usages"), LOCTEXT("SelectNamedRerouteUsagesTooltip", "Find all usage nodes of this named reroute and show them in Find Results"), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([WeakEditor, WeakDeclaration]() { if (TSharedPtr<FMaterialEditor> Editor = WeakEditor.Pin()) { if (UMaterialExpressionNamedRerouteDeclaration* Declaration = WeakDeclaration.Get()) { Editor->SelectNamedRerouteUsages(Declaration); } } })) )
191 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1059808"></a>

## SMaterialNamedReroutesPanel::OnContextMenuOpening::__anonb6b7d68b0102

Source/Editor/MaterialEditor/Private/SMaterialNamedReroutesPanel.cpp, строка 180 · function

```
SMaterialNamedReroutesPanel::OnContextMenuOpening::__anonb6b7d68b0102()
```

Лямбда AST · строки 180–188

```
179 Захват лямбды — [WeakEditor, WeakDeclaration]
181 Если (TSharedPtr<FMaterialEditor> Editor = WeakEditor.Pin())
183   Если (UMaterialExpressionNamedRerouteDeclaration* Declaration = WeakDeclaration.Get())
185     Вызывает Editor->SelectNamedRerouteUsages(Declaration)
```

<a id="sym-1059809"></a>

## SMaterialNamedRerouteItem::SLATE_BEGIN_ARGS

Source/Editor/MaterialEditor/Private/SMaterialNamedReroutesPanel.h, строка 15 · function

```
SMaterialNamedRerouteItem::SLATE_BEGIN_ARGS(SMaterialNamedRerouteItem)
```

AST · строки 15–15

```
15 Пустое тело функции.
```

<a id="sym-1059810"></a>

## SMaterialNamedRerouteItem::SLATE_END_ARGS

Source/Editor/MaterialEditor/Private/SMaterialNamedReroutesPanel.h, строка 16 · prototype

```
SMaterialNamedRerouteItem::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1059811"></a>

## SMaterialNamedRerouteItem::GetItemTooltip

Source/Editor/MaterialEditor/Private/SMaterialNamedReroutesPanel.h, строка 21 · prototype

```
FText SMaterialNamedRerouteItem::GetItemTooltip() const
```

[Разбор связанной реализации](symbols-1060.md#sym-1059801)

<a id="sym-1059812"></a>

## SMaterialNamedReroutesPanel::SLATE_BEGIN_ARGS

Source/Editor/MaterialEditor/Private/SMaterialNamedReroutesPanel.h, строка 30 · function

```
SMaterialNamedReroutesPanel::SLATE_BEGIN_ARGS(SMaterialNamedReroutesPanel)
```

AST · строки 30–30

```
30 Пустое тело функции.
```

<a id="sym-1059813"></a>

## SMaterialNamedReroutesPanel::SLATE_END_ARGS

Source/Editor/MaterialEditor/Private/SMaterialNamedReroutesPanel.h, строка 31 · prototype

```
SMaterialNamedReroutesPanel::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1059814"></a>

## SMaterialNamedReroutesPanel::RequestRefresh

Source/Editor/MaterialEditor/Private/SMaterialNamedReroutesPanel.h, строка 36 · prototype

```
void SMaterialNamedReroutesPanel::RequestRefresh()
```

[Разбор связанной реализации](symbols-1060.md#sym-1059806)

Комментарий исходника

```
Force a full refresh of the list (e.g. when declarations are added/removed or properties change)
```

<a id="sym-1059815"></a>

## SMaterialNamedReroutesPanel::OnCreateWidgetForAction

Source/Editor/MaterialEditor/Private/SMaterialNamedReroutesPanel.h, строка 40 · prototype

```
TSharedRef<SWidget> SMaterialNamedReroutesPanel::OnCreateWidgetForAction(FCreateWidgetForActionData * const InCreateData)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059803)

Комментарий исходника

```
SGraphPalette Interface
```

<a id="sym-1059816"></a>

## SMaterialNamedReroutesPanel::CollectAllActions

Source/Editor/MaterialEditor/Private/SMaterialNamedReroutesPanel.h, строка 41 · prototype

```
void SMaterialNamedReroutesPanel::CollectAllActions(FGraphActionListBuilderBase & OutAllActions)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059804)

<a id="sym-1059817"></a>

## SMaterialNamedReroutesPanel::OnActionDoubleClicked

Source/Editor/MaterialEditor/Private/SMaterialNamedReroutesPanel.h, строка 45 · prototype

```
void SMaterialNamedReroutesPanel::OnActionDoubleClicked(const TArray<TSharedPtr<FEdGraphSchemaAction>> & InActions)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059805)

Комментарий исходника

```
Called when an action is selected in the list - navigates to the declaration node
```

<a id="sym-1059818"></a>

## SMaterialNamedReroutesPanel::OnContextMenuOpening

Source/Editor/MaterialEditor/Private/SMaterialNamedReroutesPanel.h, строка 49 · prototype

```
TSharedPtr<SWidget> SMaterialNamedReroutesPanel::OnContextMenuOpening()
```

[Разбор связанной реализации](symbols-1060.md#sym-1059807)

Комментарий исходника

```
Creates the right-click context menu for panel items
```

<a id="sym-1059819"></a>

## SMaterialPaletteItem::Construct

Source/Editor/MaterialEditor/Private/SMaterialPalette.cpp, строка 21 · function

```
void SMaterialPaletteItem::Construct(const FArguments & InArgs,FCreateWidgetForActionData * const InCreateData)
```

AST · строки 21–80

```
23 Вызывает check(InCreateData->Action.IsValid())
25 Объявляет — TSharedPtr<FEdGraphSchemaAction> GraphAction = InCreateData->Action;
26 Записывает в ActionPtr значение InCreateData->Action
29 Объявляет — TSharedPtr<const FInputChord> HotkeyChord;
31 Если ( FMaterialEditorSpawnNodeCommands::IsRegistered() )
33   Если ( GraphAction->GetTypeId() == FMaterialGraphSchemaAction_NewNode::StaticGetTypeId() )
35     Объявляет — UClass* MaterialExpressionClass = StaticCastSharedPtr<FMaterialGraphSchemaAction_NewNode>(GraphAction)->MaterialExpressionClass;
36     Записывает в HotkeyChord значение FMaterialEditorSpawnNodeCommands::Get().GetChordByClass(MaterialExpressionClass)
38   Иначе
38     Если ( GraphAction->GetTypeId() == FMaterialGraphSchemaAction_NewComment::StaticGetTypeId() )
40       Записывает в HotkeyChord значение FMaterialEditorSpawnNodeCommands::Get().GetChordByClass(UMaterialExpressionComment::StaticClass())
45 Объявляет — const FSlateBrush* IconBrush = FAppStyle::GetBrush(TEXT("NoBrush"));
46 Объявляет — FSlateColor IconColor = FSlateColor::UseForeground();
47 Объявляет — FText IconToolTip = GraphAction->GetTooltipDescription();
48 Объявляет — bool bIsReadOnly = false;
50 Объявляет — TSharedRef<SWidget> IconWidget = CreateIconWidget( IconToolTip, IconBrush, IconColor );
51 Объявляет — TSharedRef<SWidget> NameSlotWidget = CreateTextSlotWidget(InCreateData, bIsReadOnly );
52 Объявляет — TSharedRef<SWidget> HotkeyDisplayWidget = CreateHotkeyDisplayWidget(HotkeyChord );
55 Операция — this->ChildSlot [ SNew(SHorizontalBox) // Icon slot +SHorizontalBox::Slot() .AutoWidth() [ IconWidget ] // Name slot +SHorizontalBox::Slot() .FillWidth(1.f) .VAlign(VAlign_Center) .Padding(3,0) [ NameSlotWidget ] // Hotkey slot +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) [ HotkeyDisplayWidget ] ]
```

<a id="sym-1059820"></a>

## SMaterialPaletteItem::CreateHotkeyDisplayWidget

Source/Editor/MaterialEditor/Private/SMaterialPalette.cpp, строка 82 · function

```
TSharedRef<SWidget> SMaterialPaletteItem::CreateHotkeyDisplayWidget(const TSharedPtr<const FInputChord> HotkeyChord)
```

AST · строки 82–91

```
84 Объявляет — FText HotkeyText;
85 Если (HotkeyChord.IsValid())
87   Записывает в HotkeyText значение HotkeyChord->GetInputText()
89 Возвращает SNew(STextBlock) .Text(HotkeyText)
```

<a id="sym-1059821"></a>

## SMaterialPaletteItem::GetItemTooltip

Source/Editor/MaterialEditor/Private/SMaterialPalette.cpp, строка 93 · function

```
FText SMaterialPaletteItem::GetItemTooltip() const
```

AST · строки 93–96

```
95 Возвращает ActionPtr.Pin()->GetTooltipDescription()
```

<a id="sym-1059822"></a>

## SMaterialPalette::Construct

Source/Editor/MaterialEditor/Private/SMaterialPalette.cpp, строка 100 · function

```
void SMaterialPalette::Construct(const FArguments & InArgs,TWeakPtr<FMaterialEditor> InMaterialEditorPtr)
```

AST · строки 100–181

```
102 Записывает в MaterialEditorPtr значение InMaterialEditorPtr
105 Объявляет — FEditorWidgetsModule& EditorWidgetsModule = FModuleManager::LoadModuleChecked<FEditorWidgetsModule>("EditorWidgets");
106 Объявляет — TSharedRef<SWidget> AssetDiscoveryIndicator = EditorWidgetsModule.CreateAssetDiscoveryIndicator(EAssetDiscoveryIndicatorScaleMode::Scale_Vertical);
108 Вызывает CategoryNames.Add(MakeShareable(new FString(TEXT("All"))))
109 Вызывает CategoryNames.Add(MakeShareable(new FString(TEXT("Expressions"))))
110 Вызывает CategoryNames.Add(MakeShareable(new FString(TEXT("Functions"))))
112 Операция — this->ChildSlot [ SNew(SBorder) .Padding(2.0f) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SVerticalBox) // Filter UI +SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) // Comment +SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Text(LOCTEXT("Category", "Category: ")) ] // Combo button to select a class +SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SAssignNew(CategoryComboBox, STextComboBox) .OptionsSource(&CategoryNames) .OnSelectionChanged(this, &SMaterialPalette::CategorySelectionChanged) .InitiallySelectedItem(CategoryNames[0]) ] ] // Content list +SVerticalBox::Slot() [ SNew(SOverlay) +SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ // Old Expression and Function lists were auto expanded so do the same here for now SAssignNew(GraphActionMenu, SGraphActionMenu) .OnActionDragged(this, &SMaterialPalette::OnActionDragged) .OnCreateWidgetForAction(this, &SMaterialPalette::OnCreateWidgetForAction) .OnCollectAllActions(this, &SMaterialPalette::CollectAllActions) .AutoExpandActionMenu(true) ] +SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Bottom) .Padding(FMargin(24, 0, 24, 0)) [ // Asset discovery indicator AssetDiscoveryIndicator ] ] ] ]
177 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::GetModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
178 Вызывает AssetRegistryModule.Get().OnAssetAdded().AddSP(this, &SMaterialPalette::AddAssetFromAssetRegistry)
179 Вызывает AssetRegistryModule.Get().OnAssetRemoved().AddSP(this, &SMaterialPalette::RemoveAssetFromRegistry)
180 Вызывает AssetRegistryModule.Get().OnAssetRenamed().AddSP(this, &SMaterialPalette::RenameAssetFromRegistry)
```

<a id="sym-1059823"></a>

## SMaterialPalette::OnCreateWidgetForAction

Source/Editor/MaterialEditor/Private/SMaterialPalette.cpp, строка 183 · function

```
TSharedRef<SWidget> SMaterialPalette::OnCreateWidgetForAction(FCreateWidgetForActionData * const InCreateData)
```

Возвращает результат SNew с аргументами SMaterialPaletteItem, InCreateData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 183–186

```
185 Возвращает SNew(SMaterialPaletteItem, InCreateData)
```

<a id="sym-1059824"></a>

## SMaterialPalette::CollectAllActions

Source/Editor/MaterialEditor/Private/SMaterialPalette.cpp, строка 188 · function

```
void SMaterialPalette::CollectAllActions(FGraphActionListBuilderBase & OutAllActions)
```

AST · строки 188–199

```
190 Объявляет — const UMaterialGraphSchema* Schema = GetDefault<UMaterialGraphSchema>();
192 Объявляет — FGraphActionMenuBuilder ActionMenuBuilder;
195 Вызывает Schema->GetPaletteActions(ActionMenuBuilder, GetFilterCategoryName(), MaterialEditorPtr.Pin()->OriginalMaterialObject)
198 Вызывает OutAllActions.Append(ActionMenuBuilder)
```

<a id="sym-1059825"></a>

## SMaterialPalette::GetFilterCategoryName

Source/Editor/MaterialEditor/Private/SMaterialPalette.cpp, строка 201 · function

```
FString SMaterialPalette::GetFilterCategoryName() const
```

AST · строки 201–211

```
203 Если (CategoryComboBox.IsValid())
205   Возвращает *CategoryComboBox->GetSelectedItem()
207 Иначе
209   Возвращает TEXT("All")
```

<a id="sym-1059826"></a>

## SMaterialPalette::CategorySelectionChanged

Source/Editor/MaterialEditor/Private/SMaterialPalette.cpp, строка 213 · function

```
void SMaterialPalette::CategorySelectionChanged(TSharedPtr<FString> NewSelection,ESelectInfo::Type SelectInfo)
```

Передаёт управление RefreshActionsList с аргументами true. Сам вызов записан как отдельная инструкция.

AST · строки 213–216

```
215 Вызывает RefreshActionsList(true)
```

<a id="sym-1059827"></a>

## SMaterialPalette::AddAssetFromAssetRegistry

Source/Editor/MaterialEditor/Private/SMaterialPalette.cpp, строка 218 · function

```
void SMaterialPalette::AddAssetFromAssetRegistry(const FAssetData & InAddedAssetData)
```

Передаёт управление RefreshAssetInRegistry с аргументами InAddedAssetData. Сам вызов записан как отдельная инструкция.

AST · строки 218–221

```
220 Вызывает RefreshAssetInRegistry(InAddedAssetData)
```

<a id="sym-1059828"></a>

## SMaterialPalette::RemoveAssetFromRegistry

Source/Editor/MaterialEditor/Private/SMaterialPalette.cpp, строка 223 · function

```
void SMaterialPalette::RemoveAssetFromRegistry(const FAssetData & InAddedAssetData)
```

Передаёт управление RefreshAssetInRegistry с аргументами InAddedAssetData. Сам вызов записан как отдельная инструкция.

AST · строки 223–226

```
225 Вызывает RefreshAssetInRegistry(InAddedAssetData)
```

<a id="sym-1059829"></a>

## SMaterialPalette::RenameAssetFromRegistry

Source/Editor/MaterialEditor/Private/SMaterialPalette.cpp, строка 228 · function

```
void SMaterialPalette::RenameAssetFromRegistry(const FAssetData & InAddedAssetData,const FString & InNewName)
```

Передаёт управление RefreshAssetInRegistry с аргументами InAddedAssetData. Сам вызов записан как отдельная инструкция.

AST · строки 228–231

```
230 Вызывает RefreshAssetInRegistry(InAddedAssetData)
```

<a id="sym-1059830"></a>

## SMaterialPalette::RefreshAssetInRegistry

Source/Editor/MaterialEditor/Private/SMaterialPalette.cpp, строка 233 · function

```
void SMaterialPalette::RefreshAssetInRegistry(const FAssetData & InAddedAssetData)
```

AST · строки 233–239

```
235 Если (InAddedAssetData.IsInstanceOf(UMaterialFunction::StaticClass()))
237   Записывает в bNeedRefresh значение true
```

<a id="sym-1059831"></a>

## SMaterialPalette::Tick

Source/Editor/MaterialEditor/Private/SMaterialPalette.cpp, строка 241 · function

```
void SMaterialPalette::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 241–248

```
243 Если (bNeedRefresh)
245   Вызывает RefreshActionsList(true)
246   Записывает в bNeedRefresh значение false
```

<a id="sym-1059832"></a>

## SMaterialPaletteItem::SLATE_BEGIN_ARGS

Source/Editor/MaterialEditor/Private/SMaterialPalette.h, строка 18 · function

```
SMaterialPaletteItem::SLATE_BEGIN_ARGS(SMaterialPaletteItem)
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-1059833"></a>

## SMaterialPaletteItem::SLATE_END_ARGS

Source/Editor/MaterialEditor/Private/SMaterialPalette.h, строка 19 · prototype

```
SMaterialPaletteItem::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1059834"></a>

## SMaterialPaletteItem::CreateHotkeyDisplayWidget

Source/Editor/MaterialEditor/Private/SMaterialPalette.h, строка 25 · prototype

```
TSharedRef<SWidget> SMaterialPaletteItem::CreateHotkeyDisplayWidget(const TSharedPtr<const FInputChord> HotkeyChord)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059820)

Комментарий исходника

```
Create the hotkey display widget
```

<a id="sym-1059835"></a>

## SMaterialPaletteItem::GetItemTooltip

Source/Editor/MaterialEditor/Private/SMaterialPalette.h, строка 27 · prototype

```
FText SMaterialPaletteItem::GetItemTooltip() const
```

[Разбор связанной реализации](symbols-1060.md#sym-1059821)

<a id="sym-1059836"></a>

## SMaterialPalette::SLATE_BEGIN_ARGS

Source/Editor/MaterialEditor/Private/SMaterialPalette.h, строка 35 · function

```
SMaterialPalette::SLATE_BEGIN_ARGS(SMaterialPalette)
```

AST · строки 35–35

```
35 Пустое тело функции.
```

<a id="sym-1059837"></a>

## SMaterialPalette::SLATE_END_ARGS

Source/Editor/MaterialEditor/Private/SMaterialPalette.h, строка 36 · prototype

```
SMaterialPalette::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1059838"></a>

## SMaterialPalette::OnCreateWidgetForAction

Source/Editor/MaterialEditor/Private/SMaterialPalette.h, строка 42 · prototype

```
TSharedRef<SWidget> SMaterialPalette::OnCreateWidgetForAction(FCreateWidgetForActionData * const InCreateData)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059823)

Комментарий исходника

```
SGraphPalette Interface
```

<a id="sym-1059839"></a>

## SMaterialPalette::CollectAllActions

Source/Editor/MaterialEditor/Private/SMaterialPalette.h, строка 43 · prototype

```
void SMaterialPalette::CollectAllActions(FGraphActionListBuilderBase & OutAllActions)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059824)

<a id="sym-1059840"></a>

## SMaterialPalette::GetFilterCategoryName

Source/Editor/MaterialEditor/Private/SMaterialPalette.h, строка 47 · prototype

```
FString SMaterialPalette::GetFilterCategoryName() const
```

[Разбор связанной реализации](symbols-1060.md#sym-1059825)

Комментарий исходника

```
Get the currently selected category name
```

<a id="sym-1059841"></a>

## SMaterialPalette::CategorySelectionChanged

Source/Editor/MaterialEditor/Private/SMaterialPalette.h, строка 50 · prototype

```
void SMaterialPalette::CategorySelectionChanged(TSharedPtr<FString> NewSelection,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059826)

Комментарий исходника

```
Callback for when the selected category changes
```

<a id="sym-1059842"></a>

## SMaterialPalette::AddAssetFromAssetRegistry

Source/Editor/MaterialEditor/Private/SMaterialPalette.h, строка 53 · prototype

```
void SMaterialPalette::AddAssetFromAssetRegistry(const FAssetData & InAddedAssetData)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059827)

Комментарий исходника

```
Callback from the Asset Registry when a new asset is added.
```

<a id="sym-1059843"></a>

## SMaterialPalette::RemoveAssetFromRegistry

Source/Editor/MaterialEditor/Private/SMaterialPalette.h, строка 56 · prototype

```
void SMaterialPalette::RemoveAssetFromRegistry(const FAssetData & InAddedAssetData)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059828)

Комментарий исходника

```
Callback from the Asset Registry when an asset is removed.
```

<a id="sym-1059844"></a>

## SMaterialPalette::RenameAssetFromRegistry

Source/Editor/MaterialEditor/Private/SMaterialPalette.h, строка 59 · prototype

```
void SMaterialPalette::RenameAssetFromRegistry(const FAssetData & InAddedAssetData,const FString & InNewName)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059829)

Комментарий исходника

```
Callback from the Asset Registry when an asset is renamed.
```

<a id="sym-1059845"></a>

## SMaterialPalette::RefreshAssetInRegistry

Source/Editor/MaterialEditor/Private/SMaterialPalette.h, строка 61 · prototype

```
void SMaterialPalette::RefreshAssetInRegistry(const FAssetData & InAddedAssetData)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059830)

<a id="sym-1059846"></a>

## SMaterialPalette::Tick

Source/Editor/MaterialEditor/Private/SMaterialPalette.h, строка 63 · prototype

```
void SMaterialPalette::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059831)

<a id="sym-1059847"></a>

## SMaterialParametersOverviewTreeItem::GetBorderImage

Source/Editor/MaterialEditor/Private/SMaterialParametersOverviewWidget.cpp, строка 35 · function

```
const FSlateBrush * SMaterialParametersOverviewTreeItem::GetBorderImage() const
```

AST · строки 35–38

```
37 Возвращает FAppStyle::Get().GetBrush("DetailsView.CategoryMiddle")
```

<a id="sym-1059848"></a>

## SMaterialParametersOverviewTreeItem::GetOuterBackgroundColor

Source/Editor/MaterialEditor/Private/SMaterialParametersOverviewWidget.cpp, строка 40 · function

```
FSlateColor SMaterialParametersOverviewTreeItem::GetOuterBackgroundColor(TSharedPtr<FSortedParamData> InParamData) const
```

AST · строки 40–48

```
42 Если (IsHovered() || InParamData->StackDataType == EStackDataType::Group)
44   Возвращает FAppStyle::Get().GetSlateColor("Colors.Header")
47 Возвращает FAppStyle::Get().GetSlateColor("Colors.Panel")
```

<a id="sym-1059849"></a>

## SMaterialParametersOverviewTreeItem::RefreshOnRowChange

Source/Editor/MaterialEditor/Private/SMaterialParametersOverviewWidget.cpp, строка 50 · function

```
void SMaterialParametersOverviewTreeItem::RefreshOnRowChange(const FAssetData & AssetData,TSharedPtr<SMaterialParametersOverviewTree> InTree)
```

AST · строки 50–56

```
52 Если (InTree.IsValid())
54   Вызывает InTree->CreateGroupsWidget()
```

<a id="sym-1059850"></a>

## SMaterialParametersOverviewTreeItem::Construct

Source/Editor/MaterialEditor/Private/SMaterialParametersOverviewWidget.cpp, строка 58 · function

```
void SMaterialParametersOverviewTreeItem::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView)
```

AST · строки 58–190

```
60 Записывает в StackParameterData значение InArgs._StackParameterData
61 Записывает в MaterialEditorInstance значение InArgs._MaterialEditorInstance
62 Записывает в Tree значение InArgs._InTree
64 Объявляет — TSharedRef<SWidget> LeftSideWidget = SNullWidget::NullWidget;
65 Объявляет — TSharedRef<SWidget> RightSideWidget = SNullWidget::NullWidget;
66 Объявляет — FText NameOverride;
67 Объявляет — TSharedRef<SVerticalBox> WrapperWidget = SNew(SVerticalBox);
68 Объявляет — FMargin RightSidePadding;
71 Если (StackParameterData->StackDataType == EStackDataType::Group)
73   Записывает в NameOverride значение FText::FromName(StackParameterData->Group.GroupName)
74   Записывает в LeftSideWidget значение SNew(STextBlock) .TransformPolicy(ETextTransformPolicy::ToUpper) .Text(NameOverride) .Font(FAppStyle::Get().GetFontStyle("PropertyWindow.BoldFont")) .TextStyle(FAppStyle::Get(), "DetailsView.CategoryTextStyle")
83 Если (StackParameterData->StackDataType == EStackDataType::Property)
85   Записывает в NameOverride значение FText::FromName(StackParameterData->Parameter->ParameterInfo.Name)
87   Объявляет — IDetailTreeNode& Node = *StackParameterData->ParameterNode;
88   Объявляет — TSharedPtr<IPropertyHandle> PropertyHandle = Node.CreatePropertyHandle();
89   Объявляет — TSharedPtr<IDetailPropertyRow> GeneratedRow = StaticCastSharedPtr<IDetailPropertyRow>(Node.GetRow());
90   Объявляет — IDetailPropertyRow& Row = *GeneratedRow.Get();
91   Вызывает Row.DisplayName(NameOverride)
93   Вызывает FMaterialPropertyHelpers::SetPropertyRowParameterWidget(Row, StackParameterData->Parameter, PropertyHandle, MaterialEditorInstance)
95   Объявляет — FNodeWidgets NodeWidgets = Node.CreateNodeWidgets();
96   Записывает в LeftSideWidget значение NodeWidgets.NameWidget.ToSharedRef()
97   Записывает в RightSideWidget значение NodeWidgets.ValueWidget.ToSharedRef()
99   Вызывает LeftSideWidget->SetToolTipText(FMaterialPropertyHelpers::GetParameterTooltip(StackParameterData->Parameter, MaterialEditorInstance->PreviewMaterial))
101   Записывает в RightSidePadding значение FMargin(12.0f, 0.0f, 2.0f, 0.0f)
106 Если (StackParameterData->StackDataType == EStackDataType::PropertyChild)
108   Объявляет — FNodeWidgets NodeWidgets = StackParameterData->ParameterNode->CreateNodeWidgets();
109   Записывает в LeftSideWidget значение NodeWidgets.NameWidget.ToSharedRef()
110   Записывает в RightSideWidget значение NodeWidgets.ValueWidget.ToSharedRef()
112   Записывает в RightSidePadding значение FMargin(12.0f, 0.0f, 2.0f, 0.0f)
119 Объявляет — FDetailColumnSizeData& ColumnSizeData = InArgs._InTree->GetColumnSizeData();
121 Операция — WrapperWidget->AddSlot() .AutoHeight() [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("DetailsView.GridLine")) .Padding(FMargin(0, 0, 0, 1)) [ SNew(SBorder) .Padding(0.0f) .BorderImage(this, &SMaterialParametersOverviewTreeItem::GetBorderImage) .BorderBackgroundColor(this, &SMaterialParametersOverviewTreeItem::GetOuterBackgroundColor, StackParameterData) [ SNew(SBox) .MinDesiredHeight(26.0f) // Match PropertyEditorConstants::PropertyRowHeight [ SNew(SSplitter) .Style(FAppStyle::Get(), "DetailsView.Splitter") .PhysicalSplitterHandleSize(1.0f) .HitDetectionSplitterHandleSize(5.0f) + SSplitter::Slot() .Value(ColumnSizeData.GetNameColumnWidth()) .OnSlotResized(ColumnSizeData.GetOnNameColumnResized()) .Value(0.25f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(3.0f)) [ SNew(SExpanderArrow, SharedThis(this)) ] + SHorizontalBox::Slot() .Padding(FMargin(2.0f)) .VAlign(VAlign_Center) [ LeftSideWidget ] ] + SSplitter::Slot() .Value(ColumnSizeData.GetValueColumnWidth()) .OnSlotResized(ColumnSizeData.GetOnValueColumnResized()) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(RightSidePadding) [ RightSideWidget ] ] ] ] ] ]
179 Операция — this->ChildSlot [ WrapperWidget ]
184 Вызывает STableRow< TSharedPtr<FSortedParamData> >::ConstructInternal( STableRow::FArguments() .Style(FAppStyle::Get(), "DetailsView.TreeView.TableRow") .ShowSelection(false), InOwnerTableView )
```

<a id="sym-1059851"></a>

## SMaterialParametersOverviewTree::Construct

Source/Editor/MaterialEditor/Private/SMaterialParametersOverviewWidget.cpp, строка 192 · function

```
void SMaterialParametersOverviewTree::Construct(const FArguments & InArgs)
```

AST · строки 192–209

```
194 Записывает в bHasAnyParameters значение false
195 Записывает в MaterialEditorInstance значение InArgs._InMaterialEditorInstance
196 Записывает в Owner значение InArgs._InOwner
197 Записывает в SelectMaterialNodeDelegate значение InArgs._SelectMaterialNode
198 Вызывает CreateGroupsWidget()
200 Вызывает STreeView<TSharedPtr<FSortedParamData>>::Construct( STreeView::FArguments() .TreeItemsSource(&SortedParameters) .SelectionMode(ESelectionMode::None) .OnGenerateRow(this, &SMaterialParametersOverviewTree::OnGenerateRowMaterialLayersFunctionsTreeView) .OnGetChildren(this, &SMaterialParametersOverviewTree::OnGetChildrenMaterialLayersFunctionsTreeView) .OnExpansionChanged(this, &SMaterialParametersOverviewTree::OnExpansionChanged) .ExternalScrollbar(InArgs._InScrollbar) )
```

<a id="sym-1059852"></a>

## SMaterialParametersOverviewTree::OnGenerateRowMaterialLayersFunctionsTreeView

Source/Editor/MaterialEditor/Private/SMaterialParametersOverviewWidget.cpp, строка 211 · function

```
TSharedRef<ITableRow> SMaterialParametersOverviewTree::OnGenerateRowMaterialLayersFunctionsTreeView(TSharedPtr<FSortedParamData> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 211–218

```
213 Объявляет — TSharedRef< SMaterialParametersOverviewTreeItem > ReturnRow = SNew(SMaterialParametersOverviewTreeItem, OwnerTable) .StackParameterData(Item) .MaterialEditorInstance(MaterialEditorInstance) .InTree(SharedThis(this));
217 Возвращает ReturnRow
```

<a id="sym-1059853"></a>

## SMaterialParametersOverviewTree::OnGetChildrenMaterialLayersFunctionsTreeView

Source/Editor/MaterialEditor/Private/SMaterialParametersOverviewWidget.cpp, строка 220 · function

```
void SMaterialParametersOverviewTree::OnGetChildrenMaterialLayersFunctionsTreeView(TSharedPtr<FSortedParamData> InParent,TArray<TSharedPtr<FSortedParamData>> & OutChildren)
```

Выполняет присваивание OutChildren из InParent->Children. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 220–223

```
222 Записывает в OutChildren значение InParent->Children
```

<a id="sym-1059854"></a>

## SMaterialParametersOverviewTree::OnExpansionChanged

Source/Editor/MaterialEditor/Private/SMaterialParametersOverviewWidget.cpp, строка 225 · function

```
void SMaterialParametersOverviewTree::OnExpansionChanged(TSharedPtr<FSortedParamData> Item,bool bIsExpanded)
```

AST · строки 225–245

```
227 Объявляет — bool* ExpansionValue = MaterialEditorInstance->OriginalMaterial->ParameterOverviewExpansion.Find(Item->NodeKey);
228 Если (ExpansionValue == nullptr)
230   Вызывает MaterialEditorInstance->OriginalMaterial->ParameterOverviewExpansion.Add(Item->NodeKey, bIsExpanded)
232 Иначе
232   Если (*ExpansionValue != bIsExpanded)
234     Вызывает MaterialEditorInstance->OriginalMaterial->ParameterOverviewExpansion.Emplace(Item->NodeKey, bIsExpanded)
237 Перебор — for (auto Child : Item->Children)
239   Объявляет — bool* ChildExpansionValue = MaterialEditorInstance->OriginalMaterial->ParameterOverviewExpansion.Find(Child->NodeKey);
240   Если (ChildExpansionValue != nullptr && *ChildExpansionValue == true)
242     Вызывает SetItemExpansion(Child, true)
```

<a id="sym-1059855"></a>

## SMaterialParametersOverviewTree::SetParentsExpansionState

Source/Editor/MaterialEditor/Private/SMaterialParametersOverviewWidget.cpp, строка 247 · function

```
void SMaterialParametersOverviewTree::SetParentsExpansionState()
```

AST · строки 247–264

```
249 Перебор — for (const auto& Pair : SortedParameters)
251   Если (Pair->Children.Num())
253     Объявляет — bool* bIsExpanded = MaterialEditorInstance->OriginalMaterial->ParameterOverviewExpansion.Find(Pair->NodeKey);
254     Если (bIsExpanded)
256       Вызывает SetItemExpansion(Pair, *bIsExpanded)
258     Иначе
260       Вызывает SetItemExpansion(Pair, true)
```

<a id="sym-1059856"></a>

## SMaterialParametersOverviewTree::GetTreeThumbnailPool

Source/Editor/MaterialEditor/Private/SMaterialParametersOverviewWidget.cpp, строка 266 · function

```
TSharedPtr<class FAssetThumbnailPool> SMaterialParametersOverviewTree::GetTreeThumbnailPool()
```

AST · строки 266–269

```
268 Возвращает UThumbnailManager::Get().GetSharedThumbnailPool()
```

<a id="sym-1059857"></a>

## SMaterialParametersOverviewTree::CreateGroupsWidget

Source/Editor/MaterialEditor/Private/SMaterialParametersOverviewWidget.cpp, строка 271 · function

```
void SMaterialParametersOverviewTree::CreateGroupsWidget()
```

AST · строки 271–360

```
273 Вызывает check(MaterialEditorInstance)
274 Вызывает UnsortedParameters.Reset()
275 Вызывает SortedParameters.Reset()
277 Объявляет — const TArray<TSharedRef<IDetailTreeNode>> TestData = GetOwner().Pin()->GetGenerator()->GetRootTreeNodes();
278 Если (TestData.Num() == 0)
280   Завершает вызов без значения
282 Объявляет — TSharedPtr<IDetailTreeNode> Category = TestData[0];
283 Объявляет — TSharedPtr<IDetailTreeNode> ParameterGroups;
284 Объявляет — TArray<TSharedRef<IDetailTreeNode>> Children;
285 Вызывает Category->GetChildren(Children)
287 Цикл — for (int32 ChildIdx = 0; ChildIdx < Children.Num(); ChildIdx++)
289   Объявляет — TSharedPtr<IPropertyHandle> PropertyHandle = Children[ChildIdx]->CreatePropertyHandle();
290   Если (PropertyHandle.IsValid() && PropertyHandle->GetProperty() && PropertyHandle->GetProperty()->GetName() == "ParameterGroups")
292     Записывает в ParameterGroups значение Children[ChildIdx]
293     Выходит из ближайшего цикла или switch — break;
297 Вызывает Children.Empty()
299 Объявляет — TArray<TSharedPtr<IPropertyHandle>> DeferredSearches;
301 Если (ParameterGroups.IsValid())
303   Вызывает ParameterGroups->GetChildren(Children)
304   Цикл — for (int32 GroupIdx = 0; GroupIdx < Children.Num(); ++GroupIdx)
306     Объявляет — TArray<void*> GroupPtrs;
307     Объявляет — TSharedPtr<IPropertyHandle> ChildHandle = Children[GroupIdx]->CreatePropertyHandle();
308     Вызывает ChildHandle->AccessRawData(GroupPtrs)
309     Объявляет — auto GroupIt = GroupPtrs.CreateConstIterator();
310     Объявляет — const FEditorParameterGroup* ParameterGroupPtr = reinterpret_cast<FEditorParameterGroup*>(*GroupIt);
311     Если (!ParameterGroupPtr)
313       Переходит к следующей итерации — continue;
316     Объявляет — const FEditorParameterGroup& ParameterGroup = *ParameterGroupPtr;
317     Цикл — for (int32 ParamIdx = 0; ParamIdx < ParameterGroup.Parameters.Num(); ParamIdx++)
319       Объявляет — UDEditorParameterValue* Parameter = ParameterGroup.Parameters[ParamIdx];
320       Если (Parameter->ParameterInfo.Association == EMaterialParameterAssociation::GlobalParameter)
323         Если (!FMaterialPropertyHelpers::ShouldCreatePropertyRowForParameter(Parameter))
325           Переходит к следующей итерации — continue;
328         Записывает в bHasAnyParameters значение true
329         Объявляет — TSharedPtr<IPropertyHandle> ParametersArrayProperty = ChildHandle->GetChildHandle("Parameters");
330         Объявляет — TSharedPtr<IPropertyHandle> ParameterProperty = ParametersArrayProperty->GetChildHandle(ParamIdx);
331         Объявляет — TSharedPtr<IPropertyHandle> ParameterValueProperty = ParameterProperty->GetChildHandle("ParameterValue");
334         Объявляет — FUnsortedParamData NonLayerProperty;
335         Записывает в NonLayerProperty.Parameter значение Parameter
336         Записывает в NonLayerProperty.ParameterGroup значение ParameterGroup
337         Записывает в NonLayerProperty.UnsortedName значение Parameter->ParameterInfo.Name
339         Вызывает DeferredSearches.Add(ParameterValueProperty)
340         Вызывает UnsortedParameters.Add(NonLayerProperty)
346 Вызывает checkf(UnsortedParameters.Num() == DeferredSearches.Num(), TEXT("Internal inconsistency: number of node searches does not match the number of properties"))
347 Объявляет — TArray<TSharedPtr<IDetailTreeNode>> DeferredResults = GetOwner().Pin()->GetGenerator()->FindTreeNodes(DeferredSearches);
348 Вызывает checkf(UnsortedParameters.Num() == DeferredResults.Num(), TEXT("Internal inconsistency: number of node search results does not match the number of properties"))
350 Цикл — for (int Idx = 0, NumUnsorted = UnsortedParameters.Num(); Idx < NumUnsorted; ++Idx)
352   Объявляет — FUnsortedParamData& NonLayerProperty = UnsortedParameters[Idx];
353   Записывает в NonLayerProperty.ParameterNode значение DeferredResults[Idx]
354   Записывает в NonLayerProperty.ParameterHandle значение NonLayerProperty.ParameterNode->CreatePropertyHandle()
357 Вызывает ShowSubParameters()
358 Вызывает RequestTreeRefresh()
359 Вызывает SetParentsExpansionState()
```

<a id="sym-1059858"></a>

## SMaterialParametersOverviewTree::Private_OnItemDoubleClicked

Source/Editor/MaterialEditor/Private/SMaterialParametersOverviewWidget.cpp, строка 363 · function

```
bool SMaterialParametersOverviewTree::Private_OnItemDoubleClicked(TSharedPtr<FSortedParamData> TheItem)
```

AST · строки 363–379

```
365 Если (STreeView<TSharedPtr<FSortedParamData>>::Private_OnItemDoubleClicked(TheItem))
367   Возвращает true
370 Если (!SelectMaterialNodeDelegate.IsBound() || !TheItem.IsValid() || !TheItem->Parameter || !TheItem->Parameter->ExpressionId.IsValid())
373   Возвращает false
376 Вызывает SelectMaterialNodeDelegate.Execute(TheItem->Parameter->ExpressionId)
378 Возвращает true
```

<a id="sym-1059859"></a>

## SMaterialParametersOverviewTree::ShowSubParameters

Source/Editor/MaterialEditor/Private/SMaterialParametersOverviewWidget.cpp, строка 381 · function

```
void SMaterialParametersOverviewTree::ShowSubParameters()
```

AST · строки 381–455

```
383 Перебор — for (FUnsortedParamData Property : UnsortedParameters)
385   Объявляет — UDEditorParameterValue* Parameter = Property.Parameter;
387   Объявляет — FString GroupNodeKey = FString::FromInt(Parameter->ParameterInfo.Index) + FString::FromInt(Parameter->ParameterInfo.Association) + Property.ParameterGroup.GroupName.ToString();
389   Объявляет — bool bAddNewGroup = true;
390   Перебор — for (TSharedPtr<struct FSortedParamData> GroupChild : SortedParameters)
392     Если (GroupChild->NodeKey == GroupNodeKey)
394       Записывает в bAddNewGroup значение false
397   Если (bAddNewGroup)
399     Объявляет — TSharedPtr<FSortedParamData> GroupProperty(new FSortedParamData());
400     Записывает в GroupProperty->StackDataType значение EStackDataType::Group
401     Записывает в GroupProperty->ParameterInfo.Index значение Parameter->ParameterInfo.Index
402     Записывает в GroupProperty->ParameterInfo.Association значение Parameter->ParameterInfo.Association
403     Записывает в GroupProperty->Group значение Property.ParameterGroup
404     Записывает в GroupProperty->NodeKey значение GroupNodeKey
406     Вызывает SortedParameters.Add(GroupProperty)
409   Объявляет — TSharedPtr<FSortedParamData> ChildProperty(new FSortedParamData());
410   Записывает в ChildProperty->StackDataType значение EStackDataType::Property
411   Записывает в ChildProperty->Parameter значение Parameter
412   Записывает в ChildProperty->ParameterInfo.Index значение Parameter->ParameterInfo.Index
413   Записывает в ChildProperty->ParameterInfo.Association значение Parameter->ParameterInfo.Association
414   Записывает в ChildProperty->ParameterNode значение Property.ParameterNode
415   Записывает в ChildProperty->PropertyName значение Property.UnsortedName
416   Записывает в ChildProperty->NodeKey значение FString::FromInt(ChildProperty->ParameterInfo.Index) + FString::FromInt(ChildProperty->ParameterInfo.Association) + Property.ParameterGroup.GroupName.ToString() + Property.UnsortedName.ToString()
420   Если (FMaterialPropertyHelpers::ShouldCreateChildPropertiesForParameter(Parameter))
422     Объявляет — TArray<TSharedRef<IDetailTreeNode>> ParamChildren;
423     Вызывает Property.ParameterNode->GetChildren(ParamChildren)
424     Цикл — for (int32 ParamChildIdx = 0; ParamChildIdx < ParamChildren.Num(); ParamChildIdx++)
426       Объявляет — TSharedPtr<FSortedParamData> ParamChildProperty(new FSortedParamData());
427       Записывает в ParamChildProperty->StackDataType значение EStackDataType::PropertyChild
428       Записывает в ParamChildProperty->ParameterNode значение ParamChildren[ParamChildIdx]
429       Записывает в ParamChildProperty->ParameterHandle значение ParamChildProperty->ParameterNode->CreatePropertyHandle()
430       Записывает в ParamChildProperty->ParameterInfo.Index значение Parameter->ParameterInfo.Index
431       Записывает в ParamChildProperty->ParameterInfo.Association значение Parameter->ParameterInfo.Association
432       Записывает в ParamChildProperty->Parameter значение ChildProperty->Parameter
433       Вызывает ChildProperty->Children.Add(ParamChildProperty)
437   Объявляет — UDEditorRuntimeVirtualTextureParameterValue* VTParameter = Cast<UDEditorRuntimeVirtualTextureParameterValue>(Parameter);
438   Объявляет — UDEditorSparseVolumeTextureParameterValue* SVTParameter = Cast<UDEditorSparseVolumeTextureParameterValue>(Parameter);
441   Если (!VTParameter && !SVTParameter)
443     Перебор — for (TSharedPtr<struct FSortedParamData> GroupChild : SortedParameters)
445       Если (GroupChild->Group.GroupName == Property.ParameterGroup.GroupName && GroupChild->ParameterInfo.Association == ChildProperty->ParameterInfo.Association && GroupChild->ParameterInfo.Index == ChildProperty->ParameterInfo.Index)
449         Вызывает GroupChild->Children.Add(ChildProperty)
```

<a id="sym-1059860"></a>

## SMaterialParametersOverviewPanel::GetBackgroundImage

Source/Editor/MaterialEditor/Private/SMaterialParametersOverviewWidget.cpp, строка 457 · function

```
const FSlateBrush * SMaterialParametersOverviewPanel::GetBackgroundImage() const
```

Возвращает результат FAppStyle::GetBrush с аргументами "DetailsView.CategoryTop". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 457–460

```
459 Возвращает FAppStyle::GetBrush("DetailsView.CategoryTop")
```

<a id="sym-1059861"></a>

## SMaterialParametersOverviewPanel::GetPanelIndex

Source/Editor/MaterialEditor/Private/SMaterialParametersOverviewWidget.cpp, строка 462 · function

```
int32 SMaterialParametersOverviewPanel::GetPanelIndex() const
```

AST · строки 462–465

```
464 Возвращает NestedTree && NestedTree->HasAnyParameters() ? 1 : 0
```

<a id="sym-1059862"></a>

## SMaterialParametersOverviewPanel::Refresh

Source/Editor/MaterialEditor/Private/SMaterialParametersOverviewWidget.cpp, строка 467 · function

```
void SMaterialParametersOverviewPanel::Refresh()
```

AST · строки 467–557

```
469 Объявляет — TSharedPtr<SHorizontalBox> HeaderBox;
470 Вызывает NestedTree->CreateGroupsWidget()
472 Объявляет — FOnClicked OnChildButtonClicked = FOnClicked();
473 Если (MaterialEditorInstance->OriginalFunction)
475   Записывает в OnChildButtonClicked значение FOnClicked::CreateStatic(&FMaterialPropertyHelpers::OnClickedSaveNewFunctionInstance, ImplicitConv<UMaterialFunctionInterface*>(MaterialEditorInstance->OriginalFunction), ImplicitConv<UMaterialInterface*>(MaterialEditorInstance->PreviewMaterial), ImplicitConv<UObject*>(MaterialEditorInstance))
477 Иначе
479   Записывает в OnChildButtonClicked значение FOnClicked::CreateStatic(&FMaterialPropertyHelpers::OnClickedSaveNewMaterialInstance, ImplicitConv<UMaterialInterface*>(MaterialEditorInstance->OriginalMaterial), ImplicitConv<UObject*>(MaterialEditorInstance))
482 Если (NestedTree->HasAnyParameters())
484   Операция — this->ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(0.0f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SAssignNew(HeaderBox, SHorizontalBox) ] + SVerticalBox::Slot() .Padding(0.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Fill) [ NestedTree.ToSharedRef() ] + SHorizontalBox::Slot() .HAlign(HAlign_Right) .AutoWidth() [ SNew(SBox) .WidthOverride(16.0f) [ ExternalScrollbar.ToSharedRef() ] ] ] ] ]
522   Операция — HeaderBox->AddSlot() .FillWidth(1.0f) [ SNullWidget::NullWidget ]
528   Если (NestedTree->HasAnyParameters())
530     Операция — HeaderBox->AddSlot() .AutoWidth() .Padding(2.0f) [ SNew(SButton) .Text(LOCTEXT("SaveChild", "Save Child")) .HAlign(HAlign_Center) .OnClicked(OnChildButtonClicked) .ToolTipText(LOCTEXT("SaveToChildInstance", "Save To Child Instance")) ]
542 Иначе
544   Операция — this->ChildSlot [ SNew(SBox) .Padding(10.0f) .HAlign(HAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("ConnectMaterialParametersToFillList", "Connect a parameter to see it here.")) ] ]
```

<a id="sym-1059863"></a>

## SMaterialParametersOverviewPanel::Construct

Source/Editor/MaterialEditor/Private/SMaterialParametersOverviewWidget.cpp, строка 560 · function

```
void SMaterialParametersOverviewPanel::Construct(const FArguments & InArgs)
```

AST · строки 560–574

```
562 Записывает в ExternalScrollbar значение SNew(SScrollBar)
563 Объявляет — TSharedPtr<IPropertyRowGenerator> InGenerator = InArgs._InGenerator;
564 Записывает в Generator значение InGenerator
566 Записывает в NestedTree значение SNew(SMaterialParametersOverviewTree) .InMaterialEditorInstance(InArgs._InMaterialEditorInstance) .InOwner(SharedThis(this)) .InScrollbar(ExternalScrollbar) .SelectMaterialNode(InArgs._SelectMaterialNode)
572 Записывает в MaterialEditorInstance значение InArgs._InMaterialEditorInstance
573 Вызывает Refresh()
```

<a id="sym-1059864"></a>

## SMaterialParametersOverviewPanel::UpdateEditorInstance

Source/Editor/MaterialEditor/Private/SMaterialParametersOverviewWidget.cpp, строка 576 · function

```
void SMaterialParametersOverviewPanel::UpdateEditorInstance(UMaterialEditorPreviewParameters * InMaterialEditorInstance)
```

AST · строки 576–580

```
578 Записывает в NestedTree->MaterialEditorInstance значение InMaterialEditorInstance
579 Вызывает Refresh()
```

<a id="sym-1059865"></a>

## SMaterialParametersOverviewPanel::GetGenerator

Source/Editor/MaterialEditor/Private/SMaterialParametersOverviewWidget.cpp, строка 583 · function

```
TSharedPtr<class IPropertyRowGenerator> SMaterialParametersOverviewPanel::GetGenerator()
```

Возвращает результат Generator.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 583–586

```
585 Возвращает Generator.Pin()
```

<a id="sym-1059866"></a>

## SMaterialParametersOverviewTreeItem::SLATE_BEGIN_ARGS

Source/Editor/MaterialEditor/Private/SMaterialParametersOverviewWidget.h, строка 28 · function

```
SMaterialParametersOverviewTreeItem::SLATE_BEGIN_ARGS(SMaterialParametersOverviewTreeItem)
```

AST · строки 28–31

```
29 Инициализирует — : _StackParameterData(nullptr), _MaterialEditorInstance(nullptr)
31 Пустое тело функции.
```

<a id="sym-1059867"></a>

## SMaterialParametersOverviewTreeItem::SLATE_ARGUMENT

Source/Editor/MaterialEditor/Private/SMaterialParametersOverviewWidget.h, строка 34 · prototype

```
SMaterialParametersOverviewTreeItem::SLATE_ARGUMENT(TSharedPtr<FSortedParamData>,StackParameterData)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
The item content.
```

<a id="sym-1059868"></a>

## SMaterialParametersOverviewTreeItem::Construct

Source/Editor/MaterialEditor/Private/SMaterialParametersOverviewWidget.h, строка 46 · prototype

```
void SMaterialParametersOverviewTreeItem::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059850)

Комментарий исходника

```
Construct the widget

@param InArgs   A declaration from which to construct the widget
```

<a id="sym-1059869"></a>

## SMaterialParametersOverviewTreeItem::GetBorderImage

Source/Editor/MaterialEditor/Private/SMaterialParametersOverviewWidget.h, строка 49 · prototype

```
const FSlateBrush * SMaterialParametersOverviewTreeItem::GetBorderImage() const
```

[Разбор связанной реализации](symbols-1060.md#sym-1059847)

<a id="sym-1059870"></a>

## SMaterialParametersOverviewTreeItem::GetOuterBackgroundColor

Source/Editor/MaterialEditor/Private/SMaterialParametersOverviewWidget.h, строка 51 · prototype

```
FSlateColor SMaterialParametersOverviewTreeItem::GetOuterBackgroundColor(TSharedPtr<FSortedParamData> InParamData) const
```

[Разбор связанной реализации](symbols-1060.md#sym-1059848)

<a id="sym-1059871"></a>

## SMaterialParametersOverviewPanel::SLATE_BEGIN_ARGS

Source/Editor/MaterialEditor/Private/SMaterialParametersOverviewWidget.h, строка 68 · function

```
SMaterialParametersOverviewPanel::SLATE_BEGIN_ARGS(SMaterialParametersOverviewPanel)
```

AST · строки 68–71

```
69 Инициализирует — : _InMaterialEditorInstance(nullptr) , _InGenerator()
71 Пустое тело функции.
```

<a id="sym-1059872"></a>

## SMaterialParametersOverviewPanel::SLATE_ARGUMENT

Source/Editor/MaterialEditor/Private/SMaterialParametersOverviewWidget.h, строка 73 · prototype

```
SMaterialParametersOverviewPanel::SLATE_ARGUMENT(UMaterialEditorPreviewParameters *,InMaterialEditorInstance)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1059873"></a>

## SMaterialParametersOverviewPanel::Construct

Source/Editor/MaterialEditor/Private/SMaterialParametersOverviewWidget.h, строка 78 · prototype

```
void SMaterialParametersOverviewPanel::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059863)

<a id="sym-1059874"></a>

## SMaterialParametersOverviewPanel::UpdateEditorInstance

Source/Editor/MaterialEditor/Private/SMaterialParametersOverviewWidget.h, строка 79 · prototype

```
void SMaterialParametersOverviewPanel::UpdateEditorInstance(UMaterialEditorPreviewParameters * InMaterialEditorInstance)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059864)

<a id="sym-1059875"></a>

## SMaterialParametersOverviewPanel::GetGenerator

Source/Editor/MaterialEditor/Private/SMaterialParametersOverviewWidget.h, строка 80 · prototype

```
TSharedPtr<class IPropertyRowGenerator> SMaterialParametersOverviewPanel::GetGenerator()
```

[Разбор связанной реализации](symbols-1060.md#sym-1059865)

<a id="sym-1059876"></a>

## SMaterialParametersOverviewPanel::GetBackgroundImage

Source/Editor/MaterialEditor/Private/SMaterialParametersOverviewWidget.h, строка 83 · prototype

```
const FSlateBrush * SMaterialParametersOverviewPanel::GetBackgroundImage() const
```

[Разбор связанной реализации](symbols-1060.md#sym-1059860)

<a id="sym-1059877"></a>

## SMaterialParametersOverviewPanel::GetPanelIndex

Source/Editor/MaterialEditor/Private/SMaterialParametersOverviewWidget.h, строка 85 · prototype

```
int32 SMaterialParametersOverviewPanel::GetPanelIndex() const
```

[Разбор связанной реализации](symbols-1060.md#sym-1059861)

<a id="sym-1059878"></a>

## SMaterialParametersOverviewTree::SLATE_BEGIN_ARGS

Source/Editor/MaterialEditor/Private/SMaterialParametersOverviewWidget.h, строка 106 · function

```
SMaterialParametersOverviewTree::SLATE_BEGIN_ARGS(SMaterialParametersOverviewTree)
```

AST · строки 106–110

```
107 Инициализирует — : _InMaterialEditorInstance(nullptr) , _InOwner(nullptr) , _InScrollbar()
110 Пустое тело функции.
```

<a id="sym-1059879"></a>

## SMaterialParametersOverviewTree::SLATE_ARGUMENT

Source/Editor/MaterialEditor/Private/SMaterialParametersOverviewWidget.h, строка 112 · prototype

```
SMaterialParametersOverviewTree::SLATE_ARGUMENT(UMaterialEditorPreviewParameters *,InMaterialEditorInstance)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1059880"></a>

## SMaterialParametersOverviewTree::OnGenerateRowMaterialLayersFunctionsTreeView

Source/Editor/MaterialEditor/Private/SMaterialParametersOverviewWidget.h, строка 120 · prototype

```
TSharedRef<ITableRow> SMaterialParametersOverviewTree::OnGenerateRowMaterialLayersFunctionsTreeView(TSharedPtr<FSortedParamData> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059852)

<a id="sym-1059881"></a>

## SMaterialParametersOverviewTree::OnGetChildrenMaterialLayersFunctionsTreeView

Source/Editor/MaterialEditor/Private/SMaterialParametersOverviewWidget.h, строка 121 · prototype

```
void SMaterialParametersOverviewTree::OnGetChildrenMaterialLayersFunctionsTreeView(TSharedPtr<FSortedParamData> InParent,TArray<TSharedPtr<FSortedParamData>> & OutChildren)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059853)

<a id="sym-1059882"></a>

## SMaterialParametersOverviewTree::OnExpansionChanged

Source/Editor/MaterialEditor/Private/SMaterialParametersOverviewWidget.h, строка 122 · prototype

```
void SMaterialParametersOverviewTree::OnExpansionChanged(TSharedPtr<FSortedParamData> Item,bool bIsExpanded)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059854)

<a id="sym-1059883"></a>

## SMaterialParametersOverviewTree::SetParentsExpansionState

Source/Editor/MaterialEditor/Private/SMaterialParametersOverviewWidget.h, строка 123 · prototype

```
void SMaterialParametersOverviewTree::SetParentsExpansionState()
```

[Разбор связанной реализации](symbols-1060.md#sym-1059855)

<a id="sym-1059884"></a>

## SMaterialParametersOverviewTree::GetTreeThumbnailPool

Source/Editor/MaterialEditor/Private/SMaterialParametersOverviewWidget.h, строка 125 · prototype

```
TSharedPtr<class FAssetThumbnailPool> SMaterialParametersOverviewTree::GetTreeThumbnailPool()
```

[Разбор связанной реализации](symbols-1060.md#sym-1059856)

<a id="sym-1059885"></a>

## SMaterialParametersOverviewTree::CreateGroupsWidget

Source/Editor/MaterialEditor/Private/SMaterialParametersOverviewWidget.h, строка 131 · prototype

```
void SMaterialParametersOverviewTree::CreateGroupsWidget()
```

[Разбор связанной реализации](symbols-1060.md#sym-1059857)

Комментарий исходника

```
Builds the custom parameter groups category
```

<a id="sym-1059886"></a>

## SMaterialParametersOverviewTree::GetOwner

Source/Editor/MaterialEditor/Private/SMaterialParametersOverviewWidget.h, строка 133 · function

```
TWeakPtr<SMaterialParametersOverviewPanel> SMaterialParametersOverviewTree::GetOwner()
```

AST · строки 133–133

```
133 Возвращает Owner
```

<a id="sym-1059887"></a>

## SMaterialParametersOverviewTree::HasAnyParameters

Source/Editor/MaterialEditor/Private/SMaterialParametersOverviewWidget.h, строка 134 · function

```
bool SMaterialParametersOverviewTree::HasAnyParameters() const
```

AST · строки 134–134

```
134 Возвращает bHasAnyParameters
```

<a id="sym-1059888"></a>

## SMaterialParametersOverviewTree::GetColumnSizeData

Source/Editor/MaterialEditor/Private/SMaterialParametersOverviewWidget.h, строка 136 · function

```
FDetailColumnSizeData & SMaterialParametersOverviewTree::GetColumnSizeData()
```

Границы Ctags · строки 136–136

```
136 Возвращает ColumnSizeData
```

<a id="sym-1059889"></a>

## SMaterialParametersOverviewTree::Private_OnItemDoubleClicked

Source/Editor/MaterialEditor/Private/SMaterialParametersOverviewWidget.h, строка 138 · prototype

```
bool SMaterialParametersOverviewTree::Private_OnItemDoubleClicked(TSharedPtr<FSortedParamData> TheItem)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059858)

<a id="sym-1059890"></a>

## SMaterialParametersOverviewTree::ShowSubParameters

Source/Editor/MaterialEditor/Private/SMaterialParametersOverviewWidget.h, строка 142 · prototype

```
void SMaterialParametersOverviewTree::ShowSubParameters()
```

[Разбор связанной реализации](symbols-1060.md#sym-1059859)

<a id="sym-1059891"></a>

## FSubstrateMaterialEditorStyle::Initialize

Source/Editor/MaterialEditor/Private/SubstrateMaterialEditorStyle.cpp, строка 20 · function

```
void FSubstrateMaterialEditorStyle::Initialize()
```

AST · строки 20–27

```
22 Если (!StyleInstance.IsValid())
24   Записывает в StyleInstance значение Create()
25   Вызывает FSlateStyleRegistry::RegisterSlateStyle(*StyleInstance)
```

<a id="sym-1059892"></a>

## FSubstrateMaterialEditorStyle::Shutdown

Source/Editor/MaterialEditor/Private/SubstrateMaterialEditorStyle.cpp, строка 29 · function

```
void FSubstrateMaterialEditorStyle::Shutdown()
```

AST · строки 29–37

```
31 Если (StyleInstance.IsValid())
33   Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*StyleInstance)
34   Вызывает ensure(StyleInstance.IsUnique())
35   Вызывает StyleInstance.Reset()
```

<a id="sym-1059893"></a>

## FSubstrateMaterialEditorStyle::GetStyleSetName

Source/Editor/MaterialEditor/Private/SubstrateMaterialEditorStyle.cpp, строка 39 · function

```
FName FSubstrateMaterialEditorStyle::GetStyleSetName()
```

AST · строки 39–43

```
41 Объявляет — static FName StyleSetName(TEXT("SubstrateMaterialEditorStyle"));
42 Возвращает StyleSetName
```

<a id="sym-1059894"></a>

## FSubstrateMaterialEditorStyle::Get

Source/Editor/MaterialEditor/Private/SubstrateMaterialEditorStyle.cpp, строка 45 · function

```
const ISlateStyle & FSubstrateMaterialEditorStyle::Get()
```

Границы Ctags · строки 45–52

```
47 Если (!StyleInstance.IsValid())
49   Вызывает Initialize()
51 Возвращает *StyleInstance
```

<a id="sym-1059895"></a>

## FSubstrateMaterialEditorStyle::GetColor

Source/Editor/MaterialEditor/Private/SubstrateMaterialEditorStyle.cpp, строка 54 · function

```
FLinearColor FSubstrateMaterialEditorStyle::GetColor(const FName & InName)
```

AST · строки 54–57

```
56 Возвращает FSubstrateMaterialEditorStyle::Get().GetColor(InName)
```

<a id="sym-1059896"></a>

## FSubstrateMaterialEditorStyle::GetBrush

Source/Editor/MaterialEditor/Private/SubstrateMaterialEditorStyle.cpp, строка 59 · function

```
const FSlateBrush * FSubstrateMaterialEditorStyle::GetBrush(const FName & InName)
```

AST · строки 59–62

```
61 Возвращает FSubstrateMaterialEditorStyle::Get().GetBrush(InName)
```

<a id="sym-1059897"></a>

## ReplaceColorAlpha

Source/Editor/MaterialEditor/Private/SubstrateMaterialEditorStyle.cpp, строка 73 · function

```
FLinearColor ReplaceColorAlpha(const FLinearColor & InColor,const float InNewAlpha)
```

AST · строки 73–78

```
75 Объявляет — FLinearColor OutColor(InColor);
76 Записывает в OutColor.A значение InNewAlpha
77 Возвращает OutColor
```

<a id="sym-1059898"></a>

## FSubstrateMaterialEditorStyle::Create

Source/Editor/MaterialEditor/Private/SubstrateMaterialEditorStyle.cpp, строка 79 · function

```
TSharedRef<FSlateStyleSet> FSubstrateMaterialEditorStyle::Create()
```

AST · строки 79–186

```
81 Объявляет — TSharedRef<FSlateStyleSet> Style = MakeShared<FSlateStyleSet>(TEXT("SubstrateMaterial"));
83 Вызывает Style->SetContentRoot(FPaths::EngineContentDir() / TEXT("Editor/Slate/DynamicMaterial"))
84 Вызывает Style->SetCoreContentRoot(FPaths::EngineContentDir() / TEXT("Slate"))
87 Объявляет — const FLinearColor EngineSelectColor = FStyleColors::Primary.GetSpecifiedColor();
88 Объявляет — const FLinearColor EngineSelectHoverColor = FStyleColors::PrimaryHover.GetSpecifiedColor();
89 Объявляет — const FLinearColor EngineSelectPressColor = FStyleColors::PrimaryPress.GetSpecifiedColor();
91 Объявляет — const FLinearColor SelectColor = ReplaceColorAlpha(FStyleColors::Select.GetSpecifiedColor(), 0.9f);
92 Объявляет — const FLinearColor SelectHoverColor = FStyleColors::Select.GetSpecifiedColor();
93 Объявляет — const FLinearColor SelectPressColor = EngineSelectPressColor;
95 Вызывает Style->Set("Color.Select", SelectColor)
96 Вызывает Style->Set("Color.Select.Hover", SelectHoverColor)
97 Вызывает Style->Set("Color.Select.Press", SelectPressColor)
101 Вызывает Style->Set("Icons.Menu.Dropdown", new IMAGE_BRUSH_SVG("Icons/MenuDropdown", Icon16x16))
103 Вызывает Style->Set("Icons.Type.None", new IMAGE_BRUSH("Icons/ValueTypes/None", Icon12x12))
104 Вызывает Style->Set("Icons.Type.Bool", new IMAGE_BRUSH("Icons/ValueTypes/Bool", Icon12x12))
105 Вызывает Style->Set("Icons.Type.Float1", new IMAGE_BRUSH("Icons/ValueTypes/Float1", Icon12x12))
106 Вызывает Style->Set("Icons.Type.Float2", new IMAGE_BRUSH("Icons/ValueTypes/Float2", Icon12x12))
107 Вызывает Style->Set("Icons.Type.Float3_RPY", new IMAGE_BRUSH("Icons/ValueTypes/Float3_RPY", Icon12x12))
108 Вызывает Style->Set("Icons.Type.Float3_RGB", new IMAGE_BRUSH("Icons/ValueTypes/Float3_RGB", Icon12x12))
109 Вызывает Style->Set("Icons.Type.Float3_XYZ", new IMAGE_BRUSH("Icons/ValueTypes/Float3_XYZ", Icon12x12))
110 Вызывает Style->Set("Icons.Type.Float4_RGBA", new IMAGE_BRUSH("Icons/ValueTypes/Float4_RGBA", Icon12x12))
111 Вызывает Style->Set("Icons.Type.Float_Any", new IMAGE_BRUSH("Icons/ValueTypes/Float_Any", Icon12x12))
112 Вызывает Style->Set("Icons.Type.Texture", new IMAGE_BRUSH("Icons/ValueTypes/Texture", Icon12x12))
114 Вызывает Style->Set("Icons.Material.DefaultLit", new IMAGE_BRUSH("Icons/EditorIcons/MaterialTypeDefaultLit", Icon32x32))
115 Вызывает Style->Set("Icons.Material.Unlit", new IMAGE_BRUSH("Icons/EditorIcons/MaterialTypeUnlit", Icon32x32))
117 Вызывает Style->Set("Icons.Lock", new IMAGE_BRUSH_SVG("Icons/EditorIcons/Lock", Icon16x16))
118 Вызывает Style->Set("Icons.Unlock", new IMAGE_BRUSH_SVG("Icons/EditorIcons/Unlock", Icon16x16))
120 Вызывает Style->Set("Icons.Remove", new IMAGE_BRUSH("Icons/EditorIcons/Remove_16px", Icon16x16))
122 Вызывает Style->Set("Icons.Normalize", new IMAGE_BRUSH_SVG("Icons/EditorIcons/Normalize", Icon16x16))
124 Вызывает Style->Set("Icons.Stage.EnabledButton", new IMAGE_BRUSH("Icons/EditorIcons/WhiteBall", Icon8x8))
125 Вызывает Style->Set("Icons.Stage.BaseToggle", new IMAGE_BRUSH("Icons/EditorIcons/BaseToggle_16x", Icon16x16))
126 Вызывает Style->Set("Icons.Stage.MaskToggle", new IMAGE_BRUSH("Icons/EditorIcons/MaskToggle_16x", Icon16x16))
127 Вызывает Style->Set("Icons.Stage.Enabled", new IMAGE_BRUSH_SVG("Icons/EditorIcons/Enable", Icon24x24))
128 Вызывает Style->Set("Icons.Stage.Disabled", new IMAGE_BRUSH_SVG("Icons/EditorIcons/Disable", Icon24x24))
130 Вызывает Style->Set("Icons.Stage.ChainLinked", new IMAGE_BRUSH_SVG("Icons/EditorIcons/ChainLinked", Icon16x16))
131 Вызывает Style->Set("Icons.Stage.ChainUnlinked", new IMAGE_BRUSH_SVG("Icons/EditorIcons/ChainUnlinked", Icon16x16))
132 Вызывает Style->Set("Icons.Stage.ChainLinked.Horizontal", new IMAGE_BRUSH_SVG("Icons/EditorIcons/ChainLinked_Horizontal", Icon24x24))
133 Вызывает Style->Set("Icons.Stage.ChainUnlinked.Horizontal", new IMAGE_BRUSH_SVG("Icons/EditorIcons/ChainUnlinked_Horizontal", Icon24x24))
134 Вызывает Style->Set("Icons.Stage.ChainLinked.Vertical", new IMAGE_BRUSH_SVG("Icons/EditorIcons/ChainLinked_Vertical", Icon24x24))
135 Вызывает Style->Set("Icons.Stage.ChainUnlinked.Vertical", new IMAGE_BRUSH_SVG("Icons/EditorIcons/ChainUnlinked_Vertical", Icon24x24))
137 Вызывает Style->Set("ImageBorder", new FSlateRoundedBoxBrush( FLinearColor::Transparent, 0.0f, FStyleColors::Panel.GetSpecifiedColor(), 6.0f))
141 Вызывает Style->Set("Border.SinglePixel", new BORDER_BRUSH(TEXT("Images/Borders/Border_SinglePixel"), FMargin(1.0f / 4.0f)))
142 Вызывает Style->Set("Border.LeftTopRight", new BORDER_BRUSH(TEXT("Images/Borders/Border_LeftTopRight"), FMargin(1.0f / 4.0f, 1.0f / 2.0f)))
143 Вызывает Style->Set("Border.LeftBottomRight", new BORDER_BRUSH(TEXT("Images/Borders/Border_LeftBottomRight"), FMargin(1.0f / 4.0f, 1.0f / 2.0f)))
144 Вызывает Style->Set("Border.TopLeftBottom", new BORDER_BRUSH(TEXT("Images/Borders/Border_TopLeftBottom"), FMargin(1.0f / 2.0f, 1.0f / 4.0f)))
145 Вызывает Style->Set("Border.TopRightBottom", new BORDER_BRUSH(TEXT("Images/Borders/Border_TopRightBottom"), FMargin(1.0f / 2.0f, 1.0f / 4.0f)))
146 Вызывает Style->Set("Border.Top", new BORDER_BRUSH(TEXT("Images/Borders/Border_Top"), FMargin(0.0f, 1.0f / 2.0f)))
147 Вызывает Style->Set("Border.Bottom", new BORDER_BRUSH(TEXT("Images/Borders/Border_Bottom"), FMargin(0.0f, 1.0f / 2.0f)))
148 Вызывает Style->Set("Border.Left", new BORDER_BRUSH(TEXT("Images/Borders/Border_Left"), FMargin(1.0f / 2.0f, 0.0f)))
149 Вызывает Style->Set("Border.Right", new BORDER_BRUSH(TEXT("Images/Borders/Border_Right"), FMargin(1.0f / 2.0f, 0.0f)))
153 Вызывает Style->Set("HoverHintOnly", FButtonStyle() .SetNormal(FSlateNoResource()) .SetHovered(FSlateRoundedBoxBrush(FLinearColor(1, 1, 1, 0.15f), 4.0f)) .SetPressed(FSlateRoundedBoxBrush(FLinearColor(1, 1, 1, 0.25f), 4.0f)) .SetNormalPadding(FMargin(0, 0, 0, 1)) .SetPressedPadding(FMargin(0, 1, 0, 0)))
160 Вызывает Style->Set("HoverHintOnly.Bordered", FButtonStyle() .SetNormal(FSlateRoundedBoxBrush(FLinearColor::Transparent, 4.0f, FLinearColor(1, 1, 1, 0.25f), 1.0f)) .SetHovered(FSlateRoundedBoxBrush(FLinearColor(1, 1, 1, 0.15f), 4.0f, FLinearColor(1, 1, 1, 0.4f), 1.0f)) .SetPressed(FSlateRoundedBoxBrush(FLinearColor(1, 1, 1, 0.25f), 4.0f, FLinearColor(1, 1, 1, 0.5f), 1.0f)) .SetNormalPadding(FMargin(0, 0, 0, 1)) .SetPressedPadding(FMargin(0, 1, 0, 0)))
167 Вызывает Style->Set("HoverHintOnly.Bordered.Dark", FButtonStyle() .SetNormal(FSlateRoundedBoxBrush(FLinearColor::Transparent, 4.0f, FStyleColors::InputOutline.GetSpecifiedColor(), 1.0f)) .SetHovered(FSlateRoundedBoxBrush(FLinearColor(1, 1, 1, 0.15f), 4.0f, FLinearColor(1, 1, 1, 0.4f), 1.0f)) .SetPressed(FSlateRoundedBoxBrush(FLinearColor(1, 1, 1, 0.25f), 4.0f, FLinearColor(1, 1, 1, 0.5f), 1.0f)) .SetNormalPadding(FMargin(0, 0, 0, 1)) .SetPressedPadding(FMargin(0, 1, 0, 0)))
174 Вызывает SetupLayerViewStyles(Style)
175 Вызывает SetupTextStyles(Style)
179 Объявляет — FEditableTextBoxStyle InlineEditableTextBoxStyle;
180 Вызывает InlineEditableTextBoxStyle.SetPadding(FMargin(0))
181 Вызывает InlineEditableTextBoxStyle.SetBackgroundColor(FSlateColor(FLinearColor::Transparent))
183 Вызывает Style->Set("InlineEditableTextBoxStyle", InlineEditableTextBoxStyle)
185 Возвращает Style
```

<a id="sym-1059899"></a>

## FSubstrateMaterialEditorStyle::SetupLayerViewStyles

Source/Editor/MaterialEditor/Private/SubstrateMaterialEditorStyle.cpp, строка 188 · function

```
void FSubstrateMaterialEditorStyle::SetupLayerViewStyles(const TSharedRef<FSlateStyleSet> & Style)
```

AST · строки 188–291

```
190 Вызывает Style->Set("LayerView.Background", new FSlateRoundedBoxBrush( FStyleColors::Recessed, 6.0f, FStyleColors::Recessed, 0.0f))
193 Вызывает Style->Set("LayerView", FTableViewStyle() .SetBackgroundBrush(*Style->GetBrush("LayerView.Background")) )
197 Объявляет — constexpr float LayerViewItemCornerRadius = 10.0f;
198 Объявляет — constexpr float LayerViewItemBorderWidth = 1.0f;
199 Объявляет — constexpr float DropZoneMargin = 0.25f;
201 Объявляет — const FLinearColor LayerViewItem1FillColor = FStyleColors::Dropdown.GetSpecifiedColor();
202 Объявляет — const FLinearColor LayerViewItem2FillColor = FStyleColors::DropdownOutline.GetSpecifiedColor();
203 Объявляет — constexpr FLinearColor LayerViewItemBorderColor = FLinearColor(0, 0, 0, 1.f);
205 Объявляет — const FLinearColor LayerItemHoverFillColor = FStyleColors::Hover.GetSpecifiedColor();
206 Объявляет — constexpr FLinearColor LayerItemHoverBorderColor = FLinearColor(1, 1, 1, 0.2f);
208 Объявляет — const FLinearColor LayerItemSelectBorderColor = ReplaceColorAlpha(FStyleColors::Select.GetSpecifiedColor(), 0.9f);
210 Вызывает Style->Set("LayerView.Row1.Item", new FSlateRoundedBoxBrush( LayerViewItem1FillColor, LayerViewItemCornerRadius))
212 Вызывает Style->Set("LayerView.Row2.Item", new FSlateRoundedBoxBrush( LayerViewItem2FillColor, LayerViewItemCornerRadius, LayerViewItemBorderColor, LayerViewItemBorderWidth))
215 Вызывает Style->Set("LayerView.Row.Hovered", new FSlateRoundedBoxBrush( LayerItemHoverFillColor, LayerViewItemCornerRadius, LayerItemHoverBorderColor, LayerViewItemBorderWidth))
218 Вызывает Style->Set("LayerView.Row1.ActiveBrush", new FSlateRoundedBoxBrush( LayerViewItem1FillColor, LayerViewItemCornerRadius, LayerItemSelectBorderColor, LayerViewItemBorderWidth))
221 Вызывает Style->Set("LayerView.Row1.ActiveHoveredBrush", new FSlateRoundedBoxBrush( LayerViewItem1FillColor, LayerViewItemCornerRadius, LayerItemSelectBorderColor, LayerViewItemBorderWidth))
224 Вызывает Style->Set("LayerView.Row1.InactiveBrush", new FSlateRoundedBoxBrush( LayerViewItem1FillColor, LayerViewItemCornerRadius))
226 Вызывает Style->Set("LayerView.Row1.InactiveHoveredBrush", new FSlateRoundedBoxBrush( LayerViewItem1FillColor, LayerViewItemCornerRadius))
229 Вызывает Style->Set("LayerView.Row2.ActiveBrush", new FSlateRoundedBoxBrush( LayerViewItem2FillColor, LayerViewItemCornerRadius, LayerItemSelectBorderColor, LayerViewItemBorderWidth))
232 Вызывает Style->Set("LayerView.Row2.ActiveHoveredBrush", new FSlateRoundedBoxBrush( LayerViewItem2FillColor, LayerViewItemCornerRadius, LayerItemSelectBorderColor, LayerViewItemBorderWidth))
235 Вызывает Style->Set("LayerView.Row2.InactiveBrush", new FSlateRoundedBoxBrush( LayerViewItem2FillColor, LayerViewItemCornerRadius, LayerItemSelectBorderColor, LayerViewItemBorderWidth))
238 Вызывает Style->Set("LayerView.Row2.InactiveHoveredBrush", new FSlateRoundedBoxBrush( LayerViewItem2FillColor, LayerViewItemCornerRadius, LayerItemSelectBorderColor, LayerViewItemBorderWidth))
242 Вызывает Style->Set("LayerView.DropIndicatorOnto", new FSlateBoxBrush( FPaths::EngineContentDir() + TEXT("Editor/Slate/Common/DropZoneIndicator_Onto.png"), FMargin(4.0f / 16.0f), Style->GetColor(TEXT("Color.Select.Hover"))))
245 Вызывает Style->Set("LayerView.DropIndicatorAbove", new FSlateBorderBrush( FPaths::EngineContentDir() + TEXT("Editor/Slate/Common/LayersDropZoneDashed_Above.png"), FMargin(DropZoneMargin, DropZoneMargin, 0.f, 0.f), Style->GetColor(TEXT("Color.Select.Hover"))))
248 Вызывает Style->Set("LayerView.DropIndicatorBelow", new FSlateBorderBrush( FPaths::EngineContentDir() + TEXT("Editor/Slate/Common/LayersDropZoneDashed_Below.png"), FMargin(DropZoneMargin, 0, 0, DropZoneMargin), Style->GetColor(TEXT("Color.Select.Hover"))))
252 Вызывает Style->Set("LayerView.Row1", FTableRowStyle() .SetTextColor(FStyleColors::Foreground) .SetSelectedTextColor(FStyleColors::ForegroundHover) .SetEvenRowBackgroundBrush(*Style->GetBrush(TEXT("LayerView.Row1.Item"))) .SetEvenRowBackgroundHoveredBrush(*Style->GetBrush(TEXT("LayerView.Row.Hovered"))) .SetOddRowBackgroundBrush(*Style->GetBrush(TEXT("LayerView.Row1.Item"))) .SetOddRowBackgroundHoveredBrush(*Style->GetBrush(TEXT("LayerView.Row.Hovered"))) .SetSelectorFocusedBrush(*Style->GetBrush(TEXT("LayerView.Row1.ActiveBrush"))) .SetActiveBrush(*Style->GetBrush(TEXT("LayerView.Row1.ActiveBrush"))) .SetActiveHoveredBrush(*Style->GetBrush(TEXT("LayerView.Row1.ActiveHoveredBrush"))) .SetInactiveBrush(*Style->GetBrush(TEXT("LayerView.Row1.InactiveBrush"))) .SetInactiveHoveredBrush(*Style->GetBrush(TEXT("LayerView.Row1.InactiveHoveredBrush"))) .SetDropIndicator_Onto(*Style->GetBrush(TEXT("LayerView.DropIndicatorOnto"))) .SetDropIndicator_Above(*Style->GetBrush(TEXT("LayerView.DropIndicatorAbove"))) .SetDropIndicator_Below(*Style->GetBrush(TEXT("LayerView.DropIndicatorBelow"))) )
268 Вызывает Style->Set("LayerView.Row2", FTableRowStyle() .SetTextColor(FStyleColors::Foreground) .SetSelectedTextColor(FStyleColors::ForegroundHover) .SetEvenRowBackgroundBrush(*Style->GetBrush(TEXT("LayerView.Row2.Item"))) .SetEvenRowBackgroundHoveredBrush(*Style->GetBrush(TEXT("LayerView.Row.Hovered"))) .SetOddRowBackgroundBrush(*Style->GetBrush(TEXT("LayerView.Row2.Item"))) .SetOddRowBackgroundHoveredBrush(*Style->GetBrush(TEXT("LayerView.Row.Hovered"))) .SetSelectorFocusedBrush(*Style->GetBrush(TEXT("LayerView.Row2.ActiveBrush"))) .SetActiveBrush(*Style->GetBrush(TEXT("LayerView.Row2.ActiveBrush"))) .SetActiveHoveredBrush(*Style->GetBrush(TEXT("LayerView.Row2.ActiveHoveredBrush"))) .SetInactiveBrush(*Style->GetBrush(TEXT("LayerView.Row2.InactiveBrush"))) .SetInactiveHoveredBrush(*Style->GetBrush(TEXT("LayerView.Row2.InactiveHoveredBrush"))) .SetDropIndicator_Onto(*Style->GetBrush(TEXT("LayerView.DropIndicatorOnto"))) .SetDropIndicator_Above(*Style->GetBrush(TEXT("LayerView.DropIndicatorAbove"))) .SetDropIndicator_Below(*Style->GetBrush(TEXT("LayerView.DropIndicatorBelow"))) )
284 Вызывает Style->Set("LayerView.AddIcon", new IMAGE_BRUSH("Icons/EditorIcons/LayerAdd", Icon16x16))
285 Вызывает Style->Set("LayerView.DuplicateIcon", new IMAGE_BRUSH("Icons/EditorIcons/Duplicate_40x", Icon40x40))
286 Вызывает Style->Set("LayerView.RemoveIcon", new IMAGE_BRUSH("Icons/EditorIcons/LayerRemove", Icon16x16))
288 Вызывает Style->Set("LayerView.Row.Handle", new IMAGE_BRUSH_SVG("Icons/DragHandle", Icon16x16))
290 Вызывает Style->Set("LayerView.Row.OuterRoundBrush", new FSlateRoundedBoxBrush(FStyleColors::Recessed, 15.0f, FStyleColors::Recessed, 1.0f))
```

<a id="sym-1059900"></a>

## FSubstrateMaterialEditorStyle::SetupTextStyles

Source/Editor/MaterialEditor/Private/SubstrateMaterialEditorStyle.cpp, строка 293 · function

```
void FSubstrateMaterialEditorStyle::SetupTextStyles(const TSharedRef<FSlateStyleSet> & Style)
```

AST · строки 293–367

```
295 Объявляет — const FTextBlockStyle NormalTextStyle(FAppStyle::GetWidgetStyle<FTextBlockStyle>(TEXT("NormalText")));
297 Объявляет — const FLinearColor LayerViewItemTextShadowColor = FLinearColor(0.0f, 0.0f, 0.0f, 0.5f);
299 Объявляет — FFontOutlineSettings HandleFontOutline;
300 Записывает в HandleFontOutline.OutlineColor значение LayerViewItemTextShadowColor
301 Записывает в HandleFontOutline.OutlineSize значение 1
303 Объявляет — FTextBlockStyle SmallTextStyle(NormalTextStyle);
304 Вызывает SmallTextStyle.SetFont(DEFAULT_FONT("Regular", 8))
305 Вызывает Style->Set("SmallFont", SmallTextStyle)
307 Объявляет — FTextBlockStyle RegularTextStyle(NormalTextStyle);
308 Вызывает RegularTextStyle.SetFont(DEFAULT_FONT("Regular", 10))
309 Вызывает Style->Set("RegularFont", RegularTextStyle)
311 Объявляет — FTextBlockStyle BoldTextStyle(NormalTextStyle);
312 Вызывает BoldTextStyle.SetFont(DEFAULT_FONT("Bold", 10))
313 Вызывает Style->Set("BoldFont", BoldTextStyle)
315 Вызывает Style->Set("ActorName", RegularTextStyle)
317 Объявляет — FTextBlockStyle ActorNameBigTextStyle(NormalTextStyle);
318 Вызывает ActorNameBigTextStyle.SetFont(DEFAULT_FONT("Regular", 14))
319 Вызывает Style->Set("ActorNameBig", ActorNameBigTextStyle)
321 Объявляет — FTextBlockStyle ComponentNameBigTextStyle(NormalTextStyle);
322 Вызывает ComponentNameBigTextStyle.SetFont(DEFAULT_FONT("Regular", 12))
323 Вызывает Style->Set("ComponentNameBig", ComponentNameBigTextStyle)
325 Объявляет — FTextBlockStyle SlotLayerInfoTextStyle(NormalTextStyle);
326 Вызывает SlotLayerInfoTextStyle.SetFont(DEFAULT_FONT("Italic", 8))
327 Вызывает Style->Set("SlotLayerInfo", SlotLayerInfoTextStyle)
329 Объявляет — FSlateFontInfo LayerViewItemFont = DEFAULT_FONT("Bold", 12);
330 Записывает в LayerViewItemFont.OutlineSettings значение HandleFontOutline
331 Вызывает Style->Set("LayerView.Row.Font", LayerViewItemFont)
333 Вызывает Style->Set("LayerView.Row.HandleFont", RegularTextStyle)
335 Объявляет — FTextBlockStyle LayerViewItemTextStyle(NormalTextStyle);
337 Вызывает Style->Set("LayerView.Row.HeaderText", FTextBlockStyle(LayerViewItemTextStyle) .SetColorAndOpacity(FStyleColors::Foreground) .SetFont(LayerViewItemFont))
342 Вызывает Style->Set("LayerView.Row.HeaderText.Small", FTextBlockStyle(LayerViewItemTextStyle) .SetColorAndOpacity(FStyleColors::Foreground) .SetFont(RegularTextStyle.Font))
347 Объявляет — FTextBlockStyle StagePropertyDetailsTextStyle(NormalTextStyle);
348 Вызывает StagePropertyDetailsTextStyle.SetFont(DEFAULT_FONT("Regular", 12))
349 Вызывает Style->Set("Font.Stage.Details", StagePropertyDetailsTextStyle)
351 Вызывает Style->Set("Font.Stage.Details.Bold", BoldTextStyle)
353 Объявляет — FTextBlockStyle StagePropertyDetailsSmallTextStyle(NormalTextStyle);
354 Вызывает StagePropertyDetailsSmallTextStyle.SetFont(IDetailLayoutBuilder::GetDetailFont())
355 Вызывает Style->Set("Font.Stage.Details.Small", StagePropertyDetailsSmallTextStyle)
357 Объявляет — FTextBlockStyle StagePropertyDetailsSmallBoldTextStyle(NormalTextStyle);
358 Вызывает StagePropertyDetailsSmallBoldTextStyle.SetFont(IDetailLayoutBuilder::GetDetailFontBold())
359 Вызывает Style->Set("Font.Stage.Details.Small.Bold", StagePropertyDetailsSmallBoldTextStyle)
361 Вызывает Style->Set("Font.Stage.Details.Small.Bold", FTextBlockStyle(NormalTextStyle) .SetFont(IDetailLayoutBuilder::GetDetailFontBold()))
364 Вызывает Style->Set("LayerView.Row.SlabWithoutAttributes", FTextBlockStyle(ComponentNameBigTextStyle) .SetColorAndOpacity(FStyleColors::SelectInactive))
```

<a id="sym-1059901"></a>

## FSubstrateMaterialEditorStyle::Initialize

Source/Editor/MaterialEditor/Private/SubstrateMaterialEditorStyle.h, строка 11 · prototype

```
void FSubstrateMaterialEditorStyle::Initialize()
```

[Разбор связанной реализации](symbols-1060.md#sym-1059891)

<a id="sym-1059902"></a>

## FSubstrateMaterialEditorStyle::Shutdown

Source/Editor/MaterialEditor/Private/SubstrateMaterialEditorStyle.h, строка 12 · prototype

```
void FSubstrateMaterialEditorStyle::Shutdown()
```

[Разбор связанной реализации](symbols-1060.md#sym-1059892)

<a id="sym-1059903"></a>

## FSubstrateMaterialEditorStyle::GetStyleSetName

Source/Editor/MaterialEditor/Private/SubstrateMaterialEditorStyle.h, строка 14 · prototype

```
FName FSubstrateMaterialEditorStyle::GetStyleSetName()
```

[Разбор связанной реализации](symbols-1060.md#sym-1059893)

<a id="sym-1059904"></a>

## FSubstrateMaterialEditorStyle::Get

Source/Editor/MaterialEditor/Private/SubstrateMaterialEditorStyle.h, строка 15 · prototype

```
const ISlateStyle & FSubstrateMaterialEditorStyle::Get()
```

[Разбор связанной реализации](symbols-1060.md#sym-1059894)

<a id="sym-1059905"></a>

## FSubstrateMaterialEditorStyle::GetColor

Source/Editor/MaterialEditor/Private/SubstrateMaterialEditorStyle.h, строка 17 · prototype

```
FLinearColor FSubstrateMaterialEditorStyle::GetColor(const FName & InName)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059895)

<a id="sym-1059906"></a>

## FSubstrateMaterialEditorStyle::GetBrush

Source/Editor/MaterialEditor/Private/SubstrateMaterialEditorStyle.h, строка 18 · prototype

```
const FSlateBrush * FSubstrateMaterialEditorStyle::GetBrush(const FName & InName)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059896)

<a id="sym-1059907"></a>

## FSubstrateMaterialEditorStyle::Create

Source/Editor/MaterialEditor/Private/SubstrateMaterialEditorStyle.h, строка 23 · prototype

```
TSharedRef<FSlateStyleSet> FSubstrateMaterialEditorStyle::Create()
```

[Разбор связанной реализации](symbols-1060.md#sym-1059898)

<a id="sym-1059908"></a>

## FSubstrateMaterialEditorStyle::SetupLayerViewStyles

Source/Editor/MaterialEditor/Private/SubstrateMaterialEditorStyle.h, строка 25 · prototype

```
void FSubstrateMaterialEditorStyle::SetupLayerViewStyles(const TSharedRef<FSlateStyleSet> & Style)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059899)

<a id="sym-1059909"></a>

## FSubstrateMaterialEditorStyle::SetupTextStyles

Source/Editor/MaterialEditor/Private/SubstrateMaterialEditorStyle.h, строка 26 · prototype

```
void FSubstrateMaterialEditorStyle::SetupTextStyles(const TSharedRef<FSlateStyleSet> & Style)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059900)

<a id="sym-1059910"></a>

## FMaterialGraphEditorSummoner::OnTabActivated

Source/Editor/MaterialEditor/Private/Tabs/MaterialEditorTabFactories.cpp, строка 19 · function

```
void FMaterialGraphEditorSummoner::OnTabActivated(TSharedPtr<SDockTab> Tab) const
```

AST · строки 19–23

```
21 Объявляет — TSharedRef<SGraphEditor> GraphEditor = StaticCastSharedRef<SGraphEditor>(Tab->GetContent());
22 Вызывает MaterialEditorPtr.Pin()->OnGraphEditorFocused(GraphEditor)
```

<a id="sym-1059911"></a>

## FMaterialGraphEditorSummoner::OnTabBackgrounded

Source/Editor/MaterialEditor/Private/Tabs/MaterialEditorTabFactories.cpp, строка 25 · function

```
void FMaterialGraphEditorSummoner::OnTabBackgrounded(TSharedPtr<SDockTab> Tab) const
```

AST · строки 25–29

```
27 Объявляет — TSharedRef<SGraphEditor> GraphEditor = StaticCastSharedRef<SGraphEditor>(Tab->GetContent());
28 Вызывает MaterialEditorPtr.Pin()->OnGraphEditorBackgrounded(GraphEditor)
```

<a id="sym-1059912"></a>

## FMaterialGraphEditorSummoner::OnTabRefreshed

Source/Editor/MaterialEditor/Private/Tabs/MaterialEditorTabFactories.cpp, строка 31 · function

```
void FMaterialGraphEditorSummoner::OnTabRefreshed(TSharedPtr<SDockTab> Tab) const
```

AST · строки 31–35

```
33 Объявляет — TSharedRef<SGraphEditor> GraphEditor = StaticCastSharedRef<SGraphEditor>(Tab->GetContent());
34 Вызывает GraphEditor->NotifyGraphChanged()
```

<a id="sym-1059913"></a>

## FMaterialGraphEditorSummoner::SaveState

Source/Editor/MaterialEditor/Private/Tabs/MaterialEditorTabFactories.cpp, строка 37 · function

```
void FMaterialGraphEditorSummoner::SaveState(TSharedPtr<SDockTab> Tab,TSharedPtr<FTabPayload> Payload) const
```

AST · строки 37–46

```
39 Объявляет — TSharedRef<SGraphEditor> GraphEditor = StaticCastSharedRef<SGraphEditor>(Tab->GetContent());
41 Объявляет — FVector2f ViewLocation;
42 Объявляет — float ZoomAmount;
43 Вызывает GraphEditor->GetViewLocation(ViewLocation, ZoomAmount)
45 Объявляет — UEdGraph* Graph = Payload->IsValid() ? FTabPayload_UObject::CastChecked<UEdGraph>(Payload) : nullptr;
```

<a id="sym-1059914"></a>

## FMaterialGraphEditorSummoner::FMaterialGraphEditorSummoner

Source/Editor/MaterialEditor/Private/Tabs/MaterialEditorTabFactories.cpp, строка 48 · function

```
FMaterialGraphEditorSummoner::FMaterialGraphEditorSummoner(TSharedPtr<class FMaterialEditor> InMaterialEditorPtr,FOnCreateGraphEditorWidget CreateGraphEditorWidgetCallback)
```

AST · строки 48–52

```
48 Инициализирует — : FDocumentTabFactoryForObjects<UEdGraph>("Document", InMaterialEditorPtr) , MaterialEditorPtr(InMaterialEditorPtr) , OnCreateGraphEditorWidget(CreateGraphEditorWidgetCallback)
51 Пустое тело функции.
```

<a id="sym-1059915"></a>

## FMaterialGraphEditorSummoner::RegisterTabSpawner

Source/Editor/MaterialEditor/Private/Tabs/MaterialEditorTabFactories.cpp, строка 54 · function

```
FTabSpawnerEntry & FMaterialGraphEditorSummoner::RegisterTabSpawner(TSharedRef<FTabManager> InTabManager,const FApplicationMode * CurrentApplicationMode) const
```

Границы Ctags · строки 54–77

```
56 Объявляет — FWorkflowTabSpawnInfo SpawnInfo;
57 Записывает в SpawnInfo.TabManager значение InTabManager
58 Записывает в SpawnInfo.Payload значение FTabPayload_UObject::Make(MaterialEditorPtr.Pin()->Material->MaterialGraph)
60 Объявляет — TWeakPtr<FTabManager> WeakTabManager(InTabManager);
61 Объявляет — FTabSpawnerEntry& SpawnerEntry = InTabManager->RegisterTabSpawner(GetIdentifier(), FOnSpawnTab::CreateSP(this, &FMaterialGraphEditorSummoner::OnSpawnTab, WeakTabManager), FCanSpawnTab::CreateSP(this, &FMaterialGraphEditorSummoner::CanSpawnTab, WeakTabManager)) .SetDisplayName(LOCTEXT("GraphTabName", "Graph"));
64 Если (CurrentApplicationMode)
66   Вызывает SpawnerEntry.SetGroup(CurrentApplicationMode->GetWorkspaceMenuCategory())
70 Объявляет — const FSlateIcon& TabSpawnerIcon = GetTabSpawnerIcon(SpawnInfo);
71 Если (TabSpawnerIcon.IsSet())
73   Вызывает SpawnerEntry.SetIcon(TabSpawnerIcon)
76 Возвращает SpawnerEntry
```

<a id="sym-1059916"></a>

## FMaterialGraphEditorSummoner::SpawnTab

Source/Editor/MaterialEditor/Private/Tabs/MaterialEditorTabFactories.cpp, строка 79 · function

```
TSharedRef<SDockTab> FMaterialGraphEditorSummoner::SpawnTab(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 79–87

```
81 Объявляет — TSharedPtr<FDocumentTracker> DocumentManager = MaterialEditorPtr.Pin()->DocumentManager;
84 Возвращает DocumentManager->GetActiveTab().IsValid() ? DocumentManager->GetActiveTab().ToSharedRef() : DocumentManager->OpenDocument(Info.Payload, FDocumentTracker::SpawnManagedDocument).ToSharedRef()
```

<a id="sym-1059917"></a>

## FMaterialGraphEditorSummoner::OnSpawnTab

Source/Editor/MaterialEditor/Private/Tabs/MaterialEditorTabFactories.cpp, строка 89 · function

```
TSharedRef<SDockTab> FMaterialGraphEditorSummoner::OnSpawnTab(const FSpawnTabArgs & SpawnArgs,TWeakPtr<FTabManager> WeakTabManager) const
```

AST · строки 89–96

```
91 Объявляет — FWorkflowTabSpawnInfo SpawnInfo;
92 Записывает в SpawnInfo.TabManager значение WeakTabManager.Pin()
93 Записывает в SpawnInfo.Payload значение FTabPayload_UObject::Make(MaterialEditorPtr.Pin()->Material->MaterialGraph)
95 Возвращает SpawnInfo.TabManager.IsValid() ? SpawnTab(SpawnInfo) : SNew(SDockTab)
```

<a id="sym-1059918"></a>

## FMaterialGraphEditorSummoner::CreateTabBodyForObject

Source/Editor/MaterialEditor/Private/Tabs/MaterialEditorTabFactories.cpp, строка 98 · function

```
TSharedRef<SWidget> FMaterialGraphEditorSummoner::CreateTabBodyForObject(const FWorkflowTabSpawnInfo & Info,UEdGraph * DocumentID) const
```

AST · строки 98–102

```
100 Вызывает check(Info.TabInfo.IsValid())
101 Возвращает OnCreateGraphEditorWidget.Execute(Info.TabInfo.ToSharedRef(), DocumentID)
```

<a id="sym-1059919"></a>

## FMaterialGraphEditorSummoner::GetTabIconForObject

Source/Editor/MaterialEditor/Private/Tabs/MaterialEditorTabFactories.cpp, строка 104 · function

```
const FSlateBrush * FMaterialGraphEditorSummoner::GetTabIconForObject(const FWorkflowTabSpawnInfo & Info,UEdGraph * DocumentID) const
```

AST · строки 104–107

```
106 Возвращает FAppStyle::GetBrush(TEXT("GraphEditor.EventGraph_16x"))
```

<a id="sym-1059920"></a>

## FMaterialGraphEditorSummoner::CreateTabHistoryNode

Source/Editor/MaterialEditor/Private/Tabs/MaterialEditorTabFactories.cpp, строка 109 · function

```
TSharedRef<FGenericTabHistory> FMaterialGraphEditorSummoner::CreateTabHistoryNode(TSharedPtr<FTabPayload> Payload)
```

AST · строки 109–112

```
111 Возвращает MakeShareable(new FMaterialGraphTabHistory(SharedThis(this), Payload))
```

<a id="sym-1059921"></a>

## FMaterialGraphTabHistory::EvokeHistory

Source/Editor/MaterialEditor/Private/Tabs/MaterialEditorTabFactories.cpp, строка 117 · function

```
void FMaterialGraphTabHistory::EvokeHistory(TSharedPtr<FTabInfo> InTabInfo,bool bPrevTabMatches)
```

AST · строки 117–134

```
119 Объявляет — FWorkflowTabSpawnInfo SpawnInfo;
120 Записывает в SpawnInfo.Payload значение Payload
121 Записывает в SpawnInfo.TabInfo значение InTabInfo
123 Если (bPrevTabMatches)
125   Объявляет — TSharedPtr<SDockTab> DockTab = InTabInfo->GetTab().Pin();
126   Записывает в GraphEditor значение StaticCastSharedRef<SGraphEditor>(DockTab->GetContent())
128 Иначе
130   Объявляет — TSharedRef< SGraphEditor > GraphEditorRef = StaticCastSharedRef< SGraphEditor >(FactoryPtr.Pin()->CreateTabBody(SpawnInfo));
131   Записывает в GraphEditor значение GraphEditorRef
132   Вызывает FactoryPtr.Pin()->UpdateTab(InTabInfo->GetTab().Pin(), SpawnInfo, GraphEditorRef)
```

<a id="sym-1059922"></a>

## FMaterialGraphTabHistory::SaveHistory

Source/Editor/MaterialEditor/Private/Tabs/MaterialEditorTabFactories.cpp, строка 136 · function

```
void FMaterialGraphTabHistory::SaveHistory()
```

AST · строки 136–144

```
138 Если (IsHistoryValid())
140   Вызывает check(GraphEditor.IsValid())
141   Вызывает GraphEditor.Pin()->GetViewLocation(SavedLocation, SavedZoomAmount)
142   Вызывает GraphEditor.Pin()->GetViewBookmark(SavedBookmarkId)
```

<a id="sym-1059923"></a>

## FMaterialGraphTabHistory::RestoreHistory

Source/Editor/MaterialEditor/Private/Tabs/MaterialEditorTabFactories.cpp, строка 146 · function

```
void FMaterialGraphTabHistory::RestoreHistory()
```

AST · строки 146–153

```
148 Если (IsHistoryValid())
150   Вызывает check(GraphEditor.IsValid())
151   Вызывает GraphEditor.Pin()->SetViewLocation(SavedLocation, SavedZoomAmount, SavedBookmarkId)
```

<a id="sym-1059924"></a>

## FMaterialGraphEditorSummoner::DECLARE_DELEGATE_RetVal_TwoParams

Source/Editor/MaterialEditor/Private/Tabs/MaterialEditorTabFactories.h, строка 29 · prototype

```
FMaterialGraphEditorSummoner::DECLARE_DELEGATE_RetVal_TwoParams(TSharedRef<SGraphEditor>,FOnCreateGraphEditorWidget,TSharedRef<FTabInfo>,UEdGraph *)
```

Явное объявление · строки 29–29

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedRef<SGraphEditor>,FOnCreateGraphEditorWidget,TSharedRef<FTabInfo>,UEdGraph *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-1059925"></a>

## FMaterialGraphEditorSummoner::FMaterialGraphEditorSummoner

Source/Editor/MaterialEditor/Private/Tabs/MaterialEditorTabFactories.h, строка 31 · prototype

```
FMaterialGraphEditorSummoner::FMaterialGraphEditorSummoner(TSharedPtr<class FMaterialEditor> InMaterialEditorPtr,FOnCreateGraphEditorWidget CreateGraphEditorWidgetCallback)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059914)

<a id="sym-1059926"></a>

## FMaterialGraphEditorSummoner::OnTabActivated

Source/Editor/MaterialEditor/Private/Tabs/MaterialEditorTabFactories.h, строка 33 · prototype

```
void FMaterialGraphEditorSummoner::OnTabActivated(TSharedPtr<SDockTab> Tab) const
```

[Разбор связанной реализации](symbols-1060.md#sym-1059910)

<a id="sym-1059927"></a>

## FMaterialGraphEditorSummoner::OnTabBackgrounded

Source/Editor/MaterialEditor/Private/Tabs/MaterialEditorTabFactories.h, строка 35 · prototype

```
void FMaterialGraphEditorSummoner::OnTabBackgrounded(TSharedPtr<SDockTab> Tab) const
```

[Разбор связанной реализации](symbols-1060.md#sym-1059911)

<a id="sym-1059928"></a>

## FMaterialGraphEditorSummoner::OnTabRefreshed

Source/Editor/MaterialEditor/Private/Tabs/MaterialEditorTabFactories.h, строка 37 · prototype

```
void FMaterialGraphEditorSummoner::OnTabRefreshed(TSharedPtr<SDockTab> Tab) const
```

[Разбор связанной реализации](symbols-1060.md#sym-1059912)

<a id="sym-1059929"></a>

## FMaterialGraphEditorSummoner::SaveState

Source/Editor/MaterialEditor/Private/Tabs/MaterialEditorTabFactories.h, строка 39 · prototype

```
void FMaterialGraphEditorSummoner::SaveState(TSharedPtr<SDockTab> Tab,TSharedPtr<FTabPayload> Payload) const
```

[Разбор связанной реализации](symbols-1060.md#sym-1059913)

<a id="sym-1059930"></a>

## FMaterialGraphEditorSummoner::RegisterTabSpawner

Source/Editor/MaterialEditor/Private/Tabs/MaterialEditorTabFactories.h, строка 41 · prototype

```
FTabSpawnerEntry & FMaterialGraphEditorSummoner::RegisterTabSpawner(TSharedRef<FTabManager> TabManager,const FApplicationMode * CurrentApplicationMode) const
```

[Разбор связанной реализации](symbols-1060.md#sym-1059915)

<a id="sym-1059931"></a>

## FMaterialGraphEditorSummoner::ConstructTabNameForObject

Source/Editor/MaterialEditor/Private/Tabs/MaterialEditorTabFactories.h, строка 44 · function

```
TAttribute<FText> FMaterialGraphEditorSummoner::ConstructTabNameForObject(UEdGraph * DocumentID) const
```

AST · строки 44–70

```
46 Объявляет — auto GetGraphDisplayName = [](UEdGraph* Graph) { if (Graph) { if (const UEdGraphSchema* Schema = Graph->GetSchema()) { FGraphDisplayInfo Info; Schema->GetGraphDisplayInformation(*Graph, /*out*/ Info); return Info.DisplayName; } else { // if we don't have a schema, we're dealing with a malformed (or incomplete graph)... // possibly in the midst of some transaction - here we return the object's outer path 
					// so we can at least get some context as to which graph we're referring return FText::FromString(Graph->GetPathName()); } } return LOCTEXT("UnknownGraphName", "UNKNOWN"); };
69 Возвращает TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateLambda(GetGraphDisplayName, DocumentID))
```

<a id="sym-1059932"></a>

## FMaterialGraphEditorSummoner::ConstructTabNameForObject::__anonb649e9e60102

Source/Editor/MaterialEditor/Private/Tabs/MaterialEditorTabFactories.h, строка 47 · function

```
FMaterialGraphEditorSummoner::ConstructTabNameForObject::__anonb649e9e60102(UEdGraph* Graph)
```

Лямбда AST · строки 47–67

```
46 Захват лямбды — []
48 Если (Graph)
50   Если (const UEdGraphSchema* Schema = Graph->GetSchema())
52     Объявляет — FGraphDisplayInfo Info;
53     Вызывает Schema->GetGraphDisplayInformation(*Graph, /*out*/ Info)
55     Возвращает Info.DisplayName
57   Иначе
62     Возвращает FText::FromString(Graph->GetPathName())
66 Возвращает LOCTEXT("UnknownGraphName", "UNKNOWN")
```

<a id="sym-1059933"></a>

## FMaterialGraphEditorSummoner::SpawnTab

Source/Editor/MaterialEditor/Private/Tabs/MaterialEditorTabFactories.h, строка 72 · prototype

```
TSharedRef<SDockTab> FMaterialGraphEditorSummoner::SpawnTab(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-1060.md#sym-1059916)

<a id="sym-1059934"></a>

## FMaterialGraphEditorSummoner::OnSpawnTab

Source/Editor/MaterialEditor/Private/Tabs/MaterialEditorTabFactories.h, строка 74 · prototype

```
TSharedRef<SDockTab> FMaterialGraphEditorSummoner::OnSpawnTab(const FSpawnTabArgs & SpawnArgs,TWeakPtr<FTabManager> WeakTabManager) const
```

[Разбор связанной реализации](symbols-1060.md#sym-1059917)

<a id="sym-1059935"></a>

## FMaterialGraphEditorSummoner::CreateTabBodyForObject

Source/Editor/MaterialEditor/Private/Tabs/MaterialEditorTabFactories.h, строка 76 · prototype

```
TSharedRef<SWidget> FMaterialGraphEditorSummoner::CreateTabBodyForObject(const FWorkflowTabSpawnInfo & Info,UEdGraph * DocumentID) const
```

[Разбор связанной реализации](symbols-1060.md#sym-1059918)

<a id="sym-1059936"></a>

## FMaterialGraphEditorSummoner::GetTabIconForObject

Source/Editor/MaterialEditor/Private/Tabs/MaterialEditorTabFactories.h, строка 78 · prototype

```
const FSlateBrush * FMaterialGraphEditorSummoner::GetTabIconForObject(const FWorkflowTabSpawnInfo & Info,UEdGraph * DocumentID) const
```

[Разбор связанной реализации](symbols-1060.md#sym-1059919)

<a id="sym-1059937"></a>

## FMaterialGraphEditorSummoner::CreateTabHistoryNode

Source/Editor/MaterialEditor/Private/Tabs/MaterialEditorTabFactories.h, строка 80 · prototype

```
TSharedRef<FGenericTabHistory> FMaterialGraphEditorSummoner::CreateTabHistoryNode(TSharedPtr<FTabPayload> Payload)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059920)

<a id="sym-1059938"></a>

## FMaterialGraphTabHistory::FMaterialGraphTabHistory

Source/Editor/MaterialEditor/Private/Tabs/MaterialEditorTabFactories.h, строка 98 · function

```
FMaterialGraphTabHistory::FMaterialGraphTabHistory(TSharedPtr<FDocumentTabFactory> InFactory,TSharedPtr<FTabPayload> InPayload)
```

AST · строки 98–104

```
99 Инициализирует — : FGenericTabHistory(InFactory, InPayload) , SavedLocation(FVector2f::ZeroVector) , SavedZoomAmount(INDEX_NONE)
102 Пустое тело функции.
```

<a id="sym-1059939"></a>

## FMaterialGraphTabHistory::EvokeHistory

Source/Editor/MaterialEditor/Private/Tabs/MaterialEditorTabFactories.h, строка 106 · prototype

```
void FMaterialGraphTabHistory::EvokeHistory(TSharedPtr<FTabInfo> InTabInfo,bool bPrevTabMatches)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059921)

<a id="sym-1059940"></a>

## FMaterialGraphTabHistory::SaveHistory

Source/Editor/MaterialEditor/Private/Tabs/MaterialEditorTabFactories.h, строка 108 · prototype

```
void FMaterialGraphTabHistory::SaveHistory()
```

[Разбор связанной реализации](symbols-1060.md#sym-1059922)

<a id="sym-1059941"></a>

## FMaterialGraphTabHistory::RestoreHistory

Source/Editor/MaterialEditor/Private/Tabs/MaterialEditorTabFactories.h, строка 110 · prototype

```
void FMaterialGraphTabHistory::RestoreHistory()
```

[Разбор связанной реализации](symbols-1060.md#sym-1059923)

<a id="sym-1059942"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Editor/MaterialEditor/Private/Tests/MaterialEditorTests.cpp, строка 27 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogEditorMaterialEditorPromotionTests,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1059943"></a>

## MaterialEditorPromotionTestUtils::TestSettings

Source/Editor/MaterialEditor/Private/Tests/MaterialEditorTests.cpp, строка 37 · function

```
FMaterialEditorPromotionSettings MaterialEditorPromotionTestUtils::TestSettings()
```

AST · строки 37–43

```
39 Объявляет — UAutomationTestSettings const* AutomationTestSettings = GetDefault<UAutomationTestSettings>();
40 Вызывает check(AutomationTestSettings)
42 Возвращает AutomationTestSettings->MaterialEditorPromotionTest
```

<a id="sym-1059944"></a>

## MaterialEditorPromotionTestUtils::AssignNormalToMaterial

Source/Editor/MaterialEditor/Private/Tests/MaterialEditorTests.cpp, строка 52 · function

```
bool MaterialEditorPromotionTestUtils::AssignNormalToMaterial(UTexture * InNormalTexture,UMaterial * InMaterial)
```

AST · строки 52–78

```
54 Объявляет — IAssetEditorInstance* OpenEditor = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->FindEditorForAsset(InMaterial, true);
55 Объявляет — IMaterialEditor* CurrentMaterialEditor = (IMaterialEditor*)OpenEditor;
58 Объявляет — UMaterialExpressionTextureSample* NewTextureSampleExpression = Cast<UMaterialExpressionTextureSample>(CurrentMaterialEditor->CreateNewMaterialExpression(UMaterialExpressionTextureSample::StaticClass(), FVector2D(100.f, 200.f), true, true));
59 Если (NewTextureSampleExpression)
61   Вызывает UE_LOGF(LogEditorMaterialEditorPromotionTests, Display, "Created a new texture sample expression")
62   Записывает в NewTextureSampleExpression->Texture значение InNormalTexture
63   Записывает в NewTextureSampleExpression->SamplerType значение EMaterialSamplerType::SAMPLERTYPE_Normal
64   Вызывает UE_LOGF(LogEditorMaterialEditorPromotionTests, Display, "Assigned the normal map texture to the new node")
65   Объявляет — UMaterial* EditorMaterial = Cast<UMaterial>(CurrentMaterialEditor->GetMaterialInterface());
66   Объявляет — UMaterialGraph* MaterialGraph = EditorMaterial->MaterialGraph;
67   Вызывает EditorMaterial->GetEditorOnlyData()->Normal.Connect(0, NewTextureSampleExpression)
68   Вызывает UE_LOGF(LogEditorMaterialEditorPromotionTests, Display, "Connected the new node to the normal pin")
69   Вызывает MaterialGraph->LinkGraphNodesFromMaterial()
71   Возвращает true
73 Иначе
75   Вызывает UE_LOGF(LogEditorMaterialEditorPromotionTests, Error, "Could not add a texture sample to %ls", *InMaterial->GetName())
76   Возвращает true
```

<a id="sym-1059945"></a>

## MaterialEditorPromotionTestUtils::GetAssetFromPackagePath

Source/Editor/MaterialEditor/Private/Tests/MaterialEditorTests.cpp, строка 81 · function

```
AssetType * MaterialEditorPromotionTestUtils::GetAssetFromPackagePath(const FString & PackagePath)
```

AST · строки 81–85

```
83 Объявляет — FAssetData AssetData = FAutomationEditorCommonUtils::GetAssetDataFromPackagePath(PackagePath);
84 Возвращает Cast<AssetType>(AssetData.GetAsset())
```

<a id="sym-1059946"></a>

## MaterialEditorPromotionTestHelper::FMaterialEditorPromotionTest::FMaterialEditorPromotionTest

Source/Editor/MaterialEditor/Private/Tests/MaterialEditorTests.cpp, строка 119 · function

```
MaterialEditorPromotionTestHelper::FMaterialEditorPromotionTest::FMaterialEditorPromotionTest(FAutomationTestExecutionInfo * InExecutionInfo)
```

AST · строки 119–129

```
119 Инициализирует — : CurrentStage(0)
122 Вызывает FMemory::Memzero(this, sizeof(FMaterialEditorPromotionTest))
124 Записывает в TestExecutionInfo значение InExecutionInfo
127 Вызывает TestStages.Add(&MaterialEditorPromotionTestHelper::FMaterialEditorPromotionTest::ContentBrowser_CreateAMaterial_Part1)
128 Вызывает TestStages.Add(&MaterialEditorPromotionTestHelper::FMaterialEditorPromotionTest::ContentBrowser_CreateAMaterial_Part2)
```

<a id="sym-1059947"></a>

## MaterialEditorPromotionTestHelper::FMaterialEditorPromotionTest::Update

Source/Editor/MaterialEditor/Private/Tests/MaterialEditorTests.cpp, строка 133 · function

```
bool MaterialEditorPromotionTestHelper::FMaterialEditorPromotionTest::Update()
```

AST с фрагментами · строки 133–141

```
135 Объявляет — bool bStageComplete = (this->*TestStages[CurrentStage])();
136 Если (bStageComplete)
138   Операция — CurrentStage++
140 Возвращает CurrentStage >= TestStages.Num()
```

<a id="sym-1059948"></a>

## MaterialEditorPromotionTestHelper::FMaterialEditorPromotionTest::ContentBrowser_CreateAMaterial_Part1

Source/Editor/MaterialEditor/Private/Tests/MaterialEditorTests.cpp, строка 149 · function

```
bool MaterialEditorPromotionTestHelper::FMaterialEditorPromotionTest::ContentBrowser_CreateAMaterial_Part1()
```

AST · строки 149–181

```
151 Объявляет — FString DiffuseTexturePackagePath = MaterialEditorPromotionTestUtils::TestSettings().DefaultDiffuseTexture.FilePath;
152 Если (!(DiffuseTexturePackagePath.Len() > 0))
154   Вызывает UE_LOGF(LogEditorMaterialEditorPromotionTests, Warning, "Skipping material creation test: No texture asset defined.")
155   Возвращает true
157 Записывает в DiffuseTexture значение MaterialEditorPromotionTestUtils::GetAssetFromPackagePath<UTexture>(DiffuseTexturePackagePath)
159 Если (DiffuseTexture)
162   Записывает в CreatedMaterial значение FEditorPromotionTestUtilities::CreateMaterialFromTexture(DiffuseTexture)
163   Если (CreatedMaterial)
165     Вызывает UE_LOGF(LogEditorMaterialEditorPromotionTests, Display, "Created new material (%ls) from texture (%ls)", *CreatedMaterial->GetName(), *DiffuseTexture->GetName())
167     Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(CreatedMaterial)
168     Вызывает UE_LOGF(LogEditorMaterialEditorPromotionTests, Display, "Opened the material editor")
170   Иначе
172     Вызывает UE_LOGF(LogEditorMaterialEditorPromotionTests, Error, "Failed to create material fom texture")
175 Иначе
177   Вызывает UE_LOGF(LogEditorMaterialEditorPromotionTests, Error, "Failed to load texture asset")
180 Возвращает true
```

<a id="sym-1059949"></a>

## MaterialEditorPromotionTestHelper::FMaterialEditorPromotionTest::ContentBrowser_CreateAMaterial_Part2

Source/Editor/MaterialEditor/Private/Tests/MaterialEditorTests.cpp, строка 187 · function

```
bool MaterialEditorPromotionTestHelper::FMaterialEditorPromotionTest::ContentBrowser_CreateAMaterial_Part2()
```

AST · строки 187–227

```
189 Если (CreatedMaterial)
191   Объявляет — FString NormalTexturePackagePath = MaterialEditorPromotionTestUtils::TestSettings().DefaultNormalTexture.FilePath;
192   Если (!(NormalTexturePackagePath.Len() > 0))
194     Вызывает UE_LOGF(LogEditorMaterialEditorPromotionTests, Warning, "Skipping material change test: No normal texture asset defined.")
195     Возвращает true
197   Записывает в NormalTexture значение MaterialEditorPromotionTestUtils::GetAssetFromPackagePath<UTexture>(NormalTexturePackagePath)
199   Если (NormalTexture)
201     Объявляет — IAssetEditorInstance* AssetEditor = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->FindEditorForAsset(CreatedMaterial, true);
202     Объявляет — FMaterialEditor* MaterialEditor = (FMaterialEditor*)AssetEditor;
205     Если (MaterialEditorPromotionTestUtils::AssignNormalToMaterial(NormalTexture, CreatedMaterial))
207       Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->FindEditorForAsset(CreatedMaterial, true)
209       Вызывает MaterialEditor->UpdateMaterialAfterGraphChange()
210       Записывает в MaterialEditor->bMaterialDirty значение false
211       Вызывает UE_LOGF(LogEditorMaterialEditorPromotionTests, Display, "Compiled the new material")
212       Вызывает MaterialEditor->CloseWindow(EAssetEditorCloseReason::AssetEditorHostClosed)
216   Иначе
218     Вызывает UE_LOGF(LogEditorMaterialEditorPromotionTests, Error, "Failed to load normal texture asset")
221 Иначе
223   Вызывает UE_LOGF(LogEditorMaterialEditorPromotionTests, Warning, "Skipping material change test: Previous test step either did not run, or did not succeed.")
226 Возвращает true
```

<a id="sym-1059950"></a>

## DEFINE_LATENT_AUTOMATION_COMMAND_ONE_PARAMETER

Source/Editor/MaterialEditor/Private/Tests/MaterialEditorTests.cpp, строка 235 · prototype

```
DEFINE_LATENT_AUTOMATION_COMMAND_ONE_PARAMETER(FRunMaterialEditorPromotionTestCommand,TSharedPtr<MaterialEditorPromotionTestHelper::FMaterialEditorPromotionTest>,MaterialEditorPromotionTest)
```

[Одноимённые определения макроса](macros.md#macro-418)

Комментарий исходника

```
Latent command to run the main build promotion test
```

<a id="sym-1059951"></a>

## FRunMaterialEditorPromotionTestCommand::Update

Source/Editor/MaterialEditor/Private/Tests/MaterialEditorTests.cpp, строка 236 · function

```
bool FRunMaterialEditorPromotionTestCommand::Update()
```

Возвращает результат MaterialEditorPromotionTest->Update без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 236–239

```
238 Возвращает MaterialEditorPromotionTest->Update()
```

<a id="sym-1059952"></a>

## FMaterialEditorPromotionTest::RunTest

Source/Editor/MaterialEditor/Private/Tests/MaterialEditorTests.cpp, строка 247 · function

```
bool FMaterialEditorPromotionTest::RunTest(const FString & Parameters)
```

AST · строки 247–252

```
249 Объявляет — TSharedPtr<MaterialEditorPromotionTestHelper::FMaterialEditorPromotionTest> MaterialEditorPromotionTest = MakeShareable(new MaterialEditorPromotionTestHelper::FMaterialEditorPromotionTest(&ExecutionInfo));
250 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FRunMaterialEditorPromotionTestCommand(MaterialEditorPromotionTest))
251 Возвращает true
```

<a id="sym-1059953"></a>

## FFindInMaterialResult::FFindInMaterialResult

Source/Editor/MaterialEditor/Public/FindInMaterial.h, строка 22 · prototype

```
FFindInMaterialResult::FFindInMaterialResult(const FString & InValue)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057383)

Комментарий исходника

```
Create a root (or only text) result
```

<a id="sym-1059954"></a>

## FFindInMaterialResult::FFindInMaterialResult

Source/Editor/MaterialEditor/Public/FindInMaterial.h, строка 25 · prototype

```
FFindInMaterialResult::FFindInMaterialResult(const FString & InValue,TSharedPtr<FFindInMaterialResult> & InParent,UClass * InClass,int InDuplicationIndex)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057384)

Комментарий исходника

```
Create a listing for a search result
```

<a id="sym-1059955"></a>

## FFindInMaterialResult::FFindInMaterialResult

Source/Editor/MaterialEditor/Public/FindInMaterial.h, строка 28 · prototype

```
FFindInMaterialResult::FFindInMaterialResult(const FString & InValue,TSharedPtr<FFindInMaterialResult> & InParent,UEdGraphPin * InPin)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057385)

Комментарий исходника

```
Create a listing for a pin result
```

<a id="sym-1059956"></a>

## FFindInMaterialResult::FFindInMaterialResult

Source/Editor/MaterialEditor/Public/FindInMaterial.h, строка 31 · prototype

```
FFindInMaterialResult::FFindInMaterialResult(const FString & InValue,TSharedPtr<FFindInMaterialResult> & InParent,UEdGraphNode * InNode)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057386)

Комментарий исходника

```
Create a listing for a node result
```

<a id="sym-1059957"></a>

## FFindInMaterialResult::OnClick

Source/Editor/MaterialEditor/Public/FindInMaterial.h, строка 34 · prototype

```
FReply FFindInMaterialResult::OnClick(TWeakPtr<class FMaterialEditor> MaterialEditor)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057387)

Комментарий исходника

```
Called when user clicks on the search item
```

<a id="sym-1059958"></a>

## FFindInMaterialResult::GetCategory

Source/Editor/MaterialEditor/Public/FindInMaterial.h, строка 37 · prototype

```
FText FFindInMaterialResult::GetCategory() const
```

[Разбор связанной реализации](symbols-1058.md#sym-1057388)

Комментарий исходника

```
Get Category for this search result
```

<a id="sym-1059959"></a>

## FFindInMaterialResult::CreateIcon

Source/Editor/MaterialEditor/Public/FindInMaterial.h, строка 40 · prototype

```
TSharedRef<SWidget> FFindInMaterialResult::CreateIcon() const
```

[Разбор связанной реализации](symbols-1058.md#sym-1057389)

Комментарий исходника

```
Create an icon to represent the result
```

<a id="sym-1059960"></a>

## FFindInMaterialResult::GetCommentText

Source/Editor/MaterialEditor/Public/FindInMaterial.h, строка 43 · prototype

```
FString FFindInMaterialResult::GetCommentText() const
```

[Разбор связанной реализации](symbols-1058.md#sym-1057390)

Комментарий исходника

```
Gets the comment on this node if any
```

<a id="sym-1059961"></a>

## FFindInMaterialResult::GetValueText

Source/Editor/MaterialEditor/Public/FindInMaterial.h, строка 46 · prototype

```
FString FFindInMaterialResult::GetValueText() const
```

[Разбор связанной реализации](symbols-1058.md#sym-1057391)

Комментарий исходника

```
Gets the value of the pin if any
```

<a id="sym-1059962"></a>

## SFindInMaterial::SLATE_BEGIN_ARGS

Source/Editor/MaterialEditor/Public/FindInMaterial.h, строка 81 · function

```
SFindInMaterial::SLATE_BEGIN_ARGS(SFindInMaterial)
```

AST · строки 81–81

```
81 Пустое тело функции.
```

<a id="sym-1059963"></a>

## SFindInMaterial::SLATE_END_ARGS

Source/Editor/MaterialEditor/Public/FindInMaterial.h, строка 82 · prototype

```
SFindInMaterial::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1059964"></a>

## SFindInMaterial::FocusForUse

Source/Editor/MaterialEditor/Public/FindInMaterial.h, строка 87 · prototype

```
void SFindInMaterial::FocusForUse()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057393)

Комментарий исходника

```
Focuses this widget's search box
```

<a id="sym-1059965"></a>

## SFindInMaterial::PopulateSearchItems

Source/Editor/MaterialEditor/Public/FindInMaterial.h, строка 90 · prototype

```
void SFindInMaterial::PopulateSearchItems(const TArray<UEdGraphNode * > & Nodes)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057394)

Комментарий исходника

```
Clears out the existing search items and repopulates the list with these nodes
```

<a id="sym-1059966"></a>

## SFindInMaterial::OnSearchTextChanged

Source/Editor/MaterialEditor/Public/FindInMaterial.h, строка 97 · prototype

```
void SFindInMaterial::OnSearchTextChanged(const FText & Text)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057395)

Комментарий исходника

```
Called when user changes the text they are searching for
```

<a id="sym-1059967"></a>

## SFindInMaterial::OnSearchTextCommitted

Source/Editor/MaterialEditor/Public/FindInMaterial.h, строка 100 · prototype

```
void SFindInMaterial::OnSearchTextCommitted(const FText & Text,ETextCommit::Type CommitType)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057396)

Комментарий исходника

```
Called when user changes commits text to the search box
```

<a id="sym-1059968"></a>

## SFindInMaterial::OnGetChildren

Source/Editor/MaterialEditor/Public/FindInMaterial.h, строка 103 · prototype

```
void SFindInMaterial::OnGetChildren(FSearchResult InItem,TArray<FSearchResult> & OutChildren)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057402)

Комментарий исходника

```
Get the children of a row
```

<a id="sym-1059969"></a>

## SFindInMaterial::OnTreeSelectionChanged

Source/Editor/MaterialEditor/Public/FindInMaterial.h, строка 106 · prototype

```
void SFindInMaterial::OnTreeSelectionChanged(FSearchResult Item,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057403)

Комментарий исходника

```
Called when user clicks on a new result
```

<a id="sym-1059970"></a>

## SFindInMaterial::OnTreeSelectionDoubleClick

Source/Editor/MaterialEditor/Public/FindInMaterial.h, строка 109 · prototype

```
void SFindInMaterial::OnTreeSelectionDoubleClick(FSearchResult Item)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057404)

Комментарий исходника

```
Called when user double clicks on a new result
```

<a id="sym-1059971"></a>

## SFindInMaterial::OnGenerateRow

Source/Editor/MaterialEditor/Public/FindInMaterial.h, строка 112 · prototype

```
TSharedRef<ITableRow> SFindInMaterial::OnGenerateRow(FSearchResult InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057401)

Комментарий исходника

```
Called when a new row is being generated
```

<a id="sym-1059972"></a>

## SFindInMaterial::InitiateSearch

Source/Editor/MaterialEditor/Public/FindInMaterial.h, строка 115 · prototype

```
void SFindInMaterial::InitiateSearch()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057397)

Комментарий исходника

```
Begins the search based on the SearchValue
```

<a id="sym-1059973"></a>

## SFindInMaterial::MatchTokens

Source/Editor/MaterialEditor/Public/FindInMaterial.h, строка 118 · prototype

```
void SFindInMaterial::MatchTokens(const TArray<FString> & Tokens)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057399)

Комментарий исходника

```
Find any results that contain all of the tokens
```

<a id="sym-1059974"></a>

## SFindInMaterial::MatchTokensInGraph

Source/Editor/MaterialEditor/Public/FindInMaterial.h, строка 121 · prototype

```
void SFindInMaterial::MatchTokensInGraph(const UEdGraph * Graph,const TArray<FString> & Tokens)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057400)

Комментарий исходника

```
Find any results that contain all of the tokens in provided graph and subgraphs
```

<a id="sym-1059975"></a>

## SFindInMaterial::StringMatchesSearchTokens

Source/Editor/MaterialEditor/Public/FindInMaterial.h, строка 124 · prototype

```
bool SFindInMaterial::StringMatchesSearchTokens(const TArray<FString> & Tokens,const FString & ComparisonString)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057405)

Комментарий исходника

```
Determines if a string matches the search tokens
```

<a id="sym-1059976"></a>

## IMaterialEditor::CreateNewMaterialExpression

Source/Editor/MaterialEditor/Public/IMaterialEditor.h, строка 37 · function

```
UMaterialExpression * IMaterialEditor::CreateNewMaterialExpression(UClass * NewExpressionClass,const FVector2D & NodePos,bool bAutoSelect,bool bAutoAssignResource,const class UEdGraph * Graph=nullptr)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 37–37

```
37 Возвращает nullptr
```

<a id="sym-1059977"></a>

## IMaterialEditor::CreateNewMaterialExpressionComposite

Source/Editor/MaterialEditor/Public/IMaterialEditor.h, строка 47 · function

```
UMaterialExpressionComposite * IMaterialEditor::CreateNewMaterialExpressionComposite(const FVector2D & NodePos,const class UEdGraph * Graph=nullptr)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 47–47

```
47 Возвращает nullptr
```

<a id="sym-1059978"></a>

## IMaterialEditor::CreateNewMaterialExpressionComment

Source/Editor/MaterialEditor/Public/IMaterialEditor.h, строка 57 · function

```
UMaterialExpressionComment * IMaterialEditor::CreateNewMaterialExpressionComment(const FVector2D & NodePos,const class UEdGraph * Graph=nullptr)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 57–57

```
57 Возвращает nullptr
```

<a id="sym-1059979"></a>

## IMaterialEditor::ForceRefreshExpressionPreviews

Source/Editor/MaterialEditor/Public/IMaterialEditor.h, строка 62 · function

```
void IMaterialEditor::ForceRefreshExpressionPreviews()
```

Границы Ctags · строки 62–62

```
62 Пустое тело функции.
```

<a id="sym-1059980"></a>

## IMaterialEditor::AddToSelection

Source/Editor/MaterialEditor/Public/IMaterialEditor.h, строка 67 · function

```
void IMaterialEditor::AddToSelection(UMaterialExpression * Expression)
```

Границы Ctags · строки 67–67

```
67 Пустое тело функции.
```

<a id="sym-1059981"></a>

## IMaterialEditor::JumpToExpression

Source/Editor/MaterialEditor/Public/IMaterialEditor.h, строка 72 · function

```
void IMaterialEditor::JumpToExpression(UMaterialExpression * Expression)
```

Границы Ctags · строки 72–72

```
72 Пустое тело функции.
```

<a id="sym-1059982"></a>

## IMaterialEditor::DeleteSelectedNodes

Source/Editor/MaterialEditor/Public/IMaterialEditor.h, строка 77 · function

```
void IMaterialEditor::DeleteSelectedNodes()
```

Границы Ctags · строки 77–77

```
77 Пустое тело функции.
```

<a id="sym-1059983"></a>

## IMaterialEditor::DeleteNodes

Source/Editor/MaterialEditor/Public/IMaterialEditor.h, строка 82 · function

```
void IMaterialEditor::DeleteNodes(const TArray<class UEdGraphNode * > & NodesToDelete)
```

AST · строки 82–82

```
82 Пустое тело функции.
```

<a id="sym-1059984"></a>

## IMaterialEditor::GetOriginalObjectName

Source/Editor/MaterialEditor/Public/IMaterialEditor.h, строка 87 · function

```
FText IMaterialEditor::GetOriginalObjectName() const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–87

```
87 Возвращает FText::GetEmpty()
```

<a id="sym-1059985"></a>

## IMaterialEditor::MakeAssetReferenceFilter

Source/Editor/MaterialEditor/Public/IMaterialEditor.h, строка 92 · function

```
TSharedPtr<IAssetReferenceFilter> IMaterialEditor::MakeAssetReferenceFilter() const
```

AST · строки 92–92

```
92 Возвращает {}
```

<a id="sym-1059986"></a>

## IMaterialEditor::UpdateMaterialAfterGraphChange

Source/Editor/MaterialEditor/Public/IMaterialEditor.h, строка 98 · function

```
void IMaterialEditor::UpdateMaterialAfterGraphChange()
```

Границы Ctags · строки 98–98

```
98 Пустое тело функции.
```

<a id="sym-1059987"></a>

## IMaterialEditor::MarkMaterialDirty

Source/Editor/MaterialEditor/Public/IMaterialEditor.h, строка 101 · function

```
void IMaterialEditor::MarkMaterialDirty()
```

Границы Ctags · строки 101–101

```
101 Пустое тело функции.
```

<a id="sym-1059988"></a>

## IMaterialEditor::UpdateDetailView

Source/Editor/MaterialEditor/Public/IMaterialEditor.h, строка 103 · function

```
void IMaterialEditor::UpdateDetailView()
```

AST · строки 103–103

```
103 Пустое тело функции.
```

<a id="sym-1059989"></a>

## IMaterialEditor::JumpToHyperlink

Source/Editor/MaterialEditor/Public/IMaterialEditor.h, строка 110 · function

```
void IMaterialEditor::JumpToHyperlink(const UObject * ObjectReference)
```

Границы Ctags · строки 110–110

```
110 Пустое тело функции.
```

<a id="sym-1059990"></a>

## IMaterialEditor::CanPasteNodes

Source/Editor/MaterialEditor/Public/IMaterialEditor.h, строка 113 · function

```
bool IMaterialEditor::CanPasteNodes() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 113–113

```
113 Возвращает false
```

<a id="sym-1059991"></a>

## IMaterialEditor::PasteNodesHere

Source/Editor/MaterialEditor/Public/IMaterialEditor.h, строка 116 · function

```
void IMaterialEditor::PasteNodesHere(const FVector2D & Location,const class UEdGraph * Graph=nullptr)
```

Границы Ctags · строки 116–116

```
116 Пустое тело функции.
```

<a id="sym-1059992"></a>

## IMaterialEditor::GetNumberOfSelectedNodes

Source/Editor/MaterialEditor/Public/IMaterialEditor.h, строка 119 · function

```
int32 IMaterialEditor::GetNumberOfSelectedNodes() const
```

AST · строки 119–119

```
119 Возвращает 0
```

<a id="sym-1059993"></a>

## IMaterialEditor::GetSelectedNodes

Source/Editor/MaterialEditor/Public/IMaterialEditor.h, строка 122 · function

```
TSet<UObject * > IMaterialEditor::GetSelectedNodes() const
```

AST · строки 122–122

```
122 Возвращает TSet<UObject*>()
```

<a id="sym-1059994"></a>

## IMaterialEditor::GetBoundsForNode

Source/Editor/MaterialEditor/Public/IMaterialEditor.h, строка 125 · function

```
void IMaterialEditor::GetBoundsForNode(const UEdGraphNode * InNode,class FSlateRect & OutRect,float InPadding) const
```

Границы Ctags · строки 125–125

```
125 Пустое тело функции.
```

<a id="sym-1059995"></a>

## IMaterialEditor::GetExpressionPreview

Source/Editor/MaterialEditor/Public/IMaterialEditor.h, строка 134 · function

```
FMaterialRenderProxy * IMaterialEditor::GetExpressionPreview(UMaterialExpression * InExpression)
```

AST · строки 134–134

```
134 Возвращает NULL
```

<a id="sym-1059996"></a>

## IMaterialEditor::UpdateSearch

Source/Editor/MaterialEditor/Public/IMaterialEditor.h, строка 141 · function

```
void IMaterialEditor::UpdateSearch(bool bQueryChanged)
```

Границы Ctags · строки 141–141

```
141 Пустое тело функции.
```

<a id="sym-1059997"></a>

## IMaterialEditor::GetMaterialInterface

Source/Editor/MaterialEditor/Public/IMaterialEditor.h, строка 144 · prototype

```
UMaterialInterface * IMaterialEditor::GetMaterialInterface() const
```

Явное объявление · строки 144–144

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1059998"></a>

## IMaterialEditor::ApproveSetPreviewAsset

Source/Editor/MaterialEditor/Public/IMaterialEditor.h, строка 147 · prototype

```
bool IMaterialEditor::ApproveSetPreviewAsset(UObject * InAsset)
```

Явное объявление · строки 147–147

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1059999"></a>

## IMaterialEditor::DrawMessages

Source/Editor/MaterialEditor/Public/IMaterialEditor.h, строка 150 · prototype

```
void IMaterialEditor::DrawMessages(FViewport * Viewport,FCanvas * Canvas)
```

Явное объявление · строки 150–150

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1060000"></a>

## IMaterialEditor::DECLARE_EVENT_OneParam

Source/Editor/MaterialEditor/Public/IMaterialEditor.h, строка 153 · prototype

```
IMaterialEditor::DECLARE_EVENT_OneParam(IMaterialEditorModule,FRegisterTabSpawnersEvent,const TSharedRef<class FTabManager> &)
```

Явное объявление · строки 153–153

```
Объявляет событие. Аргументы объявления — (IMaterialEditorModule,FRegisterTabSpawnersEvent,const TSharedRef<class FTabManager> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

