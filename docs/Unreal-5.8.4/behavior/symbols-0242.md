# Записи 241001–242000

[По модулям](README.md) · [Предыдущий том](symbols-0241.md) · [Следующий том](symbols-0243.md)

<a id="sym-241001"></a>

## FEditorPerformanceModule::InitializeKPIs

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Public/EditorPerformanceModule.h, строка 69 · prototype

```
void FEditorPerformanceModule::InitializeKPIs()
```

[Разбор связанной реализации](symbols-0241.md#sym-240853)

<a id="sym-241002"></a>

## FEditorPerformanceModule::TerminateKPIs

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Public/EditorPerformanceModule.h, строка 70 · prototype

```
void FEditorPerformanceModule::TerminateKPIs()
```

[Разбор связанной реализации](symbols-0241.md#sym-240878)

<a id="sym-241003"></a>

## FEditorPerformanceModule::UpdateKPIsHighFrequency

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Public/EditorPerformanceModule.h, строка 72 · prototype

```
void FEditorPerformanceModule::UpdateKPIsHighFrequency()
```

[Разбор связанной реализации](symbols-0241.md#sym-240868)

<a id="sym-241004"></a>

## FEditorPerformanceModule::UpdateKPIsLowFrequency

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Public/EditorPerformanceModule.h, строка 73 · prototype

```
void FEditorPerformanceModule::UpdateKPIsLowFrequency()
```

[Разбор связанной реализации](symbols-0241.md#sym-240871)

<a id="sym-241005"></a>

## FEditorPerformanceModule::HitchSamplerCallback

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Public/EditorPerformanceModule.h, строка 74 · prototype

```
void FEditorPerformanceModule::HitchSamplerCallback()
```

[Разбор связанной реализации](symbols-0241.md#sym-240867)

<a id="sym-241006"></a>

## FEditorPerformanceModule::DebugForceKPIIntoBadStateIfNeeded

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Public/EditorPerformanceModule.h, строка 76 · prototype

```
void FEditorPerformanceModule::DebugForceKPIIntoBadStateIfNeeded()
```

[Разбор связанной реализации](symbols-0241.md#sym-240872)

<a id="sym-241007"></a>

## FEditorPerformanceModule::GetMemoryPressureDisplayValue

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Public/EditorPerformanceModule.h, строка 78 · prototype

```
FText FEditorPerformanceModule::GetMemoryPressureDisplayValue(const float) const
```

[Разбор связанной реализации](symbols-0241.md#sym-240873)

<a id="sym-241008"></a>

## FEditorPerformanceModule::GetDynamicInvalidationDisplayValue

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Public/EditorPerformanceModule.h, строка 79 · prototype

```
FText FEditorPerformanceModule::GetDynamicInvalidationDisplayValue(const float) const
```

[Разбор связанной реализации](symbols-0241.md#sym-240874)

<a id="sym-241009"></a>

## FKPIValue::DECLARE_DELEGATE_RetVal_OneParam

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Public/KPIValue.h, строка 13 · prototype

```
FKPIValue::DECLARE_DELEGATE_RetVal_OneParam(FText,FGetCustomDisplayValue,const float)
```

Явное объявление · строки 13–13

```
Объявляет одноадресный делегат. Аргументы объявления — (FText,FGetCustomDisplayValue,const float). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-241010"></a>

## FKPIValue::FKPIValue

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Public/KPIValue.h, строка 52 · function

```
FKPIValue::FKPIValue(FName NewCategory,FText NewDisplayCategory,FName NewName,FText NewDisplayName,FKPIValue::ESeverity NewSeverity,float NewInitialValue,TOptional<float> NewThresholdValue,FKPIValue::ECompare NewCompare=ECompare::LessThan,FKPIValue::EDisplayType NewDisplayType=EDisplayType::Number,FKPIValue::EState NewState=NotSet)
```

AST · строки 52–67

```
53 Инициализирует — : Id(FGuid::NewGuid()), Category(NewCategory), DisplayCategory(NewDisplayCategory), Name(NewName), DisplayName(NewDisplayName), Severity(NewSeverity), CurrentValue(NewInitialValue), ThresholdValue(NewThresholdValue), State(NewState), Compare(NewCompare), DisplayType(NewDisplayType)
66 Записывает в Path значение FName(FString::Printf(TEXT("%s_%s"), *Category.ToString(), *Name.ToString()).Replace(TEXT(" "), TEXT("_")))
```

<a id="sym-241011"></a>

## FKPIValue::FKPIValue

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Public/KPIValue.h, строка 69 · function

```
FKPIValue::FKPIValue()
```

AST · строки 69–70

```
70 Пустое тело функции.
```

<a id="sym-241012"></a>

## FKPIValue::GetState

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Public/KPIValue.h, строка 72 · prototype

```
EState FKPIValue::GetState() const
```

[Разбор связанной реализации](symbols-0241.md#sym-240882)

<a id="sym-241013"></a>

## FKPIValue::SetValue

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Public/KPIValue.h, строка 73 · prototype

```
void FKPIValue::SetValue(float Value)
```

[Разбор связанной реализации](symbols-0241.md#sym-240884)

<a id="sym-241014"></a>

## FKPIValue::GetValueAsString

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Public/KPIValue.h, строка 74 · prototype

```
FString FKPIValue::GetValueAsString(float Value,FKPIValue::EDisplayType Type,const FGetCustomDisplayValue & CustomDisplayValueGetter)
```

[Разбор связанной реализации](symbols-0241.md#sym-240888)

<a id="sym-241015"></a>

## FKPIValue::GetComparisonAsString

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Public/KPIValue.h, строка 75 · prototype

```
FString FKPIValue::GetComparisonAsString(FKPIValue::ECompare Compare)
```

[Разбор связанной реализации](symbols-0241.md#sym-240885)

<a id="sym-241016"></a>

## FKPIValue::GetComparisonAsPrettyString

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Public/KPIValue.h, строка 76 · prototype

```
FString FKPIValue::GetComparisonAsPrettyString(FKPIValue::ECompare Compare)
```

[Разбор связанной реализации](symbols-0241.md#sym-240886)

<a id="sym-241017"></a>

## FKPIValue::GetDisplayTypeAsString

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Public/KPIValue.h, строка 77 · prototype

```
FString FKPIValue::GetDisplayTypeAsString(FKPIValue::EDisplayType Type)
```

[Разбор связанной реализации](symbols-0241.md#sym-240887)

<a id="sym-241018"></a>

## FKPIValue::UpdateState

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Public/KPIValue.h, строка 100 · prototype

```
void FKPIValue::UpdateState()
```

[Разбор связанной реализации](symbols-0241.md#sym-240883)

<a id="sym-241019"></a>

## FKPIRegistry::DeclareKPIValue

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Public/KPIValue.h, строка 130 · prototype

```
FGuid FKPIRegistry::DeclareKPIValue(const FName Category,const FText DisplayCategory,const FName Name,const FText DisplayName,float InitialValue,TOptional<float> ThresholdValue,FKPIValue::ECompare Compare,FKPIValue::EDisplayType Type)
```

[Разбор связанной реализации](symbols-0241.md#sym-240889)

<a id="sym-241020"></a>

## FKPIRegistry::DeclareKPIValue

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Public/KPIValue.h, строка 131 · prototype

```
FGuid FKPIRegistry::DeclareKPIValue(const FKPIValue & Value)
```

[Разбор связанной реализации](symbols-0241.md#sym-240890)

<a id="sym-241021"></a>

## FKPIRegistry::DeclareKPIHint

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Public/KPIValue.h, строка 132 · prototype

```
bool FKPIRegistry::DeclareKPIHint(FGuid Id,const FText & HintMessage,const FString & DocumentationLink=FString ())
```

[Разбор связанной реализации](symbols-0241.md#sym-240891)

<a id="sym-241022"></a>

## FKPIRegistry::SetKPIValue

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Public/KPIValue.h, строка 134 · prototype

```
bool FKPIRegistry::SetKPIValue(FGuid Id,float CurrentValue)
```

[Разбор связанной реализации](symbols-0241.md#sym-240893)

<a id="sym-241023"></a>

## FKPIRegistry::SetKPIThreshold

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Public/KPIValue.h, строка 135 · prototype

```
bool FKPIRegistry::SetKPIThreshold(FGuid Id,float ThresholdValue)
```

[Разбор связанной реализации](symbols-0241.md#sym-240894)

<a id="sym-241024"></a>

## FKPIRegistry::InvalidateKPIValue

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Public/KPIValue.h, строка 136 · prototype

```
bool FKPIRegistry::InvalidateKPIValue(FGuid Id)
```

[Разбор связанной реализации](symbols-0241.md#sym-240892)

<a id="sym-241025"></a>

## FKPIRegistry::GetKPIValue

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Public/KPIValue.h, строка 137 · prototype

```
bool FKPIRegistry::GetKPIValue(FGuid Id,FKPIValue & Result) const
```

[Разбор связанной реализации](symbols-0241.md#sym-240895)

<a id="sym-241026"></a>

## FKPIRegistry::GetKPIHint

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Public/KPIValue.h, строка 138 · prototype

```
bool FKPIRegistry::GetKPIHint(FGuid Id,FKPIHint & Result) const
```

[Разбор связанной реализации](symbols-0241.md#sym-240896)

<a id="sym-241027"></a>

## FKPIRegistry::GetKPIValues

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Public/KPIValue.h, строка 139 · prototype

```
const FKPIValues & FKPIRegistry::GetKPIValues() const
```

Реализация для этой записи пока не установлена.

<a id="sym-241028"></a>

## FKPIRegistry::GetKPIProfiles

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Public/KPIValue.h, строка 140 · prototype

```
const FKPIProfiles & FKPIRegistry::GetKPIProfiles() const
```

[Разбор связанной реализации](symbols-0241.md#sym-240898)

<a id="sym-241029"></a>

## FKPIRegistry::LoadKPIHints

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Public/KPIValue.h, строка 142 · prototype

```
void FKPIRegistry::LoadKPIHints(const FString & HintSectionName,const FString & FileName)
```

[Разбор связанной реализации](symbols-0241.md#sym-240899)

<a id="sym-241030"></a>

## FKPIRegistry::LoadKPIProfiles

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Public/KPIValue.h, строка 143 · prototype

```
void FKPIRegistry::LoadKPIProfiles(const FString & ProfileSectionName,const FString & FileName)
```

[Разбор связанной реализации](symbols-0241.md#sym-240900)

<a id="sym-241031"></a>

## FKPIRegistry::ApplyKPIProfile

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/Public/KPIValue.h, строка 144 · prototype

```
bool FKPIRegistry::ApplyKPIProfile(const FKPIProfile & Profile)
```

[Разбор связанной реализации](symbols-0241.md#sym-240901)

<a id="sym-241032"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/EditorPerformance/Source/StallLogSubsystem/Private/StallLogSubsystem.cpp, строка 41 · prototype

```
IMPLEMENT_MODULE(FStallLogSubsystemModule,StallLogSubsystem)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-241033"></a>

## FStallLogItem::FStallLogItem

Plugins/Experimental/EditorPerformance/Source/StallLogSubsystem/Private/StallLogSubsystem.cpp, строка 68 · prototype

```
FStallLogItem::FStallLogItem()
```

Явное объявление · строки 68–68

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-241034"></a>

## FStallLogItem::FStallLogItem

Plugins/Experimental/EditorPerformance/Source/StallLogSubsystem/Private/StallLogSubsystem.cpp, строка 71 · function

```
FStallLogItem::FStallLogItem(FDateTime InDetectTime,TConstArrayView<uint64> InBackTrace)
```

AST · строки 71–78

```
72 Инициализирует — : Location() , ThreadName() , DurationSeconds() , Time(InDetectTime) , BackTrace(InBackTrace)
77 Пустое тело функции.
```

<a id="sym-241035"></a>

## FStallLogItem::FStallLogItem

Plugins/Experimental/EditorPerformance/Source/StallLogSubsystem/Private/StallLogSubsystem.cpp, строка 81 · function

```
FStallLogItem::FStallLogItem(FStallLogItem && Old,FDateTime InDetectTime,TConstArrayView<uint64> InBackTrace)
```

AST · строки 81–88

```
82 Инициализирует — : Location(MoveTemp(Old.Location)) , ThreadName(MoveTemp(Old.ThreadName)) , DurationSeconds(Old.DurationSeconds) , Time(InDetectTime) , BackTrace(InBackTrace)
87 Пустое тело функции.
```

<a id="sym-241036"></a>

## FStallLogItem::FStallLogItem

Plugins/Experimental/EditorPerformance/Source/StallLogSubsystem/Private/StallLogSubsystem.cpp, строка 91 · function

```
FStallLogItem::FStallLogItem(FStringView Location,FString InThreadName,float DurationSeconds)
```

AST · строки 91–98

```
92 Инициализирует — : Location(Location) , ThreadName(InThreadName) , DurationSeconds(DurationSeconds) , Time() , BackTrace()
97 Пустое тело функции.
```

<a id="sym-241037"></a>

## FStallLogItem::FStallLogItem

Plugins/Experimental/EditorPerformance/Source/StallLogSubsystem/Private/StallLogSubsystem.cpp, строка 101 · function

```
FStallLogItem::FStallLogItem(FStallLogItem && Old,FStringView Location,FString InThreadName,float DurationSeconds)
```

AST · строки 101–108

```
102 Инициализирует — : Location(Location) , ThreadName(InThreadName) , DurationSeconds(DurationSeconds) , Time(Old.Time) , BackTrace(MoveTemp(Old.BackTrace))
107 Пустое тело функции.
```

<a id="sym-241038"></a>

## FStallLogItem::FStallLogItem

Plugins/Experimental/EditorPerformance/Source/StallLogSubsystem/Private/StallLogSubsystem.cpp, строка 111 · function

```
FStallLogItem::FStallLogItem(FStringView InLocation,FString ThreadName,float InDurationSeconds,FDateTime InTime)
```

AST · строки 111–118

```
112 Инициализирует — : Location(InLocation) , ThreadName(MoveTemp(ThreadName)) , DurationSeconds(InDurationSeconds) , Time(InTime) , BackTrace()
117 Пустое тело функции.
```

<a id="sym-241039"></a>

## FStallLogHistory::OnStallDetected

Plugins/Experimental/EditorPerformance/Source/StallLogSubsystem/Private/StallLogSubsystem.cpp, строка 136 · prototype

```
void FStallLogHistory::OnStallDetected(uint64 UniqueID,FDateTime InDetectTime,TConstArrayView<uint64> Backtrace)
```

[Разбор связанной реализации](symbols-0242.md#sym-241060)

<a id="sym-241040"></a>

## FStallLogHistory::OnStallCompleted

Plugins/Experimental/EditorPerformance/Source/StallLogSubsystem/Private/StallLogSubsystem.cpp, строка 137 · prototype

```
void FStallLogHistory::OnStallCompleted(uint32 ThreadID,FStringView StatName,uint64 UniqueID,FDateTime InCompletedTime,float InDurationSeconds,bool bWasDetectedWithCallstack)
```

[Разбор связанной реализации](symbols-0242.md#sym-241061)

<a id="sym-241041"></a>

## FStallLogHistory::SetHasViewedStalls

Plugins/Experimental/EditorPerformance/Source/StallLogSubsystem/Private/StallLogSubsystem.cpp, строка 139 · function

```
void FStallLogHistory::SetHasViewedStalls(bool bHasViewed)
```

Выполняет присваивание bHasViewedStalls из bHasViewed. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 139–139

```
139 Записывает в bHasViewedStalls значение bHasViewed
```

<a id="sym-241042"></a>

## FStallLogHistory::GetHasViewedStalls

Plugins/Experimental/EditorPerformance/Source/StallLogSubsystem/Private/StallLogSubsystem.cpp, строка 140 · function

```
bool FStallLogHistory::GetHasViewedStalls()
```

AST · строки 140–140

```
140 Возвращает bHasViewedStalls
```

<a id="sym-241043"></a>

## FStallLogHistory::AddStallToLog

Plugins/Experimental/EditorPerformance/Source/StallLogSubsystem/Private/StallLogSubsystem.cpp, строка 142 · prototype

```
void FStallLogHistory::AddStallToLog(FStallLogItemPtr LogItemToAdd)
```

[Разбор связанной реализации](symbols-0242.md#sym-241062)

<a id="sym-241044"></a>

## FStallLogHistory::ClearStallLog

Plugins/Experimental/EditorPerformance/Source/StallLogSubsystem/Private/StallLogSubsystem.cpp, строка 143 · prototype

```
void FStallLogHistory::ClearStallLog()
```

[Разбор связанной реализации](symbols-0242.md#sym-241047)

<a id="sym-241045"></a>

## FStallLogHistory::GetStallLog

Plugins/Experimental/EditorPerformance/Source/StallLogSubsystem/Private/StallLogSubsystem.cpp, строка 145 · prototype

```
const TArray<FStallLogItemPtr> & FStallLogHistory::GetStallLog() const
```

[Разбор связанной реализации](symbols-0242.md#sym-241046)

<a id="sym-241046"></a>

## FStallLogHistory::GetStallLog

Plugins/Experimental/EditorPerformance/Source/StallLogSubsystem/Private/StallLogSubsystem.cpp, строка 156 · function

```
const TArray<FStallLogItemPtr> & FStallLogHistory::GetStallLog() const
```

Границы Ctags · строки 156–160

```
158 Вызывает checkf(IsInGameThread(), TEXT("Can only be run on GameThread"))
159 Возвращает StallLogs
```

<a id="sym-241047"></a>

## FStallLogHistory::ClearStallLog

Plugins/Experimental/EditorPerformance/Source/StallLogSubsystem/Private/StallLogSubsystem.cpp, строка 162 · function

```
void FStallLogHistory::ClearStallLog()
```

AST · строки 162–167

```
164 Вызывает checkf(IsInGameThread(), TEXT("Can only be run on GameThread"))
165 Вызывает StallLogs.Empty()
166 Вызывает SetHasViewedStalls(true)
```

<a id="sym-241048"></a>

## __anon47bc3c670211::DECLARE_DELEGATE_RetVal

Plugins/Experimental/EditorPerformance/Source/StallLogSubsystem/Private/StallLogSubsystem.cpp, строка 178 · prototype

```
FStallLogClearLog __anon47bc3c670211::DECLARE_DELEGATE_RetVal(const FSlateBrush *,FGetSlateBrush)
```

Явное объявление · строки 178–178

```
Объявляет одноадресный делегат. Аргументы объявления — (const FSlateBrush *,FGetSlateBrush). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-241049"></a>

## __anon47bc3c670211::SStallLogItemRow::SLATE_BEGIN_ARGS

Plugins/Experimental/EditorPerformance/Source/StallLogSubsystem/Private/StallLogSubsystem.cpp, строка 187 · function

```
__anon47bc3c670211::SStallLogItemRow::SLATE_BEGIN_ARGS(SStallLogItemRow)
```

AST · строки 187–187

```
187 Пустое тело функции.
```

<a id="sym-241050"></a>

## __anon47bc3c670211::SStallLogItemRow::Construct

Plugins/Experimental/EditorPerformance/Source/StallLogSubsystem/Private/StallLogSubsystem.cpp, строка 192 · function

```
void __anon47bc3c670211::SStallLogItemRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView,const FStallLogItemPtr & InStallLogItem)
```

AST · строки 192–196

```
194 Записывает в StallLogItem значение InStallLogItem
195 Вызывает SMultiColumnTableRow<FStallLogItemPtr>::Construct(FSuperRowType::FArguments(), InOwnerTableView)
```

<a id="sym-241051"></a>

## __anon47bc3c670211::SStallLogItemRow::GenerateWidgetForColumn

Plugins/Experimental/EditorPerformance/Source/StallLogSubsystem/Private/StallLogSubsystem.cpp, строка 198 · function

```
TSharedRef<SWidget> __anon47bc3c670211::SStallLogItemRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 198–341

```
200 Если (ColumnName == ColumnName_Location)
202   Возвращает SNew(SBox) .Padding(FMargin(4.0f, 0.0f)) .VAlign(VAlign_Center) [ SNew(STextBlock) .ColorAndOpacity(FSlateColor::UseForeground()) .Text(FText::FromString(StallLogItem->Location)) ]
211 Иначе
211   Если (ColumnName == ColumnName_Thread)
213     Возвращает SNew(SBox) .Padding(FMargin(4.0f, 0.0f)) .VAlign(VAlign_Center) [SNew(STextBlock) .ColorAndOpacity(FSlateColor::UseForeground()) .Text(FText::FromString(StallLogItem->ThreadName))]
220   Иначе
220     Если (ColumnName == ColumnName_Duration)
222       Возвращает SNew(SBox) .Padding(FMargin(4.0f, 0.0f)) .VAlign(VAlign_Center) [ SNew(STextBlock) .ColorAndOpacity(FSlateColor::UseForeground()) .Text(FText::Format(LOCTEXT("DurationFmt", "{0}"), StallLogItem->DurationSeconds)) ]
231     Иначе
231       Если (ColumnName == ColumnName_Time)
233         Возвращает SNew(SBox) .Padding(FMargin(4.0f, 0.0f)) .VAlign(VAlign_Center) [ SNew(STextBlock) .ColorAndOpacity(FSlateColor::UseForeground()) .Text(FText::Format(LOCTEXT("TimeFmt", "{0}"), FText::AsDateTime(StallLogItem->Time, EDateTimeStyle::Default, EDateTimeStyle::Default, FText::GetInvariantTimeZone()))) ]
242       Иначе
242         Если (ColumnName == ColumnName_Copy)
244           Возвращает SNew(SHorizontalBox) +SHorizontalBox::Slot() [ SNew(SSpacer) ] +SHorizontalBox::Slot() .MaxWidth(16) [ SNew(SButton) .ToolTipText(LOCTEXT("StallDetector", "Copy Stall Information")) .ButtonStyle(FAppStyle::Get(), "NoBorder") .ContentPadding(FMargin(0.0f)) .Visibility(EVisibility::Visible) .OnClicked_Lambda([this]() { // Build a string of the stall information and put it on the clipboard TStringBuilder<32768> Clipboard; FBuildVersion BuildVersion; if (FBuildVersion::TryRead(FBuildVersion::GetDefaultFileName(), BuildVersion)) { Clipboard.Appendf(TEXT("Engine Version: %s\n"), *BuildVersion.GetEngineVersion().ToString()); } else { Clipboard.Append(TEXT("Engine Version: <unknown>\n")); } Clipboard.Appendf(TEXT("Stall Detector: %s\n"), *StallLogItem->Location); Clipboard.Appendf(TEXT("Stall Duration: %03f\n"), StallLogItem->DurationSeconds); Clipboard.Appendf(TEXT("Stall Time: %s\n"), *StallLogItem->Time.ToString()); if (!EnableStallLogStackTracing) { Clipboard.Append(TEXT("BackTrace\n=========\n")); for (int32 StackFrameIndex = 0; StackFrameIndex < StallLogItem->BackTrace.Num(); ++StackFrameIndex) { const uint64 ProgramCounter = StallLogItem->BackTrace[StackFrameIndex]; Clipboard.Appendf(TEXT("%02d: [0x%p]\n"), StackFrameIndex, ProgramCounter); } Clipboard.Append(TEXT("\nUse CMD: \"Editor.StallLogger.EnableStackTrace = 1\" to enable more detailed stacktrace\"\n")); } else // !GEnableStallLogStackTracing { Clipboard.Append(TEXT("\nStackTrace\n==========\n")); const bool StackWalkingInitialized = FPlatformStackWalk::InitStackWalking(); if (StackWalkingInitialized) { for (int32 StackFrameIndex = 0; StackFrameIndex < StallLogItem->BackTrace.Num(); ++StackFrameIndex) { FProgramCounterSymbolInfo SymbolInfo; const uint64 ProgramCounter = StallLogItem->BackTrace[StackFrameIndex]; FPlatformStackWalk::ProgramCounterToSymbolInfo(ProgramCounter, SymbolInfo); // Strip module path. const ANSICHAR* Pos0 = FCStringAnsi::Strrchr( SymbolInfo.ModuleName, '\\' ); const ANSICHAR* Pos1 = FCStringAnsi::Strrchr( SymbolInfo.ModuleName, '/' ); const UPTRINT RealPos = FMath::Max(reinterpret_cast<UPTRINT>(Pos0), reinterpret_cast<UPTRINT>(Pos1) ); const ANSICHAR* StrippedModuleName = RealPos > 0 ? reinterpret_cast<const ANSICHAR*>(RealPos + 1) : SymbolInfo.ModuleName; Clipboard.Appendf(TEXT("%02d: [0x%p] [%s] : [%s] : <%s>:%d\n"), StackFrameIndex, ProgramCounter, ANSI_TO_TCHAR(StrippedModuleName), ANSI_TO_TCHAR(SymbolInfo.FunctionName), ANSI_TO_TCHAR(SymbolInfo.Filename), SymbolInfo.LineNumber); } } else { Clipboard.Append(TEXT("- Failed to initialize StackWalking\n")); } } FPlatformApplicationMisc::ClipboardCopy(*Clipboard); FNotificationInfo Info(LOCTEXT("StallLogInfoCopied", "Copied to clipboard")); Info.ExpireDuration = 2.0f; FSlateNotificationManager::Get().AddNotification(Info); return FReply::Handled(); }) [ SNew(SImage) .Image(FAppStyle::GetBrush("GenericCommands.Copy")) .DesiredSizeOverride(FVector2D(16.0f, 16.f)) ] ] +SHorizontalBox::Slot() [ SNew(SSpacer) ]
340 Возвращает SNullWidget::NullWidget
```

<a id="sym-241052"></a>

## __anon47bc3c670211::SStallLogItemRow::GenerateWidgetForColumn::__anon47bc3c670302

Plugins/Experimental/EditorPerformance/Source/StallLogSubsystem/Private/StallLogSubsystem.cpp, строка 259 · function

```
__anon47bc3c670211::SStallLogItemRow::GenerateWidgetForColumn::__anon47bc3c670302()
```

Лямбда AST · строки 259–327

```
258 Захват лямбды — [this]
261 Объявляет — TStringBuilder<32768> Clipboard;
263 Объявляет — FBuildVersion BuildVersion;
264 Если (FBuildVersion::TryRead(FBuildVersion::GetDefaultFileName(), BuildVersion))
266   Вызывает Clipboard.Appendf(TEXT("Engine Version: %s\n"), *BuildVersion.GetEngineVersion().ToString())
268 Иначе
270   Вызывает Clipboard.Append(TEXT("Engine Version: <unknown>\n"))
272 Вызывает Clipboard.Appendf(TEXT("Stall Detector: %s\n"), *StallLogItem->Location)
273 Вызывает Clipboard.Appendf(TEXT("Stall Duration: %03f\n"), StallLogItem->DurationSeconds)
274 Вызывает Clipboard.Appendf(TEXT("Stall Time: %s\n"), *StallLogItem->Time.ToString())
276 Если (!EnableStallLogStackTracing)
278   Вызывает Clipboard.Append(TEXT("BackTrace\n=========\n"))
279   Цикл — for (int32 StackFrameIndex = 0; StackFrameIndex < StallLogItem->BackTrace.Num(); ++StackFrameIndex)
281     Объявляет — const uint64 ProgramCounter = StallLogItem->BackTrace[StackFrameIndex];
282     Вызывает Clipboard.Appendf(TEXT("%02d: [0x%p]\n"), StackFrameIndex, ProgramCounter)
284   Вызывает Clipboard.Append(TEXT("\nUse CMD: \"Editor.StallLogger.EnableStackTrace = 1\" to enable more detailed stacktrace\"\n"))
286 Иначе
288   Вызывает Clipboard.Append(TEXT("\nStackTrace\n==========\n"))
289   Объявляет — const bool StackWalkingInitialized = FPlatformStackWalk::InitStackWalking();
291   Если (StackWalkingInitialized)
293     Цикл — for (int32 StackFrameIndex = 0; StackFrameIndex < StallLogItem->BackTrace.Num(); ++StackFrameIndex)
295       Объявляет — FProgramCounterSymbolInfo SymbolInfo;
296       Объявляет — const uint64 ProgramCounter = StallLogItem->BackTrace[StackFrameIndex];
297       Вызывает FPlatformStackWalk::ProgramCounterToSymbolInfo(ProgramCounter, SymbolInfo)
300       Объявляет — const ANSICHAR* Pos0 = FCStringAnsi::Strrchr( SymbolInfo.ModuleName, '\\' );
301       Объявляет — const ANSICHAR* Pos1 = FCStringAnsi::Strrchr( SymbolInfo.ModuleName, '/' );
302       Объявляет — const UPTRINT RealPos = FMath::Max(reinterpret_cast<UPTRINT>(Pos0), reinterpret_cast<UPTRINT>(Pos1) );
303       Объявляет — const ANSICHAR* StrippedModuleName = RealPos > 0 ? reinterpret_cast<const ANSICHAR*>(RealPos + 1) : SymbolInfo.ModuleName;
305       Вызывает Clipboard.Appendf(TEXT("%02d: [0x%p] [%s] : [%s] : <%s>:%d\n"), StackFrameIndex, ProgramCounter, ANSI_TO_TCHAR(StrippedModuleName), ANSI_TO_TCHAR(SymbolInfo.FunctionName), ANSI_TO_TCHAR(SymbolInfo.Filename), SymbolInfo.LineNumber)
314   Иначе
316     Вызывает Clipboard.Append(TEXT("- Failed to initialize StackWalking\n"))
320 Вызывает FPlatformApplicationMisc::ClipboardCopy(*Clipboard)
322 Объявляет — FNotificationInfo Info(LOCTEXT("StallLogInfoCopied", "Copied to clipboard"));
323 Записывает в Info.ExpireDuration значение 2.0f
324 Вызывает FSlateNotificationManager::Get().AddNotification(Info)
326 Возвращает FReply::Handled()
```

<a id="sym-241053"></a>

## __anon47bc3c670211::SStallLog::SLATE_BEGIN_ARGS

Plugins/Experimental/EditorPerformance/Source/StallLogSubsystem/Private/StallLogSubsystem.cpp, строка 354 · function

```
__anon47bc3c670211::SStallLog::SLATE_BEGIN_ARGS(SStallLog)
```

AST · строки 354–354

```
354 Пустое тело функции.
```

<a id="sym-241054"></a>

## __anon47bc3c670211::SStallLog::SLATE_EVENT

Plugins/Experimental/EditorPerformance/Source/StallLogSubsystem/Private/StallLogSubsystem.cpp, строка 355 · prototype

```
__anon47bc3c670211::SStallLog::SLATE_EVENT(FStallLogClearLog,OnClearLog)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-241055"></a>

## __anon47bc3c670211::SStallLog::Construct

Plugins/Experimental/EditorPerformance/Source/StallLogSubsystem/Private/StallLogSubsystem.cpp, строка 361 · prototype

```
void __anon47bc3c670211::SStallLog::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0242.md#sym-241057)

<a id="sym-241056"></a>

## __anon47bc3c670211::SStallLog::~SStallLog

Plugins/Experimental/EditorPerformance/Source/StallLogSubsystem/Private/StallLogSubsystem.cpp, строка 369 · prototype

```
__anon47bc3c670211::SStallLog::~SStallLog()
```

Явное объявление · строки 369–369

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-241057"></a>

## __anon47bc3c670211::SStallLog::Construct

Plugins/Experimental/EditorPerformance/Source/StallLogSubsystem/Private/StallLogSubsystem.cpp, строка 371 · function

```
void __anon47bc3c670211::SStallLog::Construct(const FArguments & InArgs)
```

AST · строки 371–467

```
373 Объявляет — auto StallLogGenerateRow = [](FStallLogItemPtr StallLogItem, const TSharedRef<STableViewBase>& OwnerTable) -> TSharedRef<ITableRow> { return SNew(SStallLogItemRow, OwnerTable, StallLogItem); };
378 Записывает в ClearLogDelegate значение InArgs._OnClearLog
380 Операция — ChildSlot .Padding(3) [ SNew(SVerticalBox) // Table +SVerticalBox::Slot() .AutoHeight() .VAlign(EVerticalAlignment::VAlign_Top) .Padding(FMargin(0.0f, 4.0f, 0.0f, 4.0f)) [ SNew(SSplitter) .PhysicalSplitterHandleSize(2.0f) .ResizeMode(ESplitterResizeMode::FixedSize) + SSplitter::Slot() .Value(0.15f) [ SNew(SBox) .Padding(FMargin(4.f)) [ SNew(SBorder) .Padding(FMargin(0)) .BorderImage(FAppStyle::GetBrush("Brushes.Recessed")) [ SAssignNew(ListViewPtr, SListView<TSharedPtr<FStallLogItem>>) .ListItemsSource(InArgs._StallLogItems) .OnGenerateRow_Lambda(StallLogGenerateRow) .SelectionMode(ESelectionMode::None) .HeaderRow ( SNew(SHeaderRow) + SHeaderRow::Column(ColumnName_Location) .DefaultLabel(LOCTEXT("StallLogColumnHeader_StallDetectorName", "Stall Detector Name")) .FillWidth(0.3f) + SHeaderRow::Column(ColumnName_Thread) .DefaultLabel(LOCTEXT("StallLogColumnHeader_ThreadName", "Thread Name")) .FillWidth(0.3f) + SHeaderRow::Column(ColumnName_Duration) .DefaultLabel(LOCTEXT("StallLogColumnHeader_Duration", "Duration")) .FillWidth(0.3f) + SHeaderRow::Column(ColumnName_Time) .DefaultLabel(LOCTEXT("StallLogColumnHeader_Time", "Time Of Stall")) .FillWidth(0.3f) + SHeaderRow::Column(ColumnName_Copy) .DefaultLabel(LOCTEXT("StallLogColumnHeader_CopyButton", "Copy Stall Info")) .FillWidth(0.1f) ) ] ] ] ] +SVerticalBox::Slot() [ SNew(SSpacer) ] +SVerticalBox::Slot() .AutoHeight() .VAlign(EVerticalAlignment::VAlign_Bottom) [ SNew(SButton) .OnClicked_Lambda([this]() { const bool Executed = ClearLogDelegate.ExecuteIfBound(); return Executed ? FReply::Handled() : FReply::Unhandled(); }) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("StallLog_Clear", "Clear Stall Log")) .Justification(ETextJustify::Center) ] ] ] ]
```

<a id="sym-241058"></a>

## __anon47bc3c670211::SStallLog::Construct::__anon47bc3c670402

Plugins/Experimental/EditorPerformance/Source/StallLogSubsystem/Private/StallLogSubsystem.cpp, строка 374 · function

```
TSharedRef<ITableRow> __anon47bc3c670211::SStallLog::Construct::__anon47bc3c670402(FStallLogItemPtr StallLogItem, const TSharedRef<STableViewBase>& OwnerTable)
```

Лямбда AST · строки 374–376

```
373 Захват лямбды — []
375 Возвращает SNew(SStallLogItemRow, OwnerTable, StallLogItem)
```

<a id="sym-241059"></a>

## __anon47bc3c670211::SStallLog::Construct::__anon47bc3c670502

Plugins/Experimental/EditorPerformance/Source/StallLogSubsystem/Private/StallLogSubsystem.cpp, строка 449 · function

```
__anon47bc3c670211::SStallLog::Construct::__anon47bc3c670502()
```

Лямбда AST · строки 449–452

```
448 Захват лямбды — [this]
450 Объявляет — const bool Executed = ClearLogDelegate.ExecuteIfBound();
451 Возвращает Executed ? FReply::Handled() : FReply::Unhandled()
```

<a id="sym-241060"></a>

## FStallLogHistory::OnStallDetected

Plugins/Experimental/EditorPerformance/Source/StallLogSubsystem/Private/StallLogSubsystem.cpp, строка 470 · function

```
void FStallLogHistory::OnStallDetected(uint64 UniqueID,FDateTime InDetectTime,TConstArrayView<uint64> Backtrace)
```

AST · строки 470–488

```
475 Вызывает checkf(IsInGameThread(), TEXT("Can only be run on GameThread"))
477 Объявляет — FStallLogItem Existing;
478 Если (InFlightStalls.RemoveAndCopyValue(UniqueID, Existing))
481   Вызывает AddStallToLog(MakeShared<FStallLogItem>(MoveTemp(Existing), InDetectTime, Backtrace))
483 Иначе
486   Вызывает InFlightStalls.Add(UniqueID, FStallLogItem(InDetectTime, Backtrace))
```

<a id="sym-241061"></a>

## FStallLogHistory::OnStallCompleted

Plugins/Experimental/EditorPerformance/Source/StallLogSubsystem/Private/StallLogSubsystem.cpp, строка 490 · function

```
void FStallLogHistory::OnStallCompleted(uint32 ThreadID,FStringView StatName,uint64 UniqueID,FDateTime InCompletedTime,float InDurationSeconds,bool bWasDetectedWithBacktrace)
```

AST · строки 490–520

```
492 Вызывает checkf(IsInGameThread(), TEXT("Can only be run on GameThread"))
494 Объявляет — FString ThreadName = FThreadManager::GetThreadName(ThreadID);
495 Если (bWasDetectedWithBacktrace)
497   Объявляет — FStallLogItem Existing;
498   Если (InFlightStalls.RemoveAndCopyValue(UniqueID, Existing))
502     Вызывает AddStallToLog(MakeShared<FStallLogItem>(MoveTemp(Existing), StatName, MoveTemp(ThreadName), InDurationSeconds))
504   Иначе
507     Вызывает InFlightStalls.Add(UniqueID, FStallLogItem(StatName, FThreadManager::GetThreadName(ThreadID), InDurationSeconds))
511 Иначе
514   Вызывает AddStallToLog(MakeShared<FStallLogItem>( StatName, MoveTemp(ThreadName), InDurationSeconds, InCompletedTime))
```

<a id="sym-241062"></a>

## FStallLogHistory::AddStallToLog

Plugins/Experimental/EditorPerformance/Source/StallLogSubsystem/Private/StallLogSubsystem.cpp, строка 522 · function

```
void FStallLogHistory::AddStallToLog(FStallLogItemPtr LogItemToAdd)
```

AST · строки 522–526

```
524 Вызывает StallLogs.Emplace(LogItemToAdd)
525 Вызывает SetHasViewedStalls(false)
```

<a id="sym-241063"></a>

## __anon47bc3c670611::RegisterStallsLogListing

Plugins/Experimental/EditorPerformance/Source/StallLogSubsystem/Private/StallLogSubsystem.cpp, строка 535 · function

```
void __anon47bc3c670611::RegisterStallsLogListing()
```

AST · строки 535–543

```
537 Объявляет — FMessageLogInitializationOptions InitOptions;
538 Записывает в InitOptions.bShowFilters значение true
539 Записывает в InitOptions.bAllowClear значение true
541 Объявляет — FMessageLogModule& MessageLogModule = FModuleManager::LoadModuleChecked<FMessageLogModule>("MessageLog");
542 Вызывает MessageLogModule.RegisterLogListing("StallLog", LOCTEXT("StallLog", "Editor Stall Logger"), InitOptions)
```

<a id="sym-241064"></a>

## __anon47bc3c670611::UnregisterStallsLogListing

Plugins/Experimental/EditorPerformance/Source/StallLogSubsystem/Private/StallLogSubsystem.cpp, строка 545 · function

```
void __anon47bc3c670611::UnregisterStallsLogListing()
```

AST · строки 545–549

```
547 Объявляет — FMessageLogModule& MessageLogModule = FModuleManager::LoadModuleChecked<FMessageLogModule>("MessageLog");
548 Вызывает MessageLogModule.UnregisterLogListing("StallLog")
```

<a id="sym-241065"></a>

## UStallLogSubsystem::ShouldCreateSubsystem

Plugins/Experimental/EditorPerformance/Source/StallLogSubsystem/Private/StallLogSubsystem.cpp, строка 552 · function

```
bool UStallLogSubsystem::ShouldCreateSubsystem(UObject * Outer) const
```

AST · строки 552–564

```
554 Ветка препроцессора — #if !WITH_EDITOR
555   Возвращает false
558 Если (!FSlateApplication::IsInitialized())
560   Возвращает false
563 Возвращает Super::ShouldCreateSubsystem(Outer)
```

<a id="sym-241066"></a>

## UStallLogSubsystem::Initialize

Plugins/Experimental/EditorPerformance/Source/StallLogSubsystem/Private/StallLogSubsystem.cpp, строка 566 · function

```
void UStallLogSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 566–574

```
568 Вызывает UEditorSubsystem::Initialize(Collection)
570 Записывает в StallLogHistory значение MakeShared<FStallLogHistory>()
572 Вызывает RegisterStallsLogListing()
573 Вызывает RegisterStallDetectedDelegates()
```

<a id="sym-241067"></a>

## UStallLogSubsystem::Deinitialize

Plugins/Experimental/EditorPerformance/Source/StallLogSubsystem/Private/StallLogSubsystem.cpp, строка 576 · function

```
void UStallLogSubsystem::Deinitialize()
```

AST · строки 576–580

```
578 Вызывает UnregisterStallDetectedDelegates()
579 Вызывает UnregisterStallsLogListing()
```

<a id="sym-241068"></a>

## UStallLogSubsystem::CreateStallLogPanel

Plugins/Experimental/EditorPerformance/Source/StallLogSubsystem/Private/StallLogSubsystem.cpp, строка 582 · function

```
TSharedRef<SWidget> UStallLogSubsystem::CreateStallLogPanel()
```

AST · строки 582–598

```
584 Вызывает StallLogHistory->SetHasViewedStalls(true)
586 Объявляет — TSharedRef<SWidget> StallLog = SNew(SStallLog) .StallLogItems(&StallLogHistory->GetStallLog()) .OnClearLog_Lambda([StallLogHistoryWkPtr = this->StallLogHistory.ToWeakPtr()] { TSharedPtr<FStallLogHistory> StallLogHistoryPtr = StallLogHistoryWkPtr.Pin(); if (StallLogHistoryPtr) { StallLogHistoryPtr->ClearStallLog(); } });
597 Возвращает StallLog
```

<a id="sym-241069"></a>

## UStallLogSubsystem::CreateStallLogPanel::__anon47bc3c670702

Plugins/Experimental/EditorPerformance/Source/StallLogSubsystem/Private/StallLogSubsystem.cpp, строка 589 · function

```
UStallLogSubsystem::CreateStallLogPanel::__anon47bc3c670702
```

Лямбда AST · строки 589–595

```
588 Захват лямбды — [StallLogHistoryWkPtr = this->StallLogHistory.ToWeakPtr()]
590 Объявляет — TSharedPtr<FStallLogHistory> StallLogHistoryPtr = StallLogHistoryWkPtr.Pin();
591 Если (StallLogHistoryPtr)
593   Вызывает StallLogHistoryPtr->ClearStallLog()
```

<a id="sym-241070"></a>

## UStallLogSubsystem::RegisterStallDetectedDelegates

Plugins/Experimental/EditorPerformance/Source/StallLogSubsystem/Private/StallLogSubsystem.cpp, строка 600 · function

```
void UStallLogSubsystem::RegisterStallDetectedDelegates()
```

AST с фрагментами · строки 600–671

```
605 Ветка препроцессора — #if STALL_DETECTOR
607   Записывает в OnStallDetectedDelegate значение UE::FStallDetector::StallDetected.AddLambda( [StallLogHistory = this->StallLogHistory](const UE::FStallDetectedParams& Params) { if (!EnableStallLogSubsystem) { return; } FDateTime Now = FDateTime::Now(); // Add a bookmark to Insights when a stall is detected // Helps understand the context of the stall on the thread timeline TRACE_BOOKMARK(TEXT("Stall [%s]"), *FString(Params.StatName)); FFunctionGraphTask::CreateAndDispatchWhenReady( [StallLogHistory, UniqueID = Params.UniqueID, Backtrace = Params.Backtrace, StatName = FText::FromStringView(Params.StatName), Now, ThreadID = Params.ThreadId]() mutable { check(IsInGameThread()) StallLogHistory->OnStallDetected(UniqueID, Now, Backtrace); }, GET_STATID(STAT_FDelegateGraphTask_StallLogger), nullptr, ENamedThreads::GameThread); })
637   Записывает в OnStallCompletedDelegate значение UE::FStallDetector::StallCompleted.AddLambda( [StallLogHistory = this->StallLogHistory](const UE::FStallCompletedParams& Params) { if (!EnableStallLogSubsystem) { return; } // Log the end event to the message log. Make sure we're doing that from the game thread. const FGraphEventArray* Prerequisites = nullptr; FGraphEventRef LogStallEndAsyncTask_GameThread( FFunctionGraphTask::CreateAndDispatchWhenReady( [Params, Now = FDateTime::Now(), StallLogHistory]() { check(IsInGameThread()); FMessageLog MessageLog("StallLog"); StallLogHistory->OnStallCompleted( Params.ThreadId, Params.StatName, Params.UniqueID, Now, float( Params.BudgetSeconds + Params.OverbudgetSeconds ), Params.bWasTriggered); }, GET_STATID(STAT_FDelegateGraphTask_StallLogger), Prerequisites, ENamedThreads::GameThread)); } )
```

<a id="sym-241071"></a>

## UStallLogSubsystem::RegisterStallDetectedDelegates::__anon47bc3c670802

Plugins/Experimental/EditorPerformance/Source/StallLogSubsystem/Private/StallLogSubsystem.cpp, строка 609 · function

```
UStallLogSubsystem::RegisterStallDetectedDelegates::__anon47bc3c670802(const UE::FStallDetectedParams& Params)
```

Лямбда AST с фрагментами · строки 609–635

```
608 Захват лямбды — [StallLogHistory = this->StallLogHistory]
610 Если (!EnableStallLogSubsystem)
612   Завершает вызов без значения
615 Объявляет — FDateTime Now = FDateTime::Now();
619 Вызывает TRACE_BOOKMARK(TEXT("Stall [%s]"), *FString(Params.StatName))
621 Вызывает FFunctionGraphTask::CreateAndDispatchWhenReady( [StallLogHistory, UniqueID = Params.UniqueID, Backtrace = Params.Backtrace, StatName = FText::FromStringView(Params.StatName), Now, ThreadID = Params.ThreadId]() mutable { check(IsInGameThread()) StallLogHistory->OnStallDetected(UniqueID, Now, Backtrace); }, GET_STATID(STAT_FDelegateGraphTask_StallLogger), nullptr, ENamedThreads::GameThread)
```

<a id="sym-241072"></a>

## UStallLogSubsystem::RegisterStallDetectedDelegates::__anon47bc3c670802::__anon47bc3c670902

Plugins/Experimental/EditorPerformance/Source/StallLogSubsystem/Private/StallLogSubsystem.cpp, строка 627 · function

```
UStallLogSubsystem::RegisterStallDetectedDelegates::__anon47bc3c670802::__anon47bc3c670902()
```

Лямбда AST с фрагментами · строки 627–631

```
622 Захват лямбды — [StallLogHistory, UniqueID = Params.UniqueID, Backtrace = Params.Backtrace, StatName = FText::FromStringView(Params.StatName), Now, ThreadID = Params.ThreadId]
628 Объявляет — check(IsInGameThread())
630 Вызывает StallLogHistory->OnStallDetected(UniqueID, Now, Backtrace)
```

<a id="sym-241073"></a>

## UStallLogSubsystem::RegisterStallDetectedDelegates::__anon47bc3c670a02

Plugins/Experimental/EditorPerformance/Source/StallLogSubsystem/Private/StallLogSubsystem.cpp, строка 639 · function

```
UStallLogSubsystem::RegisterStallDetectedDelegates::__anon47bc3c670a02(const UE::FStallCompletedParams& Params)
```

Лямбда AST · строки 639–668

```
638 Захват лямбды — [StallLogHistory = this->StallLogHistory]
640 Если (!EnableStallLogSubsystem)
642   Завершает вызов без значения
646 Объявляет — const FGraphEventArray* Prerequisites = nullptr;
648 Объявляет — FGraphEventRef LogStallEndAsyncTask_GameThread( FFunctionGraphTask::CreateAndDispatchWhenReady( [Params, Now = FDateTime::Now(), StallLogHistory]() { check(IsInGameThread()); FMessageLog MessageLog("StallLog"); StallLogHistory->OnStallCompleted( Params.ThreadId, Params.StatName, Params.UniqueID, Now, float( Params.BudgetSeconds + Params.OverbudgetSeconds ), Params.bWasTriggered); }, GET_STATID(STAT_FDelegateGraphTask_StallLogger), Prerequisites, ENamedThreads::GameThread));
```

<a id="sym-241074"></a>

## UStallLogSubsystem::RegisterStallDetectedDelegates::__anon47bc3c670a02::__anon47bc3c670b02

Plugins/Experimental/EditorPerformance/Source/StallLogSubsystem/Private/StallLogSubsystem.cpp, строка 652 · function

```
UStallLogSubsystem::RegisterStallDetectedDelegates::__anon47bc3c670a02::__anon47bc3c670b02()
```

Лямбда AST · строки 652–664

```
650 Захват лямбды — [Params, Now = FDateTime::Now(), StallLogHistory]
653 Вызывает check(IsInGameThread())
655 Объявляет — FMessageLog MessageLog("StallLog");
657 Вызывает StallLogHistory->OnStallCompleted( Params.ThreadId, Params.StatName, Params.UniqueID, Now, float( Params.BudgetSeconds + Params.OverbudgetSeconds ), Params.bWasTriggered)
```

<a id="sym-241075"></a>

## UStallLogSubsystem::UnregisterStallDetectedDelegates

Plugins/Experimental/EditorPerformance/Source/StallLogSubsystem/Private/StallLogSubsystem.cpp, строка 673 · function

```
void UStallLogSubsystem::UnregisterStallDetectedDelegates()
```

AST · строки 673–682

```
675 Ветка препроцессора — #if STALL_DETECTOR
676   Вызывает UE::FStallDetector::StallDetected.Remove(OnStallCompletedDelegate)
677   Вызывает OnStallCompletedDelegate.Reset()
679   Вызывает UE::FStallDetector::StallDetected.Remove(OnStallCompletedDelegate)
680   Вызывает OnStallCompletedDelegate.Reset()
```

<a id="sym-241076"></a>

## UE::Debug::StallCommand

Plugins/Experimental/EditorPerformance/Source/StallLogSubsystem/Private/StallLogSubsystem.cpp, строка 686 · function

```
void UE::Debug::StallCommand(const TArray<FString> & Arguments)
```

AST · строки 686–708

```
688 Объявляет — float SecondsToStall = 2.0;
689 Если (Arguments.Num() >= 1)
691   Вызывает LexFromString(SecondsToStall, *Arguments[0])
694 Вызывает FFunctionGraphTask::CreateAndDispatchWhenReady( [SecondsToStall]() { SCOPED_NAMED_EVENT_TEXT(TEXT("Fake Stall"), FColor::Red); SCOPE_STALL_COUNTER(FakeStall, 1.0f); const float StartTime = (float)FPlatformTime::Seconds(); FPlatformProcess::SleepNoStats(SecondsToStall); while (FPlatformTime::Seconds() - StartTime < SecondsToStall) { // Busy wait the rest if not slept long enough } }, TStatId(), nullptr, ENamedThreads::AnyThread)
```

<a id="sym-241077"></a>

## UE::Debug::StallCommand::__anon47bc3c670c02

Plugins/Experimental/EditorPerformance/Source/StallLogSubsystem/Private/StallLogSubsystem.cpp, строка 696 · function

```
UE::Debug::StallCommand::__anon47bc3c670c02()
```

Лямбда AST · строки 696–707

```
695 Захват лямбды — [SecondsToStall]
697 Вызывает SCOPED_NAMED_EVENT_TEXT(TEXT("Fake Stall"), FColor::Red)
698 Вызывает SCOPE_STALL_COUNTER(FakeStall, 1.0f)
700 Объявляет — const float StartTime = (float)FPlatformTime::Seconds();
701 Вызывает FPlatformProcess::SleepNoStats(SecondsToStall)
703 Цикл с условием — while (FPlatformTime::Seconds() - StartTime < SecondsToStall)
```

<a id="sym-241078"></a>

## UE::Debug::StallAndReportCommand

Plugins/Experimental/EditorPerformance/Source/StallLogSubsystem/Private/StallLogSubsystem.cpp, строка 710 · function

```
void UE::Debug::StallAndReportCommand(const TArray<FString> & Arguments)
```

AST · строки 710–732

```
712 Объявляет — float SecondsToStall = 2.0;
713 Если (Arguments.Num() >= 1)
715   Вызывает LexFromString(SecondsToStall, *Arguments[0])
718 Вызывает FFunctionGraphTask::CreateAndDispatchWhenReady( [SecondsToStall]() { SCOPED_NAMED_EVENT_TEXT(TEXT("Fake Stall"), FColor::Red); SCOPE_STALL_REPORTER_ALWAYS(FakeStall, 1.0f); const double StartTime = FPlatformTime::Seconds(); FPlatformProcess::SleepNoStats(SecondsToStall); while (FPlatformTime::Seconds() - StartTime < SecondsToStall) { // Busy wait the rest if not slept long enough } }, TStatId(), nullptr, ENamedThreads::AnyThread)
```

<a id="sym-241079"></a>

## UE::Debug::StallAndReportCommand::__anon47bc3c670d02

Plugins/Experimental/EditorPerformance/Source/StallLogSubsystem/Private/StallLogSubsystem.cpp, строка 720 · function

```
UE::Debug::StallAndReportCommand::__anon47bc3c670d02()
```

Лямбда AST · строки 720–731

```
719 Захват лямбды — [SecondsToStall]
721 Вызывает SCOPED_NAMED_EVENT_TEXT(TEXT("Fake Stall"), FColor::Red)
722 Вызывает SCOPE_STALL_REPORTER_ALWAYS(FakeStall, 1.0f)
724 Объявляет — const double StartTime = FPlatformTime::Seconds();
725 Вызывает FPlatformProcess::SleepNoStats(SecondsToStall)
727 Цикл с условием — while (FPlatformTime::Seconds() - StartTime < SecondsToStall)
```

<a id="sym-241080"></a>

## UStallLogSubsystem::ShouldCreateSubsystem

Plugins/Experimental/EditorPerformance/Source/StallLogSubsystem/Public/StallLogSubsystem.h, строка 31 · prototype

```
UE_API bool UStallLogSubsystem::ShouldCreateSubsystem(UObject * Outer) const
```

[Разбор связанной реализации](symbols-0242.md#sym-241065)

<a id="sym-241081"></a>

## UStallLogSubsystem::Initialize

Plugins/Experimental/EditorPerformance/Source/StallLogSubsystem/Public/StallLogSubsystem.h, строка 32 · prototype

```
UE_API void UStallLogSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-0242.md#sym-241066)

<a id="sym-241082"></a>

## UStallLogSubsystem::Deinitialize

Plugins/Experimental/EditorPerformance/Source/StallLogSubsystem/Public/StallLogSubsystem.h, строка 33 · prototype

```
UE_API void UStallLogSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-0242.md#sym-241067)

<a id="sym-241083"></a>

## UStallLogSubsystem::CreateStallLogPanel

Plugins/Experimental/EditorPerformance/Source/StallLogSubsystem/Public/StallLogSubsystem.h, строка 35 · prototype

```
UE_API TSharedRef<SWidget> UStallLogSubsystem::CreateStallLogPanel()
```

[Разбор связанной реализации](symbols-0242.md#sym-241068)

<a id="sym-241084"></a>

## UStallLogSubsystem::RegisterStallDetectedDelegates

Plugins/Experimental/EditorPerformance/Source/StallLogSubsystem/Public/StallLogSubsystem.h, строка 38 · prototype

```
void UStallLogSubsystem::RegisterStallDetectedDelegates()
```

[Разбор связанной реализации](symbols-0242.md#sym-241070)

<a id="sym-241085"></a>

## UStallLogSubsystem::UnregisterStallDetectedDelegates

Plugins/Experimental/EditorPerformance/Source/StallLogSubsystem/Public/StallLogSubsystem.h, строка 39 · prototype

```
void UStallLogSubsystem::UnregisterStallDetectedDelegates()
```

[Разбор связанной реализации](symbols-0242.md#sym-241075)

<a id="sym-241086"></a>

## FEditorTRSGizmoModule::OnUsesNewTRSGizmosChanged

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmo/Private/EditorTRSGizmoModule.cpp, строка 26 · function

```
void FEditorTRSGizmoModule::OnUsesNewTRSGizmosChanged(bool bInUsesNewTRSGizmos)
```

AST · строки 26–66

```
28 Объявляет — const bool bWillUseNewGizmos = bInUsesNewTRSGizmos && GetDefault<UEditorTRSEditorSettings>()->bEnableExperimentalGizmo58;
30 Объявляет — static bool bUsesNewGizmos = false;
32 Если (bUsesNewGizmos == bWillUseNewGizmos)
34   Завершает вызов без значения
37 Записывает в bUsesNewGizmos значение bWillUseNewGizmos
39 Объявляет — constexpr const TCHAR* ITFGizmoEnabledCVars[] = { TEXT("Editor.EnableITFCursorOverrideSupport"), TEXT("DragTools.EnableITFTools"), TEXT("ViewportInteractions.EnableITFInteractions"), TEXT("Editor.UnboundedCursorDrag") };
46 Объявляет — constexpr const TCHAR* ITFGizmoDisabledCVars[] = { TEXT("Editor.AlwaysSnapPercentageBasedScale") };
50 Объявляет — auto ToggleCVars = [](auto& CVars, bool bEnable) { for (const TCHAR* CVarToToggle : CVars) { if (IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(CVarToToggle)) { if (CVar->GetBool() != bEnable) { CVar->Set(bEnable); } } } };
64 Вызывает ToggleCVars(ITFGizmoEnabledCVars, bWillUseNewGizmos)
65 Вызывает ToggleCVars(ITFGizmoDisabledCVars, !bWillUseNewGizmos)
```

<a id="sym-241087"></a>

## FEditorTRSGizmoModule::OnUsesNewTRSGizmosChanged::__anon82d2eea40102

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmo/Private/EditorTRSGizmoModule.cpp, строка 51 · function

```
FEditorTRSGizmoModule::OnUsesNewTRSGizmosChanged::__anon82d2eea40102(auto& CVars, bool bEnable)
```

Лямбда AST · строки 51–62

```
50 Захват лямбды — []
52 Перебор — for (const TCHAR* CVarToToggle : CVars)
54   Если (IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(CVarToToggle))
56     Если (CVar->GetBool() != bEnable)
58       Вызывает CVar->Set(bEnable)
```

<a id="sym-241088"></a>

## FEditorTRSGizmoModule::OnGizmoCreated

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmo/Private/EditorTRSGizmoModule.cpp, строка 67 · function

```
void FEditorTRSGizmoModule::OnGizmoCreated(UTransformGizmo *)
```

AST · строки 67–77

```
69 Вызывает OnUsesNewTRSGizmosChanged(UEditorInteractiveGizmoManager::UsesNewTRSGizmos())
71 Если (!TRSGizmoChangeDelegate.IsValid())
73   Записывает в TRSGizmoChangeDelegate значение UEditorInteractiveGizmoManager::OnUsesNewTRSGizmosChangedDelegate().AddStatic( &FEditorTRSGizmoModule::OnUsesNewTRSGizmosChanged )
```

<a id="sym-241089"></a>

## FEditorTRSGizmoModule::OnPostEngineInit

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmo/Private/EditorTRSGizmoModule.cpp, строка 79 · function

```
void FEditorTRSGizmoModule::OnPostEngineInit()
```

AST · строки 79–85

```
81 Если (UEditorInteractiveGizmoSubsystem* GizmoSubsystem = GEditor->GetEditorSubsystem<UEditorInteractiveGizmoSubsystem>())
83   Вызывает GizmoSubsystem->RegisterTransformGizmoBuilder(NewObject<UEditorTRSGizmoBuilder>())
```

<a id="sym-241090"></a>

## FEditorTRSGizmoModule::OnLevelEditorCreated

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmo/Private/EditorTRSGizmoModule.cpp, строка 87 · function

```
void FEditorTRSGizmoModule::OnLevelEditorCreated(TSharedPtr<ILevelEditor> InLevelEditor)
```

AST · строки 87–90

```
89 Вызывает InLevelEditor->GetEditorModeManager().OnEditorModeIDChanged().AddRaw(this, &FEditorTRSGizmoModule::OnModeChanged)
```

<a id="sym-241091"></a>

## FEditorTRSGizmoModule::OnModeChanged

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmo/Private/EditorTRSGizmoModule.cpp, строка 92 · function

```
void FEditorTRSGizmoModule::OnModeChanged(const FEditorModeID &,bool)
```

Передаёт управление OnGizmoCreated с аргументами nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 92–95

```
94 Вызывает OnGizmoCreated(nullptr)
```

<a id="sym-241092"></a>

## FEditorTRSGizmoModule::StartupModule

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmo/Private/EditorTRSGizmoModule.cpp, строка 98 · function

```
void FEditorTRSGizmoModule::StartupModule()
```

AST · строки 98–118

```
100 Если (!IsRunningCommandlet())
102   Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::LoadModuleChecked<FLevelEditorModule>(TEXT("LevelEditor"));
103   Вызывает LevelEditorModule.OnLevelEditorCreated().AddRaw(this, &FEditorTRSGizmoModule::OnLevelEditorCreated)
107   Вызывает FModuleManager::Get().LoadModule(TEXT("InteractiveToolsFramework"))
109   Если (GEngine && GEngine->IsInitialized())
111     Вызывает OnPostEngineInit()
113   Иначе
115     Вызывает FCoreDelegates::GetOnPostEngineInit().AddRaw(this, &FEditorTRSGizmoModule::OnPostEngineInit)
```

<a id="sym-241093"></a>

## FEditorTRSGizmoModule::ShutdownModule

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmo/Private/EditorTRSGizmoModule.cpp, строка 120 · function

```
void FEditorTRSGizmoModule::ShutdownModule()
```

AST · строки 120–134

```
122 Если (GEngine && !IsRunningCommandlet())
124   Вызывает FCoreDelegates::GetOnPostEngineInit().RemoveAll(this)
126   Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>(TEXT("LevelEditor"));
127   Вызывает LevelEditorModule.OnLevelEditorCreated().RemoveAll(this)
130 Если (TRSGizmoChangeDelegate.IsValid())
132   Вызывает UEditorInteractiveGizmoManager::OnUsesNewTRSGizmosChangedDelegate().Remove(TRSGizmoChangeDelegate)
```

<a id="sym-241094"></a>

## UE::Editor::InteractiveToolsFramework::Tests::Private::GetLevelEditorWindow

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkScreenRecorder.cpp, строка 28 · function

```
TSharedPtr<SWindow> UE::Editor::InteractiveToolsFramework::Tests::Private::GetLevelEditorWindow()
```

AST · строки 28–49

```
30 Объявляет — const FName LevelEditorTabId("LevelEditor");
31 Если (const TSharedPtr<SDockTab> LevelEditorTab = FGlobalTabmanager::Get()->FindExistingLiveTab(FTabId(LevelEditorTabId)))
33   Если (TSharedPtr<SWindow> ParentWindow = LevelEditorTab->GetParentWindow())
35     Возвращает ParentWindow
40 Перебор — for (const TSharedRef<SWindow>& TopLevelWindow : FSlateApplicationBase::Get().GetTopLevelWindows())
42   Если (TopLevelWindow->GetTitle().ToString().Contains(TEXT("Unreal Editor")))
44     Возвращает TopLevelWindow
48 Возвращает nullptr
```

<a id="sym-241095"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::FTestRecorder

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkScreenRecorder.cpp, строка 52 · function

```
UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::FTestRecorder(const FString & InFileName,const bool bInAddOverlay)
```

AST · строки 52–59

```
53 Инициализирует — : OBSClient(MakeShared<OBS::FOBSClient>()) , RecorderState(ERecorderState::None) , FileName(InFileName) , bHasOverlay(bInAddOverlay) , RecorderScene(MakeShared<FTestRecorder::FScene>())
58 Пустое тело функции.
```

<a id="sym-241096"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::Begin

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkScreenRecorder.cpp, строка 61 · function

```
TFuture<bool> UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::Begin()
```

AST · строки 61–212

```
64 Если (GetState() != ERecorderState::Connected)
66   Вызывает SetState(ERecorderState::Connecting)
71 Объявляет — static FString RecordingPath = IFileManager::Get().ConvertToAbsolutePathForExternalAppForWrite(*FPaths::Combine(FPaths::ProjectSavedDir()));
72 Записывает в RecorderSettings.AdvancedOutputFilePath.Value значение RecordingPath
74 Записывает в RecorderSettings.OutputFilenameFormatting.Value значение FString::Format(TEXT("OBSTestRecording_{0}"), FStringFormatOrderedArguments({ FileName }))
76 Записывает в RecorderSettings.AdvancedRecordingFormat2.Value значение TEXT("hybrid_mp4")
78 Записывает в RecorderSettings.CurrentScene.Name значение RecorderScene->Name
81 Объявляет — TSharedPtr<TPromise<bool>> StartRecordPromise = MakeShared<TPromise<bool>>();
83 Вызывает OBSClient->Connect() .Next([WeakThis = AsWeak(), OBS = OBSClient, StartRecordPromise](bool bSuccess) { TSharedPtr<FTestRecorder> StrongThis = WeakThis.Pin(); if (!bSuccess || !StrongThis.IsValid()) { // Update State if (StrongThis.IsValid()) { // We tried to connect, but couldn't, so flag as unavailable StrongThis->SetState(ERecorderState::Unavailable); } StartRecordPromise->SetValue(false); return; } // Update State StrongThis->SetState(ERecorderState::Connected); // Get and Store User Settings TFuture<bool> GetUserSettingsFuture = StrongThis->GetSettings(StrongThis->UserSettings) .Next([WeakThis, OBS, StartRecordPromise](const TValueOrError<FSettings, void>& InUserSettings) -> bool { if (InUserSettings.HasError()) { StartRecordPromise->SetValue(false); return false; } const TSharedPtr<FTestRecorder> StrongerThis = WeakThis.Pin(); if (!StrongerThis.IsValid()) { StartRecordPromise->SetValue(false); return false; } StrongerThis->UserSettings = InUserSettings.GetValue(); return true; }); TSharedPtr<TPromise<bool>> SetRecorderSettingsPromise = MakeShared<TPromise<bool>>(); GetUserSettingsFuture .Next([WeakThis, OBS, StartRecordPromise, SetRecorderSettingsPromise](const bool bGotUserSettings) { TSharedPtr<FTestRecorder> StrongerThis = WeakThis.Pin(); if (!bGotUserSettings || !StrongerThis.IsValid()) { SetRecorderSettingsPromise->SetValue(false); StartRecordPromise->SetValue(false); return; } StrongerThis->SetSettings(StrongerThis->RecorderSettings) .Next([SetRecorderSettingsPromise](const bool bDidSetSettings) { SetRecorderSettingsPromise->SetValue(bDidSetSettings); }); }); TSharedPtr<TPromise<bool>> SetupScenePromise = MakeShared<TPromise<bool>>(); { SetRecorderSettingsPromise->GetFuture() .Next([WeakThis, OBS, StartRecordPromise, SetupScenePromise](const bool bDidSetSettings) { const TSharedPtr<FTestRecorder> StrongerThis = WeakThis.Pin(); if (!bDidSetSettings || !StrongerThis.IsValid()) { SetupScenePromise->SetValue(false); return; } StrongerThis->SetupScene() .Next([WeakThis, SetupScenePromise](const TValueOrError<FTestRecorder::FScene, void>& InScene) { SetupScenePromise->SetValue(!InScene.HasError()); }); }); } SetupScenePromise->GetFuture() .Next([WeakThis, OBS, StartRecordPromise](const bool bDidSetupScene) { if (!bDidSetupScene) { StartRecordPromise->SetValue(false); return; } // Update State if (const TSharedPtr<FTestRecorder> StrongerThis = WeakThis.Pin()) { StrongerThis->SetState(ERecorderState::StartingRecording); } OBS->StartRecord() .Next([WeakThis, StartRecordPromise](const bool bSentMessage) { if (const TSharedPtr<FTestRecorder> SuperStrongThis = WeakThis.Pin()) { // Update State if (bSentMessage) { SuperStrongThis->SetState(ERecorderState::Recording); } } StartRecordPromise->SetValue(bSentMessage); }); }); })
197 Возвращает StartRecordPromise->GetFuture() .Next([WeakThis = AsWeak()](const bool bBeganRecording) { // Update State if (const TSharedPtr<FTestRecorder> StrongThis = WeakThis.Pin()) { if (StrongThis->GetState() != ERecorderState::Unavailable && !bBeganRecording) { // We successfully connected, but didn't begin recording StrongThis->SetState(ERecorderState::Connected); } } return bBeganRecording; })
```

<a id="sym-241097"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::Begin::__anon9facdf600102

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkScreenRecorder.cpp, строка 85 · function

```
UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::Begin::__anon9facdf600102(bool bSuccess)
```

Лямбда AST · строки 85–195

```
84 Захват лямбды — [WeakThis = AsWeak(), OBS = OBSClient, StartRecordPromise]
86 Объявляет — TSharedPtr<FTestRecorder> StrongThis = WeakThis.Pin();
87 Если (!bSuccess || !StrongThis.IsValid())
90   Если (StrongThis.IsValid())
93     Вызывает StrongThis->SetState(ERecorderState::Unavailable)
96   Вызывает StartRecordPromise->SetValue(false)
97   Завершает вызов без значения
101 Вызывает StrongThis->SetState(ERecorderState::Connected)
104 Объявляет — TFuture<bool> GetUserSettingsFuture = StrongThis->GetSettings(StrongThis->UserSettings) .Next([WeakThis, OBS, StartRecordPromise](const TValueOrError<FSettings, void>& InUserSettings) -> bool { if (InUserSettings.HasError()) { StartRecordPromise->SetValue(false); return false; } const TSharedPtr<FTestRecorder> StrongerThis = WeakThis.Pin(); if (!StrongerThis.IsValid()) { StartRecordPromise->SetValue(false); return false; } StrongerThis->UserSettings = InUserSettings.GetValue(); return true; });
125 Объявляет — TSharedPtr<TPromise<bool>> SetRecorderSettingsPromise = MakeShared<TPromise<bool>>();
127 Вызывает GetUserSettingsFuture .Next([WeakThis, OBS, StartRecordPromise, SetRecorderSettingsPromise](const bool bGotUserSettings) { TSharedPtr<FTestRecorder> StrongerThis = WeakThis.Pin(); if (!bGotUserSettings || !StrongerThis.IsValid()) { SetRecorderSettingsPromise->SetValue(false); StartRecordPromise->SetValue(false); return; } StrongerThis->SetSettings(StrongerThis->RecorderSettings) .Next([SetRecorderSettingsPromise](const bool bDidSetSettings) { SetRecorderSettingsPromise->SetValue(bDidSetSettings); }); })
145 Объявляет — TSharedPtr<TPromise<bool>> SetupScenePromise = MakeShared<TPromise<bool>>();
147 Вызывает SetRecorderSettingsPromise->GetFuture() .Next([WeakThis, OBS, StartRecordPromise, SetupScenePromise](const bool bDidSetSettings) { const TSharedPtr<FTestRecorder> StrongerThis = WeakThis.Pin(); if (!bDidSetSettings || !StrongerThis.IsValid()) { SetupScenePromise->SetValue(false); return; } StrongerThis->SetupScene() .Next([WeakThis, SetupScenePromise](const TValueOrError<FTestRecorder::FScene, void>& InScene) { SetupScenePromise->SetValue(!InScene.HasError()); }); })
165 Вызывает SetupScenePromise->GetFuture() .Next([WeakThis, OBS, StartRecordPromise](const bool bDidSetupScene) { if (!bDidSetupScene) { StartRecordPromise->SetValue(false); return; } // Update State if (const TSharedPtr<FTestRecorder> StrongerThis = WeakThis.Pin()) { StrongerThis->SetState(ERecorderState::StartingRecording); } OBS->StartRecord() .Next([WeakThis, StartRecordPromise](const bool bSentMessage) { if (const TSharedPtr<FTestRecorder> SuperStrongThis = WeakThis.Pin()) { // Update State if (bSentMessage) { SuperStrongThis->SetState(ERecorderState::Recording); } } StartRecordPromise->SetValue(bSentMessage); }); })
```

<a id="sym-241098"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::Begin::__anon9facdf600102::__anon9facdf600202

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkScreenRecorder.cpp, строка 106 · function

```
bool UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::Begin::__anon9facdf600102::__anon9facdf600202(const TValueOrError<FSettings, void>& InUserSettings)
```

Лямбда AST · строки 106–123

```
105 Захват лямбды — [WeakThis, OBS, StartRecordPromise]
107 Если (InUserSettings.HasError())
109   Вызывает StartRecordPromise->SetValue(false)
110   Возвращает false
113 Объявляет — const TSharedPtr<FTestRecorder> StrongerThis = WeakThis.Pin();
114 Если (!StrongerThis.IsValid())
116   Вызывает StartRecordPromise->SetValue(false)
117   Возвращает false
120 Записывает в StrongerThis->UserSettings значение InUserSettings.GetValue()
122 Возвращает true
```

<a id="sym-241099"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::Begin::__anon9facdf600102::__anon9facdf600302

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkScreenRecorder.cpp, строка 129 · function

```
UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::Begin::__anon9facdf600102::__anon9facdf600302(const bool bGotUserSettings)
```

Лямбда AST · строки 129–143

```
128 Захват лямбды — [WeakThis, OBS, StartRecordPromise, SetRecorderSettingsPromise]
130 Объявляет — TSharedPtr<FTestRecorder> StrongerThis = WeakThis.Pin();
131 Если (!bGotUserSettings || !StrongerThis.IsValid())
133   Вызывает SetRecorderSettingsPromise->SetValue(false)
134   Вызывает StartRecordPromise->SetValue(false)
135   Завершает вызов без значения
138 Вызывает StrongerThis->SetSettings(StrongerThis->RecorderSettings) .Next([SetRecorderSettingsPromise](const bool bDidSetSettings) { SetRecorderSettingsPromise->SetValue(bDidSetSettings); })
```

<a id="sym-241100"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::Begin::__anon9facdf600102::__anon9facdf600302::__anon9facdf600402

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkScreenRecorder.cpp, строка 140 · function

```
UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::Begin::__anon9facdf600102::__anon9facdf600302::__anon9facdf600402(const bool bDidSetSettings)
```

Лямбда AST · строки 140–142

```
139 Захват лямбды — [SetRecorderSettingsPromise]
141 Вызывает SetRecorderSettingsPromise->SetValue(bDidSetSettings)
```

<a id="sym-241101"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::Begin::__anon9facdf600102::__anon9facdf600502

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkScreenRecorder.cpp, строка 149 · function

```
UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::Begin::__anon9facdf600102::__anon9facdf600502(const bool bDidSetSettings)
```

Лямбда AST · строки 149–162

```
148 Захват лямбды — [WeakThis, OBS, StartRecordPromise, SetupScenePromise]
150 Объявляет — const TSharedPtr<FTestRecorder> StrongerThis = WeakThis.Pin();
151 Если (!bDidSetSettings || !StrongerThis.IsValid())
153   Вызывает SetupScenePromise->SetValue(false)
154   Завершает вызов без значения
157 Вызывает StrongerThis->SetupScene() .Next([WeakThis, SetupScenePromise](const TValueOrError<FTestRecorder::FScene, void>& InScene) { SetupScenePromise->SetValue(!InScene.HasError()); })
```

<a id="sym-241102"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::Begin::__anon9facdf600102::__anon9facdf600502::__anon9facdf600602

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkScreenRecorder.cpp, строка 159 · function

```
UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::Begin::__anon9facdf600102::__anon9facdf600502::__anon9facdf600602(const TValueOrError<FTestRecorder::FScene, void>& InScene)
```

Лямбда AST · строки 159–161

```
158 Захват лямбды — [WeakThis, SetupScenePromise]
160 Вызывает SetupScenePromise->SetValue(!InScene.HasError())
```

<a id="sym-241103"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::Begin::__anon9facdf600102::__anon9facdf600702

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkScreenRecorder.cpp, строка 167 · function

```
UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::Begin::__anon9facdf600102::__anon9facdf600702(const bool bDidSetupScene)
```

Лямбда AST · строки 167–194

```
166 Захват лямбды — [WeakThis, OBS, StartRecordPromise]
168 Если (!bDidSetupScene)
170   Вызывает StartRecordPromise->SetValue(false)
171   Завершает вызов без значения
175 Если (const TSharedPtr<FTestRecorder> StrongerThis = WeakThis.Pin())
177   Вызывает StrongerThis->SetState(ERecorderState::StartingRecording)
180 Вызывает OBS->StartRecord() .Next([WeakThis, StartRecordPromise](const bool bSentMessage) { if (const TSharedPtr<FTestRecorder> SuperStrongThis = WeakThis.Pin()) { // Update State if (bSentMessage) { SuperStrongThis->SetState(ERecorderState::Recording); } } StartRecordPromise->SetValue(bSentMessage); })
```

<a id="sym-241104"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::Begin::__anon9facdf600102::__anon9facdf600702::__anon9facdf600802

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkScreenRecorder.cpp, строка 182 · function

```
UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::Begin::__anon9facdf600102::__anon9facdf600702::__anon9facdf600802(const bool bSentMessage)
```

Лямбда AST · строки 182–193

```
181 Захват лямбды — [WeakThis, StartRecordPromise]
183 Если (const TSharedPtr<FTestRecorder> SuperStrongThis = WeakThis.Pin())
186   Если (bSentMessage)
188     Вызывает SuperStrongThis->SetState(ERecorderState::Recording)
192 Вызывает StartRecordPromise->SetValue(bSentMessage)
```

<a id="sym-241105"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::Begin::__anon9facdf600902

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkScreenRecorder.cpp, строка 199 · function

```
UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::Begin::__anon9facdf600902(const bool bBeganRecording)
```

Лямбда AST · строки 199–211

```
198 Захват лямбды — [WeakThis = AsWeak()]
201 Если (const TSharedPtr<FTestRecorder> StrongThis = WeakThis.Pin())
203   Если (StrongThis->GetState() != ERecorderState::Unavailable && !bBeganRecording)
206     Вызывает StrongThis->SetState(ERecorderState::Connected)
210 Возвращает bBeganRecording
```

<a id="sym-241106"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::BeginOrResume

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkScreenRecorder.cpp, строка 214 · function

```
TFuture<bool> UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::BeginOrResume()
```

AST · строки 214–275

```
216 Объявляет — TSharedPtr<TPromise<bool>> BeginOrResumePromise = MakeShared<TPromise<bool>>();
218 Объявляет — const ERecorderState State = GetState();
221 Если (State == ERecorderState::StartingRecording || State == ERecorderState::Recording)
225   Вызывает BeginOrResumePromise->SetValue(true)
227 Иначе
227   Если (State == ERecorderState::Paused)
230     Вызывает OBSClient->GetRecordStatus() .Next([WeakThis = AsWeak(), OBS = OBSClient, BeginOrResumePromise](const TValueOrError<OBS::FGetRecordStatusResponse, void>& InStatus) { if (InStatus.HasError() || !InStatus.GetValue().bIsOutputPaused) { if (const TSharedPtr<FTestRecorder> StrongThis = WeakThis.Pin()) { StrongThis->Begin() .Next([BeginOrResumePromise](const bool bInDidBegin) { BeginOrResumePromise->SetValue(bInDidBegin); }); } else { BeginOrResumePromise->SetValue(false); } return; } OBS->ResumeRecord() .Next([WeakThis, BeginOrResumePromise](const bool bResumed) { if (const TSharedPtr<FTestRecorder> StrongThis = WeakThis.Pin()) { // Update State StrongThis->SetState(ERecorderState::Recording); } BeginOrResumePromise->SetValue(bResumed); }); })
264   Иначе
267     Вызывает Begin() .Next([BeginOrResumePromise](const bool bInDidBegin) { BeginOrResumePromise->SetValue(bInDidBegin); })
274 Возвращает BeginOrResumePromise->GetFuture()
```

<a id="sym-241107"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::BeginOrResume::__anon9facdf600a02

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkScreenRecorder.cpp, строка 232 · function

```
UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::BeginOrResume::__anon9facdf600a02(const TValueOrError<OBS::FGetRecordStatusResponse, void>& InStatus)
```

Лямбда AST · строки 232–262

```
231 Захват лямбды — [WeakThis = AsWeak(), OBS = OBSClient, BeginOrResumePromise]
233 Если (InStatus.HasError() || !InStatus.GetValue().bIsOutputPaused)
235   Если (const TSharedPtr<FTestRecorder> StrongThis = WeakThis.Pin())
237     Вызывает StrongThis->Begin() .Next([BeginOrResumePromise](const bool bInDidBegin) { BeginOrResumePromise->SetValue(bInDidBegin); })
243   Иначе
245     Вызывает BeginOrResumePromise->SetValue(false)
248   Завершает вызов без значения
251 Вызывает OBS->ResumeRecord() .Next([WeakThis, BeginOrResumePromise](const bool bResumed) { if (const TSharedPtr<FTestRecorder> StrongThis = WeakThis.Pin()) { // Update State StrongThis->SetState(ERecorderState::Recording); } BeginOrResumePromise->SetValue(bResumed); })
```

<a id="sym-241108"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::BeginOrResume::__anon9facdf600a02::__anon9facdf600b02

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkScreenRecorder.cpp, строка 239 · function

```
UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::BeginOrResume::__anon9facdf600a02::__anon9facdf600b02(const bool bInDidBegin)
```

Лямбда AST · строки 239–241

```
238 Захват лямбды — [BeginOrResumePromise]
240 Вызывает BeginOrResumePromise->SetValue(bInDidBegin)
```

<a id="sym-241109"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::BeginOrResume::__anon9facdf600a02::__anon9facdf600c02

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkScreenRecorder.cpp, строка 253 · function

```
UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::BeginOrResume::__anon9facdf600a02::__anon9facdf600c02(const bool bResumed)
```

Лямбда AST · строки 253–261

```
252 Захват лямбды — [WeakThis, BeginOrResumePromise]
254 Если (const TSharedPtr<FTestRecorder> StrongThis = WeakThis.Pin())
257   Вызывает StrongThis->SetState(ERecorderState::Recording)
260 Вызывает BeginOrResumePromise->SetValue(bResumed)
```

<a id="sym-241110"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::BeginOrResume::__anon9facdf600d02

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkScreenRecorder.cpp, строка 269 · function

```
UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::BeginOrResume::__anon9facdf600d02(const bool bInDidBegin)
```

Лямбда AST · строки 269–271

```
268 Захват лямбды — [BeginOrResumePromise]
270 Вызывает BeginOrResumePromise->SetValue(bInDidBegin)
```

<a id="sym-241111"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::Pause

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkScreenRecorder.cpp, строка 277 · function

```
TFuture<bool> UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::Pause()
```

AST · строки 277–298

```
279 Если (!IsRecording() || !OBSClient->IsConnected())
281   Возвращает MakeFulfilledPromise<bool>(false).GetFuture()
284 Возвращает OBSClient->PauseRecord() .Next([WeakThis = AsWeak()](const bool bInPaused) { if (bInPaused) { if (const TSharedPtr<FTestRecorder> StrongThis = WeakThis.Pin()) { // Update State StrongThis->SetState(ERecorderState::Paused); } } return bInPaused; })
```

<a id="sym-241112"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::Pause::__anon9facdf600e02

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkScreenRecorder.cpp, строка 286 · function

```
UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::Pause::__anon9facdf600e02(const bool bInPaused)
```

Лямбда AST · строки 286–297

```
285 Захват лямбды — [WeakThis = AsWeak()]
287 Если (bInPaused)
289   Если (const TSharedPtr<FTestRecorder> StrongThis = WeakThis.Pin())
292     Вызывает StrongThis->SetState(ERecorderState::Paused)
296 Возвращает bInPaused
```

<a id="sym-241113"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::CreateNamedChapter

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkScreenRecorder.cpp, строка 300 · function

```
void UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::CreateNamedChapter(const FString & InChapterName) const
```

AST · строки 300–319

```
302 Если (OBSClient->IsConnected())
304   Вызывает OBSClient->CreateRecordChapter(InChapterName)
306   Если (bHasOverlay)
309     Объявляет — const TSharedPtr<FJsonObject> Settings = MakeShared<FJsonObject>();
310     Вызывает Settings->SetStringField(TEXT("text"), InChapterName)
313     Вызывает OBSClient->SetInputSettings( RecorderScene->TextItem.SourceName, RecorderScene->TextItem.SourceUniqueId, Settings)
```

<a id="sym-241114"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::End

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkScreenRecorder.cpp, строка 321 · function

```
TFuture<bool> UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::End()
```

AST · строки 321–382

```
323 Если (!IsRecording() || !OBSClient->IsConnected())
325   Возвращает MakeFulfilledPromise<bool>(false).GetFuture()
328 Объявляет — TSharedPtr<TPromise<bool>> StopRecordPromise = MakeShared<TPromise<bool>>();
331 Объявляет — const ERecorderState PreviousState = GetState();
332 Вызывает SetState(ERecorderState::StoppingRecording)
334 Вызывает OBSClient->StopRecord() .Next([OBS = OBSClient, WeakThis = AsWeak(), StopRecordPromise](bool bSentMessage) { const TSharedPtr<FTestRecorder> StrongThis = WeakThis.Pin(); if (!bSentMessage || !StrongThis.IsValid()) { StopRecordPromise->SetValue(false); return; } // Restore user parameters TSharedPtr<TPromise<bool>> SetProfileParametersPromise = MakeShared<TPromise<bool>>(); { StrongThis->SetSettings(StrongThis->UserSettings) .Next([SetProfileParametersPromise](const bool bDidSetSettings) { SetProfileParametersPromise->SetValue(bDidSetSettings); }); } SetProfileParametersPromise->GetFuture() .Next([OBS, WeakThis, StopRecordPromise](const bool bDidSetSettings) { // Update State if (const TSharedPtr<FTestRecorder> StrongerThis = WeakThis.Pin()) { StrongerThis->SetState(ERecorderState::Disconnected); } OBS->Close(); StopRecordPromise->SetValue(bDidSetSettings); }); })
368 Возвращает StopRecordPromise->GetFuture() .Next([WeakThis = AsWeak(), PreviousState](const bool bStoppedRecording) { if (const TSharedPtr<FTestRecorder> StrongThis = WeakThis.Pin()) { // Update State, unless we successfully closed the connection if (!bStoppedRecording || StrongThis->GetState() != ERecorderState::Disconnected) { StrongThis->SetState(PreviousState); } } return bStoppedRecording; })
```

<a id="sym-241115"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::End::__anon9facdf600f02

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkScreenRecorder.cpp, строка 336 · function

```
UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::End::__anon9facdf600f02(bool bSentMessage)
```

Лямбда AST · строки 336–366

```
335 Захват лямбды — [OBS = OBSClient, WeakThis = AsWeak(), StopRecordPromise]
337 Объявляет — const TSharedPtr<FTestRecorder> StrongThis = WeakThis.Pin();
338 Если (!bSentMessage || !StrongThis.IsValid())
340   Вызывает StopRecordPromise->SetValue(false)
341   Завершает вызов без значения
345 Объявляет — TSharedPtr<TPromise<bool>> SetProfileParametersPromise = MakeShared<TPromise<bool>>();
347 Вызывает StrongThis->SetSettings(StrongThis->UserSettings) .Next([SetProfileParametersPromise](const bool bDidSetSettings) { SetProfileParametersPromise->SetValue(bDidSetSettings); })
354 Вызывает SetProfileParametersPromise->GetFuture() .Next([OBS, WeakThis, StopRecordPromise](const bool bDidSetSettings) { // Update State if (const TSharedPtr<FTestRecorder> StrongerThis = WeakThis.Pin()) { StrongerThis->SetState(ERecorderState::Disconnected); } OBS->Close(); StopRecordPromise->SetValue(bDidSetSettings); })
```

<a id="sym-241116"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::End::__anon9facdf600f02::__anon9facdf601002

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkScreenRecorder.cpp, строка 349 · function

```
UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::End::__anon9facdf600f02::__anon9facdf601002(const bool bDidSetSettings)
```

Лямбда AST · строки 349–351

```
348 Захват лямбды — [SetProfileParametersPromise]
350 Вызывает SetProfileParametersPromise->SetValue(bDidSetSettings)
```

<a id="sym-241117"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::End::__anon9facdf600f02::__anon9facdf601102

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkScreenRecorder.cpp, строка 356 · function

```
UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::End::__anon9facdf600f02::__anon9facdf601102(const bool bDidSetSettings)
```

Лямбда AST · строки 356–365

```
355 Захват лямбды — [OBS, WeakThis, StopRecordPromise]
358 Если (const TSharedPtr<FTestRecorder> StrongerThis = WeakThis.Pin())
360   Вызывает StrongerThis->SetState(ERecorderState::Disconnected)
363 Вызывает OBS->Close()
364 Вызывает StopRecordPromise->SetValue(bDidSetSettings)
```

<a id="sym-241118"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::End::__anon9facdf601202

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkScreenRecorder.cpp, строка 370 · function

```
UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::End::__anon9facdf601202(const bool bStoppedRecording)
```

Лямбда AST · строки 370–381

```
369 Захват лямбды — [WeakThis = AsWeak(), PreviousState]
371 Если (const TSharedPtr<FTestRecorder> StrongThis = WeakThis.Pin())
374   Если (!bStoppedRecording || StrongThis->GetState() != ERecorderState::Disconnected)
376     Вызывает StrongThis->SetState(PreviousState)
380 Возвращает bStoppedRecording
```

<a id="sym-241119"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::IsRecording

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkScreenRecorder.cpp, строка 384 · function

```
bool UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::IsRecording() const
```

AST · строки 384–388

```
386 Объявляет — const ERecorderState State = GetState();
387 Возвращает State == ERecorderState::Recording || State == ERecorderState::StartingRecording || State == ERecorderState::Paused
```

<a id="sym-241120"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::GetState

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkScreenRecorder.cpp, строка 390 · function

```
FTestRecorder::ERecorderState UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::GetState() const
```

AST · строки 390–394

```
392 Объявляет — const ERecorderState State = RecorderState.load();
393 Возвращает State
```

<a id="sym-241121"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::GetSettings

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkScreenRecorder.cpp, строка 396 · function

```
TFuture<TValueOrError<FTestRecorder::FSettings,void>> UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::GetSettings(const FSettings & InSettings) const
```

AST · строки 396–440

```
398 Объявляет — TSharedPtr<TPromise<TValueOrError<FTestRecorder::FSettings, void>>> GetSettingsPromise = MakeShared<TPromise<TValueOrError<FSettings, void>>>();
401 Объявляет — TSharedPtr<FSettings> Settings = MakeShared<FSettings>(InSettings);
404 Вызывает OBSClient->Connect() .Next([OBS = OBSClient, GetSettingsPromise, Settings](bool bSuccess) { if (!bSuccess) { GetSettingsPromise->SetValue(MakeError()); return; } OBS->GetProfileParameters(Settings->GetParameters()) .Next([OBS, GetSettingsPromise, Settings](const TValueOrError<TArray<OBS::FParameter>, void>& InParameters) { if (InParameters.HasError()) { GetSettingsPromise->SetValue(MakeError()); return; } Settings->SetParameters(InParameters.GetValue()); OBS->GetCurrentProgramScene() .Next([Settings, GetSettingsPromise](const TValueOrError<OBS::FScene, void>& InCurrentScene) { if (InCurrentScene.HasValue()) { Settings->CurrentScene = InCurrentScene.GetValue(); GetSettingsPromise->SetValue(MakeValue(*Settings)); return; } GetSettingsPromise->SetValue(MakeError()); }); }); })
439 Возвращает GetSettingsPromise->GetFuture()
```

<a id="sym-241122"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::GetSettings::__anon9facdf601302

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkScreenRecorder.cpp, строка 406 · function

```
UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::GetSettings::__anon9facdf601302(bool bSuccess)
```

Лямбда AST · строки 406–437

```
405 Захват лямбды — [OBS = OBSClient, GetSettingsPromise, Settings]
407 Если (!bSuccess)
409   Вызывает GetSettingsPromise->SetValue(MakeError())
410   Завершает вызов без значения
413 Вызывает OBS->GetProfileParameters(Settings->GetParameters()) .Next([OBS, GetSettingsPromise, Settings](const TValueOrError<TArray<OBS::FParameter>, void>& InParameters) { if (InParameters.HasError()) { GetSettingsPromise->SetValue(MakeError()); return; } Settings->SetParameters(InParameters.GetValue()); OBS->GetCurrentProgramScene() .Next([Settings, GetSettingsPromise](const TValueOrError<OBS::FScene, void>& InCurrentScene) { if (InCurrentScene.HasValue()) { Settings->CurrentScene = InCurrentScene.GetValue(); GetSettingsPromise->SetValue(MakeValue(*Settings)); return; } GetSettingsPromise->SetValue(MakeError()); }); })
```

<a id="sym-241123"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::GetSettings::__anon9facdf601302::__anon9facdf601402

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkScreenRecorder.cpp, строка 415 · function

```
UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::GetSettings::__anon9facdf601302::__anon9facdf601402(const TValueOrError<TArray<OBS::FParameter>, void>& InParameters)
```

Лямбда AST · строки 415–436

```
414 Захват лямбды — [OBS, GetSettingsPromise, Settings]
416 Если (InParameters.HasError())
418   Вызывает GetSettingsPromise->SetValue(MakeError())
419   Завершает вызов без значения
422 Вызывает Settings->SetParameters(InParameters.GetValue())
424 Вызывает OBS->GetCurrentProgramScene() .Next([Settings, GetSettingsPromise](const TValueOrError<OBS::FScene, void>& InCurrentScene) { if (InCurrentScene.HasValue()) { Settings->CurrentScene = InCurrentScene.GetValue(); GetSettingsPromise->SetValue(MakeValue(*Settings)); return; } GetSettingsPromise->SetValue(MakeError()); })
```

<a id="sym-241124"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::GetSettings::__anon9facdf601302::__anon9facdf601402::__anon9facdf601502

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkScreenRecorder.cpp, строка 426 · function

```
UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::GetSettings::__anon9facdf601302::__anon9facdf601402::__anon9facdf601502(const TValueOrError<OBS::FScene, void>& InCurrentScene)
```

Лямбда AST · строки 426–435

```
425 Захват лямбды — [Settings, GetSettingsPromise]
427 Если (InCurrentScene.HasValue())
429   Записывает в Settings->CurrentScene значение InCurrentScene.GetValue()
430   Вызывает GetSettingsPromise->SetValue(MakeValue(*Settings))
431   Завершает вызов без значения
434 Вызывает GetSettingsPromise->SetValue(MakeError())
```

<a id="sym-241125"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::SetSettings

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkScreenRecorder.cpp, строка 442 · function

```
TFuture<bool> UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::SetSettings(const FSettings & InSettings) const
```

AST · строки 442–473

```
444 Объявляет — TSharedPtr<TPromise<bool>> SetSettingsPromise = MakeShared<TPromise<bool>>();
446 Вызывает OBSClient->Connect() .Next([OBS = OBSClient, SetSettingsPromise, InSettings](const bool bSuccess) { if (!bSuccess) { SetSettingsPromise->SetValue(false); return; } OBS->SetProfileParameters(InSettings.GetParameters()) .Next([OBS, SetSettingsPromise, InSettings](const bool bInSuccess) { if (!bInSuccess) { SetSettingsPromise->SetValue(false); return; } OBS->SetCurrentProgramScene(InSettings.CurrentScene) .Next([SetSettingsPromise](const bool bDidSetCurrentScene) { SetSettingsPromise->SetValue(bDidSetCurrentScene); }); }); })
472 Возвращает SetSettingsPromise->GetFuture()
```

<a id="sym-241126"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::SetSettings::__anon9facdf601602

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkScreenRecorder.cpp, строка 448 · function

```
UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::SetSettings::__anon9facdf601602(const bool bSuccess)
```

Лямбда AST · строки 448–470

```
447 Захват лямбды — [OBS = OBSClient, SetSettingsPromise, InSettings]
449 Если (!bSuccess)
451   Вызывает SetSettingsPromise->SetValue(false)
452   Завершает вызов без значения
455 Вызывает OBS->SetProfileParameters(InSettings.GetParameters()) .Next([OBS, SetSettingsPromise, InSettings](const bool bInSuccess) { if (!bInSuccess) { SetSettingsPromise->SetValue(false); return; } OBS->SetCurrentProgramScene(InSettings.CurrentScene) .Next([SetSettingsPromise](const bool bDidSetCurrentScene) { SetSettingsPromise->SetValue(bDidSetCurrentScene); }); })
```

<a id="sym-241127"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::SetSettings::__anon9facdf601602::__anon9facdf601702

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkScreenRecorder.cpp, строка 457 · function

```
UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::SetSettings::__anon9facdf601602::__anon9facdf601702(const bool bInSuccess)
```

Лямбда AST · строки 457–469

```
456 Захват лямбды — [OBS, SetSettingsPromise, InSettings]
458 Если (!bInSuccess)
460   Вызывает SetSettingsPromise->SetValue(false)
461   Завершает вызов без значения
464 Вызывает OBS->SetCurrentProgramScene(InSettings.CurrentScene) .Next([SetSettingsPromise](const bool bDidSetCurrentScene) { SetSettingsPromise->SetValue(bDidSetCurrentScene); })
```

<a id="sym-241128"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::SetSettings::__anon9facdf601602::__anon9facdf601702::__anon9facdf601802

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkScreenRecorder.cpp, строка 466 · function

```
UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::SetSettings::__anon9facdf601602::__anon9facdf601702::__anon9facdf601802(const bool bDidSetCurrentScene)
```

Лямбда AST · строки 466–468

```
465 Захват лямбды — [SetSettingsPromise]
467 Вызывает SetSettingsPromise->SetValue(bDidSetCurrentScene)
```

<a id="sym-241129"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::SetupScene

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkScreenRecorder.cpp, строка 475 · function

```
TFuture<TValueOrError<FTestRecorder::FScene,void>> UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::SetupScene()
```

AST · строки 475–783

```
479 Если (!ensure(OBSClient->IsConnected()))
481   Возвращает MakeFulfilledPromise<TValueOrError<FTestRecorder::FScene, void>>(MakeError()).GetFuture()
486 Объявляет — auto GetOrCreateSettingsObject = [](OBS::FSceneItem& InSceneItem) -> TSharedPtr<FJsonObject> { if (InSceneItem.Settings.IsValid()) { return InSceneItem.Settings; } TSharedRef<FJsonObject> SettingsObject = MakeShared<FJsonObject>(); InSceneItem.Settings = SettingsObject; return SettingsObject; };
500 Объявляет — const TSharedPtr<FJsonObject> Settings = GetOrCreateSettingsObject(RecorderScene->CaptureItem);
502 Объявляет — const TSharedPtr<SWindow> TopLevelWindow = Private::GetLevelEditorWindow();
503 Объявляет — FString WindowTitle;
504 Если (TopLevelWindow.IsValid())
506   Записывает в WindowTitle значение TopLevelWindow->GetTitle().ToString()
509 Объявляет — const FString ExecutableName = FPlatformProcess::ExecutableName(false);
511 Вызывает Settings->SetStringField( TEXT("window"), FString::Format(TEXT("{0}:{1}:{2}"), FStringFormatOrderedArguments({ WindowTitle, TEXT("UnrealWindow"), ExecutableName })))
523 Объявляет — const TSharedPtr<FJsonObject> Settings = GetOrCreateSettingsObject(RecorderScene->TextItem);
525 Записывает в RecorderScene->TextItem.Settings значение Settings
529 Объявляет — TSharedPtr<TPromise<TValueOrError<FTestRecorder::FScene, void>>> SetupScenePromise = MakeShared<TPromise<TValueOrError<FTestRecorder::FScene, void>>>();
531 Объявляет — TSharedPtr<FTestRecorder::FScene> OutputScene = RecorderScene;
533 Объявляет — auto GetOrCreateScene = [WeakThis = AsWeak(), OBS = OBSClient, SceneName = RecorderScene->Name, OutputScene]() -> TFuture<TValueOrError<OBS::FScene, void>> { TSharedPtr<TPromise<TValueOrError<OBS::FScene, void>>> GetOrCreateScenePromise = MakeShared<TPromise<TValueOrError<OBS::FScene, void>>>(); OBS->GetSceneList() .Next([GetOrCreateScenePromise, SceneName](const TValueOrError<OBS::FGetSceneListResponse, void>& InResponse) -> TValueOrError<TOptional<OBS::FScene>, void> { if (InResponse.HasError()) { GetOrCreateScenePromise->SetValue(MakeError()); return MakeError(); } if (const OBS::FScene* FoundScene = InResponse.GetValue().Scenes.FindByPredicate( [SceneName](const OBS::FScene& InScene) { return InScene.Name == SceneName; })) { return MakeValue(TOptional<OBS::FScene>(*FoundScene)); } // Return unset scene return MakeValue(TOptional<OBS::FScene>()); }) .Next([WeakThis, OBS, GetOrCreateScenePromise, OutputScene](const TValueOrError<TOptional<OBS::FScene>, void>& InScene) { if (InScene.HasError()) { return; } // Scene exists already, make current and continue if (InScene.GetValue().IsSet()) { const OBS::FScene& FoundScene = InScene.GetValue().GetValue(); OutputScene->UniqueId = FoundScene.UniqueId; GetOrCreateScenePromise->SetValue(MakeValue(FoundScene)); return; } // Scene doesn't exist, create it OBS->CreateScene(OutputScene->Name) .Next([GetOrCreateScenePromise, OutputScene](const TValueOrError<OBS::FScene, void>& InCreatedScene) { if (InCreatedScene.HasError()) { GetOrCreateScenePromise->SetValue(MakeError()); return; } OutputScene->UniqueId = InCreatedScene.GetValue().UniqueId; GetOrCreateScenePromise->SetValue(MakeValue(InCreatedScene.GetValue())); }); }); return GetOrCreateScenePromise->GetFuture(); };
591 Объявляет — auto GetOrCreateSceneItems = [OBS = OBSClient, OutputScene](const OBS::FScene& InScene) -> TFuture<TValueOrError<TArray<OBS::FSceneItem>, void>> { TSharedPtr<TPromise<TValueOrError<TArray<OBS::FSceneItem>, void>>> GetOrCreateSceneItemsPromise = MakeShared<TPromise<TValueOrError<TArray<OBS::FSceneItem>, void>>>(); OBS->GetSceneItemList(InScene) .Next([OBS, GetOrCreateSceneItemsPromise, OutputScene](const TValueOrError<TArray<OBS::FSceneItem>, void>& InSceneItemList) { if (InSceneItemList.HasError()) { GetOrCreateSceneItemsPromise->SetValue(MakeError()); return; } TSharedPtr<TArray<OBS::FSceneItem>> ExistingOrCreatedSceneItems = MakeShared<TArray<OBS::FSceneItem>>(OutputScene->GetSceneItems()); for (OBS::FSceneItem& SceneItem : *ExistingOrCreatedSceneItems) { if (const OBS::FSceneItem* FoundItem = InSceneItemList.GetValue().FindByPredicate( [ExpectedItemKind = SceneItem.InputKind, ExpectedItemName = SceneItem.SourceName](const OBS::FSceneItem& InSceneItem) { return InSceneItem.InputKind == ExpectedItemKind && InSceneItem.SourceName == ExpectedItemName; })) { SceneItem.SceneItemId = FoundItem->SceneItemId; SceneItem.SourceUniqueId = FoundItem->SourceUniqueId; } } auto CreateInputs = [OBS, ExistingOrCreatedSceneItems, OutputScene]() -> TFuture<bool> { // Now, create any scene item that has an invalid id TArray<OBS::FCreateInputRequest> CreateInputRequests; CreateInputRequests.Reserve(ExistingOrCreatedSceneItems->Num()); for (OBS::FSceneItem& SceneItem : *ExistingOrCreatedSceneItems) { if (SceneItem.SourceUniqueId.IsEmpty()) { CreateInputRequests.Emplace( OBS::FCreateInputRequest{ *OutputScene, SceneItem.SourceName, SceneItem.InputKind, SceneItem.Settings, true }); } } TSharedPtr<TPromise<bool>> CreateInputsPromise = MakeShared<TPromise<bool>>(); if (CreateInputRequests.IsEmpty()) { // The bool is a response success rather than indicating if inputs were created CreateInputsPromise->SetValue(true); } else { OBS->SendBatch<OBS::FCreateInputRequest, OBS::FCreateInputRequest::FResponse>(CreateInputRequests) .Next([CreateInputsPromise, ExistingOrCreatedSceneItems](const TValueOrError<TMap<int32, OBS::FCreateInputRequest::FResponse>, void>& InCreatedItems) { if (InCreatedItems.HasError()) { CreateInputsPromise->SetValue(false); return; } // Keyed by RequestId for (const TPair<int32, OBS::FSceneItem>& CreatedItemPair : InCreatedItems.GetValue()) { if (OBS::FSceneItem* FoundMatchingExpectedItem = ExistingOrCreatedSceneItems->FindByPredicate( [CreatedItemName = CreatedItemPair.Value.SourceName](const OBS::FSceneItem& InExpectedItem) { return InExpectedItem.SourceName == CreatedItemName; })) { FoundMatchingExpectedItem->SceneItemId = CreatedItemPair.Value.SceneItemId; FoundMatchingExpectedItem->SourceUniqueId = CreatedItemPair.Value.SourceUniqueId; } } CreateInputsPromise->SetValue(true); }); } return CreateInputsPromise->GetFuture(); }; CreateInputs() .Next([GetOrCreateSceneItemsPromise, ExistingOrCreatedSceneItems](const bool bCreatedInputsIfNeeded) { if (!bCreatedInputsIfNeeded) { GetOrCreateSceneItemsPromise->SetValue(MakeError()); return; } GetOrCreateSceneItemsPromise->SetValue(MakeValue(*ExistingOrCreatedSceneItems)); }); }); return GetOrCreateSceneItemsPromise->GetFuture(); };
694 Вызывает GetOrCreateScene() .Next([WeakThis = AsWeak(), OBS = OBSClient, SetupScenePromise, OutputScene, GetOrCreateSceneItems](const TValueOrError<OBS::FScene, void>& InScene) { if (InScene.HasError()) { SetupScenePromise->SetValue(MakeError()); return; } TSharedPtr<TPromise<bool>> ModifiedPromise = MakeShared<TPromise<bool>>(); GetOrCreateSceneItems(InScene.GetValue()) .Next([OBS, OutputScene, SetupScenePromise, ModifiedPromise](const TValueOrError<TArray<OBS::FSceneItem>, void>& InExistingOrCreatedSceneItems) { if (InExistingOrCreatedSceneItems.HasError()) { SetupScenePromise->SetValue(MakeError()); return; } OutputScene->SetSceneItems(InExistingOrCreatedSceneItems.GetValue()); TArray<OBS::FSetInputSettingsRequest> SetInputSettingsRequests; SetInputSettingsRequests.Reserve(OutputScene->GetMutableSceneItems().Num()); for (OBS::FSceneItem* SceneItem : OutputScene->GetMutableSceneItems()) { SetInputSettingsRequests.Emplace(OBS::FSetInputSettingsRequest{ SceneItem->SourceName, SceneItem->SourceUniqueId, SceneItem->Settings }); } OBS->SendBatch<OBS::FSetInputSettingsRequest>(SetInputSettingsRequests) .Next([OutputScene, SetupScenePromise, ModifiedPromise](const bool bSuccessfullySetSettings) { if (!bSuccessfullySetSettings) { ModifiedPromise->SetValue(false); SetupScenePromise->SetValue(MakeError()); return; } ModifiedPromise->SetValue(true); }); }); TSharedPtr<TPromise<bool>> SetTransformPromise = MakeShared<TPromise<bool>>(); ModifiedPromise->GetFuture() .Next([OutputScene, OBS, SetupScenePromise, SetTransformPromise](const bool bSuccessfullyModifiedInputs) { if (!bSuccessfullyModifiedInputs) { SetTransformPromise->SetValue(false); return; } // Finally, set input transforms TArray<OBS::FSetSceneItemTransformRequest> SetSceneItemTransformRequests; SetSceneItemTransformRequests.Reserve(OutputScene->GetMutableSceneItems().Num()); for (OBS::FSceneItem* SceneItem : OutputScene->GetMutableSceneItems()) { SetSceneItemTransformRequests.Emplace(OBS::FSetSceneItemTransformRequest{ *OutputScene, *SceneItem, SceneItem->SceneItemTransform }); } OBS->SendBatch<OBS::FSetSceneItemTransformRequest>(SetSceneItemTransformRequests) .Next([OutputScene, SetupScenePromise, SetTransformPromise](const bool bSuccessfullySetSettings) { if (!bSuccessfullySetSettings) { SetTransformPromise->SetValue(false); SetupScenePromise->SetValue(MakeError()); return; } SetTransformPromise->SetValue(true); }); }); SetTransformPromise->GetFuture() .Next([WeakThis, SetupScenePromise, OutputScene](const bool bSuccessfullyTransformedItems) { if (!bSuccessfullyTransformedItems) { return; } SetupScenePromise->SetValue(MakeValue(*OutputScene)); }); })
782 Возвращает SetupScenePromise->GetFuture()
```

<a id="sym-241130"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::SetupScene::__anon9facdf601902

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkScreenRecorder.cpp, строка 487 · function

```
TSharedPtr<FJsonObject> UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::SetupScene::__anon9facdf601902(OBS::FSceneItem& InSceneItem)
```

Лямбда AST · строки 487–496

```
486 Захват лямбды — []
488 Если (InSceneItem.Settings.IsValid())
490   Возвращает InSceneItem.Settings
493 Объявляет — TSharedRef<FJsonObject> SettingsObject = MakeShared<FJsonObject>();
494 Записывает в InSceneItem.Settings значение SettingsObject
495 Возвращает SettingsObject
```

<a id="sym-241131"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::SetupScene::__anon9facdf601a02

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkScreenRecorder.cpp, строка 534 · function

```
TFuture<TValueOrError<OBS::FScene,void>> UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::SetupScene::__anon9facdf601a02()
```

Лямбда AST · строки 534–589

```
533 Захват лямбды — [WeakThis = AsWeak(), OBS = OBSClient, SceneName = RecorderScene->Name, OutputScene]
535 Объявляет — TSharedPtr<TPromise<TValueOrError<OBS::FScene, void>>> GetOrCreateScenePromise = MakeShared<TPromise<TValueOrError<OBS::FScene, void>>>();
536 Вызывает OBS->GetSceneList() .Next([GetOrCreateScenePromise, SceneName](const TValueOrError<OBS::FGetSceneListResponse, void>& InResponse) -> TValueOrError<TOptional<OBS::FScene>, void> { if (InResponse.HasError()) { GetOrCreateScenePromise->SetValue(MakeError()); return MakeError(); } if (const OBS::FScene* FoundScene = InResponse.GetValue().Scenes.FindByPredicate( [SceneName](const OBS::FScene& InScene) { return InScene.Name == SceneName; })) { return MakeValue(TOptional<OBS::FScene>(*FoundScene)); } // Return unset scene return MakeValue(TOptional<OBS::FScene>()); }) .Next([WeakThis, OBS, GetOrCreateScenePromise, OutputScene](const TValueOrError<TOptional<OBS::FScene>, void>& InScene) { if (InScene.HasError()) { return; } // Scene exists already, make current and continue if (InScene.GetValue().IsSet()) { const OBS::FScene& FoundScene = InScene.GetValue().GetValue(); OutputScene->UniqueId = FoundScene.UniqueId; GetOrCreateScenePromise->SetValue(MakeValue(FoundScene)); return; } // Scene doesn't exist, create it OBS->CreateScene(OutputScene->Name) .Next([GetOrCreateScenePromise, OutputScene](const TValueOrError<OBS::FScene, void>& InCreatedScene) { if (InCreatedScene.HasError()) { GetOrCreateScenePromise->SetValue(MakeError()); return; } OutputScene->UniqueId = InCreatedScene.GetValue().UniqueId; GetOrCreateScenePromise->SetValue(MakeValue(InCreatedScene.GetValue())); }); })
588 Возвращает GetOrCreateScenePromise->GetFuture()
```

<a id="sym-241132"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::SetupScene::__anon9facdf601a02::__anon9facdf601b02

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkScreenRecorder.cpp, строка 538 · function

```
TValueOrError<TOptional<OBS::FScene>,void> UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::SetupScene::__anon9facdf601a02::__anon9facdf601b02(const TValueOrError<OBS::FGetSceneListResponse, void>& InResponse)
```

Лямбда AST · строки 538–556

```
537 Захват лямбды — [GetOrCreateScenePromise, SceneName]
539 Если (InResponse.HasError())
541   Вызывает GetOrCreateScenePromise->SetValue(MakeError())
542   Возвращает MakeError()
545 Если (const OBS::FScene* FoundScene = InResponse.GetValue().Scenes.FindByPredicate( [SceneName](const OBS::FScene& InScene) { return InScene.Name == SceneName; }))
551   Возвращает MakeValue(TOptional<OBS::FScene>(*FoundScene))
555 Возвращает MakeValue(TOptional<OBS::FScene>())
```

<a id="sym-241133"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::SetupScene::__anon9facdf601a02::__anon9facdf601b02::__anon9facdf601c02

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkScreenRecorder.cpp, строка 547 · function

```
UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::SetupScene::__anon9facdf601a02::__anon9facdf601b02::__anon9facdf601c02(const OBS::FScene& InScene)
```

Лямбда AST · строки 547–549

```
546 Захват лямбды — [SceneName]
548 Возвращает InScene.Name == SceneName
```

<a id="sym-241134"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::SetupScene::__anon9facdf601a02::__anon9facdf601d02

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkScreenRecorder.cpp, строка 558 · function

```
UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::SetupScene::__anon9facdf601a02::__anon9facdf601d02(const TValueOrError<TOptional<OBS::FScene>, void>& InScene)
```

Лямбда AST · строки 558–586

```
557 Захват лямбды — [WeakThis, OBS, GetOrCreateScenePromise, OutputScene]
559 Если (InScene.HasError())
561   Завершает вызов без значения
565 Если (InScene.GetValue().IsSet())
567   Объявляет — const OBS::FScene& FoundScene = InScene.GetValue().GetValue();
568   Записывает в OutputScene->UniqueId значение FoundScene.UniqueId
569   Вызывает GetOrCreateScenePromise->SetValue(MakeValue(FoundScene))
570   Завершает вызов без значения
574 Вызывает OBS->CreateScene(OutputScene->Name) .Next([GetOrCreateScenePromise, OutputScene](const TValueOrError<OBS::FScene, void>& InCreatedScene) { if (InCreatedScene.HasError()) { GetOrCreateScenePromise->SetValue(MakeError()); return; } OutputScene->UniqueId = InCreatedScene.GetValue().UniqueId; GetOrCreateScenePromise->SetValue(MakeValue(InCreatedScene.GetValue())); })
```

<a id="sym-241135"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::SetupScene::__anon9facdf601a02::__anon9facdf601d02::__anon9facdf601e02

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkScreenRecorder.cpp, строка 576 · function

```
UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::SetupScene::__anon9facdf601a02::__anon9facdf601d02::__anon9facdf601e02(const TValueOrError<OBS::FScene, void>& InCreatedScene)
```

Лямбда AST · строки 576–585

```
575 Захват лямбды — [GetOrCreateScenePromise, OutputScene]
577 Если (InCreatedScene.HasError())
579   Вызывает GetOrCreateScenePromise->SetValue(MakeError())
580   Завершает вызов без значения
583 Записывает в OutputScene->UniqueId значение InCreatedScene.GetValue().UniqueId
584 Вызывает GetOrCreateScenePromise->SetValue(MakeValue(InCreatedScene.GetValue()))
```

<a id="sym-241136"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::SetupScene::__anon9facdf601f02

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkScreenRecorder.cpp, строка 592 · function

```
TFuture<TValueOrError<TArray<OBS::FSceneItem>,void>> UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::SetupScene::__anon9facdf601f02(const OBS::FScene& InScene)
```

Лямбда AST · строки 592–692

```
591 Захват лямбды — [OBS = OBSClient, OutputScene]
593 Объявляет — TSharedPtr<TPromise<TValueOrError<TArray<OBS::FSceneItem>, void>>> GetOrCreateSceneItemsPromise = MakeShared<TPromise<TValueOrError<TArray<OBS::FSceneItem>, void>>>();
595 Вызывает OBS->GetSceneItemList(InScene) .Next([OBS, GetOrCreateSceneItemsPromise, OutputScene](const TValueOrError<TArray<OBS::FSceneItem>, void>& InSceneItemList) { if (InSceneItemList.HasError()) { GetOrCreateSceneItemsPromise->SetValue(MakeError()); return; } TSharedPtr<TArray<OBS::FSceneItem>> ExistingOrCreatedSceneItems = MakeShared<TArray<OBS::FSceneItem>>(OutputScene->GetSceneItems()); for (OBS::FSceneItem& SceneItem : *ExistingOrCreatedSceneItems) { if (const OBS::FSceneItem* FoundItem = InSceneItemList.GetValue().FindByPredicate( [ExpectedItemKind = SceneItem.InputKind, ExpectedItemName = SceneItem.SourceName](const OBS::FSceneItem& InSceneItem) { return InSceneItem.InputKind == ExpectedItemKind && InSceneItem.SourceName == ExpectedItemName; })) { SceneItem.SceneItemId = FoundItem->SceneItemId; SceneItem.SourceUniqueId = FoundItem->SourceUniqueId; } } auto CreateInputs = [OBS, ExistingOrCreatedSceneItems, OutputScene]() -> TFuture<bool> { // Now, create any scene item that has an invalid id TArray<OBS::FCreateInputRequest> CreateInputRequests; CreateInputRequests.Reserve(ExistingOrCreatedSceneItems->Num()); for (OBS::FSceneItem& SceneItem : *ExistingOrCreatedSceneItems) { if (SceneItem.SourceUniqueId.IsEmpty()) { CreateInputRequests.Emplace( OBS::FCreateInputRequest{ *OutputScene, SceneItem.SourceName, SceneItem.InputKind, SceneItem.Settings, true }); } } TSharedPtr<TPromise<bool>> CreateInputsPromise = MakeShared<TPromise<bool>>(); if (CreateInputRequests.IsEmpty()) { // The bool is a response success rather than indicating if inputs were created CreateInputsPromise->SetValue(true); } else { OBS->SendBatch<OBS::FCreateInputRequest, OBS::FCreateInputRequest::FResponse>(CreateInputRequests) .Next([CreateInputsPromise, ExistingOrCreatedSceneItems](const TValueOrError<TMap<int32, OBS::FCreateInputRequest::FResponse>, void>& InCreatedItems) { if (InCreatedItems.HasError()) { CreateInputsPromise->SetValue(false); return; } // Keyed by RequestId for (const TPair<int32, OBS::FSceneItem>& CreatedItemPair : InCreatedItems.GetValue()) { if (OBS::FSceneItem* FoundMatchingExpectedItem = ExistingOrCreatedSceneItems->FindByPredicate( [CreatedItemName = CreatedItemPair.Value.SourceName](const OBS::FSceneItem& InExpectedItem) { return InExpectedItem.SourceName == CreatedItemName; })) { FoundMatchingExpectedItem->SceneItemId = CreatedItemPair.Value.SceneItemId; FoundMatchingExpectedItem->SourceUniqueId = CreatedItemPair.Value.SourceUniqueId; } } CreateInputsPromise->SetValue(true); }); } return CreateInputsPromise->GetFuture(); }; CreateInputs() .Next([GetOrCreateSceneItemsPromise, ExistingOrCreatedSceneItems](const bool bCreatedInputsIfNeeded) { if (!bCreatedInputsIfNeeded) { GetOrCreateSceneItemsPromise->SetValue(MakeError()); return; } GetOrCreateSceneItemsPromise->SetValue(MakeValue(*ExistingOrCreatedSceneItems)); }); })
691 Возвращает GetOrCreateSceneItemsPromise->GetFuture()
```

<a id="sym-241137"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::SetupScene::__anon9facdf601f02::__anon9facdf602002

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkScreenRecorder.cpp, строка 597 · function

```
UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::SetupScene::__anon9facdf601f02::__anon9facdf602002(const TValueOrError<TArray<OBS::FSceneItem>, void>& InSceneItemList)
```

Лямбда AST · строки 597–689

```
596 Захват лямбды — [OBS, GetOrCreateSceneItemsPromise, OutputScene]
598 Если (InSceneItemList.HasError())
600   Вызывает GetOrCreateSceneItemsPromise->SetValue(MakeError())
601   Завершает вызов без значения
604 Объявляет — TSharedPtr<TArray<OBS::FSceneItem>> ExistingOrCreatedSceneItems = MakeShared<TArray<OBS::FSceneItem>>(OutputScene->GetSceneItems());
606 Перебор — for (OBS::FSceneItem& SceneItem : *ExistingOrCreatedSceneItems)
608   Если (const OBS::FSceneItem* FoundItem = InSceneItemList.GetValue().FindByPredicate( [ExpectedItemKind = SceneItem.InputKind, ExpectedItemName = SceneItem.SourceName](const OBS::FSceneItem& InSceneItem) { return InSceneItem.InputKind == ExpectedItemKind && InSceneItem.SourceName == ExpectedItemName; }))
614     Записывает в SceneItem.SceneItemId значение FoundItem->SceneItemId
615     Записывает в SceneItem.SourceUniqueId значение FoundItem->SourceUniqueId
619 Объявляет — auto CreateInputs = [OBS, ExistingOrCreatedSceneItems, OutputScene]() -> TFuture<bool> { // Now, create any scene item that has an invalid id TArray<OBS::FCreateInputRequest> CreateInputRequests; CreateInputRequests.Reserve(ExistingOrCreatedSceneItems->Num()); for (OBS::FSceneItem& SceneItem : *ExistingOrCreatedSceneItems) { if (SceneItem.SourceUniqueId.IsEmpty()) { CreateInputRequests.Emplace( OBS::FCreateInputRequest{ *OutputScene, SceneItem.SourceName, SceneItem.InputKind, SceneItem.Settings, true }); } } TSharedPtr<TPromise<bool>> CreateInputsPromise = MakeShared<TPromise<bool>>(); if (CreateInputRequests.IsEmpty()) { // The bool is a response success rather than indicating if inputs were created CreateInputsPromise->SetValue(true); } else { OBS->SendBatch<OBS::FCreateInputRequest, OBS::FCreateInputRequest::FResponse>(CreateInputRequests) .Next([CreateInputsPromise, ExistingOrCreatedSceneItems](const TValueOrError<TMap<int32, OBS::FCreateInputRequest::FResponse>, void>& InCreatedItems) { if (InCreatedItems.HasError()) { CreateInputsPromise->SetValue(false); return; } // Keyed by RequestId for (const TPair<int32, OBS::FSceneItem>& CreatedItemPair : InCreatedItems.GetValue()) { if (OBS::FSceneItem* FoundMatchingExpectedItem = ExistingOrCreatedSceneItems->FindByPredicate( [CreatedItemName = CreatedItemPair.Value.SourceName](const OBS::FSceneItem& InExpectedItem) { return InExpectedItem.SourceName == CreatedItemName; })) { FoundMatchingExpectedItem->SceneItemId = CreatedItemPair.Value.SceneItemId; FoundMatchingExpectedItem->SourceUniqueId = CreatedItemPair.Value.SourceUniqueId; } } CreateInputsPromise->SetValue(true); }); } return CreateInputsPromise->GetFuture(); };
678 Вызывает CreateInputs() .Next([GetOrCreateSceneItemsPromise, ExistingOrCreatedSceneItems](const bool bCreatedInputsIfNeeded) { if (!bCreatedInputsIfNeeded) { GetOrCreateSceneItemsPromise->SetValue(MakeError()); return; } GetOrCreateSceneItemsPromise->SetValue(MakeValue(*ExistingOrCreatedSceneItems)); })
```

<a id="sym-241138"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::SetupScene::__anon9facdf601f02::__anon9facdf602002::__anon9facdf602102

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkScreenRecorder.cpp, строка 610 · function

```
UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::SetupScene::__anon9facdf601f02::__anon9facdf602002::__anon9facdf602102(const OBS::FSceneItem& InSceneItem)
```

Лямбда AST · строки 610–612

```
609 Захват лямбды — [ExpectedItemKind = SceneItem.InputKind, ExpectedItemName = SceneItem.SourceName]
611 Возвращает InSceneItem.InputKind == ExpectedItemKind && InSceneItem.SourceName == ExpectedItemName
```

<a id="sym-241139"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::SetupScene::__anon9facdf601f02::__anon9facdf602002::__anon9facdf602202

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkScreenRecorder.cpp, строка 620 · function

```
TFuture<bool> UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::SetupScene::__anon9facdf601f02::__anon9facdf602002::__anon9facdf602202()
```

Лямбда AST · строки 620–676

```
619 Захват лямбды — [OBS, ExistingOrCreatedSceneItems, OutputScene]
622 Объявляет — TArray<OBS::FCreateInputRequest> CreateInputRequests;
623 Вызывает CreateInputRequests.Reserve(ExistingOrCreatedSceneItems->Num())
625 Перебор — for (OBS::FSceneItem& SceneItem : *ExistingOrCreatedSceneItems)
627   Если (SceneItem.SourceUniqueId.IsEmpty())
629     Вызывает CreateInputRequests.Emplace( OBS::FCreateInputRequest{ *OutputScene, SceneItem.SourceName, SceneItem.InputKind, SceneItem.Settings, true })
640 Объявляет — TSharedPtr<TPromise<bool>> CreateInputsPromise = MakeShared<TPromise<bool>>();
641 Если (CreateInputRequests.IsEmpty())
644   Вызывает CreateInputsPromise->SetValue(true)
646 Иначе
648   Вызывает OBS->SendBatch<OBS::FCreateInputRequest, OBS::FCreateInputRequest::FResponse>(CreateInputRequests) .Next([CreateInputsPromise, ExistingOrCreatedSceneItems](const TValueOrError<TMap<int32, OBS::FCreateInputRequest::FResponse>, void>& InCreatedItems) { if (InCreatedItems.HasError()) { CreateInputsPromise->SetValue(false); return; } // Keyed by RequestId for (const TPair<int32, OBS::FSceneItem>& CreatedItemPair : InCreatedItems.GetValue()) { if (OBS::FSceneItem* FoundMatchingExpectedItem = ExistingOrCreatedSceneItems->FindByPredicate( [CreatedItemName = CreatedItemPair.Value.SourceName](const OBS::FSceneItem& InExpectedItem) { return InExpectedItem.SourceName == CreatedItemName; })) { FoundMatchingExpectedItem->SceneItemId = CreatedItemPair.Value.SceneItemId; FoundMatchingExpectedItem->SourceUniqueId = CreatedItemPair.Value.SourceUniqueId; } } CreateInputsPromise->SetValue(true); })
675 Возвращает CreateInputsPromise->GetFuture()
```

<a id="sym-241140"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::SetupScene::__anon9facdf601f02::__anon9facdf602002::__anon9facdf602202::__anon9facdf602302

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkScreenRecorder.cpp, строка 650 · function

```
UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::SetupScene::__anon9facdf601f02::__anon9facdf602002::__anon9facdf602202::__anon9facdf602302(const TValueOrError<TMap<int32, OBS::FCreateInputRequest::FResponse>, void>& InCreatedItems)
```

Лямбда AST · строки 650–672

```
649 Захват лямбды — [CreateInputsPromise, ExistingOrCreatedSceneItems]
651 Если (InCreatedItems.HasError())
653   Вызывает CreateInputsPromise->SetValue(false)
654   Завершает вызов без значения
658 Перебор — for (const TPair<int32, OBS::FSceneItem>& CreatedItemPair : InCreatedItems.GetValue())
660   Если (OBS::FSceneItem* FoundMatchingExpectedItem = ExistingOrCreatedSceneItems->FindByPredicate( [CreatedItemName = CreatedItemPair.Value.SourceName](const OBS::FSceneItem& InExpectedItem) { return InExpectedItem.SourceName == CreatedItemName; }))
666     Записывает в FoundMatchingExpectedItem->SceneItemId значение CreatedItemPair.Value.SceneItemId
667     Записывает в FoundMatchingExpectedItem->SourceUniqueId значение CreatedItemPair.Value.SourceUniqueId
671 Вызывает CreateInputsPromise->SetValue(true)
```

<a id="sym-241141"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::SetupScene::__anon9facdf601f02::__anon9facdf602002::__anon9facdf602202::__anon9facdf602302::__anon9facdf602402

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkScreenRecorder.cpp, строка 662 · function

```
UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::SetupScene::__anon9facdf601f02::__anon9facdf602002::__anon9facdf602202::__anon9facdf602302::__anon9facdf602402(const OBS::FSceneItem& InExpectedItem)
```

Лямбда AST · строки 662–664

```
661 Захват лямбды — [CreatedItemName = CreatedItemPair.Value.SourceName]
663 Возвращает InExpectedItem.SourceName == CreatedItemName
```

<a id="sym-241142"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::SetupScene::__anon9facdf601f02::__anon9facdf602002::__anon9facdf602502

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkScreenRecorder.cpp, строка 680 · function

```
UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::SetupScene::__anon9facdf601f02::__anon9facdf602002::__anon9facdf602502(const bool bCreatedInputsIfNeeded)
```

Лямбда AST · строки 680–688

```
679 Захват лямбды — [GetOrCreateSceneItemsPromise, ExistingOrCreatedSceneItems]
681 Если (!bCreatedInputsIfNeeded)
683   Вызывает GetOrCreateSceneItemsPromise->SetValue(MakeError())
684   Завершает вызов без значения
687 Вызывает GetOrCreateSceneItemsPromise->SetValue(MakeValue(*ExistingOrCreatedSceneItems))
```

<a id="sym-241143"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::SetupScene::__anon9facdf602602

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkScreenRecorder.cpp, строка 696 · function

```
UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::SetupScene::__anon9facdf602602(const TValueOrError<OBS::FScene, void>& InScene)
```

Лямбда AST · строки 696–780

```
695 Захват лямбды — [WeakThis = AsWeak(), OBS = OBSClient, SetupScenePromise, OutputScene, GetOrCreateSceneItems]
697 Если (InScene.HasError())
699   Вызывает SetupScenePromise->SetValue(MakeError())
700   Завершает вызов без значения
703 Объявляет — TSharedPtr<TPromise<bool>> ModifiedPromise = MakeShared<TPromise<bool>>();
704 Вызывает GetOrCreateSceneItems(InScene.GetValue()) .Next([OBS, OutputScene, SetupScenePromise, ModifiedPromise](const TValueOrError<TArray<OBS::FSceneItem>, void>& InExistingOrCreatedSceneItems) { if (InExistingOrCreatedSceneItems.HasError()) { SetupScenePromise->SetValue(MakeError()); return; } OutputScene->SetSceneItems(InExistingOrCreatedSceneItems.GetValue()); TArray<OBS::FSetInputSettingsRequest> SetInputSettingsRequests; SetInputSettingsRequests.Reserve(OutputScene->GetMutableSceneItems().Num()); for (OBS::FSceneItem* SceneItem : OutputScene->GetMutableSceneItems()) { SetInputSettingsRequests.Emplace(OBS::FSetInputSettingsRequest{ SceneItem->SourceName, SceneItem->SourceUniqueId, SceneItem->Settings }); } OBS->SendBatch<OBS::FSetInputSettingsRequest>(SetInputSettingsRequests) .Next([OutputScene, SetupScenePromise, ModifiedPromise](const bool bSuccessfullySetSettings) { if (!bSuccessfullySetSettings) { ModifiedPromise->SetValue(false); SetupScenePromise->SetValue(MakeError()); return; } ModifiedPromise->SetValue(true); }); })
737 Объявляет — TSharedPtr<TPromise<bool>> SetTransformPromise = MakeShared<TPromise<bool>>();
738 Вызывает ModifiedPromise->GetFuture() .Next([OutputScene, OBS, SetupScenePromise, SetTransformPromise](const bool bSuccessfullyModifiedInputs) { if (!bSuccessfullyModifiedInputs) { SetTransformPromise->SetValue(false); return; } // Finally, set input transforms TArray<OBS::FSetSceneItemTransformRequest> SetSceneItemTransformRequests; SetSceneItemTransformRequests.Reserve(OutputScene->GetMutableSceneItems().Num()); for (OBS::FSceneItem* SceneItem : OutputScene->GetMutableSceneItems()) { SetSceneItemTransformRequests.Emplace(OBS::FSetSceneItemTransformRequest{ *OutputScene, *SceneItem, SceneItem->SceneItemTransform }); } OBS->SendBatch<OBS::FSetSceneItemTransformRequest>(SetSceneItemTransformRequests) .Next([OutputScene, SetupScenePromise, SetTransformPromise](const bool bSuccessfullySetSettings) { if (!bSuccessfullySetSettings) { SetTransformPromise->SetValue(false); SetupScenePromise->SetValue(MakeError()); return; } SetTransformPromise->SetValue(true); }); })
770 Вызывает SetTransformPromise->GetFuture() .Next([WeakThis, SetupScenePromise, OutputScene](const bool bSuccessfullyTransformedItems) { if (!bSuccessfullyTransformedItems) { return; } SetupScenePromise->SetValue(MakeValue(*OutputScene)); })
```

<a id="sym-241144"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::SetupScene::__anon9facdf602602::__anon9facdf602702

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkScreenRecorder.cpp, строка 706 · function

```
UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::SetupScene::__anon9facdf602602::__anon9facdf602702(const TValueOrError<TArray<OBS::FSceneItem>, void>& InExistingOrCreatedSceneItems)
```

Лямбда AST · строки 706–735

```
705 Захват лямбды — [OBS, OutputScene, SetupScenePromise, ModifiedPromise]
707 Если (InExistingOrCreatedSceneItems.HasError())
709   Вызывает SetupScenePromise->SetValue(MakeError())
710   Завершает вызов без значения
713 Вызывает OutputScene->SetSceneItems(InExistingOrCreatedSceneItems.GetValue())
715 Объявляет — TArray<OBS::FSetInputSettingsRequest> SetInputSettingsRequests;
716 Вызывает SetInputSettingsRequests.Reserve(OutputScene->GetMutableSceneItems().Num())
718 Перебор — for (OBS::FSceneItem* SceneItem : OutputScene->GetMutableSceneItems())
720   Вызывает SetInputSettingsRequests.Emplace(OBS::FSetInputSettingsRequest{ SceneItem->SourceName, SceneItem->SourceUniqueId, SceneItem->Settings })
723 Вызывает OBS->SendBatch<OBS::FSetInputSettingsRequest>(SetInputSettingsRequests) .Next([OutputScene, SetupScenePromise, ModifiedPromise](const bool bSuccessfullySetSettings) { if (!bSuccessfullySetSettings) { ModifiedPromise->SetValue(false); SetupScenePromise->SetValue(MakeError()); return; } ModifiedPromise->SetValue(true); })
```

<a id="sym-241145"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::SetupScene::__anon9facdf602602::__anon9facdf602702::__anon9facdf602802

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkScreenRecorder.cpp, строка 725 · function

```
UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::SetupScene::__anon9facdf602602::__anon9facdf602702::__anon9facdf602802(const bool bSuccessfullySetSettings)
```

Лямбда AST · строки 725–734

```
724 Захват лямбды — [OutputScene, SetupScenePromise, ModifiedPromise]
726 Если (!bSuccessfullySetSettings)
728   Вызывает ModifiedPromise->SetValue(false)
729   Вызывает SetupScenePromise->SetValue(MakeError())
730   Завершает вызов без значения
733 Вызывает ModifiedPromise->SetValue(true)
```

<a id="sym-241146"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::SetupScene::__anon9facdf602602::__anon9facdf602902

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkScreenRecorder.cpp, строка 740 · function

```
UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::SetupScene::__anon9facdf602602::__anon9facdf602902(const bool bSuccessfullyModifiedInputs)
```

Лямбда AST · строки 740–768

```
739 Захват лямбды — [OutputScene, OBS, SetupScenePromise, SetTransformPromise]
741 Если (!bSuccessfullyModifiedInputs)
743   Вызывает SetTransformPromise->SetValue(false)
744   Завершает вызов без значения
748 Объявляет — TArray<OBS::FSetSceneItemTransformRequest> SetSceneItemTransformRequests;
749 Вызывает SetSceneItemTransformRequests.Reserve(OutputScene->GetMutableSceneItems().Num())
751 Перебор — for (OBS::FSceneItem* SceneItem : OutputScene->GetMutableSceneItems())
753   Вызывает SetSceneItemTransformRequests.Emplace(OBS::FSetSceneItemTransformRequest{ *OutputScene, *SceneItem, SceneItem->SceneItemTransform })
756 Вызывает OBS->SendBatch<OBS::FSetSceneItemTransformRequest>(SetSceneItemTransformRequests) .Next([OutputScene, SetupScenePromise, SetTransformPromise](const bool bSuccessfullySetSettings) { if (!bSuccessfullySetSettings) { SetTransformPromise->SetValue(false); SetupScenePromise->SetValue(MakeError()); return; } SetTransformPromise->SetValue(true); })
```

<a id="sym-241147"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::SetupScene::__anon9facdf602602::__anon9facdf602902::__anon9facdf602a02

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkScreenRecorder.cpp, строка 758 · function

```
UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::SetupScene::__anon9facdf602602::__anon9facdf602902::__anon9facdf602a02(const bool bSuccessfullySetSettings)
```

Лямбда AST · строки 758–767

```
757 Захват лямбды — [OutputScene, SetupScenePromise, SetTransformPromise]
759 Если (!bSuccessfullySetSettings)
761   Вызывает SetTransformPromise->SetValue(false)
762   Вызывает SetupScenePromise->SetValue(MakeError())
763   Завершает вызов без значения
766 Вызывает SetTransformPromise->SetValue(true)
```

<a id="sym-241148"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::SetupScene::__anon9facdf602602::__anon9facdf602b02

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkScreenRecorder.cpp, строка 772 · function

```
UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::SetupScene::__anon9facdf602602::__anon9facdf602b02(const bool bSuccessfullyTransformedItems)
```

Лямбда AST · строки 772–779

```
771 Захват лямбды — [WeakThis, SetupScenePromise, OutputScene]
773 Если (!bSuccessfullyTransformedItems)
775   Завершает вызов без значения
778 Вызывает SetupScenePromise->SetValue(MakeValue(*OutputScene))
```

<a id="sym-241149"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::SetState

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkScreenRecorder.cpp, строка 785 · function

```
void UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::SetState(const ERecorderState InNewState)
```

Передаёт управление RecorderState.store с аргументами InNewState. Сам вызов записан как отдельная инструкция.

AST · строки 785–788

```
787 Вызывает RecorderState.store(InNewState)
```

<a id="sym-241150"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::FSettings::FSettings

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkScreenRecorder.cpp, строка 790 · function

```
UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::FSettings::FSettings()
```

Границы Ctags · строки 790–794

```
792 Записывает в BaseCaptureSizeX.Value значение OutputCaptureSizeX.Value = FString::FromInt(FSettings::GetDefaultOutputSizeX())
793 Записывает в BaseCaptureSizeY.Value значение OutputCaptureSizeY.Value = FString::FromInt(FSettings::GetDefaultOutputSizeY())
```

<a id="sym-241151"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::FSettings::GetParameters

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkScreenRecorder.cpp, строка 796 · function

```
TArray<OBS::FParameter> UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::FSettings::GetParameters() const
```

Границы Ctags · строки 796–807

```
798 Возвращает { OutputFilenameFormatting, AdvancedOutputFilePath, AdvancedRecordingFormat2, BaseCaptureSizeX, BaseCaptureSizeY, OutputCaptureSizeX, OutputCaptureSizeY }
```

<a id="sym-241152"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::FSettings::SetParameters

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkScreenRecorder.cpp, строка 809 · function

```
void UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::FSettings::SetParameters(const TArray<OBS::FParameter> & InSourceParameters)
```

Границы Ctags · строки 809–827

```
811 Объявляет — TArray<OBS::FParameter*> DestinationParameters = GetMutableParameters();
813 Вызывает Algo::ForEach(InSourceParameters, [this, &DestinationParameters](const OBS::FParameter& InSourceParameter) { if (OBS::FParameter* const* FoundDestination = DestinationParameters.FindByPredicate( [&InSourceParameter](const OBS::FParameter* InDestinationParameter) { return InDestinationParameter && (*InDestinationParameter == InSourceParameter); })) { if (*FoundDestination) { (*FoundDestination)->Value = InSourceParameter.Value; } } })
```

<a id="sym-241153"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::FSettings::SetParameters::__anon9facdf602c02

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkScreenRecorder.cpp, строка 814 · function

```
UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::FSettings::SetParameters::__anon9facdf602c02(const OBS::FParameter& InSourceParameter)
```

Лямбда AST · строки 814–826

```
813 Захват лямбды — [this, &DestinationParameters]
815 Если (OBS::FParameter* const* FoundDestination = DestinationParameters.FindByPredicate( [&InSourceParameter](const OBS::FParameter* InDestinationParameter) { return InDestinationParameter && (*InDestinationParameter == InSourceParameter); }))
821   Если (*FoundDestination)
823     Записывает в (*FoundDestination)->Value значение InSourceParameter.Value
```

<a id="sym-241154"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::FSettings::SetParameters::__anon9facdf602c02::__anon9facdf602d02

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkScreenRecorder.cpp, строка 817 · function

```
UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::FSettings::SetParameters::__anon9facdf602c02::__anon9facdf602d02(const OBS::FParameter* InDestinationParameter)
```

Лямбда AST · строки 817–819

```
816 Захват лямбды — [&InSourceParameter]
818 Возвращает InDestinationParameter && (*InDestinationParameter == InSourceParameter)
```

<a id="sym-241155"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::FSettings::GetDefaultOutputSizeX

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkScreenRecorder.cpp, строка 829 · function

```
int32 UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::FSettings::GetDefaultOutputSizeX()
```

Границы Ctags · строки 829–833

```
831 Объявляет — constexpr int32 DefaultWidth = 1920;
832 Возвращает DefaultWidth
```

<a id="sym-241156"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::FSettings::GetDefaultOutputSizeY

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkScreenRecorder.cpp, строка 835 · function

```
int32 UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::FSettings::GetDefaultOutputSizeY()
```

Границы Ctags · строки 835–839

```
837 Объявляет — constexpr int32 DefaultHeight = 1080;
838 Возвращает DefaultHeight
```

<a id="sym-241157"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::FScene::FScene

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkScreenRecorder.cpp, строка 841 · function

```
UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::FScene::FScene()
```

Границы Ctags · строки 841–909

```
843 Объявляет — constexpr const TCHAR* SceneName = TEXT("UETestScene");
844 Записывает в Name значение SceneName
848 Объявляет — constexpr const TCHAR* CaptureItemKind = TEXT("window_capture");
849 Объявляет — constexpr const TCHAR* CaptureItemName = TEXT("UETestWindowCaptureInput");
851 Записывает в CaptureItem.InputKind значение CaptureItemKind
852 Записывает в CaptureItem.SourceName значение CaptureItemName
853 Записывает в CaptureItem.SceneItemIndex значение 0
855 Объявляет — const TSharedPtr<FJsonObject> Settings = MakeShared<FJsonObject>();
856 Записывает в CaptureItem.Settings значение Settings
858 Вызывает Settings->SetBoolField(TEXT("capture_audio"), false)
859 Вызывает Settings->SetBoolField(TEXT("compatibility"), false)
860 Вызывает Settings->SetNumberField(TEXT("method"), 2)
861 Вызывает Settings->SetNumberField(TEXT("priority"), 2)
863 Объявляет — OBS::FSceneItem::FSceneItemTransform Transform;
864 Записывает в Transform.Alignment значение OBS::FSceneItem::FSceneItemTransform::EAlignment::TopLeft
865 Записывает в Transform.BoundsType значение OBS::FSceneItem::FSceneItemTransform::EBoundsType::ScaleToOuterBounds
866 Записывает в Transform.BoundsAlignment значение OBS::FSceneItem::FSceneItemTransform::EAlignment::TopLeft
867 Записывает в Transform.BoundsWidth значение FSettings::GetDefaultOutputSizeX()
868 Записывает в Transform.BoundsHeight значение FSettings::GetDefaultOutputSizeY()
870 Записывает в CaptureItem.SceneItemTransform значение Transform
875 Объявляет — constexpr const TCHAR* TextItemKind = TEXT("text_gdiplus_v3");
876 Объявляет — constexpr const TCHAR* TextItemName = TEXT("UETestOverlayTextItem");
878 Записывает в TextItem.InputKind значение TextItemKind
879 Записывает в TextItem.SourceName значение TextItemName
880 Записывает в TextItem.SourceType значение TEXT("OBS_SOURCE_TYPE_INPUT")
881 Записывает в TextItem.SceneItemIndex значение 1
883 Объявляет — const TSharedPtr<FJsonObject> Settings = MakeShared<FJsonObject>();
884 Записывает в TextItem.Settings значение Settings
886 Вызывает Settings->SetBoolField(TEXT("outline"), true)
887 Вызывает Settings->SetNumberField(TEXT("outline_color"), 0xFF000000)
888 Вызывает Settings->SetNumberField(TEXT("outline_size"), 16)
889 Вызывает Settings->SetStringField(TEXT("text"), TEXT(""))
890 Вызывает Settings->SetStringField(TEXT("valign"), TEXT("center"))
892 Объявляет — TSharedPtr<FJsonObject> FontSettings = MakeShared<FJsonObject>();
893 Вызывает Settings->SetObjectField(TEXT("font"), FontSettings)
895 Вызывает FontSettings->SetStringField(TEXT("face"), TEXT("Calibri"))
896 Вызывает FontSettings->SetNumberField(TEXT("size"), 72)
898 Объявляет — OBS::FSceneItem::FSceneItemTransform Transform;
899 Записывает в Transform.Alignment значение OBS::FSceneItem::FSceneItemTransform::EAlignment::BottomLeft
900 Записывает в Transform.BoundsAlignment значение OBS::FSceneItem::FSceneItemTransform::EAlignment::Center
902 Объявляет — constexpr float Padding = 8.0f;
903 Записывает в Transform.Position значение { Padding, static_cast<double>(FSettings::GetDefaultOutputSizeY()) - Padding }
904 Записывает в Transform.BoundsType значение OBS::FSceneItem::FSceneItemTransform::EBoundsType::None
905 Записывает в Transform.BoundsAlignment значение OBS::FSceneItem::FSceneItemTransform::EAlignment::Center
907 Записывает в TextItem.SceneItemTransform значение Transform
```

<a id="sym-241158"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::FScene::GetSceneItems

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkScreenRecorder.cpp, строка 911 · function

```
TArray<OBS::FSceneItem> UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::FScene::GetSceneItems() const
```

Границы Ctags · строки 911–917

```
913 Возвращает { CaptureItem, TextItem }
```

<a id="sym-241159"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::FScene::SetSceneItems

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkScreenRecorder.cpp, строка 919 · function

```
void UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::FScene::SetSceneItems(const TArray<OBS::FSceneItem> & InSourceItems)
```

Границы Ctags · строки 919–936

```
921 Объявляет — TArray<OBS::FSceneItem*> DestinationItems = GetMutableSceneItems();
922 Вызывает Algo::ForEach(InSourceItems, [this, &DestinationItems](const OBS::FSceneItem& InSourceItem) { if (OBS::FSceneItem** FoundDestination = DestinationItems.FindByPredicate( [&InSourceItem](const OBS::FSceneItem* InDestinationItem) { return InDestinationItem && (*InDestinationItem == InSourceItem); })) { if (*FoundDestination) { *(*FoundDestination) = InSourceItem; } } })
```

<a id="sym-241160"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::FScene::SetSceneItems::__anon9facdf602e02

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkScreenRecorder.cpp, строка 923 · function

```
UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::FScene::SetSceneItems::__anon9facdf602e02(const OBS::FSceneItem& InSourceItem)
```

Лямбда AST · строки 923–935

```
922 Захват лямбды — [this, &DestinationItems]
924 Если (OBS::FSceneItem** FoundDestination = DestinationItems.FindByPredicate( [&InSourceItem](const OBS::FSceneItem* InDestinationItem) { return InDestinationItem && (*InDestinationItem == InSourceItem); }))
930   Если (*FoundDestination)
932     Записывает в *(*FoundDestination) значение InSourceItem
```

<a id="sym-241161"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::FScene::SetSceneItems::__anon9facdf602e02::__anon9facdf602f02

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkScreenRecorder.cpp, строка 926 · function

```
UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::FScene::SetSceneItems::__anon9facdf602e02::__anon9facdf602f02(const OBS::FSceneItem* InDestinationItem)
```

Лямбда AST · строки 926–928

```
925 Захват лямбды — [&InSourceItem]
927 Возвращает InDestinationItem && (*InDestinationItem == InSourceItem)
```

<a id="sym-241162"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FTestWorld::Initialize

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkTestUtilities.cpp, строка 22 · function

```
void UE::Editor::InteractiveToolsFramework::Tests::FTestWorld::Initialize(const TSharedRef<FEditorProvider> & InEditorProvider)
```

AST · строки 22–25

```
24 Вызывает InitializeWithMap(FString(), InEditorProvider)
```

<a id="sym-241163"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FTestWorld::InitializeWithMap

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkTestUtilities.cpp, строка 27 · function

```
void UE::Editor::InteractiveToolsFramework::Tests::FTestWorld::InitializeWithMap(const FString & InMapName,const TSharedRef<FEditorProvider> & InEditorProvider)
```

AST · строки 27–40

```
29 Записывает в EditorProvider значение InEditorProvider
31 Записывает в World значение InMapName.IsEmpty() ? FAutomationEditorCommonUtils::CreateNewMap() : UEditorLoadingAndSavingUtils::LoadMap(InMapName)
35 Вызывает ensureAlways(World.IsValid())
37 Записывает в ActorSelectionSet значение InEditorProvider->GetActorSelectionSet()
39 Вызывает ensureAlways(EditorProvider->GetEditorViewportClient() && EditorProvider->GetEditorViewportClient()->GetWorld() == World.Get())
```

<a id="sym-241164"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FTestWorld::EmptyWorld

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkTestUtilities.cpp, строка 42 · function

```
void UE::Editor::InteractiveToolsFramework::Tests::FTestWorld::EmptyWorld()
```

AST · строки 42–60

```
44 Если (!World.IsValid())
46   Завершает вызов без значения
49 Перебор — for (const TPair<FName, TWeakObjectPtr<AActor>>& NamedActor : Actors)
51   Если (!NamedActor.Value.IsValid())
53     Переходит к следующей итерации — continue;
56   Вызывает World->DestroyActor(NamedActor.Value.Get())
59 Вызывает CollectGarbage(EObjectFlags::RF_NoFlags)
```

<a id="sym-241165"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FTestWorld::Reset

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkTestUtilities.cpp, строка 62 · function

```
void UE::Editor::InteractiveToolsFramework::Tests::FTestWorld::Reset()
```

AST · строки 62–68

```
64 Вызывает Actors.Reset()
65 Вызывает CapturedActorStates.Reset()
66 Записывает в World значение nullptr
67 Записывает в ActorSelectionSet значение nullptr
```

<a id="sym-241166"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FTestWorld::CaptureState

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkTestUtilities.cpp, строка 70 · function

```
void UE::Editor::InteractiveToolsFramework::Tests::FTestWorld::CaptureState()
```

AST · строки 70–97

```
72 Записывает в CapturedTransactionId значение GEditor->BeginTransaction(FText::FromString(TEXT("TransientTestState")))
74 Вызывает CapturedActorStates.Reserve(Actors.Num())
75 Перебор — for (const TPair<FName, TWeakObjectPtr<AActor>>& NamedActor : Actors)
77   Если (!NamedActor.Value.IsValid())
79     Переходит к следующей итерации — continue;
82   Вызывает CapturedActorStates.Emplace(NamedActor.Key, NamedActor.Value->GetTransform())
86 Если (!ensure(GEditor->GetActiveViewport()))
88   Завершает вызов без значения
91 Если (FEditorViewportClient* ViewportClient = static_cast<FEditorViewportClient*>(GEditor->GetActiveViewport()->GetClient()))
93   Объявляет — FViewportCameraTransform& ViewTransform = ViewportClient->GetViewTransform();
94   Записывает в CapturedViewLocation значение ViewTransform.GetLocation()
95   Записывает в CapturedViewRotation значение ViewTransform.GetRotation()
```

<a id="sym-241167"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FTestWorld::RestoreState

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkTestUtilities.cpp, строка 99 · function

```
void UE::Editor::InteractiveToolsFramework::Tests::FTestWorld::RestoreState()
```

AST · строки 99–121

```
101 Если (CapturedTransactionId != INDEX_NONE)
103   Вызывает GEditor->CancelTransaction(CapturedTransactionId)
104   Записывает в CapturedTransactionId значение INDEX_NONE
107 Перебор — for (const TPair<FName, TWeakObjectPtr<AActor>>& NamedActor : Actors)
109   Если (!NamedActor.Value.IsValid())
111     Переходит к следующей итерации — continue;
114   Если (const FTransform* StoredTransform = CapturedActorStates.Find(NamedActor.Key))
116     Вызывает NamedActor.Value->SetActorTransform(*StoredTransform)
120 Вызывает SetViewportCamera(CapturedViewLocation, CapturedViewRotation)
```

<a id="sym-241168"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FTestWorld::SetViewportCamera

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkTestUtilities.cpp, строка 123 · function

```
void UE::Editor::InteractiveToolsFramework::Tests::FTestWorld::SetViewportCamera(const FVector & InLocation,const FRotator & InRotation)
```

AST · строки 123–136

```
125 Если (!ensure(GEditor->GetActiveViewport()))
127   Завершает вызов без значения
130 Если (FEditorViewportClient* ViewportClient = static_cast<FEditorViewportClient*>(GEditor->GetActiveViewport()->GetClient()))
132   Объявляет — FViewportCameraTransform& ViewTransform = ViewportClient->GetViewTransform();
133   Вызывает ViewTransform.SetLocation(InLocation)
134   Вызывает ViewTransform.SetRotation(InRotation)
```

<a id="sym-241169"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FTestWorld::SpawnCube

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkTestUtilities.cpp, строка 138 · function

```
AStaticMeshActor * UE::Editor::InteractiveToolsFramework::Tests::FTestWorld::SpawnCube(const FName InName,const FTransform & InTransform)
```

AST · строки 138–149

```
140 Объявляет — AStaticMeshActor* CubeActor = SpawnActor<AStaticMeshActor>(InName, InTransform);
141 Если (CubeActor)
143   Объявляет — constexpr const TCHAR* CubeMeshPath = TEXT("/Engine/BasicShapes/Cube.Cube");
144   Объявляет — UStaticMesh* CubeMesh = LoadObject<UStaticMesh>(nullptr, CubeMeshPath);
145   Вызывает CubeActor->GetStaticMeshComponent()->SetStaticMesh(CubeMesh)
148 Возвращает CubeActor
```

<a id="sym-241170"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FTestWorld::GetWorld

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkTestUtilities.cpp, строка 151 · function

```
UWorld * UE::Editor::InteractiveToolsFramework::Tests::FTestWorld::GetWorld() const
```

Возвращает результат World.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 151–154

```
153 Возвращает World.Get()
```

<a id="sym-241171"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FTestWorld::SelectActor

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkTestUtilities.cpp, строка 156 · function

```
void UE::Editor::InteractiveToolsFramework::Tests::FTestWorld::SelectActor(const AActor * InActor) const
```

AST · строки 156–164

```
158 Если (ActorSelectionSet && InActor)
160   Объявляет — const FTypedElementHandle ActorElementHandle = UEngineElementsLibrary::AcquireEditorActorElementHandle(InActor);
161   Вызывает ActorSelectionSet->SelectElement(ActorElementHandle, { })
162   Вызывает ActorSelectionSet->NotifyPendingChanges()
```

<a id="sym-241172"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FTestWorld::DeselectActor

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkTestUtilities.cpp, строка 166 · function

```
void UE::Editor::InteractiveToolsFramework::Tests::FTestWorld::DeselectActor(const AActor * InActor) const
```

AST · строки 166–174

```
168 Если (ActorSelectionSet && InActor)
170   Объявляет — const FTypedElementHandle ActorElementHandle = UEngineElementsLibrary::AcquireEditorActorElementHandle(InActor);
171   Вызывает ActorSelectionSet->DeselectElement(ActorElementHandle, { })
172   Вызывает ActorSelectionSet->NotifyPendingChanges()
```

<a id="sym-241173"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FTestWorld::ClearSelection

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkTestUtilities.cpp, строка 176 · function

```
void UE::Editor::InteractiveToolsFramework::Tests::FTestWorld::ClearSelection() const
```

AST · строки 176–183

```
178 Если (ActorSelectionSet)
180   Вызывает ActorSelectionSet->ClearSelection({ })
181   Вызывает ActorSelectionSet->NotifyPendingChanges()
```

<a id="sym-241174"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FTestWorld::IsValid

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkTestUtilities.cpp, строка 185 · function

```
bool UE::Editor::InteractiveToolsFramework::Tests::FTestWorld::IsValid() const
```

Возвращает результат World.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 185–189

```
188 Возвращает World.IsValid()
```

<a id="sym-241175"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FLocator::FLocator

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkTestUtilities.cpp, строка 191 · prototype

```
UE::Editor::InteractiveToolsFramework::Tests::FLocator::FLocator()
```

Явное объявление · строки 191–191

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-241176"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FLocator::FLocator

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkTestUtilities.cpp, строка 193 · function

```
UE::Editor::InteractiveToolsFramework::Tests::FLocator::FLocator(const TSharedRef<IElementLocator> & InElementLocator)
```

AST · строки 193–197

```
194 Инициализирует — : bUseElementLocator(true) , ElementLocator(InElementLocator)
196 Пустое тело функции.
```

<a id="sym-241177"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FLocator::GetEstimatedTime

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkTestUtilities.cpp, строка 199 · function

```
float UE::Editor::InteractiveToolsFramework::Tests::FLocator::GetEstimatedTime() const
```

AST · строки 199–204

```
202 Объявляет — constexpr float FramesPerSecond = 30.0f;
203 Возвращает Steps * (1.0f / FramesPerSecond)
```

<a id="sym-241178"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FLocator::Empty

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkTestUtilities.cpp, строка 206 · function

```
FLocator UE::Editor::InteractiveToolsFramework::Tests::FLocator::Empty()
```

AST · строки 206–210

```
208 Объявляет — static FLocator EmptyLocator;
209 Возвращает EmptyLocator
```

<a id="sym-241179"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FLocator::FromWorldPositionInViewport

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkTestUtilities.cpp, строка 212 · function

```
FLocator UE::Editor::InteractiveToolsFramework::Tests::FLocator::FromWorldPositionInViewport(const TSharedRef<IElementLocator> & InViewportLocator,const FSceneView * InSceneView,const FVector & InWorldPosition)
```

AST · строки 212–225

```
214 Объявляет — FLocator Locator(InViewportLocator);
216 Если (InSceneView)
218   Объявляет — FVector2D Position2D = FVector2D::ZeroVector;
219   Вызывает InSceneView->WorldToPixel(InWorldPosition, Position2D)
221   Записывает в Locator.Offset значение FIntPoint(Position2D.X, Position2D.Y)
224 Возвращает Locator
```

<a id="sym-241180"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FLocator::FromOffsetFunction

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkTestUtilities.cpp, строка 227 · function

```
FLocator UE::Editor::InteractiveToolsFramework::Tests::FLocator::FromOffsetFunction(const FOffsetFunction & InOffsetFunction,const int32 InSteps)
```

AST · строки 227–234

```
229 Объявляет — FLocator Locator;
230 Записывает в Locator.Steps значение InSteps
231 Записывает в Locator.OffsetFunction значение InOffsetFunction
233 Возвращает Locator
```

<a id="sym-241181"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FLocator::FromOffset

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkTestUtilities.cpp, строка 236 · function

```
FLocator UE::Editor::InteractiveToolsFramework::Tests::FLocator::FromOffset(const TSharedRef<IElementLocator> & InElementLocator,const FIntPoint & InOffset,int32 InSteps)
```

AST · строки 236–243

```
238 Объявляет — FLocator Locator(InElementLocator);
239 Записывает в Locator.Steps значение InSteps
240 Записывает в Locator.Offset значение InOffset
242 Возвращает Locator
```

<a id="sym-241182"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FLocator::FromOffset

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkTestUtilities.cpp, строка 245 · function

```
FLocator UE::Editor::InteractiveToolsFramework::Tests::FLocator::FromOffset(const FIntPoint & InOffset,int32 InSteps)
```

AST · строки 245–252

```
247 Объявляет — FLocator Locator;
248 Записывает в Locator.Steps значение InSteps
249 Записывает в Locator.Offset значение InOffset
251 Возвращает Locator
```

<a id="sym-241183"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FLocator::AppendToActions

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkTestUtilities.cpp, строка 254 · function

```
void UE::Editor::InteractiveToolsFramework::Tests::FLocator::AppendToActions(IAsyncActionSequence & InActions) const
```

AST · строки 254–306

```
256 Объявляет — const int32 OffsetX = Offset.Get(0).X;
257 Объявляет — const int32 OffsetY = Offset.Get(0).Y;
259 Если (bUseElementLocator)
261   Вызывает InActions.MoveToElement(ElementLocator.ToSharedRef())
262   Если (Offset.IsSet())
265     Вызывает InActions.MoveByOffset(OffsetX, OffsetY)
268 Иначе
268   Если (Offset.IsSet())
270     Если (Steps > 0)
272       Объявляет — FVector2D Direction = FVector2D(Offset.GetValue());
273       Объявляет — const float Distance = Direction.Length();
274       Вызывает Direction.Normalize()
276       Объявляет — const float StepDistance = Distance / FMath::Max(1, Steps);
278       Цикл — for (int32 StepIdx = 0; StepIdx < Steps; ++StepIdx)
280         Объявляет — const FVector2D Delta = Direction * StepDistance;
281         Вызывает InActions.MoveByOffset(Delta.X, Delta.Y)
284     Иначе
286       Вызывает InActions.MoveByOffset(OffsetX, OffsetY)
289   Иначе
289     Если (OffsetFunction.IsSet())
292       Объявляет — FVector2D Last = OffsetFunction(0.0f);
293       Вызывает InActions.MoveByOffset(Last.X, Last.Y)
295       Объявляет — const int32 NumSteps = FMath::Max(1, Steps - 1);
296       Цикл — for (int32 StepIdx = 1; StepIdx < Steps; ++StepIdx)
299         Объявляет — const float Alpha = Steps > 1 ? static_cast<float>(StepIdx) / NumSteps : 1.0f;
300         Объявляет — const FVector2D Next = OffsetFunction(Alpha);
301         Объявляет — const FVector2D Delta = Next - Last;
302         Вызывает InActions.MoveByOffset(Delta.X, Delta.Y)
303         Записывает в Last значение Next
```

<a id="sym-241184"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FEditorProvider::WorldToPixel

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkTestUtilities.cpp, строка 308 · function

```
bool UE::Editor::InteractiveToolsFramework::Tests::FEditorProvider::WorldToPixel(const FVector & InWorldPosition,FVector2D & OutPixelPosition) const
```

AST · строки 308–331

```
310 Если (FEditorViewportClient* ViewportClient = this->GetEditorViewportClient(); ViewportClient && ViewportClient->Viewport && ViewportClient->GetScene() && ViewportClient->GetScene()->GetWorld())
313   Объявляет — FSceneViewFamilyContext ViewFamily(FSceneViewFamily::ConstructionValues( ViewportClient->Viewport, ViewportClient->GetScene(), ViewportClient->EngineShowFlags) .SetRealtimeUpdate(ViewportClient->IsRealtime()));
319   Объявляет — const FSceneView* SceneView = ViewportClient->CalcSceneView(&ViewFamily);
320   Если (SceneView->WorldToPixel(InWorldPosition, OutPixelPosition))
323     Объявляет — const FVector2D ViewportCenter = (SceneView->UnconstrainedViewRect.Max - SceneView->UnconstrainedViewRect.Min) / 2;
324     Обновляет OutPixelPosition операцией -= с FVector2D(ViewportCenter)
326     Возвращает true
330 Возвращает false
```

<a id="sym-241185"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FLevelEditorProvider::FLevelEditorProvider

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkTestUtilities.cpp, строка 333 · function

```
UE::Editor::InteractiveToolsFramework::Tests::FLevelEditorProvider::FLevelEditorProvider(const TSharedRef<ILevelEditor> & InLevelEditor)
```

AST · строки 333–347

```
335 Записывает в LevelEditor значение InLevelEditor
336 Записывает в ViewportWidgetPath значение TEXT("<SLevelEditor>//<SLevelViewport>//<SViewport>")
337 Записывает в ViewportLocator значение By::Path(ViewportWidgetPath)
339 Объявляет — constexpr FLazyName LevelEditorTabName = "LevelEditor";
340 Объявляет — const TSharedPtr<SDockTab> LevelEditorTab = FGlobalTabmanager::Get()->TryInvokeTab(FTabId(LevelEditorTabName));
341 Если (LevelEditorTab.IsValid())
343   Записывает в TopLevelWindow значение LevelEditorTab->GetParentWindow()
346 Записывает в ToolsContext значение InLevelEditor->GetEditorModeManager().GetInteractiveToolsContext()
```

<a id="sym-241186"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FLevelEditorProvider::GetEditorViewportClient

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkTestUtilities.cpp, строка 349 · function

```
FEditorViewportClient * UE::Editor::InteractiveToolsFramework::Tests::FLevelEditorProvider::GetEditorViewportClient() const
```

AST · строки 349–357

```
351 Если (LevelEditor.IsValid() && LevelEditor->GetActiveViewportInterface().IsValid())
353   Возвращает &LevelEditor->GetActiveViewportInterface()->GetLevelViewportClient()
356 Возвращает nullptr
```

<a id="sym-241187"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FLevelEditorProvider::GetActorSelectionSet

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkTestUtilities.cpp, строка 359 · function

```
UTypedElementSelectionSet * UE::Editor::InteractiveToolsFramework::Tests::FLevelEditorProvider::GetActorSelectionSet() const
```

AST · строки 359–367

```
361 Если (LevelEditor.IsValid())
363   Возвращает LevelEditor->GetMutableElementSelectionSet()
366 Возвращает nullptr
```

<a id="sym-241188"></a>

## LexToString

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkTestUtilities.cpp, строка 370 · function

```
const TCHAR * LexToString(UE::Editor::InteractiveToolsFramework::Tests::EViewportType InViewportType)
```

AST · строки 370–383

```
372 Выбор ветви — switch (InViewportType)
374   Ветка UE::Editor::InteractiveToolsFramework::Tests::EViewportType::Perspective
375     Возвращает TEXT("Perspective")
377   Ветка UE::Editor::InteractiveToolsFramework::Tests::EViewportType::Orthographic
378     Возвращает TEXT("Orthographic")
380   Ветка default
381     Возвращает TEXT("Unknown")
```

<a id="sym-241189"></a>

## LexToString

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkTestUtilities.cpp, строка 385 · function

```
const TCHAR * LexToString(ECoordSystem InCoordinateSystem)
```

AST · строки 385–404

```
387 Выбор ветви — switch (InCoordinateSystem)
389   Ветка ECoordSystem::COORD_World
390     Возвращает TEXT("World")
392   Ветка ECoordSystem::COORD_Local
393     Возвращает TEXT("Local")
395   Ветка ECoordSystem::COORD_Parent
396     Возвращает TEXT("Parent")
398   Ветка ECoordSystem::COORD_Explicit
399     Возвращает TEXT("Explicit")
401   Ветка default
402     Возвращает TEXT("Unknown")
```

<a id="sym-241190"></a>

## LexToString

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkTestUtilities.cpp, строка 406 · function

```
const TCHAR * LexToString(EAxis::Type InAxis)
```

AST · строки 406–423

```
408 Выбор ветви — switch (InAxis)
410   Ветка EAxis::X
411     Возвращает TEXT("X")
413   Ветка EAxis::Y
414     Возвращает TEXT("Y")
416   Ветка EAxis::Z
417     Возвращает TEXT("Z")
419   Ветка EAxis::None
420   Ветка default
421     Возвращает TEXT("None")
```

<a id="sym-241191"></a>

## LexToString

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkTestUtilities.cpp, строка 425 · function

```
const TCHAR * LexToString(EAxisList::Type InAxisList)
```

AST · строки 425–460

```
428 Выбор ветви — switch (InAxisList)
430   Ветка EAxisList::X
431     Возвращает TEXT("X")
433   Ветка EAxisList::Y
434     Возвращает TEXT("Y")
436   Ветка EAxisList::Z
437     Возвращает TEXT("Z")
439   Ветка EAxisList::XY
440     Возвращает TEXT("XY")
442   Ветка EAxisList::YZ
443     Возвращает TEXT("YZ")
445   Ветка EAxisList::XZ
446     Возвращает TEXT("XZ")
448   Ветка EAxisList::Screen
449     Возвращает TEXT("Screen")
451   Ветка EAxisList::XYZ
452     Возвращает TEXT("XYZ")
454   Ветка EAxisList::None
455     Возвращает TEXT("None")
457   Ветка default
458     Возвращает TEXT("Unknown")
```

<a id="sym-241192"></a>

## UE::Editor::InteractiveToolsFramework::Tests::GetAxisVector

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkTestUtilities.h, строка 35 · function

```
FVector UE::Editor::InteractiveToolsFramework::Tests::GetAxisVector(const EAxis::Type InAxis)
```

AST · строки 35–52

```
37 Выбор ветви — switch (InAxis)
39   Ветка EAxis::X
40     Возвращает FVector::XAxisVector
42   Ветка EAxis::Y
43     Возвращает FVector::YAxisVector
45   Ветка EAxis::Z
46     Возвращает FVector::ZAxisVector
48   Ветка EAxis::None
49   Ветка default
50     Возвращает FVector::OneVector
```

<a id="sym-241193"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FTestWorld::Initialize

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkTestUtilities.h, строка 65 · prototype

```
void UE::Editor::InteractiveToolsFramework::Tests::FTestWorld::Initialize(const TSharedRef<FEditorProvider> & InEditorProvider)
```

[Разбор связанной реализации](symbols-0242.md#sym-241162)

<a id="sym-241194"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FTestWorld::InitializeWithMap

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkTestUtilities.h, строка 66 · prototype

```
void UE::Editor::InteractiveToolsFramework::Tests::FTestWorld::InitializeWithMap(const FString & InMapName,const TSharedRef<FEditorProvider> & InEditorProvider)
```

[Разбор связанной реализации](symbols-0242.md#sym-241163)

<a id="sym-241195"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FTestWorld::EmptyWorld

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkTestUtilities.h, строка 69 · prototype

```
void UE::Editor::InteractiveToolsFramework::Tests::FTestWorld::EmptyWorld()
```

[Разбор связанной реализации](symbols-0242.md#sym-241164)

Комментарий исходника

```
Empties the world of all actors without deleting the world itself.
```

<a id="sym-241196"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FTestWorld::Reset

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkTestUtilities.h, строка 71 · prototype

```
void UE::Editor::InteractiveToolsFramework::Tests::FTestWorld::Reset()
```

[Разбор связанной реализации](symbols-0242.md#sym-241165)

<a id="sym-241197"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FTestWorld::CaptureState

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkTestUtilities.h, строка 74 · prototype

```
void UE::Editor::InteractiveToolsFramework::Tests::FTestWorld::CaptureState()
```

[Разбор связанной реализации](symbols-0242.md#sym-241166)

Комментарий исходника

```
Captures all stored actor transforms and view location for later restoration.
```

<a id="sym-241198"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FTestWorld::RestoreState

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkTestUtilities.h, строка 77 · prototype

```
void UE::Editor::InteractiveToolsFramework::Tests::FTestWorld::RestoreState()
```

[Разбор связанной реализации](symbols-0242.md#sym-241167)

Комментарий исходника

```
Restores all stored actor transforms to previously captured state.
```

<a id="sym-241199"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FTestWorld::SetViewportCamera

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkTestUtilities.h, строка 79 · prototype

```
void UE::Editor::InteractiveToolsFramework::Tests::FTestWorld::SetViewportCamera(const FVector & InLocation,const FRotator & InRotation)
```

[Разбор связанной реализации](symbols-0242.md#sym-241168)

<a id="sym-241200"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FTestWorld::SpawnActor

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkTestUtilities.h, строка 82 · prototype

```
ActorType * UE::Editor::InteractiveToolsFramework::Tests::FTestWorld::SpawnActor(const FName InName,const FTransform & InTransform)
```

[Разбор связанной реализации](symbols-0242.md#sym-241265)

<a id="sym-241201"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FTestWorld::SpawnCube

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkTestUtilities.h, строка 84 · prototype

```
AStaticMeshActor * UE::Editor::InteractiveToolsFramework::Tests::FTestWorld::SpawnCube(const FName InName,const FTransform & InTransform)
```

[Разбор связанной реализации](symbols-0242.md#sym-241169)

<a id="sym-241202"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FTestWorld::GetActor

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkTestUtilities.h, строка 87 · prototype

```
ActorType * UE::Editor::InteractiveToolsFramework::Tests::FTestWorld::GetActor(const FName InName=NAME_Default) const
```

[Разбор связанной реализации](symbols-0242.md#sym-241266)

<a id="sym-241203"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FTestWorld::FindActorByName

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkTestUtilities.h, строка 90 · prototype

```
ActorType * UE::Editor::InteractiveToolsFramework::Tests::FTestWorld::FindActorByName(const FName InName) const
```

[Разбор связанной реализации](symbols-0242.md#sym-241267)

<a id="sym-241204"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FTestWorld::FindActorByLabel

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkTestUtilities.h, строка 93 · prototype

```
ActorType * UE::Editor::InteractiveToolsFramework::Tests::FTestWorld::FindActorByLabel(const FStringView InLabel) const
```

[Разбор связанной реализации](symbols-0242.md#sym-241268)

<a id="sym-241205"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FTestWorld::GetWorld

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkTestUtilities.h, строка 95 · prototype

```
UWorld * UE::Editor::InteractiveToolsFramework::Tests::FTestWorld::GetWorld() const
```

[Разбор связанной реализации](symbols-0242.md#sym-241170)

<a id="sym-241206"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FTestWorld::SelectActor

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkTestUtilities.h, строка 97 · prototype

```
void UE::Editor::InteractiveToolsFramework::Tests::FTestWorld::SelectActor(const AActor * InActor) const
```

[Разбор связанной реализации](symbols-0242.md#sym-241171)

<a id="sym-241207"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FTestWorld::DeselectActor

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkTestUtilities.h, строка 99 · prototype

```
void UE::Editor::InteractiveToolsFramework::Tests::FTestWorld::DeselectActor(const AActor * InActor) const
```

[Разбор связанной реализации](symbols-0242.md#sym-241172)

<a id="sym-241208"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FTestWorld::ClearSelection

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkTestUtilities.h, строка 101 · prototype

```
void UE::Editor::InteractiveToolsFramework::Tests::FTestWorld::ClearSelection() const
```

[Разбор связанной реализации](symbols-0242.md#sym-241173)

<a id="sym-241209"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FTestWorld::IsValid

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkTestUtilities.h, строка 103 · prototype

```
bool UE::Editor::InteractiveToolsFramework::Tests::FTestWorld::IsValid() const
```

[Разбор связанной реализации](symbols-0242.md#sym-241174)

<a id="sym-241210"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FLocator::FLocator

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkTestUtilities.h, строка 123 · prototype

```
UE::Editor::InteractiveToolsFramework::Tests::FLocator::FLocator()
```

[Разбор связанной реализации](symbols-0242.md#sym-241175)

<a id="sym-241211"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FLocator::FLocator

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkTestUtilities.h, строка 126 · prototype

```
UE::Editor::InteractiveToolsFramework::Tests::FLocator::FLocator(const TSharedRef<IElementLocator> & InElementLocator)
```

[Разбор связанной реализации](symbols-0242.md#sym-241176)

<a id="sym-241212"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FLocator::GetEstimatedTime

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkTestUtilities.h, строка 140 · prototype

```
float UE::Editor::InteractiveToolsFramework::Tests::FLocator::GetEstimatedTime() const
```

[Разбор связанной реализации](symbols-0242.md#sym-241177)

Комментарий исходника

```
Get the estimated time based on both the specified Time, and Steps at 30fps.
```

<a id="sym-241213"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FLocator::Empty

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkTestUtilities.h, строка 142 · prototype

```
FLocator UE::Editor::InteractiveToolsFramework::Tests::FLocator::Empty()
```

[Разбор связанной реализации](symbols-0242.md#sym-241178)

<a id="sym-241214"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FLocator::FromWorldPositionInViewport

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkTestUtilities.h, строка 144 · prototype

```
FLocator UE::Editor::InteractiveToolsFramework::Tests::FLocator::FromWorldPositionInViewport(const TSharedRef<IElementLocator> & InViewportLocator,const FSceneView * InSceneView,const FVector & InWorldPosition)
```

[Разбор связанной реализации](symbols-0242.md#sym-241179)

<a id="sym-241215"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FLocator::FromOffsetFunction

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkTestUtilities.h, строка 146 · prototype

```
FLocator UE::Editor::InteractiveToolsFramework::Tests::FLocator::FromOffsetFunction(const FOffsetFunction & InOffsetFunction,const int32 InSteps)
```

[Разбор связанной реализации](symbols-0242.md#sym-241180)

<a id="sym-241216"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FLocator::FromOffset

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkTestUtilities.h, строка 148 · prototype

```
FLocator UE::Editor::InteractiveToolsFramework::Tests::FLocator::FromOffset(const TSharedRef<IElementLocator> & InElementLocator,const FIntPoint & InOffset,int32 InSteps=0)
```

[Разбор связанной реализации](symbols-0242.md#sym-241181)

<a id="sym-241217"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FLocator::FromOffset

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkTestUtilities.h, строка 150 · prototype

```
FLocator UE::Editor::InteractiveToolsFramework::Tests::FLocator::FromOffset(const FIntPoint & InOffset,int32 Steps=0)
```

[Разбор связанной реализации](symbols-0242.md#sym-241182)

<a id="sym-241218"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FLocator::AppendToActions

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkTestUtilities.h, строка 152 · prototype

```
void UE::Editor::InteractiveToolsFramework::Tests::FLocator::AppendToActions(IAsyncActionSequence & InActions) const
```

[Разбор связанной реализации](symbols-0242.md#sym-241183)

<a id="sym-241219"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::FTestRecorder

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkTestUtilities.h, строка 173 · prototype

```
UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::FTestRecorder(const FString & InFileName={},const bool bAddOverlay=true)
```

[Разбор связанной реализации](symbols-0242.md#sym-241095)

Комментарий исходника

```
AddOverlay = true will include a text overlay matching the current chapter name.
```

<a id="sym-241220"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::Begin

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkTestUtilities.h, строка 175 · prototype

```
TFuture<bool> UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::Begin()
```

[Разбор связанной реализации](symbols-0242.md#sym-241096)

<a id="sym-241221"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::BeginOrResume

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkTestUtilities.h, строка 176 · prototype

```
TFuture<bool> UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::BeginOrResume()
```

[Разбор связанной реализации](symbols-0242.md#sym-241106)

<a id="sym-241222"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::Pause

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkTestUtilities.h, строка 177 · prototype

```
TFuture<bool> UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::Pause()
```

[Разбор связанной реализации](symbols-0242.md#sym-241111)

<a id="sym-241223"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::CreateNamedChapter

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkTestUtilities.h, строка 180 · prototype

```
void UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::CreateNamedChapter(const FString & InChapterName) const
```

[Разбор связанной реализации](symbols-0242.md#sym-241113)

Комментарий исходника

```
Creates a chapter with the given name at the current recording time.
```

<a id="sym-241224"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::End

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkTestUtilities.h, строка 182 · prototype

```
TFuture<bool> UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::End()
```

[Разбор связанной реализации](symbols-0242.md#sym-241114)

<a id="sym-241225"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::IsRecording

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkTestUtilities.h, строка 185 · prototype

```
bool UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::IsRecording() const
```

[Разбор связанной реализации](symbols-0242.md#sym-241119)

Комментарий исходника

```
Returns true if the State indicates we're either recording or starting to record.
```

<a id="sym-241226"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::GetState

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkTestUtilities.h, строка 187 · prototype

```
ERecorderState UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::GetState() const
```

[Разбор связанной реализации](symbols-0242.md#sym-241120)

<a id="sym-241227"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::GetSettings

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkTestUtilities.h, строка 192 · prototype

```
TFuture<TValueOrError<FSettings,void>> UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::GetSettings(const FSettings & InSettings) const
```

Реализация для этой записи пока не установлена.

<a id="sym-241228"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::SetSettings

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkTestUtilities.h, строка 193 · prototype

```
TFuture<bool> UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::SetSettings(const FSettings & InSettings) const
```

[Разбор связанной реализации](symbols-0242.md#sym-241125)

<a id="sym-241229"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::SetupScene

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkTestUtilities.h, строка 197 · prototype

```
TFuture<TValueOrError<FScene,void>> UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::SetupScene()
```

Реализация для этой записи пока не установлена.

<a id="sym-241230"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::SetState

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkTestUtilities.h, строка 199 · prototype

```
void UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::SetState(const ERecorderState InNewState)
```

[Разбор связанной реализации](symbols-0242.md#sym-241149)

<a id="sym-241231"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::FSettings::FSettings

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkTestUtilities.h, строка 212 · prototype

```
UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::FSettings::FSettings()
```

[Разбор связанной реализации](symbols-0242.md#sym-241150)

<a id="sym-241232"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::FSettings::GetParameters

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkTestUtilities.h, строка 226 · prototype

```
TArray<OBS::FParameter> UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::FSettings::GetParameters() const
```

[Разбор связанной реализации](symbols-0242.md#sym-241151)

<a id="sym-241233"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::FSettings::SetParameters

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkTestUtilities.h, строка 228 · prototype

```
void UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::FSettings::SetParameters(const TArray<OBS::FParameter> & InSourceParameters)
```

[Разбор связанной реализации](symbols-0242.md#sym-241152)

<a id="sym-241234"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::FSettings::GetDefaultOutputSizeX

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkTestUtilities.h, строка 230 · prototype

```
int32 UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::FSettings::GetDefaultOutputSizeX()
```

[Разбор связанной реализации](symbols-0242.md#sym-241155)

<a id="sym-241235"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::FSettings::GetDefaultOutputSizeY

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkTestUtilities.h, строка 231 · prototype

```
int32 UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::FSettings::GetDefaultOutputSizeY()
```

[Разбор связанной реализации](symbols-0242.md#sym-241156)

<a id="sym-241236"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::FSettings::GetMutableParameters

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkTestUtilities.h, строка 234 · function

```
TArray<OBS::FParameter * > UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::FSettings::GetMutableParameters()
```

AST · строки 234–245

```
236 Возвращает { &OutputFilenameFormatting, &AdvancedOutputFilePath, &AdvancedRecordingFormat2, &BaseCaptureSizeX, &BaseCaptureSizeY, &OutputCaptureSizeX, &OutputCaptureSizeY }
```

<a id="sym-241237"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::FScene::FScene

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkTestUtilities.h, строка 251 · prototype

```
UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::FScene::FScene()
```

[Разбор связанной реализации](symbols-0242.md#sym-241157)

<a id="sym-241238"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::FScene::FScene

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkTestUtilities.h, строка 252 · prototype

```
UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::FScene::FScene(const FScene &)
```

Явное объявление · строки 252–252

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-241239"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::FScene::GetSceneItems

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkTestUtilities.h, строка 257 · prototype

```
TArray<OBS::FSceneItem> UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::FScene::GetSceneItems() const
```

[Разбор связанной реализации](symbols-0242.md#sym-241158)

<a id="sym-241240"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::FScene::SetSceneItems

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkTestUtilities.h, строка 260 · prototype

```
void UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::FScene::SetSceneItems(const TArray<OBS::FSceneItem> & InSourceItems)
```

[Разбор связанной реализации](symbols-0242.md#sym-241159)

Комментарий исходника

```
Overwrites the SceneItems with the provided SceneItems, matched by various criteria.
```

<a id="sym-241241"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::FScene::GetMutableSceneItems

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkTestUtilities.h, строка 262 · function

```
TArray<OBS::FSceneItem * > UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder::FScene::GetMutableSceneItems()
```

AST · строки 262–268

```
264 Возвращает { &CaptureItem, &TextItem }
```

<a id="sym-241242"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FEditorProvider::~FEditorProvider

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkTestUtilities.h, строка 284 · prototype

```
UE::Editor::InteractiveToolsFramework::Tests::FEditorProvider::~FEditorProvider()
```

Явное объявление · строки 284–284

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-241243"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FEditorProvider::GetEditorViewportClient

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkTestUtilities.h, строка 286 · prototype

```
FEditorViewportClient * UE::Editor::InteractiveToolsFramework::Tests::FEditorProvider::GetEditorViewportClient() const
```

Явное объявление · строки 286–286

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-241244"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FEditorProvider::GetActorSelectionSet

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkTestUtilities.h, строка 287 · prototype

```
UTypedElementSelectionSet * UE::Editor::InteractiveToolsFramework::Tests::FEditorProvider::GetActorSelectionSet() const
```

Явное объявление · строки 287–287

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-241245"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FEditorProvider::WorldToPixel

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkTestUtilities.h, строка 289 · prototype

```
bool UE::Editor::InteractiveToolsFramework::Tests::FEditorProvider::WorldToPixel(const FVector & InWorldPosition,FVector2D & OutPixelPosition) const
```

[Разбор связанной реализации](symbols-0242.md#sym-241184)

<a id="sym-241246"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FLevelEditorProvider::FLevelEditorProvider

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkTestUtilities.h, строка 304 · prototype

```
UE::Editor::InteractiveToolsFramework::Tests::FLevelEditorProvider::FLevelEditorProvider(const TSharedRef<ILevelEditor> & InLevelEditor)
```

[Разбор связанной реализации](symbols-0242.md#sym-241185)

<a id="sym-241247"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FLevelEditorProvider::GetEditorViewportClient

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkTestUtilities.h, строка 306 · prototype

```
FEditorViewportClient * UE::Editor::InteractiveToolsFramework::Tests::FLevelEditorProvider::GetEditorViewportClient() const
```

[Разбор связанной реализации](symbols-0242.md#sym-241186)

<a id="sym-241248"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FLevelEditorProvider::GetActorSelectionSet

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkTestUtilities.h, строка 307 · prototype

```
UTypedElementSelectionSet * UE::Editor::InteractiveToolsFramework::Tests::FLevelEditorProvider::GetActorSelectionSet() const
```

[Разбор связанной реализации](symbols-0242.md#sym-241187)

<a id="sym-241249"></a>

## UE::Editor::InteractiveToolsFramework::Tests::TInteractionTest::FSharedEnvironment::FSharedEnvironment

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkTestUtilities.h, строка 335 · function

```
UE::Editor::InteractiveToolsFramework::Tests::TInteractionTest::FSharedEnvironment::FSharedEnvironment()
```

AST · строки 335–340

```
336 Инициализирует — : EditorProvider(nullptr) , WindowSize() , ViewportSize(1920.0f, 1080.0f)
339 Пустое тело функции.
```

<a id="sym-241250"></a>

## UE::Editor::InteractiveToolsFramework::Tests::TInteractionTest::TInteractionTest

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkTestUtilities.h, строка 349 · prototype

```
UE::Editor::InteractiveToolsFramework::Tests::TInteractionTest::TInteractionTest()
```

Явное объявление · строки 349–349

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-241251"></a>

## UE::Editor::InteractiveToolsFramework::Tests::TInteractionTest::AfterAll

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkTestUtilities.h, строка 351 · prototype

```
void UE::Editor::InteractiveToolsFramework::Tests::TInteractionTest::AfterAll(const FString &)
```

[Разбор связанной реализации](symbols-0242.md#sym-241269)

<a id="sym-241252"></a>

## UE::Editor::InteractiveToolsFramework::Tests::TInteractionTest::Setup

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkTestUtilities.h, строка 353 · prototype

```
void UE::Editor::InteractiveToolsFramework::Tests::TInteractionTest::Setup()
```

[Разбор связанной реализации](symbols-0242.md#sym-241270)

<a id="sym-241253"></a>

## UE::Editor::InteractiveToolsFramework::Tests::TInteractionTest::TearDown

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkTestUtilities.h, строка 355 · prototype

```
void UE::Editor::InteractiveToolsFramework::Tests::TInteractionTest::TearDown()
```

[Разбор связанной реализации](symbols-0242.md#sym-241287)

<a id="sym-241254"></a>

## UE::Editor::InteractiveToolsFramework::Tests::TInteractionTest::PopulateTestWorld

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkTestUtilities.h, строка 359 · prototype

```
void UE::Editor::InteractiveToolsFramework::Tests::TInteractionTest::PopulateTestWorld()
```

[Разбор связанной реализации](symbols-0242.md#sym-241288)

Комментарий исходника

```
Setup the test world - TestWorld are always valid.
```

<a id="sym-241255"></a>

## UE::Editor::InteractiveToolsFramework::Tests::TInteractionTest::PopulateDefaultTestWorld

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkTestUtilities.h, строка 361 · prototype

```
void UE::Editor::InteractiveToolsFramework::Tests::TInteractionTest::PopulateDefaultTestWorld()
```

[Разбор связанной реализации](symbols-0242.md#sym-241289)

<a id="sym-241256"></a>

## UE::Editor::InteractiveToolsFramework::Tests::TInteractionTest::SetViewportType

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkTestUtilities.h, строка 364 · prototype

```
void UE::Editor::InteractiveToolsFramework::Tests::TInteractionTest::SetViewportType(const EViewportType InViewportType)
```

[Разбор связанной реализации](symbols-0242.md#sym-241290)

Комментарий исходника

```
Set via the Editor VPC, rather than user interaction.
```

<a id="sym-241257"></a>

## UE::Editor::InteractiveToolsFramework::Tests::TInteractionTest::DoClickDrag

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkTestUtilities.h, строка 367 · prototype

```
void UE::Editor::InteractiveToolsFramework::Tests::TInteractionTest::DoClickDrag(FTestCommandBuilder & InCommandBuilder,const TArray<FKey> & InModifierKeys,const TArray<EMouseButtons::Type> & InMouseButtons,const FLocator & InStart,const FLocator & InEnd)
```

[Разбор связанной реализации](symbols-0242.md#sym-241291)

<a id="sym-241258"></a>

## UE::Editor::InteractiveToolsFramework::Tests::TInteractionTest::GetTestRecorder

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkTestUtilities.h, строка 370 · prototype

```
TSharedRef<UE::Editor::InteractiveToolsFramework::Tests::FTestRecorder> UE::Editor::InteractiveToolsFramework::Tests::TInteractionTest::GetTestRecorder()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 125](symbols-0242.md#sym-241269) · [строка 391](symbols-0242.md#sym-241287)

<a id="sym-241259"></a>

## LexToString

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkTestUtilities.h, строка 377 · prototype

```
const TCHAR * LexToString(UE::Editor::InteractiveToolsFramework::Tests::EViewportType InViewportType)
```

[Разбор связанной реализации](symbols-0242.md#sym-241188)

<a id="sym-241260"></a>

## LexToString

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkTestUtilities.h, строка 379 · prototype

```
const TCHAR * LexToString(ECoordSystem InCoordinateSystem)
```

[Разбор связанной реализации](symbols-0242.md#sym-241189)

<a id="sym-241261"></a>

## LexToString

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkTestUtilities.h, строка 381 · prototype

```
const TCHAR * LexToString(EAxis::Type InAxis)
```

[Разбор связанной реализации](symbols-0242.md#sym-241190)

<a id="sym-241262"></a>

## LexToString

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkTestUtilities.h, строка 383 · prototype

```
const TCHAR * LexToString(EAxisList::Type InAxisList)
```

[Разбор связанной реализации](symbols-0242.md#sym-241191)

<a id="sym-241263"></a>

## ENUM_RANGE_BY_COUNT

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkTestUtilities.h, строка 385 · prototype

```
ENUM_RANGE_BY_COUNT(UE::Editor::InteractiveToolsFramework::Tests::EViewportType,UE::Editor::InteractiveToolsFramework::Tests::EViewportType::Max)
```

[Одноимённые определения макроса](macros.md#macro-511)

<a id="sym-241264"></a>

## ENUM_RANGE_BY_FIRST_AND_LAST

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkTestUtilities.h, строка 389 · prototype

```
ENUM_RANGE_BY_FIRST_AND_LAST(ECoordSystem,ECoordSystem::COORD_World,ECoordSystem::COORD_Explicit)
```

[Одноимённые определения макроса](macros.md#macro-512)

<a id="sym-241265"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FTestWorld::SpawnActor

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkTestUtilities.inl, строка 43 · function

```
ActorType * UE::Editor::InteractiveToolsFramework::Tests::FTestWorld::SpawnActor(const FName InName,const FTransform & InTransform)
```

AST · строки 43–57

```
45 Если (World.IsValid())
47   Если (ensureAlwaysMsgf(Actors.Find(InName) == nullptr, TEXT("Actor with name %s already exists in test world"), *InName.ToString()))
49     Объявляет — ActorType* SpawnedActor = World->SpawnActor<ActorType>(ActorType::StaticClass(), InTransform);
50     Вызывает Actors.Emplace(InName, SpawnedActor)
52     Возвращает SpawnedActor
56 Возвращает nullptr
```

<a id="sym-241266"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FTestWorld::GetActor

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkTestUtilities.inl, строка 60 · function

```
ActorType * UE::Editor::InteractiveToolsFramework::Tests::FTestWorld::GetActor(const FName InName) const
```

AST · строки 60–84

```
62 Если (const TWeakObjectPtr<AActor>* FoundActor = Actors.Find(InName); FoundActor && FoundActor->IsValid())
65   Возвращает Cast<ActorType>(FoundActor->Get())
69 Если (InName == NAME_None || InName == NAME_Default)
71   Если (!Actors.IsEmpty())
73     Перебор — for (const TPair<FName, TWeakObjectPtr<AActor>>& NamedActor : Actors)
75       Если (NamedActor.Value.IsValid())
77         Возвращает Cast<ActorType>(NamedActor.Value.Get())
83 Возвращает nullptr
```

<a id="sym-241267"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FTestWorld::FindActorByName

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkTestUtilities.inl, строка 87 · function

```
ActorType * UE::Editor::InteractiveToolsFramework::Tests::FTestWorld::FindActorByName(const FName InName) const
```

AST · строки 87–101

```
89 Если (World.IsValid())
91   Цикл — for (TActorIterator<ActorType> ActorIterator(World.Get()); ActorIterator; ++ActorIterator)
93     Если ((*ActorIterator)->GetName() == InName.ToString())
95       Возвращает *ActorIterator
100 Возвращает nullptr
```

<a id="sym-241268"></a>

## UE::Editor::InteractiveToolsFramework::Tests::FTestWorld::FindActorByLabel

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkTestUtilities.inl, строка 104 · function

```
ActorType * UE::Editor::InteractiveToolsFramework::Tests::FTestWorld::FindActorByLabel(const FStringView InLabel) const
```

AST · строки 104–118

```
106 Если (World.IsValid())
108   Цикл — for (TActorIterator<ActorType> ActorIterator(World.Get()); ActorIterator; ++ActorIterator)
110     Если ((*ActorIterator)->GetActorLabel() == InLabel)
112       Возвращает *ActorIterator
117 Возвращает nullptr
```

<a id="sym-241269"></a>

## UE::Editor::InteractiveToolsFramework::Tests::TInteractionTest::AfterAll

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkTestUtilities.inl, строка 121 · function

```
void UE::Editor::InteractiveToolsFramework::Tests::TInteractionTest::AfterAll(const FString &)
```

AST · строки 121–155

```
123 Если (CVarRecordScreen.GetValueOnAnyThread())
125   Вызывает GetTestRecorder()->End().WaitFor(FTimespan::FromSeconds(10.0f))
128 Если (ensure(SharedEnvironment.IsValid()))
130   Перебор — for (const TSharedRef<SWindow>& Window : SharedEnvironment->SecondaryWindows)
132     Если (Window->IsWindowMinimized())
134       Вызывает Window->Restore()
138   Если (CVarResizeWindow.GetValueOnAnyThread() && SharedEnvironment->EditorProvider.IsValid() && SharedEnvironment->EditorProvider->TopLevelWindow.IsValid())
140     Вызывает SharedEnvironment->EditorProvider->TopLevelWindow->Resize(SharedEnvironment->WindowSize)
144   Объявляет — FMessageLogModule& MessageLogModule = FModuleManager::LoadModuleChecked<FMessageLogModule>(TEXT("MessageLog"));
145   Вызывает MessageLogModule.EnableMessageLogDisplay(true)
147   Вызывает SharedEnvironment.Reset()
150 Вызывает IAutomationDriverModule::Get().Disable()
151 Если (CVarRestoreMap.GetValueOnAnyThread() == 1)
153   Вызывает FEditorFileUtils::LoadDefaultMapAtStartup()
```

<a id="sym-241270"></a>

## UE::Editor::InteractiveToolsFramework::Tests::TInteractionTest::Setup

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkTestUtilities.inl, строка 158 · function

```
void UE::Editor::InteractiveToolsFramework::Tests::TInteractionTest::Setup()
```

AST · строки 158–384

```
161 Если (!Driver.IsValid())
163   Если (IAutomationDriverModule::Get().IsEnabled())
165     Вызывает IAutomationDriverModule::Get().Disable()
168   Вызывает IAutomationDriverModule::Get().Enable()
170   Записывает в Driver значение IAutomationDriverModule::Get().CreateAsyncDriver().ToSharedPtr()
173 Если (!SharedEnvironment.IsValid())
175   Записывает в SharedEnvironment значение MakeUnique<FSharedEnvironment>()
180   Объявляет — const FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>("LevelEditor");
181   Объявляет — const TSharedPtr<ILevelEditor> LevelEditor = LevelEditorModule.GetFirstLevelEditor();
182   Вызывает ASSERT_THAT(IsTrue(LevelEditor.IsValid(), TEXT("Level Editor doesn't exist")))
184   Если (LevelEditor.IsValid())
186     Записывает в SharedEnvironment->EditorProvider значение MakeShared<FLevelEditorProvider>(LevelEditor.ToSharedRef())
188   Иначе
190     Завершает вызов без значения
196   Объявляет — TSharedPtr<SWindow> TopLevelWindow = SharedEnvironment->EditorProvider->TopLevelWindow;
197   Вызывает ASSERT_THAT(IsNotNull(TopLevelWindow.Get(), TEXT("Cannot find Level Editor parent window")))
199   Записывает в SharedEnvironment->WindowSize значение TopLevelWindow->GetSizeInScreen()
200   Если (CVarResizeWindow.GetValueOnAnyThread())
202     Вызывает TopLevelWindow->Resize(SharedEnvironment->ViewportSize)
204   Вызывает TopLevelWindow->BringToFront(true)
206   Объявляет — TArray<TSharedRef<SWindow>> VisibleWindows;
207   Вызывает FSlateApplication::Get().GetAllVisibleWindowsOrdered(VisibleWindows)
208   Перебор — for (TSharedRef<SWindow> Window : VisibleWindows)
210     Если (Window != TopLevelWindow && !Window->IsWindowMinimized())
212       Вызывает Window->Minimize()
213       Вызывает SharedEnvironment->SecondaryWindows.Emplace(Window)
218   Объявляет — FMessageLogModule& MessageLogModule = FModuleManager::LoadModuleChecked<FMessageLogModule>(TEXT("MessageLog"));
218   Операция — ;
219   Вызывает MessageLogModule.EnableMessageLogDisplay(false)
223 Объявляет — const uint64 StartTime = FPlatformTime::Cycles64();
224 Объявляет — TSharedPtr<std::atomic<uint64>> LastTime = MakeShared<std::atomic<uint64>>(StartTime);
226 Если (!ViewportElement.IsValid())
228   Если (!ensure(SharedEnvironment.IsValid() && SharedEnvironment->EditorProvider.IsValid() && SharedEnvironment->EditorProvider->ViewportLocator.IsValid()))
232     Завершает вызов без значения
237   Вызывает this->TestCommandBuilder .template DoAsync<bool>( TEXT("Find Level Viewport"), [this, LastTime]() { const uint64 ThisTime = FPlatformTime::Cycles64(); this->AddInfo(FString::Printf(TEXT("Pre Find Level Viewport took %f seconds"), FPlatformTime::ToSeconds(ThisTime - LastTime->load()))); LastTime->store(ThisTime); ViewportElement = Driver->FindElement(SharedEnvironment->EditorProvider->ViewportLocator.ToSharedRef()).ToSharedPtr(); if (ViewportElement.IsValid()) { return ViewportElement->Exists(); } return TAsyncResult<bool>(false); }, [this, StartTime, LastTime](bool bExists) { const uint64 ThisTime = FPlatformTime::Cycles64(); this->AddInfo(FString::Printf(TEXT("Find Level Viewport took %f seconds"), FPlatformTime::ToSeconds(ThisTime - LastTime->load()))); LastTime->store(ThisTime); ASSERT_THAT(IsTrue(bExists, TEXT("Level Viewport doesn't exist"))); }) .template ThenAsync<bool>( TEXT("Verify Level Viewport is focused"), [this]() { return ViewportElement->Focus(); }, [this, StartTime, LastTime](bool bVisible) { const uint64 ThisTime = FPlatformTime::Cycles64(); this->AddInfo(FString::Printf(TEXT("Focus Level Viewport took %f seconds"), FPlatformTime::ToSeconds(ThisTime - LastTime->load()))); LastTime->store(ThisTime); ASSERT_THAT(IsTrue(bVisible, TEXT("Level Viewport isn't visible"))); }) .template ThenAsync<bool>( TEXT("Verify Level Viewport is clicked"), [this]() { return ViewportElement->Click(); }, [this, StartTime, LastTime](bool bWasClicked) { const uint64 ThisTime = FPlatformTime::Cycles64(); this->AddInfo(FString::Printf(TEXT("Click Level Viewport took %f seconds"), FPlatformTime::ToSeconds(ThisTime - LastTime->load()))); LastTime->store(ThisTime); ASSERT_THAT(IsTrue(bWasClicked, TEXT("Level Viewport wasn't clicked"))); }) .template ThenAsync<FVector2D>( TEXT("Get Level Viewport size"), [this]() { return ViewportElement->GetSize(); }, [this, StartTime, LastTime](const FVector2D InViewportSize) { const uint64 ThisTime = FPlatformTime::Cycles64(); this->AddInfo(FString::Printf(TEXT("Get Level Viewport size took %f seconds"), FPlatformTime::ToSeconds(ThisTime - LastTime->load()))); LastTime->store(ThisTime); SharedEnvironment->EditorProvider->ViewportSize = InViewportSize; })
306 Иначе
308   Вызывает this->TestCommandBuilder .template ThenAsync<bool>( TEXT("Verify Level Viewport is focused"), [this]() { return ViewportElement->Focus(); }, [this, StartTime](bool bVisible) { this->AddInfo(FString::Printf(TEXT("[ ] Focus Level Viewport took %f seconds"), FPlatformTime::ToSeconds(FPlatformTime::Cycles64() - StartTime))); ASSERT_THAT(IsTrue(bVisible, TEXT("Level Viewport isn't visible"))); }, DriverWaitTimeout) .template DoAsync<bool>( TEXT("Verify Level Viewport is clicked"), [this]() { return ViewportElement->Click(); }, [this, StartTime](bool bWasClicked) { this->AddInfo(FString::Printf(TEXT("[ ] Click Level Viewport took %f seconds"), FPlatformTime::ToSeconds(FPlatformTime::Cycles64() - StartTime))); ASSERT_THAT(IsTrue(bWasClicked, TEXT("Level Viewport wasn't clicked"))); }, DriverWaitTimeout)
335 Если (!TestWorld.IsValid())
339   Записывает в TestWorld значение MakeUnique<FTestWorld>()
340   Вызывает TestWorld->Initialize(SharedEnvironment->EditorProvider.ToSharedRef())
342   Вызывает this->TestCommandBuilder .template DoAsync<bool>( TEXT("Populate Test World"), [this]() { PopulateTestWorld(); TestWorld->CaptureState(); return true; }, DriverWaitTimeout)
355 Если (CVarRecordScreen.GetValueOnAnyThread())
357   Вызывает this->TestCommandBuilder .template ThenAsync<bool>( TEXT("Begin Screen Recording"), [this]() { return TAsyncResult<bool>( GetTestRecorder()->BeginOrResume() .Next([](const bool bBeganOrResumed) { if (!bBeganOrResumed) { // This is expected if OBS isn't available
							return false;
						}

						GetTestRecorder()->CreateNamedChapter(TInteractionTest<Derived, AsserterType>::TestRunner->GetTestContext());
						return true;
					}),
					nullptr,
					nullptr);
			},
			[](const bool)
			{
				// ResultCallback required for async, but we don't care about the result here }, DriverWaitTimeout)
```

<a id="sym-241271"></a>

## UE::Editor::InteractiveToolsFramework::Tests::TInteractionTest::Setup::__anonb25b73c60102

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkTestUtilities.inl, строка 241 · function

```
UE::Editor::InteractiveToolsFramework::Tests::TInteractionTest::Setup::__anonb25b73c60102()
```

Лямбда AST · строки 241–253

```
240 Захват лямбды — [this, LastTime]
242 Объявляет — const uint64 ThisTime = FPlatformTime::Cycles64();
243 Вызывает this->AddInfo(FString::Printf(TEXT("Pre Find Level Viewport took %f seconds"), FPlatformTime::ToSeconds(ThisTime - LastTime->load())))
244 Вызывает LastTime->store(ThisTime)
246 Записывает в ViewportElement значение Driver->FindElement(SharedEnvironment->EditorProvider->ViewportLocator.ToSharedRef()).ToSharedPtr()
247 Если (ViewportElement.IsValid())
249   Возвращает ViewportElement->Exists()
252 Возвращает TAsyncResult<bool>(false)
```

<a id="sym-241272"></a>

## UE::Editor::InteractiveToolsFramework::Tests::TInteractionTest::Setup::__anonb25b73c60202

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkTestUtilities.inl, строка 255 · function

```
UE::Editor::InteractiveToolsFramework::Tests::TInteractionTest::Setup::__anonb25b73c60202(bool bExists)
```

Лямбда AST · строки 255–261

```
254 Захват лямбды — [this, StartTime, LastTime]
256 Объявляет — const uint64 ThisTime = FPlatformTime::Cycles64();
257 Вызывает this->AddInfo(FString::Printf(TEXT("Find Level Viewport took %f seconds"), FPlatformTime::ToSeconds(ThisTime - LastTime->load())))
258 Вызывает LastTime->store(ThisTime)
260 Вызывает ASSERT_THAT(IsTrue(bExists, TEXT("Level Viewport doesn't exist")))
```

<a id="sym-241273"></a>

## UE::Editor::InteractiveToolsFramework::Tests::TInteractionTest::Setup::__anonb25b73c60302

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkTestUtilities.inl, строка 265 · function

```
UE::Editor::InteractiveToolsFramework::Tests::TInteractionTest::Setup::__anonb25b73c60302()
```

Лямбда AST · строки 265–267

```
264 Захват лямбды — [this]
266 Возвращает ViewportElement->Focus()
```

<a id="sym-241274"></a>

## UE::Editor::InteractiveToolsFramework::Tests::TInteractionTest::Setup::__anonb25b73c60402

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkTestUtilities.inl, строка 269 · function

```
UE::Editor::InteractiveToolsFramework::Tests::TInteractionTest::Setup::__anonb25b73c60402(bool bVisible)
```

Лямбда AST · строки 269–275

```
268 Захват лямбды — [this, StartTime, LastTime]
270 Объявляет — const uint64 ThisTime = FPlatformTime::Cycles64();
271 Вызывает this->AddInfo(FString::Printf(TEXT("Focus Level Viewport took %f seconds"), FPlatformTime::ToSeconds(ThisTime - LastTime->load())))
272 Вызывает LastTime->store(ThisTime)
274 Вызывает ASSERT_THAT(IsTrue(bVisible, TEXT("Level Viewport isn't visible")))
```

<a id="sym-241275"></a>

## UE::Editor::InteractiveToolsFramework::Tests::TInteractionTest::Setup::__anonb25b73c60502

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkTestUtilities.inl, строка 279 · function

```
UE::Editor::InteractiveToolsFramework::Tests::TInteractionTest::Setup::__anonb25b73c60502()
```

Лямбда AST · строки 279–281

```
278 Захват лямбды — [this]
280 Возвращает ViewportElement->Click()
```

<a id="sym-241276"></a>

## UE::Editor::InteractiveToolsFramework::Tests::TInteractionTest::Setup::__anonb25b73c60602

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkTestUtilities.inl, строка 283 · function

```
UE::Editor::InteractiveToolsFramework::Tests::TInteractionTest::Setup::__anonb25b73c60602(bool bWasClicked)
```

Лямбда AST · строки 283–289

```
282 Захват лямбды — [this, StartTime, LastTime]
284 Объявляет — const uint64 ThisTime = FPlatformTime::Cycles64();
285 Вызывает this->AddInfo(FString::Printf(TEXT("Click Level Viewport took %f seconds"), FPlatformTime::ToSeconds(ThisTime - LastTime->load())))
286 Вызывает LastTime->store(ThisTime)
288 Вызывает ASSERT_THAT(IsTrue(bWasClicked, TEXT("Level Viewport wasn't clicked")))
```

<a id="sym-241277"></a>

## UE::Editor::InteractiveToolsFramework::Tests::TInteractionTest::Setup::__anonb25b73c60702

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkTestUtilities.inl, строка 293 · function

```
UE::Editor::InteractiveToolsFramework::Tests::TInteractionTest::Setup::__anonb25b73c60702()
```

Лямбда AST · строки 293–295

```
292 Захват лямбды — [this]
294 Возвращает ViewportElement->GetSize()
```

<a id="sym-241278"></a>

## UE::Editor::InteractiveToolsFramework::Tests::TInteractionTest::Setup::__anonb25b73c60802

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkTestUtilities.inl, строка 297 · function

```
UE::Editor::InteractiveToolsFramework::Tests::TInteractionTest::Setup::__anonb25b73c60802(const FVector2D InViewportSize)
```

Лямбда AST · строки 297–303

```
296 Захват лямбды — [this, StartTime, LastTime]
298 Объявляет — const uint64 ThisTime = FPlatformTime::Cycles64();
299 Вызывает this->AddInfo(FString::Printf(TEXT("Get Level Viewport size took %f seconds"), FPlatformTime::ToSeconds(ThisTime - LastTime->load())))
300 Вызывает LastTime->store(ThisTime)
302 Записывает в SharedEnvironment->EditorProvider->ViewportSize значение InViewportSize
```

<a id="sym-241279"></a>

## UE::Editor::InteractiveToolsFramework::Tests::TInteractionTest::Setup::__anonb25b73c60902

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkTestUtilities.inl, строка 312 · function

```
UE::Editor::InteractiveToolsFramework::Tests::TInteractionTest::Setup::__anonb25b73c60902()
```

Лямбда AST · строки 312–314

```
311 Захват лямбды — [this]
313 Возвращает ViewportElement->Focus()
```

<a id="sym-241280"></a>

## UE::Editor::InteractiveToolsFramework::Tests::TInteractionTest::Setup::__anonb25b73c60a02

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkTestUtilities.inl, строка 316 · function

```
UE::Editor::InteractiveToolsFramework::Tests::TInteractionTest::Setup::__anonb25b73c60a02(bool bVisible)
```

Лямбда AST · строки 316–319

```
315 Захват лямбды — [this, StartTime]
317 Вызывает this->AddInfo(FString::Printf(TEXT("[ ] Focus Level Viewport took %f seconds"), FPlatformTime::ToSeconds(FPlatformTime::Cycles64() - StartTime)))
318 Вызывает ASSERT_THAT(IsTrue(bVisible, TEXT("Level Viewport isn't visible")))
```

<a id="sym-241281"></a>

## UE::Editor::InteractiveToolsFramework::Tests::TInteractionTest::Setup::__anonb25b73c60b02

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkTestUtilities.inl, строка 324 · function

```
UE::Editor::InteractiveToolsFramework::Tests::TInteractionTest::Setup::__anonb25b73c60b02()
```

Лямбда AST · строки 324–326

```
323 Захват лямбды — [this]
325 Возвращает ViewportElement->Click()
```

<a id="sym-241282"></a>

## UE::Editor::InteractiveToolsFramework::Tests::TInteractionTest::Setup::__anonb25b73c60c02

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkTestUtilities.inl, строка 328 · function

```
UE::Editor::InteractiveToolsFramework::Tests::TInteractionTest::Setup::__anonb25b73c60c02(bool bWasClicked)
```

Лямбда AST · строки 328–331

```
327 Захват лямбды — [this, StartTime]
329 Вызывает this->AddInfo(FString::Printf(TEXT("[ ] Click Level Viewport took %f seconds"), FPlatformTime::ToSeconds(FPlatformTime::Cycles64() - StartTime)))
330 Вызывает ASSERT_THAT(IsTrue(bWasClicked, TEXT("Level Viewport wasn't clicked")))
```

<a id="sym-241283"></a>

## UE::Editor::InteractiveToolsFramework::Tests::TInteractionTest::Setup::__anonb25b73c60d02

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkTestUtilities.inl, строка 346 · function

```
UE::Editor::InteractiveToolsFramework::Tests::TInteractionTest::Setup::__anonb25b73c60d02()
```

Лямбда AST · строки 346–350

```
345 Захват лямбды — [this]
347 Вызывает PopulateTestWorld()
348 Вызывает TestWorld->CaptureState()
349 Возвращает true
```

<a id="sym-241284"></a>

## UE::Editor::InteractiveToolsFramework::Tests::TInteractionTest::Setup::__anonb25b73c60e02

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkTestUtilities.inl, строка 361 · function

```
UE::Editor::InteractiveToolsFramework::Tests::TInteractionTest::Setup::__anonb25b73c60e02()
```

Лямбда AST · строки 361–377

```
360 Захват лямбды — [this]
362 Возвращает TAsyncResult<bool>( GetTestRecorder()->BeginOrResume() .Next([](const bool bBeganOrResumed) { if (!bBeganOrResumed) { // This is expected if OBS isn't available return false; } GetTestRecorder()->CreateNamedChapter(TInteractionTest<Derived, AsserterType>::TestRunner->GetTestContext()); return true; }), nullptr, nullptr)
```

<a id="sym-241285"></a>

## UE::Editor::InteractiveToolsFramework::Tests::TInteractionTest::Setup::__anonb25b73c60e02::__anonb25b73c60f02

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkTestUtilities.inl, строка 365 · function

```
UE::Editor::InteractiveToolsFramework::Tests::TInteractionTest::Setup::__anonb25b73c60e02::__anonb25b73c60f02(const bool bBeganOrResumed)
```

Лямбда AST · строки 365–374

```
364 Захват лямбды — []
366 Если (!bBeganOrResumed)
369   Возвращает false
372 Вызывает GetTestRecorder()->CreateNamedChapter(TInteractionTest<Derived, AsserterType>::TestRunner->GetTestContext())
373 Возвращает true
```

<a id="sym-241286"></a>

## UE::Editor::InteractiveToolsFramework::Tests::TInteractionTest::Setup::__anonb25b73c61002

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkTestUtilities.inl, строка 379 · function

```
UE::Editor::InteractiveToolsFramework::Tests::TInteractionTest::Setup::__anonb25b73c61002(const bool)
```

Лямбда AST · строки 379–381

```
378 Захват лямбды — []
379 Пустое тело функции.
```

<a id="sym-241287"></a>

## UE::Editor::InteractiveToolsFramework::Tests::TInteractionTest::TearDown

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkTestUtilities.inl, строка 387 · function

```
void UE::Editor::InteractiveToolsFramework::Tests::TInteractionTest::TearDown()
```

AST · строки 387–398

```
389 Если (CVarRecordScreen.GetValueOnAnyThread())
391   Вызывает GetTestRecorder()->Pause()
394 Если (TestWorld.IsValid())
396   Вызывает TestWorld->RestoreState()
```

<a id="sym-241288"></a>

## UE::Editor::InteractiveToolsFramework::Tests::TInteractionTest::PopulateTestWorld

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkTestUtilities.inl, строка 401 · function

```
void UE::Editor::InteractiveToolsFramework::Tests::TInteractionTest::PopulateTestWorld()
```

Передаёт управление PopulateDefaultTestWorld без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 401–404

```
403 Вызывает PopulateDefaultTestWorld()
```

<a id="sym-241289"></a>

## UE::Editor::InteractiveToolsFramework::Tests::TInteractionTest::PopulateDefaultTestWorld

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkTestUtilities.inl, строка 407 · function

```
void UE::Editor::InteractiveToolsFramework::Tests::TInteractionTest::PopulateDefaultTestWorld()
```

AST · строки 407–455

```
409 Если (ensureAlways(TestWorld.IsValid()))
413   Объявляет — const FVector TestCameraLocation = FVector(246.0f, 363.0f, 109.0f);
414   Объявляет — const FRotator TestCameraRotation = FRotator(-15.0f, -135.0f, 0.0f);
416   Вызывает TestWorld->SetViewportCamera(TestCameraLocation, TestCameraRotation)
421   Объявляет — constexpr float FarDistance = 10000.0f;
422   Объявляет — const FVector TestFogLocation = FVector(FarDistance, FarDistance, FarDistance);
425   Объявляет — const FLinearColor FogInscatteringColor = FLinearColor::White;
428   Объявляет — constexpr float StartDistance = FarDistance;
430   Объявляет — const FName FogActorName("Fog");
431   Объявляет — AExponentialHeightFog* TestFogActor = TestWorld->SpawnActor<AExponentialHeightFog>(FogActorName, FTransform(TestFogLocation));
432   Вызывает ASSERT_THAT(IsNotNull(TestFogActor, TEXT("Failed to spawn exponential height fog actor")))
434   Если (ensureAlways(TestFogActor->GetComponent() != nullptr))
436     Вызывает TestFogActor->GetComponent()->SetFogInscatteringColor(FogInscatteringColor)
437     Вызывает TestFogActor->GetComponent()->SetStartDistance(StartDistance)
440   Вызывает TestWorld->DeselectActor(TestFogActor)
445   Объявляет — const FVector TestActorLocation = FVector(0.0f, 0.0f, 0.0f);
446   Объявляет — const FRotator TestActorRotation = FRotator(30.0f, 0.0f, 0.0f);
448   Объявляет — AStaticMeshActor* TestMeshActor = TestWorld->SpawnCube(NAME_Default, FTransform(TestActorRotation, TestActorLocation));
449   Вызывает ASSERT_THAT(IsNotNull(TestMeshActor, TEXT("Failed to spawn test mesh actor")))
452   Вызывает TestWorld->SelectActor(TestMeshActor)
```

<a id="sym-241290"></a>

## UE::Editor::InteractiveToolsFramework::Tests::TInteractionTest::SetViewportType

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkTestUtilities.inl, строка 458 · function

```
void UE::Editor::InteractiveToolsFramework::Tests::TInteractionTest::SetViewportType(const EViewportType InViewportType)
```

AST · строки 458–465

```
460 Если (FEditorViewportClient* ViewportClient = SharedEnvironment->EditorProvider->GetEditorViewportClient())
462   Объявляет — const ELevelViewportType LevelViewportType = InViewportType == EViewportType::Perspective ? ELevelViewportType::LVT_Perspective : ELevelViewportType::LVT_OrthoXY;
463   Вызывает ViewportClient->SetViewportType(LevelViewportType)
```

<a id="sym-241291"></a>

## UE::Editor::InteractiveToolsFramework::Tests::TInteractionTest::DoClickDrag

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkTestUtilities.inl, строка 475 · function

```
void UE::Editor::InteractiveToolsFramework::Tests::TInteractionTest::DoClickDrag(FTestCommandBuilder & InCommandBuilder,const TArray<FKey> & InModifierKeys,const TArray<EMouseButtons::Type> & InMouseButtons,const FLocator & InStart,const FLocator & InEnd)
```

AST · строки 475–543

```
478 Объявляет — const float DragTime = InEnd.GetEstimatedTime();
479 Объявляет — const float ExtraWaitTime = CVarActionDelay.GetValueOnAnyThread() * 3.0f;
480 Объявляет — const FTimespan Timeout = FTimespan::FromSeconds(FMath::Max(DriverWaitTimeout.GetTotalSeconds(), DragTime + ExtraWaitTime + 1.0f));
482 Вызывает InCommandBuilder .DoAsync<bool>( TEXT("Begin drag sequence"), [this, InStart, InEnd, InModifierKeys, InMouseButtons]() { const TSharedRef<IAsyncDriverSequence> LocalSequence = Driver->CreateSequence(); IAsyncActionSequence& Actions = LocalSequence->Actions(); InStart.AppendToActions(Actions); Actions.Wait(FTimespan::FromSeconds(CVarActionDelay.GetValueOnAnyThread())); return LocalSequence->Perform(); }, Timeout) .template ThenAsync<bool>( TEXT("Perform drag sequence"), [this, InStart, InEnd, InModifierKeys, InMouseButtons]() { const TSharedRef<IAsyncDriverSequence> LocalSequence = Driver->CreateSequence(); IAsyncActionSequence& Actions = LocalSequence->Actions(); // @note: PressChord/ReleaseChord don't work with mouse buttons, so do a manual sequence of presses/releases // Initialize the drag { for (const FKey& ModifierKey : InModifierKeys) { Actions.Press(ModifierKey); } for (const EMouseButtons::Type& MouseButton : InMouseButtons) { Actions.Press(MouseButton); } } // Move to the end location InEnd.AppendToActions(Actions); Actions.Wait(FTimespan::FromSeconds(CVarActionDelay.GetValueOnAnyThread())); // Release the drag { for (const EMouseButtons::Type& MouseButton : InMouseButtons) { Actions.Release(MouseButton); } for (const FKey& ModifierKey : InModifierKeys) { Actions.Release(ModifierKey); } } Actions.Release(EKeys::AnyKey); Actions.Wait(FTimespan::FromSeconds(CVarActionDelay.GetValueOnAnyThread())); return LocalSequence->Perform(); }, Timeout)
```

<a id="sym-241292"></a>

## UE::Editor::InteractiveToolsFramework::Tests::TInteractionTest::DoClickDrag::__anonb25b73c61102

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkTestUtilities.inl, строка 486 · function

```
UE::Editor::InteractiveToolsFramework::Tests::TInteractionTest::DoClickDrag::__anonb25b73c61102()
```

Лямбда AST · строки 486–495

```
485 Захват лямбды — [this, InStart, InEnd, InModifierKeys, InMouseButtons]
487 Объявляет — const TSharedRef<IAsyncDriverSequence> LocalSequence = Driver->CreateSequence();
488 Объявляет — IAsyncActionSequence& Actions = LocalSequence->Actions();
490 Вызывает InStart.AppendToActions(Actions)
492 Вызывает Actions.Wait(FTimespan::FromSeconds(CVarActionDelay.GetValueOnAnyThread()))
494 Возвращает LocalSequence->Perform()
```

<a id="sym-241293"></a>

## UE::Editor::InteractiveToolsFramework::Tests::TInteractionTest::DoClickDrag::__anonb25b73c61202

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkTestUtilities.inl, строка 500 · function

```
UE::Editor::InteractiveToolsFramework::Tests::TInteractionTest::DoClickDrag::__anonb25b73c61202()
```

Лямбда AST · строки 500–541

```
499 Захват лямбды — [this, InStart, InEnd, InModifierKeys, InMouseButtons]
501 Объявляет — const TSharedRef<IAsyncDriverSequence> LocalSequence = Driver->CreateSequence();
502 Объявляет — IAsyncActionSequence& Actions = LocalSequence->Actions();
508 Перебор — for (const FKey& ModifierKey : InModifierKeys)
510   Вызывает Actions.Press(ModifierKey)
513 Перебор — for (const EMouseButtons::Type& MouseButton : InMouseButtons)
515   Вызывает Actions.Press(MouseButton)
520 Вызывает InEnd.AppendToActions(Actions)
522 Вызывает Actions.Wait(FTimespan::FromSeconds(CVarActionDelay.GetValueOnAnyThread()))
526 Перебор — for (const EMouseButtons::Type& MouseButton : InMouseButtons)
528   Вызывает Actions.Release(MouseButton)
531 Перебор — for (const FKey& ModifierKey : InModifierKeys)
533   Вызывает Actions.Release(ModifierKey)
537 Вызывает Actions.Release(EKeys::AnyKey)
538 Вызывает Actions.Wait(FTimespan::FromSeconds(CVarActionDelay.GetValueOnAnyThread()))
540 Возвращает LocalSequence->Perform()
```

<a id="sym-241294"></a>

## UE::Editor::InteractiveToolsFramework::Tests::TInteractionTest::GetTestRecorder

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/InteractiveToolsFrameworkTestUtilities.inl, строка 546 · function

```
TSharedRef<FTestRecorder> UE::Editor::InteractiveToolsFramework::Tests::TInteractionTest::GetTestRecorder()
```

AST · строки 546–559

```
548 Объявляет — static TSharedPtr<FTestRecorder> TestRecorder;
549 Объявляет — static FString CachedTestName;
551 Объявляет — const FString CurrentTestName = TInteractionTest<Derived, AsserterType>::TestRunner->GetTestName();
552 Если (!TestRecorder.IsValid() || CachedTestName != CurrentTestName)
554   Записывает в CachedTestName значение CurrentTestName
555   Записывает в TestRecorder значение MakeShared<FTestRecorder>(CachedTestName)
558 Возвращает TestRecorder.ToSharedRef()
```

<a id="sym-241295"></a>

## OBS::FOBSClient::FMessageHandle::FMessageHandle

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSClient.cpp, строка 22 · function

```
OBS::FOBSClient::FMessageHandle::FMessageHandle(const int32 InRequestId)
```

Границы Ctags · строки 22–27

```
26 Пустое тело функции.
```

<a id="sym-241296"></a>

## OBS::FOBSClient::~FOBSClient

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSClient.cpp, строка 29 · function

```
OBS::FOBSClient::~FOBSClient()
```

Передаёт управление Close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 29–32

```
31 Вызывает Close()
```

<a id="sym-241297"></a>

## OBS::FOBSClient::GetUrl

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSClient.cpp, строка 34 · function

```
FString OBS::FOBSClient::GetUrl() const
```

AST · строки 34–39

```
36 Возвращает FString::Format(TEXT("ws://{0}:{1}"), { Address.ToString(), Port })
```

<a id="sym-241298"></a>

## OBS::FOBSClient::IsConnected

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSClient.cpp, строка 41 · function

```
bool OBS::FOBSClient::IsConnected() const
```

AST · строки 41–44

```
43 Возвращает WebSocket.IsValid() && WebSocket->IsConnected()
```

<a id="sym-241299"></a>

## OBS::FOBSClient::Tick

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSClient.cpp, строка 46 · function

```
void OBS::FOBSClient::Tick(float DeltaTime)
```

AST · строки 46–55

```
49 Если (FPlatformTime::Cycles64() > LastTickTime + MessageWaitTimeoutCycles)
51   Вызывает CleanupMessages(false)
53   Записывает в LastTickTime значение FPlatformTime::Cycles64()
```

<a id="sym-241300"></a>

## OBS::FOBSClient::GetTickableTickType

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSClient.cpp, строка 57 · function

```
ETickableTickType OBS::FOBSClient::GetTickableTickType() const
```

AST · строки 57–60

```
59 Возвращает ETickableTickType::Conditional
```

<a id="sym-241301"></a>

## OBS::FOBSClient::IsTickable

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSClient.cpp, строка 62 · function

```
bool OBS::FOBSClient::IsTickable() const
```

AST · строки 62–65

```
64 Возвращает !(MessageSentDelegateHandles.IsEmpty() && MessageReceivedDelegateHandles.IsEmpty())
```

<a id="sym-241302"></a>

## OBS::FOBSClient::GetStatId

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSClient.cpp, строка 67 · function

```
TStatId OBS::FOBSClient::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FOBSClient, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 67–70

```
69 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FOBSClient, STATGROUP_Tickables)
```

<a id="sym-241303"></a>

## OBS::FOBSClient::GenerateRequestId

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSClient.cpp, строка 72 · function

```
int32 OBS::FOBSClient::GenerateRequestId()
```

AST · строки 72–75

```
74 Возвращает ++RequestIdCounter
```

<a id="sym-241304"></a>

## OBS::FOBSClient::CleanupMessages

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSClient.cpp, строка 77 · function

```
void OBS::FOBSClient::CleanupMessages(const bool bInForceAll)
```

AST · строки 77–127

```
79 Если (MessageSentDelegateHandles.IsEmpty() && MessageReceivedDelegateHandles.IsEmpty())
81   Завершает вызов без значения
84 Объявляет — const uint64 CurrentTime = FPlatformTime::Cycles64();
86 Объявляет — auto TimedOut = [CurrentTime, bInForceAll](const TSharedPtr<FMessageHandle>& InHandle) -> bool { return bInForceAll || (CurrentTime - InHandle->Timestamp) > MessageWaitTimeoutCycles; };
91 Объявляет — TArray<TSharedPtr<FSentMessageHandle>> LocalMessageSentHandles;
92 Объявляет — TArray<TSharedPtr<FReceivedMessageHandle>> LocalMessageReceivedHandles;
95 Объявляет — FScopeLock Lock(&HandleLock);
96 Записывает в LocalMessageSentHandles значение MessageSentDelegateHandles
97 Записывает в LocalMessageReceivedHandles значение MessageReceivedDelegateHandles
100 Вызывает Algo::ForEachIf( LocalMessageSentHandles, TimedOut, [&](const TSharedPtr<FSentMessageHandle>& InHandle) { InHandle->Fail(OnMessageSentDelegate); })
108 Вызывает Algo::ForEachIf( LocalMessageReceivedHandles, TimedOut, [&](const TSharedPtr<FReceivedMessageHandle>& InHandle) { InHandle->Fail(OnMessageReceivedDelegate); })
116 Объявляет — auto TimedOutOrCompleted = [bInForceAll, TimedOut](const TSharedPtr<FMessageHandle>& InHandle) -> bool { return bInForceAll || TimedOut(InHandle) || InHandle->bIsCompleted.load(); };
122 Объявляет — FScopeLock Lock(&HandleLock);
124 Вызывает MessageSentDelegateHandles.RemoveAllSwap(TimedOutOrCompleted)
125 Вызывает MessageReceivedDelegateHandles.RemoveAllSwap(TimedOutOrCompleted)
```

<a id="sym-241305"></a>

## OBS::FOBSClient::CleanupMessages::__anon216e59500102

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSClient.cpp, строка 87 · function

```
bool OBS::FOBSClient::CleanupMessages::__anon216e59500102(const TSharedPtr<FMessageHandle>& InHandle)
```

Лямбда AST · строки 87–89

```
86 Захват лямбды — [CurrentTime, bInForceAll]
88 Возвращает bInForceAll || (CurrentTime - InHandle->Timestamp) > MessageWaitTimeoutCycles
```

<a id="sym-241306"></a>

## OBS::FOBSClient::CleanupMessages::__anon216e59500202

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSClient.cpp, строка 104 · function

```
OBS::FOBSClient::CleanupMessages::__anon216e59500202(const TSharedPtr<FSentMessageHandle>& InHandle)
```

Лямбда AST · строки 104–106

```
103 Захват лямбды — [&]
105 Вызывает InHandle->Fail(OnMessageSentDelegate)
```

<a id="sym-241307"></a>

## OBS::FOBSClient::CleanupMessages::__anon216e59500302

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSClient.cpp, строка 112 · function

```
OBS::FOBSClient::CleanupMessages::__anon216e59500302(const TSharedPtr<FReceivedMessageHandle>& InHandle)
```

Лямбда AST · строки 112–114

```
111 Захват лямбды — [&]
113 Вызывает InHandle->Fail(OnMessageReceivedDelegate)
```

<a id="sym-241308"></a>

## OBS::FOBSClient::CleanupMessages::__anon216e59500402

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSClient.cpp, строка 117 · function

```
bool OBS::FOBSClient::CleanupMessages::__anon216e59500402(const TSharedPtr<FMessageHandle>& InHandle)
```

Лямбда AST · строки 117–119

```
116 Захват лямбды — [bInForceAll, TimedOut]
118 Возвращает bInForceAll || TimedOut(InHandle) || InHandle->bIsCompleted.load()
```

<a id="sym-241309"></a>

## OBS::FOBSClient::GetRecordStatus

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSClient.cpp, строка 129 · function

```
TFuture<TValueOrError<FGetRecordStatusResponse,void>> OBS::FOBSClient::GetRecordStatus()
```

AST · строки 129–142

```
131 Возвращает Send<FGetRecordStatusRequest, TSharedPtr<FJsonObject>>(FGetRecordStatusRequest{}) .Next([](const TValueOrError<TSharedPtr<FJsonObject>, void>& InResponse) -> TValueOrError<FGetRecordStatusResponse, void> { if (InResponse.HasValue()) { FGetRecordStatusResponse Response = FGetRecordStatusResponse::Decode(InResponse.GetValue()); return MakeValue(Response); } return MakeError(); })
```

<a id="sym-241310"></a>

## OBS::FOBSClient::GetRecordStatus::__anon216e59500502

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSClient.cpp, строка 133 · function

```
TValueOrError<FGetRecordStatusResponse,void> OBS::FOBSClient::GetRecordStatus::__anon216e59500502(const TValueOrError<TSharedPtr<FJsonObject>, void>& InResponse)
```

Лямбда AST · строки 133–141

```
132 Захват лямбды — []
134 Если (InResponse.HasValue())
136   Объявляет — FGetRecordStatusResponse Response = FGetRecordStatusResponse::Decode(InResponse.GetValue());
137   Возвращает MakeValue(Response)
140 Возвращает MakeError()
```

<a id="sym-241311"></a>

## OBS::FOBSClient::StartRecord

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSClient.cpp, строка 144 · function

```
TFuture<bool> OBS::FOBSClient::StartRecord()
```

AST · строки 144–147

```
146 Возвращает Send<FStartRecordRequest>(FStartRecordRequest{})
```

<a id="sym-241312"></a>

## OBS::FOBSClient::StopRecord

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSClient.cpp, строка 149 · function

```
TFuture<bool> OBS::FOBSClient::StopRecord()
```

AST · строки 149–152

```
151 Возвращает Send<FStopRecordRequest>(FStopRecordRequest())
```

<a id="sym-241313"></a>

## OBS::FOBSClient::PauseRecord

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSClient.cpp, строка 154 · function

```
TFuture<bool> OBS::FOBSClient::PauseRecord()
```

AST · строки 154–157

```
156 Возвращает Send<FPauseRecordRequest>(FPauseRecordRequest())
```

<a id="sym-241314"></a>

## OBS::FOBSClient::ResumeRecord

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSClient.cpp, строка 159 · function

```
TFuture<bool> OBS::FOBSClient::ResumeRecord()
```

AST · строки 159–162

```
161 Возвращает Send<FResumeRecordRequest>(FResumeRecordRequest())
```

<a id="sym-241315"></a>

## OBS::FOBSClient::GetProfileParameter

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSClient.cpp, строка 164 · function

```
TFuture<TValueOrError<FString,void>> OBS::FOBSClient::GetProfileParameter(const FString & InCategory,const FString & InName)
```

AST · строки 164–179

```
166 Возвращает Send<FGetProfileParameterRequest, TSharedPtr<FJsonObject>>(FGetProfileParameterRequest(InCategory, InName)) .Next([](const TValueOrError<TSharedPtr<FJsonObject>, void>& InResponse) -> TValueOrError<FString, void> { if (InResponse.HasValue()) { FString ParameterValue; InResponse.GetValue()->TryGetStringField(TEXT("parameterValue"), ParameterValue); return MakeValue(ParameterValue); } return MakeError(); })
```

<a id="sym-241316"></a>

## OBS::FOBSClient::GetProfileParameter::__anon216e59500602

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSClient.cpp, строка 168 · function

```
TValueOrError<FString,void> OBS::FOBSClient::GetProfileParameter::__anon216e59500602(const TValueOrError<TSharedPtr<FJsonObject>, void>& InResponse)
```

Лямбда AST · строки 168–178

```
167 Захват лямбды — []
169 Если (InResponse.HasValue())
171   Объявляет — FString ParameterValue;
172   Вызывает InResponse.GetValue()->TryGetStringField(TEXT("parameterValue"), ParameterValue)
174   Возвращает MakeValue(ParameterValue)
177 Возвращает MakeError()
```

<a id="sym-241317"></a>

## OBS::FOBSClient::SetProfileParameter

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSClient.cpp, строка 181 · function

```
TFuture<bool> OBS::FOBSClient::SetProfileParameter(const FString & InCategory,const FString & InName,const FString & InValue)
```

AST · строки 181–184

```
183 Возвращает Send<FSetProfileParameterRequest>(FSetProfileParameterRequest(InCategory, InName, InValue))
```

<a id="sym-241318"></a>

## OBS::FOBSClient::GetProfileParameters

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSClient.cpp, строка 186 · function

```
TFuture<TValueOrError<TArray<FParameter>,void>> OBS::FOBSClient::GetProfileParameters(TConstArrayView<FParameter> InParameters)
```

AST · строки 186–228

```
188 Объявляет — TArray<FGetProfileParameterRequest> Requests;
189 Вызывает Requests.Reserve(InParameters.Num())
191 Вызывает Algo::Transform(InParameters, Requests, [](const FParameter& InParameter) { return FGetProfileParameterRequest(InParameter.Category, InParameter.Name); })
196 Возвращает SendBatch<FGetProfileParameterRequest, TSharedPtr<FJsonObject>>(Requests) .Next([RequestedParameters = TArray<FParameter>(InParameters), Requests](const TValueOrError<TMap<int32, TSharedPtr<FJsonObject>>, void>& InResponse) -> TValueOrError<TArray<FParameter>, void> { if (InResponse.HasValue()) { TArray<FParameter> ResponseParameters; ResponseParameters.Reserve(RequestedParameters.Num()); for (const TPair<int32, TSharedPtr<FJsonObject>>& ResponseObjectPair : InResponse.GetValue()) { const TSharedPtr<FJsonObject>& ResponseObject = ResponseObjectPair.Value; FString ParameterValue; ResponseObject->TryGetStringField(TEXT("parameterValue"), ParameterValue); if (const FGetProfileParameterRequest* FoundRequest = Requests.FindByPredicate( [RequestId = ResponseObjectPair.Key](const FGetProfileParameterRequest& InRequest) { return InRequest.Id == RequestId; })) { FParameter Parameter = FoundRequest->Parameter; Parameter.Value = ParameterValue; ResponseParameters.Emplace(Parameter); } } return MakeValue(ResponseParameters); } return MakeError(); })
```

<a id="sym-241319"></a>

## OBS::FOBSClient::GetProfileParameters::__anon216e59500702

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSClient.cpp, строка 192 · function

```
OBS::FOBSClient::GetProfileParameters::__anon216e59500702(const FParameter& InParameter)
```

Лямбда AST · строки 192–194

```
191 Захват лямбды — []
193 Возвращает FGetProfileParameterRequest(InParameter.Category, InParameter.Name)
```

<a id="sym-241320"></a>

## OBS::FOBSClient::GetProfileParameters::__anon216e59500802

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSClient.cpp, строка 198 · function

```
TValueOrError<TArray<FParameter>,void> OBS::FOBSClient::GetProfileParameters::__anon216e59500802(const TValueOrError<TMap<int32, TSharedPtr<FJsonObject>>, void>& InResponse)
```

Лямбда AST · строки 198–227

```
197 Захват лямбды — [RequestedParameters = TArray<FParameter>(InParameters), Requests]
199 Если (InResponse.HasValue())
201   Объявляет — TArray<FParameter> ResponseParameters;
202   Вызывает ResponseParameters.Reserve(RequestedParameters.Num())
204   Перебор — for (const TPair<int32, TSharedPtr<FJsonObject>>& ResponseObjectPair : InResponse.GetValue())
206     Объявляет — const TSharedPtr<FJsonObject>& ResponseObject = ResponseObjectPair.Value;
208     Объявляет — FString ParameterValue;
209     Вызывает ResponseObject->TryGetStringField(TEXT("parameterValue"), ParameterValue)
211     Если (const FGetProfileParameterRequest* FoundRequest = Requests.FindByPredicate( [RequestId = ResponseObjectPair.Key](const FGetProfileParameterRequest& InRequest) { return InRequest.Id == RequestId; }))
217       Объявляет — FParameter Parameter = FoundRequest->Parameter;
218       Записывает в Parameter.Value значение ParameterValue
219       Вызывает ResponseParameters.Emplace(Parameter)
223   Возвращает MakeValue(ResponseParameters)
226 Возвращает MakeError()
```

<a id="sym-241321"></a>

## OBS::FOBSClient::GetProfileParameters::__anon216e59500802::__anon216e59500902

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSClient.cpp, строка 213 · function

```
OBS::FOBSClient::GetProfileParameters::__anon216e59500802::__anon216e59500902(const FGetProfileParameterRequest& InRequest)
```

Лямбда AST · строки 213–215

```
212 Захват лямбды — [RequestId = ResponseObjectPair.Key]
214 Возвращает InRequest.Id == RequestId
```

<a id="sym-241322"></a>

## OBS::FOBSClient::SetProfileParameters

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSClient.cpp, строка 230 · function

```
TFuture<bool> OBS::FOBSClient::SetProfileParameters(TConstArrayView<FParameter> InParameters)
```

AST · строки 230–241

```
232 Объявляет — TArray<FSetProfileParameterRequest> Requests;
233 Вызывает Requests.Reserve(InParameters.Num())
235 Вызывает Algo::Transform(InParameters, Requests, [](const FParameter& InParameter) { return FSetProfileParameterRequest(InParameter.Category, InParameter.Name, InParameter.Value.Get(FString())); })
240 Возвращает SendBatch<FSetProfileParameterRequest>(Requests)
```

<a id="sym-241323"></a>

## OBS::FOBSClient::SetProfileParameters::__anon216e59500a02

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSClient.cpp, строка 236 · function

```
OBS::FOBSClient::SetProfileParameters::__anon216e59500a02(const FParameter& InParameter)
```

Лямбда AST · строки 236–238

```
235 Захват лямбды — []
237 Возвращает FSetProfileParameterRequest(InParameter.Category, InParameter.Name, InParameter.Value.Get(FString()))
```

<a id="sym-241324"></a>

## OBS::FOBSClient::GetSceneList

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSClient.cpp, строка 243 · function

```
TFuture<TValueOrError<FGetSceneListResponse,void>> OBS::FOBSClient::GetSceneList()
```

AST · строки 243–246

```
245 Возвращает Send<FGetSceneListRequest, FGetSceneListResponse>({})
```

<a id="sym-241325"></a>

## OBS::FOBSClient::CreateScene

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSClient.cpp, строка 248 · function

```
TFuture<TValueOrError<FScene,void>> OBS::FOBSClient::CreateScene(const FString & InSceneName)
```

AST · строки 248–265

```
250 Возвращает Send<FCreateSceneRequest, TSharedPtr<FJsonObject>>(FCreateSceneRequest(InSceneName)) .Next([InSceneName](const TValueOrError<TSharedPtr<FJsonObject>, void>& InResponse) -> TValueOrError<FScene, void> { if (InResponse.HasError()) { return MakeError(); } FScene Scene; Scene.Name = InSceneName; InResponse.GetValue()->TryGetStringField(TEXT("sceneUuid"), Scene.UniqueId); return MakeValue(Scene); })
```

<a id="sym-241326"></a>

## OBS::FOBSClient::CreateScene::__anon216e59500b02

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSClient.cpp, строка 252 · function

```
TValueOrError<FScene,void> OBS::FOBSClient::CreateScene::__anon216e59500b02(const TValueOrError<TSharedPtr<FJsonObject>, void>& InResponse)
```

Лямбда AST · строки 252–264

```
251 Захват лямбды — [InSceneName]
253 Если (InResponse.HasError())
255   Возвращает MakeError()
258 Объявляет — FScene Scene;
259 Записывает в Scene.Name значение InSceneName
261 Вызывает InResponse.GetValue()->TryGetStringField(TEXT("sceneUuid"), Scene.UniqueId)
263 Возвращает MakeValue(Scene)
```

<a id="sym-241327"></a>

## OBS::FOBSClient::GetCurrentProgramScene

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSClient.cpp, строка 267 · function

```
TFuture<TValueOrError<FScene,void>> OBS::FOBSClient::GetCurrentProgramScene()
```

AST · строки 267–284

```
269 Возвращает Send<FGetCurrentProgramSceneRequest, TSharedPtr<FJsonObject>>(FGetCurrentProgramSceneRequest()) .Next([](const TValueOrError<TSharedPtr<FJsonObject>, void>& InResponse) -> TValueOrError<FScene, void> { if (InResponse.HasError()) { return MakeError(); } FScene Scene; InResponse.GetValue()->TryGetStringField(TEXT("sceneName"), Scene.Name); InResponse.GetValue()->TryGetStringField(TEXT("sceneUuid"), Scene.UniqueId); return MakeValue(Scene); })
```

<a id="sym-241328"></a>

## OBS::FOBSClient::GetCurrentProgramScene::__anon216e59500c02

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSClient.cpp, строка 271 · function

```
TValueOrError<FScene,void> OBS::FOBSClient::GetCurrentProgramScene::__anon216e59500c02(const TValueOrError<TSharedPtr<FJsonObject>, void>& InResponse)
```

Лямбда AST · строки 271–283

```
270 Захват лямбды — []
272 Если (InResponse.HasError())
274   Возвращает MakeError()
277 Объявляет — FScene Scene;
279 Вызывает InResponse.GetValue()->TryGetStringField(TEXT("sceneName"), Scene.Name)
280 Вызывает InResponse.GetValue()->TryGetStringField(TEXT("sceneUuid"), Scene.UniqueId)
282 Возвращает MakeValue(Scene)
```

<a id="sym-241329"></a>

## OBS::FOBSClient::SetCurrentProgramScene

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSClient.cpp, строка 286 · function

```
TFuture<bool> OBS::FOBSClient::SetCurrentProgramScene(const FScene & InScene)
```

AST · строки 286–289

```
288 Возвращает Send<FSetCurrentProgramSceneRequest>(FSetCurrentProgramSceneRequest(InScene))
```

<a id="sym-241330"></a>

## OBS::FOBSClient::GetSceneItemList

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSClient.cpp, строка 291 · function

```
TFuture<TValueOrError<TArray<FSceneItem>,void>> OBS::FOBSClient::GetSceneItemList(const FScene & InScene)
```

AST · строки 291–316

```
293 Возвращает Send<FGetSceneItemListRequest, TSharedPtr<FJsonObject>>(FGetSceneItemListRequest(InScene)) .Next([](const TValueOrError<TSharedPtr<FJsonObject>, void>& InResponse) -> TValueOrError<TArray<FSceneItem>, void> { if (InResponse.HasError()) { return MakeError(); } TArray<FSceneItem> SceneItems; const TArray<TSharedPtr<FJsonValue>>* ResponseItems; if (InResponse.GetValue()->TryGetArrayField(TEXT("sceneItems"), ResponseItems)) { SceneItems.Reserve(ResponseItems->Num()); for (const TSharedPtr<FJsonValue>& ResponseItem : *ResponseItems) { FSceneItem SceneItem = FSceneItem::Decode(ResponseItem->AsObject()); SceneItems.Emplace(SceneItem); } } return MakeValue(SceneItems); })
```

<a id="sym-241331"></a>

## OBS::FOBSClient::GetSceneItemList::__anon216e59500d02

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSClient.cpp, строка 295 · function

```
TValueOrError<TArray<FSceneItem>,void> OBS::FOBSClient::GetSceneItemList::__anon216e59500d02(const TValueOrError<TSharedPtr<FJsonObject>, void>& InResponse)
```

Лямбда AST · строки 295–315

```
294 Захват лямбды — []
296 Если (InResponse.HasError())
298   Возвращает MakeError()
301 Объявляет — TArray<FSceneItem> SceneItems;
303 Объявляет — const TArray<TSharedPtr<FJsonValue>>* ResponseItems;
304 Если (InResponse.GetValue()->TryGetArrayField(TEXT("sceneItems"), ResponseItems))
306   Вызывает SceneItems.Reserve(ResponseItems->Num())
307   Перебор — for (const TSharedPtr<FJsonValue>& ResponseItem : *ResponseItems)
309     Объявляет — FSceneItem SceneItem = FSceneItem::Decode(ResponseItem->AsObject());
310     Вызывает SceneItems.Emplace(SceneItem)
314 Возвращает MakeValue(SceneItems)
```

<a id="sym-241332"></a>

## OBS::FOBSClient::GetInputList

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSClient.cpp, строка 318 · function

```
TFuture<TValueOrError<TArray<TSharedPtr<FJsonObject>>,void>> OBS::FOBSClient::GetInputList(const FString & InInputKind)
```

AST · строки 318–343

```
320 Возвращает Send<FGetInputListRequest, TSharedPtr<FJsonObject>>(FGetInputListRequest(InInputKind)) .Next([](const TValueOrError<TSharedPtr<FJsonObject>, void>& InResponse) -> TValueOrError<TArray<TSharedPtr<FJsonObject>>, void> { if (InResponse.HasError()) { return MakeError(); } const TArray<TSharedPtr<FJsonValue>>* InputItems; if (InResponse.GetValue()->TryGetArrayField(TEXT("inputs"), InputItems)) { TArray<TSharedPtr<FJsonObject>> InputItemsArray; InputItemsArray.Reserve(InputItems->Num()); for (const TSharedPtr<FJsonValue>& InputItem : *InputItems) { InputItemsArray.Emplace(InputItem->AsObject()); } return MakeValue(InputItemsArray); } return MakeError(); })
```

<a id="sym-241333"></a>

## OBS::FOBSClient::GetInputList::__anon216e59500e02

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSClient.cpp, строка 322 · function

```
TValueOrError<TArray<TSharedPtr<FJsonObject>>,void> OBS::FOBSClient::GetInputList::__anon216e59500e02(const TValueOrError<TSharedPtr<FJsonObject>, void>& InResponse)
```

Лямбда AST · строки 322–342

```
321 Захват лямбды — []
323 Если (InResponse.HasError())
325   Возвращает MakeError()
328 Объявляет — const TArray<TSharedPtr<FJsonValue>>* InputItems;
329 Если (InResponse.GetValue()->TryGetArrayField(TEXT("inputs"), InputItems))
331   Объявляет — TArray<TSharedPtr<FJsonObject>> InputItemsArray;
332   Вызывает InputItemsArray.Reserve(InputItems->Num())
333   Перебор — for (const TSharedPtr<FJsonValue>& InputItem : *InputItems)
335     Вызывает InputItemsArray.Emplace(InputItem->AsObject())
338   Возвращает MakeValue(InputItemsArray)
341 Возвращает MakeError()
```

<a id="sym-241334"></a>

## OBS::FOBSClient::GetInputSettings

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSClient.cpp, строка 345 · function

```
TFuture<TValueOrError<TSharedPtr<FJsonObject>,void>> OBS::FOBSClient::GetInputSettings(const FString & InInputName,const FString & InInputUniqueId)
```

AST · строки 345–357

```
347 Возвращает Send<FGetInputSettingsRequest, TSharedPtr<FJsonObject>>(FGetInputSettingsRequest(InInputName, InInputUniqueId)) .Next([](const TValueOrError<TSharedPtr<FJsonObject>, void>& InResponse) -> TValueOrError<TSharedPtr<FJsonObject>, void> { if (InResponse.HasError()) { return MakeError(); } return MakeValue(InResponse.GetValue()); })
```

<a id="sym-241335"></a>

## OBS::FOBSClient::GetInputSettings::__anon216e59500f02

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSClient.cpp, строка 349 · function

```
TValueOrError<TSharedPtr<FJsonObject>,void> OBS::FOBSClient::GetInputSettings::__anon216e59500f02(const TValueOrError<TSharedPtr<FJsonObject>, void>& InResponse)
```

Лямбда AST · строки 349–356

```
348 Захват лямбды — []
350 Если (InResponse.HasError())
352   Возвращает MakeError()
355 Возвращает MakeValue(InResponse.GetValue())
```

<a id="sym-241336"></a>

## OBS::FOBSClient::SetInputSettings

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSClient.cpp, строка 359 · function

```
TFuture<bool> OBS::FOBSClient::SetInputSettings(const FString & InInputName,const FString & InInputUniqueId,const TSharedPtr<FJsonObject> & InInputSettings)
```

AST · строки 359–366

```
361 Возвращает Send<FSetInputSettingsRequest, void>(FSetInputSettingsRequest(InInputName, InInputUniqueId, InInputSettings)) .Next([](const TValueOrError<void, void>& InResponse) { return !InResponse.HasError(); })
```

<a id="sym-241337"></a>

## OBS::FOBSClient::SetInputSettings::__anon216e59501002

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSClient.cpp, строка 363 · function

```
OBS::FOBSClient::SetInputSettings::__anon216e59501002(const TValueOrError<void, void>& InResponse)
```

Лямбда AST · строки 363–365

```
362 Захват лямбды — []
364 Возвращает !InResponse.HasError()
```

<a id="sym-241338"></a>

## OBS::FOBSClient::GetInputDefaultSettings

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSClient.cpp, строка 368 · function

```
TFuture<TValueOrError<TSharedPtr<FJsonObject>,void>> OBS::FOBSClient::GetInputDefaultSettings(const FString & InInputKind)
```

AST · строки 368–380

```
370 Возвращает Send<FGetInputDefaultSettingsRequest, TSharedPtr<FJsonObject>>(FGetInputDefaultSettingsRequest(InInputKind)) .Next([](const TValueOrError<TSharedPtr<FJsonObject>, void>& InResponse) -> TValueOrError<TSharedPtr<FJsonObject>, void> { if (InResponse.HasError()) { return MakeError(); } return MakeValue(InResponse.GetValue()); })
```

<a id="sym-241339"></a>

## OBS::FOBSClient::GetInputDefaultSettings::__anon216e59501102

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSClient.cpp, строка 372 · function

```
TValueOrError<TSharedPtr<FJsonObject>,void> OBS::FOBSClient::GetInputDefaultSettings::__anon216e59501102(const TValueOrError<TSharedPtr<FJsonObject>, void>& InResponse)
```

Лямбда AST · строки 372–379

```
371 Захват лямбды — []
373 Если (InResponse.HasError())
375   Возвращает MakeError()
378 Возвращает MakeValue(InResponse.GetValue())
```

<a id="sym-241340"></a>

## OBS::FOBSClient::CreateInput

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSClient.cpp, строка 382 · function

```
TFuture<TValueOrError<FSceneItem,void>> OBS::FOBSClient::CreateInput(const FScene & InScene,const FString & InInputName,const FString & InInputKind,const TSharedPtr<FJsonObject> & InInputSettings,const bool bIsSceneItemEnabled)
```

AST · строки 382–399

```
389 Возвращает Send<FCreateInputRequest, FSceneItem>(FCreateInputRequest(InScene, InInputName, InInputKind, InInputSettings, bIsSceneItemEnabled)) .Next([](const TValueOrError<FSceneItem, void>& InResponse) -> TValueOrError<FSceneItem, void> { if (InResponse.HasError()) { return MakeError(); } return MakeValue(InResponse.GetValue()); })
```

<a id="sym-241341"></a>

## OBS::FOBSClient::CreateInput::__anon216e59501202

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSClient.cpp, строка 391 · function

```
TValueOrError<FSceneItem,void> OBS::FOBSClient::CreateInput::__anon216e59501202(const TValueOrError<FSceneItem, void>& InResponse)
```

Лямбда AST · строки 391–398

```
390 Захват лямбды — []
392 Если (InResponse.HasError())
394   Возвращает MakeError()
397 Возвращает MakeValue(InResponse.GetValue())
```

<a id="sym-241342"></a>

## OBS::FOBSClient::SetSceneItemTransform

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSClient.cpp, строка 401 · function

```
TFuture<bool> OBS::FOBSClient::SetSceneItemTransform(const FScene & InScene,const FSceneItem & InSceneItem,const FSceneItem::FSceneItemTransform & InTransform)
```

AST · строки 401–408

```
403 Возвращает Send<FSetSceneItemTransformRequest, void>(FSetSceneItemTransformRequest(InScene, InSceneItem, InTransform)) .Next([](const TValueOrError<void, void>& InResponse) { return !InResponse.HasError(); })
```

<a id="sym-241343"></a>

## OBS::FOBSClient::SetSceneItemTransform::__anon216e59501302

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSClient.cpp, строка 405 · function

```
OBS::FOBSClient::SetSceneItemTransform::__anon216e59501302(const TValueOrError<void, void>& InResponse)
```

Лямбда AST · строки 405–407

```
404 Захват лямбды — []
406 Возвращает !InResponse.HasError()
```

<a id="sym-241344"></a>

## OBS::FOBSClient::CreateRecordChapter

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSClient.cpp, строка 410 · function

```
TFuture<bool> OBS::FOBSClient::CreateRecordChapter(const FString & InChapterName)
```

AST · строки 410–413

```
412 Возвращает Send<FCreateRecordChapterRequest>(FCreateRecordChapterRequest(InChapterName))
```

<a id="sym-241345"></a>

## OBS::FOBSClient::Connect

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSClient.cpp, строка 415 · function

```
TFuture<bool> OBS::FOBSClient::Connect()
```

AST · строки 415–587

```
417 Если (IsConnected())
420   Возвращает MakeFulfilledPromise<bool>(true).GetFuture()
423 Если (bIsConnecting)
425   Вызывает UE_LOGF(LogOBSClient, Warning, "Already connecting to %ls", *GetUrl())
426   Возвращает MakeFulfilledPromise<bool>(false).GetFuture()
429 Вызывает bIsConnecting.store(true)
431 Объявляет — TSharedPtr<TPromise<bool>> ConnectPromise = MakeShared<TPromise<bool>>();
432 Если (!WebSocket.IsValid())
434   Записывает в WebSocket значение FWebSocketsModule::Get().CreateWebSocket(GetUrl())
436   Вызывает WebSocket->OnConnected().AddLambda([WeakThis = AsWeak()]() { if (const TSharedPtr<FOBSClient> StrongThis = WeakThis.Pin()) { StrongThis->OnConnectedDelegate.Broadcast(); } })
444   Вызывает WebSocket->OnConnectionError().AddLambda([WeakThis = AsWeak()](const FString& InError) { if (const TSharedPtr<FOBSClient> StrongThis = WeakThis.Pin()) { StrongThis->OnConnectionErrorDelegate.Broadcast(InError); } })
452   Вызывает WebSocket->OnMessageSent().AddLambda([WeakThis = AsWeak()](const FString& InMessage) { if (const TSharedPtr<FOBSClient> StrongThis = WeakThis.Pin()) { StrongThis->OnMessageSentDelegate.Broadcast(InMessage); } })
460   Вызывает WebSocket->OnMessage().AddLambda([WeakThis = AsWeak()](const FString& InMessage) { if (const TSharedPtr<FOBSClient> StrongThis = WeakThis.Pin()) { StrongThis->OnMessageReceivedDelegate.Broadcast(InMessage); } })
469 Если (!WebSocket->IsConnected())
471   Операция — struct FConnectionHandles { FCriticalSection Lock; FDelegateHandle ConnectedHandle; FDelegateHandle ConnectionErrorHandle; }
479   Объявляет — TSharedRef<FConnectionHandles> ConnectionHandles = MakeShared<FConnectionHandles>();
483   Объявляет — const FDelegateHandle ErrorHandle = OnConnectionErrorDelegate.AddLambda( [WeakThis = AsWeak(), ConnectPromise, ConnectionHandles](const FString& InError) { FDelegateHandle LocalErrorHandle; FDelegateHandle LocalConnectedHandle; { FScopeLock Lock(&ConnectionHandles->Lock); LocalErrorHandle = ConnectionHandles->ConnectionErrorHandle; LocalConnectedHandle = ConnectionHandles->ConnectedHandle; } if (const TSharedPtr<FOBSClient> StrongThis = WeakThis.Pin()) { ConnectPromise->SetValue(false); StrongThis->bIsConnecting.store(false); if (LocalErrorHandle.IsValid()) { StrongThis->OnConnectionErrorDelegate.Remove(LocalErrorHandle); } if (LocalConnectedHandle.IsValid()) { StrongThis->OnConnectedDelegate.Remove(LocalConnectedHandle); } } });
512   Объявляет — FScopeLock Lock(&ConnectionHandles->Lock);
513   Записывает в ConnectionHandles->ConnectionErrorHandle значение ErrorHandle
519   Объявляет — const FDelegateHandle ConnectedHandle = OnConnectedDelegate.AddLambda( [WeakThis = AsWeak(), ConnectPromise, ConnectionHandles]() { FDelegateHandle LocalErrorHandle; FDelegateHandle LocalConnectedHandle; { FScopeLock Lock(&ConnectionHandles->Lock); LocalErrorHandle = ConnectionHandles->ConnectionErrorHandle; LocalConnectedHandle = ConnectionHandles->ConnectedHandle; } if (const TSharedPtr<FOBSClient> StrongThis = WeakThis.Pin()) { StrongThis->WhenMessageReceived(EOperationCode::Identified) .Next([WeakThis, ConnectPromise](const TValueOrError<TSharedPtr<FJsonObject>, void>& InMessage) { const TSharedPtr<FOBSClient> StrongerThis = WeakThis.Pin(); if (!StrongerThis.IsValid() || InMessage.HasError()) { ConnectPromise->SetValue(false); return; } ConnectPromise->SetValue(true); StrongerThis->bIsConnecting.store(false); }); StrongThis->WhenMessageReceived(EOperationCode::Hello) .Next([WeakThis, ConnectPromise](const TValueOrError<TSharedPtr<FJsonObject>, void>& InMessage) { const TSharedPtr<FOBSClient> StrongerThis = WeakThis.Pin(); if (!StrongerThis.IsValid() || InMessage.HasError()) { ConnectPromise->SetValue(false); return; } StrongerThis->Send<FIdentifyRequest>({}); }); if (LocalConnectedHandle.IsValid()) { StrongThis->OnConnectedDelegate.Remove(LocalConnectedHandle); } if (LocalErrorHandle.IsValid()) { StrongThis->OnConnectionErrorDelegate.Remove(LocalErrorHandle); } } });
573   Объявляет — FScopeLock Lock(&ConnectionHandles->Lock);
574   Записывает в ConnectionHandles->ConnectedHandle значение ConnectedHandle
578   Вызывает WebSocket->Connect()
580 Иначе
582   Вызывает ConnectPromise->SetValue(true)
583   Вызывает bIsConnecting.store(false)
586 Возвращает ConnectPromise->GetFuture()
```

<a id="sym-241346"></a>

## OBS::FOBSClient::Connect::__anon216e59501402

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSClient.cpp, строка 437 · function

```
OBS::FOBSClient::Connect::__anon216e59501402()
```

Лямбда AST · строки 437–442

```
436 Захват лямбды — [WeakThis = AsWeak()]
438 Если (const TSharedPtr<FOBSClient> StrongThis = WeakThis.Pin())
440   Вызывает StrongThis->OnConnectedDelegate.Broadcast()
```

<a id="sym-241347"></a>

## OBS::FOBSClient::Connect::__anon216e59501502

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSClient.cpp, строка 445 · function

```
OBS::FOBSClient::Connect::__anon216e59501502(const FString& InError)
```

Лямбда AST · строки 445–450

```
444 Захват лямбды — [WeakThis = AsWeak()]
446 Если (const TSharedPtr<FOBSClient> StrongThis = WeakThis.Pin())
448   Вызывает StrongThis->OnConnectionErrorDelegate.Broadcast(InError)
```

<a id="sym-241348"></a>

## OBS::FOBSClient::Connect::__anon216e59501602

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSClient.cpp, строка 453 · function

```
OBS::FOBSClient::Connect::__anon216e59501602(const FString& InMessage)
```

Лямбда AST · строки 453–458

```
452 Захват лямбды — [WeakThis = AsWeak()]
454 Если (const TSharedPtr<FOBSClient> StrongThis = WeakThis.Pin())
456   Вызывает StrongThis->OnMessageSentDelegate.Broadcast(InMessage)
```

<a id="sym-241349"></a>

## OBS::FOBSClient::Connect::__anon216e59501702

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSClient.cpp, строка 461 · function

```
OBS::FOBSClient::Connect::__anon216e59501702(const FString& InMessage)
```

Лямбда AST · строки 461–466

```
460 Захват лямбды — [WeakThis = AsWeak()]
462 Если (const TSharedPtr<FOBSClient> StrongThis = WeakThis.Pin())
464   Вызывает StrongThis->OnMessageReceivedDelegate.Broadcast(InMessage)
```

<a id="sym-241350"></a>

## OBS::FOBSClient::Connect::__anon216e59501802

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSClient.cpp, строка 485 · function

```
OBS::FOBSClient::Connect::__anon216e59501802(const FString& InError)
```

Лямбда AST · строки 485–509

```
484 Захват лямбды — [WeakThis = AsWeak(), ConnectPromise, ConnectionHandles]
486 Объявляет — FDelegateHandle LocalErrorHandle;
487 Объявляет — FDelegateHandle LocalConnectedHandle;
490 Объявляет — FScopeLock Lock(&ConnectionHandles->Lock);
491 Записывает в LocalErrorHandle значение ConnectionHandles->ConnectionErrorHandle
492 Записывает в LocalConnectedHandle значение ConnectionHandles->ConnectedHandle
495 Если (const TSharedPtr<FOBSClient> StrongThis = WeakThis.Pin())
497   Вызывает ConnectPromise->SetValue(false)
498   Вызывает StrongThis->bIsConnecting.store(false)
500   Если (LocalErrorHandle.IsValid())
502     Вызывает StrongThis->OnConnectionErrorDelegate.Remove(LocalErrorHandle)
504   Если (LocalConnectedHandle.IsValid())
506     Вызывает StrongThis->OnConnectedDelegate.Remove(LocalConnectedHandle)
```

<a id="sym-241351"></a>

## OBS::FOBSClient::Connect::__anon216e59501902

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSClient.cpp, строка 521 · function

```
OBS::FOBSClient::Connect::__anon216e59501902()
```

Лямбда AST · строки 521–570

```
520 Захват лямбды — [WeakThis = AsWeak(), ConnectPromise, ConnectionHandles]
522 Объявляет — FDelegateHandle LocalErrorHandle;
523 Объявляет — FDelegateHandle LocalConnectedHandle;
526 Объявляет — FScopeLock Lock(&ConnectionHandles->Lock);
527 Записывает в LocalErrorHandle значение ConnectionHandles->ConnectionErrorHandle
528 Записывает в LocalConnectedHandle значение ConnectionHandles->ConnectedHandle
531 Если (const TSharedPtr<FOBSClient> StrongThis = WeakThis.Pin())
533   Вызывает StrongThis->WhenMessageReceived(EOperationCode::Identified) .Next([WeakThis, ConnectPromise](const TValueOrError<TSharedPtr<FJsonObject>, void>& InMessage) { const TSharedPtr<FOBSClient> StrongerThis = WeakThis.Pin(); if (!StrongerThis.IsValid() || InMessage.HasError()) { ConnectPromise->SetValue(false); return; } ConnectPromise->SetValue(true); StrongerThis->bIsConnecting.store(false); })
547   Вызывает StrongThis->WhenMessageReceived(EOperationCode::Hello) .Next([WeakThis, ConnectPromise](const TValueOrError<TSharedPtr<FJsonObject>, void>& InMessage) { const TSharedPtr<FOBSClient> StrongerThis = WeakThis.Pin(); if (!StrongerThis.IsValid() || InMessage.HasError()) { ConnectPromise->SetValue(false); return; } StrongerThis->Send<FIdentifyRequest>({}); })
560   Если (LocalConnectedHandle.IsValid())
562     Вызывает StrongThis->OnConnectedDelegate.Remove(LocalConnectedHandle)
565   Если (LocalErrorHandle.IsValid())
567     Вызывает StrongThis->OnConnectionErrorDelegate.Remove(LocalErrorHandle)
```

<a id="sym-241352"></a>

## OBS::FOBSClient::Connect::__anon216e59501902::__anon216e59501a02

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSClient.cpp, строка 535 · function

```
OBS::FOBSClient::Connect::__anon216e59501902::__anon216e59501a02(const TValueOrError<TSharedPtr<FJsonObject>, void>& InMessage)
```

Лямбда AST · строки 535–545

```
534 Захват лямбды — [WeakThis, ConnectPromise]
536 Объявляет — const TSharedPtr<FOBSClient> StrongerThis = WeakThis.Pin();
537 Если (!StrongerThis.IsValid() || InMessage.HasError())
539   Вызывает ConnectPromise->SetValue(false)
540   Завершает вызов без значения
543 Вызывает ConnectPromise->SetValue(true)
544 Вызывает StrongerThis->bIsConnecting.store(false)
```

<a id="sym-241353"></a>

## OBS::FOBSClient::Connect::__anon216e59501902::__anon216e59501b02

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSClient.cpp, строка 549 · function

```
OBS::FOBSClient::Connect::__anon216e59501902::__anon216e59501b02(const TValueOrError<TSharedPtr<FJsonObject>, void>& InMessage)
```

Лямбда AST · строки 549–558

```
548 Захват лямбды — [WeakThis, ConnectPromise]
550 Объявляет — const TSharedPtr<FOBSClient> StrongerThis = WeakThis.Pin();
551 Если (!StrongerThis.IsValid() || InMessage.HasError())
553   Вызывает ConnectPromise->SetValue(false)
554   Завершает вызов без значения
557 Вызывает StrongerThis->Send<FIdentifyRequest>({})
```

<a id="sym-241354"></a>

## OBS::FOBSClient::Close

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSClient.cpp, строка 589 · function

```
bool OBS::FOBSClient::Close()
```

AST · строки 589–606

```
591 Объявляет — bool bClosed = false;
592 Если (WebSocket.IsValid())
594   Если (WebSocket->IsConnected())
596     Вызывает CleanupMessages(true)
597     Вызывает WebSocket->Close()
598     Вызывает bIsConnecting.store(false)
599     Записывает в bClosed значение true
602   Вызывает WebSocket.Reset()
605 Возвращает bClosed
```

<a id="sym-241355"></a>

## OBS::FOBSClient::WhenMessageSent

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSClient.cpp, строка 608 · function

```
TFuture<bool> OBS::FOBSClient::WhenMessageSent(const EOperationCode InOperationCode,const int32 InRequestId)
```

AST · строки 608–666

```
610 Если (!WebSocket.IsValid() || !WebSocket->IsConnected())
612   Возвращает MakeFulfilledPromise<bool>(false).GetFuture()
615 Объявляет — TSharedPtr<FSentMessageHandle> MessageHandle = nullptr;
618 Объявляет — FScopeLock Lock(&HandleLock);
619 Записывает в MessageHandle значение MessageSentDelegateHandles.Emplace_GetRef(MakeShared<FSentMessageHandle>(InRequestId))
622 Записывает в *MessageHandle->DelegateHandle значение OnMessageSentDelegate.AddLambda ([WeakThis = AsWeak(), MessageHandle, InOperationCode, InRequestId](const FString& InMessage) { if (const TSharedPtr<FOBSClient> StrongThis = WeakThis.Pin()) { const TSharedPtr<FJsonObject> SentMessageObject = StringToJson(InMessage); if (SentMessageObject.IsValid()) { int32 SentOperationCode = INDEX_NONE; if (SentMessageObject->TryGetNumberField(TEXT("op"), SentOperationCode)) { if (SentOperationCode != static_cast<uint8>(InOperationCode)) { return; // Doesn't match, keep listening
						}
						// The op code can sometimes be enough to identify the message
						else if (InRequestId == INDEX_NONE)
						{
							MessageHandle->Complete(StrongThis->OnMessageSentDelegate, true);
							StrongThis->CleanupMessages();
							return;
						}
					}

					const TSharedPtr<FJsonObject>* DataJsonObject;
					if (SentMessageObject->TryGetObjectField(TEXT("d"), DataJsonObject))
					{
						int32 SentRequestId = INDEX_NONE;
						if ((*DataJsonObject)->TryGetNumberField(TEXT("requestId"), SentRequestId))
						{
							if (SentRequestId == InRequestId)
							{
								MessageHandle->Complete(StrongThis->OnMessageSentDelegate, true);
								StrongThis->CleanupMessages();
							}
						}
					}

					// Doesn't match, keep listening } } })
665 Возвращает MessageHandle->Promise->GetFuture()
```

<a id="sym-241356"></a>

## OBS::FOBSClient::WhenMessageSent::__anon216e59501c02

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSClient.cpp, строка 624 · function

```
OBS::FOBSClient::WhenMessageSent::__anon216e59501c02(const FString& InMessage)
```

Лямбда AST · строки 624–663

```
623 Захват лямбды — [WeakThis = AsWeak(), MessageHandle, InOperationCode, InRequestId]
625 Если (const TSharedPtr<FOBSClient> StrongThis = WeakThis.Pin())
627   Объявляет — const TSharedPtr<FJsonObject> SentMessageObject = StringToJson(InMessage);
628   Если (SentMessageObject.IsValid())
630     Объявляет — int32 SentOperationCode = INDEX_NONE;
631     Если (SentMessageObject->TryGetNumberField(TEXT("op"), SentOperationCode))
633       Если (SentOperationCode != static_cast<uint8>(InOperationCode))
635         Завершает вызов без значения
638       Иначе
638         Если (InRequestId == INDEX_NONE)
640           Вызывает MessageHandle->Complete(StrongThis->OnMessageSentDelegate, true)
641           Вызывает StrongThis->CleanupMessages()
642           Завершает вызов без значения
646     Объявляет — const TSharedPtr<FJsonObject>* DataJsonObject;
647     Если (SentMessageObject->TryGetObjectField(TEXT("d"), DataJsonObject))
649       Объявляет — int32 SentRequestId = INDEX_NONE;
650       Если ((*DataJsonObject)->TryGetNumberField(TEXT("requestId"), SentRequestId))
652         Если (SentRequestId == InRequestId)
654           Вызывает MessageHandle->Complete(StrongThis->OnMessageSentDelegate, true)
655           Вызывает StrongThis->CleanupMessages()
```

<a id="sym-241357"></a>

## OBS::FOBSClient::WhenMessageReceived

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSClient.cpp, строка 668 · function

```
TFuture<TValueOrError<TSharedPtr<FJsonObject>,void>> OBS::FOBSClient::WhenMessageReceived(const EOperationCode InOperationCode)
```

AST · строки 668–681

```
670 Возвращает WhenMessageReceivedInternal( [InOperationCode](const TSharedPtr<FJsonObject>& InMessageObject) -> bool { int32 ReceivedOperationCode = INDEX_NONE; if (InMessageObject->TryGetNumberField(TEXT("op"), ReceivedOperationCode)) { return ReceivedOperationCode == static_cast<uint8>(InOperationCode); } return false; })
```

<a id="sym-241358"></a>

## OBS::FOBSClient::WhenMessageReceived::__anon216e59501d02

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSClient.cpp, строка 672 · function

```
bool OBS::FOBSClient::WhenMessageReceived::__anon216e59501d02(const TSharedPtr<FJsonObject>& InMessageObject)
```

Лямбда AST · строки 672–680

```
671 Захват лямбды — [InOperationCode]
673 Объявляет — int32 ReceivedOperationCode = INDEX_NONE;
674 Если (InMessageObject->TryGetNumberField(TEXT("op"), ReceivedOperationCode))
676   Возвращает ReceivedOperationCode == static_cast<uint8>(InOperationCode)
679 Возвращает false
```

<a id="sym-241359"></a>

## OBS::FOBSClient::WhenMessageReceived

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSClient.cpp, строка 683 · function

```
TFuture<TValueOrError<TSharedPtr<FJsonObject>,void>> OBS::FOBSClient::WhenMessageReceived(const EOperationCode InOperationCode,const int32 InRequestId)
```

AST · строки 683–709

```
685 Возвращает WhenMessageReceivedInternal( [InOperationCode, InRequestId](const TSharedPtr<FJsonObject>& InMessageObject) -> bool { int32 ReceivedOperationCode = INDEX_NONE; if (InMessageObject->TryGetNumberField(TEXT("op"), ReceivedOperationCode)) { if (ReceivedOperationCode != static_cast<uint8>(InOperationCode)) { return false; } } const TSharedPtr<FJsonObject>* DataJsonObject; if (InMessageObject->TryGetObjectField(TEXT("d"), DataJsonObject)) { int32 ReceivedRequestId = INDEX_NONE; if ((*DataJsonObject)->TryGetNumberField(TEXT("requestId"), ReceivedRequestId)) { return ReceivedRequestId == InRequestId; } } return false; })
```

<a id="sym-241360"></a>

## OBS::FOBSClient::WhenMessageReceived::__anon216e59501e02

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSClient.cpp, строка 687 · function

```
bool OBS::FOBSClient::WhenMessageReceived::__anon216e59501e02(const TSharedPtr<FJsonObject>& InMessageObject)
```

Лямбда AST · строки 687–708

```
686 Захват лямбды — [InOperationCode, InRequestId]
688 Объявляет — int32 ReceivedOperationCode = INDEX_NONE;
689 Если (InMessageObject->TryGetNumberField(TEXT("op"), ReceivedOperationCode))
691   Если (ReceivedOperationCode != static_cast<uint8>(InOperationCode))
693     Возвращает false
697 Объявляет — const TSharedPtr<FJsonObject>* DataJsonObject;
698 Если (InMessageObject->TryGetObjectField(TEXT("d"), DataJsonObject))
700   Объявляет — int32 ReceivedRequestId = INDEX_NONE;
701   Если ((*DataJsonObject)->TryGetNumberField(TEXT("requestId"), ReceivedRequestId))
703     Возвращает ReceivedRequestId == InRequestId
707 Возвращает false
```

<a id="sym-241361"></a>

## OBS::FOBSClient::WhenMessageReceived

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSClient.cpp, строка 711 · function

```
TFuture<TValueOrError<TSharedPtr<FJsonObject>,void>> OBS::FOBSClient::WhenMessageReceived(const EOperationCode InOperationCode,const FString & InOperationName,const int32 InRequestId)
```

AST · строки 711–746

```
713 Возвращает WhenMessageReceivedInternal( [InOperationCode, InOperationName, InRequestId](const TSharedPtr<FJsonObject>& InMessageObject) -> bool { int32 ReceivedOperationCode = INDEX_NONE; if (InMessageObject->TryGetNumberField(TEXT("op"), ReceivedOperationCode)) { if (ReceivedOperationCode != static_cast<uint8>(InOperationCode)) { return false; } } const TSharedPtr<FJsonObject>* DataJsonObject; if (InMessageObject->TryGetObjectField(TEXT("d"), DataJsonObject)) { int32 RequestId = INDEX_NONE; if ((*DataJsonObject)->TryGetNumberField(TEXT("requestId"), RequestId)) { if (RequestId != InRequestId) { return false; } } FString RequestType; if ((*DataJsonObject)->TryGetStringField(TEXT("requestType"), RequestType)) { return RequestType == InOperationName; } } return false; })
```

<a id="sym-241362"></a>

## OBS::FOBSClient::WhenMessageReceived::__anon216e59501f02

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSClient.cpp, строка 715 · function

```
bool OBS::FOBSClient::WhenMessageReceived::__anon216e59501f02(const TSharedPtr<FJsonObject>& InMessageObject)
```

Лямбда AST · строки 715–745

```
714 Захват лямбды — [InOperationCode, InOperationName, InRequestId]
716 Объявляет — int32 ReceivedOperationCode = INDEX_NONE;
717 Если (InMessageObject->TryGetNumberField(TEXT("op"), ReceivedOperationCode))
719   Если (ReceivedOperationCode != static_cast<uint8>(InOperationCode))
721     Возвращает false
725 Объявляет — const TSharedPtr<FJsonObject>* DataJsonObject;
726 Если (InMessageObject->TryGetObjectField(TEXT("d"), DataJsonObject))
728   Объявляет — int32 RequestId = INDEX_NONE;
729   Если ((*DataJsonObject)->TryGetNumberField(TEXT("requestId"), RequestId))
731     Если (RequestId != InRequestId)
733       Возвращает false
737   Объявляет — FString RequestType;
738   Если ((*DataJsonObject)->TryGetStringField(TEXT("requestType"), RequestType))
740     Возвращает RequestType == InOperationName
744 Возвращает false
```

<a id="sym-241363"></a>

## OBS::FOBSClient::WhenMessageReceivedInternal

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSClient.cpp, строка 748 · function

```
TFuture<TValueOrError<TSharedPtr<FJsonObject>,void>> OBS::FOBSClient::WhenMessageReceivedInternal(TFunction<bool (const TSharedPtr<FJsonObject>)> InPredicateFunc)
```

AST · строки 748–782

```
750 Если (!WebSocket.IsValid() || !WebSocket->IsConnected())
752   Возвращает MakeFulfilledPromise<TValueOrError<TSharedPtr<FJsonObject>, void>>(MakeError()).GetFuture()
755 Объявляет — TSharedPtr<FReceivedMessageHandle> MessageHandle = nullptr;
757 Объявляет — FScopeLock Lock(&HandleLock);
758 Записывает в MessageHandle значение MessageReceivedDelegateHandles.Emplace_GetRef(MakeShared<FReceivedMessageHandle>())
761 Записывает в *MessageHandle->DelegateHandle значение OnMessageReceivedDelegate.AddLambda ([WeakThis = AsWeak(), MessageHandle, PredicateFunc = MoveTemp(InPredicateFunc)](const FString& InMessage) { if (const TSharedPtr<FOBSClient> StrongThis = WeakThis.Pin()) { TSharedPtr<FJsonObject> JsonObject = StringToJson(InMessage); if (JsonObject.IsValid()) { const bool bMatchesPredicate = PredicateFunc(JsonObject); if (bMatchesPredicate) { MessageHandle->Complete(StrongThis->OnMessageReceivedDelegate, MakeValue(JsonObject)); StrongThis->CleanupMessages(); } // Doesn't match, keep listening } } })
781 Возвращает MessageHandle->Promise->GetFuture()
```

<a id="sym-241364"></a>

## OBS::FOBSClient::WhenMessageReceivedInternal::__anon216e59502002

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSClient.cpp, строка 763 · function

```
OBS::FOBSClient::WhenMessageReceivedInternal::__anon216e59502002(const FString& InMessage)
```

Лямбда AST · строки 763–779

```
762 Захват лямбды — [WeakThis = AsWeak(), MessageHandle, PredicateFunc = MoveTemp(InPredicateFunc)]
764 Если (const TSharedPtr<FOBSClient> StrongThis = WeakThis.Pin())
766   Объявляет — TSharedPtr<FJsonObject> JsonObject = StringToJson(InMessage);
767   Если (JsonObject.IsValid())
769     Объявляет — const bool bMatchesPredicate = PredicateFunc(JsonObject);
770     Если (bMatchesPredicate)
772       Вызывает MessageHandle->Complete(StrongThis->OnMessageReceivedDelegate, MakeValue(JsonObject))
773       Вызывает StrongThis->CleanupMessages()
```

<a id="sym-241365"></a>

## OBS::FOBSClient::GetUrl

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSClient.h, строка 25 · prototype

```
FString OBS::FOBSClient::GetUrl() const
```

[Разбор связанной реализации](symbols-0242.md#sym-241297)

Комментарий исходника

```
Gets the WebSocket URL based on the current Address and Port.
```

<a id="sym-241366"></a>

## OBS::FOBSClient::Connect

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSClient.h, строка 28 · prototype

```
TFuture<bool> OBS::FOBSClient::Connect()
```

[Разбор связанной реализации](symbols-0242.md#sym-241345)

Комментарий исходника

```
Connects to the OBS WebSocket server.
```

<a id="sym-241367"></a>

## OBS::FOBSClient::Close

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSClient.h, строка 31 · prototype

```
bool OBS::FOBSClient::Close()
```

[Разбор связанной реализации](symbols-0242.md#sym-241354)

Комментарий исходника

```
Closes the connection to the OBS WebSocket server.
```

<a id="sym-241368"></a>

## OBS::FOBSClient::IsConnected

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSClient.h, строка 34 · prototype

```
bool OBS::FOBSClient::IsConnected() const
```

[Разбор связанной реализации](symbols-0242.md#sym-241298)

Комментарий исходника

```
Returns true if the client is currently connected.
```

<a id="sym-241369"></a>

## OBS::FOBSClient::Tick

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSClient.h, строка 37 · prototype

```
void OBS::FOBSClient::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0242.md#sym-241299)

Комментарий исходника

```
~ Begin FTickableEditorObject
```

<a id="sym-241370"></a>

## OBS::FOBSClient::GetTickableTickType

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSClient.h, строка 38 · prototype

```
ETickableTickType OBS::FOBSClient::GetTickableTickType() const
```

[Разбор связанной реализации](symbols-0242.md#sym-241300)

<a id="sym-241371"></a>

## OBS::FOBSClient::IsTickable

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSClient.h, строка 39 · prototype

```
bool OBS::FOBSClient::IsTickable() const
```

[Разбор связанной реализации](symbols-0242.md#sym-241301)

<a id="sym-241372"></a>

## OBS::FOBSClient::GetStatId

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSClient.h, строка 40 · prototype

```
TStatId OBS::FOBSClient::GetStatId() const
```

[Разбор связанной реализации](symbols-0242.md#sym-241302)

<a id="sym-241373"></a>

## OBS::FOBSClient::GetRecordStatus

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSClient.h, строка 44 · prototype

```
TFuture<TValueOrError<FGetRecordStatusResponse,void>> OBS::FOBSClient::GetRecordStatus()
```

[Разбор связанной реализации](symbols-0242.md#sym-241309)

Комментарий исходника

```
Gets the status of the record output.
```

<a id="sym-241374"></a>

## OBS::FOBSClient::StartRecord

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSClient.h, строка 47 · prototype

```
TFuture<bool> OBS::FOBSClient::StartRecord()
```

[Разбор связанной реализации](symbols-0242.md#sym-241311)

Комментарий исходника

```
Starts recording output.
```

<a id="sym-241375"></a>

## OBS::FOBSClient::StopRecord

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSClient.h, строка 50 · prototype

```
TFuture<bool> OBS::FOBSClient::StopRecord()
```

[Разбор связанной реализации](symbols-0242.md#sym-241312)

Комментарий исходника

```
Stops recording output.
```

<a id="sym-241376"></a>

## OBS::FOBSClient::PauseRecord

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSClient.h, строка 53 · prototype

```
TFuture<bool> OBS::FOBSClient::PauseRecord()
```

[Разбор связанной реализации](symbols-0242.md#sym-241313)

Комментарий исходника

```
Pauses recording output.
```

<a id="sym-241377"></a>

## OBS::FOBSClient::ResumeRecord

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSClient.h, строка 56 · prototype

```
TFuture<bool> OBS::FOBSClient::ResumeRecord()
```

[Разбор связанной реализации](symbols-0242.md#sym-241314)

Комментарий исходника

```
Resumes recording output.
```

<a id="sym-241378"></a>

## OBS::FOBSClient::GetProfileParameter

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSClient.h, строка 59 · prototype

```
TFuture<TValueOrError<FString,void>> OBS::FOBSClient::GetProfileParameter(const FString & InCategory,const FString & InName)
```

[Разбор связанной реализации](symbols-0242.md#sym-241315)

Комментарий исходника

```
Gets a profile parameter by category and name.
```

<a id="sym-241379"></a>

## OBS::FOBSClient::SetProfileParameter

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSClient.h, строка 62 · prototype

```
TFuture<bool> OBS::FOBSClient::SetProfileParameter(const FString & InCategory,const FString & InName,const FString & InValue)
```

[Разбор связанной реализации](symbols-0242.md#sym-241317)

Комментарий исходника

```
Sets a profile parameter by category and name.
```

<a id="sym-241380"></a>

## OBS::FOBSClient::GetProfileParameters

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSClient.h, строка 65 · prototype

```
TFuture<TValueOrError<TArray<FParameter>,void>> OBS::FOBSClient::GetProfileParameters(TConstArrayView<FParameter> InParameters)
```

[Разбор связанной реализации](symbols-0242.md#sym-241318)

Комментарий исходника

```
Gets multiple profile parameters.
```

<a id="sym-241381"></a>

## OBS::FOBSClient::SetProfileParameters

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSClient.h, строка 68 · prototype

```
TFuture<bool> OBS::FOBSClient::SetProfileParameters(TConstArrayView<FParameter> InParameters)
```

[Разбор связанной реализации](symbols-0242.md#sym-241322)

Комментарий исходника

```
Sets multiple profile parameters.
```

<a id="sym-241382"></a>

## OBS::FOBSClient::GetSceneList

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSClient.h, строка 71 · prototype

```
TFuture<TValueOrError<FGetSceneListResponse,void>> OBS::FOBSClient::GetSceneList()
```

[Разбор связанной реализации](symbols-0242.md#sym-241324)

Комментарий исходника

```
Gets the list of scenes.
```

<a id="sym-241383"></a>

## OBS::FOBSClient::CreateScene

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSClient.h, строка 74 · prototype

```
TFuture<TValueOrError<FScene,void>> OBS::FOBSClient::CreateScene(const FString & InSceneName)
```

[Разбор связанной реализации](symbols-0242.md#sym-241325)

Комментарий исходника

```
Creates a new scene with the given name.
```

<a id="sym-241384"></a>

## OBS::FOBSClient::GetCurrentProgramScene

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSClient.h, строка 77 · prototype

```
TFuture<TValueOrError<FScene,void>> OBS::FOBSClient::GetCurrentProgramScene()
```

[Разбор связанной реализации](symbols-0242.md#sym-241327)

Комментарий исходника

```
Gets the current program scene.
```

<a id="sym-241385"></a>

## OBS::FOBSClient::SetCurrentProgramScene

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSClient.h, строка 80 · prototype

```
TFuture<bool> OBS::FOBSClient::SetCurrentProgramScene(const FScene & InScene)
```

[Разбор связанной реализации](symbols-0242.md#sym-241329)

Комментарий исходника

```
Sets the current program scene.
```

<a id="sym-241386"></a>

## OBS::FOBSClient::GetSceneItemList

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSClient.h, строка 83 · prototype

```
TFuture<TValueOrError<TArray<FSceneItem>,void>> OBS::FOBSClient::GetSceneItemList(const FScene & InScene)
```

[Разбор связанной реализации](symbols-0242.md#sym-241330)

Комментарий исходника

```
Gets the list of scene items in the given scene.
```

<a id="sym-241387"></a>

## OBS::FOBSClient::GetInputList

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSClient.h, строка 86 · prototype

```
TFuture<TValueOrError<TArray<TSharedPtr<FJsonObject>>,void>> OBS::FOBSClient::GetInputList(const FString & InInputKind)
```

[Разбор связанной реализации](symbols-0242.md#sym-241332)

Комментарий исходника

```
Gets the list of inputs of the given kind.
```

<a id="sym-241388"></a>

## OBS::FOBSClient::GetInputSettings

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSClient.h, строка 89 · prototype

```
TFuture<TValueOrError<TSharedPtr<FJsonObject>,void>> OBS::FOBSClient::GetInputSettings(const FString & InInputName,const FString & InInputUniqueId)
```

[Разбор связанной реализации](symbols-0242.md#sym-241334)

Комментарий исходника

```
Gets the settings for the given input.
```

<a id="sym-241389"></a>

## OBS::FOBSClient::SetInputSettings

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSClient.h, строка 92 · prototype

```
TFuture<bool> OBS::FOBSClient::SetInputSettings(const FString & InInputName,const FString & InInputUniqueId,const TSharedPtr<FJsonObject> & InInputSettings)
```

[Разбор связанной реализации](symbols-0242.md#sym-241336)

Комментарий исходника

```
Sets the settings for the given input.
```

<a id="sym-241390"></a>

## OBS::FOBSClient::GetInputDefaultSettings

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSClient.h, строка 95 · prototype

```
TFuture<TValueOrError<TSharedPtr<FJsonObject>,void>> OBS::FOBSClient::GetInputDefaultSettings(const FString & InInputKind)
```

[Разбор связанной реализации](symbols-0242.md#sym-241338)

Комментарий исходника

```
Gets the default settings for the given input kind.
```

<a id="sym-241391"></a>

## OBS::FOBSClient::CreateInput

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSClient.h, строка 98 · prototype

```
TFuture<TValueOrError<FSceneItem,void>> OBS::FOBSClient::CreateInput(const FScene & InScene,const FString & InInputName,const FString & InInputKind,const TSharedPtr<FJsonObject> & InInputSettings,const bool bIsSceneItemEnabled=true)
```

[Разбор связанной реализации](symbols-0242.md#sym-241340)

Комментарий исходника

```
Creates a new input in the given scene.
```

<a id="sym-241392"></a>

## OBS::FOBSClient::SetSceneItemTransform

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSClient.h, строка 101 · prototype

```
TFuture<bool> OBS::FOBSClient::SetSceneItemTransform(const FScene & InScene,const FSceneItem & InSceneItem,const FSceneItem::FSceneItemTransform & InTransform)
```

[Разбор связанной реализации](symbols-0242.md#sym-241342)

Комментарий исходника

```
Sets the transform for the given scene item in the given scene.
```

<a id="sym-241393"></a>

## OBS::FOBSClient::CreateRecordChapter

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSClient.h, строка 104 · prototype

```
TFuture<bool> OBS::FOBSClient::CreateRecordChapter(const FString & InChapterName)
```

[Разбор связанной реализации](symbols-0242.md#sym-241344)

Комментарий исходника

```
Creates a chapter with the given name at the current recording time.
```

<a id="sym-241394"></a>

## OBS::FOBSClient::SendBatch

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSClient.h, строка 108 · prototype

```
TFuture<TValueOrError<TMap<int32,ResultType>,void>> OBS::FOBSClient::SendBatch(TArray<RequestType> & InRequests)
```

[Разбор связанной реализации](symbols-0242.md#sym-241423)

Комментарий исходника

```
Currently only supports the same request/response types, ie. GetProfileParameter. Returns a Map of RequestId, Data.
```

<a id="sym-241395"></a>

## OBS::FOBSClient::SendBatch

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSClient.h, строка 112 · prototype

```
TFuture<bool> OBS::FOBSClient::SendBatch(TArray<RequestType> & InRequests)
```

[Разбор связанной реализации](symbols-0242.md#sym-241429)

Комментарий исходника

```
Currently only supports the same request/response types, ie. GetProfileParameter.
```

<a id="sym-241396"></a>

## OBS::FOBSClient::GenerateRequestId

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSClient.h, строка 115 · prototype

```
int32 OBS::FOBSClient::GenerateRequestId()
```

[Разбор связанной реализации](symbols-0242.md#sym-241303)

<a id="sym-241397"></a>

## OBS::FOBSClient::CleanupMessages

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSClient.h, строка 118 · prototype

```
void OBS::FOBSClient::CleanupMessages(const bool bInForceAll=false)
```

[Разбор связанной реализации](symbols-0242.md#sym-241304)

Комментарий исходника

```
If "force" is false, only timed out messages are cleared.
```

<a id="sym-241398"></a>

## OBS::FOBSClient::Send

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSClient.h, строка 121 · prototype

```
TFuture<TValueOrError<ResultType,void>> OBS::FOBSClient::Send(RequestType && InRequest)
```

[Разбор связанной реализации](symbols-0242.md#sym-241417)

<a id="sym-241399"></a>

## OBS::FOBSClient::Send

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSClient.h, строка 124 · prototype

```
TFuture<bool> OBS::FOBSClient::Send(RequestType && InRequest)
```

[Разбор связанной реализации](symbols-0242.md#sym-241421)

<a id="sym-241400"></a>

## OBS::FOBSClient::WhenMessageSent

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSClient.h, строка 127 · prototype

```
TFuture<bool> OBS::FOBSClient::WhenMessageSent(const EOperationCode InOperationCode,const int32 InRequestId)
```

[Разбор связанной реализации](symbols-0242.md#sym-241355)

Комментарий исходника

```
Returns when a message with the given opcode and request id is sent.
```

<a id="sym-241401"></a>

## OBS::FOBSClient::WhenMessageReceived

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSClient.h, строка 130 · prototype

```
TFuture<TValueOrError<TSharedPtr<FJsonObject>,void>> OBS::FOBSClient::WhenMessageReceived(const EOperationCode InOperationCode)
```

[Разбор связанной реализации](symbols-0242.md#sym-241357)

Комментарий исходника

```
Returns when a message with the given opcode is received.
```

<a id="sym-241402"></a>

## OBS::FOBSClient::WhenMessageReceived

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSClient.h, строка 133 · prototype

```
TFuture<TValueOrError<TSharedPtr<FJsonObject>,void>> OBS::FOBSClient::WhenMessageReceived(const EOperationCode InOperationCode,const int32 InRequestId)
```

[Разбор связанной реализации](symbols-0242.md#sym-241359)

Комментарий исходника

```
Returns when a message with the given opcode and request id is received and matched.
```

<a id="sym-241403"></a>

## OBS::FOBSClient::WhenMessageReceived

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSClient.h, строка 136 · prototype

```
TFuture<TValueOrError<TSharedPtr<FJsonObject>,void>> OBS::FOBSClient::WhenMessageReceived(const EOperationCode InOperationCode,const FString & InOperationName,const int32 InRequestId)
```

[Разбор связанной реализации](symbols-0242.md#sym-241361)

Комментарий исходника

```
Returns when a message with the given opcode, op name and request id is received and matched.
```

<a id="sym-241404"></a>

## OBS::FOBSClient::WhenMessageReceivedInternal

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSClient.h, строка 139 · prototype

```
TFuture<TValueOrError<TSharedPtr<FJsonObject>,void>> OBS::FOBSClient::WhenMessageReceivedInternal(TFunction<bool (const TSharedPtr<FJsonObject>)> InPredicateFunc)
```

[Разбор связанной реализации](symbols-0242.md#sym-241363)

Комментарий исходника

```
Shared between WhenMessageReceived implementations above.
```

<a id="sym-241405"></a>

## OBS::FOBSClient::FMessageHandle::FMessageHandle

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSClient.h, строка 166 · prototype

```
OBS::FOBSClient::FMessageHandle::FMessageHandle(const int32 InRequestId=INDEX_NONE)
```

[Разбор связанной реализации](symbols-0242.md#sym-241295)

<a id="sym-241406"></a>

## OBS::FOBSClient::FMessageHandle::~FMessageHandle

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSClient.h, строка 167 · prototype

```
OBS::FOBSClient::FMessageHandle::~FMessageHandle()
```

Явное объявление · строки 167–167

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-241407"></a>

## OBS::FOBSClient::FMessageHandle::FMessageHandle

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSClient.h, строка 170 · prototype

```
OBS::FOBSClient::FMessageHandle::FMessageHandle(const FMessageHandle &)
```

Явное объявление · строки 170–170

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-241408"></a>

## OBS::FOBSClient::FMessageHandle::operator =

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSClient.h, строка 171 · prototype

```
FMessageHandle & OBS::FOBSClient::FMessageHandle::operator =(const FMessageHandle &)
```

Явное объявление · строки 171–171

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-241409"></a>

## OBS::FOBSClient::FMessageHandle::Fail

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSClient.h, строка 181 · prototype

```
void OBS::FOBSClient::FMessageHandle::Fail(TMulticastDelegate<void (const FString &)> & InDelegate)
```

Явное объявление · строки 181–181

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-241410"></a>

## OBS::FOBSClient::FMessageHandle::operator ==

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSClient.h, строка 183 · function

```
bool OBS::FOBSClient::FMessageHandle::operator ==(const FMessageHandle & InOther) const
```

AST · строки 183–187

```
185 Возвращает RequestId == InOther.RequestId && Timestamp == InOther.Timestamp
```

<a id="sym-241411"></a>

## OBS::FOBSClient::TMessageHandle::TMessageHandle

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSClient.h, строка 197 · prototype

```
OBS::FOBSClient::TMessageHandle::TMessageHandle(const int32 InRequestId=INDEX_NONE)
```

[Разбор связанной реализации](symbols-0242.md#sym-241431)

<a id="sym-241412"></a>

## OBS::FOBSClient::TMessageHandle::TMessageHandle

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSClient.h, строка 200 · prototype

```
OBS::FOBSClient::TMessageHandle::TMessageHandle(const TMessageHandle &)
```

Явное объявление · строки 200–200

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-241413"></a>

## OBS::FOBSClient::TMessageHandle::operator =

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSClient.h, строка 201 · prototype

```
TMessageHandle & OBS::FOBSClient::TMessageHandle::operator =(const TMessageHandle &)
```

Явное объявление · строки 201–201

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-241414"></a>

## OBS::FOBSClient::TMessageHandle::Complete

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSClient.h, строка 204 · prototype

```
void OBS::FOBSClient::TMessageHandle::Complete(TMulticastDelegate<void (const FString &)> & InDelegate,ReturnType && InResult)
```

[Разбор связанной реализации](symbols-0242.md#sym-241432)

Комментарий исходника

```
Completes the message with the given result, indicating success.
```

<a id="sym-241415"></a>

## OBS::FOBSClient::TMessageHandle::Fail

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSClient.h, строка 207 · prototype

```
void OBS::FOBSClient::TMessageHandle::Fail(TMulticastDelegate<void (const FString &)> & InDelegate)
```

[Разбор связанной реализации](symbols-0242.md#sym-241433)

Комментарий исходника

```
Removes the handle from the given delegate and fulfills the promise, indicating failure.
```

<a id="sym-241416"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSClient.inl, строка 10 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogOBSClient,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-241417"></a>

## OBS::FOBSClient::Send

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSClient.inl, строка 15 · function

```
TFuture<TValueOrError<ResultType,void>> OBS::FOBSClient::Send(RequestType && InRequest)
```

AST · строки 15–125

```
17 Операция — static_assert(std::is_base_of_v<FOperation, RequestType>, "RequestType must be a subclass of OBS::FOperation");
19 Если (!WebSocket.IsValid() || !WebSocket->IsConnected())
21   Вызывает UE_LOGF(LogOBSClient, Error, "WebSocket is not connected")
22   Возвращает MakeFulfilledPromise<TValueOrError<ResultType, void>>(MakeError()).GetFuture()
25 Объявляет — TSharedPtr<TPromise<TValueOrError<ResultType, void>>> Promise = MakeShared<TPromise<TValueOrError<ResultType, void>>>();
27 Объявляет — constexpr bool bIsRequestResponse = !(std::is_same_v<ResultType, bool> || std::is_same_v<ResultType, void>);
29 Записывает в InRequest.Id значение GenerateRequestId()
31 Объявляет — const FString EncodedRequest = InRequest.Encode();
32 Если (EncodedRequest.IsEmpty())
34   Вызывает UE_LOGF(LogOBSClient, Error, "Failed to encode request: %ls", *InRequest.OperationName)
35   Вызывает Promise->SetValue(MakeError())
36   Возвращает Promise->GetFuture()
40 Если (bIsRequestResponse)
42   Вызывает WhenMessageReceived(EOperationCode::RequestResponse, InRequest.OperationName, InRequest.Id) .Next([Promise](const TValueOrError<TSharedPtr<FJsonObject>, void>& InJsonMessage) { if (InJsonMessage.HasError()) { Promise->SetValue(MakeError()); return; } auto GetResponseDataObject = [JsonMessage = InJsonMessage.GetValue()]() -> TSharedPtr<FJsonObject> { // The inner data payload is d->responseData const TSharedPtr<FJsonObject>* DataObject = nullptr; if (!JsonMessage->TryGetObjectField(TEXT("d"), DataObject)) { return nullptr; } const TSharedPtr<FJsonObject>* ResponseDataObject = nullptr; if (!(*DataObject)->TryGetObjectField(TEXT("responseData"), ResponseDataObject)) { return *DataObject; } return *ResponseDataObject; }; if constexpr (std::is_same_v<TSharedPtr<FJsonObject>, ResultType>) { if (const TSharedPtr<FJsonObject> ResponseDataObject = GetResponseDataObject()) { Promise->SetValue(MakeValue(ResponseDataObject)); } else { Promise->SetValue(MakeError()); } } else if constexpr (requires { { ResultType::Decode(std::declval<TSharedPtr<FJsonObject>>()) } -> std::convertible_to<ResultType>; }) { if (const TSharedPtr<FJsonObject> ResponseDataObject = GetResponseDataObject()) { Promise->SetValue(MakeValue(ResultType::Decode(ResponseDataObject))); } else { Promise->SetValue(MakeError()); } } else { Promise->SetValue(MakeError()); } })
98 Вызывает WhenMessageSent(InRequest.OperationCode, InRequest.Id) .Next([Promise](const bool bWasSent) { // Probably timed out if (!bWasSent) { Promise->SetValue(MakeError()); return; } // Only flag as successful if no response expected if constexpr (!bIsRequestResponse) { if constexpr (std::is_same_v<ResultType, bool>) { Promise->SetValue(MakeValue(true)); } else if constexpr (std::is_same_v<ResultType, void>) { Promise->SetValue(MakeValue()); } } })
122 Вызывает WebSocket->Send(EncodedRequest)
124 Возвращает Promise->GetFuture()
```

<a id="sym-241418"></a>

## OBS::FOBSClient::Send::__anon216e72900102

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSClient.inl, строка 44 · function

```
OBS::FOBSClient::Send::__anon216e72900102(const TValueOrError<TSharedPtr<FJsonObject>, void>& InJsonMessage)
```

Лямбда AST · строки 44–95

```
43 Захват лямбды — [Promise]
45 Если (InJsonMessage.HasError())
47   Вызывает Promise->SetValue(MakeError())
48   Завершает вызов без значения
51 Объявляет — auto GetResponseDataObject = [JsonMessage = InJsonMessage.GetValue()]() -> TSharedPtr<FJsonObject> { // The inner data payload is d->responseData const TSharedPtr<FJsonObject>* DataObject = nullptr; if (!JsonMessage->TryGetObjectField(TEXT("d"), DataObject)) { return nullptr; } const TSharedPtr<FJsonObject>* ResponseDataObject = nullptr; if (!(*DataObject)->TryGetObjectField(TEXT("responseData"), ResponseDataObject)) { return *DataObject; } return *ResponseDataObject; };
69 Если (std::is_same_v<TSharedPtr<FJsonObject>, ResultType>)
71   Если (const TSharedPtr<FJsonObject> ResponseDataObject = GetResponseDataObject())
73     Вызывает Promise->SetValue(MakeValue(ResponseDataObject))
75   Иначе
77     Вызывает Promise->SetValue(MakeError())
80 Иначе
80   Если (requires { { ResultType::Decode(std::declval<TSharedPtr<FJsonObject>>()) } -> std::convertible_to<ResultType>; })
82     Если (const TSharedPtr<FJsonObject> ResponseDataObject = GetResponseDataObject())
84       Вызывает Promise->SetValue(MakeValue(ResultType::Decode(ResponseDataObject)))
86     Иначе
88       Вызывает Promise->SetValue(MakeError())
91   Иначе
93     Вызывает Promise->SetValue(MakeError())
```

<a id="sym-241419"></a>

## OBS::FOBSClient::Send::__anon216e72900102::__anon216e72900202

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSClient.inl, строка 52 · function

```
TSharedPtr<FJsonObject> OBS::FOBSClient::Send::__anon216e72900102::__anon216e72900202()
```

Лямбда AST · строки 52–67

```
51 Захват лямбды — [JsonMessage = InJsonMessage.GetValue()]
54 Объявляет — const TSharedPtr<FJsonObject>* DataObject = nullptr;
55 Если (!JsonMessage->TryGetObjectField(TEXT("d"), DataObject))
57   Возвращает nullptr
60 Объявляет — const TSharedPtr<FJsonObject>* ResponseDataObject = nullptr;
61 Если (!(*DataObject)->TryGetObjectField(TEXT("responseData"), ResponseDataObject))
63   Возвращает *DataObject
66 Возвращает *ResponseDataObject
```

<a id="sym-241420"></a>

## OBS::FOBSClient::Send::__anon216e72900302

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSClient.inl, строка 100 · function

```
OBS::FOBSClient::Send::__anon216e72900302(const bool bWasSent)
```

Лямбда AST · строки 100–120

```
99 Захват лямбды — [Promise]
102 Если (!bWasSent)
104   Вызывает Promise->SetValue(MakeError())
105   Завершает вызов без значения
109 Если (!bIsRequestResponse)
111   Если (std::is_same_v<ResultType, bool>)
113     Вызывает Promise->SetValue(MakeValue(true))
115   Иначе
115     Если (std::is_same_v<ResultType, void>)
117       Вызывает Promise->SetValue(MakeValue())
```

<a id="sym-241421"></a>

## OBS::FOBSClient::Send

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSClient.inl, строка 128 · function

```
TFuture<bool> OBS::FOBSClient::Send(RequestType && InRequest)
```

AST · строки 128–135

```
130 Возвращает Send<RequestType, void>(Forward<RequestType>(InRequest)) .Next([](const TValueOrError<void, void>& InResponse) { return !InResponse.HasError(); })
```

<a id="sym-241422"></a>

## OBS::FOBSClient::Send::__anon216e72900402

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSClient.inl, строка 132 · function

```
OBS::FOBSClient::Send::__anon216e72900402(const TValueOrError<void, void>& InResponse)
```

Лямбда AST · строки 132–134

```
131 Захват лямбды — []
133 Возвращает !InResponse.HasError()
```

<a id="sym-241423"></a>

## OBS::FOBSClient::SendBatch

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSClient.inl, строка 138 · function

```
TFuture<TValueOrError<TMap<int32,ResultType>,void>> OBS::FOBSClient::SendBatch(TArray<RequestType> & InRequests)
```

AST · строки 138–288

```
140 Операция — static_assert(std::is_base_of_v<FOperation, RequestType>, "RequestType must be a subclass of OBS::FOperation");
142 Если (!WebSocket.IsValid() || !WebSocket->IsConnected())
144   Вызывает UE_LOGF(LogOBSClient, Error, "WebSocket is not connected")
145   Возвращает MakeFulfilledPromise<TValueOrError<TMap<int32, ResultType>, void>>(MakeError()).GetFuture()
148 Объявляет — TSharedPtr<TPromise<TValueOrError<TMap<int32, ResultType>, void>>> Promise = MakeShared<TPromise<TValueOrError<TMap<int32, ResultType>, void>>>();
150 Объявляет — constexpr bool bIsRequestResponse = !(std::is_same_v<ResultType, bool> || std::is_same_v<ResultType, void>);
152 Объявляет — const int32 RequestId = GenerateRequestId();
154 Вызывает Algo::ForEach(InRequests, [](RequestType& InRequest) { InRequest.Id = GenerateRequestId(); })
159 Объявляет — TBatchRequest<RequestType> BatchRequest(InRequests);
160 Записывает в BatchRequest.Id значение RequestId
162 Объявляет — const FString EncodedRequest = BatchRequest.Encode();
163 Если (EncodedRequest.IsEmpty())
165   Вызывает UE_LOGF(LogOBSClient, Error, "Failed to encode batch request")
166   Вызывает Promise->SetValue(MakeError())
167   Возвращает Promise->GetFuture()
171 Если (bIsRequestResponse)
173   Вызывает WhenMessageReceived(EOperationCode::RequestBatchResponse, RequestId) .Next([Promise](const TValueOrError<TSharedPtr<FJsonObject>, void>& InJsonMessage) { if (InJsonMessage.HasError()) { Promise->SetValue(MakeError()); return; } // ItemRequestId, Data pair auto GetResponseDataMap = [JsonMessage = InJsonMessage.GetValue()]() -> TMap<int32, TSharedPtr<FJsonObject>> { // The inner data payload is d->responseData const TSharedPtr<FJsonObject>* DataObject = nullptr; if (!JsonMessage->TryGetObjectField(TEXT("d"), DataObject)) { return { }; } const TArray<TSharedPtr<FJsonValue>>* ResultsDataValue = nullptr; if (!(*DataObject)->TryGetArrayField(TEXT("results"), ResultsDataValue)) { return { }; } TMap<int32, TSharedPtr<FJsonObject>> ResponseDataObjects; ResponseDataObjects.Reserve(ResultsDataValue->Num()); for (const TSharedPtr<FJsonValue>& ResultDataValue : *ResultsDataValue) { const TSharedPtr<FJsonObject> ValueObject = ResultDataValue->AsObject(); int32 ItemRequestId = INDEX_NONE; if (ValueObject->TryGetNumberField(TEXT("requestId"), ItemRequestId)) { const TSharedPtr<FJsonObject>* ResponseDataObject = nullptr; if (ValueObject->TryGetObjectField(TEXT("responseData"), ResponseDataObject)) { ResponseDataObjects.Emplace(ItemRequestId, *ResponseDataObject); continue; } ResponseDataObjects.Emplace(ItemRequestId, ValueObject); } } return ResponseDataObjects; }; if constexpr (std::is_same_v<TSharedPtr<FJsonObject>, ResultType>) { if (const TMap<int32, TSharedPtr<FJsonObject>>& ResponseDataObjects = GetResponseDataMap(); !ResponseDataObjects.IsEmpty()) { Promise->SetValue(MakeValue(ResponseDataObjects)); } else { Promise->SetValue(MakeError()); } } else if constexpr (requires { { ResultType::Decode(std::declval<TSharedPtr<FJsonObject>>()) } -> std::convertible_to<ResultType>; }) { if (const TMap<int32, TSharedPtr<FJsonObject>>& ResponseDataObjects = GetResponseDataMap(); !ResponseDataObjects.IsEmpty()) { TMap<int32, ResultType> Results; Results.Reserve(ResponseDataObjects.Num()); Algo::Transform(ResponseDataObjects, Results, [](const TPair<int32, TSharedPtr<FJsonObject>>& InObject) -> TPair<int32, ResultType> { return { InObject.Key, ResultType::Decode(InObject.Value) }; }); Promise->SetValue(MakeValue(Results)); } else { Promise->SetValue(MakeError()); } } else { Promise->SetValue(MakeError()); } })
261 Вызывает WhenMessageSent(BatchRequest.OperationCode, BatchRequest.Id) .Next([Promise](const bool bWasSent) { // Probably timed out if (!bWasSent) { Promise->SetValue(MakeError()); return; } // Only flag as successful if no response expected if constexpr (!bIsRequestResponse) { if constexpr (std::is_same_v<ResultType, bool>) { Promise->SetValue(MakeValue(true)); } else if constexpr (std::is_same_v<ResultType, void>) { Promise->SetValue(MakeValue()); } } })
285 Вызывает WebSocket->Send(EncodedRequest)
287 Возвращает Promise->GetFuture()
```

<a id="sym-241424"></a>

## OBS::FOBSClient::SendBatch::__anon216e72900502

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSClient.inl, строка 155 · function

```
OBS::FOBSClient::SendBatch::__anon216e72900502(RequestType& InRequest)
```

Лямбда AST · строки 155–157

```
154 Захват лямбды — []
156 Записывает в InRequest.Id значение GenerateRequestId()
```

<a id="sym-241425"></a>

## OBS::FOBSClient::SendBatch::__anon216e72900602

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSClient.inl, строка 175 · function

```
OBS::FOBSClient::SendBatch::__anon216e72900602(const TValueOrError<TSharedPtr<FJsonObject>, void>& InJsonMessage)
```

Лямбда AST · строки 175–258

```
174 Захват лямбды — [Promise]
176 Если (InJsonMessage.HasError())
178   Вызывает Promise->SetValue(MakeError())
179   Завершает вызов без значения
183 Объявляет — auto GetResponseDataMap = [JsonMessage = InJsonMessage.GetValue()]() -> TMap<int32, TSharedPtr<FJsonObject>> { // The inner data payload is d->responseData const TSharedPtr<FJsonObject>* DataObject = nullptr; if (!JsonMessage->TryGetObjectField(TEXT("d"), DataObject)) { return { }; } const TArray<TSharedPtr<FJsonValue>>* ResultsDataValue = nullptr; if (!(*DataObject)->TryGetArrayField(TEXT("results"), ResultsDataValue)) { return { }; } TMap<int32, TSharedPtr<FJsonObject>> ResponseDataObjects; ResponseDataObjects.Reserve(ResultsDataValue->Num()); for (const TSharedPtr<FJsonValue>& ResultDataValue : *ResultsDataValue) { const TSharedPtr<FJsonObject> ValueObject = ResultDataValue->AsObject(); int32 ItemRequestId = INDEX_NONE; if (ValueObject->TryGetNumberField(TEXT("requestId"), ItemRequestId)) { const TSharedPtr<FJsonObject>* ResponseDataObject = nullptr; if (ValueObject->TryGetObjectField(TEXT("responseData"), ResponseDataObject)) { ResponseDataObjects.Emplace(ItemRequestId, *ResponseDataObject); continue; } ResponseDataObjects.Emplace(ItemRequestId, ValueObject); } } return ResponseDataObjects; };
222 Если (std::is_same_v<TSharedPtr<FJsonObject>, ResultType>)
224   Если (const TMap<int32, TSharedPtr<FJsonObject>>& ResponseDataObjects = GetResponseDataMap(); !ResponseDataObjects.IsEmpty())
227     Вызывает Promise->SetValue(MakeValue(ResponseDataObjects))
229   Иначе
231     Вызывает Promise->SetValue(MakeError())
234 Иначе
234   Если (requires { { ResultType::Decode(std::declval<TSharedPtr<FJsonObject>>()) } -> std::convertible_to<ResultType>; })
236     Если (const TMap<int32, TSharedPtr<FJsonObject>>& ResponseDataObjects = GetResponseDataMap(); !ResponseDataObjects.IsEmpty())
239       Объявляет — TMap<int32, ResultType> Results;
240       Вызывает Results.Reserve(ResponseDataObjects.Num())
242       Вызывает Algo::Transform(ResponseDataObjects, Results, [](const TPair<int32, TSharedPtr<FJsonObject>>& InObject) -> TPair<int32, ResultType> { return { InObject.Key, ResultType::Decode(InObject.Value) }; })
247       Вызывает Promise->SetValue(MakeValue(Results))
249     Иначе
251       Вызывает Promise->SetValue(MakeError())
254   Иначе
256     Вызывает Promise->SetValue(MakeError())
```

<a id="sym-241426"></a>

## OBS::FOBSClient::SendBatch::__anon216e72900602::__anon216e72900702

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSClient.inl, строка 184 · function

```
TMap<int32,TSharedPtr<FJsonObject>> OBS::FOBSClient::SendBatch::__anon216e72900602::__anon216e72900702()
```

Лямбда AST · строки 184–220

```
183 Захват лямбды — [JsonMessage = InJsonMessage.GetValue()]
186 Объявляет — const TSharedPtr<FJsonObject>* DataObject = nullptr;
187 Если (!JsonMessage->TryGetObjectField(TEXT("d"), DataObject))
189   Возвращает { }
192 Объявляет — const TArray<TSharedPtr<FJsonValue>>* ResultsDataValue = nullptr;
193 Если (!(*DataObject)->TryGetArrayField(TEXT("results"), ResultsDataValue))
195   Возвращает { }
198 Объявляет — TMap<int32, TSharedPtr<FJsonObject>> ResponseDataObjects;
199 Вызывает ResponseDataObjects.Reserve(ResultsDataValue->Num())
201 Перебор — for (const TSharedPtr<FJsonValue>& ResultDataValue : *ResultsDataValue)
203   Объявляет — const TSharedPtr<FJsonObject> ValueObject = ResultDataValue->AsObject();
205   Объявляет — int32 ItemRequestId = INDEX_NONE;
206   Если (ValueObject->TryGetNumberField(TEXT("requestId"), ItemRequestId))
208     Объявляет — const TSharedPtr<FJsonObject>* ResponseDataObject = nullptr;
209     Если (ValueObject->TryGetObjectField(TEXT("responseData"), ResponseDataObject))
211       Вызывает ResponseDataObjects.Emplace(ItemRequestId, *ResponseDataObject)
212       Переходит к следующей итерации — continue;
215     Вызывает ResponseDataObjects.Emplace(ItemRequestId, ValueObject)
219 Возвращает ResponseDataObjects
```

<a id="sym-241427"></a>

## OBS::FOBSClient::SendBatch::__anon216e72900602::__anon216e72900802

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSClient.inl, строка 243 · function

```
TPair<int32,ResultType> OBS::FOBSClient::SendBatch::__anon216e72900602::__anon216e72900802(const TPair<int32, TSharedPtr<FJsonObject>>& InObject)
```

Лямбда AST · строки 243–245

```
242 Захват лямбды — []
244 Возвращает { InObject.Key, ResultType::Decode(InObject.Value) }
```

<a id="sym-241428"></a>

## OBS::FOBSClient::SendBatch::__anon216e72900902

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSClient.inl, строка 263 · function

```
OBS::FOBSClient::SendBatch::__anon216e72900902(const bool bWasSent)
```

Лямбда AST · строки 263–283

```
262 Захват лямбды — [Promise]
265 Если (!bWasSent)
267   Вызывает Promise->SetValue(MakeError())
268   Завершает вызов без значения
272 Если (!bIsRequestResponse)
274   Если (std::is_same_v<ResultType, bool>)
276     Вызывает Promise->SetValue(MakeValue(true))
278   Иначе
278     Если (std::is_same_v<ResultType, void>)
280       Вызывает Promise->SetValue(MakeValue())
```

<a id="sym-241429"></a>

## OBS::FOBSClient::SendBatch

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSClient.inl, строка 291 · function

```
TFuture<bool> OBS::FOBSClient::SendBatch(TArray<RequestType> & InRequests)
```

AST · строки 291–300

```
294 Операция — using ResultType = TSharedPtr<FJsonObject>;
295 Возвращает SendBatch<RequestType, ResultType>(InRequests) .Next([](const TValueOrError<TMap<int32, ResultType>, void>& InResponse) { return !InResponse.HasError(); })
```

<a id="sym-241430"></a>

## OBS::FOBSClient::SendBatch::__anon216e72900a02

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSClient.inl, строка 297 · function

```
OBS::FOBSClient::SendBatch::__anon216e72900a02(const TValueOrError<TMap<int32, ResultType>, void>& InResponse)
```

Лямбда AST · строки 297–299

```
296 Захват лямбды — []
298 Возвращает !InResponse.HasError()
```

<a id="sym-241431"></a>

## OBS::FOBSClient::TMessageHandle::TMessageHandle

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSClient.inl, строка 303 · function

```
OBS::FOBSClient::TMessageHandle::TMessageHandle(const int32 InRequestId)
```

Границы Ctags · строки 303–307

```
306 Пустое тело функции.
```

<a id="sym-241432"></a>

## OBS::FOBSClient::TMessageHandle::Complete

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSClient.inl, строка 310 · function

```
void OBS::FOBSClient::TMessageHandle::Complete(TMulticastDelegate<void (const FString &)> & InDelegate,ReturnType && InResult)
```

Границы Ctags · строки 310–337

```
312 Если (bIsCompleted.load())
314   Завершает вызов без значения
317 Вызывает bIsCompleted.store(true)
319 Объявляет — FScopeLock Lock(&PromiseLock);
321 Если (DelegateHandle.IsValid() && DelegateHandle->IsValid())
323   Вызывает InDelegate.Remove(*DelegateHandle)
326 Если (Promise.IsValid())
328   Если (std::is_same_v<ReturnType, bool>)
330     Вызывает Promise->SetValue(Forward<ReturnType>(InResult))
332   Иначе
332     Если (std::is_same_v<std::decay_t<ReturnType>, TValueOrError<TSharedPtr<FJsonObject>, void>>)
334       Вызывает Promise->SetValue(Forward<ReturnType>(InResult))
```

<a id="sym-241433"></a>

## OBS::FOBSClient::TMessageHandle::Fail

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSClient.inl, строка 340 · function

```
void OBS::FOBSClient::TMessageHandle::Fail(TMulticastDelegate<void (const FString &)> & InDelegate)
```

Границы Ctags · строки 340–367

```
342 Если (bIsCompleted.load())
344   Завершает вызов без значения
347 Вызывает bIsCompleted.store(true)
349 Объявляет — FScopeLock Lock(&PromiseLock);
351 Если (DelegateHandle.IsValid() && DelegateHandle->IsValid())
353   Вызывает InDelegate.Remove(*DelegateHandle)
356 Если (Promise.IsValid())
358   Если (std::is_same_v<ReturnType, bool>)
360     Вызывает Promise->SetValue(false)
362   Иначе
362     Если (std::is_same_v<std::decay_t<ReturnType>, TValueOrError<TSharedPtr<FJsonObject>, void>>)
364       Вызывает Promise->SetValue(MakeError())
```

<a id="sym-241434"></a>

## OBS::FOperation::FOperation

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSMessages.cpp, строка 9 · function

```
OBS::FOperation::FOperation(const EOperationCode InOperationCode,const FString & InOperationName)
```

AST · строки 9–13

```
10 Инициализирует — : OperationCode(InOperationCode) , OperationName(InOperationName)
12 Пустое тело функции.
```

<a id="sym-241435"></a>

## OBS::FOperation::Encode

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSMessages.cpp, строка 15 · function

```
FString OBS::FOperation::Encode() const
```

AST · строки 15–23

```
17 Объявляет — TSharedPtr<FJsonObject> RequestDataObject = nullptr;
18 Объявляет — const TSharedPtr<FJsonObject> RootObject = FOperation::EncodeInternal(nullptr, RequestDataObject);
20 Вызывает EncodeToObject(RequestDataObject)
22 Возвращает JsonToString(RootObject.ToSharedRef())
```

<a id="sym-241436"></a>

## OBS::FOperation::EncodeToObject

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSMessages.cpp, строка 25 · function

```
void OBS::FOperation::EncodeToObject(const TSharedPtr<FJsonObject> & InJsonObject) const
```

AST · строки 25–27

```
26 Пустое тело функции.
```

<a id="sym-241437"></a>

## OBS::FOperation::EncodeInternal

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSMessages.cpp, строка 29 · function

```
TSharedPtr<FJsonObject> OBS::FOperation::EncodeInternal(const TSharedPtr<FJsonObject> & InRootObject) const
```

AST · строки 29–33

```
31 Объявляет — TSharedPtr<FJsonObject> OutUnusedPayloadObject = nullptr;
32 Возвращает EncodeInternal(InRootObject, OutUnusedPayloadObject)
```

<a id="sym-241438"></a>

## OBS::FOperation::EncodeInternal

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSMessages.cpp, строка 35 · function

```
TSharedPtr<FJsonObject> OBS::FOperation::EncodeInternal(const TSharedPtr<FJsonObject> & InRootObject,TSharedPtr<FJsonObject> & OutPayloadDataObject) const
```

AST · строки 35–79

```
37 Объявляет — TSharedPtr<FJsonObject> JsonObject = InRootObject.IsValid() ? InRootObject : MakeShared<FJsonObject>();
39 Объявляет — auto GetOrCreateJsonObject = [](const TSharedPtr<FJsonObject>& InParentObject, FStringView InFieldName) -> TSharedPtr<FJsonObject> { const TSharedPtr<FJsonObject>* ExistingObject = nullptr; TSharedPtr<FJsonObject> NewOrExistingObject = nullptr; if (InParentObject->TryGetObjectField(InFieldName, ExistingObject)) { NewOrExistingObject = *ExistingObject; } else { NewOrExistingObject = MakeShared<FJsonObject>(); InParentObject->SetObjectField(FString(InFieldName), NewOrExistingObject); } return NewOrExistingObject; };
56 Вызывает JsonObject->SetNumberField(TEXT("op"), static_cast<uint8>(OperationCode))
58 Объявляет — const FString DataFieldName = TEXT("d");
59 Объявляет — const TSharedPtr<FJsonObject> DataObject = GetOrCreateJsonObject(JsonObject, DataFieldName);
62 Если (OperationCode != EOperationCode::Identify)
64   Вызывает DataObject->SetNumberField(TEXT("requestId"), Id)
65   Вызывает DataObject->SetStringField(TEXT("requestType"), OperationName)
68 Если (OperationCode == EOperationCode::Request)
70   Объявляет — const FString RequestDataFieldName = TEXT("requestData");
71   Записывает в OutPayloadDataObject значение GetOrCreateJsonObject(DataObject, RequestDataFieldName)
73 Иначе
75   Записывает в OutPayloadDataObject значение DataObject
78 Возвращает JsonObject
```

<a id="sym-241439"></a>

## OBS::FOperation::EncodeInternal::__anon9ad67ba90102

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSMessages.cpp, строка 40 · function

```
TSharedPtr<FJsonObject> OBS::FOperation::EncodeInternal::__anon9ad67ba90102(const TSharedPtr<FJsonObject>& InParentObject, FStringView InFieldName)
```

Лямбда AST · строки 40–54

```
39 Захват лямбды — []
41 Объявляет — const TSharedPtr<FJsonObject>* ExistingObject = nullptr;
42 Объявляет — TSharedPtr<FJsonObject> NewOrExistingObject = nullptr;
43 Если (InParentObject->TryGetObjectField(InFieldName, ExistingObject))
45   Записывает в NewOrExistingObject значение *ExistingObject
47 Иначе
49   Записывает в NewOrExistingObject значение MakeShared<FJsonObject>()
50   Вызывает InParentObject->SetObjectField(FString(InFieldName), NewOrExistingObject)
53 Возвращает NewOrExistingObject
```

<a id="sym-241440"></a>

## OBS::FGetSceneListRequest::FGetSceneListRequest

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSMessages.cpp, строка 81 · function

```
OBS::FGetSceneListRequest::FGetSceneListRequest()
```

AST · строки 81–84

```
82 Инициализирует — : FOperation(EOperationCode::Request, TEXT("GetSceneList"))
83 Пустое тело функции.
```

<a id="sym-241441"></a>

## OBS::FGetRecordStatusResponse::Decode

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSMessages.cpp, строка 86 · function

```
FGetRecordStatusResponse OBS::FGetRecordStatusResponse::Decode(const TSharedPtr<FJsonObject> & InJsonObject)
```

AST · строки 86–99

```
88 Объявляет — FGetRecordStatusResponse Response;
89 Если (InJsonObject.IsValid())
91   Вызывает InJsonObject->TryGetBoolField(TEXT("outputActive"), Response.bIsOutputActive)
92   Вызывает InJsonObject->TryGetBoolField(TEXT("outputPaused"), Response.bIsOutputPaused)
93   Вызывает InJsonObject->TryGetStringField(TEXT("outputTimecode"), Response.OutputTimecode)
94   Вызывает InJsonObject->TryGetNumberField(TEXT("outputDuration"), Response.OutputDuration)
95   Вызывает InJsonObject->TryGetNumberField(TEXT("outputBytes"), Response.OutputBytes)
98 Возвращает Response
```

<a id="sym-241442"></a>

## OBS::FGetSceneListResponse::Decode

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSMessages.cpp, строка 101 · function

```
FGetSceneListResponse OBS::FGetSceneListResponse::Decode(const TSharedPtr<FJsonObject> & InJsonObject)
```

AST · строки 101–127

```
103 Объявляет — FGetSceneListResponse Response;
104 Если (InJsonObject.IsValid())
106   Объявляет — FString CurrentSceneName;
107   Вызывает InJsonObject->TryGetStringField(TEXT("currentProgramSceneName"), CurrentSceneName)
109   Объявляет — FString CurrentSceneId;
110   Вызывает InJsonObject->TryGetStringField(TEXT("currentProgramSceneUuid"), CurrentSceneId)
112   Записывает в Response.CurrentScene значение FScene{ CurrentSceneName, CurrentSceneId }
114   Объявляет — const TArray<TSharedPtr<FJsonValue>>* ResponseScenes;
115   Если (InJsonObject->TryGetArrayField(TEXT("scenes"), ResponseScenes))
117     Вызывает Response.Scenes.Reserve(ResponseScenes->Num())
118     Перебор — for (const TSharedPtr<FJsonValue>& ResponseScene : *ResponseScenes)
120       Объявляет — FScene Scene = FScene::Decode(ResponseScene->AsObject());
121       Вызывает Response.Scenes.Emplace(Scene)
126 Возвращает Response
```

<a id="sym-241443"></a>

## OBS::FGetProfileParameterRequest::FGetProfileParameterRequest

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSMessages.cpp, строка 129 · function

```
OBS::FGetProfileParameterRequest::FGetProfileParameterRequest(const FString & InParameterCategory,const FString & InParameterName)
```

AST · строки 129–135

```
132 Инициализирует — : FOperation(EOperationCode::Request, TEXT("GetProfileParameter")) , Parameter(InParameterCategory, InParameterName)
134 Пустое тело функции.
```

<a id="sym-241444"></a>

## OBS::FGetProfileParameterRequest::EncodeToObject

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSMessages.cpp, строка 137 · function

```
void OBS::FGetProfileParameterRequest::EncodeToObject(const TSharedPtr<FJsonObject> & InJsonObject) const
```

AST · строки 137–141

```
139 Вызывает InJsonObject->SetStringField(TEXT("parameterCategory"), Parameter.Category)
140 Вызывает InJsonObject->SetStringField(TEXT("parameterName"), Parameter.Name)
```

<a id="sym-241445"></a>

## OBS::FSetProfileParameterRequest::FSetProfileParameterRequest

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSMessages.cpp, строка 143 · function

```
OBS::FSetProfileParameterRequest::FSetProfileParameterRequest(const FString & InParameterCategory,const FString & InParameterName,const FString & InParameterValue)
```

AST · строки 143–150

```
147 Инициализирует — : FOperation(EOperationCode::Request, TEXT("SetProfileParameter")) , Parameter(InParameterCategory, InParameterName, InParameterValue)
149 Пустое тело функции.
```

<a id="sym-241446"></a>

## OBS::FSetProfileParameterRequest::EncodeToObject

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSMessages.cpp, строка 152 · function

```
void OBS::FSetProfileParameterRequest::EncodeToObject(const TSharedPtr<FJsonObject> & InJsonObject) const
```

AST · строки 152–157

```
154 Вызывает InJsonObject->SetStringField(TEXT("parameterCategory"), Parameter.Category)
155 Вызывает InJsonObject->SetStringField(TEXT("parameterName"), Parameter.Name)
156 Вызывает InJsonObject->SetStringField(TEXT("parameterValue"), Parameter.Value.Get(FString()))
```

<a id="sym-241447"></a>

## OBS::FCreateSceneRequest::FCreateSceneRequest

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSMessages.cpp, строка 159 · function

```
OBS::FCreateSceneRequest::FCreateSceneRequest(const FString & InSceneName)
```

AST · строки 159–163

```
160 Инициализирует — : FOperation(EOperationCode::Request, TEXT("CreateScene")) , SceneName(InSceneName)
162 Пустое тело функции.
```

<a id="sym-241448"></a>

## OBS::FCreateSceneRequest::EncodeToObject

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSMessages.cpp, строка 165 · function

```
void OBS::FCreateSceneRequest::EncodeToObject(const TSharedPtr<FJsonObject> & InJsonObject) const
```

AST · строки 165–168

```
167 Вызывает InJsonObject->SetStringField(TEXT("sceneName"), SceneName)
```

<a id="sym-241449"></a>

## OBS::FGetSceneItemListRequest::FGetSceneItemListRequest

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSMessages.cpp, строка 170 · function

```
OBS::FGetSceneItemListRequest::FGetSceneItemListRequest(const FScene & InScene)
```

AST · строки 170–174

```
171 Инициализирует — : FOperation(EOperationCode::Request, TEXT("GetSceneItemList")) , Scene(InScene)
173 Пустое тело функции.
```

<a id="sym-241450"></a>

## OBS::FGetSceneItemListRequest::EncodeToObject

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSMessages.cpp, строка 176 · function

```
void OBS::FGetSceneItemListRequest::EncodeToObject(const TSharedPtr<FJsonObject> & InJsonObject) const
```

AST · строки 176–180

```
178 Вызывает InJsonObject->SetStringField(TEXT("sceneName"), Scene.Name)
179 Вызывает InJsonObject->SetStringField(TEXT("sceneUuid"), Scene.UniqueId)
```

<a id="sym-241451"></a>

## OBS::FGetRecordStatusRequest::FGetRecordStatusRequest

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSMessages.cpp, строка 182 · function

```
OBS::FGetRecordStatusRequest::FGetRecordStatusRequest()
```

AST · строки 182–185

```
183 Инициализирует — : FOperation(EOperationCode::Request, TEXT("GetRecordStatus"))
184 Пустое тело функции.
```

<a id="sym-241452"></a>

## OBS::FStartRecordRequest::FStartRecordRequest

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSMessages.cpp, строка 187 · function

```
OBS::FStartRecordRequest::FStartRecordRequest()
```

AST · строки 187–190

```
188 Инициализирует — : FOperation(EOperationCode::Request, TEXT("StartRecord"))
189 Пустое тело функции.
```

<a id="sym-241453"></a>

## OBS::FStopRecordRequest::FStopRecordRequest

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSMessages.cpp, строка 192 · function

```
OBS::FStopRecordRequest::FStopRecordRequest()
```

AST · строки 192–195

```
193 Инициализирует — : FOperation(EOperationCode::Request, TEXT("StopRecord"))
194 Пустое тело функции.
```

<a id="sym-241454"></a>

## OBS::FPauseRecordRequest::FPauseRecordRequest

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSMessages.cpp, строка 197 · function

```
OBS::FPauseRecordRequest::FPauseRecordRequest()
```

AST · строки 197–200

```
198 Инициализирует — : FOperation(EOperationCode::Request, TEXT("PauseRecord"))
199 Пустое тело функции.
```

<a id="sym-241455"></a>

## OBS::FResumeRecordRequest::FResumeRecordRequest

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSMessages.cpp, строка 202 · function

```
OBS::FResumeRecordRequest::FResumeRecordRequest()
```

AST · строки 202–205

```
203 Инициализирует — : FOperation(EOperationCode::Request, TEXT("ResumeRecord"))
204 Пустое тело функции.
```

<a id="sym-241456"></a>

## OBS::FGetInputListRequest::FGetInputListRequest

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSMessages.cpp, строка 207 · function

```
OBS::FGetInputListRequest::FGetInputListRequest(const FString & InInputKind)
```

AST · строки 207–211

```
208 Инициализирует — : FOperation(EOperationCode::Request, TEXT("GetInputList")) , InputKind(InInputKind)
210 Пустое тело функции.
```

<a id="sym-241457"></a>

## OBS::FGetInputListRequest::EncodeToObject

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSMessages.cpp, строка 213 · function

```
void OBS::FGetInputListRequest::EncodeToObject(const TSharedPtr<FJsonObject> & InJsonObject) const
```

AST · строки 213–216

```
215 Вызывает InJsonObject->SetStringField(TEXT("inputKind"), InputKind)
```

<a id="sym-241458"></a>

## OBS::FGetInputSettingsRequest::FGetInputSettingsRequest

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSMessages.cpp, строка 218 · function

```
OBS::FGetInputSettingsRequest::FGetInputSettingsRequest(const FString & InInputName,const FString & InInputUniqueId)
```

AST · строки 218–223

```
219 Инициализирует — : FOperation(EOperationCode::Request, TEXT("GetInputSettings")) , InputName(InInputName) , InputUniqueId(InInputUniqueId)
222 Пустое тело функции.
```

<a id="sym-241459"></a>

## OBS::FGetInputSettingsRequest::EncodeToObject

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSMessages.cpp, строка 225 · function

```
void OBS::FGetInputSettingsRequest::EncodeToObject(const TSharedPtr<FJsonObject> & InJsonObject) const
```

AST · строки 225–229

```
227 Вызывает InJsonObject->SetStringField(TEXT("inputName"), InputName)
228 Вызывает InJsonObject->SetStringField(TEXT("inputUuid"), InputUniqueId)
```

<a id="sym-241460"></a>

## OBS::FGetInputDefaultSettingsRequest::FGetInputDefaultSettingsRequest

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSMessages.cpp, строка 231 · function

```
OBS::FGetInputDefaultSettingsRequest::FGetInputDefaultSettingsRequest(const FString & InInputKind)
```

AST · строки 231–235

```
232 Инициализирует — : FOperation(EOperationCode::Request, TEXT("GetInputDefaultSettings")) , InputKind(InInputKind)
234 Пустое тело функции.
```

<a id="sym-241461"></a>

## OBS::FGetInputDefaultSettingsRequest::EncodeToObject

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSMessages.cpp, строка 237 · function

```
void OBS::FGetInputDefaultSettingsRequest::EncodeToObject(const TSharedPtr<FJsonObject> & InJsonObject) const
```

AST · строки 237–240

```
239 Вызывает InJsonObject->SetStringField(TEXT("inputKind"), InputKind)
```

<a id="sym-241462"></a>

## OBS::FSetInputSettingsRequest::FSetInputSettingsRequest

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSMessages.cpp, строка 242 · function

```
OBS::FSetInputSettingsRequest::FSetInputSettingsRequest(const FString & InInputName,const FString & InInputUniqueId,const TSharedPtr<FJsonObject> & InInputSettings)
```

AST · строки 242–251

```
246 Инициализирует — : FOperation(EOperationCode::Request, TEXT("SetInputSettings")) , InputName(InInputName) , InputUniqueId(InInputUniqueId) , InputSettings(InInputSettings)
250 Пустое тело функции.
```

<a id="sym-241463"></a>

## OBS::FSetInputSettingsRequest::EncodeToObject

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSMessages.cpp, строка 253 · function

```
void OBS::FSetInputSettingsRequest::EncodeToObject(const TSharedPtr<FJsonObject> & InJsonObject) const
```

AST · строки 253–258

```
255 Вызывает InJsonObject->SetStringField(TEXT("inputName"), InputName)
256 Вызывает InJsonObject->SetStringField(TEXT("inputUuid"), InputUniqueId)
257 Вызывает InJsonObject->SetObjectField(TEXT("inputSettings"), InputSettings)
```

<a id="sym-241464"></a>

## OBS::FCreateInputRequest::FCreateInputRequest

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSMessages.cpp, строка 260 · function

```
OBS::FCreateInputRequest::FCreateInputRequest(const FScene & InScene,const FString & InInputName,const FString & InInputKind,const TSharedPtr<FJsonObject> & InInputSettings,const bool bIsSceneItemEnabled)
```

AST · строки 260–273

```
266 Инициализирует — : FOperation(EOperationCode::Request, TEXT("CreateInput")) , Scene(InScene) , InputName(InInputName) , InputKind(InInputKind) , InputSettings(InInputSettings) , bIsSceneItemEnabled(bIsSceneItemEnabled)
272 Пустое тело функции.
```

<a id="sym-241465"></a>

## OBS::FCreateInputRequest::EncodeToObject

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSMessages.cpp, строка 275 · function

```
void OBS::FCreateInputRequest::EncodeToObject(const TSharedPtr<FJsonObject> & InJsonObject) const
```

AST · строки 275–283

```
277 Вызывает InJsonObject->SetStringField(TEXT("sceneName"), Scene.Name)
278 Вызывает InJsonObject->SetStringField(TEXT("sceneUuid"), Scene.UniqueId)
279 Вызывает InJsonObject->SetStringField(TEXT("inputName"), InputName)
280 Вызывает InJsonObject->SetStringField(TEXT("inputKind"), InputKind)
281 Вызывает InJsonObject->SetObjectField(TEXT("inputSettings"), InputSettings)
282 Вызывает InJsonObject->SetBoolField(TEXT("sceneItemEnabled"), bIsSceneItemEnabled)
```

<a id="sym-241466"></a>

## OBS::FGetCurrentProgramSceneRequest::FGetCurrentProgramSceneRequest

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSMessages.cpp, строка 285 · function

```
OBS::FGetCurrentProgramSceneRequest::FGetCurrentProgramSceneRequest()
```

AST · строки 285–288

```
286 Инициализирует — : FOperation(EOperationCode::Request, TEXT("GetCurrentProgramScene"))
287 Пустое тело функции.
```

<a id="sym-241467"></a>

## OBS::FSetCurrentProgramSceneRequest::FSetCurrentProgramSceneRequest

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSMessages.cpp, строка 290 · function

```
OBS::FSetCurrentProgramSceneRequest::FSetCurrentProgramSceneRequest(const FScene & InScene)
```

AST · строки 290–294

```
291 Инициализирует — : FOperation(EOperationCode::Request, TEXT("SetCurrentProgramScene")) , Scene(InScene)
293 Пустое тело функции.
```

<a id="sym-241468"></a>

## OBS::FSetCurrentProgramSceneRequest::EncodeToObject

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSMessages.cpp, строка 296 · function

```
void OBS::FSetCurrentProgramSceneRequest::EncodeToObject(const TSharedPtr<FJsonObject> & InJsonObject) const
```

AST · строки 296–300

```
298 Вызывает InJsonObject->SetStringField(TEXT("sceneName"), Scene.Name)
299 Вызывает InJsonObject->SetStringField(TEXT("sceneUuid"), Scene.UniqueId)
```

<a id="sym-241469"></a>

## OBS::FSetSceneItemTransformRequest::FSetSceneItemTransformRequest

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSMessages.cpp, строка 302 · function

```
OBS::FSetSceneItemTransformRequest::FSetSceneItemTransformRequest(const FScene & InScene,const FSceneItem & InSceneItem,const FSceneItem::FSceneItemTransform & InSceneItemTransform)
```

AST · строки 302–311

```
306 Инициализирует — : FOperation(EOperationCode::Request, TEXT("SetSceneItemTransform")) , Scene(InScene) , SceneItem(InSceneItem) , SceneItemTransform(InSceneItemTransform)
310 Пустое тело функции.
```

<a id="sym-241470"></a>

## OBS::FSetSceneItemTransformRequest::EncodeToObject

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSMessages.cpp, строка 313 · function

```
void OBS::FSetSceneItemTransformRequest::EncodeToObject(const TSharedPtr<FJsonObject> & InJsonObject) const
```

AST · строки 313–321

```
315 Вызывает InJsonObject->SetStringField(TEXT("sceneName"), Scene.Name)
316 Вызывает InJsonObject->SetStringField(TEXT("sceneUuid"), Scene.UniqueId)
317 Вызывает InJsonObject->SetNumberField(TEXT("sceneItemId"), SceneItem.SceneItemId)
319 Объявляет — const TSharedPtr<FJsonObject> SceneItemTransformObject = SceneItemTransform.Encode();
320 Вызывает InJsonObject->SetObjectField(TEXT("sceneItemTransform"), SceneItemTransformObject)
```

<a id="sym-241471"></a>

## OBS::FCreateRecordChapterRequest::FCreateRecordChapterRequest

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSMessages.cpp, строка 323 · function

```
OBS::FCreateRecordChapterRequest::FCreateRecordChapterRequest(const FString & InChapterName)
```

AST · строки 323–327

```
324 Инициализирует — : FOperation(EOperationCode::Request, TEXT("CreateRecordChapter")) , ChapterName(InChapterName)
326 Пустое тело функции.
```

<a id="sym-241472"></a>

## OBS::FCreateRecordChapterRequest::EncodeToObject

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSMessages.cpp, строка 329 · function

```
void OBS::FCreateRecordChapterRequest::EncodeToObject(const TSharedPtr<FJsonObject> & InJsonObject) const
```

AST · строки 329–332

```
331 Вызывает InJsonObject->SetStringField(TEXT("chapterName"), ChapterName)
```

<a id="sym-241473"></a>

## OBS::FIdentifyRequest::FIdentifyRequest

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSMessages.cpp, строка 334 · function

```
OBS::FIdentifyRequest::FIdentifyRequest()
```

AST · строки 334–337

```
335 Инициализирует — : FOperation(EOperationCode::Identify, TEXT("Identify"))
336 Пустое тело функции.
```

<a id="sym-241474"></a>

## OBS::FIdentifyRequest::EncodeToObject

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSMessages.cpp, строка 339 · function

```
void OBS::FIdentifyRequest::EncodeToObject(const TSharedPtr<FJsonObject> & InJsonObject) const
```

AST · строки 339–343

```
341 Вызывает InJsonObject->SetNumberField(TEXT("rpcVersion"), RPCVersion)
342 Вызывает InJsonObject->SetNumberField(TEXT("eventSubscriptions"), EventSubscriptions)
```

<a id="sym-241475"></a>

## OBS::FOperation::FOperation

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSMessages.h, строка 33 · prototype

```
OBS::FOperation::FOperation(const EOperationCode InOperationCode,const FString & InOperationName)
```

[Разбор связанной реализации](symbols-0242.md#sym-241434)

<a id="sym-241476"></a>

## OBS::FOperation::~FOperation

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSMessages.h, строка 34 · prototype

```
OBS::FOperation::~FOperation()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-241477"></a>

## OBS::FOperation::Encode

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSMessages.h, строка 40 · prototype

```
FString OBS::FOperation::Encode() const
```

[Разбор связанной реализации](symbols-0242.md#sym-241435)

<a id="sym-241478"></a>

## OBS::FOperation::EncodeToObject

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSMessages.h, строка 43 · prototype

```
void OBS::FOperation::EncodeToObject(const TSharedPtr<FJsonObject> & InJsonObject) const
```

[Разбор связанной реализации](symbols-0242.md#sym-241436)

Комментарий исходника

```
Adds/Updates fields in the given JsonObject.
```

<a id="sym-241479"></a>

## OBS::FOperation::EncodeInternal

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSMessages.h, строка 49 · prototype

```
TSharedPtr<FJsonObject> OBS::FOperation::EncodeInternal(const TSharedPtr<FJsonObject> & InRootObject) const
```

[Разбор связанной реализации](symbols-0242.md#sym-241437)

Комментарий исходника

```
Adds to the given JsonObject or creates a new one if not valid.
```

<a id="sym-241480"></a>

## OBS::FOperation::EncodeInternal

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSMessages.h, строка 52 · prototype

```
TSharedPtr<FJsonObject> OBS::FOperation::EncodeInternal(const TSharedPtr<FJsonObject> & InRootObject,TSharedPtr<FJsonObject> & OutPayloadDataObject) const
```

[Разбор связанной реализации](symbols-0242.md#sym-241438)

Комментарий исходника

```
Adds to the given JsonObject or creates a new one if not valid. Outputs a PayloadDataObject (d::requestData, etc.)
```

<a id="sym-241481"></a>

## OBS::TBatchRequest::TBatchRequest

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSMessages.h, строка 58 · prototype

```
OBS::TBatchRequest::TBatchRequest(const TArray<RequestType> & InRequests)
```

[Разбор связанной реализации](symbols-0242.md#sym-241518)

<a id="sym-241482"></a>

## OBS::TBatchRequest::Encode

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSMessages.h, строка 62 · prototype

```
FString OBS::TBatchRequest::Encode() const
```

[Разбор связанной реализации](symbols-0242.md#sym-241519)

<a id="sym-241483"></a>

## OBS::FGetSceneListRequest::FGetSceneListRequest

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSMessages.h, строка 67 · prototype

```
OBS::FGetSceneListRequest::FGetSceneListRequest()
```

[Разбор связанной реализации](symbols-0242.md#sym-241440)

<a id="sym-241484"></a>

## OBS::FGetSceneListResponse::Decode

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSMessages.h, строка 78 · prototype

```
FGetSceneListResponse OBS::FGetSceneListResponse::Decode(const TSharedPtr<FJsonObject> & InJsonObject)
```

[Разбор связанной реализации](symbols-0242.md#sym-241442)

<a id="sym-241485"></a>

## OBS::FGetProfileParameterRequest::FGetProfileParameterRequest

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSMessages.h, строка 83 · prototype

```
OBS::FGetProfileParameterRequest::FGetProfileParameterRequest(const FString & InParameterCategory,const FString & InParameterName)
```

[Разбор связанной реализации](symbols-0242.md#sym-241443)

<a id="sym-241486"></a>

## OBS::FGetProfileParameterRequest::EncodeToObject

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSMessages.h, строка 87 · prototype

```
void OBS::FGetProfileParameterRequest::EncodeToObject(const TSharedPtr<FJsonObject> & InJsonObject) const
```

[Разбор связанной реализации](symbols-0242.md#sym-241444)

<a id="sym-241487"></a>

## OBS::FSetProfileParameterRequest::FSetProfileParameterRequest

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSMessages.h, строка 92 · prototype

```
OBS::FSetProfileParameterRequest::FSetProfileParameterRequest(const FString & InParameterCategory,const FString & InParameterName,const FString & InParameterValue)
```

[Разбор связанной реализации](symbols-0242.md#sym-241445)

<a id="sym-241488"></a>

## OBS::FSetProfileParameterRequest::EncodeToObject

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSMessages.h, строка 96 · prototype

```
void OBS::FSetProfileParameterRequest::EncodeToObject(const TSharedPtr<FJsonObject> & InJsonObject) const
```

[Разбор связанной реализации](symbols-0242.md#sym-241446)

<a id="sym-241489"></a>

## OBS::FCreateSceneRequest::FCreateSceneRequest

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSMessages.h, строка 101 · prototype

```
OBS::FCreateSceneRequest::FCreateSceneRequest(const FString & InSceneName)
```

[Разбор связанной реализации](symbols-0242.md#sym-241447)

<a id="sym-241490"></a>

## OBS::FCreateSceneRequest::EncodeToObject

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSMessages.h, строка 105 · prototype

```
void OBS::FCreateSceneRequest::EncodeToObject(const TSharedPtr<FJsonObject> & InJsonObject) const
```

[Разбор связанной реализации](symbols-0242.md#sym-241448)

<a id="sym-241491"></a>

## OBS::FGetSceneItemListRequest::FGetSceneItemListRequest

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSMessages.h, строка 110 · prototype

```
OBS::FGetSceneItemListRequest::FGetSceneItemListRequest(const FScene & InScene)
```

[Разбор связанной реализации](symbols-0242.md#sym-241449)

<a id="sym-241492"></a>

## OBS::FGetSceneItemListRequest::EncodeToObject

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSMessages.h, строка 114 · prototype

```
void OBS::FGetSceneItemListRequest::EncodeToObject(const TSharedPtr<FJsonObject> & InJsonObject) const
```

[Разбор связанной реализации](symbols-0242.md#sym-241450)

<a id="sym-241493"></a>

## OBS::FGetRecordStatusRequest::FGetRecordStatusRequest

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSMessages.h, строка 119 · prototype

```
OBS::FGetRecordStatusRequest::FGetRecordStatusRequest()
```

[Разбор связанной реализации](symbols-0242.md#sym-241451)

<a id="sym-241494"></a>

## OBS::FGetRecordStatusResponse::Decode

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSMessages.h, строка 130 · prototype

```
FGetRecordStatusResponse OBS::FGetRecordStatusResponse::Decode(const TSharedPtr<FJsonObject> & InJsonObject)
```

[Разбор связанной реализации](symbols-0242.md#sym-241441)

<a id="sym-241495"></a>

## OBS::FStartRecordRequest::FStartRecordRequest

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSMessages.h, строка 135 · prototype

```
OBS::FStartRecordRequest::FStartRecordRequest()
```

[Разбор связанной реализации](symbols-0242.md#sym-241452)

<a id="sym-241496"></a>

## OBS::FStopRecordRequest::FStopRecordRequest

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSMessages.h, строка 140 · prototype

```
OBS::FStopRecordRequest::FStopRecordRequest()
```

[Разбор связанной реализации](symbols-0242.md#sym-241453)

<a id="sym-241497"></a>

## OBS::FPauseRecordRequest::FPauseRecordRequest

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSMessages.h, строка 145 · prototype

```
OBS::FPauseRecordRequest::FPauseRecordRequest()
```

[Разбор связанной реализации](symbols-0242.md#sym-241454)

<a id="sym-241498"></a>

## OBS::FResumeRecordRequest::FResumeRecordRequest

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSMessages.h, строка 150 · prototype

```
OBS::FResumeRecordRequest::FResumeRecordRequest()
```

[Разбор связанной реализации](symbols-0242.md#sym-241455)

<a id="sym-241499"></a>

## OBS::FGetInputListRequest::FGetInputListRequest

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSMessages.h, строка 155 · prototype

```
OBS::FGetInputListRequest::FGetInputListRequest(const FString & InInputKind)
```

[Разбор связанной реализации](symbols-0242.md#sym-241456)

<a id="sym-241500"></a>

## OBS::FGetInputListRequest::EncodeToObject

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSMessages.h, строка 157 · prototype

```
void OBS::FGetInputListRequest::EncodeToObject(const TSharedPtr<FJsonObject> & InJsonObject) const
```

[Разбор связанной реализации](symbols-0242.md#sym-241457)

<a id="sym-241501"></a>

## OBS::FGetInputSettingsRequest::FGetInputSettingsRequest

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSMessages.h, строка 165 · prototype

```
OBS::FGetInputSettingsRequest::FGetInputSettingsRequest(const FString & InInputName,const FString & InInputUniqueId)
```

[Разбор связанной реализации](symbols-0242.md#sym-241458)

<a id="sym-241502"></a>

## OBS::FGetInputSettingsRequest::EncodeToObject

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSMessages.h, строка 167 · prototype

```
void OBS::FGetInputSettingsRequest::EncodeToObject(const TSharedPtr<FJsonObject> & InJsonObject) const
```

[Разбор связанной реализации](symbols-0242.md#sym-241459)

<a id="sym-241503"></a>

## OBS::FGetInputDefaultSettingsRequest::FGetInputDefaultSettingsRequest

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSMessages.h, строка 176 · prototype

```
OBS::FGetInputDefaultSettingsRequest::FGetInputDefaultSettingsRequest(const FString & InInputKind)
```

[Разбор связанной реализации](symbols-0242.md#sym-241460)

<a id="sym-241504"></a>

## OBS::FGetInputDefaultSettingsRequest::EncodeToObject

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSMessages.h, строка 178 · prototype

```
void OBS::FGetInputDefaultSettingsRequest::EncodeToObject(const TSharedPtr<FJsonObject> & InJsonObject) const
```

[Разбор связанной реализации](symbols-0242.md#sym-241461)

<a id="sym-241505"></a>

## OBS::FSetInputSettingsRequest::FSetInputSettingsRequest

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSMessages.h, строка 186 · prototype

```
OBS::FSetInputSettingsRequest::FSetInputSettingsRequest(const FString & InInputName,const FString & InInputUniqueId,const TSharedPtr<FJsonObject> & InInputSettings)
```

[Разбор связанной реализации](symbols-0242.md#sym-241462)

<a id="sym-241506"></a>

## OBS::FSetInputSettingsRequest::EncodeToObject

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSMessages.h, строка 188 · prototype

```
void OBS::FSetInputSettingsRequest::EncodeToObject(const TSharedPtr<FJsonObject> & InJsonObject) const
```

[Разбор связанной реализации](symbols-0242.md#sym-241463)

<a id="sym-241507"></a>

## OBS::FCreateInputRequest::FCreateInputRequest

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSMessages.h, строка 200 · prototype

```
OBS::FCreateInputRequest::FCreateInputRequest(const FScene & InScene,const FString & InInputName,const FString & InInputKind,const TSharedPtr<FJsonObject> & InInputSettings,const bool bIsSceneItemEnabled=true)
```

[Разбор связанной реализации](symbols-0242.md#sym-241464)

<a id="sym-241508"></a>

## OBS::FCreateInputRequest::EncodeToObject

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSMessages.h, строка 203 · prototype

```
void OBS::FCreateInputRequest::EncodeToObject(const TSharedPtr<FJsonObject> & InJsonObject) const
```

[Разбор связанной реализации](symbols-0242.md#sym-241465)

<a id="sym-241509"></a>

## OBS::FGetCurrentProgramSceneRequest::FGetCurrentProgramSceneRequest

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSMessages.h, строка 217 · prototype

```
OBS::FGetCurrentProgramSceneRequest::FGetCurrentProgramSceneRequest()
```

[Разбор связанной реализации](symbols-0242.md#sym-241466)

<a id="sym-241510"></a>

## OBS::FSetCurrentProgramSceneRequest::FSetCurrentProgramSceneRequest

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSMessages.h, строка 222 · prototype

```
OBS::FSetCurrentProgramSceneRequest::FSetCurrentProgramSceneRequest(const FScene & InScene)
```

[Разбор связанной реализации](symbols-0242.md#sym-241467)

<a id="sym-241511"></a>

## OBS::FSetCurrentProgramSceneRequest::EncodeToObject

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSMessages.h, строка 224 · prototype

```
void OBS::FSetCurrentProgramSceneRequest::EncodeToObject(const TSharedPtr<FJsonObject> & InJsonObject) const
```

[Разбор связанной реализации](symbols-0242.md#sym-241468)

<a id="sym-241512"></a>

## OBS::FSetSceneItemTransformRequest::FSetSceneItemTransformRequest

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSMessages.h, строка 232 · prototype

```
OBS::FSetSceneItemTransformRequest::FSetSceneItemTransformRequest(const FScene & InScene,const FSceneItem & InSceneItem,const FSceneItem::FSceneItemTransform & InSceneItemTransform)
```

[Разбор связанной реализации](symbols-0242.md#sym-241469)

<a id="sym-241513"></a>

## OBS::FSetSceneItemTransformRequest::EncodeToObject

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSMessages.h, строка 234 · prototype

```
void OBS::FSetSceneItemTransformRequest::EncodeToObject(const TSharedPtr<FJsonObject> & InJsonObject) const
```

[Разбор связанной реализации](symbols-0242.md#sym-241470)

<a id="sym-241514"></a>

## OBS::FCreateRecordChapterRequest::FCreateRecordChapterRequest

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSMessages.h, строка 244 · prototype

```
OBS::FCreateRecordChapterRequest::FCreateRecordChapterRequest(const FString & InChapterName)
```

[Разбор связанной реализации](symbols-0242.md#sym-241471)

<a id="sym-241515"></a>

## OBS::FCreateRecordChapterRequest::EncodeToObject

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSMessages.h, строка 246 · prototype

```
void OBS::FCreateRecordChapterRequest::EncodeToObject(const TSharedPtr<FJsonObject> & InJsonObject) const
```

[Разбор связанной реализации](symbols-0242.md#sym-241472)

<a id="sym-241516"></a>

## OBS::FIdentifyRequest::FIdentifyRequest

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSMessages.h, строка 254 · prototype

```
OBS::FIdentifyRequest::FIdentifyRequest()
```

[Разбор связанной реализации](symbols-0242.md#sym-241473)

<a id="sym-241517"></a>

## OBS::FIdentifyRequest::EncodeToObject

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSMessages.h, строка 256 · prototype

```
void OBS::FIdentifyRequest::EncodeToObject(const TSharedPtr<FJsonObject> & InJsonObject) const
```

[Разбор связанной реализации](symbols-0242.md#sym-241474)

<a id="sym-241518"></a>

## OBS::TBatchRequest::TBatchRequest

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSMessages.inl, строка 12 · function

```
OBS::TBatchRequest::TBatchRequest(const TArray<RequestType> & InRequests)
```

AST · строки 12–16

```
13 Инициализирует — : FOperation(EOperationCode::RequestBatch, TEXT("BatchRequest")) , Requests(InRequests)
15 Пустое тело функции.
```

<a id="sym-241519"></a>

## OBS::TBatchRequest::Encode

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSMessages.inl, строка 19 · function

```
FString OBS::TBatchRequest::Encode() const
```

AST · строки 19–51

```
21 Объявляет — TSharedPtr<FJsonObject> DataObject = nullptr;
22 Объявляет — const TSharedPtr<FJsonObject> RootObject = EncodeInternal(nullptr, DataObject);
24 Если (!ensureAlways(DataObject.IsValid()))
26   Возвращает FString()
29 Объявляет — TArray<TSharedPtr<FJsonValue>> RequestObjects;
30 Вызывает RequestObjects.Reserve(Requests.Num())
32 Вызывает Algo::Transform(Requests, RequestObjects, [](const RequestType& InRequest) -> TSharedPtr<FJsonValue> { const TSharedPtr<FJsonObject> RequestObject = MakeShared<FJsonObject>(); RequestObject->SetNumberField(TEXT("requestId"), InRequest.Id); RequestObject->SetStringField(TEXT("requestType"), InRequest.OperationName); const TSharedPtr<FJsonObject> RequestDataObject = MakeShared<FJsonObject>(); InRequest.EncodeToObject(RequestDataObject); RequestObject->SetObjectField(TEXT("requestData"), RequestDataObject); return MakeShared<FJsonValueObject>(RequestObject); })
47 Объявляет — constexpr const TCHAR* RequestsFieldName = TEXT("requests");
48 Вызывает DataObject->SetArrayField(RequestsFieldName, RequestObjects)
50 Возвращает JsonToString(RootObject.ToSharedRef())
```

<a id="sym-241520"></a>

## OBS::TBatchRequest::Encode::__anon9ad694e90102

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSMessages.inl, строка 33 · function

```
TSharedPtr<FJsonValue> OBS::TBatchRequest::Encode::__anon9ad694e90102(const RequestType& InRequest)
```

Лямбда AST · строки 33–45

```
32 Захват лямбды — []
34 Объявляет — const TSharedPtr<FJsonObject> RequestObject = MakeShared<FJsonObject>();
36 Вызывает RequestObject->SetNumberField(TEXT("requestId"), InRequest.Id)
37 Вызывает RequestObject->SetStringField(TEXT("requestType"), InRequest.OperationName)
39 Объявляет — const TSharedPtr<FJsonObject> RequestDataObject = MakeShared<FJsonObject>();
40 Вызывает InRequest.EncodeToObject(RequestDataObject)
42 Вызывает RequestObject->SetObjectField(TEXT("requestData"), RequestDataObject)
44 Возвращает MakeShared<FJsonValueObject>(RequestObject)
```

<a id="sym-241521"></a>

## OBS::Private::BoundsTypeToString

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSTypes.cpp, строка 15 · function

```
FString OBS::Private::BoundsTypeToString(const FSceneItem::FSceneItemTransform::EBoundsType InBoundsType)
```

AST · строки 15–41

```
17 Выбор ветви — switch (InBoundsType)
19   Ветка FSceneItem::FSceneItemTransform::EBoundsType::StretchToBounds
20     Возвращает TEXT("OBS_BOUNDS_STRETCH")
22   Ветка FSceneItem::FSceneItemTransform::EBoundsType::ScaleToInnerBounds
23     Возвращает TEXT("OBS_BOUNDS_SCALE_INNER")
25   Ветка FSceneItem::FSceneItemTransform::EBoundsType::ScaleToOuterBounds
26     Возвращает TEXT("OBS_BOUNDS_SCALE_OUTER")
28   Ветка FSceneItem::FSceneItemTransform::EBoundsType::ScaleToWidthOfBounds
29     Возвращает TEXT("OBS_BOUNDS_SCALE_TO_WIDTH")
31   Ветка FSceneItem::FSceneItemTransform::EBoundsType::ScaleToHeightOfBounds
32     Возвращает TEXT("OBS_BOUNDS_SCALE_TO_HEIGHT")
34   Ветка FSceneItem::FSceneItemTransform::EBoundsType::MaximumSizeOnly
35     Возвращает TEXT("OBS_BOUNDS_MAX_ONLY")
37   Ветка FSceneItem::FSceneItemTransform::EBoundsType::None
38   Ветка default
39     Возвращает TEXT("OBS_BOUNDS_NONE")
```

<a id="sym-241522"></a>

## OBS::Private::BoundsTypeFromString

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSTypes.cpp, строка 43 · function

```
FSceneItem::FSceneItemTransform::EBoundsType OBS::Private::BoundsTypeFromString(const FString & InBoundsTypeString)
```

AST · строки 43–71

```
45 Если (InBoundsTypeString == TEXT("OBS_BOUNDS_STRETCH"))
47   Возвращает FSceneItem::FSceneItemTransform::EBoundsType::StretchToBounds
49 Иначе
49   Если (InBoundsTypeString == TEXT("OBS_BOUNDS_SCALE_INNER"))
51     Возвращает FSceneItem::FSceneItemTransform::EBoundsType::ScaleToInnerBounds
53   Иначе
53     Если (InBoundsTypeString == TEXT("OBS_BOUNDS_SCALE_OUTER"))
55       Возвращает FSceneItem::FSceneItemTransform::EBoundsType::ScaleToOuterBounds
57     Иначе
57       Если (InBoundsTypeString == TEXT("OBS_BOUNDS_SCALE_TO_WIDTH"))
59         Возвращает FSceneItem::FSceneItemTransform::EBoundsType::ScaleToWidthOfBounds
61       Иначе
61         Если (InBoundsTypeString == TEXT("OBS_BOUNDS_SCALE_TO_HEIGHT"))
63           Возвращает FSceneItem::FSceneItemTransform::EBoundsType::ScaleToHeightOfBounds
65         Иначе
65           Если (InBoundsTypeString == TEXT("OBS_BOUNDS_MAX_ONLY"))
67             Возвращает FSceneItem::FSceneItemTransform::EBoundsType::MaximumSizeOnly
70 Возвращает FSceneItem::FSceneItemTransform::EBoundsType::None
```

<a id="sym-241523"></a>

## OBS::FScene::Decode

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSTypes.cpp, строка 74 · function

```
FScene OBS::FScene::Decode(const TSharedPtr<FJsonObject> & InJsonObject)
```

AST · строки 74–91

```
76 Объявляет — FScene Scene;
78 Если (InJsonObject.IsValid())
80   Объявляет — FString SceneName;
81   Вызывает InJsonObject->TryGetStringField(TEXT("sceneName"), SceneName)
83   Объявляет — FString SceneId;
84   Вызывает InJsonObject->TryGetStringField(TEXT("sceneUuid"), SceneId)
86   Записывает в Scene.Name значение SceneName
87   Записывает в Scene.UniqueId значение SceneId
90 Возвращает Scene
```

<a id="sym-241524"></a>

## OBS::FSceneItem::FSceneItemTransform::Encode

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSTypes.cpp, строка 93 · function

```
TSharedPtr<FJsonObject> OBS::FSceneItem::FSceneItemTransform::Encode() const
```

Границы Ctags · строки 93–122

```
95 Объявляет — TSharedPtr<FJsonObject> JsonObject = MakeShared<FJsonObject>();
97 Если (Alignment.IsSet())
99   Вызывает JsonObject->SetNumberField(TEXT("alignment"), static_cast<uint8>(Alignment.GetValue()))
102 Если (BoundsAlignment.IsSet())
104   Вызывает JsonObject->SetNumberField(TEXT("boundsAlignment"), static_cast<uint8>(BoundsAlignment.GetValue()))
107 Вызывает EncodeOptional(JsonObject, TEXT("boundsWidth"), BoundsWidth)
108 Вызывает EncodeOptional(JsonObject, TEXT("boundsHeight"), BoundsHeight)
110 Если (BoundsType.IsSet())
112   Вызывает JsonObject->SetStringField(TEXT("boundsType"), OBS::Private::BoundsTypeToString(BoundsType.GetValue()))
115 Вызывает EncodeOptional(JsonObject, TEXT("height"), Height)
116 Вызывает EncodeOptional(JsonObject, TEXT("width"), Width)
118 Вызывает EncodeOptional(JsonObject, TEXT("positionX"), TEXT("positionY"), Position)
119 Вызывает EncodeOptional(JsonObject, TEXT("scaleX"), TEXT("scaleY"), Scale)
121 Возвращает JsonObject
```

<a id="sym-241525"></a>

## OBS::FSceneItem::FSceneItemTransform::Decode

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSTypes.cpp, строка 124 · function

```
FSceneItem::FSceneItemTransform OBS::FSceneItem::FSceneItemTransform::Decode(const TSharedPtr<FJsonObject> & InJsonObject)
```

Границы Ctags · строки 124–158

```
126 Объявляет — FSceneItemTransform Transform;
127 Если (InJsonObject.IsValid())
129   Объявляет — uint8 AlignmentValue = 0;
130   Если (InJsonObject->TryGetNumberField(TEXT("alignment"), AlignmentValue))
132     Записывает в Transform.Alignment значение static_cast<EAlignment>(AlignmentValue)
135   Объявляет — uint8 BoundsAlignmentValue = 0;
136   Если (InJsonObject->TryGetNumberField(TEXT("boundsAlignment"), BoundsAlignmentValue))
138     Записывает в Transform.BoundsAlignment значение static_cast<EAlignment>(BoundsAlignmentValue)
141   Вызывает DecodeOptional(InJsonObject, TEXT("boundsWidth"), Transform.BoundsWidth)
142   Вызывает DecodeOptional(InJsonObject, TEXT("boundsHeight"), Transform.BoundsHeight)
144   Объявляет — FString BoundsTypeValue;
145   Если (InJsonObject->TryGetStringField(TEXT("boundsType"), BoundsTypeValue))
147     Записывает в Transform.BoundsType значение OBS::Private::BoundsTypeFromString(BoundsTypeValue)
150   Вызывает DecodeOptional(InJsonObject, TEXT("height"), Transform.Height)
151   Вызывает DecodeOptional(InJsonObject, TEXT("width"), Transform.Width)
153   Вызывает DecodeOptional(InJsonObject, TEXT("positionX"), TEXT("positionY"), Transform.Position)
154   Вызывает DecodeOptional(InJsonObject, TEXT("scaleX"), TEXT("scaleY"), Transform.Scale)
157 Возвращает Transform
```

<a id="sym-241526"></a>

## OBS::FSceneItem::Decode

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSTypes.cpp, строка 160 · function

```
FSceneItem OBS::FSceneItem::Decode(const TSharedPtr<FJsonObject> & InJsonObject)
```

AST · строки 160–208

```
162 Объявляет — FSceneItem SceneItem;
164 Если (InJsonObject.IsValid())
166   Объявляет — FString InputKind;
167   Вызывает InJsonObject->TryGetStringField(TEXT("inputKind"), InputKind)
169   Объявляет — bool bIsSceneItemEnabled = false;
170   Вызывает InJsonObject->TryGetBoolField(TEXT("sceneItemEnabled"), bIsSceneItemEnabled)
172   Объявляет — int32 SceneItemId = 0;
173   Вызывает InJsonObject->TryGetNumberField(TEXT("sceneItemId"), SceneItemId)
175   Объявляет — int32 SceneItemIndex = 0;
176   Вызывает InJsonObject->TryGetNumberField(TEXT("sceneItemIndex"), SceneItemIndex)
178   Объявляет — bool bIsSceneItemLocked = false;
179   Вызывает InJsonObject->TryGetBoolField(TEXT("sceneItemLocked"), bIsSceneItemLocked)
181   Объявляет — const TSharedPtr<FJsonObject>* SceneItemTransformObject = nullptr;
182   Если (InJsonObject->TryGetObjectField(TEXT("sceneItemTransform"), SceneItemTransformObject))
184     Записывает в SceneItem.SceneItemTransform значение FSceneItemTransform::Decode(*SceneItemTransformObject)
187   Объявляет — FString SourceName;
188   Вызывает InJsonObject->TryGetStringField(TEXT("sourceName"), SourceName)
190   Объявляет — FString SourceType;
191   Вызывает InJsonObject->TryGetStringField(TEXT("sourceType"), SourceType)
193   Объявляет — FString SourceId;
194   Вызывает InJsonObject->TryGetStringField(TEXT("sourceUuid"), SourceId)
196   Записывает в SceneItem.InputKind значение InputKind
197   Записывает в SceneItem.bIsSceneItemEnabled значение bIsSceneItemEnabled
198   Записывает в SceneItem.SceneItemId значение SceneItemId
199   Записывает в SceneItem.SceneItemIndex значение SceneItemIndex
200   Записывает в SceneItem.bIsSceneItemLocked значение bIsSceneItemLocked
202   Записывает в SceneItem.SourceName значение SourceName
203   Записывает в SceneItem.SourceType значение SourceType
204   Записывает в SceneItem.SourceUniqueId значение SourceId
207 Возвращает SceneItem
```

<a id="sym-241527"></a>

## OBS::FScene::Decode

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSTypes.h, строка 29 · prototype

```
FScene OBS::FScene::Decode(const TSharedPtr<FJsonObject> & InJsonObject)
```

[Разбор связанной реализации](symbols-0242.md#sym-241523)

Комментарий исходника

```
Decodes a JSON object into an FScene instance.

@param InJsonObject The JSON object to decode.
@return The decoded FScene instance.
```

<a id="sym-241528"></a>

## OBS::FSceneItem::FSceneItemTransform::Encode

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSTypes.h, строка 101 · prototype

```
TSharedPtr<FJsonObject> OBS::FSceneItem::FSceneItemTransform::Encode() const
```

[Разбор связанной реализации](symbols-0242.md#sym-241524)

Комментарий исходника

```
Encodes the transformation properties into a JSON object.

@return A shared pointer to the encoded JSON object.
```

<a id="sym-241529"></a>

## OBS::FSceneItem::FSceneItemTransform::Decode

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSTypes.h, строка 109 · prototype

```
FSceneItemTransform OBS::FSceneItem::FSceneItemTransform::Decode(const TSharedPtr<FJsonObject> & InJsonObject)
```

[Разбор связанной реализации](symbols-0242.md#sym-241525)

Комментарий исходника

```
Decodes a JSON object into an FSceneItemTransform instance.

@param InJsonObject The JSON object to decode.
@return The decoded FSceneItemTransform instance.
```

<a id="sym-241530"></a>

## OBS::FSceneItem::Decode

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSTypes.h, строка 148 · prototype

```
FSceneItem OBS::FSceneItem::Decode(const TSharedPtr<FJsonObject> & InJsonObject)
```

[Разбор связанной реализации](symbols-0242.md#sym-241526)

Комментарий исходника

```
Decodes a JSON object into an FSceneItem instance.

@param InJsonObject The JSON object to decode.
@return The decoded FSceneItem instance.
```

<a id="sym-241531"></a>

## OBS::FSceneItem::operator ==

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSTypes.h, строка 156 · function

```
bool OBS::FSceneItem::operator ==(const FSceneItem & InOther) const
```

AST · строки 156–160

```
158 Возвращает InputKind == InOther.InputKind && SourceName == InOther.SourceName
```

<a id="sym-241532"></a>

## OBS::FParameter::operator ==

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSTypes.h, строка 183 · function

```
bool OBS::FParameter::operator ==(const FParameter & InOther) const
```

AST · строки 183–186

```
185 Возвращает Category == InOther.Category && Name == InOther.Name
```

<a id="sym-241533"></a>

## OBS::JsonToString

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSUtils.cpp, строка 12 · function

```
FString OBS::JsonToString(const TSharedRef<FJsonObject> & InJsonObject)
```

AST · строки 12–24

```
14 Объявляет — FString JsonString;
16 Объявляет — TSharedRef<TJsonWriter<>> Writer = TJsonWriterFactory<TCHAR, TPrettyJsonPrintPolicy<TCHAR>>::Create(&JsonString);
17 Если (!FJsonSerializer::Serialize(InJsonObject, Writer))
20   Возвращает FString()
23 Возвращает JsonString
```

<a id="sym-241534"></a>

## OBS::StringToJson

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSUtils.cpp, строка 26 · function

```
TSharedPtr<FJsonObject> OBS::StringToJson(const FString & InJsonString)
```

AST · строки 26–38

```
28 Объявляет — TSharedPtr<FJsonObject> JsonObject = MakeShared<FJsonObject>();
30 Объявляет — const TSharedRef<TJsonReader<>> Reader = TJsonReaderFactory<>::Create(InJsonString);
31 Если (!FJsonSerializer::Deserialize(Reader, JsonObject))
34   Вызывает JsonObject.Reset()
37 Возвращает JsonObject
```

<a id="sym-241535"></a>

## OBS::JsonToString

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSUtils.h, строка 10 · prototype

```
FString OBS::JsonToString(const TSharedRef<FJsonObject> & InJsonObject)
```

[Разбор связанной реализации](symbols-0242.md#sym-241533)

Комментарий исходника

```
Converts a JSON object to its string representation.
```

<a id="sym-241536"></a>

## OBS::StringToJson

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSUtils.h, строка 13 · prototype

```
TSharedPtr<FJsonObject> OBS::StringToJson(const FString & InJsonString)
```

[Разбор связанной реализации](symbols-0242.md#sym-241534)

Комментарий исходника

```
Parses a JSON string and converts it to a JSON object.
```

<a id="sym-241537"></a>

## OBS::EncodeOptional

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSUtils.h, строка 17 · prototype

```
void OBS::EncodeOptional(TSharedPtr<FJsonObject> & InObject,const FString & InFieldName,const TOptional<ValueType> & InFieldValue)
```

Комментарий исходника

```
Sets the field only if the provided optional is set.
```

<a id="sym-241538"></a>

## OBS::EncodeOptional

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSUtils.h, строка 20 · prototype

```
void OBS::EncodeOptional(TSharedPtr<FJsonObject> & InObject,const FString & InFieldName,const TOptional<FString> & InFieldValue)
```

[Разбор связанной реализации](symbols-0242.md#sym-241545)

<a id="sym-241539"></a>

## OBS::EncodeOptional

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSUtils.h, строка 23 · prototype

```
void OBS::EncodeOptional(TSharedPtr<FJsonObject> & InObject,const FString & InFieldName,const TOptional<NumericValueType> & InFieldValue)
```

[Разбор связанной реализации](symbols-0242.md#sym-241546)

<a id="sym-241540"></a>

## OBS::EncodeOptional

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSUtils.h, строка 26 · prototype

```
void OBS::EncodeOptional(TSharedPtr<FJsonObject> & InObject,const FString & InFieldNameX,const FString & InFieldNameY,const TOptional<VectorType> & InFieldValue)
```

[Разбор связанной реализации](symbols-0242.md#sym-241547)

<a id="sym-241541"></a>

## OBS::DecodeOptional

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSUtils.h, строка 29 · prototype

```
void OBS::DecodeOptional(const TSharedPtr<FJsonObject> & InObject,const FString & InFieldName,TOptional<ValueType> & OutFieldValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-241542"></a>

## OBS::DecodeOptional

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSUtils.h, строка 32 · prototype

```
void OBS::DecodeOptional(const TSharedPtr<FJsonObject> & InObject,const FString & InFieldName,TOptional<FString> & OutFieldValue)
```

[Разбор связанной реализации](symbols-0242.md#sym-241548)

<a id="sym-241543"></a>

## OBS::DecodeOptional

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSUtils.h, строка 35 · prototype

```
void OBS::DecodeOptional(const TSharedPtr<FJsonObject> & InObject,const FString & InFieldName,TOptional<NumericValueType> & OutFieldValue)
```

[Разбор связанной реализации](symbols-0242.md#sym-241549)

<a id="sym-241544"></a>

## OBS::DecodeOptional

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSUtils.h, строка 38 · prototype

```
void OBS::DecodeOptional(const TSharedPtr<FJsonObject> & InObject,const FString & InFieldNameX,const FString & InFieldNameY,TOptional<VectorType> & OutFieldValue)
```

[Разбор связанной реализации](symbols-0242.md#sym-241550)

<a id="sym-241545"></a>

## OBS::EncodeOptional

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSUtils.inl, строка 11 · function

```
void OBS::EncodeOptional(TSharedPtr<FJsonObject> & InObject,const FString & InFieldName,const TOptional<FString> & InFieldValue)
```

AST · строки 11–17

```
13 Если (InFieldValue.IsSet())
15   Вызывает InObject->SetStringField(InFieldName, InFieldValue.GetValue())
```

<a id="sym-241546"></a>

## OBS::EncodeOptional

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSUtils.inl, строка 20 · function

```
void OBS::EncodeOptional(TSharedPtr<FJsonObject> & InObject,const FString & InFieldName,const TOptional<NumericValueType> & InFieldValue)
```

AST · строки 20–26

```
22 Если (InFieldValue.IsSet())
24   Вызывает InObject->SetNumberField(InFieldName, InFieldValue.GetValue())
```

<a id="sym-241547"></a>

## OBS::EncodeOptional

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSUtils.inl, строка 29 · function

```
void OBS::EncodeOptional(TSharedPtr<FJsonObject> & InObject,const FString & InFieldNameX,const FString & InFieldNameY,const TOptional<VectorType> & InFieldValue)
```

AST · строки 29–36

```
31 Если (InFieldValue.IsSet())
33   Вызывает InObject->SetNumberField(InFieldNameX, InFieldValue.GetValue().X)
34   Вызывает InObject->SetNumberField(InFieldNameY, InFieldValue.GetValue().Y)
```

<a id="sym-241548"></a>

## OBS::DecodeOptional

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSUtils.inl, строка 39 · function

```
void OBS::DecodeOptional(const TSharedPtr<FJsonObject> & InObject,const FString & InFieldName,TOptional<FString> & OutFieldValue)
```

AST · строки 39–46

```
41 Объявляет — FString Value;
42 Если (InObject->TryGetStringField(InFieldName, Value))
44   Записывает в OutFieldValue значение Value
```

<a id="sym-241549"></a>

## OBS::DecodeOptional

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSUtils.inl, строка 49 · function

```
void OBS::DecodeOptional(const TSharedPtr<FJsonObject> & InObject,const FString & InFieldName,TOptional<NumericValueType> & OutFieldValue)
```

AST · строки 49–56

```
51 Объявляет — NumericValueType Value;
52 Если (InObject->TryGetNumberField(InFieldName, Value))
54   Записывает в OutFieldValue значение Value
```

<a id="sym-241550"></a>

## OBS::DecodeOptional

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/OBSUtils.inl, строка 59 · function

```
void OBS::DecodeOptional(const TSharedPtr<FJsonObject> & InObject,const FString & InFieldNameX,const FString & InFieldNameY,TOptional<VectorType> & OutFieldValue)
```

AST · строки 59–82

```
61 Объявляет — bool bHasValue = false;
62 Объявляет — UE::Math::TVector2<typename VectorType::FReal> Value(EForceInit::ForceInitToZero);
64 Объявляет — typename VectorType::FReal ValueX;
65 Если (InObject->TryGetNumberField(InFieldNameX, ValueX))
67   Записывает в bHasValue значение true
68   Записывает в Value.X значение ValueX
71 Объявляет — typename VectorType::FReal ValueY;
72 Если (InObject->TryGetNumberField(InFieldNameY, ValueY))
74   Записывает в bHasValue значение true
75   Записывает в Value.Y значение ValueY
78 Если (bHasValue)
80   Записывает в OutFieldValue значение Value
```

<a id="sym-241551"></a>

## UE::Editor::InteractiveToolsFramework::TransformGizmoTests::GetTranslateDeltaAlongAxis

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/TransformGizmoTestUtilities.cpp, строка 11 · function

```
float UE::Editor::InteractiveToolsFramework::TransformGizmoTests::GetTranslateDeltaAlongAxis(const FTransform & InPreviousTransform,const FTransform & InNewTransform,const EAxis::Type InAxis)
```

AST · строки 11–20

```
13 Объявляет — const FVector AxisVector = InPreviousTransform.GetUnitAxis(InAxis);
15 Объявляет — const FVector PreviousLocation = InPreviousTransform.GetLocation();
16 Объявляет — const FVector NewLocation = InNewTransform.GetLocation();
17 Объявляет — const FVector Delta = NewLocation - PreviousLocation;
19 Возвращает FVector::DotProduct(Delta, AxisVector)
```

<a id="sym-241552"></a>

## UE::Editor::InteractiveToolsFramework::TransformGizmoTests::GetRotateDeltaOnAxis

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/TransformGizmoTestUtilities.cpp, строка 22 · function

```
float UE::Editor::InteractiveToolsFramework::TransformGizmoTests::GetRotateDeltaOnAxis(const FTransform & InPreviousTransform,const FTransform & InNewTransform,const EAxis::Type InAxis)
```

AST · строки 22–35

```
24 Объявляет — const FVector AxisVector = InPreviousTransform.GetUnitAxis(InAxis);
26 Объявляет — const FQuat PreviousRotation = InPreviousTransform.GetRotation();
27 Объявляет — const FQuat NewRotation = InNewTransform.GetRotation();
28 Объявляет — const FQuat Delta = NewRotation * PreviousRotation.Inverse();
31 Объявляет — const FVector DeltaAxis = Delta.GetRotationAxis();
32 Объявляет — const float DeltaAngle = FMath::RadiansToDegrees(Delta.GetAngle());
34 Возвращает FVector::DotProduct(DeltaAxis, AxisVector) * DeltaAngle
```

<a id="sym-241553"></a>

## UE::Editor::InteractiveToolsFramework::TransformGizmoTests::GetScaleDeltaAlongAxis

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/TransformGizmoTestUtilities.cpp, строка 37 · function

```
float UE::Editor::InteractiveToolsFramework::TransformGizmoTests::GetScaleDeltaAlongAxis(const FTransform & InPreviousTransform,const FTransform & InNewTransform,const EAxis::Type InAxis)
```

AST · строки 37–46

```
39 Объявляет — const FVector AxisVector = InPreviousTransform.GetUnitAxis(InAxis);
41 Объявляет — const FVector PreviousScale = InPreviousTransform.GetScale3D();
42 Объявляет — const FVector NewScale = InNewTransform.GetScale3D();
43 Объявляет — const FVector Delta = NewScale - PreviousScale;
45 Возвращает FVector::DotProduct(Delta, AxisVector)
```

<a id="sym-241554"></a>

## UE::Editor::InteractiveToolsFramework::TransformGizmoTests::GetMouseButtonsForIndirectAxis

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/TransformGizmoTestUtilities.cpp, строка 48 · function

```
TArray<EMouseButtons::Type> UE::Editor::InteractiveToolsFramework::TransformGizmoTests::GetMouseButtonsForIndirectAxis(EAxis::Type InAxis)
```

AST · строки 48–78

```
50 Объявляет — const UTransformGizmoEditorSettings* GizmoSettings = GetDefault<UTransformGizmoEditorSettings>();
67 Выбор ветви — switch (InAxis)
69   Ветка EAxis::X
70     Возвращает { EMouseButtons::Left }
71   Ветка EAxis::Y
72     Возвращает { EMouseButtons::Right }
73   Ветка EAxis::Z
74     Возвращает { EMouseButtons::Middle }
75   Ветка default
76     Возвращает {}
```

<a id="sym-241555"></a>

## UE::Editor::InteractiveToolsFramework::TransformGizmoTests::GetGizmoComponentTypesForTransformMode

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/TransformGizmoTestUtilities.cpp, строка 80 · function

```
TArray<EGizmoComponentType> UE::Editor::InteractiveToolsFramework::TransformGizmoTests::GetGizmoComponentTypesForTransformMode(const EGizmoTransformMode InTransformMode)
```

AST · строки 80–103

```
82 Если (InTransformMode == EGizmoTransformMode::Rotate)
84   Объявляет — static const TArray<EGizmoComponentType> RotateComponents = { EGizmoComponentType::Axis, EGizmoComponentType::Planar, EGizmoComponentType::Screen, EGizmoComponentType::Arcball };
92   Возвращает RotateComponents
95 Объявляет — static const TArray<EGizmoComponentType> NonRotateComponents = { EGizmoComponentType::Axis, EGizmoComponentType::Planar, EGizmoComponentType::Uniform, };
102 Возвращает NonRotateComponents
```

<a id="sym-241556"></a>

## UE::Editor::InteractiveToolsFramework::TransformGizmoTests::GetAxisListValuesForTransformModeAndComponentType

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/TransformGizmoTestUtilities.cpp, строка 105 · function

```
TArray<EAxisList::Type> UE::Editor::InteractiveToolsFramework::TransformGizmoTests::GetAxisListValuesForTransformModeAndComponentType(const EGizmoTransformMode InTransformMode,const EGizmoComponentType InComponentType)
```

AST · строки 105–139

```
107 Если (InComponentType == EGizmoComponentType::Axis)
109   Объявляет — static const TArray<EAxisList::Type> AxisComponents = { EAxisList::X, EAxisList::Y, EAxisList::Z };
116   Возвращает AxisComponents
119 Если (InComponentType == EGizmoComponentType::Planar)
121   Объявляет — static const TArray<EAxisList::Type> PlanarComponents = { EAxisList::XY, EAxisList::YZ, EAxisList::XZ };
128   Возвращает PlanarComponents
131 Если (InComponentType == EGizmoComponentType::Screen)
133   Объявляет — static const TArray<EAxisList::Type> ScreenComponents = { EAxisList::Screen };
134   Возвращает ScreenComponents
137 Объявляет — static const TArray<EAxisList::Type> UniformComponents = { EAxisList::XYZ };
138 Возвращает UniformComponents
```

<a id="sym-241557"></a>

## LexToString

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/TransformGizmoTestUtilities.cpp, строка 142 · function

```
const TCHAR * LexToString(EGizmoTransformMode InTransformMode)
```

AST · строки 142–158

```
144 Выбор ветви — switch (InTransformMode)
146   Ветка EGizmoTransformMode::Translate
147     Возвращает TEXT("Translate")
149   Ветка EGizmoTransformMode::Rotate
150     Возвращает TEXT("Rotate")
152   Ветка EGizmoTransformMode::Scale
153     Возвращает TEXT("Scale")
155   Ветка default
156     Возвращает TEXT("Unknown")
```

<a id="sym-241558"></a>

## LexToString

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/TransformGizmoTestUtilities.cpp, строка 160 · function

```
const TCHAR * LexToString(UE::Editor::InteractiveToolsFramework::TransformGizmoTests::EInteractionType InInteractionType)
```

AST · строки 160–173

```
162 Выбор ветви — switch (InInteractionType)
164   Ветка UE::Editor::InteractiveToolsFramework::TransformGizmoTests::EInteractionType::Direct
165     Возвращает TEXT("Direct")
167   Ветка UE::Editor::InteractiveToolsFramework::TransformGizmoTests::EInteractionType::Indirect
168     Возвращает TEXT("Indirect")
170   Ветка default
171     Возвращает TEXT("Unknown")
```

<a id="sym-241559"></a>

## LexToString

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/TransformGizmoTestUtilities.cpp, строка 175 · function

```
const TCHAR * LexToString(UE::Editor::InteractiveToolsFramework::TransformGizmoTests::EGizmoComponentType InComponentType)
```

AST · строки 175–194

```
177 Выбор ветви — switch (InComponentType)
179   Ветка UE::Editor::InteractiveToolsFramework::TransformGizmoTests::EGizmoComponentType::Axis
180     Возвращает TEXT("Axis")
182   Ветка UE::Editor::InteractiveToolsFramework::TransformGizmoTests::EGizmoComponentType::Planar
183     Возвращает TEXT("Planar")
185   Ветка UE::Editor::InteractiveToolsFramework::TransformGizmoTests::EGizmoComponentType::Uniform
186     Возвращает TEXT("Uniform")
188   Ветка UE::Editor::InteractiveToolsFramework::TransformGizmoTests::EGizmoComponentType::Arcball
189     Возвращает TEXT("Arcball")
191   Ветка default
192     Возвращает TEXT("Unknown")
```

<a id="sym-241560"></a>

## UE::Editor::InteractiveToolsFramework::TransformGizmoTests::GetTranslateDeltaAlongAxis

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/TransformGizmoTestUtilities.h, строка 17 · prototype

```
float UE::Editor::InteractiveToolsFramework::TransformGizmoTests::GetTranslateDeltaAlongAxis(const FTransform & InPreviousTransform,const FTransform & InNewTransform,const EAxis::Type InAxis)
```

[Разбор связанной реализации](symbols-0242.md#sym-241551)

Комментарий исходника

```
Assumes Previous and New transform have the same orientation.
```

<a id="sym-241561"></a>

## UE::Editor::InteractiveToolsFramework::TransformGizmoTests::GetRotateDeltaOnAxis

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/TransformGizmoTestUtilities.h, строка 19 · prototype

```
float UE::Editor::InteractiveToolsFramework::TransformGizmoTests::GetRotateDeltaOnAxis(const FTransform & InPreviousTransform,const FTransform & InNewTransform,const EAxis::Type InAxis)
```

[Разбор связанной реализации](symbols-0242.md#sym-241552)

<a id="sym-241562"></a>

## UE::Editor::InteractiveToolsFramework::TransformGizmoTests::GetScaleDeltaAlongAxis

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/TransformGizmoTestUtilities.h, строка 22 · prototype

```
float UE::Editor::InteractiveToolsFramework::TransformGizmoTests::GetScaleDeltaAlongAxis(const FTransform & InPreviousTransform,const FTransform & InNewTransform,const EAxis::Type InAxis)
```

[Разбор связанной реализации](symbols-0242.md#sym-241553)

Комментарий исходника

```
Assumes Previous and New transform have the same orientation.
```

<a id="sym-241563"></a>

## UE::Editor::InteractiveToolsFramework::TransformGizmoTests::GetMouseButtonsForIndirectAxis

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/TransformGizmoTestUtilities.h, строка 24 · prototype

```
TArray<EMouseButtons::Type> UE::Editor::InteractiveToolsFramework::TransformGizmoTests::GetMouseButtonsForIndirectAxis(EAxis::Type InAxis)
```

[Разбор связанной реализации](symbols-0242.md#sym-241554)

<a id="sym-241564"></a>

## UE::Editor::InteractiveToolsFramework::TransformGizmoTests::GetGizmoComponentTypesForTransformMode

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/TransformGizmoTestUtilities.h, строка 62 · prototype

```
TArray<EGizmoComponentType> UE::Editor::InteractiveToolsFramework::TransformGizmoTests::GetGizmoComponentTypesForTransformMode(const EGizmoTransformMode InTransformMode)
```

[Разбор связанной реализации](symbols-0242.md#sym-241555)

Комментарий исходника

```
Returns valid components for the given transform mode, ie. arcball only applies to rotate.
```

<a id="sym-241565"></a>

## UE::Editor::InteractiveToolsFramework::TransformGizmoTests::GetAxisListValuesForTransformModeAndComponentType

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/TransformGizmoTestUtilities.h, строка 65 · prototype

```
TArray<EAxisList::Type> UE::Editor::InteractiveToolsFramework::TransformGizmoTests::GetAxisListValuesForTransformModeAndComponentType(const EGizmoTransformMode InTransformMode,const EGizmoComponentType InComponentType)
```

[Разбор связанной реализации](symbols-0242.md#sym-241556)

Комментарий исходника

```
Returns all valid AxisList combinations for the given component type and transform mode.
```

<a id="sym-241566"></a>

## UE::Editor::InteractiveToolsFramework::TransformGizmoTests::TTransformGizmoTest::Setup

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/TransformGizmoTestUtilities.h, строка 73 · prototype

```
void UE::Editor::InteractiveToolsFramework::TransformGizmoTests::TTransformGizmoTest::Setup()
```

[Разбор связанной реализации](symbols-0242.md#sym-241584)

<a id="sym-241567"></a>

## UE::Editor::InteractiveToolsFramework::TransformGizmoTests::TTransformGizmoTest::GetHitPositionForPart

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/TransformGizmoTestUtilities.h, строка 76 · prototype

```
bool UE::Editor::InteractiveToolsFramework::TransformGizmoTests::TTransformGizmoTest::GetHitPositionForPart(const ETransformGizmoPartIdentifier InPartId,FVector & OutHitPosition)
```

[Разбор связанной реализации](symbols-0242.md#sym-241586)

Комментарий исходника

```
Shoots a bunch of rays until we hit the given part.
```

<a id="sym-241568"></a>

## UE::Editor::InteractiveToolsFramework::TransformGizmoTests::TTransformGizmoTest::GetGizmoManager

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/TransformGizmoTestUtilities.h, строка 78 · prototype

```
UInteractiveGizmoManager * UE::Editor::InteractiveToolsFramework::TransformGizmoTests::TTransformGizmoTest::GetGizmoManager()
```

[Разбор связанной реализации](symbols-0242.md#sym-241587)

<a id="sym-241569"></a>

## UE::Editor::InteractiveToolsFramework::TransformGizmoTests::TTransformGizmoTest::GetTransformGizmo

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/TransformGizmoTestUtilities.h, строка 79 · prototype

```
UTransformGizmo * UE::Editor::InteractiveToolsFramework::TransformGizmoTests::TTransformGizmoTest::GetTransformGizmo()
```

[Разбор связанной реализации](symbols-0242.md#sym-241588)

<a id="sym-241570"></a>

## UE::Editor::InteractiveToolsFramework::TransformGizmoTests::TTransformGizmoTest::SetTransformMode

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/TransformGizmoTestUtilities.h, строка 82 · prototype

```
void UE::Editor::InteractiveToolsFramework::TransformGizmoTests::TTransformGizmoTest::SetTransformMode(const EGizmoTransformMode InTransformMode)
```

[Разбор связанной реализации](symbols-0242.md#sym-241589)

Комментарий исходника

```
Set via the mapped shortcut keys for each mode, emulating user input.
```

<a id="sym-241571"></a>

## UE::Editor::InteractiveToolsFramework::TransformGizmoTests::TTransformGizmoTest::SetCoordinateSystem

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/TransformGizmoTestUtilities.h, строка 85 · prototype

```
void UE::Editor::InteractiveToolsFramework::TransformGizmoTests::TTransformGizmoTest::SetCoordinateSystem(const ECoordSystem InCoordinateSystem)
```

[Разбор связанной реализации](symbols-0242.md#sym-241592)

Комментарий исходника

```
Sets directly, not via user input emulation.
```

<a id="sym-241572"></a>

## UE::Editor::InteractiveToolsFramework::TransformGizmoTests::TTransformGizmoTest::TestTransformDirectAxis

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/TransformGizmoTestUtilities.h, строка 88 · prototype

```
void UE::Editor::InteractiveToolsFramework::TransformGizmoTests::TTransformGizmoTest::TestTransformDirectAxis(const TArray<FKey> & InModifierKeys,const TArray<EMouseButtons::Type> & InMouseButtons,const ETransformGizmoPartIdentifier InPartId,const EAxis::Type InAxis,const FVector2D & InDragDirection,const TFunction<float (const FTransform &,const FTransform &,const EAxis::Type)> & InGetDeltaFunction,const TFunction<FString (const FTransform &,const EAxis::Type)> & InGetValueStringFunction,const FString & InValuePastFormLabel)
```

[Разбор связанной реализации](symbols-0242.md#sym-241593)

<a id="sym-241573"></a>

## UE::Editor::InteractiveToolsFramework::TransformGizmoTests::TTransformGizmoTest::TestTransformDirectAxis

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/TransformGizmoTestUtilities.h, строка 97 · prototype

```
void UE::Editor::InteractiveToolsFramework::TransformGizmoTests::TTransformGizmoTest::TestTransformDirectAxis(const TArray<FKey> & InModifierKeys,const TArray<EMouseButtons::Type> & InMouseButtons,const ETransformGizmoPartIdentifier InPartId,const EAxis::Type InAxis,const TOptional<const Tests::FLocator> & InStartLocatorOverride,const Tests::FLocator::FOffsetFunction & InDragFunction,const TFunction<float (const FTransform &,const FTransform &,const EAxis::Type)> & InGetDeltaFunction,const TFunction<FString (const FTransform &,const EAxis::Type)> & InGetValueStringFunction,const FString & InValuePastFormLabel)
```

[Разбор связанной реализации](symbols-0242.md#sym-241594)

<a id="sym-241574"></a>

## UE::Editor::InteractiveToolsFramework::TransformGizmoTests::TTransformGizmoTest::TestTransformIndirectAxis

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/TransformGizmoTestUtilities.h, строка 107 · prototype

```
void UE::Editor::InteractiveToolsFramework::TransformGizmoTests::TTransformGizmoTest::TestTransformIndirectAxis(const TArray<FKey> & InModifierKeys,const TArray<EMouseButtons::Type> & InMouseButtons,const EAxis::Type InAxis,const FVector2D & InDragDirection,const TFunction<float (const FTransform &,const FTransform &,const EAxis::Type)> & InGetDeltaFunction,const TFunction<FString (const FTransform &,const EAxis::Type)> & InGetValueStringFunction,const FString & InValuePastFormLabel)
```

[Разбор связанной реализации](symbols-0242.md#sym-241598)

<a id="sym-241575"></a>

## UE::Editor::InteractiveToolsFramework::TransformGizmoTests::TTransformGizmoTest::TestTransformDirectAxisInternal

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/TransformGizmoTestUtilities.h, строка 117 · prototype

```
void UE::Editor::InteractiveToolsFramework::TransformGizmoTests::TTransformGizmoTest::TestTransformDirectAxisInternal(const TArray<FKey> & InModifierKeys,const TArray<EMouseButtons::Type> & InMouseButtons,const ETransformGizmoPartIdentifier InPartId,const EAxis::Type InAxis,const TOptional<const Tests::FLocator> & InStartLocatorOverride,const Tests::FLocator & InEndLocator,const TFunction<float (const FTransform &,const FTransform &,const EAxis::Type)> & InGetDeltaFunction,const TFunction<FString (const FTransform &,const EAxis::Type)> & InGetValueStringFunction,const FString & InValuePastFormLabel)
```

[Разбор связанной реализации](symbols-0242.md#sym-241596)

<a id="sym-241576"></a>

## LexToString

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/TransformGizmoTestUtilities.h, строка 132 · prototype

```
const TCHAR * LexToString(EGizmoTransformMode InTransformMode)
```

[Разбор связанной реализации](symbols-0242.md#sym-241557)

<a id="sym-241577"></a>

## LexToString

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/TransformGizmoTestUtilities.h, строка 134 · prototype

```
const TCHAR * LexToString(UE::Editor::InteractiveToolsFramework::TransformGizmoTests::EInteractionType InInteractionType)
```

[Разбор связанной реализации](symbols-0242.md#sym-241558)

<a id="sym-241578"></a>

## LexToString

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/TransformGizmoTestUtilities.h, строка 136 · prototype

```
const TCHAR * LexToString(UE::Editor::InteractiveToolsFramework::TransformGizmoTests::EGizmoComponentType InComponentType)
```

[Разбор связанной реализации](symbols-0242.md#sym-241559)

<a id="sym-241579"></a>

## ENUM_RANGE_BY_FIRST_AND_LAST

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/TransformGizmoTestUtilities.h, строка 138 · prototype

```
ENUM_RANGE_BY_FIRST_AND_LAST(EGizmoTransformMode,EGizmoTransformMode::Translate,EGizmoTransformMode::Scale)
```

[Одноимённые определения макроса](macros.md#macro-512)

<a id="sym-241580"></a>

## ENUM_RANGE_BY_COUNT

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/TransformGizmoTestUtilities.h, строка 143 · prototype

```
ENUM_RANGE_BY_COUNT(UE::Editor::InteractiveToolsFramework::TransformGizmoTests::EInteractionType,UE::Editor::InteractiveToolsFramework::TransformGizmoTests::EInteractionType::Max)
```

[Одноимённые определения макроса](macros.md#macro-511)

<a id="sym-241581"></a>

## ENUM_RANGE_BY_COUNT

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/TransformGizmoTestUtilities.h, строка 147 · prototype

```
ENUM_RANGE_BY_COUNT(UE::Editor::InteractiveToolsFramework::TransformGizmoTests::EGizmoComponentType,UE::Editor::InteractiveToolsFramework::TransformGizmoTests::EGizmoComponentType::Max)
```

[Одноимённые определения макроса](macros.md#macro-511)

<a id="sym-241582"></a>

## UE::Editor::InteractiveToolsFramework::TransformGizmoTests::Private::GetCommandKeyBind

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/TransformGizmoTestUtilities.inl, строка 19 · function

```
FKey UE::Editor::InteractiveToolsFramework::TransformGizmoTests::Private::GetCommandKeyBind(const TSharedPtr<FUICommandInfo> & InCommandInfo)
```

AST · строки 19–27

```
21 Если (InCommandInfo.IsValid())
23   Возвращает InCommandInfo->GetFirstValidChord()->Key
26 Возвращает EKeys::Invalid
```

<a id="sym-241583"></a>

## UE::Editor::InteractiveToolsFramework::TransformGizmoTests::Private::GetTransformModeKeyBind

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/TransformGizmoTestUtilities.inl, строка 29 · function

```
FKey UE::Editor::InteractiveToolsFramework::TransformGizmoTests::Private::GetTransformModeKeyBind(const EGizmoTransformMode InTransformMode)
```

AST · строки 29–48

```
32 Выбор ветви — switch (InTransformMode)
34   Ветка EGizmoTransformMode::Translate
35     Возвращает GetCommandKeyBind(FEditorViewportCommands::Get().TranslateMode)
37   Ветка EGizmoTransformMode::Rotate
38     Возвращает GetCommandKeyBind(FEditorViewportCommands::Get().RotateMode)
40   Ветка EGizmoTransformMode::Scale
41     Возвращает GetCommandKeyBind(FEditorViewportCommands::Get().ScaleMode)
43   Ветка default
44   Ветка EGizmoTransformMode::None
45   Ветка EGizmoTransformMode::Max
46     Возвращает EKeys::Invalid
```

<a id="sym-241584"></a>

## UE::Editor::InteractiveToolsFramework::TransformGizmoTests::TTransformGizmoTest::Setup

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/TransformGizmoTestUtilities.inl, строка 55 · function

```
void UE::Editor::InteractiveToolsFramework::TransformGizmoTests::TTransformGizmoTest::Setup()
```

AST · строки 55–78

```
57 Вызывает Super::Setup()
61 Вызывает this->TestCommandBuilder .Do(TEXT("Select the subject actor"), [this]() { this->TestWorld->SelectActor(this->TestWorld->GetActor()); })
71 Объявляет — UTransformGizmoEditorSettings* GizmoSettings = GetMutableDefault<UTransformGizmoEditorSettings>();
72 Вызывает GizmoSettings->SetUseExperimentalGizmo(true)
```

<a id="sym-241585"></a>

## UE::Editor::InteractiveToolsFramework::TransformGizmoTests::TTransformGizmoTest::Setup::__anon2517c72b0102

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/TransformGizmoTestUtilities.inl, строка 64 · function

```
UE::Editor::InteractiveToolsFramework::TransformGizmoTests::TTransformGizmoTest::Setup::__anon2517c72b0102()
```

Лямбда AST · строки 64–66

```
63 Захват лямбды — [this]
65 Вызывает this->TestWorld->SelectActor(this->TestWorld->GetActor())
```

<a id="sym-241586"></a>

## UE::Editor::InteractiveToolsFramework::TransformGizmoTests::TTransformGizmoTest::GetHitPositionForPart

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/TransformGizmoTestUtilities.inl, строка 81 · function

```
bool UE::Editor::InteractiveToolsFramework::TransformGizmoTests::TTransformGizmoTest::GetHitPositionForPart(const ETransformGizmoPartIdentifier InPartId,FVector & OutHitPosition)
```

AST · строки 81–168

```
83 Объявляет — FEditorViewportClient* ViewportClient = this->SharedEnvironment->EditorProvider->GetEditorViewportClient();
84 Если (!this->Assert.IsNotNull(ViewportClient, TEXT("Viewport client isn't valid")))
86   Возвращает false
89 Объявляет — const UTransformGizmo* TransformGizmo = GetTransformGizmo();
90 Если (!this->Assert.IsNotNull(TransformGizmo, TEXT("Transform gizmo isn't valid")))
92   Возвращает false
95 Объявляет — const FVector ViewLocation = ViewportClient->GetViewTransform().GetLocation();
96 Объявляет — FVector ViewDirection = ViewportClient->GetViewTransform().GetRotation().Vector();
98 Объявляет — FTransform GizmoTransform = FTransformGizmoAccessor().GetGizmoTransform(*TransformGizmo);
99 Объявляет — UGizmoElementHitMultiTarget* HitTarget = FTransformGizmoAccessor().GetHitTarget(*TransformGizmo);
100 Если (!this->Assert.IsNotNull(HitTarget, TEXT("Hit target isn't valid")))
102   Возвращает false
105 Объявляет — const FVector DirectionToGizmo = (GizmoTransform.GetLocation() - ViewLocation).GetSafeNormal();
107 Объявляет — constexpr int32 NumAttempts = 16384;
108 Объявляет — int32 AttemptNum = 0;
110 Объявляет — FRandomStream RandomDirectionStream(128);
112 Объявляет — constexpr double MaxHalfConeAngleRad = FMath::DegreesToRadians(80.0f);
113 Объявляет — constexpr double MinHalfConeAngleRad = FMath::DegreesToRadians(0.5f);
114 Объявляет — constexpr double ExpandHalfConeAngleRadStep = FMath::DegreesToRadians(4.0f);
115 Объявляет — constexpr uint32 ConeExpandSampleThreshold = NumAttempts / 16;
117 Объявляет — constexpr bool bDebugHitPoints = false;
119 Объявляет — double HalfConeAngleRad = MaxHalfConeAngleRad;
121 Объявляет — FInputDeviceRay Ray;
122 Записывает в Ray.WorldRay.Origin значение ViewLocation
123 Записывает в Ray.WorldRay.Direction значение DirectionToGizmo
125 Объявляет — TOptional<ETransformGizmoPartIdentifier> HitPartId;
126 Цикл с условием — while (AttemptNum < NumAttempts && !HitPartId.IsSet())
128   Объявляет — FInputRayHit Hit = HitTarget->IsHit(Ray);
129   Если (Hit.bHit)
131     Если (Hit.HitIdentifier == static_cast<uint32>(InPartId))
133       Записывает в OutHitPosition значение Ray.WorldRay.PointAt(Hit.HitDepth)
136       Если (bDebugHitPoints)
138         Объявляет — const UWorld* World = this->TestWorld->GetWorld();
139         Вызывает DrawDebugPoint(World, Ray.WorldRay.Origin + Ray.WorldRay.Direction * 100.0f, 5.0f, FColor::Red, false, 1.0f)
142       Возвращает true
146     Записывает в HalfConeAngleRad значение FMath::Clamp( MinHalfConeAngleRad + (ExpandHalfConeAngleRadStep * (AttemptNum / ConeExpandSampleThreshold)), MinHalfConeAngleRad, MaxHalfConeAngleRad)
153   Вызывает RandomDirectionStream.GenerateNewSeed()
154   Записывает в Ray.WorldRay.Direction значение RandomDirectionStream.VRandCone(DirectionToGizmo, HalfConeAngleRad)
157   Если (bDebugHitPoints)
159     Объявляет — const UWorld* World = this->TestWorld->GetWorld();
160     Вызывает DrawDebugPoint(World, Ray.WorldRay.Origin + Ray.WorldRay.Direction * 100.0f, 5.0f, FLinearColor::Gray.ToFColor(true), false, 4.0f)
163   Операция — ++AttemptNum
166 Вызывает this->Assert.Fail(TEXT("Failed to get hit position for gizmo part."))
167 Возвращает false
```

<a id="sym-241587"></a>

## UE::Editor::InteractiveToolsFramework::TransformGizmoTests::TTransformGizmoTest::GetGizmoManager

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/TransformGizmoTestUtilities.inl, строка 171 · function

```
UInteractiveGizmoManager * UE::Editor::InteractiveToolsFramework::TransformGizmoTests::TTransformGizmoTest::GetGizmoManager()
```

AST · строки 171–186

```
173 Объявляет — const UInteractiveToolsContext* ToolsContext = this->SharedEnvironment->EditorProvider->ToolsContext;
174 Если (!ToolsContext)
176   Возвращает nullptr
179 Объявляет — UInteractiveGizmoManager* GizmoManager = ToolsContext->GizmoManager;
180 Если (!this->Assert.IsNotNull(GizmoManager, TEXT("Gizmo manager is null")))
182   Возвращает nullptr
183 Операция — ;
185 Возвращает GizmoManager
```

<a id="sym-241588"></a>

## UE::Editor::InteractiveToolsFramework::TransformGizmoTests::TTransformGizmoTest::GetTransformGizmo

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/TransformGizmoTestUtilities.inl, строка 189 · function

```
UTransformGizmo * UE::Editor::InteractiveToolsFramework::TransformGizmoTests::TTransformGizmoTest::GetTransformGizmo()
```

AST · строки 189–204

```
191 Объявляет — const UInteractiveToolsContext* ToolsContext = this->SharedEnvironment->EditorProvider->ToolsContext;
192 Если (!ToolsContext)
194   Возвращает nullptr
197 Объявляет — UTransformGizmo* TransformGizmo = UE::EditorTransformGizmoUtil::FindDefaultTransformGizmo(ToolsContext->ToolManager);
198 Если (!this->Assert.IsNotNull(TransformGizmo, TEXT("Transform gizmo is null")))
200   Возвращает nullptr
201 Операция — ;
203 Возвращает TransformGizmo
```

<a id="sym-241589"></a>

## UE::Editor::InteractiveToolsFramework::TransformGizmoTests::TTransformGizmoTest::SetTransformMode

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/TransformGizmoTestUtilities.inl, строка 207 · function

```
void UE::Editor::InteractiveToolsFramework::TransformGizmoTests::TTransformGizmoTest::SetTransformMode(const EGizmoTransformMode InTransformMode)
```

AST · строки 207–229

```
210 Вызывает this->TestCommandBuilder .template DoAsync<bool>( TEXT("Set Interaction Mode"), [this, InTransformMode]() -> TAsyncResult<bool> { const TSharedRef<IAsyncDriverSequence> LocalSequence = this->Driver->CreateSequence(); LocalSequence->Actions() .Type(Private::GetTransformModeKeyBind(InTransformMode)); return LocalSequence->Perform(); }, [this, InTransformMode](bool) { if (UTransformGizmo* TransformGizmo = GetTransformGizmo()) { ASSERT_THAT(AreEqual(FTransformGizmoAccessor().GetCurrentMode(*TransformGizmo), InTransformMode, TEXT("Transform gizmo is in the expected interaction mode"))); } }, this->DriverWaitTimeout)
```

<a id="sym-241590"></a>

## UE::Editor::InteractiveToolsFramework::TransformGizmoTests::TTransformGizmoTest::SetTransformMode::__anon2517c72b0202

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/TransformGizmoTestUtilities.inl, строка 214 · function

```
TAsyncResult<bool> UE::Editor::InteractiveToolsFramework::TransformGizmoTests::TTransformGizmoTest::SetTransformMode::__anon2517c72b0202()
```

Лямбда AST · строки 214–220

```
213 Захват лямбды — [this, InTransformMode]
215 Объявляет — const TSharedRef<IAsyncDriverSequence> LocalSequence = this->Driver->CreateSequence();
216 Вызывает LocalSequence->Actions() .Type(Private::GetTransformModeKeyBind(InTransformMode))
219 Возвращает LocalSequence->Perform()
```

<a id="sym-241591"></a>

## UE::Editor::InteractiveToolsFramework::TransformGizmoTests::TTransformGizmoTest::SetTransformMode::__anon2517c72b0302

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/TransformGizmoTestUtilities.inl, строка 222 · function

```
UE::Editor::InteractiveToolsFramework::TransformGizmoTests::TTransformGizmoTest::SetTransformMode::__anon2517c72b0302(bool)
```

Лямбда AST · строки 222–227

```
221 Захват лямбды — [this, InTransformMode]
223 Если (UTransformGizmo* TransformGizmo = GetTransformGizmo())
225   Вызывает ASSERT_THAT(AreEqual(FTransformGizmoAccessor().GetCurrentMode(*TransformGizmo), InTransformMode, TEXT("Transform gizmo is in the expected interaction mode")))
```

<a id="sym-241592"></a>

## UE::Editor::InteractiveToolsFramework::TransformGizmoTests::TTransformGizmoTest::SetCoordinateSystem

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/TransformGizmoTestUtilities.inl, строка 232 · function

```
void UE::Editor::InteractiveToolsFramework::TransformGizmoTests::TTransformGizmoTest::SetCoordinateSystem(const ECoordSystem InCoordinateSystem)
```

AST · строки 232–238

```
234 Если (FEditorViewportClient* ViewportClient = this->SharedEnvironment->EditorProvider->GetEditorViewportClient())
236   Вызывает ViewportClient->SetWidgetCoordSystemSpace(InCoordinateSystem)
```

<a id="sym-241593"></a>

## UE::Editor::InteractiveToolsFramework::TransformGizmoTests::TTransformGizmoTest::TestTransformDirectAxis

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/TransformGizmoTestUtilities.inl, строка 247 · function

```
void UE::Editor::InteractiveToolsFramework::TransformGizmoTests::TTransformGizmoTest::TestTransformDirectAxis(const TArray<FKey> & InModifierKeys,const TArray<EMouseButtons::Type> & InMouseButtons,const ETransformGizmoPartIdentifier InPartId,const EAxis::Type InAxis,const FVector2D & InDragDirection,const TFunction<float (const FTransform &,const FTransform &,const EAxis::Type)> & InGetDeltaFunction,const TFunction<FString (const FTransform &,const EAxis::Type)> & InGetValueStringFunction,const FString & InValuePastFormLabel)
```

AST · строки 247–265

```
252 Вызывает this->TestTransformDirectAxisInternal( InModifierKeys, InMouseButtons, InPartId, InAxis, TOptional<const Tests::FLocator>(), Tests::FLocator::FromOffset( FIntPoint(InDragDirection.X * (this->SharedEnvironment->EditorProvider->ViewportSize.X / 2.5f), InDragDirection.Y * (this->SharedEnvironment->EditorProvider->ViewportSize.Y / 2.5f)), CVarDragSteps.GetValueOnAnyThread()), InGetDeltaFunction, InGetValueStringFunction, InValuePastFormLabel)
```

<a id="sym-241594"></a>

## UE::Editor::InteractiveToolsFramework::TransformGizmoTests::TTransformGizmoTest::TestTransformDirectAxis

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/TransformGizmoTestUtilities.inl, строка 268 · function

```
void UE::Editor::InteractiveToolsFramework::TransformGizmoTests::TTransformGizmoTest::TestTransformDirectAxis(const TArray<FKey> & InModifierKeys,const TArray<EMouseButtons::Type> & InMouseButtons,const ETransformGizmoPartIdentifier InPartId,const EAxis::Type InAxis,const TOptional<const Tests::FLocator> & InStartLocatorOverride,const Tests::FLocator::FOffsetFunction & InDragFunction,const TFunction<float (const FTransform &,const FTransform &,const EAxis::Type)> & InGetDeltaFunction,const TFunction<FString (const FTransform &,const EAxis::Type)> & InGetValueStringFunction,const FString & InValuePastFormLabel)
```

AST · строки 268–288

```
273 Вызывает this->TestTransformDirectAxisInternal( InModifierKeys, InMouseButtons, InPartId, InAxis, InStartLocatorOverride, Tests::FLocator::FromOffsetFunction( [this, InDragFunction](const float InAlpha) { return InDragFunction(InAlpha) * UserDragDirectionMultiplier; }, CVarDragSteps.GetValueOnAnyThread()), InGetDeltaFunction, InGetValueStringFunction, InValuePastFormLabel)
```

<a id="sym-241595"></a>

## UE::Editor::InteractiveToolsFramework::TransformGizmoTests::TTransformGizmoTest::TestTransformDirectAxis::__anon2517c72b0402

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/TransformGizmoTestUtilities.inl, строка 281 · function

```
UE::Editor::InteractiveToolsFramework::TransformGizmoTests::TTransformGizmoTest::TestTransformDirectAxis::__anon2517c72b0402(const float InAlpha)
```

Лямбда AST · строки 281–283

```
280 Захват лямбды — [this, InDragFunction]
282 Возвращает InDragFunction(InAlpha) * UserDragDirectionMultiplier
```

<a id="sym-241596"></a>

## UE::Editor::InteractiveToolsFramework::TransformGizmoTests::TTransformGizmoTest::TestTransformDirectAxisInternal

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/TransformGizmoTestUtilities.inl, строка 291 · function

```
void UE::Editor::InteractiveToolsFramework::TransformGizmoTests::TTransformGizmoTest::TestTransformDirectAxisInternal(const TArray<FKey> & InModifierKeys,const TArray<EMouseButtons::Type> & InMouseButtons,const ETransformGizmoPartIdentifier InPartId,const EAxis::Type InAxis,const TOptional<const Tests::FLocator> & InStartLocatorOverride,const Tests::FLocator & InEndLocator,const TFunction<float (const FTransform &,const FTransform &,const EAxis::Type)> & InGetDeltaFunction,const TFunction<FString (const FTransform &,const EAxis::Type)> & InGetValueStringFunction,const FString & InValuePastFormLabel)
```

AST · строки 291–345

```
296 Объявляет — using namespace UE::Editor::InteractiveToolsFramework::Tests;
298 Объявляет — AActor* TestActor = this->TestWorld->GetActor();
299 Вызывает ASSERT_THAT(IsNotNull(TestActor, TEXT("Test actor isn't valid")))
301 Объявляет — const FTransform InitialTransform = TestActor->GetTransform();
303 Объявляет — Tests::FLocator StartLocator = Tests::FLocator::Empty();
304 Если (InStartLocatorOverride.IsSet())
306   Записывает в StartLocator значение InStartLocatorOverride.GetValue()
308 Иначе
310   Объявляет — FVector HitPositionOnPart = FVector::ZeroVector;
311   Объявляет — const bool bHitPart = this->GetHitPositionForPart(InPartId, HitPositionOnPart);
312   Вызывает ASSERT_THAT(IsTrue(bHitPart, *FString::Printf(TEXT("Unable to get hit position for gizmo part %d"), static_cast<uint32>(InPartId))))
314   Объявляет — FVector2D HitPosition2D;
315   Вызывает ASSERT_THAT(IsTrue(this->SharedEnvironment->EditorProvider->WorldToPixel(HitPositionOnPart, HitPosition2D), TEXT("Unable to convert hit position to screen space")))
317   Записывает в StartLocator значение FLocator::FromOffset( this->SharedEnvironment->EditorProvider->ViewportLocator.ToSharedRef(), FIntPoint(HitPosition2D.X, HitPosition2D.Y))
322 Вызывает this->DoClickDrag( this->TestCommandBuilder, InModifierKeys, InMouseButtons, StartLocator, InEndLocator)
329 Вызывает this->TestCommandBuilder .Then(*FString::Printf(TEXT("Check that the actor was %s in the %s axis"), *InValuePastFormLabel, LexToString(InAxis)), [this, InitialTransform, InAxis, InValuePastFormLabel, TestActor, GetDeltaFunction = InGetDeltaFunction, GetValueStringFunction = InGetValueStringFunction]() { ASSERT_THAT(IsNotNull(TestActor, TEXT("Test actor isn't valid"))); const FTransform NewTransform = TestActor->GetTransform(); const float Delta = GetDeltaFunction(InitialTransform, NewTransform, InAxis); ASSERT_THAT(IsFalse(FMath::IsNearlyZero(Delta, UE_KINDA_SMALL_NUMBER), *FString::Printf(TEXT("Actor should have %s along axis (was %s, is now %s"), *InValuePastFormLabel, *GetValueStringFunction(InitialTransform, InAxis), *GetValueStringFunction(NewTransform, InAxis)))); })
```

<a id="sym-241597"></a>

## UE::Editor::InteractiveToolsFramework::TransformGizmoTests::TTransformGizmoTest::TestTransformDirectAxisInternal::__anon2517c72b0502

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/TransformGizmoTestUtilities.inl, строка 334 · function

```
UE::Editor::InteractiveToolsFramework::TransformGizmoTests::TTransformGizmoTest::TestTransformDirectAxisInternal::__anon2517c72b0502()
```

Лямбда AST · строки 334–344

```
331 Захват лямбды — [this, InitialTransform, InAxis, InValuePastFormLabel, TestActor, GetDeltaFunction = InGetDeltaFunction, GetValueStringFunction = InGetValueStringFunction]
335 Вызывает ASSERT_THAT(IsNotNull(TestActor, TEXT("Test actor isn't valid")))
337 Объявляет — const FTransform NewTransform = TestActor->GetTransform();
338 Объявляет — const float Delta = GetDeltaFunction(InitialTransform, NewTransform, InAxis);
340 Вызывает ASSERT_THAT(IsFalse(FMath::IsNearlyZero(Delta, UE_KINDA_SMALL_NUMBER), *FString::Printf(TEXT("Actor should have %s along axis (was %s, is now %s"), *InValuePastFormLabel, *GetValueStringFunction(InitialTransform, InAxis), *GetValueStringFunction(NewTransform, InAxis))))
```

<a id="sym-241598"></a>

## UE::Editor::InteractiveToolsFramework::TransformGizmoTests::TTransformGizmoTest::TestTransformIndirectAxis

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/TransformGizmoTestUtilities.inl, строка 349 · function

```
void UE::Editor::InteractiveToolsFramework::TransformGizmoTests::TTransformGizmoTest::TestTransformIndirectAxis(const TArray<FKey> & InModifierKeys,const TArray<EMouseButtons::Type> & InMouseButtons,const EAxis::Type InAxis,const FVector2D & InDragDirection,const TFunction<float (const FTransform &,const FTransform &,const EAxis::Type)> & InGetDeltaFunction,const TFunction<FString (const FTransform &,const EAxis::Type)> & InGetValueStringFunction,const FString & InValuePastFormLabel)
```

AST · строки 349–387

```
354 Объявляет — using namespace UE::Editor::InteractiveToolsFramework::Tests;
356 Объявляет — AActor* TestActor = this->TestWorld->GetActor();
357 Вызывает ASSERT_THAT(IsNotNull(TestActor, TEXT("Test actor isn't valid")))
359 Объявляет — const FTransform InitialTransform = TestActor->GetTransform();
361 Вызывает this->DoClickDrag( this->TestCommandBuilder, InModifierKeys, InMouseButtons, FLocator(this->SharedEnvironment->EditorProvider->ViewportLocator.ToSharedRef()), FLocator::FromOffset( FIntPoint(InDragDirection.X * (this->SharedEnvironment->EditorProvider->ViewportSize.X / 2.5f), InDragDirection.Y * (this->SharedEnvironment->EditorProvider->ViewportSize.Y / 2.5f)), CVarDragSteps.GetValueOnAnyThread()))
371 Вызывает this->TestCommandBuilder .Then(*FString::Printf(TEXT("Check that the actor was %s in the %s axis"), *InValuePastFormLabel, LexToString(InAxis)), [this, InitialTransform, InAxis, InValuePastFormLabel, TestActor, GetDeltaFunction = InGetDeltaFunction, GetValueStringFunction = InGetValueStringFunction]() { ASSERT_THAT(IsNotNull(TestActor, TEXT("Test actor isn't valid"))); const FTransform NewTransform = TestActor->GetTransform(); const float Delta = GetDeltaFunction(InitialTransform, NewTransform, InAxis); ASSERT_THAT(IsFalse(FMath::IsNearlyZero(Delta, UE_KINDA_SMALL_NUMBER), *FString::Printf(TEXT("Actor should have %s along axis (was %s, is now %s"), *InValuePastFormLabel, *GetValueStringFunction(InitialTransform, InAxis), *GetValueStringFunction(NewTransform, InAxis)))); })
```

<a id="sym-241599"></a>

## UE::Editor::InteractiveToolsFramework::TransformGizmoTests::TTransformGizmoTest::TestTransformIndirectAxis::__anon2517c72b0602

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/TransformGizmoTestUtilities.inl, строка 376 · function

```
UE::Editor::InteractiveToolsFramework::TransformGizmoTests::TTransformGizmoTest::TestTransformIndirectAxis::__anon2517c72b0602()
```

Лямбда AST · строки 376–386

```
373 Захват лямбды — [this, InitialTransform, InAxis, InValuePastFormLabel, TestActor, GetDeltaFunction = InGetDeltaFunction, GetValueStringFunction = InGetValueStringFunction]
377 Вызывает ASSERT_THAT(IsNotNull(TestActor, TEXT("Test actor isn't valid")))
379 Объявляет — const FTransform NewTransform = TestActor->GetTransform();
380 Объявляет — const float Delta = GetDeltaFunction(InitialTransform, NewTransform, InAxis);
382 Вызывает ASSERT_THAT(IsFalse(FMath::IsNearlyZero(Delta, UE_KINDA_SMALL_NUMBER), *FString::Printf(TEXT("Actor should have %s along axis (was %s, is now %s"), *InValuePastFormLabel, *GetValueStringFunction(InitialTransform, InAxis), *GetValueStringFunction(NewTransform, InAxis))))
```

<a id="sym-241600"></a>

## BEFORE_EACH

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/TransformGizmoTests.cpp, строка 26 · function

```
BEFORE_EACH()
```

AST · строки 26–33

```
28 Вызывает Super::Setup()
30 Вызывает SetTransformMode(GizmoTransformMode)
31 Вызывает SetCoordinateSystem(COORD_Local)
32 Вызывает SetViewportType(UE::Editor::InteractiveToolsFramework::Tests::EViewportType::Perspective)
```

<a id="sym-241601"></a>

## TEST_METHOD

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/TransformGizmoTests.cpp, строка 36 · function

```
TEST_METHOD(Translate_Direct_Axis_Facing)
```

Передаёт управление TestTranslateDirectAxis с аргументами { }, { EMouseButtons::Left }, ETransformGizmoPartIdentifier::TranslateXAxis, EAxis::X. Сам вызов записан как отдельная инструкция.

AST · строки 36–39

```
38 Вызывает TestTranslateDirectAxis({ }, { EMouseButtons::Left }, ETransformGizmoPartIdentifier::TranslateXAxis, EAxis::X)
```

<a id="sym-241602"></a>

## TEST_METHOD

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/TransformGizmoTests.cpp, строка 42 · function

```
TEST_METHOD(Translate_Indirect_Axis_Facing)
```

AST · строки 42–45

```
44 Вызывает TestTranslateIndirectAxis({ EKeys::LeftControl }, GetMouseButtonsForIndirectAxis(EAxis::X), EAxis::X)
```

<a id="sym-241603"></a>

## TEST_METHOD

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/TransformGizmoTests.cpp, строка 48 · function

```
TEST_METHOD(Translate_Direct_Axis_Up)
```

Передаёт управление TestTranslateDirectAxis с аргументами { }, { EMouseButtons::Left }, ETransformGizmoPartIdentifier::TranslateZAxis, EAxis::Z. Сам вызов записан как отдельная инструкция.

AST · строки 48–51

```
50 Вызывает TestTranslateDirectAxis({ }, { EMouseButtons::Left }, ETransformGizmoPartIdentifier::TranslateZAxis, EAxis::Z)
```

<a id="sym-241604"></a>

## TEST_METHOD

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/TransformGizmoTests.cpp, строка 54 · function

```
TEST_METHOD(Translate_Indirect_Axis_Up)
```

AST · строки 54–57

```
56 Вызывает TestTranslateIndirectAxis({ EKeys::LeftControl }, GetMouseButtonsForIndirectAxis(EAxis::Z), EAxis::Z)
```

<a id="sym-241605"></a>

## TEST_METHOD

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/Private/Tests/TransformGizmoTests.cpp, строка 59 · function

```
TEST_METHOD(Translate_Indirect_Axis_Grazing)
```

AST · строки 59–62

```
61 Вызывает TestTranslateIndirectAxis({ EKeys::LeftControl }, GetMouseButtonsForIndirectAxis(EAxis::Y), EAxis::Y)
```

<a id="sym-241606"></a>

## Private::FAnalyticsJsonWriter::FAnalyticsJsonWriter

Plugins/Experimental/EditorTelemetry/Source/Private/EditorTelemetry.cpp, строка 45 · function

```
Private::FAnalyticsJsonWriter::FAnalyticsJsonWriter(FString * Out)
```

AST · строки 45–47

```
45 Инициализирует — : TJsonStringWriter<FPrintPolicy>(Out, 0)
46 Пустое тело функции.
```

<a id="sym-241607"></a>

## UE::Telemetry::DataValidation::LexToString

Plugins/Experimental/EditorTelemetry/Source/Private/EditorTelemetry.cpp, строка 53 · function

```
const TCHAR * UE::Telemetry::DataValidation::LexToString(EDataValidationResult Result)
```

AST · строки 53–62

```
55 Выбор ветви — switch (Result)
57   Ветка default
58   Ветка EDataValidationResult::NotValidated
58     Возвращает TEXT("NotValidated")
59   Ветка EDataValidationResult::Invalid
59     Возвращает TEXT("Invalid")
60   Ветка EDataValidationResult::Valid
60     Возвращает TEXT("Valid")
```

<a id="sym-241608"></a>

## UE::Telemetry::DataValidation::LexToString

Plugins/Experimental/EditorTelemetry/Source/Private/EditorTelemetry.cpp, строка 64 · function

```
const TCHAR * UE::Telemetry::DataValidation::LexToString(EDataValidationUsecase Usecase)
```

AST · строки 64–76

```
66 Выбор ветви — switch (Usecase)
68   Ветка default
69   Ветка EDataValidationUsecase::None
69     Возвращает TEXT("None")
70   Ветка EDataValidationUsecase::Manual
70     Возвращает TEXT("Manual")
71   Ветка EDataValidationUsecase::Commandlet
71     Возвращает TEXT("Commandlet")
72   Ветка EDataValidationUsecase::Save
72     Возвращает TEXT("Save")
73   Ветка EDataValidationUsecase::PreSubmit
73     Возвращает TEXT("PreSubmit")
74   Ветка EDataValidationUsecase::Script
74     Возвращает TEXT("Script")
```

<a id="sym-241609"></a>

## UE::Telemetry::DataValidation::LexToString

Plugins/Experimental/EditorTelemetry/Source/Private/EditorTelemetry.cpp, строка 78 · function

```
const TCHAR * UE::Telemetry::DataValidation::LexToString(EValidationMode Mode)
```

AST · строки 78–87

```
80 Выбор ветви — switch (Mode)
82   Ветка default
83   Ветка EValidationMode::Unknown
83     Возвращает TEXT("Unknown")
84   Ветка EValidationMode::Editor
84     Возвращает TEXT("Editor")
85   Ветка EValidationMode::Commandlet
85     Возвращает TEXT("Commandlet")
```

<a id="sym-241610"></a>

## LexToString

Plugins/Experimental/EditorTelemetry/Source/Private/EditorTelemetry.cpp, строка 90 · function

```
const TCHAR * LexToString(ECollectionTelemetryAssetAddedWorkflow Enum)
```

AST · строки 90–98

```
92 Выбор ветви — switch(Enum)
94   Ветка ECollectionTelemetryAssetAddedWorkflow::ContextMenu
94     Возвращает TEXT("ContextMenu")
95   Ветка ECollectionTelemetryAssetAddedWorkflow::DragAndDrop
95     Возвращает TEXT("DragAndDrop")
96   Ветка default
96     Возвращает TEXT("")
```

<a id="sym-241611"></a>

## LexToString

Plugins/Experimental/EditorTelemetry/Source/Private/EditorTelemetry.cpp, строка 100 · function

```
const TCHAR * LexToString(ECollectionTelemetryAssetRemovedWorkflow Enum)
```

AST · строки 100–107

```
102 Выбор ветви — switch(Enum)
104   Ветка ECollectionTelemetryAssetRemovedWorkflow::ContextMenu
104     Возвращает TEXT("ContextMenu")
105   Ветка default
105     Возвращает TEXT("")
```

<a id="sym-241612"></a>

## AnalyticsOptionalToStringOrNull

Plugins/Experimental/EditorTelemetry/Source/Private/EditorTelemetry.cpp, строка 110 · function

```
FString AnalyticsOptionalToStringOrNull(const TOptional<T> & Opt)
```

AST · строки 110–113

```
112 Возвращает Opt.IsSet() ? AnalyticsConversionToString(Opt.GetValue()) : FString(TEXT("null"))
```

<a id="sym-241613"></a>

## FEditorTelemetry::Get

Plugins/Experimental/EditorTelemetry/Source/Private/EditorTelemetry.cpp, строка 115 · function

```
FEditorTelemetry & FEditorTelemetry::Get()
```

Границы Ctags · строки 115–119

```
117 Объявляет — static FEditorTelemetry StudioTelemetryEditorInstance = FEditorTelemetry();
118 Возвращает StudioTelemetryEditorInstance
```

<a id="sym-241614"></a>

## FEditorTelemetry::RecordEvent_Cooking

Plugins/Experimental/EditorTelemetry/Source/Private/EditorTelemetry.cpp, строка 121 · function

```
void FEditorTelemetry::RecordEvent_Cooking(const FString & Context,const TArray<FAnalyticsEventAttribute> & Attributes)
```

AST · строки 121–219

```
123 Ветка препроцессора — #if ENABLE_COOK_STATS
125   Объявляет — TMap<FString,FAnalyticsEventAttribute> CookAttributes;
128   Объявляет — auto GatherAnalyticsAttributes = [&CookAttributes](const FString& StatName, const TArray<FCookStatsManager::StringKeyValue>& StatAttributes) { auto IsJsonFragment = [](const FString& MaybeJsonStr) { if (MaybeJsonStr.Len() >= 2 && ((MaybeJsonStr[0] == TEXT('{') && MaybeJsonStr[MaybeJsonStr.Len() - 1] == TEXT('}')) || (MaybeJsonStr[0] == TEXT('[') && MaybeJsonStr[MaybeJsonStr.Len() - 1] == TEXT(']'))) ) { FString MaybeJsonStrToParse = MaybeJsonStr; return UE::Json::ParseInPlace(MaybeJsonStrToParse).HasValue(); } return false; }; for (const FCookStatsManager::StringKeyValue& Attr : StatAttributes) { FString FormattedAttrName = StatName; FormattedAttrName += TEXT("_"); FormattedAttrName += Attr.Key; FormattedAttrName.ReplaceCharInline(TEXT('.'), TEXT('_')); if (!CookAttributes.Contains(FormattedAttrName)) { if (Attr.Value.IsNumeric()) { CookAttributes.Emplace(FormattedAttrName, FAnalyticsEventAttribute(FormattedAttrName, FCString::Atof(*Attr.Value))); } else if (IsJsonFragment(Attr.Value)) { CookAttributes.Emplace(FormattedAttrName, FAnalyticsEventAttribute(FormattedAttrName, FJsonFragment(CopyTemp(Attr.Value)))); } else { CookAttributes.Emplace(FormattedAttrName, FAnalyticsEventAttribute(FormattedAttrName, Attr.Value)); } } } };
169   Вызывает FCookStatsManager::LogCookStats(GatherAnalyticsAttributes)
173   Объявляет — const int SchemaVersion = 4;
175   Объявляет — TArray<FAnalyticsEventAttribute> FullEventAttributes = Attributes;
177   Вызывает FullEventAttributes.Emplace(TEXT("SchemaVersion"), SchemaVersion)
178   Вызывает FullEventAttributes.Emplace(TEXT("Context"), Context)
181   Цикл — for (TMap<FString, FAnalyticsEventAttribute>::TConstIterator it(CookAttributes); it; ++it)
183     Вызывает FullEventAttributes.Emplace((*it).Value)
187   Вызывает FShaderStatsFunctions::GatherShaderAnalytics(FullEventAttributes)
190   Вызывает FStudioTelemetry::Get().RecordEvent(TEXT("Core.Cooking"), FullEventAttributes)
195   Объявляет — const int SchemaVersion = 1;
197   Объявляет — TArray<FAnalyticsEventAttribute> SummaryEventAttributes = Attributes;
199   Вызывает SummaryEventAttributes.Emplace(TEXT("SchemaVersion"), SchemaVersion)
200   Вызывает SummaryEventAttributes.Emplace(TEXT("Context"), Context)
203   Цикл — for (TMap<FString, FAnalyticsEventAttribute>::TConstIterator it(CookAttributes); it; ++it)
205     Объявляет — const FString& KeyName = (*it).Key;
208     Если ( KeyName.Find("Cook_Profile_") != INDEX_NONE || KeyName.Find("CookOnTheFlyServer_") != INDEX_NONE || KeyName.Find("Package_") != INDEX_NONE || KeyName.Find("UnversionedProperties_") != INDEX_NONE )
210       Вызывает SummaryEventAttributes.Emplace((*it).Value)
215   Вызывает FStudioTelemetry::Get().RecordEvent(TEXT("Core.Cooking.Summary"), SummaryEventAttributes)
```

<a id="sym-241615"></a>

## FEditorTelemetry::RecordEvent_Cooking::__anon685eb6a10102

Plugins/Experimental/EditorTelemetry/Source/Private/EditorTelemetry.cpp, строка 129 · function

```
FEditorTelemetry::RecordEvent_Cooking::__anon685eb6a10102(const FString& StatName, const TArray<FCookStatsManager::StringKeyValue>& StatAttributes)
```

Лямбда AST · строки 129–166

```
128 Захват лямбды — [&CookAttributes]
130 Объявляет — auto IsJsonFragment = [](const FString& MaybeJsonStr) { if (MaybeJsonStr.Len() >= 2 && ((MaybeJsonStr[0] == TEXT('{') && MaybeJsonStr[MaybeJsonStr.Len() - 1] == TEXT('}')) || (MaybeJsonStr[0] == TEXT('[') && MaybeJsonStr[MaybeJsonStr.Len() - 1] == TEXT(']'))) ) { FString MaybeJsonStrToParse = MaybeJsonStr; return UE::Json::ParseInPlace(MaybeJsonStrToParse).HasValue(); } return false; };
143 Перебор — for (const FCookStatsManager::StringKeyValue& Attr : StatAttributes)
145   Объявляет — FString FormattedAttrName = StatName;
146   Обновляет FormattedAttrName операцией += с TEXT("_")
147   Обновляет FormattedAttrName операцией += с Attr.Key
148   Вызывает FormattedAttrName.ReplaceCharInline(TEXT('.'), TEXT('_'))
150   Если (!CookAttributes.Contains(FormattedAttrName))
152     Если (Attr.Value.IsNumeric())
154       Вызывает CookAttributes.Emplace(FormattedAttrName, FAnalyticsEventAttribute(FormattedAttrName, FCString::Atof(*Attr.Value)))
156     Иначе
156       Если (IsJsonFragment(Attr.Value))
158         Вызывает CookAttributes.Emplace(FormattedAttrName, FAnalyticsEventAttribute(FormattedAttrName, FJsonFragment(CopyTemp(Attr.Value))))
160       Иначе
162         Вызывает CookAttributes.Emplace(FormattedAttrName, FAnalyticsEventAttribute(FormattedAttrName, Attr.Value))
```

<a id="sym-241616"></a>

## FEditorTelemetry::RecordEvent_Cooking::__anon685eb6a10102::__anon685eb6a10202

Plugins/Experimental/EditorTelemetry/Source/Private/EditorTelemetry.cpp, строка 132 · function

```
FEditorTelemetry::RecordEvent_Cooking::__anon685eb6a10102::__anon685eb6a10202(const FString& MaybeJsonStr)
```

Лямбда AST · строки 132–141

```
131 Захват лямбды — []
133 Если (MaybeJsonStr.Len() >= 2 && ((MaybeJsonStr[0] == TEXT('{') && MaybeJsonStr[MaybeJsonStr.Len() - 1] == TEXT('}')) || (MaybeJsonStr[0] == TEXT('[') && MaybeJsonStr[MaybeJsonStr.Len() - 1] == TEXT(']'))) )
137   Объявляет — FString MaybeJsonStrToParse = MaybeJsonStr;
138   Возвращает UE::Json::ParseInPlace(MaybeJsonStrToParse).HasValue()
140 Возвращает false
```

<a id="sym-241617"></a>

## FEditorTelemetry::RecordEvent_Loading

Plugins/Experimental/EditorTelemetry/Source/Private/EditorTelemetry.cpp, строка 221 · function

```
void FEditorTelemetry::RecordEvent_Loading(const FString & Context,double LoadingSeconds,const TArray<FAnalyticsEventAttribute> & Attributes)
```

AST · строки 221–233

```
223 Объявляет — const int SchemaVersion = 5;
225 Объявляет — TArray<FAnalyticsEventAttribute> EventAttributes = Attributes;
227 Вызывает EventAttributes.Emplace(TEXT("SchemaVersion"), SchemaVersion)
228 Вызывает EventAttributes.Emplace(TEXT("Context"), Context)
229 Вызывает EventAttributes.Emplace(TEXT("LoadingName"), Context)
230 Вызывает EventAttributes.Emplace(TEXT("LoadingSeconds"), LoadingSeconds)
232 Вызывает FStudioTelemetry::Get().RecordEvent(TEXT("Core.Loading"), EventAttributes)
```

<a id="sym-241618"></a>

## FEditorTelemetry::RecordEvent_DDCResource

Plugins/Experimental/EditorTelemetry/Source/Private/EditorTelemetry.cpp, строка 235 · function

```
void FEditorTelemetry::RecordEvent_DDCResource(const FString & Context,const TArray<FAnalyticsEventAttribute> & Attributes)
```

AST · строки 235–277

```
237 Ветка препроцессора — #if ENABLE_COOK_STATS
239   Объявляет — TArray<FDerivedDataCacheResourceStat> ResourceStats;
241   Вызывает GatherDerivedDataCacheResourceStats(ResourceStats)
243   Объявляет — const int SchemaVersion = 4;
246   Перебор — for (const FDerivedDataCacheResourceStat& Stat : ResourceStats)
248     Объявляет — const double TotalTimeSec = Stat.BuildTimeSec + Stat.LoadTimeSec;
249     Объявляет — const int64 TotalSizeMB = Stat.BuildSizeMB + Stat.LoadSizeMB;
251     Если (Stat.AssetType.IsEmpty() || Stat.TotalCount==0)
254       Переходит к следующей итерации — continue;
257     Объявляет — TArray<FAnalyticsEventAttribute> EventAttributes = Attributes;
259     Вызывает EventAttributes.Emplace(TEXT("SchemaVersion"), SchemaVersion)
260     Вызывает EventAttributes.Emplace(TEXT("Context"), Context)
261     Вызывает EventAttributes.Emplace(TEXT("AssetType"), Stat.AssetType)
262     Вызывает EventAttributes.Emplace(TEXT("Load_Count"), Stat.LoadCount)
263     Вызывает EventAttributes.Emplace(TEXT("Load_TimeSec"), Stat.LoadTimeSec)
264     Вызывает EventAttributes.Emplace(TEXT("Load_SizeMB"), Stat.LoadSizeMB)
265     Вызывает EventAttributes.Emplace(TEXT("Build_Count"), Stat.BuildCount)
266     Вызывает EventAttributes.Emplace(TEXT("Build_TimeSec"), Stat.BuildTimeSec)
267     Вызывает EventAttributes.Emplace(TEXT("Build_SizeMB"), Stat.BuildSizeMB)
268     Вызывает EventAttributes.Emplace(TEXT("Total_Count"), Stat.TotalCount)
269     Вызывает EventAttributes.Emplace(TEXT("Total_TimeSec"), TotalTimeSec)
270     Вызывает EventAttributes.Emplace(TEXT("Total_SizeMB"), TotalSizeMB)
271     Вызывает EventAttributes.Emplace(TEXT("Efficiency"), Stat.Efficiency)
272     Вызывает EventAttributes.Emplace(TEXT("Thread_TimeSec"), Stat.GameThreadTimeSec)
274     Вызывает FStudioTelemetry::Get().RecordEvent(TEXT("Core.DDC.Resource"), EventAttributes)
```

<a id="sym-241619"></a>

## FEditorTelemetry::RecordEvent_DDCSummary

Plugins/Experimental/EditorTelemetry/Source/Private/EditorTelemetry.cpp, строка 280 · function

```
void FEditorTelemetry::RecordEvent_DDCSummary(const FString & Context,const TArray<FAnalyticsEventAttribute> & Attributes)
```

AST · строки 280–312

```
282 Ветка препроцессора — #if ENABLE_COOK_STATS
283   Объявляет — const int SchemaVersion = 4;
285   Объявляет — TArray<FAnalyticsEventAttribute> EventAttributes = Attributes;
287   Вызывает EventAttributes.Emplace(TEXT("SchemaVersion"), SchemaVersion)
288   Вызывает EventAttributes.Emplace(TEXT("Context"), Context)
291   Объявляет — FDerivedDataCacheSummaryStats SummaryStats;
293   Вызывает GatherDerivedDataCacheSummaryStats(SummaryStats)
296   Перебор — for (const FDerivedDataCacheSummaryStat& Stat : SummaryStats.Stats)
298     Объявляет — FString AttributeName = Stat.Key.Replace(TEXT("."), TEXT("_"));
300     Если (Stat.Value.IsNumeric())
302       Вызывает EventAttributes.Emplace(AttributeName, FCString::Atof(*Stat.Value))
304     Иначе
306       Вызывает EventAttributes.Emplace(AttributeName, Stat.Value)
310   Вызывает FStudioTelemetry::Get().RecordEvent(TEXT("Core.DDC.Summary"), EventAttributes)
```

<a id="sym-241620"></a>

## FEditorTelemetry::RecordEvent_DDCVerification

Plugins/Experimental/EditorTelemetry/Source/Private/EditorTelemetry.cpp, строка 314 · function

```
void FEditorTelemetry::RecordEvent_DDCVerification(const FString & Context,const TArray<FAnalyticsEventAttribute> & Attributes)
```

AST · строки 314–346

```
316 Объявляет — const int SchemaVersion = 1;
318 Объявляет — FDerivedDataCacheVerificationStats DDCVerifyStats;
319 Вызывает GetDerivedDataCacheRef().GatherVerificationStats(DDCVerifyStats)
321 Перебор — for (const FDerivedDataCacheVerificationStat& Stat : DDCVerifyStats.Entries)
323   Если (Stat.RecordsTested > 0 || Stat.ValuesTested > 0)
325     Объявляет — TArray<FAnalyticsEventAttribute> EventAttributes = Attributes;
327     Вызывает EventAttributes.Emplace(TEXT("SchemaVersion"), SchemaVersion)
328     Вызывает EventAttributes.Emplace(TEXT("Context"), Context)
329     Вызывает EventAttributes.Emplace(TEXT("Bucket"), Stat.BucketName)
330     Вызывает EventAttributes.Emplace(TEXT("RecordsTested"), Stat.RecordsTested)
331     Вызывает EventAttributes.Emplace(TEXT("RecordsMatchedCache"), Stat.RecordsMatchedCache)
332     Вызывает EventAttributes.Emplace(TEXT("RecordsNotInCache"), Stat.RecordsNotInCache)
333     Вызывает EventAttributes.Emplace(TEXT("ValuesTested"), Stat.ValuesTested)
334     Вызывает EventAttributes.Emplace(TEXT("ValuesTestedBytes"), Stat.ValuesTestedBytes)
335     Вызывает EventAttributes.Emplace(TEXT("ValuesMatchedCache"), Stat.ValuesMatchedCache)
336     Вызывает EventAttributes.Emplace(TEXT("ValuesMatchedCacheBytes"), Stat.ValuesMatchedCacheBytes)
337     Вызывает EventAttributes.Emplace(TEXT("ValuesNotInCache"), Stat.ValuesNotInCache)
338     Вызывает EventAttributes.Emplace(TEXT("ValuesNotInCacheBytes"), Stat.ValuesNotInCacheBytes)
339     Вызывает EventAttributes.Emplace(TEXT("ValuesChanged"), Stat.ValuesChanged)
340     Вызывает EventAttributes.Emplace(TEXT("ValuesChangedBytes"), Stat.ValuesChangedBytes)
341     Вызывает EventAttributes.Emplace(TEXT("ValuesNotInRequest"), Stat.ValuesNotInRequest)
342     Вызывает EventAttributes.Emplace(TEXT("ValuesNotInRequestBytes"), Stat.ValuesNotInRequestBytes)
343     Вызывает FStudioTelemetry::Get().RecordEvent(TEXT("Core.DDC.Verify"), EventAttributes)
```

<a id="sym-241621"></a>

## FEditorTelemetry::RecordEvent_Zen

Plugins/Experimental/EditorTelemetry/Source/Private/EditorTelemetry.cpp, строка 348 · function

```
void FEditorTelemetry::RecordEvent_Zen(const FString & Context,const TArray<FAnalyticsEventAttribute> & Attributes)
```

AST · строки 348–363

```
351 Если (UE::Zen::IsDefaultServicePresent())
353   Объявляет — const int SchemaVersion = 2;
355   Объявляет — TArray<FAnalyticsEventAttribute> EventAttributes = Attributes;
357   Вызывает EventAttributes.Emplace(TEXT("SchemaVersion"), SchemaVersion)
358   Вызывает EventAttributes.Emplace(TEXT("Context"), Context)
360   Вызывает UE::Zen::GetDefaultServiceInstance().GatherAnalytics(EventAttributes)
361   Вызывает FStudioTelemetry::Get().RecordEvent(TEXT("Core.Zen"), EventAttributes)
```

<a id="sym-241622"></a>

## FEditorTelemetry::RecordEvent_VirtualAssets

Plugins/Experimental/EditorTelemetry/Source/Private/EditorTelemetry.cpp, строка 365 · function

```
void FEditorTelemetry::RecordEvent_VirtualAssets(const FString & Context,const TArray<FAnalyticsEventAttribute> & Attributes)
```

AST · строки 365–381

```
367 Если (UE::Virtualization::IVirtualizationSystem::Get().IsEnabled())
369   Объявляет — const int SchemaVersion = 2;
371   Объявляет — TArray<FAnalyticsEventAttribute> EventAttributes = Attributes;
373   Вызывает EventAttributes.Emplace(TEXT("SchemaVersion"), SchemaVersion)
374   Вызывает EventAttributes.Emplace(TEXT("Context"), Context)
377   Вызывает UE::Virtualization::IVirtualizationSystem::Get().GatherAnalytics(EventAttributes)
379   Вызывает FStudioTelemetry::Get().RecordEvent(TEXT("Core.VirtualAssets"), EventAttributes)
```

<a id="sym-241623"></a>

## FEditorTelemetry::RecordEvent_ShaderStats

Plugins/Experimental/EditorTelemetry/Source/Private/EditorTelemetry.cpp, строка 383 · function

```
void FEditorTelemetry::RecordEvent_ShaderStats(const FString & Context,const TArray<FAnalyticsEventAttribute> & Attributes)
```

AST · строки 383–395

```
385 Объявляет — const int SchemaVersion = 1;
387 Объявляет — TArray<FAnalyticsEventAttribute> EventAttributes = Attributes;
389 Вызывает EventAttributes.Emplace(TEXT("SchemaVersion"), SchemaVersion)
390 Вызывает EventAttributes.Emplace(TEXT("Context"), Context)
392 Вызывает FShaderStatsFunctions::GatherShaderAnalytics(EventAttributes)
394 Вызывает FStudioTelemetry::Get().RecordEvent(TEXT("Core.ShaderStats"), EventAttributes)
```

<a id="sym-241624"></a>

## FEditorTelemetry::RecordEvent_MemoryLLM

Plugins/Experimental/EditorTelemetry/Source/Private/EditorTelemetry.cpp, строка 397 · function

```
void FEditorTelemetry::RecordEvent_MemoryLLM(const FString & Context,const TArray<FAnalyticsEventAttribute> & Attributes)
```

AST · строки 397–436

```
399 Ветка препроцессора — #if ENABLE_LOW_LEVEL_MEM_TRACKER
400   Если (FStudioTelemetry::Get().IsSessionRunning())
402     Объявляет — auto RecordLLMMemoryEvent = [&Attributes](const FString& Context, const FString& TagSet, TMap<FName, uint64>& LLMTrackedMemoryMap) { for (TMap<FName, uint64>::TConstIterator It(LLMTrackedMemoryMap); It; ++It) { const int SchemaVersion = 2; TArray<FAnalyticsEventAttribute> EventAttributes = Attributes; EventAttributes.Emplace(TEXT("SchemaVersion"), SchemaVersion); EventAttributes.Emplace(TEXT("Context"), Context); EventAttributes.Emplace(TEXT("TagSet"), TagSet); EventAttributes.Emplace(TEXT("Name"), It->Key); EventAttributes.Emplace(TEXT("Size"), It->Value); FStudioTelemetry::Get().RecordEvent("Core.Memory.LLM", EventAttributes); } };
421     Объявляет — TMap<FName, uint64> LLMTrackedNoneMemory;
422     Вызывает FLowLevelMemTracker::Get().GetTrackedTagsNamesWithAmount(LLMTrackedNoneMemory, ELLMTracker::Default, ELLMTagSet::None)
423     Вызывает RecordLLMMemoryEvent(Context, TEXT("None"), LLMTrackedNoneMemory)
426     Объявляет — TMap<FName, uint64> LLMTrackedAssetClassesMemory;
427     Вызывает FLowLevelMemTracker::Get().GetTrackedTagsNamesWithAmount(LLMTrackedAssetClassesMemory, ELLMTracker::Default, ELLMTagSet::AssetClasses)
428     Вызывает RecordLLMMemoryEvent(Context, TEXT("AssetClasses"), LLMTrackedAssetClassesMemory)
431     Объявляет — TMap<FName, uint64> LLMTrackedAssetMemory;
432     Вызывает FLowLevelMemTracker::Get().GetTrackedTagsNamesWithAmount(LLMTrackedAssetMemory, ELLMTracker::Default, ELLMTagSet::Assets)
433     Вызывает RecordLLMMemoryEvent(Context, TEXT("Assets"), LLMTrackedAssetMemory)
```

<a id="sym-241625"></a>

## FEditorTelemetry::RecordEvent_MemoryLLM::__anon685eb6a10302

Plugins/Experimental/EditorTelemetry/Source/Private/EditorTelemetry.cpp, строка 403 · function

```
FEditorTelemetry::RecordEvent_MemoryLLM::__anon685eb6a10302(const FString& Context, const FString& TagSet, TMap<FName, uint64>& LLMTrackedMemoryMap)
```

Лямбда AST · строки 403–418

```
402 Захват лямбды — [&Attributes]
404 Цикл — for (TMap<FName, uint64>::TConstIterator It(LLMTrackedMemoryMap); It; ++It)
406   Объявляет — const int SchemaVersion = 2;
408   Объявляет — TArray<FAnalyticsEventAttribute> EventAttributes = Attributes;
410   Вызывает EventAttributes.Emplace(TEXT("SchemaVersion"), SchemaVersion)
411   Вызывает EventAttributes.Emplace(TEXT("Context"), Context)
412   Вызывает EventAttributes.Emplace(TEXT("TagSet"), TagSet)
413   Вызывает EventAttributes.Emplace(TEXT("Name"), It->Key)
414   Вызывает EventAttributes.Emplace(TEXT("Size"), It->Value)
416   Вызывает FStudioTelemetry::Get().RecordEvent("Core.Memory.LLM", EventAttributes)
```

<a id="sym-241626"></a>

## FEditorTelemetry::RecordEvent_CoreSystems

Plugins/Experimental/EditorTelemetry/Source/Private/EditorTelemetry.cpp, строка 438 · function

```
void FEditorTelemetry::RecordEvent_CoreSystems(const FString & Context,const TArray<FAnalyticsEventAttribute> & Attributes)
```

AST · строки 438–445

```
440 Вызывает FEditorTelemetry::RecordEvent_DDCResource(Context, Attributes)
441 Вызывает FEditorTelemetry::RecordEvent_DDCSummary(Context, Attributes)
442 Вызывает FEditorTelemetry::RecordEvent_Zen(Context, Attributes)
443 Вызывает FEditorTelemetry::RecordEvent_VirtualAssets(Context, Attributes)
444 Вызывает FEditorTelemetry::RecordEvent_MemoryLLM(Context, Attributes)
```

<a id="sym-241627"></a>

## FEditorTelemetry::RegisterCollectionWorkflowDelegates

Plugins/Experimental/EditorTelemetry/Source/Private/EditorTelemetry.cpp, строка 447 · function

```
void FEditorTelemetry::RegisterCollectionWorkflowDelegates(FTelemetryRouter & Router)
```

AST · строки 447–500

```
449 Вызывает Router.OnTelemetry<FAssetAddedToCollectionTelemetryEvent>([](const FAssetAddedToCollectionTelemetryEvent& Event) { const int SchemaVersion = 1; FStudioTelemetry::Get().RecordEvent(TEXT("Editor.Collections.AssetsAdded"), { { TEXT("SchemaVersion"), SchemaVersion}, { TEXT("DurationSec"), Event.DurationSec}, { TEXT("ObjectCount"), Event.NumAdded}, { TEXT("Workflow"), Event.Workflow}, { TEXT("CollectionShareType"), ECollectionShareType::ToString(Event.CollectionShareType)}, }); })
463 Вызывает Router.OnTelemetry<FAssetRemovedFromCollectionTelemetryEvent>([](const FAssetRemovedFromCollectionTelemetryEvent& Event) { const int SchemaVersion = 1; FStudioTelemetry::Get().RecordEvent(TEXT("Editor.Collections.AssetsRemoved"), { { TEXT("SchemaVersion"), SchemaVersion}, { TEXT("DurationSec"), Event.DurationSec}, { TEXT("ObjectCount"), Event.NumRemoved}, { TEXT("Workflow"), Event.Workflow}, { TEXT("CollectionShareType"), ECollectionShareType::ToString(Event.CollectionShareType) }, }); })
477 Вызывает Router.OnTelemetry<FCollectionCreatedTelemetryEvent>([](const FCollectionCreatedTelemetryEvent& Event) { const int SchemaVersion = 1; FStudioTelemetry::Get().RecordEvent(TEXT("Editor.Collections.CollectionCreated"), { { TEXT("SchemaVersion"), SchemaVersion}, { TEXT("DurationSec"), Event.DurationSec}, { TEXT("CollectionShareType"), ECollectionShareType::ToString(Event.CollectionShareType)}, }); })
489 Вызывает Router.OnTelemetry<FCollectionsDeletedTelemetryEvent>([](const FCollectionsDeletedTelemetryEvent& Event) { const int SchemaVersion = 1; FStudioTelemetry::Get().RecordEvent(TEXT("Editor.Collections.CollectionDeleted"), { { TEXT("SchemaVersion"), SchemaVersion}, { TEXT("DurationSec"), Event.DurationSec}, { TEXT("ObjectCount"), Event.CollectionsDeleted}, }); })
```

<a id="sym-241628"></a>

## FEditorTelemetry::RegisterCollectionWorkflowDelegates::__anon685eb6a10402

Plugins/Experimental/EditorTelemetry/Source/Private/EditorTelemetry.cpp, строка 450 · function

```
FEditorTelemetry::RegisterCollectionWorkflowDelegates::__anon685eb6a10402(const FAssetAddedToCollectionTelemetryEvent& Event)
```

Лямбда AST · строки 450–461

```
449 Захват лямбды — []
451 Объявляет — const int SchemaVersion = 1;
453 Вызывает FStudioTelemetry::Get().RecordEvent(TEXT("Editor.Collections.AssetsAdded"), { { TEXT("SchemaVersion"), SchemaVersion}, { TEXT("DurationSec"), Event.DurationSec}, { TEXT("ObjectCount"), Event.NumAdded}, { TEXT("Workflow"), Event.Workflow}, { TEXT("CollectionShareType"), ECollectionShareType::ToString(Event.CollectionShareType)}, })
```

<a id="sym-241629"></a>

## FEditorTelemetry::RegisterCollectionWorkflowDelegates::__anon685eb6a10502

Plugins/Experimental/EditorTelemetry/Source/Private/EditorTelemetry.cpp, строка 464 · function

```
FEditorTelemetry::RegisterCollectionWorkflowDelegates::__anon685eb6a10502(const FAssetRemovedFromCollectionTelemetryEvent& Event)
```

Лямбда AST · строки 464–475

```
463 Захват лямбды — []
465 Объявляет — const int SchemaVersion = 1;
467 Вызывает FStudioTelemetry::Get().RecordEvent(TEXT("Editor.Collections.AssetsRemoved"), { { TEXT("SchemaVersion"), SchemaVersion}, { TEXT("DurationSec"), Event.DurationSec}, { TEXT("ObjectCount"), Event.NumRemoved}, { TEXT("Workflow"), Event.Workflow}, { TEXT("CollectionShareType"), ECollectionShareType::ToString(Event.CollectionShareType) }, })
```

<a id="sym-241630"></a>

## FEditorTelemetry::RegisterCollectionWorkflowDelegates::__anon685eb6a10602

Plugins/Experimental/EditorTelemetry/Source/Private/EditorTelemetry.cpp, строка 478 · function

```
FEditorTelemetry::RegisterCollectionWorkflowDelegates::__anon685eb6a10602(const FCollectionCreatedTelemetryEvent& Event)
```

Лямбда AST · строки 478–487

```
477 Захват лямбды — []
479 Объявляет — const int SchemaVersion = 1;
481 Вызывает FStudioTelemetry::Get().RecordEvent(TEXT("Editor.Collections.CollectionCreated"), { { TEXT("SchemaVersion"), SchemaVersion}, { TEXT("DurationSec"), Event.DurationSec}, { TEXT("CollectionShareType"), ECollectionShareType::ToString(Event.CollectionShareType)}, })
```

<a id="sym-241631"></a>

## FEditorTelemetry::RegisterCollectionWorkflowDelegates::__anon685eb6a10702

Plugins/Experimental/EditorTelemetry/Source/Private/EditorTelemetry.cpp, строка 490 · function

```
FEditorTelemetry::RegisterCollectionWorkflowDelegates::__anon685eb6a10702(const FCollectionsDeletedTelemetryEvent& Event)
```

Лямбда AST · строки 490–499

```
489 Захват лямбды — []
491 Объявляет — const int SchemaVersion = 1;
493 Вызывает FStudioTelemetry::Get().RecordEvent(TEXT("Editor.Collections.CollectionDeleted"), { { TEXT("SchemaVersion"), SchemaVersion}, { TEXT("DurationSec"), Event.DurationSec}, { TEXT("ObjectCount"), Event.CollectionsDeleted}, })
```

<a id="sym-241632"></a>

## FEditorTelemetry::HitchSamplerCallback

Plugins/Experimental/EditorTelemetry/Source/Private/EditorTelemetry.cpp, строка 504 · function

```
void FEditorTelemetry::HitchSamplerCallback()
```

AST · строки 504–513

```
507 Если (FApp::HasFocus())
510   Записывает в HitchAvergageFPS значение (HitchAvergageFPS * HitchSampleCount + GAverageFPS) / (double)(HitchSampleCount + 1)
511   Операция — HitchSampleCount++
```

<a id="sym-241633"></a>

## FEditorTelemetry::HeartbeatCallback

Plugins/Experimental/EditorTelemetry/Source/Private/EditorTelemetry.cpp, строка 515 · function

```
void FEditorTelemetry::HeartbeatCallback()
```

AST · строки 515–558

```
517 Если (HitchSampleCount>0)
520   Объявляет — const bool IsHitching = HitchAvergageFPS < MinFPSForHitching;
521   Объявляет — static uint32 HitchCount = 0;
522   Обновляет HitchCount операцией += с IsHitching ? 1 : 0
524   Если (IsHitching == false && HitchingSpan.IsValid() == true)
527     Объявляет — TArray<FAnalyticsEventAttribute> Attributes;
528     Объявляет — const double ElapsedTime = HitchingSpan->GetElapsedTime();
529     Вызывает Attributes.Emplace(FAnalyticsEventAttribute(TEXT("Hitch_Count"), HitchCount))
530     Вызывает Attributes.Emplace(FAnalyticsEventAttribute(TEXT("Hitch_HitchesPerSecond"), ElapsedTime>0? (float)HitchCount / ElapsedTime : 0.0))
531     Вызывает Attributes.Emplace(FAnalyticsEventAttribute(TEXT("Hitch_AverageFPS"), HitchAvergageFPS))
532     Вызывает Attributes.Emplace(TEXT("MapName"), EditorMapName)
533     Вызывает Attributes.Emplace(TEXT("PIE_MapName"), PIEMapName)
536     Вызывает FStudioTelemetry::Get().EndSpan(HitchingSpan, Attributes)
539     Вызывает FStudioTelemetry::Get().RecordEvent(TEXT("Core.Hitch"), Attributes)
542     Вызывает RecordEvent_CoreSystems(TEXT("Hitch"))
545     Вызывает HitchingSpan.Reset()
547   Иначе
547     Если (IsHitching == true && HitchingSpan.IsValid() == false)
550       Записывает в HitchingSpan значение FStudioTelemetry::Get().StartSpan(HitchingSpanName)
551       Записывает в HitchCount значение 1
555   Записывает в HitchSampleCount значение 0
556   Записывает в HitchAvergageFPS значение 0
```

<a id="sym-241634"></a>

## FEditorTelemetry::StartSession

Plugins/Experimental/EditorTelemetry/Source/Private/EditorTelemetry.cpp, строка 560 · function

```
void FEditorTelemetry::StartSession()
```

AST · строки 560–1221

```
562 Если (FStudioTelemetry::Get().IsSessionRunning() == false)
564   Завершает вызов без значения
567 Записывает в SessionStartTime значение FPlatformTime::Seconds()
570 Если (GIsEditor==true && IsRunningCommandlet()==false)
573   Записывает в EditorSpan значение FStudioTelemetry::Get().StartSpan(EditorSpanName)
574   Записывает в EditorBootSpan значение FStudioTelemetry::Get().StartSpan(EditorBootSpanName, EditorSpan)
575   Записывает в EditorMapName значение TEXT("None")
577   Объявляет — TArray<FAnalyticsEventAttribute> Attributes;
578   Вызывает Attributes.Emplace(FAnalyticsEventAttribute(TEXT("MapName"), EditorMapName))
579   Вызывает EditorBootSpan->AddAttributes(Attributes)
581   Вызывает FEditorDelegates::OnEditorBoot.AddLambda([this](double) { TArray<FAnalyticsEventAttribute> Attributes; Attributes.Emplace(TEXT("PluginCount"), TotalPluginCount); EditorBootSpan->AddAttributes(Attributes); FStudioTelemetry::Get().EndSpan(EditorBootSpan); // Callback is received when the editor has booted but has not been initialized FEditorTelemetry::RecordEvent_Loading(TEXT("Editor.Boot"), EditorBootSpan->GetDuration(), EditorBootSpan->GetAttributes()); FEditorTelemetry::RecordEvent_CoreSystems(TEXT("Editor.Boot"), EditorBootSpan->GetAttributes()); EditorInitilizeSpan = FStudioTelemetry::Get().StartSpan(EditorInitilizeSpanName, EditorSpan); })
596   Вызывает FEditorDelegates::OnEditorInitialized.AddLambda([this](double TimeToInitializeEditor) { TimeToBootEditor = TimeToInitializeEditor; // Editor has initialized TArray<FAnalyticsEventAttribute> Attributes; Attributes.Emplace(TEXT("MapName"), EditorMapName); Attributes.Emplace(TEXT("PluginCount"), TotalPluginCount); EditorInitilizeSpan->AddAttributes(Attributes); // Editor has finished initializing so start the Editor Interact span FStudioTelemetry::Get().EndSpan(EditorInitilizeSpan); FEditorTelemetry::RecordEvent_Loading(TEXT("Editor.Initialize"), EditorInitilizeSpan->GetDuration(), EditorInitilizeSpan->GetAttributes()); FEditorTelemetry::RecordEvent_CoreSystems(TEXT("Editor.Initialize"), EditorInitilizeSpan->GetAttributes()); FEditorTelemetry::RecordEvent_Loading(TEXT("TimeToEdit"), TimeToInitializeEditor, EditorInitilizeSpan->GetAttributes()); EditorInteractSpan = FStudioTelemetry::Get().StartSpan(EditorInteractSpanName, EditorSpan); // Install callbacks for Open Asset Dialogue GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OnAssetEditorRequestedOpen().AddLambda([this](UObject* Asset) { AssetOpenStartTime = FPlatformTime::Seconds(); FStudioTelemetry::Get().StartSpan(OpenAssetEditorSpan); }); GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OnAssetOpenedInEditor().AddLambda([this](UObject* Asset, IAssetEditorInstance*) { TArray<FAnalyticsEventAttribute> Attributes; Attributes.Emplace(TEXT("MapName"), EditorMapName); if (Asset != nullptr) { Attributes.Emplace(TEXT("AssetPath"), Asset->GetFullName()); Attributes.Emplace(TEXT("AssetClass"), Asset->GetClass()->GetName()); } FStudioTelemetry::Get().EndSpan(OpenAssetEditorSpan, Attributes); }); // Setup a timer for a Heartbeat callback FTimerDelegate HeartbeatDelegate; HeartbeatDelegate.BindRaw(this, &FEditorTelemetry::HeartbeatCallback); GEditor->GetTimerManager()->SetTimer(TelemetryHeartbeatTimerHandle, HeartbeatDelegate, HeartbeatIntervalSeconds, true); // Setup the timer for the Hitch Detector callback FTimerDelegate HitchSamplerDelegate; HitchSamplerDelegate.BindRaw(this, &FEditorTelemetry::HitchSamplerCallback); GEditor->GetTimerManager()->SetTimer(TelemetryHitchSamplerTimerHandle, HitchSamplerDelegate, HitchSamplerIntervalSeconds, true); })
649   Вызывает FEditorDelegates::StartPIE.AddLambda([this](bool) { // PIE mode has been started. The user has pressed the Start PIE button. // Finish the Editor span FStudioTelemetry::Get().EndSpan(EditorSpan); EditorSessionCount++; // Start PIE span PIESpan = FStudioTelemetry::Get().StartSpan(PIESpanName); // Append the PIE transition count to the PIE name PIEStartupSpan = FStudioTelemetry::Get().StartSpan(PIESessionCount == 0 ? PIEStartupSpanName : FName(*FString::Printf(TEXT("%s.Iterate"), *PIEStartupSpanName.ToString())), PIESpan); TArray<FAnalyticsEventAttribute> Attributes; Attributes.Emplace(TEXT("MapName"), EditorMapName); PIESpan->AddAttributes(Attributes); PIEStartupSpan->AddAttributes(Attributes); })
669   Вызывает FEditorDelegates::PreBeginPIE.AddLambda([this](bool) { PIEPreBeginSpan = FStudioTelemetry::Get().StartSpan(PIESessionCount == 0 ? PIEPreBeginSpanName : FName(*FString::Printf(TEXT("%s.Iterate"), *PIEPreBeginSpanName.ToString())), PIESpan); PIEPreBeginSpan->AddAttributes(PIESpan->GetAttributes()); })
675   Вызывает FEditorDelegates::BeginPIE.AddLambda([this](bool) { FStudioTelemetry::Get().EndSpan(PIEPreBeginSpan); })
680   Вызывает FWorldDelegates::OnPIEMapCreated.AddLambda([this](UGameInstance* GameInstance) { // A new PIE map was created PIELoadMapSpan = FStudioTelemetry::Get().StartSpan(PIELoadMapSpanName, PIEStartupSpan); })
686   Вызывает FWorldDelegates::OnPIEMapReady.AddLambda([this](UGameInstance* GameInstance) { // PIE map is now loaded and ready to use PIEMapName = FPaths::GetBaseFilename(GameInstance->PIEMapName); TArray<FAnalyticsEventAttribute> Attributes; Attributes.Emplace(TEXT("MapName"), EditorMapName); Attributes.Emplace(TEXT("PIE_MapName"), PIEMapName); PIELoadMapSpan->AddAttributes(Attributes); FStudioTelemetry::Get().EndSpan(PIELoadMapSpan); FEditorTelemetry::RecordEvent_Loading(TEXT("PIE.LoadMap"), PIELoadMapSpan->GetDuration(), PIELoadMapSpan->GetAttributes()); FEditorTelemetry::RecordEvent_CoreSystems(TEXT("PIE.LoadMap"), PIELoadMapSpan->GetAttributes()); })
703   Вызывает FWorldDelegates::OnPIEReady.AddLambda([this](UGameInstance* GameInstance) { if (PIESpan.IsValid()) { if (PIEStartupSpan.IsValid()) { // PIE is now ready for user interaction // Keep track of the PIE transition counts TArray<FAnalyticsEventAttribute> Attributes; Attributes.Emplace(TEXT("PIE_TransitionCount"), PIESessionCount); PIESpan->AddAttributes(Attributes); PIEStartupSpan->AddAttributes(Attributes); FStudioTelemetry::Get().EndSpan(PIEStartupSpan); // Record the PIE startup FEditorTelemetry::RecordEvent_Loading(TEXT("PIE.Startup"), PIEStartupSpan->GetDuration(), PIEStartupSpan->GetAttributes()); FEditorTelemetry::RecordEvent_CoreSystems(TEXT("PIE.Startup"), PIEStartupSpan->GetAttributes()); // Record the time from start PIE to PIE if (PIESessionCount == 0) { const double TimeInEditor = EditorLoadMapSpan.IsValid() ? EditorLoadMapSpan->GetDuration() : 0.0; const double TimeToStartPIE = PIEStartupSpan->GetDuration(); const double TimeToBootToPIE = TimeToBootEditor + TimeInEditor + TimeToStartPIE; // Record the absolute time from editor boot to PIE FEditorTelemetry::RecordEvent_Loading(TEXT("TimeToPIE"), TimeToBootToPIE, PIEStartupSpan->GetAttributes()); } } PIEInteractSpan = FStudioTelemetry::Get().StartSpan(PIESessionCount == 0 ? PIEInteractSpanName : FName(*FString::Printf(TEXT("%s.Iterate"), *PIEInteractSpanName.ToString())), PIESpan); PIEInteractSpan->AddAttributes(PIESpan->GetAttributes()); } })
741   Вызывает FEditorDelegates::EndPIE.AddLambda([this](bool) { if (PIESpan.IsValid()) { // PIE is ending so no longer interactive FStudioTelemetry::Get().EndSpan(PIEInteractSpan); PIEShutdownSpan = FStudioTelemetry::Get().StartSpan(PIESessionCount == 0 ? PIEShutdownSpanName : FName(*FString::Printf(TEXT("%s.Iterate"), *PIEShutdownSpanName.ToString())), PIESpan); PIEShutdownSpan->AddAttributes(PIESpan->GetAttributes()); } })
752   Вызывает FEditorDelegates::ShutdownPIE.AddLambda([this](bool) { if (PIESpan.IsValid()) { // PIE has shutdown, ie. the user has pressed the Stop PIE button, and we are going back to interactive Editor mode FStudioTelemetry::Get().EndSpan(PIEShutdownSpan); FEditorTelemetry::RecordEvent_Loading(TEXT("PIE.Shutdown"), PIEShutdownSpan->GetDuration(), PIEShutdownSpan->GetAttributes()); FEditorTelemetry::RecordEvent_CoreSystems(TEXT("PIE.Shutdown"), PIEShutdownSpan->GetAttributes()); FStudioTelemetry::Get().EndSpan(PIESpan); } PIESessionCount++; TArray<FAnalyticsEventAttribute> Attributes; Attributes.Emplace(TEXT("MapName"), EditorMapName); // Restart the Editor span EditorSpan = FStudioTelemetry::Get().StartSpan(EditorSpanName, Attributes); EditorInteractSpan = FStudioTelemetry::Get().StartSpan(FName(*FString::Printf(TEXT("%s%d"), *EditorInteractSpanName.ToString(), EditorSessionCount)), EditorSpan); })
774   Вызывает FEditorDelegates::OnMapLoad.AddLambda([this](const FString& MapName, FCanLoadMap& OutCanLoadMap) { if (MapName.Len() > 0) { // The Editor loads a new map EditorLoadMapSpan = FStudioTelemetry::Get().StartSpan(EditorLoadMapSpanName, EditorSpan); } })
783   Вызывает FEditorDelegates::OnMapOpened.AddLambda([this](const FString& MapName, bool Unused) { if (EditorLoadMapSpan.IsValid()) { // The new editor map was actually opened EditorMapName = FPaths::GetBaseFilename(MapName); TArray<FAnalyticsEventAttribute> Attributes; Attributes.Emplace(TEXT("MapName"), EditorMapName); EditorSpan->AddAttributes(Attributes); EditorLoadMapSpan->AddAttributes(Attributes); FStudioTelemetry::Get().EndSpan(EditorLoadMapSpan); FEditorTelemetry::RecordEvent_Loading(TEXT("Editor.LoadMap"), EditorLoadMapSpan->GetDuration(), EditorLoadMapSpan->GetAttributes()); FEditorTelemetry::RecordEvent_CoreSystems(TEXT("Editor.LoadMap"), EditorLoadMapSpan->GetAttributes()); EditorLoadMapSpan.Reset(); } })
807 Вызывает FModuleManager::Get().OnModulesChanged().AddLambda([this](FName ModuleName, EModuleChangeReason ChangeReason) { switch (ChangeReason) { default: { break; } case EModuleChangeReason::ModuleLoaded: { TotalPluginCount++; // Hook into Asset Registry Scan callbacks as as soon as it is loaded if (ModuleName == TEXT("AssetRegistry")) { FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry")); AssetRegistryModule.Get().OnScanStarted().AddLambda([this]() { if (AssetRegistryScanCount == 0) { // Start the Asset Registry Scan span AssetRegistryScanSpan = FStudioTelemetry::Get().StartSpan(AssetRegistryScanSpanName, EditorSpan); } AssetRegistryScanCount++; }); AssetRegistryModule.Get().OnScanEnded().AddLambda([this]() { AssetRegistryScanCount--; if (AssetRegistryScanCount == 0) { // End the Asset Registry Scan span TArray<FAnalyticsEventAttribute> Attributes; Attributes.Emplace(TEXT("MapName"), EditorMapName); FStudioTelemetry::Get().EndSpan(AssetRegistryScanSpan, Attributes); } }); } break; } case EModuleChangeReason::ModuleUnloaded: { TotalPluginCount--; break; } } })
862 Вызывает ensureMsgf(GWarn, TEXT("GWarn was not valid"))
864 Если (GWarn != nullptr)
867   Вызывает GWarn->OnStartSlowTaskWithGuid().AddLambda([this](FGuid TaskGuid, const FText& TaskName) { // Slow tasks can possibly be started from multiple threads, so we need to protect the registered span table FScopeLock ScopeLock(&TaskSpanCriticalSection); TSharedPtr<IAnalyticsSpan>* SpanPtr = TaskSpans.Find(TaskGuid); // Only one task with this Guid is running asynchronously is supported at this time. if (SpanPtr == nullptr) { TArray<FAnalyticsEventAttribute> Attributes; Attributes.Emplace(TEXT("MapName"), EditorMapName); Attributes.Emplace(TEXT("TaskName"), TaskName.ToString()); // Create and start a new slow task span TSharedPtr<IAnalyticsSpan> SlowTaskSpan = FStudioTelemetry::Get().StartSpan(TEXT("SlowTask"), Attributes); // Store this SlowTask span so we can find it when it finishes TaskSpans.Add(TaskGuid, SlowTaskSpan); } TRACE_BEGIN_REGION(*TaskName.ToString()); })
892   Вызывает GWarn->OnFinalizeSlowTaskWithGuid().AddLambda([this](FGuid TaskGuid, const FText& TaskName) { TRACE_END_REGION(*TaskName.ToString()); // Slow tasks can possibly be finalized from multiple threads, so we need to protect the registered span table FScopeLock ScopeLock(&TaskSpanCriticalSection); // Find the task we stored off when we started this task TSharedPtr<IAnalyticsSpan>* SpanPtr = TaskSpans.Find(TaskGuid); if (SpanPtr != nullptr) { TSharedPtr<IAnalyticsSpan> SlowTaskSpan = *SpanPtr; FStudioTelemetry::Get().EndSpan(SlowTaskSpan); // Remove the SlowTask span from the registry TaskSpans.Remove(TaskGuid); } })
915 Если (GUnrealEd != nullptr && GUnrealEd->CookServer != nullptr)
917   Вызывает UE::Cook::FDelegates::CookFinished.AddLambda([this](UE::Cook::ICookInfo& CookInfo) { if (CookInfo.GetCookType() != UE::Cook::ECookType::ByTheBook) { return; } TArray<FAnalyticsEventAttribute> Attributes; Attributes.Emplace(TEXT("MapName"), EditorMapName); FEditorTelemetry::RecordEvent_Cooking(TEXT("Cook.End"), Attributes); FEditorTelemetry::RecordEvent_CoreSystems(TEXT("Cook.End"), Attributes); FEditorTelemetry::RecordEvent_DDCVerification(TEXT("Cook.End"), Attributes); FEditorTelemetry::RecordEvent_ShaderStats(TEXT("Cook.End"), CookingSpan->GetAttributes()); })
933 Вызывает UE::Cook::FDelegates::CookStarted.AddLambda([this](UE::Cook::ICookInfo& CookInfo) { if (CookInfo.GetCookType() != UE::Cook::ECookType::ByTheBook) { return; } // Begin the cooking span CookingSpan = FStudioTelemetry::Get().StartSpan(TEXT("Cooking")); TArray<FAnalyticsEventAttribute> Attributes; Attributes.Emplace(TEXT("MapName"), EditorMapName); CookingSpan->AddAttributes(Attributes); const double TimeToCook = FPlatformTime::Seconds() - SessionStartTime; FEditorTelemetry::RecordEvent_Loading(TEXT("Cook.Start"), TimeToCook, CookingSpan->GetAttributes()); })
951 Вызывает UE::Cook::FDelegates::CookFinished.AddLambda([this](UE::Cook::ICookInfo& CookInfo) { if (CookInfo.GetCookType() != UE::Cook::ECookType::ByTheBook) { return; } uint32 MultiprocessId = 0; FParse::Value(FCommandLine::Get(), TEXT("-MultiprocessId="), MultiprocessId); const bool bIsCookWorker = MultiprocessId != 0; if (bIsCookWorker) { // Cook-worker specific telemetry goes here FEditorTelemetry::RecordEvent_DDCVerification(TEXT("Cook.End"), CookingSpan->GetAttributes()); } else { // Cook director/single-process cook telemetry goes here FEditorTelemetry::RecordEvent_Cooking(TEXT("Cook.End"), CookingSpan->GetAttributes()); FEditorTelemetry::RecordEvent_CoreSystems(TEXT("Cook.End"), CookingSpan->GetAttributes()); FEditorTelemetry::RecordEvent_DDCVerification(TEXT("Cook.End"), CookingSpan->GetAttributes()); FEditorTelemetry::RecordEvent_ShaderStats(TEXT("Cook.End"), CookingSpan->GetAttributes()); // End the cooking span FStudioTelemetry::Get().EndSpan(CookingSpan); } })
981 Объявляет — FContentBrowserModule* ContentBrowserModule = FModuleManager::GetModulePtr<FContentBrowserModule>( TEXT("ContentBrowser") );
983 Объявляет — FTelemetryRouter& Router = FTelemetryRouter::Get();
985 Объявляет — using namespace UE::Telemetry::ContentBrowser;
986 Вызывает Router.OnTelemetry<FBackendFilterTelemetry>([this](const FBackendFilterTelemetry& Data) { FString DataFilterText = LexToString(FJsonNull{}); if (Data.DataFilter) { Private::FAnalyticsJsonWriter J(&DataFilterText); J.WriteObjectStart(); J.WriteValue("RecursivePaths", Data.DataFilter->bRecursivePaths); J.WriteValue("ItemTypeFilter", UEnum::GetValueOrBitfieldAsString(Data.DataFilter->ItemTypeFilter)); J.WriteValue("ItemCategoryFilter", UEnum::GetValueOrBitfieldAsString(Data.DataFilter->ItemCategoryFilter)); J.WriteValue("ItemAttributeFilter", UEnum::GetValueOrBitfieldAsString(Data.DataFilter->ItemAttributeFilter)); TArray<const UScriptStruct*> FilterTypes = Data.DataFilter->ExtraFilters.GetFilterTypes(); if (FilterTypes.Num() > 0) { J.WriteArrayStart("FilterTypes"); for (const UScriptStruct* Type : FilterTypes) { J.WriteValue(Type->GetPathName()); } J.WriteArrayEnd(); } J.WriteObjectEnd(); J.Close(); } FStudioTelemetry::Get().RecordEvent(TEXT("Editor.AssetView.BackendFilter"), { { TEXT("SchemaVersion"), 1 }, { TEXT("ViewCorrelationGuid"), Data.ViewCorrelationGuid }, { TEXT("FilterSessionCorrelationGuid"), Data.FilterSessionCorrelationGuid }, { TEXT("HasCustomItemSources"), Data.bHasCustomItemSources }, { TEXT("RefreshSourceItemsDurationSeconds"), Data.RefreshSourceItemsDurationSeconds }, { TEXT("NumBackendItems"), Data.NumBackendItems }, { TEXT("DataFilter"), FJsonFragment(MoveTemp(DataFilterText)) }, }); })
1023 Вызывает Router.OnTelemetry<FFrontendFilterTelemetry>([this](const FFrontendFilterTelemetry& Data) { FString FilterText = LexToString(FJsonNull{}); if (Data.FrontendFilters.IsValid() && Data.FrontendFilters->Num()) { Private::FAnalyticsJsonWriter J(&FilterText); J.WriteArrayStart(); for (const TSharedPtr<IFilter<FAssetFilterType>>& Filter : *Data.FrontendFilters.Get()) { J.WriteValue(Filter->GetName()); } J.WriteArrayEnd(); J.Close(); } FStudioTelemetry::Get().RecordEvent(TEXT("Editor.AssetView.FrontendFilter"), { { TEXT("SchemaVersion"), 1 }, { TEXT("ViewCorrelationGuid"), Data.ViewCorrelationGuid }, { TEXT("FilterSessionCorrelationGuid"), Data.FilterSessionCorrelationGuid }, { TEXT("TotalItemsToFilter"), Data.TotalItemsToFilter }, { TEXT("PriorityItemsToFilter"), Data.PriorityItemsToFilter }, { TEXT("TotalResults"), Data.TotalResults }, { TEXT("AmortizeDurationSeconds"), Data.AmortizeDuration }, { TEXT("WorkDurationSeconds"), Data.WorkDuration }, { TEXT("ResultLatency"), AnalyticsOptionalToStringOrNull(Data.ResultLatency) }, { TEXT("TimeUntilInteractionSeconds"), AnalyticsOptionalToStringOrNull(Data.TimeUntilInteraction) }, { TEXT("Completed"), Data.bCompleted }, { TEXT("FrontendFilters"), FJsonFragment(MoveTemp(FilterText)) }, }); })
1054 Вызывает RegisterCollectionWorkflowDelegates(Router)
1057 Объявляет — using namespace UE::Telemetry::AssetRegistry;
1059 Вызывает Router.OnTelemetry<FStartupTelemetry>([this](const FStartupTelemetry& Data){ FStudioTelemetry::Get().RecordEvent(TEXT("Editor.AssetRegistry.Startup"), { { TEXT("SchemaVersion"), 1 }, { TEXT("Duration"), Data.StartupDuration }, { TEXT("StartedAsyncGather"), Data.bStartedAsyncGather }, }); })
1067 Вызывает Router.OnTelemetry<FSynchronousScanTelemetry>([this](const FSynchronousScanTelemetry& Data){ if (Data.Duration < 0.5) { return; } FString DirectoriesText; { Private::FAnalyticsJsonWriter J(&DirectoriesText); J.WriteArrayStart(); for (const FString& Directory : MakeArrayView(Data.Directories).Left(100)) { J.WriteValue(Directory); } J.WriteArrayEnd(); J.Close(); } FString FilesText; { Private::FAnalyticsJsonWriter J(&FilesText); J.WriteArrayStart(); for (const FString& File : MakeArrayView(Data.Files).Left(100)) { J.WriteValue(File); } J.WriteArrayEnd(); J.Close(); } FStudioTelemetry::Get().RecordEvent(TEXT("Editor.AssetRegistry.SynchronousScan"), { { TEXT("SchemaVersion"), 1 }, { TEXT("Directories"), FJsonFragment(MoveTemp(DirectoriesText)) }, { TEXT("Files"), FJsonFragment(MoveTemp(FilesText)) }, { TEXT("Flags"), LexToString(Data.Flags) }, { TEXT("NumFoundAssets"), Data.NumFoundAssets }, { TEXT("DurationSeconds"), Data.Duration }, { TEXT("InitialSearchStarted"), Data.bInitialSearchStarted }, { TEXT("InitialSearchCompleted"), Data.bInitialSearchCompleted }, { TEXT("AdditionalMountSearchInProgress"), Data.bAdditionalMountSearchInProgress }, }); })
1107 Вызывает Router.OnTelemetry<FGatherTelemetry>([this](const FGatherTelemetry& Data){ const TCHAR* EventName = Data.bIsInitialScan ? TEXT("Editor.AssetRegistry.InitialScan") : TEXT("Editor.AssetRegistry.AdditionalScan"); FStudioTelemetry::Get().RecordEvent(EventName, { { TEXT("SchemaVersion"), 1 }, { TEXT("TotalDurationSeconds"), Data.TotalSearchDurationSeconds }, { TEXT("TotalWorkSeconds"), Data.TotalWorkTimeSeconds }, { TEXT("DiscoverySeconds"), Data.DiscoveryTimeSeconds }, { TEXT("GatherSeconds"), Data.GatherTimeSeconds }, { TEXT("StoreSeconds"), Data.StoreTimeSeconds }, { TEXT("NumCachedDirectories"), Data.NumCachedDirectories }, { TEXT("NumUncachedDirectories"), Data.NumUncachedDirectories }, { TEXT("NumCachedAssetFiles"), Data.NumCachedAssetFiles }, { TEXT("NumUncachedAssetFiles"), Data.NumUncachedAssetFiles }, }); })
1123 Вызывает Router.OnTelemetry<FDirectoryWatcherUpdateTelemetry>([this](const FDirectoryWatcherUpdateTelemetry& Data){ if (Data.DurationSeconds < 0.5) { return; } FStudioTelemetry::Get().RecordEvent(TEXT("Editor.AssetRegistry.DirectoryWatcherUpdate"), { { TEXT("SchemaVersion"), 1 }, { TEXT("NumChanges"), Data.Changes.Num() }, { TEXT("DurationSeconds"), Data.DurationSeconds }, { TEXT("InitialSearchStarted"), Data.bInitialSearchStarted }, { TEXT("InitialSearchCompleted"), Data.bInitialSearchCompleted }, }); })
1137 Вызывает Router.OnTelemetry<FFileJournalErrorTelemetry>([this](const FFileJournalErrorTelemetry& Data){ FStudioTelemetry::Get().RecordEvent(TEXT("Editor.AssetRegistry.FileJournalError"), { { TEXT("SchemaVersion"), 1 }, { TEXT("Directory"), Data.Directory }, { TEXT("ErrorString"), Data.ErrorString }, }); })
1145 Вызывает Router.OnTelemetry<FFileJournalWrappedTelemetry>([this](const FFileJournalWrappedTelemetry& Data) { FStudioTelemetry::Get().RecordEvent(TEXT("Editor.AssetRegistry.FileJournalWrapped"), { { TEXT("SchemaVersion"), 1 }, { TEXT("VolumeName"), Data.VolumeName}, { TEXT("JournalMaximumSize"), Data.JournalMaximumSize}, }); })
1157 Объявляет — using namespace UE::Telemetry;
1158 Объявляет — using namespace UE::Telemetry::DataValidation;
1160 Вызывает Router.OnTelemetry<FValidateAssets>([this](const FValidateAssets& Data){ FString ValidatorStats; { ::Private::FAnalyticsJsonWriter J(&ValidatorStats); J.WriteObjectStart(); TArray<TPair<FTopLevelAssetPath, FValidatorStatistics>> Stats; Algo::Copy(Data.ValidatorStatistics, Stats); Algo::SortBy(Stats, [](const TPair<FTopLevelAssetPath, FValidatorStatistics>& Pair) { return Pair.Value.AssetsValidated + Pair.Value.AssetsAddedForValidation; }, TGreater<int32>{}); for (const TPair<FTopLevelAssetPath, FValidatorStatistics>& Pair : MakeArrayView(Stats).Left(10)) { J.WriteObjectStart(WriteToString<256>(Pair.Key).ToView()); J.WriteValue(TEXT("NumAssetsValidated"), Pair.Value.AssetsValidated); J.WriteValue(TEXT("NumAssetsAddedForValidation"), Pair.Value.AssetsAddedForValidation); J.WriteObjectEnd(); } J.WriteObjectEnd(); J.Close(); } FStudioTelemetry::Get().RecordEvent(TEXT("Editor.DataValidation.ValidateAssets"), { { TEXT("SchemaVersion"), 1 }, { TEXT("Duration"), Data.Duration }, { TEXT("Mode"), LexToString(Data.Mode) }, { TEXT("Result"), LexToString(Data.Result) }, { TEXT("SkipExcludedDirectories"), Data.bSkipExcludedDirectories }, { TEXT("ValidationUsecase"), LexToString(Data.ValidationUsecase) }, { TEXT("LoadAssetsForValidation"), Data.bLoadAssetsForValidation }, { TEXT("UnloadAssetsLoadedForValidation"), Data.bUnloadAssetsLoadedForValidation }, { TEXT("LoadExternalObjectsForValidation"), Data.bLoadExternalObjectsForValidation }, { TEXT("CaptureAssetLoadLogs"), Data.bCaptureAssetLoadLogs }, { TEXT("CaptureLogsDuringValidation"), Data.bCaptureLogsDuringValidation }, { TEXT("CaptureWarningsDuringValidationAsErrors"), Data.bCaptureWarningsDuringValidationAsErrors }, { TEXT("MaxAssetsToValidate"), Data.MaxAssetsToValidate }, { TEXT("ValidateReferencersOfDeletedAssets"), Data.bValidateReferencersOfDeletedAssets }, { TEXT("NumRequested"), Data.NumRequested }, { TEXT("NumExternalObjects"), Data.NumExternalObjects }, { TEXT("NumChecked"), Data.NumChecked }, { TEXT("NumValid"), Data.NumValid }, { TEXT("NumInvalid"), Data.NumInvalid }, { TEXT("NumSkipped"), Data.NumSkipped }, { TEXT("NumWarnings"), Data.NumWarnings }, { TEXT("NumUnableToValidate"), Data.NumUnableToValidate }, { TEXT("AssetLimitReached"), Data.bAssetLimitReached }, { TEXT("ValidatorStatistics"), FJsonFragment(MoveTemp(ValidatorStats)) }, }); })
1211 Вызывает UE::Virtualization::GetAnalyticsRecordEvent().AddLambda([](const FString& EventName, const TArray<FAnalyticsEventAttribute>& Attributes, UE::Virtualization::EAnalyticsFlags Flags) { FStudioTelemetry::Get().RecordEvent(EventName, Attributes); if (EnumHasAllFlags(Flags, UE::Virtualization::EAnalyticsFlags::Flush)) { FStudioTelemetry::Get().FlushEvents(); } })
```

<a id="sym-241635"></a>

## FEditorTelemetry::StartSession::__anon685eb6a10802

Plugins/Experimental/EditorTelemetry/Source/Private/EditorTelemetry.cpp, строка 582 · function

```
FEditorTelemetry::StartSession::__anon685eb6a10802(double)
```

Лямбда AST · строки 582–594

```
581 Захват лямбды — [this]
583 Объявляет — TArray<FAnalyticsEventAttribute> Attributes;
584 Вызывает Attributes.Emplace(TEXT("PluginCount"), TotalPluginCount)
585 Вызывает EditorBootSpan->AddAttributes(Attributes)
587 Вызывает FStudioTelemetry::Get().EndSpan(EditorBootSpan)
590 Вызывает FEditorTelemetry::RecordEvent_Loading(TEXT("Editor.Boot"), EditorBootSpan->GetDuration(), EditorBootSpan->GetAttributes())
591 Вызывает FEditorTelemetry::RecordEvent_CoreSystems(TEXT("Editor.Boot"), EditorBootSpan->GetAttributes())
593 Записывает в EditorInitilizeSpan значение FStudioTelemetry::Get().StartSpan(EditorInitilizeSpanName, EditorSpan)
```

<a id="sym-241636"></a>

## FEditorTelemetry::StartSession::__anon685eb6a10902

Plugins/Experimental/EditorTelemetry/Source/Private/EditorTelemetry.cpp, строка 597 · function

```
FEditorTelemetry::StartSession::__anon685eb6a10902(double TimeToInitializeEditor)
```

Лямбда AST · строки 597–646

```
596 Захват лямбды — [this]
598 Записывает в TimeToBootEditor значение TimeToInitializeEditor
601 Объявляет — TArray<FAnalyticsEventAttribute> Attributes;
602 Вызывает Attributes.Emplace(TEXT("MapName"), EditorMapName)
603 Вызывает Attributes.Emplace(TEXT("PluginCount"), TotalPluginCount)
604 Вызывает EditorInitilizeSpan->AddAttributes(Attributes)
607 Вызывает FStudioTelemetry::Get().EndSpan(EditorInitilizeSpan)
609 Вызывает FEditorTelemetry::RecordEvent_Loading(TEXT("Editor.Initialize"), EditorInitilizeSpan->GetDuration(), EditorInitilizeSpan->GetAttributes())
610 Вызывает FEditorTelemetry::RecordEvent_CoreSystems(TEXT("Editor.Initialize"), EditorInitilizeSpan->GetAttributes())
611 Вызывает FEditorTelemetry::RecordEvent_Loading(TEXT("TimeToEdit"), TimeToInitializeEditor, EditorInitilizeSpan->GetAttributes())
613 Записывает в EditorInteractSpan значение FStudioTelemetry::Get().StartSpan(EditorInteractSpanName, EditorSpan)
617 Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OnAssetEditorRequestedOpen().AddLambda([this](UObject* Asset) { AssetOpenStartTime = FPlatformTime::Seconds(); FStudioTelemetry::Get().StartSpan(OpenAssetEditorSpan); })
623 Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OnAssetOpenedInEditor().AddLambda([this](UObject* Asset, IAssetEditorInstance*) { TArray<FAnalyticsEventAttribute> Attributes; Attributes.Emplace(TEXT("MapName"), EditorMapName); if (Asset != nullptr) { Attributes.Emplace(TEXT("AssetPath"), Asset->GetFullName()); Attributes.Emplace(TEXT("AssetClass"), Asset->GetClass()->GetName()); } FStudioTelemetry::Get().EndSpan(OpenAssetEditorSpan, Attributes); })
638 Объявляет — FTimerDelegate HeartbeatDelegate;
639 Вызывает HeartbeatDelegate.BindRaw(this, &FEditorTelemetry::HeartbeatCallback)
640 Вызывает GEditor->GetTimerManager()->SetTimer(TelemetryHeartbeatTimerHandle, HeartbeatDelegate, HeartbeatIntervalSeconds, true)
643 Объявляет — FTimerDelegate HitchSamplerDelegate;
644 Вызывает HitchSamplerDelegate.BindRaw(this, &FEditorTelemetry::HitchSamplerCallback)
645 Вызывает GEditor->GetTimerManager()->SetTimer(TelemetryHitchSamplerTimerHandle, HitchSamplerDelegate, HitchSamplerIntervalSeconds, true)
```

<a id="sym-241637"></a>

## FEditorTelemetry::StartSession::__anon685eb6a10902::__anon685eb6a10a02

Plugins/Experimental/EditorTelemetry/Source/Private/EditorTelemetry.cpp, строка 618 · function

```
FEditorTelemetry::StartSession::__anon685eb6a10902::__anon685eb6a10a02(UObject* Asset)
```

Лямбда AST · строки 618–621

```
617 Захват лямбды — [this]
619 Записывает в AssetOpenStartTime значение FPlatformTime::Seconds()
620 Вызывает FStudioTelemetry::Get().StartSpan(OpenAssetEditorSpan)
```

<a id="sym-241638"></a>

## FEditorTelemetry::StartSession::__anon685eb6a10902::__anon685eb6a10b02

Plugins/Experimental/EditorTelemetry/Source/Private/EditorTelemetry.cpp, строка 624 · function

```
FEditorTelemetry::StartSession::__anon685eb6a10902::__anon685eb6a10b02(UObject* Asset, IAssetEditorInstance*)
```

Лямбда AST · строки 624–635

```
623 Захват лямбды — [this]
625 Объявляет — TArray<FAnalyticsEventAttribute> Attributes;
626 Вызывает Attributes.Emplace(TEXT("MapName"), EditorMapName)
628 Если (Asset != nullptr)
630   Вызывает Attributes.Emplace(TEXT("AssetPath"), Asset->GetFullName())
631   Вызывает Attributes.Emplace(TEXT("AssetClass"), Asset->GetClass()->GetName())
634 Вызывает FStudioTelemetry::Get().EndSpan(OpenAssetEditorSpan, Attributes)
```

<a id="sym-241639"></a>

## FEditorTelemetry::StartSession::__anon685eb6a10c02

Plugins/Experimental/EditorTelemetry/Source/Private/EditorTelemetry.cpp, строка 650 · function

```
FEditorTelemetry::StartSession::__anon685eb6a10c02(bool)
```

Лямбда AST · строки 650–667

```
649 Захват лямбды — [this]
653 Вызывает FStudioTelemetry::Get().EndSpan(EditorSpan)
654 Операция — EditorSessionCount++
657 Записывает в PIESpan значение FStudioTelemetry::Get().StartSpan(PIESpanName)
660 Записывает в PIEStartupSpan значение FStudioTelemetry::Get().StartSpan(PIESessionCount == 0 ? PIEStartupSpanName : FName(*FString::Printf(TEXT("%s.Iterate"), *PIEStartupSpanName.ToString())), PIESpan)
662 Объявляет — TArray<FAnalyticsEventAttribute> Attributes;
663 Вызывает Attributes.Emplace(TEXT("MapName"), EditorMapName)
665 Вызывает PIESpan->AddAttributes(Attributes)
666 Вызывает PIEStartupSpan->AddAttributes(Attributes)
```

<a id="sym-241640"></a>

## FEditorTelemetry::StartSession::__anon685eb6a10d02

Plugins/Experimental/EditorTelemetry/Source/Private/EditorTelemetry.cpp, строка 670 · function

```
FEditorTelemetry::StartSession::__anon685eb6a10d02(bool)
```

Лямбда AST · строки 670–673

```
669 Захват лямбды — [this]
671 Записывает в PIEPreBeginSpan значение FStudioTelemetry::Get().StartSpan(PIESessionCount == 0 ? PIEPreBeginSpanName : FName(*FString::Printf(TEXT("%s.Iterate"), *PIEPreBeginSpanName.ToString())), PIESpan)
672 Вызывает PIEPreBeginSpan->AddAttributes(PIESpan->GetAttributes())
```

<a id="sym-241641"></a>

## FEditorTelemetry::StartSession::__anon685eb6a10e02

Plugins/Experimental/EditorTelemetry/Source/Private/EditorTelemetry.cpp, строка 676 · function

```
FEditorTelemetry::StartSession::__anon685eb6a10e02(bool)
```

Лямбда AST · строки 676–678

```
675 Захват лямбды — [this]
677 Вызывает FStudioTelemetry::Get().EndSpan(PIEPreBeginSpan)
```

<a id="sym-241642"></a>

## FEditorTelemetry::StartSession::__anon685eb6a10f02

Plugins/Experimental/EditorTelemetry/Source/Private/EditorTelemetry.cpp, строка 681 · function

```
FEditorTelemetry::StartSession::__anon685eb6a10f02(UGameInstance* GameInstance)
```

Лямбда AST · строки 681–684

```
680 Захват лямбды — [this]
683 Записывает в PIELoadMapSpan значение FStudioTelemetry::Get().StartSpan(PIELoadMapSpanName, PIEStartupSpan)
```

<a id="sym-241643"></a>

## FEditorTelemetry::StartSession::__anon685eb6a11002

Plugins/Experimental/EditorTelemetry/Source/Private/EditorTelemetry.cpp, строка 687 · function

```
FEditorTelemetry::StartSession::__anon685eb6a11002(UGameInstance* GameInstance)
```

Лямбда AST · строки 687–701

```
686 Захват лямбды — [this]
689 Записывает в PIEMapName значение FPaths::GetBaseFilename(GameInstance->PIEMapName)
691 Объявляет — TArray<FAnalyticsEventAttribute> Attributes;
692 Вызывает Attributes.Emplace(TEXT("MapName"), EditorMapName)
693 Вызывает Attributes.Emplace(TEXT("PIE_MapName"), PIEMapName)
695 Вызывает PIELoadMapSpan->AddAttributes(Attributes)
697 Вызывает FStudioTelemetry::Get().EndSpan(PIELoadMapSpan)
699 Вызывает FEditorTelemetry::RecordEvent_Loading(TEXT("PIE.LoadMap"), PIELoadMapSpan->GetDuration(), PIELoadMapSpan->GetAttributes())
700 Вызывает FEditorTelemetry::RecordEvent_CoreSystems(TEXT("PIE.LoadMap"), PIELoadMapSpan->GetAttributes())
```

<a id="sym-241644"></a>

## FEditorTelemetry::StartSession::__anon685eb6a11102

Plugins/Experimental/EditorTelemetry/Source/Private/EditorTelemetry.cpp, строка 704 · function

```
FEditorTelemetry::StartSession::__anon685eb6a11102(UGameInstance* GameInstance)
```

Лямбда AST · строки 704–739

```
703 Захват лямбды — [this]
705 Если (PIESpan.IsValid())
707   Если (PIEStartupSpan.IsValid())
712     Объявляет — TArray<FAnalyticsEventAttribute> Attributes;
713     Вызывает Attributes.Emplace(TEXT("PIE_TransitionCount"), PIESessionCount)
715     Вызывает PIESpan->AddAttributes(Attributes)
716     Вызывает PIEStartupSpan->AddAttributes(Attributes)
718     Вызывает FStudioTelemetry::Get().EndSpan(PIEStartupSpan)
721     Вызывает FEditorTelemetry::RecordEvent_Loading(TEXT("PIE.Startup"), PIEStartupSpan->GetDuration(), PIEStartupSpan->GetAttributes())
722     Вызывает FEditorTelemetry::RecordEvent_CoreSystems(TEXT("PIE.Startup"), PIEStartupSpan->GetAttributes())
725     Если (PIESessionCount == 0)
727       Объявляет — const double TimeInEditor = EditorLoadMapSpan.IsValid() ? EditorLoadMapSpan->GetDuration() : 0.0;
728       Объявляет — const double TimeToStartPIE = PIEStartupSpan->GetDuration();
729       Объявляет — const double TimeToBootToPIE = TimeToBootEditor + TimeInEditor + TimeToStartPIE;
732       Вызывает FEditorTelemetry::RecordEvent_Loading(TEXT("TimeToPIE"), TimeToBootToPIE, PIEStartupSpan->GetAttributes())
736   Записывает в PIEInteractSpan значение FStudioTelemetry::Get().StartSpan(PIESessionCount == 0 ? PIEInteractSpanName : FName(*FString::Printf(TEXT("%s.Iterate"), *PIEInteractSpanName.ToString())), PIESpan)
737   Вызывает PIEInteractSpan->AddAttributes(PIESpan->GetAttributes())
```

<a id="sym-241645"></a>

## FEditorTelemetry::StartSession::__anon685eb6a11202

Plugins/Experimental/EditorTelemetry/Source/Private/EditorTelemetry.cpp, строка 742 · function

```
FEditorTelemetry::StartSession::__anon685eb6a11202(bool)
```

Лямбда AST · строки 742–750

```
741 Захват лямбды — [this]
743 Если (PIESpan.IsValid())
746   Вызывает FStudioTelemetry::Get().EndSpan(PIEInteractSpan)
747   Записывает в PIEShutdownSpan значение FStudioTelemetry::Get().StartSpan(PIESessionCount == 0 ? PIEShutdownSpanName : FName(*FString::Printf(TEXT("%s.Iterate"), *PIEShutdownSpanName.ToString())), PIESpan)
748   Вызывает PIEShutdownSpan->AddAttributes(PIESpan->GetAttributes())
```

<a id="sym-241646"></a>

## FEditorTelemetry::StartSession::__anon685eb6a11302

Plugins/Experimental/EditorTelemetry/Source/Private/EditorTelemetry.cpp, строка 753 · function

```
FEditorTelemetry::StartSession::__anon685eb6a11302(bool)
```

Лямбда AST · строки 753–772

```
752 Захват лямбды — [this]
754 Если (PIESpan.IsValid())
757   Вызывает FStudioTelemetry::Get().EndSpan(PIEShutdownSpan)
758   Вызывает FEditorTelemetry::RecordEvent_Loading(TEXT("PIE.Shutdown"), PIEShutdownSpan->GetDuration(), PIEShutdownSpan->GetAttributes())
759   Вызывает FEditorTelemetry::RecordEvent_CoreSystems(TEXT("PIE.Shutdown"), PIEShutdownSpan->GetAttributes())
761   Вызывает FStudioTelemetry::Get().EndSpan(PIESpan)
764 Операция — PIESessionCount++
766 Объявляет — TArray<FAnalyticsEventAttribute> Attributes;
767 Вызывает Attributes.Emplace(TEXT("MapName"), EditorMapName)
770 Записывает в EditorSpan значение FStudioTelemetry::Get().StartSpan(EditorSpanName, Attributes)
771 Записывает в EditorInteractSpan значение FStudioTelemetry::Get().StartSpan(FName(*FString::Printf(TEXT("%s%d"), *EditorInteractSpanName.ToString(), EditorSessionCount)), EditorSpan)
```

<a id="sym-241647"></a>

## FEditorTelemetry::StartSession::__anon685eb6a11402

Plugins/Experimental/EditorTelemetry/Source/Private/EditorTelemetry.cpp, строка 775 · function

```
FEditorTelemetry::StartSession::__anon685eb6a11402(const FString& MapName, FCanLoadMap& OutCanLoadMap)
```

Лямбда AST · строки 775–781

```
774 Захват лямбды — [this]
776 Если (MapName.Len() > 0)
779   Записывает в EditorLoadMapSpan значение FStudioTelemetry::Get().StartSpan(EditorLoadMapSpanName, EditorSpan)
```

<a id="sym-241648"></a>

## FEditorTelemetry::StartSession::__anon685eb6a11502

Plugins/Experimental/EditorTelemetry/Source/Private/EditorTelemetry.cpp, строка 784 · function

```
FEditorTelemetry::StartSession::__anon685eb6a11502(const FString& MapName, bool Unused)
```

Лямбда AST · строки 784–803

```
783 Захват лямбды — [this]
785 Если (EditorLoadMapSpan.IsValid())
788   Записывает в EditorMapName значение FPaths::GetBaseFilename(MapName)
790   Объявляет — TArray<FAnalyticsEventAttribute> Attributes;
791   Вызывает Attributes.Emplace(TEXT("MapName"), EditorMapName)
793   Вызывает EditorSpan->AddAttributes(Attributes)
794   Вызывает EditorLoadMapSpan->AddAttributes(Attributes)
796   Вызывает FStudioTelemetry::Get().EndSpan(EditorLoadMapSpan)
798   Вызывает FEditorTelemetry::RecordEvent_Loading(TEXT("Editor.LoadMap"), EditorLoadMapSpan->GetDuration(), EditorLoadMapSpan->GetAttributes())
799   Вызывает FEditorTelemetry::RecordEvent_CoreSystems(TEXT("Editor.LoadMap"), EditorLoadMapSpan->GetAttributes())
801   Вызывает EditorLoadMapSpan.Reset()
```

<a id="sym-241649"></a>

## FEditorTelemetry::StartSession::__anon685eb6a11602

Plugins/Experimental/EditorTelemetry/Source/Private/EditorTelemetry.cpp, строка 808 · function

```
FEditorTelemetry::StartSession::__anon685eb6a11602(FName ModuleName, EModuleChangeReason ChangeReason)
```

Лямбда AST · строки 808–859

```
807 Захват лямбды — [this]
809 Выбор ветви — switch (ChangeReason)
811   Ветка default
813     Выходит из ближайшего цикла или switch — break;
816   Ветка EModuleChangeReason::ModuleLoaded
818     Операция — TotalPluginCount++
821     Если (ModuleName == TEXT("AssetRegistry"))
823       Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
825       Вызывает AssetRegistryModule.Get().OnScanStarted().AddLambda([this]() { if (AssetRegistryScanCount == 0) { // Start the Asset Registry Scan span AssetRegistryScanSpan = FStudioTelemetry::Get().StartSpan(AssetRegistryScanSpanName, EditorSpan); } AssetRegistryScanCount++; })
836       Вызывает AssetRegistryModule.Get().OnScanEnded().AddLambda([this]() { AssetRegistryScanCount--; if (AssetRegistryScanCount == 0) { // End the Asset Registry Scan span TArray<FAnalyticsEventAttribute> Attributes; Attributes.Emplace(TEXT("MapName"), EditorMapName); FStudioTelemetry::Get().EndSpan(AssetRegistryScanSpan, Attributes); } })
850     Выходит из ближайшего цикла или switch — break;
853   Ветка EModuleChangeReason::ModuleUnloaded
855     Операция — TotalPluginCount--
856     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-241650"></a>

## FEditorTelemetry::StartSession::__anon685eb6a11602::__anon685eb6a11702

Plugins/Experimental/EditorTelemetry/Source/Private/EditorTelemetry.cpp, строка 826 · function

```
FEditorTelemetry::StartSession::__anon685eb6a11602::__anon685eb6a11702()
```

Лямбда AST · строки 826–834

```
825 Захват лямбды — [this]
827 Если (AssetRegistryScanCount == 0)
830   Записывает в AssetRegistryScanSpan значение FStudioTelemetry::Get().StartSpan(AssetRegistryScanSpanName, EditorSpan)
833 Операция — AssetRegistryScanCount++
```

<a id="sym-241651"></a>

## FEditorTelemetry::StartSession::__anon685eb6a11602::__anon685eb6a11802

Plugins/Experimental/EditorTelemetry/Source/Private/EditorTelemetry.cpp, строка 837 · function

```
FEditorTelemetry::StartSession::__anon685eb6a11602::__anon685eb6a11802()
```

Лямбда AST · строки 837–847

```
836 Захват лямбды — [this]
838 Операция — AssetRegistryScanCount--
840 Если (AssetRegistryScanCount == 0)
843   Объявляет — TArray<FAnalyticsEventAttribute> Attributes;
844   Вызывает Attributes.Emplace(TEXT("MapName"), EditorMapName)
845   Вызывает FStudioTelemetry::Get().EndSpan(AssetRegistryScanSpan, Attributes)
```

<a id="sym-241652"></a>

## FEditorTelemetry::StartSession::__anon685eb6a11902

Plugins/Experimental/EditorTelemetry/Source/Private/EditorTelemetry.cpp, строка 868 · function

```
FEditorTelemetry::StartSession::__anon685eb6a11902(FGuid TaskGuid, const FText& TaskName)
```

Лямбда AST · строки 868–889

```
867 Захват лямбды — [this]
870 Объявляет — FScopeLock ScopeLock(&TaskSpanCriticalSection);
872 Объявляет — TSharedPtr<IAnalyticsSpan>* SpanPtr = TaskSpans.Find(TaskGuid);
875 Если (SpanPtr == nullptr)
877   Объявляет — TArray<FAnalyticsEventAttribute> Attributes;
878   Вызывает Attributes.Emplace(TEXT("MapName"), EditorMapName)
879   Вызывает Attributes.Emplace(TEXT("TaskName"), TaskName.ToString())
882   Объявляет — TSharedPtr<IAnalyticsSpan> SlowTaskSpan = FStudioTelemetry::Get().StartSpan(TEXT("SlowTask"), Attributes);
885   Вызывает TaskSpans.Add(TaskGuid, SlowTaskSpan)
888 Вызывает TRACE_BEGIN_REGION(*TaskName.ToString())
```

<a id="sym-241653"></a>

## FEditorTelemetry::StartSession::__anon685eb6a11a02

Plugins/Experimental/EditorTelemetry/Source/Private/EditorTelemetry.cpp, строка 893 · function

```
FEditorTelemetry::StartSession::__anon685eb6a11a02(FGuid TaskGuid, const FText& TaskName)
```

Лямбда AST · строки 893–911

```
892 Захват лямбды — [this]
894 Вызывает TRACE_END_REGION(*TaskName.ToString())
897 Объявляет — FScopeLock ScopeLock(&TaskSpanCriticalSection);
900 Объявляет — TSharedPtr<IAnalyticsSpan>* SpanPtr = TaskSpans.Find(TaskGuid);
902 Если (SpanPtr != nullptr)
904   Объявляет — TSharedPtr<IAnalyticsSpan> SlowTaskSpan = *SpanPtr;
906   Вызывает FStudioTelemetry::Get().EndSpan(SlowTaskSpan)
909   Вызывает TaskSpans.Remove(TaskGuid)
```

<a id="sym-241654"></a>

## FEditorTelemetry::StartSession::__anon685eb6a11b02

Plugins/Experimental/EditorTelemetry/Source/Private/EditorTelemetry.cpp, строка 918 · function

```
FEditorTelemetry::StartSession::__anon685eb6a11b02(UE::Cook::ICookInfo& CookInfo)
```

Лямбда AST · строки 918–930

```
917 Захват лямбды — [this]
919 Если (CookInfo.GetCookType() != UE::Cook::ECookType::ByTheBook)
921   Завершает вызов без значения
923 Объявляет — TArray<FAnalyticsEventAttribute> Attributes;
924 Вызывает Attributes.Emplace(TEXT("MapName"), EditorMapName)
926 Вызывает FEditorTelemetry::RecordEvent_Cooking(TEXT("Cook.End"), Attributes)
927 Вызывает FEditorTelemetry::RecordEvent_CoreSystems(TEXT("Cook.End"), Attributes)
928 Вызывает FEditorTelemetry::RecordEvent_DDCVerification(TEXT("Cook.End"), Attributes)
929 Вызывает FEditorTelemetry::RecordEvent_ShaderStats(TEXT("Cook.End"), CookingSpan->GetAttributes())
```

<a id="sym-241655"></a>

## FEditorTelemetry::StartSession::__anon685eb6a11c02

Plugins/Experimental/EditorTelemetry/Source/Private/EditorTelemetry.cpp, строка 934 · function

```
FEditorTelemetry::StartSession::__anon685eb6a11c02(UE::Cook::ICookInfo& CookInfo)
```

Лямбда AST · строки 934–949

```
933 Захват лямбды — [this]
935 Если (CookInfo.GetCookType() != UE::Cook::ECookType::ByTheBook)
937   Завершает вызов без значения
940 Записывает в CookingSpan значение FStudioTelemetry::Get().StartSpan(TEXT("Cooking"))
942 Объявляет — TArray<FAnalyticsEventAttribute> Attributes;
943 Вызывает Attributes.Emplace(TEXT("MapName"), EditorMapName)
945 Вызывает CookingSpan->AddAttributes(Attributes)
947 Объявляет — const double TimeToCook = FPlatformTime::Seconds() - SessionStartTime;
948 Вызывает FEditorTelemetry::RecordEvent_Loading(TEXT("Cook.Start"), TimeToCook, CookingSpan->GetAttributes())
```

<a id="sym-241656"></a>

## FEditorTelemetry::StartSession::__anon685eb6a11d02

Plugins/Experimental/EditorTelemetry/Source/Private/EditorTelemetry.cpp, строка 952 · function

```
FEditorTelemetry::StartSession::__anon685eb6a11d02(UE::Cook::ICookInfo& CookInfo)
```

Лямбда AST · строки 952–978

```
951 Захват лямбды — [this]
953 Если (CookInfo.GetCookType() != UE::Cook::ECookType::ByTheBook)
955   Завершает вызов без значения
958 Объявляет — uint32 MultiprocessId = 0;
959 Вызывает FParse::Value(FCommandLine::Get(), TEXT("-MultiprocessId="), MultiprocessId)
960 Объявляет — const bool bIsCookWorker = MultiprocessId != 0;
962 Если (bIsCookWorker)
965   Вызывает FEditorTelemetry::RecordEvent_DDCVerification(TEXT("Cook.End"), CookingSpan->GetAttributes())
967 Иначе
970   Вызывает FEditorTelemetry::RecordEvent_Cooking(TEXT("Cook.End"), CookingSpan->GetAttributes())
971   Вызывает FEditorTelemetry::RecordEvent_CoreSystems(TEXT("Cook.End"), CookingSpan->GetAttributes())
972   Вызывает FEditorTelemetry::RecordEvent_DDCVerification(TEXT("Cook.End"), CookingSpan->GetAttributes())
973   Вызывает FEditorTelemetry::RecordEvent_ShaderStats(TEXT("Cook.End"), CookingSpan->GetAttributes())
976   Вызывает FStudioTelemetry::Get().EndSpan(CookingSpan)
```

<a id="sym-241657"></a>

## FEditorTelemetry::StartSession::__anon685eb6a11e02

Plugins/Experimental/EditorTelemetry/Source/Private/EditorTelemetry.cpp, строка 987 · function

```
FEditorTelemetry::StartSession::__anon685eb6a11e02(const FBackendFilterTelemetry& Data)
```

Лямбда AST · строки 987–1021

```
986 Захват лямбды — [this]
988 Объявляет — FString DataFilterText = LexToString(FJsonNull{});
989 Если (Data.DataFilter)
991   Объявляет — Private::FAnalyticsJsonWriter J(&DataFilterText);
992   Вызывает J.WriteObjectStart()
993   Вызывает J.WriteValue("RecursivePaths", Data.DataFilter->bRecursivePaths)
994   Вызывает J.WriteValue("ItemTypeFilter", UEnum::GetValueOrBitfieldAsString(Data.DataFilter->ItemTypeFilter))
995   Вызывает J.WriteValue("ItemCategoryFilter", UEnum::GetValueOrBitfieldAsString(Data.DataFilter->ItemCategoryFilter))
996   Вызывает J.WriteValue("ItemAttributeFilter", UEnum::GetValueOrBitfieldAsString(Data.DataFilter->ItemAttributeFilter))
997   Объявляет — TArray<const UScriptStruct*> FilterTypes = Data.DataFilter->ExtraFilters.GetFilterTypes();
998   Если (FilterTypes.Num() > 0)
1000     Вызывает J.WriteArrayStart("FilterTypes")
1001     Перебор — for (const UScriptStruct* Type : FilterTypes)
1003       Вызывает J.WriteValue(Type->GetPathName())
1005     Вызывает J.WriteArrayEnd()
1007   Вызывает J.WriteObjectEnd()
1008   Вызывает J.Close()
1011 Вызывает FStudioTelemetry::Get().RecordEvent(TEXT("Editor.AssetView.BackendFilter"), { { TEXT("SchemaVersion"), 1 }, { TEXT("ViewCorrelationGuid"), Data.ViewCorrelationGuid }, { TEXT("FilterSessionCorrelationGuid"), Data.FilterSessionCorrelationGuid }, { TEXT("HasCustomItemSources"), Data.bHasCustomItemSources }, { TEXT("RefreshSourceItemsDurationSeconds"), Data.RefreshSourceItemsDurationSeconds }, { TEXT("NumBackendItems"), Data.NumBackendItems }, { TEXT("DataFilter"), FJsonFragment(MoveTemp(DataFilterText)) }, })
```

<a id="sym-241658"></a>

## FEditorTelemetry::StartSession::__anon685eb6a11f02

Plugins/Experimental/EditorTelemetry/Source/Private/EditorTelemetry.cpp, строка 1024 · function

```
FEditorTelemetry::StartSession::__anon685eb6a11f02(const FFrontendFilterTelemetry& Data)
```

Лямбда AST · строки 1024–1052

```
1023 Захват лямбды — [this]
1025 Объявляет — FString FilterText = LexToString(FJsonNull{});
1026 Если (Data.FrontendFilters.IsValid() && Data.FrontendFilters->Num())
1028   Объявляет — Private::FAnalyticsJsonWriter J(&FilterText);
1029   Вызывает J.WriteArrayStart()
1030   Перебор — for (const TSharedPtr<IFilter<FAssetFilterType>>& Filter : *Data.FrontendFilters.Get())
1032     Вызывает J.WriteValue(Filter->GetName())
1034   Вызывает J.WriteArrayEnd()
1035   Вызывает J.Close()
1037 Вызывает FStudioTelemetry::Get().RecordEvent(TEXT("Editor.AssetView.FrontendFilter"), { { TEXT("SchemaVersion"), 1 }, { TEXT("ViewCorrelationGuid"), Data.ViewCorrelationGuid }, { TEXT("FilterSessionCorrelationGuid"), Data.FilterSessionCorrelationGuid }, { TEXT("TotalItemsToFilter"), Data.TotalItemsToFilter }, { TEXT("PriorityItemsToFilter"), Data.PriorityItemsToFilter }, { TEXT("TotalResults"), Data.TotalResults }, { TEXT("AmortizeDurationSeconds"), Data.AmortizeDuration }, { TEXT("WorkDurationSeconds"), Data.WorkDuration }, { TEXT("ResultLatency"), AnalyticsOptionalToStringOrNull(Data.ResultLatency) }, { TEXT("TimeUntilInteractionSeconds"), AnalyticsOptionalToStringOrNull(Data.TimeUntilInteraction) }, { TEXT("Completed"), Data.bCompleted }, { TEXT("FrontendFilters"), FJsonFragment(MoveTemp(FilterText)) }, })
```

<a id="sym-241659"></a>

## FEditorTelemetry::StartSession::__anon685eb6a12002

Plugins/Experimental/EditorTelemetry/Source/Private/EditorTelemetry.cpp, строка 1059 · function

```
FEditorTelemetry::StartSession::__anon685eb6a12002(const FStartupTelemetry& Data)
```

Лямбда AST · строки 1059–1066

```
1059 Захват лямбды — [this]
1060 Вызывает FStudioTelemetry::Get().RecordEvent(TEXT("Editor.AssetRegistry.Startup"), { { TEXT("SchemaVersion"), 1 }, { TEXT("Duration"), Data.StartupDuration }, { TEXT("StartedAsyncGather"), Data.bStartedAsyncGather }, })
```

<a id="sym-241660"></a>

## FEditorTelemetry::StartSession::__anon685eb6a12102

Plugins/Experimental/EditorTelemetry/Source/Private/EditorTelemetry.cpp, строка 1067 · function

```
FEditorTelemetry::StartSession::__anon685eb6a12102(const FSynchronousScanTelemetry& Data)
```

Лямбда AST · строки 1067–1106

```
1067 Захват лямбды — [this]
1068 Если (Data.Duration < 0.5)
1070   Завершает вызов без значения
1072 Объявляет — FString DirectoriesText;
1074 Объявляет — Private::FAnalyticsJsonWriter J(&DirectoriesText);
1075 Вызывает J.WriteArrayStart()
1076 Перебор — for (const FString& Directory : MakeArrayView(Data.Directories).Left(100))
1078   Вызывает J.WriteValue(Directory)
1080 Вызывает J.WriteArrayEnd()
1081 Вызывает J.Close()
1083 Объявляет — FString FilesText;
1085 Объявляет — Private::FAnalyticsJsonWriter J(&FilesText);
1086 Вызывает J.WriteArrayStart()
1087 Перебор — for (const FString& File : MakeArrayView(Data.Files).Left(100))
1089   Вызывает J.WriteValue(File)
1091 Вызывает J.WriteArrayEnd()
1092 Вызывает J.Close()
1094 Вызывает FStudioTelemetry::Get().RecordEvent(TEXT("Editor.AssetRegistry.SynchronousScan"), { { TEXT("SchemaVersion"), 1 }, { TEXT("Directories"), FJsonFragment(MoveTemp(DirectoriesText)) }, { TEXT("Files"), FJsonFragment(MoveTemp(FilesText)) }, { TEXT("Flags"), LexToString(Data.Flags) }, { TEXT("NumFoundAssets"), Data.NumFoundAssets }, { TEXT("DurationSeconds"), Data.Duration }, { TEXT("InitialSearchStarted"), Data.bInitialSearchStarted }, { TEXT("InitialSearchCompleted"), Data.bInitialSearchCompleted }, { TEXT("AdditionalMountSearchInProgress"), Data.bAdditionalMountSearchInProgress }, })
```

<a id="sym-241661"></a>

## FEditorTelemetry::StartSession::__anon685eb6a12202

Plugins/Experimental/EditorTelemetry/Source/Private/EditorTelemetry.cpp, строка 1107 · function

```
FEditorTelemetry::StartSession::__anon685eb6a12202(const FGatherTelemetry& Data)
```

Лямбда AST · строки 1107–1122

```
1107 Захват лямбды — [this]
1108 Объявляет — const TCHAR* EventName = Data.bIsInitialScan ? TEXT("Editor.AssetRegistry.InitialScan") : TEXT("Editor.AssetRegistry.AdditionalScan");
1109 Вызывает FStudioTelemetry::Get().RecordEvent(EventName, { { TEXT("SchemaVersion"), 1 }, { TEXT("TotalDurationSeconds"), Data.TotalSearchDurationSeconds }, { TEXT("TotalWorkSeconds"), Data.TotalWorkTimeSeconds }, { TEXT("DiscoverySeconds"), Data.DiscoveryTimeSeconds }, { TEXT("GatherSeconds"), Data.GatherTimeSeconds }, { TEXT("StoreSeconds"), Data.StoreTimeSeconds }, { TEXT("NumCachedDirectories"), Data.NumCachedDirectories }, { TEXT("NumUncachedDirectories"), Data.NumUncachedDirectories }, { TEXT("NumCachedAssetFiles"), Data.NumCachedAssetFiles }, { TEXT("NumUncachedAssetFiles"), Data.NumUncachedAssetFiles }, })
```

<a id="sym-241662"></a>

## FEditorTelemetry::StartSession::__anon685eb6a12302

Plugins/Experimental/EditorTelemetry/Source/Private/EditorTelemetry.cpp, строка 1123 · function

```
FEditorTelemetry::StartSession::__anon685eb6a12302(const FDirectoryWatcherUpdateTelemetry& Data)
```

Лямбда AST · строки 1123–1136

```
1123 Захват лямбды — [this]
1124 Если (Data.DurationSeconds < 0.5)
1126   Завершает вызов без значения
1128 Вызывает FStudioTelemetry::Get().RecordEvent(TEXT("Editor.AssetRegistry.DirectoryWatcherUpdate"), { { TEXT("SchemaVersion"), 1 }, { TEXT("NumChanges"), Data.Changes.Num() }, { TEXT("DurationSeconds"), Data.DurationSeconds }, { TEXT("InitialSearchStarted"), Data.bInitialSearchStarted }, { TEXT("InitialSearchCompleted"), Data.bInitialSearchCompleted }, })
```

<a id="sym-241663"></a>

## FEditorTelemetry::StartSession::__anon685eb6a12402

Plugins/Experimental/EditorTelemetry/Source/Private/EditorTelemetry.cpp, строка 1137 · function

```
FEditorTelemetry::StartSession::__anon685eb6a12402(const FFileJournalErrorTelemetry& Data)
```

Лямбда AST · строки 1137–1144

```
1137 Захват лямбды — [this]
1138 Вызывает FStudioTelemetry::Get().RecordEvent(TEXT("Editor.AssetRegistry.FileJournalError"), { { TEXT("SchemaVersion"), 1 }, { TEXT("Directory"), Data.Directory }, { TEXT("ErrorString"), Data.ErrorString }, })
```

<a id="sym-241664"></a>

## FEditorTelemetry::StartSession::__anon685eb6a12502

Plugins/Experimental/EditorTelemetry/Source/Private/EditorTelemetry.cpp, строка 1145 · function

```
FEditorTelemetry::StartSession::__anon685eb6a12502(const FFileJournalWrappedTelemetry& Data)
```

Лямбда AST · строки 1145–1152

```
1145 Захват лямбды — [this]
1146 Вызывает FStudioTelemetry::Get().RecordEvent(TEXT("Editor.AssetRegistry.FileJournalWrapped"), { { TEXT("SchemaVersion"), 1 }, { TEXT("VolumeName"), Data.VolumeName}, { TEXT("JournalMaximumSize"), Data.JournalMaximumSize}, })
```

<a id="sym-241665"></a>

## FEditorTelemetry::StartSession::__anon685eb6a12602

Plugins/Experimental/EditorTelemetry/Source/Private/EditorTelemetry.cpp, строка 1160 · function

```
FEditorTelemetry::StartSession::__anon685eb6a12602(const FValidateAssets& Data)
```

Лямбда AST · строки 1160–1207

```
1160 Захват лямбды — [this]
1161 Объявляет — FString ValidatorStats;
1163 Объявляет — ::Private::FAnalyticsJsonWriter J(&ValidatorStats);
1164 Вызывает J.WriteObjectStart()
1165 Объявляет — TArray<TPair<FTopLevelAssetPath, FValidatorStatistics>> Stats;
1166 Вызывает Algo::Copy(Data.ValidatorStatistics, Stats)
1167 Вызывает Algo::SortBy(Stats, [](const TPair<FTopLevelAssetPath, FValidatorStatistics>& Pair) { return Pair.Value.AssetsValidated + Pair.Value.AssetsAddedForValidation; }, TGreater<int32>{})
1170 Перебор — for (const TPair<FTopLevelAssetPath, FValidatorStatistics>& Pair : MakeArrayView(Stats).Left(10))
1172   Вызывает J.WriteObjectStart(WriteToString<256>(Pair.Key).ToView())
1173   Вызывает J.WriteValue(TEXT("NumAssetsValidated"), Pair.Value.AssetsValidated)
1174   Вызывает J.WriteValue(TEXT("NumAssetsAddedForValidation"), Pair.Value.AssetsAddedForValidation)
1175   Вызывает J.WriteObjectEnd()
1177 Вызывает J.WriteObjectEnd()
1178 Вызывает J.Close()
1180 Вызывает FStudioTelemetry::Get().RecordEvent(TEXT("Editor.DataValidation.ValidateAssets"), { { TEXT("SchemaVersion"), 1 }, { TEXT("Duration"), Data.Duration }, { TEXT("Mode"), LexToString(Data.Mode) }, { TEXT("Result"), LexToString(Data.Result) }, { TEXT("SkipExcludedDirectories"), Data.bSkipExcludedDirectories }, { TEXT("ValidationUsecase"), LexToString(Data.ValidationUsecase) }, { TEXT("LoadAssetsForValidation"), Data.bLoadAssetsForValidation }, { TEXT("UnloadAssetsLoadedForValidation"), Data.bUnloadAssetsLoadedForValidation }, { TEXT("LoadExternalObjectsForValidation"), Data.bLoadExternalObjectsForValidation }, { TEXT("CaptureAssetLoadLogs"), Data.bCaptureAssetLoadLogs }, { TEXT("CaptureLogsDuringValidation"), Data.bCaptureLogsDuringValidation }, { TEXT("CaptureWarningsDuringValidationAsErrors"), Data.bCaptureWarningsDuringValidationAsErrors }, { TEXT("MaxAssetsToValidate"), Data.MaxAssetsToValidate }, { TEXT("ValidateReferencersOfDeletedAssets"), Data.bValidateReferencersOfDeletedAssets }, { TEXT("NumRequested"), Data.NumRequested }, { TEXT("NumExternalObjects"), Data.NumExternalObjects }, { TEXT("NumChecked"), Data.NumChecked }, { TEXT("NumValid"), Data.NumValid }, { TEXT("NumInvalid"), Data.NumInvalid }, { TEXT("NumSkipped"), Data.NumSkipped }, { TEXT("NumWarnings"), Data.NumWarnings }, { TEXT("NumUnableToValidate"), Data.NumUnableToValidate }, { TEXT("AssetLimitReached"), Data.bAssetLimitReached }, { TEXT("ValidatorStatistics"), FJsonFragment(MoveTemp(ValidatorStats)) }, })
```

<a id="sym-241666"></a>

## FEditorTelemetry::StartSession::__anon685eb6a12602::__anon685eb6a12702

Plugins/Experimental/EditorTelemetry/Source/Private/EditorTelemetry.cpp, строка 1168 · function

```
FEditorTelemetry::StartSession::__anon685eb6a12602::__anon685eb6a12702(const TPair<FTopLevelAssetPath, FValidatorStatistics>& Pair)
```

Лямбда AST · строки 1168–1168

```
1168 Захват лямбды — []
1168 Возвращает Pair.Value.AssetsValidated + Pair.Value.AssetsAddedForValidation
```

<a id="sym-241667"></a>

## FEditorTelemetry::StartSession::__anon685eb6a12602::__anon685eb6a12802

Plugins/Experimental/EditorTelemetry/Source/Private/EditorTelemetry.cpp, строка 1169 · function

```
FEditorTelemetry::StartSession::__anon685eb6a12602::__anon685eb6a12802(const TPair<FTopLevelAssetPath, FValidatorStatistics>& Pair)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-241667)

<a id="sym-241668"></a>

## FEditorTelemetry::StartSession::__anon685eb6a12902

Plugins/Experimental/EditorTelemetry/Source/Private/EditorTelemetry.cpp, строка 1212 · function

```
FEditorTelemetry::StartSession::__anon685eb6a12902(const FString& EventName, const TArray<FAnalyticsEventAttribute>& Attributes, UE::Virtualization::EAnalyticsFlags Flags)
```

Лямбда AST · строки 1212–1219

```
1211 Захват лямбды — []
1213 Вызывает FStudioTelemetry::Get().RecordEvent(EventName, Attributes)
1215 Если (EnumHasAllFlags(Flags, UE::Virtualization::EAnalyticsFlags::Flush))
1217   Вызывает FStudioTelemetry::Get().FlushEvents()
```

<a id="sym-241669"></a>

## FEditorTelemetry::EndSession

Plugins/Experimental/EditorTelemetry/Source/Private/EditorTelemetry.cpp, строка 1223 · function

```
void FEditorTelemetry::EndSession()
```

AST · строки 1223–1231

```
1225 Если (EditorSpan.IsValid())
1227   Вызывает FStudioTelemetry::Get().EndSpan(EditorSpan)
1228   Вызывает EditorSpan.Reset()
```

<a id="sym-241670"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/EditorTelemetry/Source/Private/EditorTelemetryModule.cpp, строка 8 · prototype

```
IMPLEMENT_MODULE(FEditorTelemetryModule,EditorTelemetry)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-241671"></a>

## FEditorTelemetryModule::StartupModule

Plugins/Experimental/EditorTelemetry/Source/Private/EditorTelemetryModule.cpp, строка 10 · function

```
void FEditorTelemetryModule::StartupModule()
```

AST · строки 10–16

```
12 Ветка препроцессора — #if !UE_BUILD_SHIPPING
13   Вызывает FStudioTelemetry::Get().StartSession()
14   Вызывает FEditorTelemetry::Get().StartSession()
```

<a id="sym-241672"></a>

## FEditorTelemetryModule::ShutdownModule

Plugins/Experimental/EditorTelemetry/Source/Private/EditorTelemetryModule.cpp, строка 18 · function

```
void FEditorTelemetryModule::ShutdownModule()
```

AST · строки 18–24

```
20 Ветка препроцессора — #if !UE_BUILD_SHIPPING
21   Вызывает FEditorTelemetry::Get().EndSession()
22   Вызывает FStudioTelemetry::Get().EndSession()
```

<a id="sym-241673"></a>

## FEditorTelemetry::FEditorTelemetry

Plugins/Experimental/EditorTelemetry/Source/Public/EditorTelemetry.h, строка 26 · prototype

```
FEditorTelemetry::FEditorTelemetry()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-241674"></a>

## FEditorTelemetry::~FEditorTelemetry

Plugins/Experimental/EditorTelemetry/Source/Public/EditorTelemetry.h, строка 27 · prototype

```
FEditorTelemetry::~FEditorTelemetry()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-241675"></a>

## FEditorTelemetry::Get

Plugins/Experimental/EditorTelemetry/Source/Public/EditorTelemetry.h, строка 29 · prototype

```
UE_API FEditorTelemetry & FEditorTelemetry::Get()
```

[Разбор связанной реализации](symbols-0242.md#sym-241613)

<a id="sym-241676"></a>

## FEditorTelemetry::StartSession

Plugins/Experimental/EditorTelemetry/Source/Public/EditorTelemetry.h, строка 31 · prototype

```
UE_API void FEditorTelemetry::StartSession()
```

[Разбор связанной реализации](symbols-0242.md#sym-241634)

<a id="sym-241677"></a>

## FEditorTelemetry::EndSession

Plugins/Experimental/EditorTelemetry/Source/Public/EditorTelemetry.h, строка 32 · prototype

```
UE_API void FEditorTelemetry::EndSession()
```

[Разбор связанной реализации](symbols-0242.md#sym-241669)

<a id="sym-241678"></a>

## FEditorTelemetry::RecordEvent_Cooking

Plugins/Experimental/EditorTelemetry/Source/Public/EditorTelemetry.h, строка 35 · prototype

```
UE_API void FEditorTelemetry::RecordEvent_Cooking(const FString & Context,const TArray<FAnalyticsEventAttribute> & Attributes={})
```

[Разбор связанной реализации](symbols-0242.md#sym-241614)

Комментарий исходника

```
Useful event recording functions
```

<a id="sym-241679"></a>

## FEditorTelemetry::RecordEvent_Loading

Plugins/Experimental/EditorTelemetry/Source/Public/EditorTelemetry.h, строка 36 · prototype

```
UE_API void FEditorTelemetry::RecordEvent_Loading(const FString & Context,double LoadingSeconds,const TArray<FAnalyticsEventAttribute> & Attributes={})
```

[Разбор связанной реализации](symbols-0242.md#sym-241617)

<a id="sym-241680"></a>

## FEditorTelemetry::RecordEvent_CoreSystems

Plugins/Experimental/EditorTelemetry/Source/Public/EditorTelemetry.h, строка 37 · prototype

```
UE_API void FEditorTelemetry::RecordEvent_CoreSystems(const FString & Context,const TArray<FAnalyticsEventAttribute> & Attributes={})
```

[Разбор связанной реализации](symbols-0242.md#sym-241626)

<a id="sym-241681"></a>

## FEditorTelemetry::RecordEvent_DDCResource

Plugins/Experimental/EditorTelemetry/Source/Public/EditorTelemetry.h, строка 38 · prototype

```
UE_API void FEditorTelemetry::RecordEvent_DDCResource(const FString & Context,const TArray<FAnalyticsEventAttribute> & Attributes={})
```

[Разбор связанной реализации](symbols-0242.md#sym-241618)

<a id="sym-241682"></a>

## FEditorTelemetry::RecordEvent_DDCSummary

Plugins/Experimental/EditorTelemetry/Source/Public/EditorTelemetry.h, строка 39 · prototype

```
UE_API void FEditorTelemetry::RecordEvent_DDCSummary(const FString & Context,const TArray<FAnalyticsEventAttribute> & Attributes={})
```

[Разбор связанной реализации](symbols-0242.md#sym-241619)

<a id="sym-241683"></a>

## FEditorTelemetry::RecordEvent_DDCVerification

Plugins/Experimental/EditorTelemetry/Source/Public/EditorTelemetry.h, строка 40 · prototype

```
UE_API void FEditorTelemetry::RecordEvent_DDCVerification(const FString & Context,const TArray<FAnalyticsEventAttribute> & Attributes={})
```

[Разбор связанной реализации](symbols-0242.md#sym-241620)

<a id="sym-241684"></a>

## FEditorTelemetry::RecordEvent_Zen

Plugins/Experimental/EditorTelemetry/Source/Public/EditorTelemetry.h, строка 41 · prototype

```
UE_API void FEditorTelemetry::RecordEvent_Zen(const FString & Context,const TArray<FAnalyticsEventAttribute> & Attributes={})
```

[Разбор связанной реализации](symbols-0242.md#sym-241621)

<a id="sym-241685"></a>

## FEditorTelemetry::RecordEvent_VirtualAssets

Plugins/Experimental/EditorTelemetry/Source/Public/EditorTelemetry.h, строка 42 · prototype

```
UE_API void FEditorTelemetry::RecordEvent_VirtualAssets(const FString & Context,const TArray<FAnalyticsEventAttribute> & Attributes={})
```

[Разбор связанной реализации](symbols-0242.md#sym-241622)

<a id="sym-241686"></a>

## FEditorTelemetry::RecordEvent_MemoryLLM

Plugins/Experimental/EditorTelemetry/Source/Public/EditorTelemetry.h, строка 43 · prototype

```
UE_API void FEditorTelemetry::RecordEvent_MemoryLLM(const FString & Context,const TArray<FAnalyticsEventAttribute> & Attributes={})
```

[Разбор связанной реализации](symbols-0242.md#sym-241624)

<a id="sym-241687"></a>

## FEditorTelemetry::RecordEvent_ShaderStats

Plugins/Experimental/EditorTelemetry/Source/Public/EditorTelemetry.h, строка 44 · prototype

```
UE_API void FEditorTelemetry::RecordEvent_ShaderStats(const FString & Context,const TArray<FAnalyticsEventAttribute> & Attributes={})
```

[Разбор связанной реализации](symbols-0242.md#sym-241623)

<a id="sym-241688"></a>

## FEditorTelemetry::RegisterCollectionWorkflowDelegates

Plugins/Experimental/EditorTelemetry/Source/Public/EditorTelemetry.h, строка 46 · prototype

```
UE_API void FEditorTelemetry::RegisterCollectionWorkflowDelegates(FTelemetryRouter & Router)
```

[Разбор связанной реализации](symbols-0242.md#sym-241627)

<a id="sym-241689"></a>

## FEditorTelemetry::HitchSamplerCallback

Plugins/Experimental/EditorTelemetry/Source/Public/EditorTelemetry.h, строка 50 · prototype

```
UE_API void FEditorTelemetry::HitchSamplerCallback()
```

[Разбор связанной реализации](symbols-0242.md#sym-241632)

<a id="sym-241690"></a>

## FEditorTelemetry::HeartbeatCallback

Plugins/Experimental/EditorTelemetry/Source/Public/EditorTelemetry.h, строка 51 · prototype

```
UE_API void FEditorTelemetry::HeartbeatCallback()
```

[Разбор связанной реализации](symbols-0242.md#sym-241633)

<a id="sym-241691"></a>

## FEditorTelemetryModule::StartupModule

Plugins/Experimental/EditorTelemetry/Source/Public/EditorTelemetryModule.h, строка 14 · prototype

```
UE_API void FEditorTelemetryModule::StartupModule()
```

[Разбор связанной реализации](symbols-0242.md#sym-241671)

Комментарий исходника

```
IModuleInterface
```

<a id="sym-241692"></a>

## FEditorTelemetryModule::ShutdownModule

Plugins/Experimental/EditorTelemetry/Source/Public/EditorTelemetryModule.h, строка 15 · prototype

```
UE_API void FEditorTelemetryModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0242.md#sym-241672)

<a id="sym-241693"></a>

## UDataprepJacketingFilter::ExecuteJacketing

Plugins/Experimental/Enterprise/DataprepGeometryOperations/Source/Private/DataprepGeometryFilters.cpp, строка 8 · function

```
void UDataprepJacketingFilter::ExecuteJacketing(const TArrayView<UObject * const> & InputObjects,TArray<UObject * > & FilteredObjects,const TArrayView<bool> * OutFilterResults) const
```

AST · строки 8–51

```
10 Объявляет — TArray<AActor*> InputActors;
12 Вызывает FilteredObjects.Empty()
14 Перебор — for (UObject* Object : InputObjects)
16   Если (AActor* Actor = Cast< AActor >(Object))
18     Вызывает InputActors.Add(Actor)
22 Если (InputActors.Num() > 0)
24   Объявляет — TArray<AActor*> OccludedActors;
26   Объявляет — FJacketingOptions JacketingOptions;
27   Записывает в JacketingOptions.Accuracy значение GetAccuracy()
28   Записывает в JacketingOptions.MergeDistance значение GetMergeDistance()
29   Записывает в JacketingOptions.Target значение EJacketingTarget::Level
31   Вызывает FJacketingProcess::ApplyJacketingOnMeshActors(InputActors, &JacketingOptions, OccludedActors, true)
33   Вызывает FilteredObjects.Append(OccludedActors)
36 Если (OutFilterResults != nullptr)
38   Вызывает check(OutFilterResults->Num() >= InputObjects.Num())
40   Цикл — for (int ObjectIndex = 0; ObjectIndex < InputObjects.Num(); ++ObjectIndex)
42     Объявляет — bool& bFiltered = (*OutFilterResults)[ObjectIndex];
43     Записывает в bFiltered значение (INDEX_NONE != FilteredObjects.Find(InputObjects[ObjectIndex]))
45     Если (IsExcludingResult())
47       Записывает в bFiltered значение !bFiltered
```

<a id="sym-241694"></a>

## UDataprepJacketingFilter::GetAccuracy

Plugins/Experimental/Enterprise/DataprepGeometryOperations/Source/Private/DataprepGeometryFilters.cpp, строка 53 · function

```
float UDataprepJacketingFilter::GetAccuracy() const
```

AST · строки 53–56

```
55 Возвращает VoxelPrecision
```

<a id="sym-241695"></a>

## UDataprepJacketingFilter::GetMergeDistance

Plugins/Experimental/Enterprise/DataprepGeometryOperations/Source/Private/DataprepGeometryFilters.cpp, строка 58 · function

```
float UDataprepJacketingFilter::GetMergeDistance() const
```

AST · строки 58–61

```
60 Возвращает GapMaxDiameter
```

<a id="sym-241696"></a>

## UDataprepJacketingFilter::SetAccuracy

Plugins/Experimental/Enterprise/DataprepGeometryOperations/Source/Private/DataprepGeometryFilters.cpp, строка 63 · function

```
void UDataprepJacketingFilter::SetAccuracy(float NewAccuracy)
```

AST · строки 63–70

```
65 Если (VoxelPrecision != NewAccuracy)
67   Вызывает Modify()
68   Записывает в VoxelPrecision значение NewAccuracy
```

<a id="sym-241697"></a>

## UDataprepJacketingFilter::SetMergeDistance

Plugins/Experimental/Enterprise/DataprepGeometryOperations/Source/Private/DataprepGeometryFilters.cpp, строка 72 · function

```
void UDataprepJacketingFilter::SetMergeDistance(float NewMergeDistance)
```

AST · строки 72–79

```
74 Если (GapMaxDiameter != NewMergeDistance)
76   Вызывает Modify()
77   Записывает в GapMaxDiameter значение NewMergeDistance
```

<a id="sym-241698"></a>

## UDataprepJacketingFilter::FilterObjects

Plugins/Experimental/Enterprise/DataprepGeometryOperations/Source/Private/DataprepGeometryFilters.cpp, строка 81 · function

```
TArray<UObject * > UDataprepJacketingFilter::FilterObjects(const TArrayView<UObject * const> & Objects) const
```

AST · строки 81–88

```
83 Объявляет — TArray<UObject*> FilteredObjects;
85 Вызывает ExecuteJacketing(Objects, FilteredObjects, nullptr)
87 Возвращает FilteredObjects
```

<a id="sym-241699"></a>

## UDataprepJacketingFilter::FilterAndGatherInfo

Plugins/Experimental/Enterprise/DataprepGeometryOperations/Source/Private/DataprepGeometryFilters.cpp, строка 90 · function

```
void UDataprepJacketingFilter::FilterAndGatherInfo(const TArrayView<UObject * > & InObjects,const TArrayView<FDataprepSelectionInfo> & OutFilterResults) const
```

AST · строки 90–105

```
92 Объявляет — TArray<UObject*> FilteredObjects;
93 Объявляет — TArray<bool> FilterResults;
94 Вызывает FilterResults.Init(false, InObjects.Num())
95 Объявляет — TArrayView<bool> FilterResultsView(FilterResults);
97 Вызывает ExecuteJacketing(InObjects, FilteredObjects, &FilterResultsView)
99 Цикл — for (int Index = 0; Index < InObjects.Num(); ++Index)
101   Объявляет — FDataprepSelectionInfo& SelectionInfo = OutFilterResults[Index];
102   Записывает в SelectionInfo.bHasPassFilter значение FilterResultsView[Index]
103   Записывает в SelectionInfo.bWasDataFetchedAndCached значение false
```

<a id="sym-241700"></a>

## UDataprepJacketingFilter::FilterAndStoreInArrayView

Plugins/Experimental/Enterprise/DataprepGeometryOperations/Source/Private/DataprepGeometryFilters.cpp, строка 107 · function

```
void UDataprepJacketingFilter::FilterAndStoreInArrayView(const TArrayView<UObject * > & InObjects,const TArrayView<bool> & OutFilterResults) const
```

AST · строки 107–111

```
109 Объявляет — TArray<UObject*> FilteredObjects;
110 Вызывает ExecuteJacketing(InObjects, FilteredObjects, &OutFilterResults)
```

<a id="sym-241701"></a>

## UDataprepJacketingFilter::GetFilterCategoryText

Plugins/Experimental/Enterprise/DataprepGeometryOperations/Source/Private/DataprepGeometryFilters.cpp, строка 113 · function

```
FText UDataprepJacketingFilter::GetFilterCategoryText() const
```

Возвращает результат NSLOCTEXT с аргументами "DataprepJacketingFilter", "JacketingFilterCategory", "Condition". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–116

```
115 Возвращает NSLOCTEXT("DataprepJacketingFilter", "JacketingFilterCategory", "Condition")
```

<a id="sym-241702"></a>

## UDataprepJacketingFilter::UDataprepJacketingFilter

Plugins/Experimental/Enterprise/DataprepGeometryOperations/Source/Private/DataprepGeometryFilters.h, строка 19 · function

```
UDataprepJacketingFilter::UDataprepJacketingFilter()
```

AST · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-241703"></a>

## UDataprepJacketingFilter::GetAccuracy

Plugins/Experimental/Enterprise/DataprepGeometryOperations/Source/Private/DataprepGeometryFilters.h, строка 21 · prototype

```
float UDataprepJacketingFilter::GetAccuracy() const
```

[Разбор связанной реализации](symbols-0242.md#sym-241694)

<a id="sym-241704"></a>

## UDataprepJacketingFilter::GetMergeDistance

Plugins/Experimental/Enterprise/DataprepGeometryOperations/Source/Private/DataprepGeometryFilters.h, строка 22 · prototype

```
float UDataprepJacketingFilter::GetMergeDistance() const
```

[Разбор связанной реализации](symbols-0242.md#sym-241695)

<a id="sym-241705"></a>

## UDataprepJacketingFilter::SetAccuracy

Plugins/Experimental/Enterprise/DataprepGeometryOperations/Source/Private/DataprepGeometryFilters.h, строка 24 · prototype

```
void UDataprepJacketingFilter::SetAccuracy(float NewAccuracy)
```

[Разбор связанной реализации](symbols-0242.md#sym-241696)

<a id="sym-241706"></a>

## UDataprepJacketingFilter::SetMergeDistance

Plugins/Experimental/Enterprise/DataprepGeometryOperations/Source/Private/DataprepGeometryFilters.h, строка 25 · prototype

```
void UDataprepJacketingFilter::SetMergeDistance(float NewMergeDistance)
```

[Разбор связанной реализации](symbols-0242.md#sym-241697)

<a id="sym-241707"></a>

## UDataprepJacketingFilter::FilterObjects

Plugins/Experimental/Enterprise/DataprepGeometryOperations/Source/Private/DataprepGeometryFilters.h, строка 28 · prototype

```
TArray<UObject * > UDataprepJacketingFilter::FilterObjects(const TArrayView<UObject * const> & Objects) const
```

[Разбор связанной реализации](symbols-0242.md#sym-241698)

Комментарий исходника

```
~ Begin UDataprepFilter Interface
```

<a id="sym-241708"></a>

## UDataprepJacketingFilter::FilterAndGatherInfo

Plugins/Experimental/Enterprise/DataprepGeometryOperations/Source/Private/DataprepGeometryFilters.h, строка 29 · prototype

```
void UDataprepJacketingFilter::FilterAndGatherInfo(const TArrayView<UObject * > & InObjects,const TArrayView<FDataprepSelectionInfo> & OutFilterResults) const
```

[Разбор связанной реализации](symbols-0242.md#sym-241699)

<a id="sym-241709"></a>

## UDataprepJacketingFilter::FilterAndStoreInArrayView

Plugins/Experimental/Enterprise/DataprepGeometryOperations/Source/Private/DataprepGeometryFilters.h, строка 30 · prototype

```
void UDataprepJacketingFilter::FilterAndStoreInArrayView(const TArrayView<UObject * > & InObjects,const TArrayView<bool> & OutFilterResults) const
```

[Разбор связанной реализации](symbols-0242.md#sym-241700)

<a id="sym-241710"></a>

## UDataprepJacketingFilter::IsThreadSafe

Plugins/Experimental/Enterprise/DataprepGeometryOperations/Source/Private/DataprepGeometryFilters.h, строка 31 · function

```
bool UDataprepJacketingFilter::IsThreadSafe() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 31–31

```
31 Возвращает true
```

<a id="sym-241711"></a>

## UDataprepJacketingFilter::GetFilterCategoryText

Plugins/Experimental/Enterprise/DataprepGeometryOperations/Source/Private/DataprepGeometryFilters.h, строка 32 · prototype

```
FText UDataprepJacketingFilter::GetFilterCategoryText() const
```

[Разбор связанной реализации](symbols-0242.md#sym-241701)

<a id="sym-241712"></a>

## UDataprepJacketingFilter::UseFetchers

Plugins/Experimental/Enterprise/DataprepGeometryOperations/Source/Private/DataprepGeometryFilters.h, строка 33 · function

```
bool UDataprepJacketingFilter::UseFetchers() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 33–33

```
33 Возвращает false
```

<a id="sym-241713"></a>

## UDataprepJacketingFilter::ExecuteJacketing

Plugins/Experimental/Enterprise/DataprepGeometryOperations/Source/Private/DataprepGeometryFilters.h, строка 37 · prototype

```
void UDataprepJacketingFilter::ExecuteJacketing(const TArrayView<UObject * const> & InputObjects,TArray<UObject * > & FilteredObjects,const TArrayView<bool> * OutFilterResults) const
```

[Разбор связанной реализации](symbols-0242.md#sym-241693)

<a id="sym-241714"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/Enterprise/DataprepGeometryOperations/Source/Private/DataprepGeometryOperations.cpp, строка 25 · prototype

```
DEFINE_LOG_CATEGORY(LogDataprepGeometryOperations)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-241715"></a>

## DataprepGeometryOperationsTime::FTimeLogger::FTimeLogger

Plugins/Experimental/Enterprise/DataprepGeometryOperations/Source/Private/DataprepGeometryOperations.cpp, строка 37 · function

```
DataprepGeometryOperationsTime::FTimeLogger::FTimeLogger(const FString & InText,FLogFunc && InLogFunc)
```

AST · строки 37–43

```
38 Инициализирует — : StartTime( FPlatformTime::Cycles64() ) , Text( InText ) , LogFunc(MoveTemp(InLogFunc))
42 Вызывает UE_LOGF( LogDataprep, Log, "%ls ...", *Text )
```

<a id="sym-241716"></a>

## DataprepGeometryOperationsTime::FTimeLogger::~FTimeLogger

Plugins/Experimental/Enterprise/DataprepGeometryOperations/Source/Private/DataprepGeometryOperations.cpp, строка 45 · function

```
DataprepGeometryOperationsTime::FTimeLogger::~FTimeLogger()
```

AST · строки 45–54

```
48 Объявляет — double ElapsedSeconds = FPlatformTime::ToSeconds64(FPlatformTime::Cycles64() - StartTime);
50 Объявляет — int ElapsedMin = int(ElapsedSeconds / 60.0);
51 Обновляет ElapsedSeconds операцией -= с 60.0 * (double)ElapsedMin
52 Объявляет — FText Msg = FText::Format( LOCTEXT("DataprepOperation_LogTime", "{0} took {1} min {2} s."), FText::FromString( Text ), ElapsedMin, FText::FromString( FString::Printf( TEXT("%.3f"), ElapsedSeconds ) ) );
53 Вызывает LogFunc( Msg )
```

<a id="sym-241717"></a>

## UDataprepRemeshOperation::OnExecution_Implementation

Plugins/Experimental/Enterprise/DataprepGeometryOperations/Source/Private/DataprepGeometryOperations.cpp, строка 64 · function

```
void UDataprepRemeshOperation::OnExecution_Implementation(const FDataprepContext & InContext)
```

AST · строки 64–145

```
66 Ветка препроцессора — #ifdef LOG_TIME
67   Объявляет — DataprepGeometryOperationsTime::FTimeLogger TimeLogger( TEXT("RemeshMesh"), [&]( FText Text) { this->LogInfo( Text ); });
70 Объявляет — TArray<UObject*> ModifiedStaticMeshes;
73 Объявляет — TSet<UStaticMesh*> SelectedMeshes = DataprepOperationsLibraryUtil::GetSelectedMeshes(InContext.Objects);
77 Перебор — for (UStaticMesh* StaticMesh : SelectedMeshes)
79   Если (!StaticMesh)
81     Переходит к следующей итерации — continue;
84   Объявляет — FMeshDescription* MeshDescription = StaticMesh->GetMeshDescription(0);
86   Объявляет — TSharedPtr<UE::Geometry::FDynamicMesh3, ESPMode::ThreadSafe> OriginalMesh = MakeShared<UE::Geometry::FDynamicMesh3, ESPMode::ThreadSafe>();
87   Объявляет — FMeshDescriptionToDynamicMesh MeshDescriptionToDynamicMesh;
88   Вызывает MeshDescriptionToDynamicMesh.Convert(MeshDescription, *OriginalMesh)
90   Объявляет — UE::Geometry::FRemeshMeshOp Op;
92   Записывает в Op.RemeshType значение RemeshType
93   Записывает в Op.bCollapses значение true
94   Записывает в Op.bDiscardAttributes значение bDiscardAttributes
95   Записывает в Op.bFlips значение true
96   Записывает в Op.bPreserveSharpEdges значение true
97   Записывает в Op.MeshBoundaryConstraint значение (EEdgeRefineFlags)MeshBoundaryConstraint
98   Записывает в Op.GroupBoundaryConstraint значение (EEdgeRefineFlags)GroupBoundaryConstraint
99   Записывает в Op.MaterialBoundaryConstraint значение (EEdgeRefineFlags)MaterialBoundaryConstraint
100   Записывает в Op.bPreventNormalFlips значение true
101   Записывает в Op.bReproject значение true
102   Записывает в Op.bSplits значение true
103   Записывает в Op.RemeshIterations значение RemeshIterations
104   Записывает в Op.SmoothingStrength значение SmoothingStrength
105   Записывает в Op.SmoothingType значение ERemeshSmoothingType::MeanValue
107   Объявляет — TSharedPtr<UE::Geometry::FDynamicMeshAABBTree3, ESPMode::ThreadSafe> OriginalMeshSpatial = MakeShared<UE::Geometry::FDynamicMeshAABBTree3, ESPMode::ThreadSafe>(OriginalMesh.Get(), true);
109   Объявляет — double InitialMeshArea = 0;
110   Перебор — for (int tid : OriginalMesh->TriangleIndicesItr())
112     Обновляет InitialMeshArea операцией += с OriginalMesh->GetTriArea(tid)
115   Объявляет — double TargetTriArea = InitialMeshArea / (double)TargetTriangleCount;
116   Объявляет — double EdgeLen = UE::Geometry::TriangleUtil::EquilateralEdgeLengthForArea(TargetTriArea);
117   Записывает в Op.TargetEdgeLength значение (double)FMath::RoundToInt(EdgeLen*100.0) / 100.0
119   Записывает в Op.OriginalMesh значение OriginalMesh
120   Записывает в Op.OriginalMeshSpatial значение OriginalMeshSpatial
122   Объявляет — FProgressCancel Progress;
123   Вызывает Op.CalculateResult(&Progress)
127   Объявляет — FDynamicMeshToMeshDescription DynamicMeshToMeshDescription;
130   Объявляет — TUniquePtr<UE::Geometry::FDynamicMesh3> ResultMesh = Op.ExtractResult();
131   Вызывает DynamicMeshToMeshDescription.Convert(ResultMesh.Get(), *MeshDescription)
133   Объявляет — UStaticMesh::FCommitMeshDescriptionParams Params;
134   Записывает в Params.bMarkPackageDirty значение false
135   Записывает в Params.bUseHashAsGuid значение true
136   Вызывает StaticMesh->CommitMeshDescription(0, Params)
138   Вызывает ModifiedStaticMeshes.Add( StaticMesh )
141 Если (ModifiedStaticMeshes.Num() > 0)
143   Вызывает AssetsModified( MoveTemp( ModifiedStaticMeshes ) )
```

<a id="sym-241718"></a>

## UDataprepRemeshOperation::OnExecution_Implementation::__anon0731738f0102

Plugins/Experimental/Enterprise/DataprepGeometryOperations/Source/Private/DataprepGeometryOperations.cpp, строка 67 · function

```
UDataprepRemeshOperation::OnExecution_Implementation::__anon0731738f0102( FText Text)
```

Лямбда AST · строки 67–67

```
67 Захват лямбды — [&]
67 Вызывает this->LogInfo( Text )
```

<a id="sym-241719"></a>

## UDataprepSimplifyMeshOperation::OnExecution_Implementation

Plugins/Experimental/Enterprise/DataprepGeometryOperations/Source/Private/DataprepGeometryOperations.cpp, строка 147 · function

```
void UDataprepSimplifyMeshOperation::OnExecution_Implementation(const FDataprepContext & InContext)
```

AST · строки 147–220

```
149 Ветка препроцессора — #ifdef LOG_TIME
150   Объявляет — DataprepGeometryOperationsTime::FTimeLogger TimeLogger( TEXT("SimplifyMesh"), [&]( FText Text) { this->LogInfo( Text ); });
154 Объявляет — TArray<UObject*> ModifiedStaticMeshes;
156 Объявляет — TSet<UStaticMesh*> SelectedMeshes = DataprepOperationsLibraryUtil::GetSelectedMeshes(InContext.Objects);
158 Объявляет — IMeshReductionManagerModule& MeshReductionModule = FModuleManager::Get().LoadModuleChecked<IMeshReductionManagerModule>("MeshReductionInterface");
160 Перебор — for (UStaticMesh* StaticMesh : SelectedMeshes)
162   Если (!StaticMesh)
164     Переходит к следующей итерации — continue;
167   Объявляет — FMeshDescription* MeshDescription = StaticMesh->GetMeshDescription(0);
169   Объявляет — TSharedPtr<FDynamicMesh3, ESPMode::ThreadSafe> OriginalMesh = MakeShared<FDynamicMesh3, ESPMode::ThreadSafe>();
170   Объявляет — FMeshDescriptionToDynamicMesh MeshDescriptionToDynamicMesh;
171   Вызывает MeshDescriptionToDynamicMesh.Convert(MeshDescription, *OriginalMesh)
173   Объявляет — TSharedPtr<UE::Geometry::FDynamicMeshAABBTree3, ESPMode::ThreadSafe> OriginalMeshSpatial = MakeShared<UE::Geometry::FDynamicMeshAABBTree3, ESPMode::ThreadSafe>(OriginalMesh.Get(), true);
175   Объявляет — TSharedPtr<FMeshDescription, ESPMode::ThreadSafe> OriginalMeshDescription = MakeShared<FMeshDescription, ESPMode::ThreadSafe>(*StaticMesh->GetMeshDescription(0));
177   Объявляет — UE::Geometry::FSimplifyMeshOp Op;
179   Записывает в Op.bDiscardAttributes значение bDiscardAttributes
180   Записывает в Op.bPreventNormalFlips значение true
181   Записывает в Op.bPreserveSharpEdges значение true
182   Записывает в Op.bReproject значение false
183   Записывает в Op.SimplifierType значение ESimplifyType::UEStandard
186   Записывает в Op.TargetMode значение ESimplifyTargetType::Percentage
187   Записывает в Op.TargetPercentage значение TargetPercentage
188   Записывает в Op.MeshBoundaryConstraint значение (EEdgeRefineFlags)MeshBoundaryConstraint
189   Записывает в Op.GroupBoundaryConstraint значение (EEdgeRefineFlags)GroupBoundaryConstraint
190   Записывает в Op.MaterialBoundaryConstraint значение (EEdgeRefineFlags)MaterialBoundaryConstraint
191   Записывает в Op.OriginalMeshDescription значение OriginalMeshDescription
192   Записывает в Op.OriginalMesh значение OriginalMesh
193   Записывает в Op.OriginalMeshSpatial значение OriginalMeshSpatial
195   Записывает в Op.MeshReduction значение MeshReductionModule.GetStaticMeshReductionInterface()
197   Объявляет — FProgressCancel Progress;
198   Вызывает Op.CalculateResult(&Progress)
202   Объявляет — FDynamicMeshToMeshDescription DynamicMeshToMeshDescription;
205   Объявляет — TUniquePtr<UE::Geometry::FDynamicMesh3> ResultMesh = Op.ExtractResult();
206   Вызывает DynamicMeshToMeshDescription.Convert(ResultMesh.Get(), *MeshDescription)
208   Объявляет — UStaticMesh::FCommitMeshDescriptionParams Params;
209   Записывает в Params.bMarkPackageDirty значение false
210   Записывает в Params.bUseHashAsGuid значение true
211   Вызывает StaticMesh->CommitMeshDescription(0, Params)
213   Вызывает ModifiedStaticMeshes.Add( StaticMesh )
216 Если (ModifiedStaticMeshes.Num() > 0)
218   Вызывает AssetsModified( MoveTemp( ModifiedStaticMeshes ) )
```

<a id="sym-241720"></a>

## UDataprepSimplifyMeshOperation::OnExecution_Implementation::__anon0731738f0202

Plugins/Experimental/Enterprise/DataprepGeometryOperations/Source/Private/DataprepGeometryOperations.cpp, строка 150 · function

```
UDataprepSimplifyMeshOperation::OnExecution_Implementation::__anon0731738f0202( FText Text)
```

Лямбда AST · строки 150–150

```
150 Захват лямбды — [&]
150 Вызывает this->LogInfo( Text )
```

<a id="sym-241721"></a>

## UDataprepBakeTransformOperation::OnExecution_Implementation

Plugins/Experimental/Enterprise/DataprepGeometryOperations/Source/Private/DataprepGeometryOperations.cpp, строка 222 · function

```
void UDataprepBakeTransformOperation::OnExecution_Implementation(const FDataprepContext & InContext)
```

AST · строки 222–386

```
224 Ветка препроцессора — #ifdef LOG_TIME
225   Объявляет — DataprepGeometryOperationsTime::FTimeLogger TimeLogger( TEXT("BakeTransform"), [&]( FText Text) { this->LogInfo( Text ); });
228 Объявляет — TArray<UObject*> ModifiedStaticMeshes;
230 Объявляет — TArray<UStaticMeshComponent*> StaticMeshComponents;
231 Объявляет — TArray<AActor*> ComponentActors;
233 Перебор — for (UObject* Object : InContext.Objects)
235   Если (AActor* Actor = Cast< AActor >(Object))
237     Объявляет — TInlineComponentArray<UStaticMeshComponent*> Components(Actor);
238     Перебор — for (UStaticMeshComponent* Component : Components)
240       Вызывает StaticMeshComponents.Add(Component)
241       Вызывает ComponentActors.Add(Actor)
246 Объявляет — bool bSharesSources = false;
247 Объявляет — TArray<int> MapToFirstOccurrences;
248 Вызывает MapToFirstOccurrences.SetNumUninitialized(StaticMeshComponents.Num())
249 Цикл — for (int32 ComponentIdx = 0; ComponentIdx < StaticMeshComponents.Num(); ComponentIdx++)
251   Записывает в MapToFirstOccurrences[ComponentIdx] значение -1
253 Цикл — for (int32 ComponentIdx = 0; ComponentIdx < StaticMeshComponents.Num(); ComponentIdx++)
255   Если (MapToFirstOccurrences[ComponentIdx] >= 0)
257     Переходит к следующей итерации — continue;
260   Записывает в MapToFirstOccurrences[ComponentIdx] значение ComponentIdx
262   Объявляет — UStaticMeshComponent* Component = StaticMeshComponents[ComponentIdx];
263   Цикл — for (int32 VsIdx = ComponentIdx + 1; VsIdx < StaticMeshComponents.Num(); VsIdx++)
265     Объявляет — UStaticMeshComponent* OtherComponent = StaticMeshComponents[VsIdx];
267     Объявляет — const UStaticMesh* StaticMesh = Component->GetStaticMesh();
268     Объявляет — const UStaticMesh* OtherStaticMesh = OtherComponent->GetStaticMesh();
269     Если ( StaticMesh && StaticMesh == OtherStaticMesh )
271       Записывает в bSharesSources значение true
272       Записывает в MapToFirstOccurrences[VsIdx] значение ComponentIdx
277 Объявляет — TArray<UE::Geometry::FTransformSRT3d> BakedTransforms;
278 Цикл — for (int32 ComponentIdx = 0; ComponentIdx < StaticMeshComponents.Num(); ComponentIdx++)
280   Объявляет — UE::Geometry::FTransformSRT3d ComponentToWorld(StaticMeshComponents[ComponentIdx]->GetComponentTransform());
281   Объявляет — UE::Geometry::FTransformSRT3d ToBakePart = UE::Geometry::FTransformSRT3d::Identity();
282   Объявляет — UE::Geometry::FTransformSRT3d NewWorldPart = ComponentToWorld;
284   Если (MapToFirstOccurrences[ComponentIdx] < ComponentIdx)
286     Записывает в ToBakePart значение BakedTransforms[MapToFirstOccurrences[ComponentIdx]]
287     Вызывает BakedTransforms.Add(ToBakePart)
289     Записывает в NewWorldPart значение UE::Geometry::FTransformSRT3d( NewWorldPart.GetRotation() * ToBakePart.GetRotation().Inverse(), NewWorldPart.GetTranslation(), NewWorldPart.GetScale() * UE::Geometry::FTransformSRT3d::GetSafeScaleReciprocal(ToBakePart.GetScale()) )
294     Вызывает NewWorldPart.SetTranslation(NewWorldPart.GetTranslation() - NewWorldPart.TransformVector(ToBakePart.GetTranslation()))
296   Иначе
298     Если (bBakeRotation)
300       Вызывает ToBakePart.SetRotation(ComponentToWorld.GetRotation())
301       Вызывает NewWorldPart.SetRotation(UE::Geometry::FQuaterniond::Identity())
303     Объявляет — FVector3d ScaleVec = ComponentToWorld.GetScale();
305     Объявляет — FVector3d AbsScales(FMathd::Abs(ScaleVec.X), FMathd::Abs(ScaleVec.Y), FMathd::Abs(ScaleVec.Z));
306     Объявляет — double RemainingUniformScale = AbsScales.X;
308     Объявляет — FVector3d Dists;
309     Цикл — for (int SubIdx = 0; SubIdx < 3; SubIdx++)
311       Объявляет — int OtherA = (SubIdx + 1) % 3;
312       Объявляет — int OtherB = (SubIdx + 2) % 3;
313       Записывает в Dists[SubIdx] значение FMathd::Abs(AbsScales[SubIdx] - AbsScales[OtherA]) + FMathd::Abs(AbsScales[SubIdx] - AbsScales[OtherB])
315     Объявляет — int BestSubIdx = 0;
316     Цикл — for (int CompareSubIdx = 1; CompareSubIdx < 3; CompareSubIdx++)
318       Если (Dists[CompareSubIdx] < Dists[BestSubIdx])
320         Записывает в BestSubIdx значение CompareSubIdx
323     Записывает в RemainingUniformScale значение AbsScales[BestSubIdx]
324     Если (RemainingUniformScale <= FLT_MIN)
326       Записывает в RemainingUniformScale значение UE::Geometry::MaxAbsElement(AbsScales)
329     Выбор ветви — switch (BakeScale)
331       Ветка EBakeScaleMethod::BakeFullScale
332         Вызывает ToBakePart.SetScale(ScaleVec)
333         Вызывает NewWorldPart.SetScale(FVector3d::One())
334         Выходит из ближайшего цикла или switch — break;
335       Ветка EBakeScaleMethod::BakeNonuniformScale
336         Вызывает check(RemainingUniformScale > FLT_MIN)
337         Вызывает ToBakePart.SetScale(ScaleVec / RemainingUniformScale)
338         Вызывает NewWorldPart.SetScale(FVector3d(RemainingUniformScale, RemainingUniformScale, RemainingUniformScale))
339         Выходит из ближайшего цикла или switch — break;
340       Ветка EBakeScaleMethod::DoNotBakeScale
341         Выходит из ближайшего цикла или switch — break;
342       Ветка default
343         Вызывает check(false)
346     Объявляет — UStaticMeshComponent* Component = StaticMeshComponents[ComponentIdx];
348     Объявляет — UStaticMesh* StaticMesh = Component->GetStaticMesh();
350     Объявляет — FMeshDescription* MeshDescription = StaticMesh->GetMeshDescription(0);
352     Объявляет — FMeshDescriptionEditableTriangleMeshAdapter EditableMeshDescAdapter(MeshDescription);
355     Если (bRecenterPivot)
357       Объявляет — FBox BBox = MeshDescription->ComputeBoundingBox();
358       Объявляет — FVector3d Center(BBox.GetCenter());
359       Объявляет — UE::Geometry::FFrame3d LocalFrame(Center);
360       Вызывает ToBakePart.SetTranslation(ToBakePart.GetTranslation() - Center)
361       Вызывает NewWorldPart.SetTranslation(NewWorldPart.GetTranslation() + NewWorldPart.TransformVector(Center))
364     Вызывает MeshAdapterTransforms::ApplyTransform(EditableMeshDescAdapter, ToBakePart)
366     Записывает в ScaleVec значение ToBakePart.GetScale()
367     Если (ScaleVec.X * ScaleVec.Y * ScaleVec.Z < 0)
369       Вызывает MeshDescription->ReverseAllPolygonFacing()
372     Объявляет — UStaticMesh::FCommitMeshDescriptionParams Params;
373     Записывает в Params.bMarkPackageDirty значение false
374     Записывает в Params.bUseHashAsGuid значение true
375     Вызывает StaticMesh->CommitMeshDescription(0, Params)
377     Вызывает ModifiedStaticMeshes.Add(StaticMesh)
379     Вызывает BakedTransforms.Add(ToBakePart)
382   Объявляет — UStaticMeshComponent* Component = StaticMeshComponents[ComponentIdx];
383   Вызывает Component->SetWorldTransform((FTransform)NewWorldPart)
384   Вызывает ComponentActors[ComponentIdx]->MarkComponentsRenderStateDirty()
```

<a id="sym-241722"></a>

## UDataprepBakeTransformOperation::OnExecution_Implementation::__anon0731738f0302

Plugins/Experimental/Enterprise/DataprepGeometryOperations/Source/Private/DataprepGeometryOperations.cpp, строка 225 · function

```
UDataprepBakeTransformOperation::OnExecution_Implementation::__anon0731738f0302( FText Text)
```

Лямбда AST · строки 225–225

```
225 Захват лямбды — [&]
225 Вызывает this->LogInfo( Text )
```

<a id="sym-241723"></a>

## UDataprepWeldEdgesOperation::OnExecution_Implementation

Plugins/Experimental/Enterprise/DataprepGeometryOperations/Source/Private/DataprepGeometryOperations.cpp, строка 388 · function

```
void UDataprepWeldEdgesOperation::OnExecution_Implementation(const FDataprepContext & InContext)
```

AST · строки 388–442

```
390 Ветка препроцессора — #ifdef LOG_TIME
391   Объявляет — DataprepGeometryOperationsTime::FTimeLogger TimeLogger( TEXT("WeldEdges"), [&]( FText Text) { this->LogInfo( Text ); });
394 Объявляет — TArray<UObject*> ModifiedStaticMeshes;
396 Объявляет — TSet<UStaticMesh*> SelectedMeshes = DataprepOperationsLibraryUtil::GetSelectedMeshes(InContext.Objects);
398 Перебор — for (UStaticMesh* StaticMesh : SelectedMeshes)
400   Если (!StaticMesh)
402     Переходит к следующей итерации — continue;
405   Объявляет — FMeshDescription* MeshDescription = StaticMesh->GetMeshDescription(0);
407   Объявляет — TSharedPtr<FDynamicMesh3, ESPMode::ThreadSafe> TargetMesh = MakeShared<FDynamicMesh3, ESPMode::ThreadSafe>();
408   Объявляет — FMeshDescriptionToDynamicMesh MeshDescriptionToDynamicMesh;
409   Вызывает MeshDescriptionToDynamicMesh.Convert(MeshDescription, *TargetMesh)
411   Объявляет — UE::Geometry::FMergeCoincidentMeshEdges Merger(TargetMesh.Get());
412   Записывает в Merger.MergeSearchTolerance значение Tolerance
413   Записывает в Merger.OnlyUniquePairs значение bOnlyUnique
415   Если (Merger.Apply() == false)
417     Переходит к следующей итерации — continue;
420   Если (TargetMesh->CheckValidity(true, UE::Geometry::EValidityCheckFailMode::ReturnOnly) == false)
422     Переходит к следующей итерации — continue;
425   Объявляет — FDynamicMeshToMeshDescription DynamicMeshToMeshDescription;
428   Вызывает DynamicMeshToMeshDescription.Convert(TargetMesh.Get(), *MeshDescription)
430   Объявляет — UStaticMesh::FCommitMeshDescriptionParams Params;
431   Записывает в Params.bMarkPackageDirty значение false
432   Записывает в Params.bUseHashAsGuid значение true
433   Вызывает StaticMesh->CommitMeshDescription(0, Params)
435   Вызывает ModifiedStaticMeshes.Add(StaticMesh)
438 Если (ModifiedStaticMeshes.Num() > 0)
440   Вызывает AssetsModified( MoveTemp( ModifiedStaticMeshes ) )
```

<a id="sym-241724"></a>

## UDataprepWeldEdgesOperation::OnExecution_Implementation::__anon0731738f0402

Plugins/Experimental/Enterprise/DataprepGeometryOperations/Source/Private/DataprepGeometryOperations.cpp, строка 391 · function

```
UDataprepWeldEdgesOperation::OnExecution_Implementation::__anon0731738f0402( FText Text)
```

Лямбда AST · строки 391–391

```
391 Захват лямбды — [&]
391 Вызывает this->LogInfo( Text )
```

<a id="sym-241725"></a>

## UDataprepPlaneCutOperation::OnExecution_Implementation

Plugins/Experimental/Enterprise/DataprepGeometryOperations/Source/Private/DataprepGeometryOperations.cpp, строка 444 · function

```
void UDataprepPlaneCutOperation::OnExecution_Implementation(const FDataprepContext & InContext)
```

AST · строки 444–592

```
446 Ветка препроцессора — #ifdef LOG_TIME
447   Объявляет — DataprepEditingOperationTime::FTimeLogger TimeLogger(TEXT("PlaneCutOperation"), [&](FText Text) { this->LogInfo(Text); });
450 Объявляет — TArray<UStaticMeshComponent*> StaticMeshComponents;
451 Объявляет — TArray<AActor*> ComponentActors;
453 Объявляет — TSet<UStaticMesh*> StaticMeshesSet;
455 Перебор — for (UObject* Object : InContext.Objects)
457   Если (AActor* Actor = Cast< AActor >(Object))
459     Объявляет — TInlineComponentArray<UStaticMeshComponent*> Components(Actor);
460     Перебор — for (UStaticMeshComponent* Component : Components)
462       Если (Component && Component->GetStaticMesh())
464         Вызывает StaticMeshComponents.Add(Component)
465         Вызывает ComponentActors.Add(Actor)
469   Иначе
469     Если (UStaticMesh* StaticMesh = Cast< UStaticMesh >(Object))
471       Вызывает StaticMeshesSet.Add(StaticMesh)
476 Перебор — for (UStaticMeshComponent* MeshComp : StaticMeshComponents)
478   Если (UStaticMesh* StaticMesh = MeshComp->GetStaticMesh())
480     Если (StaticMeshesSet.Contains(StaticMesh))
482       Вызывает StaticMeshesSet.Remove(StaticMesh)
484       Если (StaticMeshesSet.Num() == 0)
486         Выходит из ближайшего цикла или switch — break;
492 Объявляет — TArray<UObject*> ModifiedStaticMeshes;
494 Объявляет — TArray<UStaticMeshComponent*> CutawayStaticMeshes;
498 Если (StaticMeshesSet.Num() > 0)
500   Объявляет — TArray<UStaticMesh*> StaticMeshes = StaticMeshesSet.Array();
501   Объявляет — TArray<TArray<UStaticMeshComponent*>> ReferencingComponentsToUpdate;
502   Объявляет — TArray<FTransform> CutPlaneTransforms;
504   Вызывает ReferencingComponentsToUpdate.Init(TArray<UStaticMeshComponent*>(), StaticMeshes.Num())
507   Вызывает CutPlaneTransforms.Init(FTransform(), StaticMeshes.Num())
509   Цикл — for (TObjectIterator<UStaticMeshComponent> It; It; ++It)
511     Если (UStaticMesh* StaticMesh = It->GetStaticMesh())
513       Если (StaticMeshesSet.Contains(StaticMesh))
515         Объявляет — const int32 MeshIndex = StaticMeshes.Find(StaticMesh);
516         Вызывает check(MeshIndex != INDEX_NONE)
517         Вызывает ReferencingComponentsToUpdate[MeshIndex].Add(*It)
522   Вызывает PerformCutting(false, StaticMeshes, CutPlaneTransforms, ReferencingComponentsToUpdate, ModifiedStaticMeshes, CutawayStaticMeshes)
527 Если (StaticMeshComponents.Num() > 0)
529   Объявляет — TArray<UStaticMesh*> StaticMeshes;
530   Объявляет — TArray<TArray<UStaticMeshComponent*>> ReferencingComponentsToUpdate;
531   Объявляет — TArray<FTransform> CutPlaneTransforms;
533   Вызывает StaticMeshes.Reserve(StaticMeshComponents.Num())
534   Вызывает ReferencingComponentsToUpdate.Reserve(StaticMeshComponents.Num())
535   Вызывает CutPlaneTransforms.Reserve(StaticMeshComponents.Num())
537   Перебор — for (UStaticMeshComponent* Component : StaticMeshComponents)
539     Если (UStaticMesh* StaticMesh = Component->GetStaticMesh())
541       Вызывает StaticMeshes.Add(StaticMesh)
542       Вызывает ReferencingComponentsToUpdate.AddDefaulted_GetRef().Add(Component)
543       Вызывает CutPlaneTransforms.Add(Component->GetComponentTransform())
547   Вызывает PerformCutting(true, StaticMeshes, CutPlaneTransforms, ReferencingComponentsToUpdate, ModifiedStaticMeshes, CutawayStaticMeshes)
551 Объявляет — TSet<UObject*> ActorsToRemove;
552 Перебор — for (UStaticMeshComponent* CutoffComponent : CutawayStaticMeshes)
554   Если (AActor* Owner = CutoffComponent->GetOwner())
556     Объявляет — TInlineComponentArray<UStaticMeshComponent*> ComponentArray;
557     Вызывает Owner->GetComponents(ComponentArray, true)
559     Объявляет — bool bMeshActorIsValid = false;
561     Перебор — for(UStaticMeshComponent* MeshComponent : ComponentArray)
563       Если (!MeshComponent || MeshComponent == CutoffComponent)
565         Переходит к следующей итерации — continue;
568       Если (MeshComponent->GetStaticMesh() && MeshComponent->GetStaticMesh()->GetSourceModels().Num() > 0)
570         Записывает в bMeshActorIsValid значение true
571         Выходит из ближайшего цикла или switch — break;
575     Если (!bMeshActorIsValid)
577       Вызывает ActorsToRemove.Add(Owner)
579     Иначе
581       Вызывает CutoffComponent->DestroyComponent()
586 Вызывает DeleteObjects(ActorsToRemove.Array())
588 Если (ModifiedStaticMeshes.Num() > 0)
590   Вызывает AssetsModified(MoveTemp(ModifiedStaticMeshes))
```

<a id="sym-241726"></a>

## UDataprepPlaneCutOperation::OnExecution_Implementation::__anon0731738f0502

Plugins/Experimental/Enterprise/DataprepGeometryOperations/Source/Private/DataprepGeometryOperations.cpp, строка 447 · function

```
UDataprepPlaneCutOperation::OnExecution_Implementation::__anon0731738f0502(FText Text)
```

Лямбда AST · строки 447–447

```
447 Захват лямбды — [&]
447 Вызывает this->LogInfo(Text)
```

<a id="sym-241727"></a>

## UDataprepPlaneCutOperation::CutStaticMesh

Plugins/Experimental/Enterprise/DataprepGeometryOperations/Source/Private/DataprepGeometryOperations.cpp, строка 594 · function

```
TUniquePtr<FDynamicMesh3> UDataprepPlaneCutOperation::CutStaticMesh(const FTransform & InTransform,const UStaticMesh * InStaticMesh)
```

AST · строки 594–616

```
596 Объявляет — const FMeshDescription* MeshDescription = InStaticMesh->GetMeshDescription(0);
598 Объявляет — TSharedPtr<FDynamicMesh3, ESPMode::ThreadSafe> OriginalMesh = MakeShared<FDynamicMesh3, ESPMode::ThreadSafe>();
599 Объявляет — FMeshDescriptionToDynamicMesh MeshDescriptionToDynamicMesh;
600 Вызывает MeshDescriptionToDynamicMesh.Convert(MeshDescription, *OriginalMesh)
602 Вызывает OriginalMesh->EnableAttributes()
603 Объявляет — UE::Geometry::TDynamicMeshScalarTriangleAttribute<int>* SubObjectIDs = new UE::Geometry::TDynamicMeshScalarTriangleAttribute<int>(OriginalMesh.Get());
604 Вызывает SubObjectIDs->Initialize(0)
605 Вызывает OriginalMesh->Attributes()->AttachAttribute(UE::Geometry::FPlaneCutOp::ObjectIndexAttribute, SubObjectIDs)
608 Объявляет — const float MeshUVScaleFactor = 1.0 / OriginalMesh->GetBounds().MaxDim();
610 Объявляет — TUniquePtr<UE::Geometry::FDynamicMeshOperator> CutOp = MakeNewOperator(InTransform, OriginalMesh, MeshUVScaleFactor);
612 Объявляет — FProgressCancel Progress;
613 Вызывает CutOp->CalculateResult(&Progress)
615 Возвращает CutOp->ExtractResult()
```

<a id="sym-241728"></a>

## UDataprepPlaneCutOperation::PerformCutting

Plugins/Experimental/Enterprise/DataprepGeometryOperations/Source/Private/DataprepGeometryOperations.cpp, строка 618 · function

```
void UDataprepPlaneCutOperation::PerformCutting(bool bKeepOriginalMesh,TArray<UStaticMesh * > & InStaticMeshes,const TArray<FTransform> & InCutPlaneTransforms,TArray<TArray<UStaticMeshComponent * >> & InReferencingComponentsToUpdate,TArray<UObject * > & OutModifiedStaticMeshes,TArray<UStaticMeshComponent * > & OutCutawayMeshes)
```

AST · строки 618–831

```
626 Объявляет — TArray<TUniquePtr<FDynamicMesh3>> Results;
627 Вызывает Results.SetNum(InStaticMeshes.Num())
629 Вызывает ParallelFor( Results.Num(), [this, &Results, &InCutPlaneTransforms, &InStaticMeshes](int32 Index) { Results[Index] = CutStaticMesh(InCutPlaneTransforms[Index], InStaticMeshes[Index]); })
634 Объявляет — TArray<TArray<TUniquePtr<FDynamicMesh3>>> AllSplitMeshes;
635 Вызывает AllSplitMeshes.SetNum(InStaticMeshes.Num())
637 Цикл — for (int OrigMeshIdx = 0; OrigMeshIdx < InStaticMeshes.Num(); OrigMeshIdx++)
639   Объявляет — FDynamicMesh3* UseMesh = Results[OrigMeshIdx].Get();
640   Вызывает check(UseMesh != nullptr)
643   Если (UseMesh->TriangleCount() == 0)
645     Объявляет — TArray<UStaticMeshComponent*>& ComponentsToUpdate = InReferencingComponentsToUpdate[OrigMeshIdx];
647     Перебор — for (UStaticMeshComponent* Component : ComponentsToUpdate)
649       Вызывает Component->SetStaticMesh(nullptr)
650       Вызывает Component->MarkRenderStateDirty()
651       Вызывает OutCutawayMeshes.Add(Component)
653     Переходит к следующей итерации — continue;
656   Объявляет — UStaticMesh* StaticMesh = InStaticMeshes[OrigMeshIdx];
658   Если (bExportSeparatePieces)
662     Объявляет — UE::Geometry::TDynamicMeshScalarTriangleAttribute<int>* SubMeshIDs = static_cast<UE::Geometry::TDynamicMeshScalarTriangleAttribute<int>*>(UseMesh->Attributes()->GetAttachedAttribute( UE::Geometry::FPlaneCutOp::ObjectIndexAttribute));
665     Объявляет — TArray<TUniquePtr<UE::Geometry::FDynamicMesh3>>& SplitMeshes = AllSplitMeshes[OrigMeshIdx];
666     Объявляет — bool bWasSplit = UE::Geometry::FDynamicMeshEditor::SplitMesh(UseMesh, SplitMeshes, false, [SubMeshIDs](int TID) { return SubMeshIDs->GetValue(TID); });
670     Если (bWasSplit)
673       Если (!ensure(SplitMeshes.Num() > 0))
675         Переходит к следующей итерации — continue;
678       Если (SplitMeshes.Num() > 1)
680         Объявляет — TArray<UStaticMeshComponent*>& ComponentsToUpdate = InReferencingComponentsToUpdate[OrigMeshIdx];
682         Перебор — for (UStaticMeshComponent* ComponentTarget : ComponentsToUpdate)
685           Объявляет — TArray<UMaterialInterface*> Materials;
686           Цикл — for (int MaterialIdx = 0, NumMaterials = ComponentTarget->GetNumMaterials(); MaterialIdx < StaticMesh->GetStaticMaterials().Num(); MaterialIdx++)
688             Вызывает Materials.Add(ComponentTarget->GetMaterial(MaterialIdx))
692           Цикл — for (int AddMeshIdx = 1; AddMeshIdx < SplitMeshes.Num(); AddMeshIdx++)
694             Объявляет — FTransform Transform = ComponentTarget->GetComponentTransform();
696             Объявляет — FDynamicMesh3* Mesh = SplitMeshes[AddMeshIdx].Get();
698             Объявляет — TUniquePtr<FMeshDescription> MeshDescription = MakeUnique<FMeshDescription>();
699             Объявляет — FStaticMeshAttributes Attributes(*MeshDescription);
700             Вызывает Attributes.Register()
702             Объявляет — FDynamicMeshToMeshDescription Converter;
703             Вызывает Converter.Convert(Mesh, *MeshDescription)
706             Объявляет — AStaticMeshActor* NewActor = Cast<AStaticMeshActor>(CreateActor(AStaticMeshActor::StaticClass(), FString()));
707             Вызывает check(NewActor)
709             Объявляет — AActor* OriginalActor = ComponentTarget->GetOwner<AActor>();
710             Вызывает check(OriginalActor)
712             Вызывает NewActor->SetActorLabel(OriginalActor->GetActorLabel() + "_Below")
714             Объявляет — const FString NewMeshName = StaticMesh->GetName() + "_Below";
717             Объявляет — UStaticMeshComponent* NewMeshComponent = FinalizeStaticMeshActor(NewActor, NewMeshName, MeshDescription.Get(), Materials.Num(), StaticMesh);
719             Вызывает NewMeshComponent->SetMobility(ComponentTarget->Mobility)
720             Вызывает NewMeshComponent->SetVisibility(ComponentTarget->IsVisible())
721             Записывает в NewMeshComponent->ComponentTags значение ComponentTarget->ComponentTags
724             Если (ComponentTarget->GetClass()->ImplementsInterface(UInterface_AssetUserData::StaticClass()) && NewMeshComponent->GetClass()->ImplementsInterface(UInterface_AssetUserData::StaticClass()))
727               Объявляет — IInterface_AssetUserData* OriginalAssetUserDataInterface = Cast< IInterface_AssetUserData >(ComponentTarget);
728               Объявляет — IInterface_AssetUserData* NewAssetUserDataInterface = Cast< IInterface_AssetUserData >(NewMeshComponent);
730               Если (OriginalAssetUserDataInterface && NewAssetUserDataInterface)
732                 Если (const TArray<UAssetUserData*>* UserDataArray = OriginalAssetUserDataInterface->GetAssetUserDataArray())
734                   Перебор — for ( UAssetUserData* UserData : *UserDataArray )
736                     Если (UserData)
738                       Объявляет — UObject* NewUserDataOuter = (UserData->GetOuter() == ComponentTarget) ? NewMeshComponent : UserData->GetOuter();
739                       Объявляет — UAssetUserData* NewUserData = DuplicateObject<UAssetUserData>(UserData, NewUserDataOuter);
740                       Вызывает NewAssetUserDataInterface->AddAssetUserData(NewUserData)
747             Записывает в NewActor->Tags значение OriginalActor->Tags
748             Записывает в NewActor->Layers значение OriginalActor->Layers
751             Объявляет — AActor* Parent = OriginalActor->GetAttachParentActor();
752             Если (Parent != nullptr)
754               Вызывает NewActor->AttachToActor(Parent, FAttachmentTransformRules::KeepWorldTransform)
758             Вызывает NewMeshComponent->SetWorldTransform((FTransform)Transform)
759             Цикл — for (int MatIdx = 0, NumMats = Materials.Num(); MatIdx < NumMats; MatIdx++)
761               Вызывает NewMeshComponent->SetMaterial(MatIdx, Materials[MatIdx])
766       Записывает в UseMesh значение SplitMeshes[0].Get()
770   Объявляет — FMeshDescription* MeshDescription = StaticMesh->GetMeshDescription(0);
772   Если (bKeepOriginalMesh)
776     Объявляет — EObjectFlags flags = EObjectFlags::RF_Public | EObjectFlags::RF_Standalone;
777     Объявляет — UStaticMesh* NewStaticMesh = Cast<UStaticMesh>(CreateAsset(UStaticMesh::StaticClass(), StaticMesh->GetName() + "_PlaneCut"));
780     Вызывает NewStaticMesh->SetNumSourceModels(1)
781     Записывает в NewStaticMesh->GetSourceModel(0).BuildSettings.bRecomputeNormals значение false
782     Записывает в NewStaticMesh->GetSourceModel(0).BuildSettings.bRecomputeTangents значение true
784     Записывает в MeshDescription значение NewStaticMesh->CreateMeshDescription(0)
786     Если (StaticMesh->GetBodySetup())
788       Если (NewStaticMesh->GetBodySetup() == nullptr)
790         Вызывает NewStaticMesh->CreateBodySetup()
793       Записывает в NewStaticMesh->GetBodySetup()->CollisionTraceFlag значение StaticMesh->GetBodySetup()->CollisionTraceFlag.GetValue()
796     Объявляет — const TArray<FStaticMaterial>& MeshMaterials = StaticMesh->GetStaticMaterials();
797     Перебор — for (const FStaticMaterial& Material : MeshMaterials)
799       Вызывает NewStaticMesh->GetStaticMaterials().Add(Material)
802     Перебор — for (UStaticMeshComponent* Component : InReferencingComponentsToUpdate[OrigMeshIdx])
804       Вызывает Component->SetStaticMesh(NewStaticMesh)
807     Записывает в StaticMesh значение NewStaticMesh
810   Объявляет — FDynamicMeshToMeshDescription DynamicMeshToMeshDescription;
813   Вызывает DynamicMeshToMeshDescription.Convert(UseMesh, *MeshDescription)
815   Объявляет — UStaticMesh::FCommitMeshDescriptionParams Params;
816   Записывает в Params.bMarkPackageDirty значение false
817   Записывает в Params.bUseHashAsGuid значение true
819   Вызывает StaticMesh->CommitMeshDescription(0, Params)
821   Перебор — for (UStaticMeshComponent* Component : InReferencingComponentsToUpdate[OrigMeshIdx])
823     Вызывает Component->MarkRenderStateDirty()
826   Если (!bKeepOriginalMesh)
828     Вызывает OutModifiedStaticMeshes.Add(StaticMesh)
```

<a id="sym-241729"></a>

## UDataprepPlaneCutOperation::PerformCutting::__anon0731738f0602

Plugins/Experimental/Enterprise/DataprepGeometryOperations/Source/Private/DataprepGeometryOperations.cpp, строка 630 · function

```
UDataprepPlaneCutOperation::PerformCutting::__anon0731738f0602(int32 Index)
```

Лямбда AST · строки 630–632

```
629 Захват лямбды — [this, &Results, &InCutPlaneTransforms, &InStaticMeshes]
631 Записывает в Results[Index] значение CutStaticMesh(InCutPlaneTransforms[Index], InStaticMeshes[Index])
```

<a id="sym-241730"></a>

## UDataprepPlaneCutOperation::PerformCutting::__anon0731738f0702

Plugins/Experimental/Enterprise/DataprepGeometryOperations/Source/Private/DataprepGeometryOperations.cpp, строка 667 · function

```
UDataprepPlaneCutOperation::PerformCutting::__anon0731738f0702(int TID)
```

Лямбда AST · строки 667–669

```
666 Захват лямбды — [SubMeshIDs]
668 Возвращает SubMeshIDs->GetValue(TID)
```

<a id="sym-241731"></a>

## UDataprepPlaneCutOperation::MakeNewOperator

Plugins/Experimental/Enterprise/DataprepGeometryOperations/Source/Private/DataprepGeometryOperations.cpp, строка 833 · function

```
TUniquePtr<UE::Geometry::FDynamicMeshOperator> UDataprepPlaneCutOperation::MakeNewOperator(const FTransform & InMeshLocalToWorld,TSharedPtr<UE::Geometry::FDynamicMesh3,ESPMode::ThreadSafe> InOriginalMesh,float InMeshUVScaleFactor)
```

AST · строки 833–884

```
838 Объявляет — TUniquePtr<UE::Geometry::FPlaneCutOp> CutOp = MakeUnique<UE::Geometry::FPlaneCutOp>();
839 Записывает в CutOp->bFillCutHole значение bFillCutHole
840 Записывает в CutOp->bFillSpans значение false
842 Объявляет — FTransform LocalToWorld = InMeshLocalToWorld;
843 Вызывает CutOp->SetTransform(LocalToWorld)
845 Объявляет — FVector LocalToWorldScale = LocalToWorld.GetScale3D();
846 Цикл — for (int i = 0; i < 3; i++)
848   Объявляет — float DimScale = FMathf::Abs(LocalToWorldScale[i]);
849   Объявляет — float Tolerance = KINDA_SMALL_NUMBER;
850   Если (DimScale < Tolerance)
852     Записывает в LocalToWorldScale[i] значение Tolerance * FMathf::SignNonZero(LocalToWorldScale[i])
857 Объявляет — const FTransform OrientPlane(FRotator::MakeFromEuler(CutPlaneNormalAngles));
858 Объявляет — FVector WorldNormal = OrientPlane.TransformVector(FVector::ZAxisVector);
860 Если (CutPlaneKeepSide == EPlaneCutKeepSide::Positive)
862   Обновляет WorldNormal операцией *= с -1
865 Вызывает LocalToWorld.SetScale3D(LocalToWorldScale)
866 Объявляет — FTransform WorldToLocal = LocalToWorld.Inverse();
867 Объявляет — FVector LocalOrigin = WorldToLocal.TransformPosition(CutPlaneOrigin);
868 Объявляет — UE::Geometry::FTransformSRT3d W2LForNormal(WorldToLocal);
869 Объявляет — FVector LocalNormal = (FVector)W2LForNormal.TransformNormal((FVector3d)WorldNormal);
870 Объявляет — FVector BackTransformed = LocalToWorld.TransformVector(LocalNormal);
871 Объявляет — float NormalScaleFactor = FVector::DotProduct(BackTransformed, WorldNormal);
872 Если (NormalScaleFactor >= FLT_MIN)
874   Записывает в NormalScaleFactor значение 1.0 / NormalScaleFactor
876 Записывает в CutOp->LocalPlaneOrigin значение (FVector3d)LocalOrigin
877 Записывает в CutOp->LocalPlaneNormal значение (FVector3d)LocalNormal
878 Записывает в CutOp->OriginalMesh значение InOriginalMesh
879 Записывает в CutOp->bKeepBothHalves значение (CutPlaneKeepSide == EPlaneCutKeepSide::Both)
880 Записывает в CutOp->CutPlaneLocalThickness значение SpacingBetweenHalves * NormalScaleFactor
881 Записывает в CutOp->UVScaleFactor значение InMeshUVScaleFactor
883 Возвращает CutOp
```

<a id="sym-241732"></a>

## UDataprepPlaneCutOperation::FinalizeStaticMeshActor

Plugins/Experimental/Enterprise/DataprepGeometryOperations/Source/Private/DataprepGeometryOperations.cpp, строка 886 · function

```
UStaticMeshComponent * UDataprepPlaneCutOperation::FinalizeStaticMeshActor(AStaticMeshActor * InActor,const FString & InMeshName,const FMeshDescription * InMeshDescription,int InNumMaterialSlots,const UStaticMesh * InOriginalMesh)
```

AST · строки 886–960

```
893 Вызывает check(InMeshDescription != nullptr)
896 Объявляет — EObjectFlags flags = EObjectFlags::RF_Public | EObjectFlags::RF_Standalone;
897 Объявляет — UStaticMesh* NewStaticMesh = Cast<UStaticMesh>(CreateAsset(UStaticMesh::StaticClass(), InMeshName));
900 Вызывает NewStaticMesh->SetNumSourceModels(1)
901 Записывает в NewStaticMesh->GetSourceModel(0).BuildSettings.bRecomputeNormals значение false
902 Записывает в NewStaticMesh->GetSourceModel(0).BuildSettings.bRecomputeTangents значение true
904 Вызывает NewStaticMesh->CreateMeshDescription(0, *InMeshDescription)
906 Если (InOriginalMesh->GetBodySetup())
908   Если (NewStaticMesh->GetBodySetup() == nullptr)
910     Вызывает NewStaticMesh->CreateBodySetup()
913   Записывает в NewStaticMesh->GetBodySetup()->CollisionTraceFlag значение InOriginalMesh->GetBodySetup()->CollisionTraceFlag.GetValue()
917 Объявляет — int AddMaterialCount = FMath::Max(1, InNumMaterialSlots);
918 Цикл — for (int MatIdx = 0; MatIdx < AddMaterialCount; MatIdx++)
920   Вызывает NewStaticMesh->GetStaticMaterials().Add(FStaticMaterial())
924 Вызывает NewStaticMesh->CommitMeshDescription(0)
926 Объявляет — UStaticMeshComponent* NewMeshComponent = nullptr;
931 Объявляет — AStaticMeshActor* StaticMeshActor = Cast<AStaticMeshActor>(InActor);
932 Если (StaticMeshActor != nullptr)
934   Записывает в NewMeshComponent значение StaticMeshActor->GetStaticMeshComponent()
936 Иначе
939   Записывает в NewMeshComponent значение NewObject<UStaticMeshComponent>(InActor)
940   Вызывает InActor->SetRootComponent(NewMeshComponent)
944 Вызывает NewMeshComponent->UnregisterComponent()
947 Вызывает NewMeshComponent->SetMobility(EComponentMobility::Movable)
948 Записывает в NewMeshComponent->bSelectable значение true
951 Вызывает NewMeshComponent->SetStaticMesh(NewStaticMesh)
954 Вызывает NewMeshComponent->RegisterComponent()
957 Вызывает NewMeshComponent->MarkRenderStateDirty()
959 Возвращает NewMeshComponent
```

<a id="sym-241733"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/Enterprise/DataprepGeometryOperations/Source/Private/DataprepGeometryOperations.h, строка 18 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogDataprepGeometryOperations,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-241734"></a>

## UDataprepRemeshOperation::GetCategory_Implementation

Plugins/Experimental/Enterprise/DataprepGeometryOperations/Source/Private/DataprepGeometryOperations.h, строка 67 · function

```
FText UDataprepRemeshOperation::GetCategory_Implementation() const
```

AST · строки 67–70

```
69 Возвращает FDataprepOperationCategories::MeshOperation
```

<a id="sym-241735"></a>

## UDataprepRemeshOperation::OnExecution_Implementation

Plugins/Experimental/Enterprise/DataprepGeometryOperations/Source/Private/DataprepGeometryOperations.h, строка 73 · prototype

```
void UDataprepRemeshOperation::OnExecution_Implementation(const FDataprepContext & InContext)
```

[Разбор связанной реализации](symbols-0242.md#sym-241717)

<a id="sym-241736"></a>

## UDataprepBakeTransformOperation::GetCategory_Implementation

Plugins/Experimental/Enterprise/DataprepGeometryOperations/Source/Private/DataprepGeometryOperations.h, строка 98 · function

```
FText UDataprepBakeTransformOperation::GetCategory_Implementation() const
```

AST · строки 98–101

```
100 Возвращает FDataprepOperationCategories::MeshOperation
```

<a id="sym-241737"></a>

## UDataprepBakeTransformOperation::OnExecution_Implementation

Plugins/Experimental/Enterprise/DataprepGeometryOperations/Source/Private/DataprepGeometryOperations.h, строка 104 · prototype

```
void UDataprepBakeTransformOperation::OnExecution_Implementation(const FDataprepContext & InContext)
```

[Разбор связанной реализации](symbols-0242.md#sym-241721)

<a id="sym-241738"></a>

## UDataprepWeldEdgesOperation::GetCategory_Implementation

Plugins/Experimental/Enterprise/DataprepGeometryOperations/Source/Private/DataprepGeometryOperations.h, строка 125 · function

```
FText UDataprepWeldEdgesOperation::GetCategory_Implementation() const
```

AST · строки 125–128

```
127 Возвращает FDataprepOperationCategories::MeshOperation
```

<a id="sym-241739"></a>

## UDataprepWeldEdgesOperation::OnExecution_Implementation

Plugins/Experimental/Enterprise/DataprepGeometryOperations/Source/Private/DataprepGeometryOperations.h, строка 131 · prototype

```
void UDataprepWeldEdgesOperation::OnExecution_Implementation(const FDataprepContext & InContext)
```

[Разбор связанной реализации](symbols-0242.md#sym-241723)

<a id="sym-241740"></a>

## UDataprepSimplifyMeshOperation::GetCategory_Implementation

Plugins/Experimental/Enterprise/DataprepGeometryOperations/Source/Private/DataprepGeometryOperations.h, строка 164 · function

```
FText UDataprepSimplifyMeshOperation::GetCategory_Implementation() const
```

AST · строки 164–167

```
166 Возвращает FDataprepOperationCategories::MeshOperation
```

<a id="sym-241741"></a>

## UDataprepSimplifyMeshOperation::OnExecution_Implementation

Plugins/Experimental/Enterprise/DataprepGeometryOperations/Source/Private/DataprepGeometryOperations.h, строка 170 · prototype

```
void UDataprepSimplifyMeshOperation::OnExecution_Implementation(const FDataprepContext & InContext)
```

[Разбор связанной реализации](symbols-0242.md#sym-241719)

<a id="sym-241742"></a>

## UDataprepPlaneCutOperation::UDataprepPlaneCutOperation

Plugins/Experimental/Enterprise/DataprepGeometryOperations/Source/Private/DataprepGeometryOperations.h, строка 189 · function

```
UDataprepPlaneCutOperation::UDataprepPlaneCutOperation()
```

AST · строки 189–197

```
191 Записывает в CutPlaneOrigin значение FVector(0, 0, 0)
192 Записывает в CutPlaneKeepSide значение EPlaneCutKeepSide::Positive
193 Записывает в CutPlaneNormalAngles значение FVector(0.0f, 0.0f, 0.0f)
194 Записывает в SpacingBetweenHalves значение 1.0f
195 Записывает в bFillCutHole значение false
196 Записывает в bExportSeparatePieces значение true
```

<a id="sym-241743"></a>

## UDataprepPlaneCutOperation::GetCategory_Implementation

Plugins/Experimental/Enterprise/DataprepGeometryOperations/Source/Private/DataprepGeometryOperations.h, строка 227 · function

```
FText UDataprepPlaneCutOperation::GetCategory_Implementation() const
```

AST · строки 227–230

```
229 Возвращает FDataprepOperationCategories::MeshOperation
```

<a id="sym-241744"></a>

## UDataprepPlaneCutOperation::OnExecution_Implementation

Plugins/Experimental/Enterprise/DataprepGeometryOperations/Source/Private/DataprepGeometryOperations.h, строка 233 · prototype

```
void UDataprepPlaneCutOperation::OnExecution_Implementation(const FDataprepContext & InContext)
```

[Разбор связанной реализации](symbols-0242.md#sym-241725)

<a id="sym-241745"></a>

## UDataprepPlaneCutOperation::FinalizeStaticMeshActor

Plugins/Experimental/Enterprise/DataprepGeometryOperations/Source/Private/DataprepGeometryOperations.h, строка 242 · prototype

```
UStaticMeshComponent * UDataprepPlaneCutOperation::FinalizeStaticMeshActor(AStaticMeshActor * InActor,const FString & InMeshName,const FMeshDescription * InMeshDescription,int InNumMaterialSlots,const UStaticMesh * InOriginalMesh)
```

[Разбор связанной реализации](symbols-0242.md#sym-241732)

Комментарий исходника

```
Create new mesh component and assign new static mesh to it, and then add it to the Actor.
If Actor is a AStaticMeshActor instance, then the new mesh component will be it's existing StaticMeshComponent, and we will assign the new static mesh to it.
Otherwise, we create new StaticMeshComponent, assign NewStaticMesh, and set it as the Root Component of the Actor
```

<a id="sym-241746"></a>

## UDataprepPlaneCutOperation::CutStaticMesh

Plugins/Experimental/Enterprise/DataprepGeometryOperations/Source/Private/DataprepGeometryOperations.h, строка 249 · prototype

```
TUniquePtr<FDynamicMesh3> UDataprepPlaneCutOperation::CutStaticMesh(const FTransform & InTransform,const UStaticMesh * InStaticMesh)
```

[Разбор связанной реализации](symbols-0242.md#sym-241727)

<a id="sym-241747"></a>

## UDataprepPlaneCutOperation::PerformCutting

Plugins/Experimental/Enterprise/DataprepGeometryOperations/Source/Private/DataprepGeometryOperations.h, строка 253 · prototype

```
void UDataprepPlaneCutOperation::PerformCutting(bool bKeepOriginalMesh,TArray<UStaticMesh * > & InStaticMeshes,const TArray<FTransform> & InCutPlaneTransforms,TArray<TArray<UStaticMeshComponent * >> & InReferencingComponentsToUpdate,TArray<UObject * > & OutModifiedStaticMeshes,TArray<UStaticMeshComponent * > & OutCutawayMeshes)
```

[Разбор связанной реализации](symbols-0242.md#sym-241728)

<a id="sym-241748"></a>

## UDataprepPlaneCutOperation::MakeNewOperator

Plugins/Experimental/Enterprise/DataprepGeometryOperations/Source/Private/DataprepGeometryOperations.h, строка 262 · prototype

```
TUniquePtr<UE::Geometry::FDynamicMeshOperator> UDataprepPlaneCutOperation::MakeNewOperator(const FTransform & InMeshLocalToWorld,TSharedPtr<UE::Geometry::FDynamicMesh3,ESPMode::ThreadSafe> InOriginalMesh,float InMeshUVScaleFactor)
```

[Разбор связанной реализации](symbols-0242.md#sym-241731)

Комментарий исходника

```
Borrowed from UPlaneCutOperatorFactory::MakeNewOperator
```

<a id="sym-241749"></a>

## FDataprepGeometryOperationsModule::StartupModule

Plugins/Experimental/Enterprise/DataprepGeometryOperations/Source/Private/DataprepGeometryOperationsModule.cpp, строка 9 · function

```
void FDataprepGeometryOperationsModule::StartupModule()
```

AST · строки 9–11

```
10 Пустое тело функции.
```

<a id="sym-241750"></a>

## FDataprepGeometryOperationsModule::ShutdownModule

Plugins/Experimental/Enterprise/DataprepGeometryOperations/Source/Private/DataprepGeometryOperationsModule.cpp, строка 13 · function

```
void FDataprepGeometryOperationsModule::ShutdownModule()
```

AST · строки 13–15

```
14 Пустое тело функции.
```

<a id="sym-241751"></a>

## DataprepGeometryOperationsUtils::FindOverlappingActors

Plugins/Experimental/Enterprise/DataprepGeometryOperations/Source/Private/DataprepGeometrySelectionTransforms.cpp, строка 29 · function

```
void DataprepGeometryOperationsUtils::FindOverlappingActors(const TArray<AActor * > & InActorsToTest,const TArray<AActor * > & InActorsToTestAgainst,TArray<AActor * > & OutOverlappingActors,float InJacketingAccuracy,bool InCheckOverlapping)
```

AST · строки 29–386

```
31 Если ( InActorsToTestAgainst.Num() == 0 || InActorsToTest.Num() == 0 )
33   Вызывает UE_LOGF( LogDataprepGeometryOperations, Warning, "FindOverlappingActors: No actors to process. Aborting..." )
34   Завершает вызов без значения
37 Объявляет — TFunction<void(const TArray<AActor*>&, TArray<UStaticMeshComponent*>&, TMap<AActor*, int32>*)> GetActorsComponents = []( const TArray<AActor*>& InActors, TArray<UStaticMeshComponent*>& OutComponents, TMap<AActor*, int32>* OutActorComponentCounts ) { for( AActor* Actor : InActors ) { if( Actor == nullptr ) { continue; } int32 ComponentCount = 0; for( UActorComponent* Component : Actor->GetComponents() ) { if( UStaticMeshComponent* StaticMeshComponent = Cast<UStaticMeshComponent>(Component) ) { if( StaticMeshComponent->GetStaticMesh() == nullptr ) { continue; } ComponentCount++; OutComponents.Add( StaticMeshComponent ); if( OutActorComponentCounts ) { (*OutActorComponentCounts)[Actor] = ComponentCount; } } } } };
68 Объявляет — TFunction<FMeshDescription*(UStaticMeshComponent*)> BakeMeshDescription = [](UStaticMeshComponent* InStaticMeshComponent) -> FMeshDescription* { UStaticMesh* StaticMesh = InStaticMeshComponent->GetStaticMesh(); if (StaticMesh == nullptr) { return nullptr; } // FMeshMergeData will release the allocated MeshDescription... FMeshDescription* MeshDescriptionOriginal = StaticMesh->GetMeshDescription(0); FMeshDescription* MeshDescription = new FMeshDescription(); *MeshDescription = *MeshDescriptionOriginal; //Make sure all ID are from 0 to N FElementIDRemappings OutRemappings; MeshDescription->Compact(OutRemappings); const FTransform& ComponentToWorldTransform = InStaticMeshComponent->GetComponentTransform(); // Transform raw mesh vertex data by the Static Mesh Component's component to world transformation FStaticMeshOperations::ApplyTransform(*MeshDescription, ComponentToWorldTransform); return MeshDescription; };
92 Объявляет — TSet< AActor* > InsideVolumeActorsSet;
94 Ветка препроцессора — #if WITH_PROXYLOD
98   Объявляет — TArray<UStaticMeshComponent*> StaticMeshComponents;
100   Вызывает GetActorsComponents( InActorsToTestAgainst, StaticMeshComponents, nullptr )
102   Если (StaticMeshComponents.Num() == 0)
104     Вызывает UE_LOGF( LogDataprepGeometryOperations, Warning, "FindOverlappingActors: No meshes to create a volume from. Aborting..." )
105     Завершает вызов без значения
109   Объявляет — TArray<FMeshMergeData> Geometry;
111   Объявляет — TMap<UStaticMeshComponent*, FMeshDescription*> MeshDescriptions;
113   Перебор — for( UStaticMeshComponent* StaticMeshComponent : StaticMeshComponents )
115     Объявляет — FMeshDescription* MeshDescription = BakeMeshDescription( StaticMeshComponent );
118     Вызывает MeshDescriptions.Add(StaticMeshComponent, MeshDescription)
120     Объявляет — FMeshMergeData MergeData;
121     Записывает в MergeData.bIsClippingMesh значение false
122     Записывает в MergeData.SourceStaticMesh значение StaticMeshComponent->GetStaticMesh()
123     Записывает в MergeData.RawMesh значение MeshDescription
125     Вызывает Geometry.Add(MergeData)
128   Если (Geometry.Num() == 0)
130     Вызывает UE_LOGF( LogDataprepGeometryOperations, Warning, "FindOverlappingActors: No geometry to process. Aborting...")
131     Завершает вызов без значения
134   Объявляет — TUniquePtr<IProxyLODVolume> Volume(IProxyLODVolume::CreateSDFVolumeFromMeshArray(Geometry, InJacketingAccuracy));
135   Если (!Volume.IsValid())
137     Вызывает UE_LOGF( LogDataprepGeometryOperations, Error, "FindOverlappingActors: Voxelization of geometry failed. Aborting process..." )
138     Завершает вызов без значения
141   Объявляет — double HoleRadius = 0.5 * InJacketingAccuracy;
142   Объявляет — IProxyLODVolume::FVector3i VolumeBBoxSize = Volume->GetBBoxSize();
145   Объявляет — const double VoxelSize = Volume->GetVoxelSize();
146   Объявляет — int32 MinIndex = VolumeBBoxSize.MinIndex();
147   Объявляет — double BBoxMinorAxis = VolumeBBoxSize[MinIndex] * VoxelSize;
148   Если (HoleRadius > .5 * BBoxMinorAxis)
150     Записывает в HoleRadius значение .5 * BBoxMinorAxis
151     Вызывает UE_LOGF( LogDataprepGeometryOperations, Warning, "FindOverlappingActors: Merge distance %f too large, clamped to %f.", InJacketingAccuracy, float(2. * HoleRadius) )
157   Объявляет — const int32 MaxDilationSteps = 7;
159   Если (HoleRadius > 0.25 * VoxelSize && MaxDilationSteps > 0)
162     Вызывает Volume->CloseGaps(HoleRadius, MaxDilationSteps)
165   Вызывает InsideVolumeActorsSet.Reserve(Geometry.Num())
167   Объявляет — int32 OccludedComponentCount = 0;
170   Объявляет — float MaxDistance = -2.0f * InJacketingAccuracy;
172   Объявляет — TArray<UStaticMeshComponent*> ComponentsToTest;
174   Объявляет — TMap<AActor*, int32> ActorOccurences;
175   Вызывает ActorOccurences.Reserve(InActorsToTest.Num())
176   Перебор — for (AActor* Actor : InActorsToTest)
178     Вызывает ActorOccurences.Add(Actor, 0)
181   Вызывает GetActorsComponents(InActorsToTest, ComponentsToTest, &ActorOccurences)
183   Если ( ComponentsToTest.Num() == 0 )
185     Вызывает UE_LOGF(LogDataprepGeometryOperations, Warning, "FindOverlappingActors: No meshes to process. Aborting...")
186     Завершает вызов без значения
190   Объявляет — TArray<FMeshDescription*> TestedMeshDescriptions;
192   Перебор — for (UStaticMeshComponent* StaticMeshComponent : ComponentsToTest)
194     Объявляет — FVector Min, Max;
195     Вызывает StaticMeshComponent->GetLocalBounds(Min, Max)
197     Объявляет — bool bComponentInside = true;
200     Цикл — for (int32 i = 0; i < 8; i++)
202       Объявляет — FVector Corner = Min;
203       Если (i % 2)
205         Обновляет Corner.X операцией += с Max.X - Min.X
207       Если ((i / 2) % 2)
209         Обновляет Corner.Y операцией += с Max.Y - Min.Y
211       Если (i / 4)
213         Обновляет Corner.Z операцией += с Max.Z - Min.Z
215       Объявляет — const FTransform& ComponentTransform = StaticMeshComponent->GetComponentTransform();
216       Объявляет — const FVector WorldCorner = ComponentTransform.TransformPosition(Corner);
217       Объявляет — const float Value = Volume->QueryDistance(WorldCorner);
219       Если (Value > MaxDistance)
221         Записывает в bComponentInside значение false
222         Выходит из ближайшего цикла или switch — break;
227     Если (!bComponentInside)
229       Записывает в bComponentInside значение true
231       Объявляет — FMeshDescription* MeshDescription = BakeMeshDescription( StaticMeshComponent );
232       Вызывает TestedMeshDescriptions.Add(MeshDescription)
234       Объявляет — TVertexAttributesConstRef<FVector3f> VertexPositions = MeshDescription->VertexAttributes().GetAttributesRef<FVector3f>(MeshAttribute::Vertex::Position);
235       Перебор — for (FVertexID VertexID : MeshDescription->Vertices().GetElementIDs())
237         Если (Volume->QueryDistance((FVector)VertexPositions[VertexID]) > MaxDistance)
239           Записывает в bComponentInside значение false
240           Выходит из ближайшего цикла или switch — break;
245     Если (bComponentInside)
247       Операция — OccludedComponentCount++
249       Объявляет — AActor* Actor = StaticMeshComponent->GetOwner();
252       Объявляет — int32& ComponentCount = ActorOccurences[Actor];
253       Операция — --ComponentCount
256       Если (ComponentCount == 0)
258         Вызывает InsideVolumeActorsSet.Add(Actor)
264   Перебор — for (FMeshDescription* TempMeshDescription : TestedMeshDescriptions )
266     Операция — delete TempMeshDescription
270 Записывает в OutOverlappingActors значение InsideVolumeActorsSet.Array()
272 Если (!InCheckOverlapping)
274   Завершает вызов без значения
279 Объявляет — TArray<AActor*> ActorsNotInVolume;
281 Перебор — for (AActor* Actor : InActorsToTest)
283   Если (!InsideVolumeActorsSet.Contains(Actor))
285     Вызывает ActorsNotInVolume.Add(Actor)
289 Если (ActorsNotInVolume.Num() == 0)
291   Завершает вызов без значения
295 Объявляет — TArray<UStaticMeshComponent*> ComponentsToMerge;
297 Вызывает GetActorsComponents( InActorsToTestAgainst, ComponentsToMerge, nullptr )
299 Если ( ComponentsToMerge.Num() == 0 )
301   Вызывает UE_LOGF(LogDataprepGeometryOperations, Warning, "FindOverlappingActors: No meshes to process. Aborting...")
302   Завершает вызов без значения
305 Объявляет — TSet<UStaticMesh*> StaticMeshes;
306 Объявляет — TArray<UPrimitiveComponent*> PrimitiveComponentsToMerge;
307 Перебор — for(UStaticMeshComponent* StaticMeshComponent : ComponentsToMerge )
309   Вызывает PrimitiveComponentsToMerge.Add(StaticMeshComponent)
311   Если ( StaticMeshComponent->GetStaticMesh()->GetRenderData() == nullptr )
313     Вызывает StaticMeshes.Add( StaticMeshComponent->GetStaticMesh() )
317 Объявляет — DataprepOperationsLibraryUtil::FStaticMeshBuilder StaticMeshBuilder( StaticMeshes );
319 Объявляет — const IMeshMergeUtilities& MeshUtilities = FModuleManager::Get().LoadModuleChecked<IMeshMergeModule>( "MeshMergeUtilities" ).GetUtilities();
321 Объявляет — FMeshMergingSettings MergeSettings;
322 Объявляет — FVector MergedMeshWorldLocation;
323 Объявляет — TArray<UObject*> CreatedAssets;
324 Объявляет — const float ScreenAreaSize = TNumericLimits<float>::Max();
326 Вызывает MeshUtilities.MergeComponentsToStaticMesh( PrimitiveComponentsToMerge, nullptr, MergeSettings, nullptr, GetTransientPackage(), FString(), CreatedAssets, MergedMeshWorldLocation, ScreenAreaSize, true )
328 Объявляет — UStaticMesh* MergedMesh = nullptr;
329 Если ( !CreatedAssets.FindItemByClass( &MergedMesh ) )
331   Вызывает UE_LOGF(LogDataprepGeometryOperations, Error, "MergeStaticMeshActors failed. No mesh was created.")
332   Завершает вызов без значения
336 Вызывает FStaticMeshOperations::ApplyTransform( *MergedMesh->GetMeshDescription(0), FTransform(MergedMeshWorldLocation) )
339 Объявляет — FMeshDescriptionTriangleMeshAdapter MergedMeshAdapter( MergedMesh->GetMeshDescription(0) );
340 Объявляет — UE::Geometry::TMeshAABBTree3 <FMeshDescriptionTriangleMeshAdapter> MergedMeshTree(&MergedMeshAdapter);
342 Вызывает MergedMeshTree.Build()
344 Вызывает check( MergedMeshTree.IsValid(false) )
346 Операция — using FAxisAlignedBox3d = UE::Geometry::FAxisAlignedBox3d;
347 Объявляет — const FAxisAlignedBox3d MergedMeshBox = MergedMeshTree.GetBoundingBox();
349 Объявляет — TSet< AActor* > OverlappingActorSet;
350 Вызывает OverlappingActorSet.Reserve( ComponentsToMerge.Num() )
352 Объявляет — TArray<UStaticMeshComponent*> StaticMeshComponentsToTest;
353 Вызывает GetActorsComponents( ActorsNotInVolume, StaticMeshComponentsToTest, nullptr )
356 Перебор — for( UStaticMeshComponent* StaticMeshComponent : StaticMeshComponentsToTest )
358   Объявляет — const FAxisAlignedBox3d MeshBox( StaticMeshComponent->Bounds.GetBox() );
359   Объявляет — bool bOverlap = MeshBox.Intersects( MergedMeshBox );
361   Если ( bOverlap )
364     Записывает в bOverlap значение false
366     Если ( const UStaticMesh* Mesh = StaticMeshComponent->GetStaticMesh() )
368       Объявляет — const FMeshDescriptionTriangleMeshAdapter MeshAdapter( Mesh->GetMeshDescription(0) );
369       Объявляет — const FTransform& ComponentTransform = StaticMeshComponent->GetComponentTransform();
371       Записывает в bOverlap значение MergedMeshTree.TestIntersection( &MeshAdapter, FAxisAlignedBox3d::Empty(), [&ComponentTransform]( const FVector3d& InVert ) -> FVector3d { return ComponentTransform.TransformPosition( FVector( InVert.X, InVert.Y, InVert.Z ) ); })
376       Если ( bOverlap )
378         Объявляет — AActor* Actor = StaticMeshComponent->GetOwner();
379         Вызывает OverlappingActorSet.Add( Actor )
385 Вызывает OutOverlappingActors.Append( OverlappingActorSet.Array() )
```

<a id="sym-241752"></a>

## DataprepGeometryOperationsUtils::FindOverlappingActors::__anoncdf02d600102

Plugins/Experimental/Enterprise/DataprepGeometryOperations/Source/Private/DataprepGeometrySelectionTransforms.cpp, строка 39 · function

```
DataprepGeometryOperationsUtils::FindOverlappingActors::__anoncdf02d600102( const TArray<AActor*>& InActors, TArray<UStaticMeshComponent*>& OutComponents, TMap<AActor*, int32>* OutActorComponentCounts )
```

Лямбда AST · строки 39–66

```
38 Захват лямбды — []
40 Перебор — for( AActor* Actor : InActors )
42   Если ( Actor == nullptr )
44     Переходит к следующей итерации — continue;
47   Объявляет — int32 ComponentCount = 0;
48   Перебор — for( UActorComponent* Component : Actor->GetComponents() )
50     Если ( UStaticMeshComponent* StaticMeshComponent = Cast<UStaticMeshComponent>(Component) )
52       Если ( StaticMeshComponent->GetStaticMesh() == nullptr )
54         Переходит к следующей итерации — continue;
56       Операция — ComponentCount++
57       Вызывает OutComponents.Add( StaticMeshComponent )
59       Если ( OutActorComponentCounts )
61         Записывает в (*OutActorComponentCounts)[Actor] значение ComponentCount
```

<a id="sym-241753"></a>

## DataprepGeometryOperationsUtils::FindOverlappingActors::__anoncdf02d600202

Plugins/Experimental/Enterprise/DataprepGeometryOperations/Source/Private/DataprepGeometrySelectionTransforms.cpp, строка 69 · function

```
FMeshDescription * DataprepGeometryOperationsUtils::FindOverlappingActors::__anoncdf02d600202(UStaticMeshComponent* InStaticMeshComponent)
```

Лямбда AST · строки 69–90

```
68 Захват лямбды — []
70 Объявляет — UStaticMesh* StaticMesh = InStaticMeshComponent->GetStaticMesh();
71 Если (StaticMesh == nullptr)
73   Возвращает nullptr
77 Объявляет — FMeshDescription* MeshDescriptionOriginal = StaticMesh->GetMeshDescription(0);
78 Объявляет — FMeshDescription* MeshDescription = new FMeshDescription();
79 Записывает в *MeshDescription значение *MeshDescriptionOriginal
81 Объявляет — FElementIDRemappings OutRemappings;
82 Вызывает MeshDescription->Compact(OutRemappings)
84 Объявляет — const FTransform& ComponentToWorldTransform = InStaticMeshComponent->GetComponentTransform();
87 Вызывает FStaticMeshOperations::ApplyTransform(*MeshDescription, ComponentToWorldTransform)
89 Возвращает MeshDescription
```

<a id="sym-241754"></a>

## DataprepGeometryOperationsUtils::FindOverlappingActors::__anoncdf02d600302

Plugins/Experimental/Enterprise/DataprepGeometryOperations/Source/Private/DataprepGeometrySelectionTransforms.cpp, строка 372 · function

```
FVector3d DataprepGeometryOperationsUtils::FindOverlappingActors::__anoncdf02d600302( const FVector3d& InVert )
```

Лямбда AST · строки 372–374

```
371 Захват лямбды — [&ComponentTransform]
373 Возвращает ComponentTransform.TransformPosition( FVector( InVert.X, InVert.Y, InVert.Z ) )
```

<a id="sym-241755"></a>

## UDataprepOverlappingActorsSelectionTransform::OnExecution_Implementation

Plugins/Experimental/Enterprise/DataprepGeometryOperations/Source/Private/DataprepGeometrySelectionTransforms.cpp, строка 389 · function

```
void UDataprepOverlappingActorsSelectionTransform::OnExecution_Implementation(const TArray<UObject * > & InObjects,TArray<UObject * > & OutObjects)
```

AST · строки 389–446

```
391 Объявляет — TSet<AActor*> TargetActors;
392 Объявляет — UWorld* World = nullptr;
394 Перебор — for (UObject* Object : InObjects)
396   Если (!ensure(Object) || !IsValidChecked(Object))
398     Переходит к следующей итерации — continue;
401   Если (AActor* Actor = Cast< AActor >(Object))
403     Если (World == nullptr)
405       Записывает в World значение Actor->GetWorld()
407     Вызывает TargetActors.Add(Actor)
411 Если (World == nullptr || TargetActors.Num() == 0)
413   Завершает вызов без значения
416 Объявляет — TArray<AActor*> WorldActors;
419 Перебор — for (ULevel* Level : World->GetLevels())
421   Перебор — for (AActor* Actor : Level->Actors)
423     Если (Actor)
426       Если (TargetActors.Contains(Actor) || !IsValidChecked(Actor) || Actor->IsUnreachable())
428         Переходит к следующей итерации — continue;
430       Вызывает WorldActors.Add(Actor)
436 Объявляет — TArray<AActor*> OverlappingActors;
438 Вызывает DataprepGeometryOperationsUtils::FindOverlappingActors(WorldActors, TargetActors.Array(), OverlappingActors, JacketingAccuracy, bSelectOverlapping )
440 Вызывает OutObjects.Append(OverlappingActors)
442 Если ( bOutputCanIncludeInput )
444   Вызывает OutObjects.Append( TargetActors.Array() )
```

<a id="sym-241756"></a>

## UDataprepOverlappingActorsSelectionTransform::OnExecution_Implementation

Plugins/Experimental/Enterprise/DataprepGeometryOperations/Source/Private/DataprepGeometrySelectionTransforms.h, строка 23 · prototype

```
void UDataprepOverlappingActorsSelectionTransform::OnExecution_Implementation(const TArray<UObject * > & InObjects,TArray<UObject * > & OutObjects)
```

[Разбор связанной реализации](symbols-0242.md#sym-241755)

<a id="sym-241757"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Experimental/Enterprise/DataprepGeometryOperations/Source/Private/JacketingProcess.cpp, строка 30 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogJacketingProcess,Display,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-241758"></a>

## JacketingProcessUtils::ValidateVoxelSize

Plugins/Experimental/Enterprise/DataprepGeometryOperations/Source/Private/JacketingProcess.cpp, строка 41 · function

```
float JacketingProcessUtils::ValidateVoxelSize(float InAccuracy,const TArray<UStaticMeshComponent * > & StaticMeshComponents)
```

AST · строки 41–71

```
43 Объявляет — const uint64 EmpiricalReasonableVoxelCount = 1073741824;
45 Объявляет — float OutAccuracy = InAccuracy;
47 Объявляет — double TotalVolume = 0;
48 Перебор — for (UStaticMeshComponent* StaticMeshComponent : StaticMeshComponents)
50   Объявляет — const FVector Scale = StaticMeshComponent->GetComponentTransform().GetScale3D();
51   Объявляет — FVector ComponentExtent = StaticMeshComponent->GetStaticMesh()->GetBoundingBox().GetExtent() * Scale;
54   Записывает в ComponentExtent значение ComponentExtent.ComponentMax(FVector(InAccuracy))
55   Обновляет TotalVolume операцией += с (double)ComponentExtent[0] * (double)ComponentExtent[1] * (double)ComponentExtent[2]
58 Объявляет — const uint64 MaxGuestimatedVoxelCount = (uint64) (TotalVolume / (InAccuracy*InAccuracy*InAccuracy));
60 Если (MaxGuestimatedVoxelCount > EmpiricalReasonableVoxelCount)
64   Записывает в OutAccuracy значение FMath::Pow(TotalVolume / (double)EmpiricalReasonableVoxelCount, 1.0/3.0)
67   Вызывает UE_LOGF(LogJacketingProcess, Warning, "AssemblyJacketing: Voxel precision of %.5f too small. Using %.5f instead.", InAccuracy, OutAccuracy)
70 Возвращает OutAccuracy
```

<a id="sym-241759"></a>

## FJacketingProcess::FindOverlappingActors

Plugins/Experimental/Enterprise/DataprepGeometryOperations/Source/Private/JacketingProcess.cpp, строка 76 · function

```
void FJacketingProcess::FindOverlappingActors(const TArray<AActor * > & InActorsToTest,const TArray<AActor * > & InActorsToTestAgainst,const FJacketingOptions * Options,TArray<AActor * > & OutOverlappingActors,bool bSilent)
```

Внешние ветви препроцессора по исходному тексту

```
#if WITH_PROXYLOD
```

AST · строки 76–295

```
78 Если (InActorsToTestAgainst.Num() == 0 || InActorsToTest.Num() == 0)
80   Вызывает UE_LOGF(LogJacketingProcess, Warning, "FindOverlappingActors: No actors to process. Aborting...")
81   Завершает вызов без значения
85 Объявляет — uint64 StartTime = FPlatformTime::Cycles64();
86 Объявляет — uint64 LastTime = FPlatformTime::Cycles64();
88 Объявляет — TFunction<void(const TArray<AActor*>&, TArray<UStaticMeshComponent*>&)> GetActorsComponents = [](const TArray<AActor*>& InActors, TArray<UStaticMeshComponent*>& OutComponents) { for (AActor* Actor : InActors) { if (Actor == nullptr) { continue; } for (UActorComponent* Component : Actor->GetComponents()) { if (UStaticMeshComponent* StaticMeshComponent = Cast<UStaticMeshComponent>(Component)) { if (StaticMeshComponent->GetStaticMesh() == nullptr) { continue; } OutComponents.Add(StaticMeshComponent); } } } };
111 Объявляет — TArray<UStaticMeshComponent*> BuildVolumeComponents;
113 Вызывает GetActorsComponents(InActorsToTestAgainst, BuildVolumeComponents)
115 Если (BuildVolumeComponents.Num() == 0)
117   Вызывает UE_LOGF(LogJacketingProcess, Warning, "FindOverlappingActors: No meshes to process. Aborting...")
118   Завершает вызов без значения
122 Объявляет — TArray<FMeshMergeData> Geometry;
124 Перебор — for (UStaticMeshComponent* StaticMeshComponent : BuildVolumeComponents)
126   Объявляет — UStaticMesh* StaticMesh = StaticMeshComponent->GetStaticMesh();
127   Если (StaticMesh == nullptr)
129     Переходит к следующей итерации — continue;
133   Объявляет — FMeshDescription* MeshDescriptionOriginal = StaticMesh->GetMeshDescription(0);
134   Объявляет — FMeshDescription* MeshDescription = new FMeshDescription();
135   Записывает в *MeshDescription значение *MeshDescriptionOriginal
137   Объявляет — FElementIDRemappings OutRemappings;
138   Вызывает MeshDescription->Compact(OutRemappings)
140   Объявляет — const FTransform& ComponentToWorldTransform = StaticMeshComponent->GetComponentTransform();
143   Вызывает FStaticMeshOperations::ApplyTransform(*MeshDescription, ComponentToWorldTransform)
146   Объявляет — FMeshMergeData MergeData;
147   Записывает в MergeData.bIsClippingMesh значение false
148   Записывает в MergeData.SourceStaticMesh значение StaticMesh
149   Записывает в MergeData.RawMesh значение MeshDescription
151   Вызывает Geometry.Add(MergeData)
154 Если (Geometry.Num() == 0)
156   Вызывает UE_LOGF(LogJacketingProcess, Warning, "FindOverlappingActors: No geometry to process. Aborting...")
157   Завершает вызов без значения
160 Объявляет — const float Accuracy = JacketingProcessUtils::ValidateVoxelSize(Options->Accuracy, BuildVolumeComponents);
162 Объявляет — TSharedPtr<FScopedSlowTask> Progress;
163 Объявляет — const float Voxelization = 40.f;
164 Объявляет — const float GapFilling = 20.f;
165 Объявляет — const float MeshTesting = 38.f;
167 Если (!bSilent)
169   Записывает в Progress значение TSharedPtr<FScopedSlowTask>(new FScopedSlowTask(100.0f, LOCTEXT("StartWork", "Occlusion culling ..."), true, *GWarn))
170   Вызывает Progress->MakeDialog(true)
171   Вызывает Progress->EnterProgressFrame(1.f, FText::FromString(TEXT("Analyzing meshes ...")))
174 Если (Progress.IsValid())
176   Вызывает Progress->EnterProgressFrame(Voxelization, FText::FromString(TEXT("Creating Voxelization ...")))
179 Объявляет — TUniquePtr<IProxyLODVolume> Volume(IProxyLODVolume::CreateSDFVolumeFromMeshArray(Geometry, Accuracy));
180 Если (!Volume.IsValid())
182   Вызывает UE_LOGF(LogJacketingProcess, Error, "FindOverlappingActors: Voxelization of geometry failed. Aborting process...")
183   Завершает вызов без значения
187 Вызывает Geometry.Empty()
189 Если (Progress.IsValid())
191   Вызывает Progress->EnterProgressFrame(GapFilling, FText::FromString(TEXT("Closing gaps ...")))
194 Объявляет — double IntermediateTime = FPlatformTime::ToSeconds64(FPlatformTime::Cycles64() - LastTime);
195 Вызывает UE_LOGF(LogJacketingProcess, Log, "FindOverlappingActors: Creation of volume took %.3f s.", IntermediateTime)
196 Записывает в LastTime значение FPlatformTime::Cycles64()
198 Объявляет — double HoleRadius = 0.5 * Options->MergeDistance;
199 Объявляет — IProxyLODVolume::FVector3i VolumeBBoxSize = Volume->GetBBoxSize();
202 Объявляет — const double VoxelSize = Volume->GetVoxelSize();
203 Объявляет — int32 MinIndex = VolumeBBoxSize.MinIndex();
204 Объявляет — double BBoxMinorAxis = VolumeBBoxSize[MinIndex] * VoxelSize;
205 Если (HoleRadius > 0.5 * BBoxMinorAxis)
207   Записывает в HoleRadius значение 0.5 * BBoxMinorAxis
208   Вызывает UE_LOGF(LogJacketingProcess, Warning, "OverlappingActors: Merge distance %f too large, clamped to %f.", Options->MergeDistance, float(2. * HoleRadius))
214 Объявляет — const int32 MaxDilationSteps = 7;
216 Записывает в LastTime значение FPlatformTime::Cycles64()
218 Если (HoleRadius > 0.25 * VoxelSize && MaxDilationSteps > 0)
221   Вызывает Volume->CloseGaps(HoleRadius, MaxDilationSteps)
224 Записывает в IntermediateTime значение FPlatformTime::ToSeconds64(FPlatformTime::Cycles64() - LastTime)
225 Вызывает UE_LOGF(LogJacketingProcess, Log, "FindOverlappingActors: Closure of gaps took %.3f s.", IntermediateTime)
226 Записывает в LastTime значение FPlatformTime::Cycles64()
228 Объявляет — TSet< AActor* > OverlappingActorSet;
229 Вызывает OverlappingActorSet.Reserve(Geometry.Num())
232 Объявляет — const float MaxDistance = -1.99f * Accuracy;
234 Объявляет — TArray<UStaticMeshComponent*> StaticMeshComponentsToTest;
236 Вызывает GetActorsComponents(InActorsToTest, StaticMeshComponentsToTest)
238 Объявляет — float ProcessingStep = MeshTesting / (float)StaticMeshComponentsToTest.Num();
241 Объявляет — FBox VolumeBoundingBox( EForceInit::ForceInit );
243 Перебор — for (AActor* VolumeActor : InActorsToTestAgainst)
245   Обновляет VolumeBoundingBox операцией += с VolumeActor->GetComponentsBoundingBox()
249 Перебор — for (UStaticMeshComponent* StaticMeshComponent : StaticMeshComponentsToTest)
251   Если (Progress.IsValid())
253     Вызывает Progress->EnterProgressFrame(ProcessingStep, FText::FromString(TEXT("Checking inclusion of meshes ...")))
256   Объявляет — const FBox OverlapBox = VolumeBoundingBox.Overlap( StaticMeshComponent->Bounds.GetBox() );
258   Объявляет — bool bComponentInside = (OverlapBox.GetVolume() > 0);
262   Если (bComponentInside)
264     Записывает в bComponentInside значение false
266     Объявляет — const FMeshDescription* MeshDescription = StaticMeshComponent->GetStaticMesh()->GetMeshDescription(0);
267     Объявляет — const FTransform& ComponentTransform = StaticMeshComponent->GetComponentTransform();
268     Объявляет — TVertexAttributesConstRef<FVector3f> VertexPositions = MeshDescription->VertexAttributes().GetAttributesRef<FVector3f>(MeshAttribute::Vertex::Position);
270     Перебор — for (FVertexID VertexID : MeshDescription->Vertices().GetElementIDs())
272       Объявляет — const FVector WorldPosition = ComponentTransform.TransformPosition((FVector)VertexPositions[VertexID]);
273       Если (Volume->QueryDistance(WorldPosition) <= MaxDistance)
275         Записывает в bComponentInside значение true
276         Выходит из ближайшего цикла или switch — break;
281   Если (bComponentInside)
283     Объявляет — AActor* Actor = StaticMeshComponent->GetOwner();
284     Вызывает OverlappingActorSet.Add(Actor)
288 Объявляет — double ElapsedSeconds = FPlatformTime::ToSeconds64(FPlatformTime::Cycles64() - StartTime);
290 Объявляет — int32 ElapsedMin = int32(ElapsedSeconds / 60.0);
291 Обновляет ElapsedSeconds операцией -= с 60.0 * (double)ElapsedMin
292 Вызывает UE_LOGF(LogJacketingProcess, Log, "FindOverlappingActors: took %d min %.3f s. %d occluded actors out of %d", ElapsedMin, ElapsedSeconds, OverlappingActorSet.Num(), BuildVolumeComponents.Num())
294 Записывает в OutOverlappingActors значение OverlappingActorSet.Array()
```

<a id="sym-241760"></a>

## FJacketingProcess::FindOverlappingActors::__anon34c1c6dd0102

Plugins/Experimental/Enterprise/DataprepGeometryOperations/Source/Private/JacketingProcess.cpp, строка 89 · function

```
FJacketingProcess::FindOverlappingActors::__anon34c1c6dd0102(const TArray<AActor*>& InActors, TArray<UStaticMeshComponent*>& OutComponents)
```

Лямбда AST · строки 89–109

```
88 Захват лямбды — []
90 Перебор — for (AActor* Actor : InActors)
92   Если (Actor == nullptr)
94     Переходит к следующей итерации — continue;
97   Перебор — for (UActorComponent* Component : Actor->GetComponents())
99     Если (UStaticMeshComponent* StaticMeshComponent = Cast<UStaticMeshComponent>(Component))
101       Если (StaticMeshComponent->GetStaticMesh() == nullptr)
103         Переходит к следующей итерации — continue;
105       Вызывает OutComponents.Add(StaticMeshComponent)
```

<a id="sym-241761"></a>

## FJacketingProcess::ApplyJacketingOnMeshActors

Plugins/Experimental/Enterprise/DataprepGeometryOperations/Source/Private/JacketingProcess.cpp, строка 298 · function

```
void FJacketingProcess::ApplyJacketingOnMeshActors(const TArray<AActor * > & Actors,const FJacketingOptions * Options,TArray<AActor * > & OccludedActorArray,bool bSilent)
```

AST · строки 298–837

```
300 Если (Actors.Num() == 0)
302   Вызывает UE_LOGF(LogJacketingProcess, Warning, "AssemblyJacketing: No actors to process. Aborting...")
303   Завершает вызов без значения
309 Объявляет — uint64 StartTime = FPlatformTime::Cycles64();
310 Объявляет — uint64 LastTime = FPlatformTime::Cycles64();
312 Объявляет — TMap<AActor*, int32> ActorOccurences;
313 Вызывает ActorOccurences.Reserve(Actors.Num())
314 Перебор — for (AActor* Actor : Actors)
316   Вызывает ActorOccurences.Add(Actor, 0)
320 Объявляет — TArray<UStaticMeshComponent*> StaticMeshComponents;
321 Перебор — for (AActor* Actor : Actors)
323   Если (Actor == nullptr)
325     Переходит к следующей итерации — continue;
328   Объявляет — int32 ComponentCount = 0;
329   Перебор — for (UActorComponent* Component : Actor->GetComponents())
331     Если (UStaticMeshComponent* StaticMeshComponent = Cast<UStaticMeshComponent>(Component))
333       Если (StaticMeshComponent->GetStaticMesh() == nullptr)
335         Переходит к следующей итерации — continue;
337       Операция — ComponentCount++
338       Вызывает StaticMeshComponents.Add(StaticMeshComponent)
342   Записывает в ActorOccurences[Actor] значение ComponentCount
345 Если (StaticMeshComponents.Num() == 0)
347   Вызывает UE_LOGF(LogJacketingProcess, Warning, "AssemblyJacketing: No meshes to process. Aborting...")
348   Завершает вызов без значения
351 Объявляет — float Accuracy = JacketingProcessUtils::ValidateVoxelSize(Options->Accuracy, StaticMeshComponents);
353 Объявляет — TSharedPtr<FScopedSlowTask> Progress;
354 Объявляет — const float Voxelization = Options->Target == EJacketingTarget::Mesh ? 10.f : 40.f;
355 Объявляет — const float GapFilling = Options->Target == EJacketingTarget::Mesh ? 5.f : 20.f;
356 Объявляет — const float MeshTesting = Options->Target == EJacketingTarget::Mesh ? 10.f : 38.f;
357 Объявляет — const float VertexTesting = Options->Target == EJacketingTarget::Mesh ? 20.f : 0.f;
358 Объявляет — const float TriangleDeletion = Options->Target == EJacketingTarget::Mesh ? 20.f : 0.f;
359 Объявляет — const float MeshBuilding = Options->Target == EJacketingTarget::Mesh ? 33.f : 0.f;
360 Если (!bSilent)
362   Записывает в Progress значение TSharedPtr<FScopedSlowTask>(new FScopedSlowTask(100.0f, LOCTEXT("StartWork", "Occlusion culling ..."), true, *GWarn))
363   Вызывает Progress->MakeDialog(true)
364   Вызывает Progress->EnterProgressFrame(1.f, FText::FromString(TEXT("Analyzing meshes ...")))
368 Объявляет — TArray<FMeshMergeData> Geometry;
370 Объявляет — TMap<UStaticMeshComponent*, FMeshDescription*> MeshDescriptions;
371 Объявляет — int32 VertexCount = 0;
372 Объявляет — int32 PolygonCount = 0;
373 Объявляет — int32 DeletedPolygonCount = 0;
375 Перебор — for (UStaticMeshComponent* StaticMeshComponent : StaticMeshComponents)
377   Объявляет — UStaticMesh* StaticMesh = StaticMeshComponent->GetStaticMesh();
378   Если (StaticMesh == nullptr)
380     Переходит к следующей итерации — continue;
384   Объявляет — FMeshDescription* MeshDescriptionOriginal = StaticMesh->GetMeshDescription(0);
385   Объявляет — FMeshDescription* MeshDescription = new FMeshDescription();
386   Записывает в *MeshDescription значение *MeshDescriptionOriginal
388   Объявляет — FElementIDRemappings OutRemappings;
389   Вызывает MeshDescription->Compact(OutRemappings)
391   Объявляет — const FTransform& ComponentToWorldTransform = StaticMeshComponent->GetComponentTransform();
394   Вызывает FStaticMeshOperations::ApplyTransform(*MeshDescription, ComponentToWorldTransform)
396   Обновляет VertexCount операцией += с MeshDescription->Vertices().Num()
397   Обновляет PolygonCount операцией += с MeshDescription->Polygons().Num()
400   Вызывает MeshDescriptions.Add(StaticMeshComponent, MeshDescription)
402   Объявляет — FMeshMergeData MergeData;
403   Записывает в MergeData.bIsClippingMesh значение false
404   Записывает в MergeData.SourceStaticMesh значение StaticMesh
405   Записывает в MergeData.RawMesh значение MeshDescription
407   Вызывает Geometry.Add(MergeData)
410 Если (Geometry.Num() == 0)
412   Вызывает UE_LOGF(LogJacketingProcess, Warning, "AssemblyJacketing: No geometry to process. Aborting...")
413   Завершает вызов без значения
416 Если (Progress.IsValid())
418   Вызывает Progress->EnterProgressFrame(Voxelization, FText::FromString(TEXT("Creating Voxelization ...")) )
421 Вызывает UE_LOGF(LogJacketingProcess, Log, "AssemblyJacketing: Processing %i components, %i polygons", StaticMeshComponents.Num(), PolygonCount)
423 Объявляет — TUniquePtr<IProxyLODVolume> Volume(IProxyLODVolume::CreateSDFVolumeFromMeshArray(Geometry, Accuracy));
424 Если (!Volume.IsValid())
426   Вызывает UE_LOGF(LogJacketingProcess, Error, "AssemblyJacketing: Voxelization of geometry failed. Aborting process...")
427   Завершает вызов без значения
430 Если (Progress.IsValid())
432   Вызывает Progress->EnterProgressFrame(GapFilling, FText::FromString(TEXT("Closing gaps ...")))
435 Объявляет — double IntermediateTime = FPlatformTime::ToSeconds64(FPlatformTime::Cycles64() - LastTime);
436 Вызывает UE_LOGF(LogJacketingProcess, Log, "AssemblyJacketing: Creation of volume took %.3f s.", IntermediateTime)
437 Записывает в LastTime значение FPlatformTime::Cycles64()
439 Объявляет — double HoleRadius = 0.5 * Options->MergeDistance;
440 Объявляет — IProxyLODVolume::FVector3i VolumeBBoxSize = Volume->GetBBoxSize();
443 Объявляет — const double VoxelSize = Volume->GetVoxelSize();
444 Объявляет — int32 MinIndex = VolumeBBoxSize.MinIndex();
445 Объявляет — double BBoxMinorAxis = VolumeBBoxSize[MinIndex] * VoxelSize;
446 Если (HoleRadius > .5 * BBoxMinorAxis)
448   Записывает в HoleRadius значение .5 * BBoxMinorAxis
449   Вызывает UE_LOGF(LogJacketingProcess, Warning, "AssemblyJacketing: Merge distance %f too large, clamped to %f.", Options->MergeDistance, float(2. * HoleRadius))
455 Объявляет — const int32 MaxDilationSteps = 7;
457 Записывает в LastTime значение FPlatformTime::Cycles64()
459 Если (HoleRadius > 0.25 * VoxelSize && MaxDilationSteps > 0)
462   Вызывает Volume->CloseGaps(HoleRadius, MaxDilationSteps)
465 Объявляет — TSet< AActor* > OccludedActorSet;
466 Вызывает OccludedActorSet.Reserve(Geometry.Num())
468 Записывает в IntermediateTime значение FPlatformTime::ToSeconds64(FPlatformTime::Cycles64() - LastTime)
469 Вызывает UE_LOGF(LogJacketingProcess, Log, "AssemblyJacketing: Closure of gaps took %.3f s.", IntermediateTime)
470 Записывает в LastTime значение FPlatformTime::Cycles64()
472 Объявляет — int32 OccludedComponentCount = 0;
475 Объявляет — float MaxDistance = -2.0f * Accuracy;
477 Объявляет — float ProcessingStep = MeshTesting / (float)StaticMeshComponents.Num();
478 Перебор — for (UStaticMeshComponent* StaticMeshComponent : StaticMeshComponents)
480   Если (Progress.IsValid())
482     Вызывает Progress->EnterProgressFrame(ProcessingStep, FText::FromString(TEXT("Checking inclusion of meshes ...")))
485   Объявляет — FVector Min, Max;
486   Вызывает StaticMeshComponent->GetLocalBounds(Min, Max)
488   Объявляет — bool bComponentInside = true;
491   Цикл — for (int32 i = 0; i < 8; i++)
493     Объявляет — FVector Corner = Min;
494     Если (i % 2)
496       Обновляет Corner.X операцией += с Max.X - Min.X
498     Если ((i / 2) % 2)
500       Обновляет Corner.Y операцией += с Max.Y - Min.Y
502     Если (i / 4)
504       Обновляет Corner.Z операцией += с Max.Z - Min.Z
506     Объявляет — const FTransform& ComponentTransform = StaticMeshComponent->GetComponentTransform();
507     Объявляет — const FVector WorldCorner = ComponentTransform.TransformPosition(Corner);
508     Объявляет — const float Value = Volume->QueryDistance(WorldCorner);
510     Если (Value > MaxDistance)
512       Записывает в bComponentInside значение false
513       Выходит из ближайшего цикла или switch — break;
518   Если (!bComponentInside)
520     Записывает в bComponentInside значение true
521     Объявляет — FMeshDescription* MeshDescription = MeshDescriptions[StaticMeshComponent];
522     Объявляет — TVertexAttributesConstRef<FVector3f> VertexPositions = MeshDescription->VertexAttributes().GetAttributesRef<FVector3f>(MeshAttribute::Vertex::Position);
523     Перебор — for (FVertexID VertexID : MeshDescription->Vertices().GetElementIDs())
525       Если (Volume->QueryDistance((FVector)VertexPositions[VertexID]) > MaxDistance)
527         Записывает в bComponentInside значение false
528         Выходит из ближайшего цикла или switch — break;
533   Если (bComponentInside)
535     Обновляет DeletedPolygonCount операцией += с MeshDescriptions[StaticMeshComponent]->Polygons().Num()
536     Операция — OccludedComponentCount++
538     Объявляет — AActor* Actor = StaticMeshComponent->GetOwner();
541     Объявляет — int32& ComponentCount = ActorOccurences[Actor];
542     Операция — --ComponentCount
545     Если (ComponentCount == 0)
547       Вызывает OccludedActorSet.Add(Actor)
553 Если (Options->Target == EJacketingTarget::Level)
555   Объявляет — double ElapsedSeconds = FPlatformTime::ToSeconds64(FPlatformTime::Cycles64() - StartTime);
557   Объявляет — int32 ElapsedMin = int32(ElapsedSeconds / 60.0);
558   Обновляет ElapsedSeconds операцией -= с 60.0 * (double)ElapsedMin
559   Вызывает UE_LOGF(LogJacketingProcess, Log, "AssemblyJacketing: took %d min %.3f s. %d occluded actors out of %d", ElapsedMin, ElapsedSeconds, OccludedActorSet.Num(), StaticMeshComponents.Num())
561   Записывает в OccludedActorArray значение OccludedActorSet.Array()
563   Завершает вызов без значения
566 Записывает в IntermediateTime значение FPlatformTime::ToSeconds64(FPlatformTime::Cycles64() - LastTime)
567 Вызывает UE_LOGF(LogJacketingProcess, Log, "AssemblyJacketing: Processing of meshes took %.3f s.", IntermediateTime)
568 Записывает в LastTime значение FPlatformTime::Cycles64()
571 Если (Options->MergeDistance > VoxelSize)
574   Вызывает Volume->ExpandNarrowBand(VoxelSize, Options->MergeDistance)
577   Если (Options->MergeDistance > 2.0f * VoxelSize)
579     Записывает в MaxDistance значение -Options->MergeDistance
583 Если (Progress.IsValid())
585   Вызывает Progress->EnterProgressFrame(VertexTesting, FText::FromString(TEXT("Checking occlusion of vertices ...")))
588 Операция — typedef TTuple<UStaticMeshComponent*, const FVector3f*, bool> FVertexData;
589 Объявляет — TArray<FVertexData> VertexDataArray;
590 Вызывает VertexDataArray.Reserve(VertexCount)
592 Записывает в LastTime значение FPlatformTime::Cycles64()
595 Перебор — for (UStaticMeshComponent* StaticMeshComponent : StaticMeshComponents)
597   Если (OccludedActorSet.Find(StaticMeshComponent->GetOwner()) != nullptr)
599     Переходит к следующей итерации — continue;
602   Объявляет — TVertexAttributesConstRef<FVector3f> VertexPositions = MeshDescriptions[StaticMeshComponent]->VertexAttributes().GetAttributesRef<FVector3f>(MeshAttribute::Vertex::Position);
603   Перебор — for (FVertexID VertexID : MeshDescriptions[StaticMeshComponent]->Vertices().GetElementIDs())
605     Вызывает VertexDataArray.Emplace(FVertexData(StaticMeshComponent, &VertexPositions[VertexID], false))
609 Записывает в VertexCount значение VertexDataArray.Num()
611 Вызывает ParallelFor(VertexDataArray.Num(), [&](int32 Index) { FVertexData& VertexData = VertexDataArray[Index]; if (!VertexData.Get<2>() && Volume->QueryDistance((FVector)*VertexData.Get<1>()) > MaxDistance) { VertexData.Get<2>() = true; } })
620 Записывает в IntermediateTime значение FPlatformTime::ToSeconds64(FPlatformTime::Cycles64() - LastTime)
621 Вызывает UE_LOGF(LogJacketingProcess, Log, "AssemblyJacketing: Processing of vertices took %.3f s.", IntermediateTime)
622 Записывает в LastTime значение FPlatformTime::Cycles64()
624 Если (Progress.IsValid())
626   Вызывает Progress->EnterProgressFrame(TriangleDeletion, FText::FromString(TEXT("Deleting triangles ...")))
630 Операция — typedef TPair<UStaticMeshComponent*, TArray<bool>> TVisibilityPair;
631 Объявляет — TMap<UStaticMesh*, TVisibilityPair> MeshesToRebuild;
632 Вызывает MeshesToRebuild.Reserve(StaticMeshComponents.Num())
633 Цикл — for (int32 Index = 0; Index < VertexCount; )
635   Объявляет — UStaticMeshComponent* StaticMeshComponent = VertexDataArray[Index].Get<0>();
637   Если (MeshesToRebuild.Find(StaticMeshComponent->GetStaticMesh()) == nullptr)
639     Объявляет — TVisibilityPair& VisibilityPair = MeshesToRebuild.Add(StaticMeshComponent->GetStaticMesh(), TVisibilityPair(StaticMeshComponent, TArray<bool>()));
640     Вызывает VisibilityPair.Value.AddZeroed(MeshDescriptions[StaticMeshComponent]->Vertices().Num())
643   Объявляет — TArray<bool>& VertexVisibility = MeshesToRebuild[StaticMeshComponent->GetStaticMesh()].Value;
644   Цикл — for (int32 VertexIndex = 0; Index < VertexCount && StaticMeshComponent == VertexDataArray[Index].Get<0>(); ++VertexIndex, ++Index)
646     Обновляет VertexVisibility[VertexIndex] операцией |= с VertexDataArray[Index].Get<2>()
651 Объявляет — TArray<UStaticMesh*> StaticMeshArray;
652 Вызывает MeshesToRebuild.GetKeys(StaticMeshArray)
653 Вызывает ParallelFor(MeshesToRebuild.Num(), [&](int32 Index) { UStaticMesh* StaticMesh = StaticMeshArray[Index]; TVisibilityPair& VisibilityPair = MeshesToRebuild[StaticMesh]; UStaticMeshComponent* StaticMeshComponent = VisibilityPair.Key; TArray<bool>& VertexVisibility = VisibilityPair.Value; FMeshDescription* MeshDescription = MeshDescriptions[StaticMeshComponent]; if (MeshDescription->Polygons().Num() == 0 || MeshDescription->Vertices().Num() == 0) { VisibilityPair.Key = nullptr; return; } FMeshDescription NewMeshDescription = *MeshDescription; TArray<FPolygonID> PolygonToRemove; for (const FPolygonID& PolygonID : NewMeshDescription.Polygons().GetElementIDs()) { TArray<FVertexID> PolygonVertices; NewMeshDescription.GetPolygonVertices(PolygonID, PolygonVertices); bool bPolygonVisible = false; for (FVertexID VertexID : PolygonVertices) { bPolygonVisible |= VertexVisibility[VertexID.GetValue()]; } if (!bPolygonVisible) { PolygonToRemove.Add(PolygonID); } } // All triangles are visible. This mesh might be instantiated in several locations if (PolygonToRemove.Num() == 0) { VisibilityPair.Key = nullptr; } // This should never happen. Such situation should have been caught earlier else if (PolygonToRemove.Num() == NewMeshDescription.Polygons().Num()) { check(false); } // Update mesh to only contain visible triangles else { NewMeshDescription.DeletePolygons(PolygonToRemove); //Compact and Remap IDs so we have clean ID from 0 to n since we just erased some polygons FElementIDRemappings RemappingInfos; NewMeshDescription.Compact(RemappingInfos); FTransform Transform = StaticMeshComponent->GetComponentTransform().Inverse(); //Apply the inverse component transform FStaticMeshOperations::ApplyTransform(NewMeshDescription, Transform); TVertexInstanceAttributesRef<FVector3f> VertexInstanceNormals = NewMeshDescription.VertexInstanceAttributes().GetAttributesRef<FVector3f>(MeshAttribute::VertexInstance::Normal); TVertexInstanceAttributesRef<FVector3f> VertexInstanceTangents = NewMeshDescription.VertexInstanceAttributes().GetAttributesRef<FVector3f>(MeshAttribute::VertexInstance::Tangent); MeshDescription->Empty(); //Create the missing normals and tangents on polygons because FStaticMeshOperations::ComputeTangentsAndNormals requires it if(!NewMeshDescription.TriangleAttributes().GetAttributesRef<FVector3f>(MeshAttribute::Triangle::Normal).IsValid() || !NewMeshDescription.TriangleAttributes().GetAttributesRef<FVector3f>(MeshAttribute::Triangle::Tangent).IsValid()) { FStaticMeshOperations::ComputeTriangleTangentsAndNormals(NewMeshDescription); } const FMeshBuildSettings& BuildSettings = StaticMesh->GetSourceModel(0).BuildSettings; EComputeNTBsFlags ComputeNTBsOptions = EComputeNTBsFlags::BlendOverlappingNormals; ComputeNTBsOptions |= BuildSettings.bRecomputeNormals ? EComputeNTBsFlags::Normals : EComputeNTBsFlags::None; ComputeNTBsOptions |= BuildSettings.bRecomputeTangents ? EComputeNTBsFlags::Tangents : EComputeNTBsFlags::None; ComputeNTBsOptions |= BuildSettings.bUseMikkTSpace ? EComputeNTBsFlags::UseMikkTSpace : EComputeNTBsFlags::None; ComputeNTBsOptions |= BuildSettings.bComputeWeightedNormals ? EComputeNTBsFlags::WeightedNTBs : EComputeNTBsFlags::None; ComputeNTBsOptions |= BuildSettings.bRemoveDegenerates ? EComputeNTBsFlags::IgnoreDegenerateTriangles : EComputeNTBsFlags::None; FStaticMeshOperations::ComputeTangentsAndNormals(NewMeshDescription, ComputeNTBsOptions); // TODO: Maybe add generation of lightmap UV here. // Update mesh description of static mesh with new geometry FMeshDescription* OrigMeshDescription = StaticMesh->GetMeshDescription(0); *OrigMeshDescription = MoveTemp(NewMeshDescription); } })
739 Перебор — for (UStaticMesh* StaticMesh : StaticMeshArray)
742   Вызывает StaticMesh->CommitMeshDescription(0)
745 Записывает в IntermediateTime значение FPlatformTime::ToSeconds64(FPlatformTime::Cycles64() - LastTime)
746 Вызывает UE_LOGF(LogJacketingProcess, Log, "AssemblyJacketing: Deleting triangles took %.3f s.", IntermediateTime)
747 Записывает в LastTime значение FPlatformTime::Cycles64()
750 Записывает в ProcessingStep значение MeshBuilding / (float)MeshesToRebuild.Num()
751 Перебор — for (auto& MeshToRebuild : MeshesToRebuild)
753   Объявляет — UStaticMesh* StaticMesh = MeshToRebuild.Key;
755   Если (Progress.IsValid())
757     Вызывает Progress->EnterProgressFrame(ProcessingStep, FText::FromString(TEXT("Building meshes ...")))
760   Если (MeshToRebuild.Value.Key != nullptr)
762     Объявляет — FMeshBuildSettings CachedBuildSettings = StaticMesh->GetSourceModel(0).BuildSettings;
763     Объявляет — FMeshBuildSettings& BuildSettings = StaticMesh->GetSourceModel(0).BuildSettings;
764     Записывает в BuildSettings.bRecomputeNormals значение false
765     Записывает в BuildSettings.bRecomputeTangents значение false
766     Вызывает StaticMesh->PreEditChange(nullptr)
767     Вызывает StaticMesh->CommitMeshDescription(0)
768     Вызывает StaticMesh->PostEditChange()
769     Записывает в BuildSettings.bRecomputeNormals значение CachedBuildSettings.bRecomputeNormals
770     Записывает в BuildSettings.bRecomputeTangents значение CachedBuildSettings.bRecomputeTangents
774 Записывает в IntermediateTime значение FPlatformTime::ToSeconds64(FPlatformTime::Cycles64() - LastTime)
775 Вызывает UE_LOGF(LogJacketingProcess, Log, "AssemblyJacketing: Rebuilding static meshes took %.3f s.", IntermediateTime)
776 Записывает в LastTime значение FPlatformTime::Cycles64()
778 Если (Progress.IsValid())
780   Вызывает Progress->EnterProgressFrame(1.f, FText::FromString(TEXT("Updating level ...")))
783 Перебор — for (FMeshMergeData& MergeData : Geometry)
785   Вызывает MergeData.ReleaseData()
788 Ветка препроцессора — #if defined(DEBUG_EXPORT_ENVELOP)
790   Объявляет — FSoftObjectPath SoftObjectPath(TEXT("/Game/jacketing.jacketing"));
791   Объявляет — UStaticMesh* VolumeStaticMesh = Cast<UStaticMesh>(SoftObjectPath.TryLoad());
793   Если (VolumeStaticMesh)
795     Объявляет — FMeshDescription* MeshDescription = VolumeStaticMesh->GetMeshDescription(0);
796     Вызывает Volume->ConvertToRawMesh(*MeshDescription)
798     Вызывает VolumeStaticMesh->PreEditChange(nullptr)
799     Вызывает VolumeStaticMesh->CommitMeshDescription(0)
800     Вызывает VolumeStaticMesh->PostEditChange()
806 Если (OccludedActorSet.Num() > 0)
808   Объявляет — UWorld* World = GEditor->GetEditorWorldContext(false).World();
809   Объявляет — ULayersSubsystem* LayersSubsystem = GEditor->GetEditorSubsystem<ULayersSubsystem>();
811   Перебор — for (AActor* Actor : OccludedActorSet)
814     Если (Actor->IsSelected())
816       Вызывает GEditor->SelectActor(Actor, false, true)
819     Вызывает LayersSubsystem->DisassociateActorFromLayers(Actor)
821     Если (!World->DestroyActor(Actor, false, true))
823       Вызывает UE_LOGF(LogJacketingProcess, Error, "AssemblyJacketing: Cannot delete Actor %ls.", *Actor->GetActorLabel())
827   Вызывает World->BroadcastLevelsChanged()
831 Объявляет — double ElapsedSeconds = FPlatformTime::ToSeconds64(FPlatformTime::Cycles64() - StartTime);
833 Объявляет — int32 ElapsedMin = int32(ElapsedSeconds / 60.0);
834 Обновляет ElapsedSeconds операцией -= с 60.0 * (double)ElapsedMin
835 Вызывает UE_LOGF(LogJacketingProcess, Log, "AssemblyJacketing: took %d min %.3f s. %d occluded components out of %d, %d polygons deleted out of %d", ElapsedMin, ElapsedSeconds, OccludedComponentCount, StaticMeshComponents.Num(), DeletedPolygonCount, PolygonCount)
```

<a id="sym-241762"></a>

## FJacketingProcess::ApplyJacketingOnMeshActors::__anon34c1c6dd0202

Plugins/Experimental/Enterprise/DataprepGeometryOperations/Source/Private/JacketingProcess.cpp, строка 611 · function

```
FJacketingProcess::ApplyJacketingOnMeshActors::__anon34c1c6dd0202(int32 Index)
```

Лямбда AST · строки 611–618

```
611 Захват лямбды — [&]
612 Объявляет — FVertexData& VertexData = VertexDataArray[Index];
614 Если (!VertexData.Get<2>() && Volume->QueryDistance((FVector)*VertexData.Get<1>()) > MaxDistance)
616   Записывает в VertexData.Get<2>() значение true
```

<a id="sym-241763"></a>

## FJacketingProcess::ApplyJacketingOnMeshActors::__anon34c1c6dd0302

Plugins/Experimental/Enterprise/DataprepGeometryOperations/Source/Private/JacketingProcess.cpp, строка 654 · function

```
FJacketingProcess::ApplyJacketingOnMeshActors::__anon34c1c6dd0302(int32 Index)
```

Лямбда AST · строки 654–737

```
653 Захват лямбды — [&]
655 Объявляет — UStaticMesh* StaticMesh = StaticMeshArray[Index];
656 Объявляет — TVisibilityPair& VisibilityPair = MeshesToRebuild[StaticMesh];
657 Объявляет — UStaticMeshComponent* StaticMeshComponent = VisibilityPair.Key;
658 Объявляет — TArray<bool>& VertexVisibility = VisibilityPair.Value;
660 Объявляет — FMeshDescription* MeshDescription = MeshDescriptions[StaticMeshComponent];
662 Если (MeshDescription->Polygons().Num() == 0 || MeshDescription->Vertices().Num() == 0)
664   Записывает в VisibilityPair.Key значение nullptr
665   Завершает вызов без значения
668 Объявляет — FMeshDescription NewMeshDescription = *MeshDescription;
670 Объявляет — TArray<FPolygonID> PolygonToRemove;
671 Перебор — for (const FPolygonID& PolygonID : NewMeshDescription.Polygons().GetElementIDs())
673   Объявляет — TArray<FVertexID> PolygonVertices;
674   Вызывает NewMeshDescription.GetPolygonVertices(PolygonID, PolygonVertices)
675   Объявляет — bool bPolygonVisible = false;
676   Перебор — for (FVertexID VertexID : PolygonVertices)
678     Обновляет bPolygonVisible операцией |= с VertexVisibility[VertexID.GetValue()]
680   Если (!bPolygonVisible)
682     Вызывает PolygonToRemove.Add(PolygonID)
687 Если (PolygonToRemove.Num() == 0)
689   Записывает в VisibilityPair.Key значение nullptr
692 Иначе
692   Если (PolygonToRemove.Num() == NewMeshDescription.Polygons().Num())
694     Вызывает check(false)
697   Иначе
699     Вызывает NewMeshDescription.DeletePolygons(PolygonToRemove)
702     Объявляет — FElementIDRemappings RemappingInfos;
703     Вызывает NewMeshDescription.Compact(RemappingInfos)
705     Объявляет — FTransform Transform = StaticMeshComponent->GetComponentTransform().Inverse();
708     Вызывает FStaticMeshOperations::ApplyTransform(NewMeshDescription, Transform)
710     Объявляет — TVertexInstanceAttributesRef<FVector3f> VertexInstanceNormals = NewMeshDescription.VertexInstanceAttributes().GetAttributesRef<FVector3f>(MeshAttribute::VertexInstance::Normal);
711     Объявляет — TVertexInstanceAttributesRef<FVector3f> VertexInstanceTangents = NewMeshDescription.VertexInstanceAttributes().GetAttributesRef<FVector3f>(MeshAttribute::VertexInstance::Tangent);
713     Вызывает MeshDescription->Empty()
716     Если (!NewMeshDescription.TriangleAttributes().GetAttributesRef<FVector3f>(MeshAttribute::Triangle::Normal).IsValid() || !NewMeshDescription.TriangleAttributes().GetAttributesRef<FVector3f>(MeshAttribute::Triangle::Tangent).IsValid())
719       Вызывает FStaticMeshOperations::ComputeTriangleTangentsAndNormals(NewMeshDescription)
722     Объявляет — const FMeshBuildSettings& BuildSettings = StaticMesh->GetSourceModel(0).BuildSettings;
723     Объявляет — EComputeNTBsFlags ComputeNTBsOptions = EComputeNTBsFlags::BlendOverlappingNormals;
724     Обновляет ComputeNTBsOptions операцией |= с BuildSettings.bRecomputeNormals ? EComputeNTBsFlags::Normals : EComputeNTBsFlags::None
725     Обновляет ComputeNTBsOptions операцией |= с BuildSettings.bRecomputeTangents ? EComputeNTBsFlags::Tangents : EComputeNTBsFlags::None
726     Обновляет ComputeNTBsOptions операцией |= с BuildSettings.bUseMikkTSpace ? EComputeNTBsFlags::UseMikkTSpace : EComputeNTBsFlags::None
727     Обновляет ComputeNTBsOptions операцией |= с BuildSettings.bComputeWeightedNormals ? EComputeNTBsFlags::WeightedNTBs : EComputeNTBsFlags::None
728     Обновляет ComputeNTBsOptions операцией |= с BuildSettings.bRemoveDegenerates ? EComputeNTBsFlags::IgnoreDegenerateTriangles : EComputeNTBsFlags::None
730     Вызывает FStaticMeshOperations::ComputeTangentsAndNormals(NewMeshDescription, ComputeNTBsOptions)
734     Объявляет — FMeshDescription* OrigMeshDescription = StaticMesh->GetMeshDescription(0);
735     Записывает в *OrigMeshDescription значение MoveTemp(NewMeshDescription)
```

<a id="sym-241764"></a>

## FJacketingProcess::ApplyJacketingOnMeshActors

Plugins/Experimental/Enterprise/DataprepGeometryOperations/Source/Private/JacketingProcess.cpp, строка 839 · function

```
void FJacketingProcess::ApplyJacketingOnMeshActors(const TArray<AActor * > &,const FJacketingOptions *,TArray<AActor * > &,bool)
```

AST · строки 839–839

```
839 Пустое тело функции.
```

<a id="sym-241765"></a>

## FJacketingProcess::FindOverlappingActors

Plugins/Experimental/Enterprise/DataprepGeometryOperations/Source/Private/JacketingProcess.cpp, строка 840 · function

```
void FJacketingProcess::FindOverlappingActors(const TArray<AActor * > & InActorsToTest,const TArray<AActor * > & InActorsToTestAgainst,const FJacketingOptions * Options,TArray<AActor * > & OutOverlappingActors,bool bSilent)
```

Внешние ветви препроцессора по исходному тексту

```
#if WITH_PROXYLOD → #else
```

AST · строки 840–840

```
840 Пустое тело функции.
```

<a id="sym-241766"></a>

## FJacketingOptions::FJacketingOptions

Plugins/Experimental/Enterprise/DataprepGeometryOperations/Source/Private/JacketingProcess.h, строка 21 · function

```
FJacketingOptions::FJacketingOptions()
```

AST · строки 21–22

```
21 Инициализирует — : Accuracy(1.0F), MergeDistance(0.0F), Target(EJacketingTarget::Level)
22 Пустое тело функции.
```

<a id="sym-241767"></a>

## FJacketingOptions::FJacketingOptions

Plugins/Experimental/Enterprise/DataprepGeometryOperations/Source/Private/JacketingProcess.h, строка 24 · function

```
FJacketingOptions::FJacketingOptions(float InAccuracy,float InMergeDistance,EJacketingTarget InTarget)
```

AST · строки 24–28

```
25 Инициализирует — : Accuracy(InAccuracy) , MergeDistance(InMergeDistance) , Target(InTarget)
28 Пустое тело функции.
```

<a id="sym-241768"></a>

## FJacketingProcess::ApplyJacketingOnMeshActors

Plugins/Experimental/Enterprise/DataprepGeometryOperations/Source/Private/JacketingProcess.h, строка 43 · prototype

```
void FJacketingProcess::ApplyJacketingOnMeshActors(const TArray<AActor * > & Actors,const FJacketingOptions * Options,TArray<AActor * > & OccludedActorArray,bool bSilent)
```

[Разбор связанной реализации](symbols-0242.md#sym-241761)

<a id="sym-241769"></a>

## FJacketingProcess::FindOverlappingActors

Plugins/Experimental/Enterprise/DataprepGeometryOperations/Source/Private/JacketingProcess.h, строка 52 · prototype

```
void FJacketingProcess::FindOverlappingActors(const TArray<AActor * > & InActorsToTest,const TArray<AActor * > & InActorsToTestAgainst,const FJacketingOptions * Options,TArray<AActor * > & OutOverlappingActors,bool bSilent)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0242.md#sym-241759) · [вариант 2](symbols-0242.md#sym-241765)

Комментарий исходника

```
Find the set of all actors that overlap any of the actors in another set.
@param	InActorsToTest			Input actors to test for overlap.
@param	InActorsToTestAgainst	Input actors to test against. Each actor in InActorsToTest will be tested against the volume built from InActorsToTestAgainst.
@param	Options					Parameter values to use for the overlapping.
@param	OutOverlappingActors	The actors that pass the overlap test (a subset from InActorsToTest).
@param	bSilent					Enable/disable progress dialog.
```

<a id="sym-241770"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/DatasmithInterchangeModule.cpp, строка 36 · prototype

```
DEFINE_LOG_CATEGORY(LogInterchangeDatasmith)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-241771"></a>

## FDatasmithInterchangeModule::StartupModule

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/DatasmithInterchangeModule.cpp, строка 41 · function

```
void FDatasmithInterchangeModule::StartupModule()
```

AST · строки 41–44

```
43 Вызывает FCoreDelegates::GetOnPostEngineInit().AddRaw(this, &FDatasmithInterchangeModule::OnPostEngineInit)
```

<a id="sym-241772"></a>

## FDatasmithInterchangeModule::ShutdownModule

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/DatasmithInterchangeModule.cpp, строка 46 · function

```
void FDatasmithInterchangeModule::ShutdownModule()
```

AST · строки 46–63

```
48 Вызывает FCoreDelegates::GetOnPostEngineInit().RemoveAll(this)
50 Вызывает UE::DatasmithInterchange::FDatasmithReferenceMaterialManager::Destroy()
52 Ветка препроцессора — #if WITH_EDITOR
53   Объявляет — FPropertyEditorModule* PropertyEditorModule = FModuleManager::GetModulePtr<FPropertyEditorModule>("PropertyEditor");
54   Если (PropertyEditorModule)
56     Перебор — for (FName ClassName : ClassesToUnregisterOnShutdown)
58       Вызывает PropertyEditorModule->UnregisterCustomClassLayout(ClassName)
61   Вызывает ClassesToUnregisterOnShutdown.Empty()
```

<a id="sym-241773"></a>

## FDatasmithInterchangeModule::OnPostEngineInit

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/DatasmithInterchangeModule.cpp, строка 65 · function

```
void FDatasmithInterchangeModule::OnPostEngineInit()
```

AST · строки 65–132

```
67 Объявляет — using namespace UE::DatasmithInterchange;
70 Объявляет — UBlueprint* AreaLightBlueprint = Cast<UBlueprint>(FSoftObjectPath(TEXT("/DatasmithContent/Datasmith/DatasmithArealight.DatasmithArealight")).TryLoad());
73 Объявляет — UInterchangeManager& InterchangeManager = UInterchangeManager::GetInterchangeManager();
74 Вызывает InterchangeManager.RegisterTranslator(UInterchangeDatasmithTranslator::StaticClass())
75 Вызывает InterchangeManager.RegisterFactory(UInterchangeDatasmithAreaLightFactory::StaticClass())
78 Объявляет — FInterchangeTranslatorPipelines TranslatorPipeplines;
79 Записывает в TranslatorPipeplines.Translator значение TSoftClassPtr<UInterchangeTranslatorBase>(UInterchangeDatasmithTranslator::StaticClass())
80 Вызывает TranslatorPipeplines.Pipelines.Add(FSoftObjectPath(TEXT("/DatasmithInterchange/InterchangeDatasmithDefault.InterchangeDatasmithDefault")))
82 Объявляет — FInterchangeImportSettings& ImportSettings = FInterchangeProjectSettingsUtils::GetMutableDefaultImportSettings(false);
84 Объявляет — const FName DefaultPipelineStack = ImportSettings.DefaultPipelineStack;
85 Если (ImportSettings.PipelineStacks.Contains(DefaultPipelineStack))
87   Объявляет — FInterchangePipelineStack& PipelineStack = ImportSettings.PipelineStacks[DefaultPipelineStack];
88   Вызывает PipelineStack.PerTranslatorPipelines.Add(TranslatorPipeplines)
90   Вызывает UE_LOGF(LogInterchangeDatasmith, Log, "InterchangeDatasmith's pipelines added to default Asset pipeline stack, %ls", *DefaultPipelineStack.ToString())
92 Иначе
94   Вызывает UE_LOGF(LogInterchangeDatasmith, Warning, "Cannot find Interchange default Asset's stack to add pipelines. InterchangeDatasmith asset import may not work properly.")
99 Объявляет — FInterchangeImportSettings& ImportSettings = FInterchangeProjectSettingsUtils::GetMutableDefaultImportSettings(true);
101 Объявляет — const FName DefaultPipelineStack = ImportSettings.DefaultPipelineStack;
102 Если (ImportSettings.PipelineStacks.Contains(DefaultPipelineStack))
104   Объявляет — FInterchangePipelineStack& PipelineStack = ImportSettings.PipelineStacks[DefaultPipelineStack];
105   Вызывает PipelineStack.PerTranslatorPipelines.Add(TranslatorPipeplines)
107   Вызывает UE_LOGF(LogInterchangeDatasmith, Log, "InterchangeDatasmith's pipelines added to default Scene pipeline stack, %ls", *DefaultPipelineStack.ToString())
109 Иначе
111   Вызывает UE_LOGF(LogInterchangeDatasmith, Warning, "Cannot find Interchange default Scene's stack to add pipelines. InterchangeDatasmith level import may not work properly.")
115 Вызывает FDatasmithReferenceMaterialManager::Create()
118 Вызывает FDatasmithReferenceMaterialManager::Get().RegisterSelector(TEXT("C4D"), MakeShared< FDatasmithC4DMaterialSelector >())
119 Вызывает FDatasmithReferenceMaterialManager::Get().RegisterSelector(TEXT("Revit"), MakeShared< FDatasmithRevitMaterialSelector >())
120 Вызывает FDatasmithReferenceMaterialManager::Get().RegisterSelector(TEXT("SketchUp"), MakeShared< FDatasmithSketchUpMaterialSelector >())
121 Вызывает FDatasmithReferenceMaterialManager::Get().RegisterSelector(TEXT("CityEngine"), MakeShared< FDatasmithCityEngineMaterialSelector >())
122 Вызывает FDatasmithReferenceMaterialManager::Get().RegisterSelector(TEXT("StdMaterial"), MakeShared< FDatasmithStdMaterialSelector >())
124 Ветка препроцессора — #if WITH_EDITOR
125   Вызывает ClassesToUnregisterOnShutdown.Reset()
127   Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
129   Вызывает ClassesToUnregisterOnShutdown.Add(UInterchangeDatasmithTranslatorSettings::StaticClass()->GetFName())
130   Вызывает PropertyEditorModule.RegisterCustomClassLayout(ClassesToUnregisterOnShutdown.Last(), FOnGetDetailCustomizationInstance::CreateStatic(&FInterchangeDatasmithTranslatorSettingsCustomization::MakeInstance))
```

<a id="sym-241774"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/DatasmithInterchangeModule.cpp, строка 139 · prototype

```
IMPLEMENT_MODULE(FDatasmithInterchangeModule,DatasmithInterchange)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-241775"></a>

## UE::DatasmithInterchange::AnimUtils::FLevelSequenceImportHelper::FLevelSequenceImportHelper

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithAnimationUtils.cpp, строка 25 · function

```
UE::DatasmithInterchange::AnimUtils::FLevelSequenceImportHelper::FLevelSequenceImportHelper(UInterchangeBaseNodeContainer & InBaseNodeContainer)
```

AST · строки 25–27

```
26 Инициализирует — : BaseNodeContainer(InBaseNodeContainer)
27 Пустое тело функции.
```

<a id="sym-241776"></a>

## UE::DatasmithInterchange::AnimUtils::FLevelSequenceImportHelper::Sort

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithAnimationUtils.cpp, строка 29 · prototype

```
void UE::DatasmithInterchange::AnimUtils::FLevelSequenceImportHelper::Sort(TArray<FLevelSequencePtr> & LevelSequences)
```

[Разбор связанной реализации](symbols-0242.md#sym-241788)

<a id="sym-241777"></a>

## UE::DatasmithInterchange::AnimUtils::FLevelSequenceImportHelper::ProcessLevelSequence

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithAnimationUtils.cpp, строка 30 · prototype

```
void UE::DatasmithInterchange::AnimUtils::FLevelSequenceImportHelper::ProcessLevelSequence(FLevelSequencePtr & InLevelSequenceElement,UInterchangeAnimationTrackSetNode * InLevelSequenceNode)
```

[Разбор связанной реализации](symbols-0242.md#sym-241783)

<a id="sym-241778"></a>

## UE::DatasmithInterchange::AnimUtils::FLevelSequenceImportHelper::ProcessSubsequenceTrack

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithAnimationUtils.cpp, строка 35 · prototype

```
void UE::DatasmithInterchange::AnimUtils::FLevelSequenceImportHelper::ProcessSubsequenceTrack(IDatasmithSubsequenceAnimationElement & SubsequenceAnimation)
```

[Разбор связанной реализации](symbols-0242.md#sym-241784)

<a id="sym-241779"></a>

## UE::DatasmithInterchange::AnimUtils::FLevelSequenceImportHelper::ProcessVisibilityTrack

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithAnimationUtils.cpp, строка 36 · prototype

```
FString UE::DatasmithInterchange::AnimUtils::FLevelSequenceImportHelper::ProcessVisibilityTrack(IDatasmithVisibilityAnimationElement & VisibilityAnimation,int32 TrackIndex)
```

[Разбор связанной реализации](symbols-0242.md#sym-241785)

<a id="sym-241780"></a>

## UE::DatasmithInterchange::AnimUtils::FLevelSequenceImportHelper::ProcessTransformTrack

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithAnimationUtils.cpp, строка 37 · prototype

```
FString UE::DatasmithInterchange::AnimUtils::FLevelSequenceImportHelper::ProcessTransformTrack(IDatasmithTransformAnimationElement & TransformAnimation,int32 TrackIndex)
```

[Разбор связанной реализации](symbols-0242.md#sym-241786)

<a id="sym-241781"></a>

## UE::DatasmithInterchange::AnimUtils::FLevelSequenceImportHelper::AddLevelSequence

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithAnimationUtils.cpp, строка 39 · prototype

```
void UE::DatasmithInterchange::AnimUtils::FLevelSequenceImportHelper::AddLevelSequence(FLevelSequencePtr & LevelSequence,TArray<FLevelSequencePtr> & SortedLevelSequences,TSet<FLevelSequencePtr> & Processed)
```

[Разбор связанной реализации](symbols-0242.md#sym-241787)

<a id="sym-241782"></a>

## UE::DatasmithInterchange::AnimUtils::FLevelSequenceImportHelper::AddTrackNode

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithAnimationUtils.cpp, строка 42 · function

```
T * UE::DatasmithInterchange::AnimUtils::FLevelSequenceImportHelper::AddTrackNode(int32 TrackIndex)
```

AST · строки 42–54

```
44 Если (T* TrackNode = NewObject<T>(&BaseNodeContainer))
46   Объявляет — const FString TrackName = LevelSequenceNode->GetDisplayLabel() + TEXT("_Track_") + FString::FromInt(TrackIndex);
47   Объявляет — const FString TrackNodeUid = NodeUtils::LevelSequencePrefix + TrackName;
48   Вызывает BaseNodeContainer.SetupNode(TrackNode, TrackNodeUid, TrackName, EInterchangeNodeContainerType::TranslatedScene)
50   Возвращает TrackNode
53 Возвращает nullptr
```

<a id="sym-241783"></a>

## UE::DatasmithInterchange::AnimUtils::FLevelSequenceImportHelper::ProcessLevelSequence

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithAnimationUtils.cpp, строка 63 · function

```
void UE::DatasmithInterchange::AnimUtils::FLevelSequenceImportHelper::ProcessLevelSequence(FLevelSequencePtr & InLevelSequenceElement,UInterchangeAnimationTrackSetNode * InLevelSequenceNode)
```

AST · строки 63–99

```
65 Записывает в LevelSequenceElement значение InLevelSequenceElement
66 Записывает в LevelSequenceNode значение InLevelSequenceNode
68 Объявляет — const float FrameRate = LevelSequenceElement->GetFrameRate();
69 Объявляет — const int32 NumAnimations = LevelSequenceElement->GetAnimationsCount();
71 Цикл — for (int32 TrackIndex = 0; TrackIndex < NumAnimations; ++TrackIndex)
73   Объявляет — TSharedPtr<IDatasmithBaseAnimationElement> AnimationElement = LevelSequenceElement->GetAnimation(TrackIndex);
74   Если (!AnimationElement)
76     Переходит к следующей итерации — continue;
79   Объявляет — FString PayLoadKey;
81   Если (AnimationElement->IsSubType(EDatasmithElementAnimationSubType::TransformAnimation))
83     Записывает в PayLoadKey значение ProcessTransformTrack(static_cast<IDatasmithTransformAnimationElement&>(*AnimationElement), TrackIndex)
85   Иначе
85     Если (AnimationElement->IsSubType(EDatasmithElementAnimationSubType::VisibilityAnimation))
87       Записывает в PayLoadKey значение ProcessVisibilityTrack(static_cast<IDatasmithVisibilityAnimationElement&>(*AnimationElement), TrackIndex)
89     Иначе
89       Если (AnimationElement->IsSubType(EDatasmithElementAnimationSubType::SubsequenceAnimation))
91         Вызывает ProcessSubsequenceTrack(static_cast<IDatasmithSubsequenceAnimationElement&>(*AnimationElement))
94   Если (!PayLoadKey.IsEmpty())
96     Вызывает PayLoadsMap.Add(PayLoadKey, {FrameRate, AnimationElement})
```

<a id="sym-241784"></a>

## UE::DatasmithInterchange::AnimUtils::FLevelSequenceImportHelper::ProcessSubsequenceTrack

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithAnimationUtils.cpp, строка 101 · function

```
void UE::DatasmithInterchange::AnimUtils::FLevelSequenceImportHelper::ProcessSubsequenceTrack(IDatasmithSubsequenceAnimationElement & SubsequenceAnimation)
```

AST · строки 101–123

```
103 Объявляет — TSharedPtr<IDatasmithLevelSequenceElement> PinnedTargetSequence = SubsequenceAnimation.GetSubsequence().Pin();
104 Если (!ensure(PinnedTargetSequence))
106   Вызывает UE_LOGF(LogInterchangeDatasmith, Warning, "Cannot find LevelSequence element for Subsequence element %ls", SubsequenceAnimation.GetLabel())
107   Завершает вызов без значения
110 Объявляет — UInterchangeAnimationTrackSetInstanceNode* TrackNode = NewObject< UInterchangeAnimationTrackSetInstanceNode >(&BaseNodeContainer);
111 Объявляет — const FString TrackName = LevelSequenceNode->GetDisplayLabel() + TEXT("_SubTrack");
112 Объявляет — const FString TrackNodeUid = NodeUtils::LevelSequencePrefix + TrackName;
113 Вызывает BaseNodeContainer.SetupNode(TrackNode, TrackNodeUid, TrackName, EInterchangeNodeContainerType::TranslatedScene)
115 Вызывает TrackNode->SetCustomStartFrame(SubsequenceAnimation.GetStartTime().Value)
116 Вызывает TrackNode->SetCustomDuration(SubsequenceAnimation.GetDuration())
117 Вызывает TrackNode->SetCustomTimeScale(SubsequenceAnimation.GetTimeScale())
119 Объявляет — const FString SequenceNodeUid = NodeUtils::GetLevelSequenceUid(PinnedTargetSequence->GetName());
120 Вызывает TrackNode->SetCustomTrackSetDependencyUid(SequenceNodeUid)
122 Вызывает LevelSequenceNode->AddCustomAnimationTrackUid(TrackNodeUid)
```

<a id="sym-241785"></a>

## UE::DatasmithInterchange::AnimUtils::FLevelSequenceImportHelper::ProcessVisibilityTrack

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithAnimationUtils.cpp, строка 125 · function

```
FString UE::DatasmithInterchange::AnimUtils::FLevelSequenceImportHelper::ProcessVisibilityTrack(IDatasmithVisibilityAnimationElement & VisibilityAnimation,int32 TrackIndex)
```

AST · строки 125–143

```
127 Объявляет — UInterchangeAnimationTrackNode* TrackNode = AddTrackNode<UInterchangeAnimationTrackNode>(TrackIndex);
128 Если (!ensure(TrackNode))
130   Вызывает UE_LOGF(LogInterchangeDatasmith, Warning, "Cannot create UInterchangeAnimationTrackNode object for Visibility element %ls", VisibilityAnimation.GetLabel())
131   Возвращает {}
134 Объявляет — const FString ActorNodeUid = NodeUtils::GetActorUid(VisibilityAnimation.GetName());
135 Вызывает TrackNode->SetCustomActorDependencyUid(ActorNodeUid)
137 Вызывает TrackNode->SetCustomPropertyTrack(EInterchangePropertyTracks::ActorHiddenInGame)
138 Вызывает TrackNode->SetCustomAnimationPayloadKey(TrackNode->GetUniqueID(), EInterchangeAnimationPayLoadType::STEPCURVE)
140 Вызывает LevelSequenceNode->AddCustomAnimationTrackUid(TrackNode->GetUniqueID())
142 Возвращает TrackNode->GetUniqueID()
```

<a id="sym-241786"></a>

## UE::DatasmithInterchange::AnimUtils::FLevelSequenceImportHelper::ProcessTransformTrack

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithAnimationUtils.cpp, строка 145 · function

```
FString UE::DatasmithInterchange::AnimUtils::FLevelSequenceImportHelper::ProcessTransformTrack(IDatasmithTransformAnimationElement & TransformAnimation,int32 TrackIndex)
```

AST · строки 145–164

```
147 Объявляет — UInterchangeTransformAnimationTrackNode* TrackNode = AddTrackNode< UInterchangeTransformAnimationTrackNode>(TrackIndex);
148 Если (!ensure(TrackNode))
150   Вызывает UE_LOGF(LogInterchangeDatasmith, Warning, "Cannot create UInterchangeTransformAnimationTrackNode object for Visibility element %ls", TransformAnimation.GetLabel())
151   Возвращает {}
154 Объявляет — const FString ActorNodeUid = NodeUtils::GetActorUid(TransformAnimation.GetName());
155 Вызывает TrackNode->SetCustomActorDependencyUid(ActorNodeUid)
157 Вызывает TrackNode->SetCustomCompletionMode((int32)TransformAnimation.GetCompletionMode())
158 Вызывает TrackNode->SetCustomUsedChannels((int32)TransformAnimation.GetEnabledTransformChannels())
159 Вызывает TrackNode->SetCustomAnimationPayloadKey(TrackNode->GetUniqueID(), EInterchangeAnimationPayLoadType::CURVE)
161 Вызывает LevelSequenceNode->AddCustomAnimationTrackUid(TrackNode->GetUniqueID())
163 Возвращает TrackNode->GetUniqueID()
```

<a id="sym-241787"></a>

## UE::DatasmithInterchange::AnimUtils::FLevelSequenceImportHelper::AddLevelSequence

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithAnimationUtils.cpp, строка 166 · function

```
void UE::DatasmithInterchange::AnimUtils::FLevelSequenceImportHelper::AddLevelSequence(FLevelSequencePtr & LevelSequence,TArray<FLevelSequencePtr> & Sorted,TSet<FLevelSequencePtr> & Processed)
```

AST · строки 166–195

```
168 Если (Processed.Contains(LevelSequence))
170   Завершает вызов без значения
173 Объявляет — const int32 NumAnimations = LevelSequence->GetAnimationsCount();
174 Цикл — for (int32 TrackIndex = 0; TrackIndex < NumAnimations; ++TrackIndex)
176   Объявляет — TSharedPtr<IDatasmithBaseAnimationElement> AnimationElement = LevelSequence->GetAnimation(TrackIndex);
177   Если (!AnimationElement)
179     Переходит к следующей итерации — continue;
182   Если (AnimationElement->IsSubType(EDatasmithElementAnimationSubType::SubsequenceAnimation))
184     Объявляет — IDatasmithSubsequenceAnimationElement& SubsequenceAnimation = static_cast<IDatasmithSubsequenceAnimationElement&>(*AnimationElement);
185     Объявляет — TSharedPtr<IDatasmithLevelSequenceElement> PinnedTargetSequence = SubsequenceAnimation.GetSubsequence().Pin();
186     Если (PinnedTargetSequence && !Processed.Contains(PinnedTargetSequence))
188       Вызывает AddLevelSequence(PinnedTargetSequence, Sorted, Processed)
193 Вызывает Sorted.Add(LevelSequence)
194 Вызывает Processed.Add(LevelSequence)
```

<a id="sym-241788"></a>

## UE::DatasmithInterchange::AnimUtils::FLevelSequenceImportHelper::Sort

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithAnimationUtils.cpp, строка 197 · function

```
void UE::DatasmithInterchange::AnimUtils::FLevelSequenceImportHelper::Sort(TArray<FLevelSequencePtr> & LevelSequences)
```

AST · строки 197–210

```
199 Объявляет — TSet<FLevelSequencePtr> Processed;
200 Объявляет — TArray<FLevelSequencePtr> Sorted;
201 Вызывает Sorted.Reserve(LevelSequences.Num())
203 Перебор — for (TSharedPtr<IDatasmithLevelSequenceElement>& LevelSequence : LevelSequences)
205   Вызывает AddLevelSequence(LevelSequence, Sorted, Processed)
208 Вызывает LevelSequences.Reset()
209 Записывает в LevelSequences значение MoveTemp(Sorted)
```

<a id="sym-241789"></a>

## UE::DatasmithInterchange::AnimUtils::FAnimationCurvesHelper::FAnimationCurvesHelper

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithAnimationUtils.cpp, строка 215 · function

```
UE::DatasmithInterchange::AnimUtils::FAnimationCurvesHelper::FAnimationCurvesHelper(const IDatasmithTransformAnimationElement & InAnimation,const FFrameRate & InSrcFrameRate,TArray<FRichCurve> & InCurves)
```

AST · строки 215–221

```
216 Инициализирует — : Animation(InAnimation) , SrcFrameRate(InSrcFrameRate) , Curves(InCurves)
220 Вызывает ensure(Curves.Num() == 9)
```

<a id="sym-241790"></a>

## UE::DatasmithInterchange::AnimUtils::FAnimationCurvesHelper::FillCurves

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithAnimationUtils.cpp, строка 223 · function

```
bool UE::DatasmithInterchange::AnimUtils::FAnimationCurvesHelper::FillCurves(EDatasmithTransformType TransformType)
```

AST · строки 223–326

```
225 Объявляет — bool bIsValidAnimation = false;
226 Объявляет — const int32 NumFrames = Animation.GetFramesCount(TransformType);
228 Цикл — for (int32 FrameIndex = 0; FrameIndex < NumFrames; ++FrameIndex)
230   Если (Animation.GetFrame(TransformType, FrameIndex).IsValid())
232     Записывает в bIsValidAnimation значение true
233     Выходит из ближайшего цикла или switch — break;
237 Если (!bIsValidAnimation)
239   Возвращает false
242 Операция — static_assert((int)ERichCurveInterpMode::RCIM_Linear == (int)EDatasmithCurveInterpMode::Linear, "INVALID_ENUM_VALUE");
243 Операция — static_assert((int)ERichCurveInterpMode::RCIM_Constant == (int)EDatasmithCurveInterpMode::Constant, "INVALID_ENUM_VALUE");
244 Операция — static_assert((int)ERichCurveInterpMode::RCIM_Cubic == (int)EDatasmithCurveInterpMode::Cubic, "INVALID_ENUM_VALUE");
246 Объявляет — const ERichCurveInterpMode Interpolation = (ERichCurveInterpMode)Animation.GetCurveInterpMode(TransformType);
248 Объявляет — TFunction<FKeyHandle(FRichCurve&, float, float)> AddKey = [Interpolation](FRichCurve& Curve, float KeyTime, float KeyValue) -> FKeyHandle { FKeyHandle KeyHandle = Curve.AddKey(KeyTime, KeyValue); Curve.SetKeyInterpMode(KeyHandle, Interpolation); return KeyHandle; };
256 Объявляет — const int32 CurveOffset = TransformType == EDatasmithTransformType::Translation ? 0 : (TransformType == EDatasmithTransformType::Rotation ? 3 : 6);
258 Объявляет — FRichCurve& XCurve = Curves[CurveOffset + 0];
259 Объявляет — FRichCurve& YCurve = Curves[CurveOffset + 1];
260 Объявляет — FRichCurve& ZCurve = Curves[CurveOffset + 2];
264 Если (EDatasmithTransformType::Rotation == TransformType)
266   Объявляет — FKeyHandle XPrevKeyHandle;
267   Объявляет — FKeyHandle YPrevKeyHandle;
268   Объявляет — FKeyHandle ZPrevKeyHandle;
269   Объявляет — int32 StartIndex = 1;
271   Цикл — for (int32 FrameIndex = 0; FrameIndex < NumFrames; ++FrameIndex)
273     Объявляет — const FDatasmithTransformFrameInfo& FrameInfo = Animation.GetFrame(TransformType, FrameIndex);
274     Если (FrameInfo.IsValid())
276       Объявляет — const float FrameTime = SrcFrameRate.AsSeconds(FrameInfo.FrameNumber);
278       Записывает в XPrevKeyHandle значение AddKey(XCurve, FrameTime, FrameInfo.X)
279       Записывает в YPrevKeyHandle значение AddKey(YCurve, FrameTime, FrameInfo.Y)
280       Записывает в ZPrevKeyHandle значение AddKey(ZCurve, FrameTime, FrameInfo.Z)
282       Выходит из ближайшего цикла или switch — break;
285     Операция — ++StartIndex
288   Цикл — for (int32 FrameIndex = StartIndex; FrameIndex < NumFrames; ++FrameIndex)
290     Объявляет — const FDatasmithTransformFrameInfo& FrameInfo = Animation.GetFrame(TransformType, FrameIndex);
291     Если (FrameInfo.IsValid())
293       Объявляет — const float FrameTime = SrcFrameRate.AsSeconds(FrameInfo.FrameNumber);
295       Объявляет — float KeyValue = FrameInfo.X;
296       Вызывает FMath::WindRelativeAnglesDegrees(XCurve.GetKeyValue(XPrevKeyHandle), KeyValue)
297       Записывает в XPrevKeyHandle значение AddKey(XCurve, FrameTime, KeyValue)
299       Записывает в KeyValue значение FrameInfo.Y
300       Вызывает FMath::WindRelativeAnglesDegrees(YCurve.GetKeyValue(YPrevKeyHandle), KeyValue)
301       Записывает в YPrevKeyHandle значение AddKey(YCurve, FrameTime, KeyValue)
303       Записывает в KeyValue значение FrameInfo.Z
304       Вызывает FMath::WindRelativeAnglesDegrees(ZCurve.GetKeyValue(ZPrevKeyHandle), KeyValue)
305       Записывает в ZPrevKeyHandle значение AddKey(ZCurve, FrameTime, KeyValue)
309 Иначе
311   Цикл — for (int32 FrameIndex = 0; FrameIndex < NumFrames; ++FrameIndex)
313     Объявляет — const FDatasmithTransformFrameInfo& FrameInfo = Animation.GetFrame(TransformType, FrameIndex);
314     Если (FrameInfo.IsValid())
316       Объявляет — const float FrameTime = SrcFrameRate.AsSeconds(FrameInfo.FrameNumber);
318       Вызывает AddKey(XCurve, FrameTime, FrameInfo.X)
319       Вызывает AddKey(YCurve, FrameTime, FrameInfo.Y)
320       Вызывает AddKey(ZCurve, FrameTime, FrameInfo.Z)
325 Возвращает true
```

<a id="sym-241791"></a>

## UE::DatasmithInterchange::AnimUtils::FAnimationCurvesHelper::FillCurves::__anon73824c620102

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithAnimationUtils.cpp, строка 249 · function

```
FKeyHandle UE::DatasmithInterchange::AnimUtils::FAnimationCurvesHelper::FillCurves::__anon73824c620102(FRichCurve& Curve, float KeyTime, float KeyValue)
```

Лямбда AST · строки 249–254

```
248 Захват лямбды — [Interpolation]
250 Объявляет — FKeyHandle KeyHandle = Curve.AddKey(KeyTime, KeyValue);
251 Вызывает Curve.SetKeyInterpMode(KeyHandle, Interpolation)
253 Возвращает KeyHandle
```

<a id="sym-241792"></a>

## UE::DatasmithInterchange::AnimUtils::GetAnimationPayloadData

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithAnimationUtils.cpp, строка 334 · function

```
bool UE::DatasmithInterchange::AnimUtils::GetAnimationPayloadData(const IDatasmithBaseAnimationElement & AnimationElement,float FrameRate,TArray<FRichCurve> & Curves)
```

AST · строки 334–354

```
336 Объявляет — using namespace UE::Interchange::Animation;
338 Если (AnimationElement.IsSubType(EDatasmithElementAnimationSubType::TransformAnimation))
340   Объявляет — const IDatasmithTransformAnimationElement& TransformAnimation = static_cast<const IDatasmithTransformAnimationElement&>(AnimationElement);
342   Вызывает Curves.SetNum(9)
344   Объявляет — FAnimationCurvesHelper Helper(TransformAnimation, ConvertSampleRateToFrameRate(FrameRate), Curves);
346   Вызывает Helper.FillCurves(EDatasmithTransformType::Translation)
347   Вызывает Helper.FillCurves(EDatasmithTransformType::Rotation)
348   Вызывает Helper.FillCurves(EDatasmithTransformType::Scale)
350   Возвращает true
353 Возвращает false
```

<a id="sym-241793"></a>

## UE::DatasmithInterchange::AnimUtils::GetAnimationPayloadData

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithAnimationUtils.cpp, строка 356 · function

```
bool UE::DatasmithInterchange::AnimUtils::GetAnimationPayloadData(const IDatasmithBaseAnimationElement & AnimationElement,float FloatFrameRate,TArray<FInterchangeStepCurve> & StepCurves)
```

AST · строки 356–389

```
358 Объявляет — using namespace UE::Interchange::Animation;
360 Если (AnimationElement.IsSubType(EDatasmithElementAnimationSubType::VisibilityAnimation))
362   Объявляет — const IDatasmithVisibilityAnimationElement& VisibilityAnimation = static_cast<const IDatasmithVisibilityAnimationElement&>(AnimationElement);
363   Объявляет — const FFrameRate FrameRate = ConvertSampleRateToFrameRate(FloatFrameRate);
365   Объявляет — FInterchangeStepCurve& Curve = StepCurves.AddDefaulted_GetRef();
367   Объявляет — const int32 NumFrames = VisibilityAnimation.GetFramesCount();
369   Объявляет — TArray<float>& KeyTimes = Curve.KeyTimes;
370   Вызывает KeyTimes.Reserve(NumFrames)
372   Объявляет — TArray<bool>& BooleanValues = Curve.BooleanKeyValues.Emplace();
373   Вызывает BooleanValues.Reserve(NumFrames)
375   Цикл — for (int32 FrameIndex = 0; FrameIndex < NumFrames; ++FrameIndex)
377     Объявляет — const FDatasmithVisibilityFrameInfo& FrameInfo = VisibilityAnimation.GetFrame(FrameIndex);
378     Если (FrameInfo.IsValid())
380       Вызывает KeyTimes.Add(FrameRate.AsSeconds(FrameInfo.FrameNumber))
381       Вызывает BooleanValues.Add(FrameInfo.bVisible)
385   Возвращает true
388 Возвращает false
```

<a id="sym-241794"></a>

## UE::DatasmithInterchange::AnimUtils::GetAnimationPayloadData

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithAnimationUtils.cpp, строка 391 · function

```
bool UE::DatasmithInterchange::AnimUtils::GetAnimationPayloadData(const IDatasmithBaseAnimationElement & AnimationElement,float FrameRate,EInterchangeAnimationPayLoadType PayLoadType,UE::Interchange::FAnimationPayloadData & PayLoadData)
```

AST · строки 391–409

```
393 Выбор ветви — switch (PayLoadType)
395   Ветка EInterchangeAnimationPayLoadType::CURVE
396   Ветка EInterchangeAnimationPayLoadType::MORPHTARGETCURVE
397     Возвращает GetAnimationPayloadData(AnimationElement, FrameRate, PayLoadData.Curves)
399   Ветка EInterchangeAnimationPayLoadType::STEPCURVE
400     Возвращает GetAnimationPayloadData(AnimationElement, FrameRate, PayLoadData.StepCurves)
402   Ветка EInterchangeAnimationPayLoadType::BAKED
403   Ветка EInterchangeAnimationPayLoadType::NONE
404   Ветка default
405     Выходит из ближайшего цикла или switch — break;
408 Возвращает false
```

<a id="sym-241795"></a>

## UE::DatasmithInterchange::AnimUtils::TranslateLevelSequences

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithAnimationUtils.cpp, строка 411 · function

```
void UE::DatasmithInterchange::AnimUtils::TranslateLevelSequences(TArray<TSharedPtr<IDatasmithLevelSequenceElement>> & LevelSequences,UInterchangeBaseNodeContainer & BaseNodeContainer,TMap<FString,UE::DatasmithInterchange::AnimUtils::FAnimationPayloadDesc> & AnimationPayLoadMapping)
```

AST · строки 411–437

```
413 Объявляет — FLevelSequenceImportHelper LevelSequenceHelper(BaseNodeContainer);
416 Вызывает LevelSequenceHelper.Sort(LevelSequences)
418 Перебор — for (TSharedPtr<IDatasmithLevelSequenceElement>& SequenceElement : LevelSequences)
420   Если (!SequenceElement || SequenceElement->GetAnimationsCount() == 0)
422     Переходит к следующей итерации — continue;
425   Объявляет — UInterchangeAnimationTrackSetNode* SequenceNode = NewObject< UInterchangeAnimationTrackSetNode >(&BaseNodeContainer);
426   Если (ensure(SequenceNode))
428     Объявляет — const FString SequenceName = SequenceElement->GetName();
429     Объявляет — const FString SequenceNodeUid = NodeUtils::GetLevelSequenceUid(*SequenceName);
430     Вызывает BaseNodeContainer.SetupNode(SequenceNode, SequenceNodeUid, SequenceElement->GetLabel(), EInterchangeNodeContainerType::TranslatedScene)
432     Вызывает LevelSequenceHelper.ProcessLevelSequence(SequenceElement, SequenceNode)
436 Записывает в AnimationPayLoadMapping значение MoveTemp(LevelSequenceHelper.PayLoadsMap)
```

<a id="sym-241796"></a>

## UInterchangeDatasmithAreaLightFactory::GetFactoryClass

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithAreaLightFactory.cpp, строка 17 · function

```
UClass * UInterchangeDatasmithAreaLightFactory::GetFactoryClass() const
```

AST · строки 17–30

```
19 Объявляет — FSoftObjectPath LightShapeBlueprintRef = FSoftObjectPath(TEXT("/DatasmithContent/Datasmith/DatasmithArealight.DatasmithArealight"));
20 Объявляет — UBlueprint* LightShapeBlueprint = Cast< UBlueprint >(LightShapeBlueprintRef.ResolveObject());
24 Если (!LightShapeBlueprint)
26   Возвращает nullptr
29 Возвращает LightShapeBlueprint->GeneratedClass
```

<a id="sym-241797"></a>

## UInterchangeDatasmithAreaLightFactory::ProcessActor

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithAreaLightFactory.cpp, строка 32 · function

```
UObject * UInterchangeDatasmithAreaLightFactory::ProcessActor(AActor & SpawnedActor,const UInterchangeActorFactoryNode & FactoryNode,const UInterchangeBaseNodeContainer & NodeContainer,const FImportSceneObjectsParams & Params)
```

AST · строки 32–86

```
36 Объявляет — const UInterchangeDatasmithAreaLightFactoryNode* AreaLightFactoryNode = Cast<UInterchangeDatasmithAreaLightFactoryNode>(&FactoryNode);
37 Если (!AreaLightFactoryNode)
39   Возвращает nullptr
42 Объявляет — ADatasmithAreaLightActor* AreaLightActor = Cast<ADatasmithAreaLightActor>(&SpawnedActor);
43 Если (!AreaLightActor)
45   Возвращает nullptr
50 Вызывает AreaLightActor->UnregisterAllComponents(true)
53 Объявляет — FString IESTextureUid;
54 Если (AreaLightFactoryNode->GetCustomIESTexture(IESTextureUid))
56   Если (const UInterchangeBaseNode* IESTextureNode = NodeContainer.GetNode(IESTextureUid))
58     Объявляет — TArray<FString> TargetNodesUid;
59     Вызывает IESTextureNode->GetTargetNodeUids(TargetNodesUid)
60     Перебор — for (const FString& TargetNodeUid : TargetNodesUid)
62       Если (UInterchangeTextureFactoryNode* TextureFactoryNode = Cast<UInterchangeTextureFactoryNode>(NodeContainer.GetFactoryNode(TargetNodeUid)))
64         Объявляет — FSoftObjectPath TextureReferenceObject;
65         Вызывает TextureFactoryNode->GetCustomReferenceObject(TextureReferenceObject)
66         Если (UTextureLightProfile* TextureLightProfile = Cast<UTextureLightProfile>(TextureReferenceObject.TryLoad()))
68           Записывает в AreaLightActor->IESTexture значение TextureLightProfile
69           Выходит из ближайшего цикла или switch — break;
77 Вызывает AreaLightFactoryNode->ApplyAllCustomAttributeToObject(AreaLightActor)
79 Вызывает AreaLightActor->RegisterAllComponents()
80 Ветка препроцессора — #if WITH_EDITOR
81   Вызывает AreaLightActor->RerunConstructionScripts()
85 Возвращает Super::ProcessActor(SpawnedActor, FactoryNode, NodeContainer, Params)
```

<a id="sym-241798"></a>

## UInterchangeDatasmithAreaLightFactoryNode::GetTypeName

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithAreaLightFactoryNode.cpp, строка 25 · function

```
FString UInterchangeDatasmithAreaLightFactoryNode::GetTypeName() const
```

AST · строки 25–29

```
27 Объявляет — const FString TypeName = TEXT("DatasmithAreaLightFactoryNode");
28 Возвращает TypeName
```

<a id="sym-241799"></a>

## UInterchangeDatasmithAreaLightFactoryNode::GetObjectClass

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithAreaLightFactoryNode.cpp, строка 31 · function

```
UClass * UInterchangeDatasmithAreaLightFactoryNode::GetObjectClass() const
```

AST · строки 31–43

```
33 Объявляет — FSoftObjectPath LightShapeBlueprintRef = FSoftObjectPath(TEXT("/DatasmithContent/Datasmith/DatasmithArealight.DatasmithArealight"));
34 Объявляет — UBlueprint* LightShapeBlueprint = Cast<UBlueprint>(LightShapeBlueprintRef.ResolveObject());
37 Если (!ensure(LightShapeBlueprint))
39   Возвращает nullptr
42 Возвращает LightShapeBlueprint->GeneratedClass
```

<a id="sym-241800"></a>

## UInterchangeDatasmithAreaLightFactoryNode::GetCustomLightType

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithAreaLightFactoryNode.cpp, строка 45 · function

```
bool UInterchangeDatasmithAreaLightFactoryNode::GetCustomLightType(EDatasmithAreaLightActorType & OutAttributeValue) const
```

AST · строки 45–51

```
47 Объявляет — uint8 AttributeValue = 0;
48 Объявляет — bool bSuccess = [this, &AttributeValue]() { IMPLEMENT_NODE_ATTRIBUTE_GETTER(LightType, uint8); }();
49 Записывает в OutAttributeValue значение static_cast<EDatasmithAreaLightActorType>(AttributeValue)
50 Возвращает bSuccess
```

<a id="sym-241801"></a>

## UInterchangeDatasmithAreaLightFactoryNode::GetCustomLightType::__anone028bdc00102

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithAreaLightFactoryNode.cpp, строка 48 · function

```
UInterchangeDatasmithAreaLightFactoryNode::GetCustomLightType::__anone028bdc00102()
```

Лямбда AST · строки 48–48

```
48 Захват лямбды — [this, &AttributeValue]
48 Вызывает IMPLEMENT_NODE_ATTRIBUTE_GETTER(LightType, uint8)
```

<a id="sym-241802"></a>

## UInterchangeDatasmithAreaLightFactoryNode::SetCustomLightType

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithAreaLightFactoryNode.cpp, строка 53 · function

```
bool UInterchangeDatasmithAreaLightFactoryNode::SetCustomLightType(const EDatasmithAreaLightActorType & InAttributeValue,bool bAddApplyDelegate)
```

AST · строки 53–57

```
55 Объявляет — uint8 AttributeValue = static_cast<uint8>(InAttributeValue);
56 Вызывает IMPLEMENT_NODE_ATTRIBUTE_SETTER(UInterchangeDatasmithAreaLightFactoryNode, LightType, uint8, ADatasmithAreaLightActor)
```

<a id="sym-241803"></a>

## UInterchangeDatasmithAreaLightFactoryNode::GetCustomLightShape

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithAreaLightFactoryNode.cpp, строка 59 · function

```
bool UInterchangeDatasmithAreaLightFactoryNode::GetCustomLightShape(EDatasmithAreaLightActorShape & OutAttributeValue) const
```

AST · строки 59–65

```
61 Объявляет — uint8 AttributeValue = 0;
62 Объявляет — bool bSuccess = [this, &AttributeValue]() { IMPLEMENT_NODE_ATTRIBUTE_GETTER(LightShape, uint8); }();
63 Записывает в OutAttributeValue значение static_cast<EDatasmithAreaLightActorShape>(AttributeValue)
64 Возвращает bSuccess
```

<a id="sym-241804"></a>

## UInterchangeDatasmithAreaLightFactoryNode::GetCustomLightShape::__anone028bdc00202

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithAreaLightFactoryNode.cpp, строка 62 · function

```
UInterchangeDatasmithAreaLightFactoryNode::GetCustomLightShape::__anone028bdc00202()
```

Лямбда AST · строки 62–62

```
62 Захват лямбды — [this, &AttributeValue]
62 Вызывает IMPLEMENT_NODE_ATTRIBUTE_GETTER(LightShape, uint8)
```

<a id="sym-241805"></a>

## UInterchangeDatasmithAreaLightFactoryNode::SetCustomLightShape

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithAreaLightFactoryNode.cpp, строка 67 · function

```
bool UInterchangeDatasmithAreaLightFactoryNode::SetCustomLightShape(const EDatasmithAreaLightActorShape & InAttributeValue,bool bAddApplyDelegate)
```

AST · строки 67–71

```
69 Объявляет — uint8 AttributeValue = static_cast<uint8>(InAttributeValue);
70 Вызывает IMPLEMENT_NODE_ATTRIBUTE_SETTER(UInterchangeDatasmithAreaLightFactoryNode, LightShape, uint8, ADatasmithAreaLightActor)
```

<a id="sym-241806"></a>

## UInterchangeDatasmithAreaLightFactoryNode::GetCustomDimensions

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithAreaLightFactoryNode.cpp, строка 73 · function

```
bool UInterchangeDatasmithAreaLightFactoryNode::GetCustomDimensions(FVector2D & AttributeValue) const
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_GETTER с аргументами Dimensions, FVector2D. Сам вызов записан как отдельная инструкция.

AST · строки 73–76

```
75 Вызывает IMPLEMENT_NODE_ATTRIBUTE_GETTER(Dimensions, FVector2D)
```

<a id="sym-241807"></a>

## UInterchangeDatasmithAreaLightFactoryNode::SetCustomDimensions

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithAreaLightFactoryNode.cpp, строка 78 · function

```
bool UInterchangeDatasmithAreaLightFactoryNode::SetCustomDimensions(const FVector2D & AttributeValue,bool bAddApplyDelegate)
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_SETTER с аргументами UInterchangeDatasmithAreaLightFactoryNode, Dimensions, FVector2D, ADatasmithAreaLightActor. Сам вызов записан как отдельная инструкция.

AST · строки 78–81

```
80 Вызывает IMPLEMENT_NODE_ATTRIBUTE_SETTER(UInterchangeDatasmithAreaLightFactoryNode, Dimensions, FVector2D, ADatasmithAreaLightActor)
```

<a id="sym-241808"></a>

## UInterchangeDatasmithAreaLightFactoryNode::GetCustomIntensity

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithAreaLightFactoryNode.cpp, строка 83 · function

```
bool UInterchangeDatasmithAreaLightFactoryNode::GetCustomIntensity(float & AttributeValue) const
```

AST с фрагментами · строки 83–86

```
85 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(Intensity, float)
85 Операция — ;
```

<a id="sym-241809"></a>

## UInterchangeDatasmithAreaLightFactoryNode::SetCustomIntensity

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithAreaLightFactoryNode.cpp, строка 88 · function

```
bool UInterchangeDatasmithAreaLightFactoryNode::SetCustomIntensity(const float & AttributeValue,bool bAddApplyDelegate)
```

AST с фрагментами · строки 88–91

```
90 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER(UInterchangeDatasmithAreaLightFactoryNode, Intensity, float, ADatasmithAreaLightActor)
90 Операция — ;
```

<a id="sym-241810"></a>

## UInterchangeDatasmithAreaLightFactoryNode::GetCustomIntensityUnits

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithAreaLightFactoryNode.cpp, строка 93 · function

```
bool UInterchangeDatasmithAreaLightFactoryNode::GetCustomIntensityUnits(ELightUnits & OutAttributeValue) const
```

AST · строки 93–99

```
95 Объявляет — uint8 AttributeValue = 0;
96 Объявляет — bool bSuccess = [this, &AttributeValue]() { IMPLEMENT_NODE_ATTRIBUTE_GETTER(IntensityUnits, uint8); }();
97 Записывает в OutAttributeValue значение static_cast<ELightUnits>(AttributeValue)
98 Возвращает bSuccess
```

<a id="sym-241811"></a>

## UInterchangeDatasmithAreaLightFactoryNode::GetCustomIntensityUnits::__anone028bdc00302

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithAreaLightFactoryNode.cpp, строка 96 · function

```
UInterchangeDatasmithAreaLightFactoryNode::GetCustomIntensityUnits::__anone028bdc00302()
```

Лямбда AST · строки 96–96

```
96 Захват лямбды — [this, &AttributeValue]
96 Вызывает IMPLEMENT_NODE_ATTRIBUTE_GETTER(IntensityUnits, uint8)
```

<a id="sym-241812"></a>

## UInterchangeDatasmithAreaLightFactoryNode::SetCustomIntensityUnits

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithAreaLightFactoryNode.cpp, строка 101 · function

```
bool UInterchangeDatasmithAreaLightFactoryNode::SetCustomIntensityUnits(const ELightUnits & InAttributeValue,bool bAddApplyDelegate)
```

AST · строки 101–105

```
103 Объявляет — uint8 AttributeValue = static_cast<uint8>(InAttributeValue);
104 Вызывает IMPLEMENT_NODE_ATTRIBUTE_SETTER(UInterchangeDatasmithAreaLightFactoryNode, IntensityUnits, uint8, ADatasmithAreaLightActor)
```

<a id="sym-241813"></a>

## UInterchangeDatasmithAreaLightFactoryNode::GetCustomColor

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithAreaLightFactoryNode.cpp, строка 107 · function

```
bool UInterchangeDatasmithAreaLightFactoryNode::GetCustomColor(FLinearColor & AttributeValue) const
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_GETTER с аргументами Color, FLinearColor. Сам вызов записан как отдельная инструкция.

AST · строки 107–110

```
109 Вызывает IMPLEMENT_NODE_ATTRIBUTE_GETTER(Color, FLinearColor)
```

<a id="sym-241814"></a>

## UInterchangeDatasmithAreaLightFactoryNode::SetCustomColor

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithAreaLightFactoryNode.cpp, строка 112 · function

```
bool UInterchangeDatasmithAreaLightFactoryNode::SetCustomColor(const FLinearColor & AttributeValue,bool bAddApplyDelegate)
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_SETTER с аргументами UInterchangeDatasmithAreaLightFactoryNode, Color, FLinearColor, ADatasmithAreaLightActor. Сам вызов записан как отдельная инструкция.

AST · строки 112–115

```
114 Вызывает IMPLEMENT_NODE_ATTRIBUTE_SETTER(UInterchangeDatasmithAreaLightFactoryNode, Color, FLinearColor, ADatasmithAreaLightActor)
```

<a id="sym-241815"></a>

## UInterchangeDatasmithAreaLightFactoryNode::GetCustomTemperature

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithAreaLightFactoryNode.cpp, строка 117 · function

```
bool UInterchangeDatasmithAreaLightFactoryNode::GetCustomTemperature(float & AttributeValue) const
```

AST с фрагментами · строки 117–120

```
119 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(Temperature, float)
119 Операция — ;
```

<a id="sym-241816"></a>

## UInterchangeDatasmithAreaLightFactoryNode::SetCustomTemperature

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithAreaLightFactoryNode.cpp, строка 122 · function

```
bool UInterchangeDatasmithAreaLightFactoryNode::SetCustomTemperature(const float & AttributeValue,bool bAddApplyDelegate)
```

AST с фрагментами · строки 122–125

```
124 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER(UInterchangeDatasmithAreaLightFactoryNode, Temperature, float, ADatasmithAreaLightActor)
124 Операция — ;
```

<a id="sym-241817"></a>

## UInterchangeDatasmithAreaLightFactoryNode::GetCustomIESTexture

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithAreaLightFactoryNode.cpp, строка 127 · function

```
bool UInterchangeDatasmithAreaLightFactoryNode::GetCustomIESTexture(FString & AttributeValue) const
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_GETTER с аргументами IESTexture, FString. Сам вызов записан как отдельная инструкция.

AST · строки 127–130

```
129 Вызывает IMPLEMENT_NODE_ATTRIBUTE_GETTER(IESTexture, FString)
```

<a id="sym-241818"></a>

## UInterchangeDatasmithAreaLightFactoryNode::SetCustomIESTexture

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithAreaLightFactoryNode.cpp, строка 132 · function

```
bool UInterchangeDatasmithAreaLightFactoryNode::SetCustomIESTexture(const FString & AttributeValue)
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE с аргументами IESTexture, FString. Сам вызов записан как отдельная инструкция.

AST · строки 132–135

```
134 Вызывает IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(IESTexture, FString)
```

<a id="sym-241819"></a>

## UInterchangeDatasmithAreaLightFactoryNode::GetCustomUseIESBrightness

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithAreaLightFactoryNode.cpp, строка 137 · function

```
bool UInterchangeDatasmithAreaLightFactoryNode::GetCustomUseIESBrightness(bool & AttributeValue) const
```

AST с фрагментами · строки 137–140

```
139 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(bUseIESBrightness, bool)
139 Операция — ;
```

<a id="sym-241820"></a>

## UInterchangeDatasmithAreaLightFactoryNode::SetCustomUseIESBrightness

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithAreaLightFactoryNode.cpp, строка 142 · function

```
bool UInterchangeDatasmithAreaLightFactoryNode::SetCustomUseIESBrightness(const bool & AttributeValue,bool bAddApplyDelegate)
```

AST с фрагментами · строки 142–145

```
144 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER(UInterchangeDatasmithAreaLightFactoryNode, bUseIESBrightness, bool, ADatasmithAreaLightActor)
144 Операция — ;
```

<a id="sym-241821"></a>

## UInterchangeDatasmithAreaLightFactoryNode::GetCustomIESBrightnessScale

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithAreaLightFactoryNode.cpp, строка 147 · function

```
bool UInterchangeDatasmithAreaLightFactoryNode::GetCustomIESBrightnessScale(float & AttributeValue) const
```

AST с фрагментами · строки 147–150

```
149 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(IESBrightnessScale, float)
149 Операция — ;
```

<a id="sym-241822"></a>

## UInterchangeDatasmithAreaLightFactoryNode::SetCustomIESBrightnessScale

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithAreaLightFactoryNode.cpp, строка 152 · function

```
bool UInterchangeDatasmithAreaLightFactoryNode::SetCustomIESBrightnessScale(const float & AttributeValue,bool bAddApplyDelegate)
```

AST с фрагментами · строки 152–155

```
154 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER(UInterchangeDatasmithAreaLightFactoryNode, IESBrightnessScale, float, ADatasmithAreaLightActor)
154 Операция — ;
```

<a id="sym-241823"></a>

## UInterchangeDatasmithAreaLightFactoryNode::GetCustomRotation

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithAreaLightFactoryNode.cpp, строка 157 · function

```
bool UInterchangeDatasmithAreaLightFactoryNode::GetCustomRotation(FRotator & AttributeValue) const
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_GETTER с аргументами Rotation, FRotator. Сам вызов записан как отдельная инструкция.

AST · строки 157–160

```
159 Вызывает IMPLEMENT_NODE_ATTRIBUTE_GETTER(Rotation, FRotator)
```

<a id="sym-241824"></a>

## UInterchangeDatasmithAreaLightFactoryNode::SetCustomRotation

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithAreaLightFactoryNode.cpp, строка 162 · function

```
bool UInterchangeDatasmithAreaLightFactoryNode::SetCustomRotation(const FRotator & AttributeValue,bool bAddApplyDelegate)
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_SETTER с аргументами UInterchangeDatasmithAreaLightFactoryNode, Rotation, FRotator, ADatasmithAreaLightActor. Сам вызов записан как отдельная инструкция.

AST · строки 162–165

```
164 Вызывает IMPLEMENT_NODE_ATTRIBUTE_SETTER(UInterchangeDatasmithAreaLightFactoryNode, Rotation, FRotator, ADatasmithAreaLightActor)
```

<a id="sym-241825"></a>

## UInterchangeDatasmithAreaLightFactoryNode::GetCustomSourceRadius

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithAreaLightFactoryNode.cpp, строка 167 · function

```
bool UInterchangeDatasmithAreaLightFactoryNode::GetCustomSourceRadius(float & AttributeValue) const
```

AST с фрагментами · строки 167–170

```
169 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(SourceRadius, float)
169 Операция — ;
```

<a id="sym-241826"></a>

## UInterchangeDatasmithAreaLightFactoryNode::SetCustomSourceRadius

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithAreaLightFactoryNode.cpp, строка 172 · function

```
bool UInterchangeDatasmithAreaLightFactoryNode::SetCustomSourceRadius(const float & AttributeValue,bool bAddApplyDelegate)
```

AST с фрагментами · строки 172–175

```
174 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER(UInterchangeDatasmithAreaLightFactoryNode, SourceRadius, float, ADatasmithAreaLightActor)
174 Операция — ;
```

<a id="sym-241827"></a>

## UInterchangeDatasmithAreaLightFactoryNode::GetCustomSourceLength

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithAreaLightFactoryNode.cpp, строка 177 · function

```
bool UInterchangeDatasmithAreaLightFactoryNode::GetCustomSourceLength(float & AttributeValue) const
```

AST с фрагментами · строки 177–180

```
179 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(SourceLength, float)
179 Операция — ;
```

<a id="sym-241828"></a>

## UInterchangeDatasmithAreaLightFactoryNode::SetCustomSourceLength

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithAreaLightFactoryNode.cpp, строка 182 · function

```
bool UInterchangeDatasmithAreaLightFactoryNode::SetCustomSourceLength(const float & AttributeValue,bool bAddApplyDelegate)
```

AST с фрагментами · строки 182–185

```
184 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER(UInterchangeDatasmithAreaLightFactoryNode, SourceLength, float, ADatasmithAreaLightActor)
184 Операция — ;
```

<a id="sym-241829"></a>

## UInterchangeDatasmithAreaLightFactoryNode::GetCustomAttenuationRadius

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithAreaLightFactoryNode.cpp, строка 187 · function

```
bool UInterchangeDatasmithAreaLightFactoryNode::GetCustomAttenuationRadius(float & AttributeValue) const
```

AST с фрагментами · строки 187–190

```
189 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(AttenuationRadius, float)
189 Операция — ;
```

<a id="sym-241830"></a>

## UInterchangeDatasmithAreaLightFactoryNode::SetCustomAttenuationRadius

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithAreaLightFactoryNode.cpp, строка 192 · function

```
bool UInterchangeDatasmithAreaLightFactoryNode::SetCustomAttenuationRadius(const float & AttributeValue,bool bAddApplyDelegate)
```

AST с фрагментами · строки 192–195

```
194 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER(UInterchangeDatasmithAreaLightFactoryNode, AttenuationRadius, float, ADatasmithAreaLightActor)
194 Операция — ;
```

<a id="sym-241831"></a>

## UInterchangeDatasmithAreaLightFactoryNode::GetCustomSpotlightInnerAngle

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithAreaLightFactoryNode.cpp, строка 197 · function

```
bool UInterchangeDatasmithAreaLightFactoryNode::GetCustomSpotlightInnerAngle(float & AttributeValue) const
```

AST с фрагментами · строки 197–200

```
199 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(SpotlightInnerAngle, float)
199 Операция — ;
```

<a id="sym-241832"></a>

## UInterchangeDatasmithAreaLightFactoryNode::SetCustomSpotlightInnerAngle

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithAreaLightFactoryNode.cpp, строка 202 · function

```
bool UInterchangeDatasmithAreaLightFactoryNode::SetCustomSpotlightInnerAngle(const float & AttributeValue,bool bAddApplyDelegate)
```

AST с фрагментами · строки 202–205

```
204 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER(UInterchangeDatasmithAreaLightFactoryNode, SpotlightInnerAngle, float, ADatasmithAreaLightActor)
204 Операция — ;
```

<a id="sym-241833"></a>

## UInterchangeDatasmithAreaLightFactoryNode::GetCustomSpotlightOuterAngle

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithAreaLightFactoryNode.cpp, строка 207 · function

```
bool UInterchangeDatasmithAreaLightFactoryNode::GetCustomSpotlightOuterAngle(float & AttributeValue) const
```

AST с фрагментами · строки 207–210

```
209 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(SpotlightOuterAngle, float)
209 Операция — ;
```

<a id="sym-241834"></a>

## UInterchangeDatasmithAreaLightFactoryNode::SetCustomSpotlightOuterAngle

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithAreaLightFactoryNode.cpp, строка 212 · function

```
bool UInterchangeDatasmithAreaLightFactoryNode::SetCustomSpotlightOuterAngle(const float & AttributeValue,bool bAddApplyDelegate)
```

AST с фрагментами · строки 212–215

```
214 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER(UInterchangeDatasmithAreaLightFactoryNode, SpotlightOuterAngle, float, ADatasmithAreaLightActor)
214 Операция — ;
```

<a id="sym-241835"></a>

## UInterchangeDatasmithAreaLightFactoryNode::CopyWithObject

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithAreaLightFactoryNode.cpp, строка 217 · function

```
void UInterchangeDatasmithAreaLightFactoryNode::CopyWithObject(const UInterchangeFactoryBaseNode * SourceNode,UObject * Object)
```

AST с фрагментами · строки 217–239

```
219 Вызывает Super::CopyWithObject(SourceNode, Object)
221 Если (const UInterchangeDatasmithAreaLightFactoryNode* ActorFactoryNode = Cast<UInterchangeDatasmithAreaLightFactoryNode>(SourceNode))
223   Вызывает COPY_NODE_DELEGATES(ActorFactoryNode, LightType, EDatasmithAreaLightActorType, ADatasmithAreaLightActor)
224   Вызывает COPY_NODE_DELEGATES(ActorFactoryNode, LightShape, EDatasmithAreaLightActorShape, ADatasmithAreaLightActor)
225   Вызывает COPY_NODE_DELEGATES(ActorFactoryNode, Dimensions, FVector2D, ADatasmithAreaLightActor)
226   Фрагмент с неоднозначным синтаксисом — COPY_NODE_DELEGATES(ActorFactoryNode, Intensity, float, ADatasmithAreaLightActor)
227   Вызывает COPY_NODE_DELEGATES(ActorFactoryNode, IntensityUnits, ELightUnits, ADatasmithAreaLightActor)
228   Вызывает COPY_NODE_DELEGATES(ActorFactoryNode, Color, FLinearColor, ADatasmithAreaLightActor)
229   Фрагмент с неоднозначным синтаксисом — COPY_NODE_DELEGATES(ActorFactoryNode, Temperature, float, ADatasmithAreaLightActor) COPY_NODE_DELEGATES(ActorFactoryNode, bUseIESBrightness, bool, ADatasmithAreaLightActor) COPY_NODE_DELEGATES(ActorFactoryNode, IESBrightnessScale, float, ADatasmithAreaLightActor)
232   Вызывает COPY_NODE_DELEGATES(ActorFactoryNode, Rotation, FRotator, ADatasmithAreaLightActor)
233   Фрагмент с неоднозначным синтаксисом — COPY_NODE_DELEGATES(ActorFactoryNode, SourceRadius, float, ADatasmithAreaLightActor) COPY_NODE_DELEGATES(ActorFactoryNode, SourceLength, float, ADatasmithAreaLightActor) COPY_NODE_DELEGATES(ActorFactoryNode, AttenuationRadius, float, ADatasmithAreaLightActor) COPY_NODE_DELEGATES(ActorFactoryNode, SpotlightInnerAngle, float, ADatasmithAreaLightActor) COPY_NODE_DELEGATES(ActorFactoryNode, SpotlightOuterAngle, float, ADatasmithAreaLightActor)
```

<a id="sym-241836"></a>

## UInterchangeDatasmithAreaLightNode::GetCustomLightType

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithAreaLightNode.cpp, строка 16 · function

```
bool UInterchangeDatasmithAreaLightNode::GetCustomLightType(EDatasmithAreaLightActorType & OutAttributeValue) const
```

AST · строки 16–22

```
18 Объявляет — uint8 AttributeValue = 0;
19 Объявляет — bool bSuccess = [this, &AttributeValue]() { IMPLEMENT_NODE_ATTRIBUTE_GETTER(LightType, uint8); }();
20 Записывает в OutAttributeValue значение static_cast<EDatasmithAreaLightActorType>(AttributeValue)
21 Возвращает bSuccess
```

<a id="sym-241837"></a>

## UInterchangeDatasmithAreaLightNode::GetCustomLightType::__anon11eccfe80102

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithAreaLightNode.cpp, строка 19 · function

```
UInterchangeDatasmithAreaLightNode::GetCustomLightType::__anon11eccfe80102()
```

Лямбда AST · строки 19–19

```
19 Захват лямбды — [this, &AttributeValue]
19 Вызывает IMPLEMENT_NODE_ATTRIBUTE_GETTER(LightType, uint8)
```

<a id="sym-241838"></a>

## UInterchangeDatasmithAreaLightNode::SetCustomLightType

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithAreaLightNode.cpp, строка 24 · function

```
bool UInterchangeDatasmithAreaLightNode::SetCustomLightType(const EDatasmithAreaLightActorType & InAttributeValue,bool bAddApplyDelegate)
```

AST · строки 24–28

```
26 Объявляет — uint8 AttributeValue = static_cast<uint8>(InAttributeValue);
27 Вызывает IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(LightType, uint8)
```

<a id="sym-241839"></a>

## UInterchangeDatasmithAreaLightNode::GetCustomLightShape

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithAreaLightNode.cpp, строка 30 · function

```
bool UInterchangeDatasmithAreaLightNode::GetCustomLightShape(EDatasmithAreaLightActorShape & OutAttributeValue) const
```

AST · строки 30–36

```
32 Объявляет — uint8 AttributeValue = 0;
33 Объявляет — bool bSuccess = [this, &AttributeValue]() { IMPLEMENT_NODE_ATTRIBUTE_GETTER(LightShape, uint8); }();
34 Записывает в OutAttributeValue значение static_cast<EDatasmithAreaLightActorShape>(AttributeValue)
35 Возвращает bSuccess
```

<a id="sym-241840"></a>

## UInterchangeDatasmithAreaLightNode::GetCustomLightShape::__anon11eccfe80202

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithAreaLightNode.cpp, строка 33 · function

```
UInterchangeDatasmithAreaLightNode::GetCustomLightShape::__anon11eccfe80202()
```

Лямбда AST · строки 33–33

```
33 Захват лямбды — [this, &AttributeValue]
33 Вызывает IMPLEMENT_NODE_ATTRIBUTE_GETTER(LightShape, uint8)
```

<a id="sym-241841"></a>

## UInterchangeDatasmithAreaLightNode::SetCustomLightShape

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithAreaLightNode.cpp, строка 38 · function

```
bool UInterchangeDatasmithAreaLightNode::SetCustomLightShape(const EDatasmithAreaLightActorShape & InAttributeValue,bool bAddApplyDelegate)
```

AST · строки 38–42

```
40 Объявляет — uint8 AttributeValue = static_cast<uint8>(InAttributeValue);
41 Вызывает IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(LightShape, uint8)
```

<a id="sym-241842"></a>

## UInterchangeDatasmithAreaLightNode::GetCustomDimensions

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithAreaLightNode.cpp, строка 44 · function

```
bool UInterchangeDatasmithAreaLightNode::GetCustomDimensions(FVector2D & AttributeValue) const
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_GETTER с аргументами Dimensions, FVector2D. Сам вызов записан как отдельная инструкция.

AST · строки 44–47

```
46 Вызывает IMPLEMENT_NODE_ATTRIBUTE_GETTER(Dimensions, FVector2D)
```

<a id="sym-241843"></a>

## UInterchangeDatasmithAreaLightNode::SetCustomDimensions

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithAreaLightNode.cpp, строка 49 · function

```
bool UInterchangeDatasmithAreaLightNode::SetCustomDimensions(const FVector2D & AttributeValue,bool bAddApplyDelegate)
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE с аргументами Dimensions, FVector2D. Сам вызов записан как отдельная инструкция.

AST · строки 49–52

```
51 Вызывает IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(Dimensions, FVector2D)
```

<a id="sym-241844"></a>

## UInterchangeDatasmithAreaLightNode::GetCustomColor

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithAreaLightNode.cpp, строка 54 · function

```
bool UInterchangeDatasmithAreaLightNode::GetCustomColor(FLinearColor & AttributeValue) const
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_GETTER с аргументами Color, FLinearColor. Сам вызов записан как отдельная инструкция.

AST · строки 54–57

```
56 Вызывает IMPLEMENT_NODE_ATTRIBUTE_GETTER(Color, FLinearColor)
```

<a id="sym-241845"></a>

## UInterchangeDatasmithAreaLightNode::SetCustomColor

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithAreaLightNode.cpp, строка 59 · function

```
bool UInterchangeDatasmithAreaLightNode::SetCustomColor(const FLinearColor & AttributeValue,bool bAddApplyDelegate)
```

Передаёт управление IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE с аргументами Color, FLinearColor. Сам вызов записан как отдельная инструкция.

AST · строки 59–62

```
61 Вызывает IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(Color, FLinearColor)
```

<a id="sym-241846"></a>

## UInterchangeDatasmithAreaLightNode::GetCustomSourceRadius

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithAreaLightNode.cpp, строка 64 · function

```
bool UInterchangeDatasmithAreaLightNode::GetCustomSourceRadius(float & AttributeValue) const
```

AST с фрагментами · строки 64–67

```
66 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(SourceRadius, float)
66 Операция — ;
```

<a id="sym-241847"></a>

## UInterchangeDatasmithAreaLightNode::SetCustomSourceRadius

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithAreaLightNode.cpp, строка 69 · function

```
bool UInterchangeDatasmithAreaLightNode::SetCustomSourceRadius(const float & AttributeValue,bool bAddApplyDelegate)
```

AST с фрагментами · строки 69–72

```
71 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(SourceRadius, float)
71 Операция — ;
```

<a id="sym-241848"></a>

## UInterchangeDatasmithAreaLightNode::GetCustomSourceLength

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithAreaLightNode.cpp, строка 74 · function

```
bool UInterchangeDatasmithAreaLightNode::GetCustomSourceLength(float & AttributeValue) const
```

AST с фрагментами · строки 74–77

```
76 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(SourceLength, float)
76 Операция — ;
```

<a id="sym-241849"></a>

## UInterchangeDatasmithAreaLightNode::SetCustomSourceLength

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithAreaLightNode.cpp, строка 79 · function

```
bool UInterchangeDatasmithAreaLightNode::SetCustomSourceLength(const float & AttributeValue,bool bAddApplyDelegate)
```

AST с фрагментами · строки 79–82

```
81 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(SourceLength, float)
81 Операция — ;
```

<a id="sym-241850"></a>

## UInterchangeDatasmithAreaLightNode::GetCustomSpotlightInnerAngle

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithAreaLightNode.cpp, строка 84 · function

```
bool UInterchangeDatasmithAreaLightNode::GetCustomSpotlightInnerAngle(float & AttributeValue) const
```

AST с фрагментами · строки 84–87

```
86 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(SpotlightInnerAngle, float)
86 Операция — ;
```

<a id="sym-241851"></a>

## UInterchangeDatasmithAreaLightNode::SetCustomSpotlightInnerAngle

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithAreaLightNode.cpp, строка 89 · function

```
bool UInterchangeDatasmithAreaLightNode::SetCustomSpotlightInnerAngle(const float & AttributeValue,bool bAddApplyDelegate)
```

AST с фрагментами · строки 89–92

```
91 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(SpotlightInnerAngle, float)
91 Операция — ;
```

<a id="sym-241852"></a>

## UInterchangeDatasmithAreaLightNode::GetCustomSpotlightOuterAngle

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithAreaLightNode.cpp, строка 94 · function

```
bool UInterchangeDatasmithAreaLightNode::GetCustomSpotlightOuterAngle(float & AttributeValue) const
```

AST с фрагментами · строки 94–97

```
96 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_GETTER(SpotlightOuterAngle, float)
96 Операция — ;
```

<a id="sym-241853"></a>

## UInterchangeDatasmithAreaLightNode::SetCustomSpotlightOuterAngle

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithAreaLightNode.cpp, строка 99 · function

```
bool UInterchangeDatasmithAreaLightNode::SetCustomSpotlightOuterAngle(const float & AttributeValue,bool bAddApplyDelegate)
```

AST с фрагментами · строки 99–102

```
101 Фрагмент с неоднозначным синтаксисом — IMPLEMENT_NODE_ATTRIBUTE_SETTER_NODELEGATE(SpotlightOuterAngle, float)
101 Операция — ;
```

<a id="sym-241854"></a>

## FInterchangeDatasmithTranslatorSettingsCustomization::MakeInstance

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithCustomizations.cpp, строка 14 · function

```
TSharedRef<IDetailCustomization> FInterchangeDatasmithTranslatorSettingsCustomization::MakeInstance()
```

AST · строки 14–17

```
16 Возвращает MakeShareable(new FInterchangeDatasmithTranslatorSettingsCustomization())
```

<a id="sym-241855"></a>

## FInterchangeDatasmithTranslatorSettingsCustomization::CustomizeDetails

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithCustomizations.cpp, строка 19 · function

```
void FInterchangeDatasmithTranslatorSettingsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 19–54

```
21 Объявляет — TArray<TWeakObjectPtr<UObject>> EditingObjects;
22 Вызывает DetailBuilder.GetObjectsBeingCustomized(EditingObjects)
23 Вызывает ensure(EditingObjects.Num() == 1)
25 Объявляет — UInterchangeDatasmithTranslatorSettings* TranslatorSettings = Cast<UInterchangeDatasmithTranslatorSettings>(EditingObjects[0].Get());
27 Если (!ensure(TranslatorSettings && TranslatorSettings->DatasmithOption))
29   Завершает вызов без значения
32 Объявляет — TSharedRef<IPropertyHandle> DatasmithOptionHandle = DetailBuilder.GetProperty(TEXT("DatasmithOption"), UInterchangeDatasmithTranslatorSettings::StaticClass());
34 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
36 Объявляет — FDetailsViewArgs DetailsViewArgs;
37 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
38 Записывает в DetailsViewArgs.bAllowSearch значение false
39 Объявляет — TSharedPtr<IDetailsView> DetailsView = PropertyEditorModule.CreateDetailView(DetailsViewArgs);
41 Вызывает DetailsView->OnFinishedChangingProperties().AddLambda([DatasmithOptionHandle](const FPropertyChangedEvent& InPropertyChangedEvent) { DatasmithOptionHandle->NotifyFinishedChangingProperties(); })
46 Вызывает DetailsView->SetObject(TranslatorSettings->DatasmithOption)
48 Объявляет — IDetailPropertyRow* DetailPropertyRow = DetailBuilder.EditDefaultProperty(DatasmithOptionHandle);
50 Операция — DetailPropertyRow->CustomWidget() [ DetailsView.ToSharedRef() ]
```

<a id="sym-241856"></a>

## FInterchangeDatasmithTranslatorSettingsCustomization::CustomizeDetails::__anona3ccd05d0102

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithCustomizations.cpp, строка 42 · function

```
FInterchangeDatasmithTranslatorSettingsCustomization::CustomizeDetails::__anona3ccd05d0102(const FPropertyChangedEvent& InPropertyChangedEvent)
```

Лямбда AST · строки 42–44

```
41 Захват лямбды — [DatasmithOptionHandle]
43 Вызывает DatasmithOptionHandle->NotifyFinishedChangingProperties()
```

<a id="sym-241857"></a>

## FInterchangeDatasmithTranslatorSettingsCustomization::MakeInstance

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithCustomizations.h, строка 20 · prototype

```
TSharedRef<IDetailCustomization> FInterchangeDatasmithTranslatorSettingsCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0242.md#sym-241854)

Комментарий исходника

```
Creates an instance of this class
```

<a id="sym-241858"></a>

## FInterchangeDatasmithTranslatorSettingsCustomization::CustomizeDetails

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithCustomizations.h, строка 23 · prototype

```
void FInterchangeDatasmithTranslatorSettingsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0242.md#sym-241855)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-241859"></a>

## UInterchangeDatasmithLevelPipeline::ExecutePipeline

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithLevelPipeline.cpp, строка 22 · function

```
void UInterchangeDatasmithLevelPipeline::ExecutePipeline(UInterchangeBaseNodeContainer * NodeContainer,const TArray<UInterchangeSourceData * > & InSourceDatas,const FString & ContentBasePath)
```

AST · строки 22–55

```
24 Объявляет — using namespace UE::DatasmithInterchange;
26 Вызывает Super::ExecutePipeline(NodeContainer, InSourceDatas, ContentBasePath)
29 Перебор — for (UInterchangeMeshActorFactoryNode* MeshActorFactoryNode : NodeUtils::GetNodes<UInterchangeMeshActorFactoryNode>(NodeContainer))
32   Объявляет — TArray<FString> TargetNodes;
33   Вызывает MeshActorFactoryNode->GetTargetNodeUids(TargetNodes)
34   Если (TargetNodes.Num() == 0)
36     Переходит к следующей итерации — continue;
39   Объявляет — const UInterchangeSceneNode* SceneNode = Cast<UInterchangeSceneNode>(NodeContainer->GetNode(TargetNodes[0]));
40   Если (!SceneNode)
42     Переходит к следующей итерации — continue;
45   Объявляет — FString MaterialUid;
46   Если (!SceneNode->GetStringAttribute(MeshUtils::MeshMaterialAttrName, MaterialUid))
48     Переходит к следующей итерации — continue;
51   Объявляет — const FString MaterialFactoryUid = UInterchangeMaterialFactoryNode::GetMaterialFactoryNodeUidFromMaterialNodeUid(MaterialUid);
52   Вызывает MeshActorFactoryNode->AddFactoryDependencyUid(MaterialFactoryUid)
53   Вызывает MeshActorFactoryNode->AddStringAttribute(MeshUtils::MeshMaterialAttrName, MaterialFactoryUid)
```

<a id="sym-241860"></a>

## UInterchangeDatasmithLevelPipeline::ExecutePostImportPipeline

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithLevelPipeline.cpp, строка 57 · function

```
void UInterchangeDatasmithLevelPipeline::ExecutePostImportPipeline(const UInterchangeBaseNodeContainer * NodeContainer,const FString & FactoryNodeKey,UObject * CreatedAsset,bool bIsAReimport)
```

AST · строки 57–140

```
59 Объявляет — using namespace UE::DatasmithInterchange;
61 Если (!NodeContainer || !CreatedAsset)
63   Завершает вызов без значения
66 Вызывает Super::ExecutePostImportPipeline(NodeContainer, FactoryNodeKey, CreatedAsset, bIsAReimport)
69 Объявляет — AStaticMeshActor* MeshActor = Cast<AStaticMeshActor>(CreatedAsset);
70 Объявляет — UStaticMeshComponent* MeshComponent = MeshActor ? MeshActor->GetStaticMeshComponent() : nullptr;
71 Объявляет — UStaticMesh* StaticMesh = MeshComponent ? MeshComponent->GetStaticMesh().Get() : nullptr;
72 Если (MeshActor && MeshComponent && StaticMesh)
74   Объявляет — const UInterchangeMeshActorFactoryNode* FactoryNode = Cast<UInterchangeMeshActorFactoryNode>(NodeContainer->GetFactoryNode(FactoryNodeKey));
75   Если (!FactoryNode)
77     Завершает вызов без значения
80   Объявляет — FString MaterialFactoryUid;
81   Если (!FactoryNode->GetStringAttribute(MeshUtils::MeshMaterialAttrName, MaterialFactoryUid))
83     Завершает вызов без значения
86   Объявляет — const UInterchangeBaseMaterialFactoryNode* MaterialFactoryNode = Cast< UInterchangeBaseMaterialFactoryNode>(NodeContainer->GetFactoryNode(MaterialFactoryUid));
87   Если (!MaterialFactoryNode)
89     Завершает вызов без значения
91   Объявляет — FSoftObjectPath MaterialFactoryNodeReferenceObject;
92   Вызывает MaterialFactoryNode->GetCustomReferenceObject(MaterialFactoryNodeReferenceObject)
93   Если (UMaterialInterface* MaterialInterface = Cast<UMaterialInterface>(MaterialFactoryNodeReferenceObject.ResolveObject()))
95     Объявляет — const TArray<FStaticMaterial>& StaticMaterials = StaticMesh->GetStaticMaterials();
96     Цикл — for (int32 Index = 0; Index < StaticMaterials.Num(); ++Index)
98       Вызывает MeshComponent->SetMaterial(Index, MaterialInterface)
104 Если (const UInterchangeLevelSequenceFactoryNode* FactoryNode = Cast<UInterchangeLevelSequenceFactoryNode>(NodeContainer->GetFactoryNode(FactoryNodeKey)))
106   Объявляет — FSoftObjectPath FactoryNodeReferenceObject;
107   Вызывает FactoryNode->GetCustomReferenceObject(FactoryNodeReferenceObject)
108   Если (FactoryNodeReferenceObject.TryLoad() == CreatedAsset)
110     Объявляет — TArray<FString> AnimationTrackUids;
111     Вызывает FactoryNode->GetCustomAnimationTrackUids(AnimationTrackUids)
113     Перебор — for (const FString& AnimationTrackUid : AnimationTrackUids)
115       Если (const UInterchangeBaseNode* TranslatedNode = NodeContainer->GetNode(AnimationTrackUid))
117         Если (const UInterchangeTransformAnimationTrackNode* TransformTrackNode = Cast<UInterchangeTransformAnimationTrackNode>(TranslatedNode))
119           Объявляет — FString ActorNodeUid;
120           Если (TransformTrackNode->GetCustomActorDependencyUid(ActorNodeUid))
122             Объявляет — const FString ActorFactoryNodeUid = UInterchangeFactoryBaseNode::BuildFactoryNodeUid(ActorNodeUid);
123             Объявляет — const UInterchangeFactoryBaseNode* ActorFactoryNode = Cast<UInterchangeFactoryBaseNode>(NodeContainer->GetNode(ActorFactoryNodeUid));
125             Если (ActorFactoryNode)
127               Объявляет — FSoftObjectPath ActorFactoryNodeReferenceObject;
128               Вызывает ActorFactoryNode->GetCustomReferenceObject(FactoryNodeReferenceObject)
129               Если (ADatasmithAreaLightActor* DatasmithAreaLightActor = Cast<ADatasmithAreaLightActor>(ActorFactoryNodeReferenceObject.TryLoad()))
131                 Записывает в DatasmithAreaLightActor->Mobility значение EComponentMobility::Movable
```

<a id="sym-241861"></a>

## UInterchangeDatasmithLevelPipeline::CreateActorFactoryNode

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithLevelPipeline.cpp, строка 142 · function

```
UInterchangeActorFactoryNode * UInterchangeDatasmithLevelPipeline::CreateActorFactoryNode(const UInterchangeBaseNode * TranslatedAssetNode) const
```

AST · строки 142–157

```
144 Если (!ensure(BaseNodeContainer))
146   Возвращает nullptr
149 Если (TranslatedAssetNode && TranslatedAssetNode->IsA<UInterchangeDatasmithAreaLightNode>())
151   Возвращает NewObject<UInterchangeDatasmithAreaLightFactoryNode>(BaseNodeContainer, NAME_None)
153 Иначе
155   Возвращает Super::CreateActorFactoryNode(TranslatedAssetNode)
```

<a id="sym-241862"></a>

## UInterchangeDatasmithLevelPipeline::SetUpFactoryNode

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithLevelPipeline.cpp, строка 159 · function

```
void UInterchangeDatasmithLevelPipeline::SetUpFactoryNode(UInterchangeActorFactoryNode * ActorFactoryNode,const UInterchangeSceneNode * SceneNode,const UInterchangeBaseNode * TranslatedAssetNode,bool bIsRootJoint) const
```

AST · строки 159–172

```
162 Если (const UInterchangeDatasmithAreaLightNode* AreaLightNode = Cast<UInterchangeDatasmithAreaLightNode>(TranslatedAssetNode))
164   Объявляет — UInterchangeDatasmithAreaLightFactoryNode* AreaLightFactory = Cast<UInterchangeDatasmithAreaLightFactoryNode>(ActorFactoryNode);
165   Вызывает ensure(AreaLightFactory)
166   Вызывает SetupAreaLight(AreaLightFactory, AreaLightNode)
168 Иначе
170   Вызывает Super::SetUpFactoryNode(ActorFactoryNode, SceneNode, TranslatedAssetNode, bIsRootJoint)
```

<a id="sym-241863"></a>

## UE::Interchange::AreaLightUtils::GetLightActorType

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithLevelPipeline.cpp, строка 210 · function

```
EDatasmithAreaLightActorType UE::Interchange::AreaLightUtils::GetLightActorType(const EDatasmithAreaLightActorType LightType)
```

AST · строки 210–234

```
212 Объявляет — EDatasmithAreaLightActorType LightActorType = EDatasmithAreaLightActorType::Point;
214 Выбор ветви — switch (LightType)
216   Ветка EDatasmithAreaLightActorType::Spot
217     Записывает в LightActorType значение EDatasmithAreaLightActorType::Spot
218     Выходит из ближайшего цикла или switch — break;
220   Ветка EDatasmithAreaLightActorType::Point
221     Записывает в LightActorType значение EDatasmithAreaLightActorType::Point
222     Выходит из ближайшего цикла или switch — break;
224   Ветка EDatasmithAreaLightActorType::IES_DEPRECATED
225     Записывает в LightActorType значение EDatasmithAreaLightActorType::Point
226     Выходит из ближайшего цикла или switch — break;
228   Ветка EDatasmithAreaLightActorType::Rect
229     Записывает в LightActorType значение EDatasmithAreaLightActorType::Rect
230     Выходит из ближайшего цикла или switch — break;
233 Возвращает LightActorType
```

<a id="sym-241864"></a>

## UInterchangeDatasmithLevelPipeline::SetupAreaLight

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithLevelPipeline.cpp, строка 237 · function

```
void UInterchangeDatasmithLevelPipeline::SetupAreaLight(UInterchangeDatasmithAreaLightFactoryNode * FactoryNode,const UInterchangeDatasmithAreaLightNode * TranslatedNode) const
```

AST с фрагментами · строки 237–265

```
239 Объявляет — using namespace UE::Interchange::AreaLightUtils;
241 Вызывает APPLY_FACTORY_ATTRIBUTE_WITH_MODIFIER(LightType, EDatasmithAreaLightActorType, GetLightActorType)
242 Вызывает APPLY_FACTORY_ATTRIBUTE(LightShape, EDatasmithAreaLightActorShape)
243 Вызывает APPLY_FACTORY_ATTRIBUTE(Dimensions, FVector2D)
245 Фрагмент с неоднозначным синтаксисом — APPLY_FACTORY_ATTRIBUTE(Intensity, float)
245 Операция — ;
246 Объявляет — EInterchangeLightUnits IntensityUnits;
247 Если (TranslatedNode->GetCustomIntensityUnits(IntensityUnits))
249   Вызывает FactoryNode->SetCustomIntensityUnits(ELightUnits(IntensityUnits))
251 Вызывает APPLY_FACTORY_ATTRIBUTE(Color, FLinearColor)
252 Фрагмент с неоднозначным синтаксисом — APPLY_FACTORY_ATTRIBUTE(Temperature, float)
252 Операция — ;
254 Вызывает APPLY_FACTORY_ATTRIBUTE(IESTexture, FString)
255 Фрагмент с неоднозначным синтаксисом — APPLY_FACTORY_ATTRIBUTE(UseIESBrightness, bool)
255 Операция — ;
256 Фрагмент с неоднозначным синтаксисом — APPLY_FACTORY_ATTRIBUTE(IESBrightnessScale, float)
256 Операция — ;
257 Вызывает APPLY_FACTORY_ATTRIBUTE(Rotation, FRotator)
259 Фрагмент с неоднозначным синтаксисом — APPLY_FACTORY_ATTRIBUTE_WITH_VALIDATION(SourceRadius, float, SourceRadius > 0.0f)
259 Операция — ;
260 Фрагмент с неоднозначным синтаксисом — APPLY_FACTORY_ATTRIBUTE_WITH_VALIDATION(SourceLength, float, SourceLength > 0.0f)
260 Операция — ;
261 Фрагмент с неоднозначным синтаксисом — APPLY_FACTORY_ATTRIBUTE_WITH_VALIDATION(AttenuationRadius, float, AttenuationRadius > 0.0f)
261 Операция — ;
263 Фрагмент с неоднозначным синтаксисом — APPLY_FACTORY_ATTRIBUTE(SpotlightInnerAngle, float)
263 Операция — ;
264 Фрагмент с неоднозначным синтаксисом — APPLY_FACTORY_ATTRIBUTE(SpotlightOuterAngle, float)
264 Операция — ;
```

<a id="sym-241865"></a>

## UInterchangeDatasmithLevelPipeline::ExecutePipeline

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithLevelPipeline.h, строка 25 · prototype

```
void UInterchangeDatasmithLevelPipeline::ExecutePipeline(UInterchangeBaseNodeContainer * BaseNodeContainer,const TArray<UInterchangeSourceData * > & SourceDatas,const FString & ContentBasePath)
```

[Разбор связанной реализации](symbols-0242.md#sym-241859)

<a id="sym-241866"></a>

## UInterchangeDatasmithLevelPipeline::ExecutePostImportPipeline

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithLevelPipeline.h, строка 26 · prototype

```
void UInterchangeDatasmithLevelPipeline::ExecutePostImportPipeline(const UInterchangeBaseNodeContainer * BaseNodeContainer,const FString & NodeKey,UObject * CreatedAsset,bool bIsAReimport)
```

[Разбор связанной реализации](symbols-0242.md#sym-241860)

<a id="sym-241867"></a>

## UInterchangeDatasmithLevelPipeline::CreateActorFactoryNode

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithLevelPipeline.h, строка 28 · prototype

```
UInterchangeActorFactoryNode * UInterchangeDatasmithLevelPipeline::CreateActorFactoryNode(const UInterchangeBaseNode * TranslatedAssetNode) const
```

[Разбор связанной реализации](symbols-0242.md#sym-241861)

<a id="sym-241868"></a>

## UInterchangeDatasmithLevelPipeline::SetUpFactoryNode

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithLevelPipeline.h, строка 30 · prototype

```
void UInterchangeDatasmithLevelPipeline::SetUpFactoryNode(UInterchangeActorFactoryNode * ActorFactoryNode,const UInterchangeSceneNode * SceneNode,const UInterchangeBaseNode * TranslatedAssetNode,bool bIsRootJoint=false) const
```

[Разбор связанной реализации](symbols-0242.md#sym-241862)

<a id="sym-241869"></a>

## UInterchangeDatasmithLevelPipeline::SetupAreaLight

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithLevelPipeline.h, строка 34 · prototype

```
void UInterchangeDatasmithLevelPipeline::SetupAreaLight(UInterchangeDatasmithAreaLightFactoryNode * AreaLightFactoryNode,const UInterchangeDatasmithAreaLightNode * AreaLightNode) const
```

[Разбор связанной реализации](symbols-0242.md#sym-241864)

<a id="sym-241870"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogInterchangeDatasmith,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-241871"></a>

## UE::DatasmithInterchange::MaterialUtils::FPbrMaterialHelper::FConnectionData::ConnectDefaultOuputToInput

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithMaterialNode.cpp, строка 67 · function

```
void UE::DatasmithInterchange::MaterialUtils::FPbrMaterialHelper::FConnectionData::ConnectDefaultOuputToInput(const FString & OutputNodeUid) const
```

Передаёт управление UInterchangeShaderPortsAPI::ConnectDefaultOuputToInput с аргументами InputNode, InputName, OutputNodeUid. Сам вызов записан как отдельная инструкция.

AST · строки 67–70

```
69 Вызывает UInterchangeShaderPortsAPI::ConnectDefaultOuputToInput(InputNode, InputName, OutputNodeUid)
```

<a id="sym-241872"></a>

## UE::DatasmithInterchange::MaterialUtils::FPbrMaterialHelper::FConnectionData::ConnectOuputToInput

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithMaterialNode.cpp, строка 72 · function

```
void UE::DatasmithInterchange::MaterialUtils::FPbrMaterialHelper::FConnectionData::ConnectOuputToInput(const FString & OutputNodeUid,const FName & OutputName) const
```

AST · строки 72–75

```
74 Вызывает UInterchangeShaderPortsAPI::ConnectOuputToInputByName(InputNode, InputName, OutputNodeUid, OutputName.ToString())
```

<a id="sym-241873"></a>

## UE::DatasmithInterchange::MaterialUtils::FPbrMaterialHelper::FConnectionData::ConnectOuputToInput

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithMaterialNode.cpp, строка 77 · function

```
void UE::DatasmithInterchange::MaterialUtils::FPbrMaterialHelper::FConnectionData::ConnectOuputToInput(const FString & OutputNodeUid,int32 OutputIndex) const
```

Передаёт управление UInterchangeShaderPortsAPI::ConnectOuputToInputByIndex с аргументами InputNode, InputName, OutputNodeUid, OutputIndex. Сам вызов записан как отдельная инструкция.

AST · строки 77–80

```
79 Вызывает UInterchangeShaderPortsAPI::ConnectOuputToInputByIndex(InputNode, InputName, OutputNodeUid, OutputIndex)
```

<a id="sym-241874"></a>

## UE::DatasmithInterchange::MaterialUtils::FPbrMaterialHelper::FPbrMaterialHelper

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithMaterialNode.cpp, строка 83 · prototype

```
UE::DatasmithInterchange::MaterialUtils::FPbrMaterialHelper::FPbrMaterialHelper(UInterchangeShaderNode & MaterialNode,IDatasmithUEPbrMaterialElement & InMaterialElement)
```

[Разбор связанной реализации](symbols-0242.md#sym-241889)

<a id="sym-241875"></a>

## UE::DatasmithInterchange::MaterialUtils::FPbrMaterialHelper::ConnectExpression

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithMaterialNode.cpp, строка 85 · prototype

```
void UE::DatasmithInterchange::MaterialUtils::FPbrMaterialHelper::ConnectExpression(const IDatasmithMaterialExpressionTexture & DatasmithExpression,const FConnectionData & ConnectionData,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-0242.md#sym-241890)

<a id="sym-241876"></a>

## UE::DatasmithInterchange::MaterialUtils::FPbrMaterialHelper::ConnectExpression

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithMaterialNode.cpp, строка 87 · prototype

```
void UE::DatasmithInterchange::MaterialUtils::FPbrMaterialHelper::ConnectExpression(const IDatasmithMaterialExpressionTextureCoordinate & DatasmithExpression,const FConnectionData & ConnectionData)
```

[Разбор связанной реализации](symbols-0242.md#sym-241891)

<a id="sym-241877"></a>

## UE::DatasmithInterchange::MaterialUtils::FPbrMaterialHelper::ConnectExpression

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithMaterialNode.cpp, строка 89 · prototype

```
void UE::DatasmithInterchange::MaterialUtils::FPbrMaterialHelper::ConnectExpression(const IDatasmithMaterialExpressionFlattenNormal & DatasmithExpression,const FConnectionData & ConnectionData)
```

[Разбор связанной реализации](symbols-0242.md#sym-241892)

<a id="sym-241878"></a>

## UE::DatasmithInterchange::MaterialUtils::FPbrMaterialHelper::ConnectExpression

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithMaterialNode.cpp, строка 91 · prototype

```
void UE::DatasmithInterchange::MaterialUtils::FPbrMaterialHelper::ConnectExpression(const IDatasmithMaterialExpressionGeneric & DatasmithExpression,const FConnectionData & ConnectionData,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-0242.md#sym-241897)

<a id="sym-241879"></a>

## UE::DatasmithInterchange::MaterialUtils::FPbrMaterialHelper::ConnectExpression

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithMaterialNode.cpp, строка 93 · prototype

```
void UE::DatasmithInterchange::MaterialUtils::FPbrMaterialHelper::ConnectExpression(const IDatasmithMaterialExpressionFunctionCall & DatasmithExpression,const FConnectionData & ConnectionData,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-0242.md#sym-241898)

<a id="sym-241880"></a>

## UE::DatasmithInterchange::MaterialUtils::FPbrMaterialHelper::ConnectExpression

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithMaterialNode.cpp, строка 95 · prototype

```
void UE::DatasmithInterchange::MaterialUtils::FPbrMaterialHelper::ConnectExpression(const IDatasmithMaterialExpressionCustom & DatasmithExpression,const FConnectionData & ConnectionData,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-0242.md#sym-241899)

<a id="sym-241881"></a>

## UE::DatasmithInterchange::MaterialUtils::FPbrMaterialHelper::ConnectExpression

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithMaterialNode.cpp, строка 97 · prototype

```
void UE::DatasmithInterchange::MaterialUtils::FPbrMaterialHelper::ConnectExpression(const IDatasmithMaterialExpression * MaterialExpression,const FConnectionData & ConnectionData,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-0242.md#sym-241900)

<a id="sym-241882"></a>

## UE::DatasmithInterchange::MaterialUtils::FPbrMaterialHelper::FindClass

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithMaterialNode.cpp, строка 99 · prototype

```
UClass * UE::DatasmithInterchange::MaterialUtils::FPbrMaterialHelper::FindClass(const TCHAR * ClassName)
```

[Разбор связанной реализации](symbols-0242.md#sym-241893)

<a id="sym-241883"></a>

## UE::DatasmithInterchange::MaterialUtils::FPbrMaterialHelper::GetGenericExpressionClass

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithMaterialNode.cpp, строка 101 · prototype

```
UClass * UE::DatasmithInterchange::MaterialUtils::FPbrMaterialHelper::GetGenericExpressionClass(const TCHAR * GenericExpressionname)
```

[Разбор связанной реализации](symbols-0242.md#sym-241894)

<a id="sym-241884"></a>

## UE::DatasmithInterchange::MaterialUtils::FPbrMaterialHelper::GetDefaultMaterialExpression

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithMaterialNode.cpp, строка 103 · prototype

```
UMaterialExpression * UE::DatasmithInterchange::MaterialUtils::FPbrMaterialHelper::GetDefaultMaterialExpression(const TCHAR * GenericExpressionname)
```

[Разбор связанной реализации](symbols-0242.md#sym-241895)

<a id="sym-241885"></a>

## UE::DatasmithInterchange::MaterialUtils::FPbrMaterialHelper::BuildGenericExpression

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithMaterialNode.cpp, строка 105 · prototype

```
UInterchangeShaderNode * UE::DatasmithInterchange::MaterialUtils::FPbrMaterialHelper::BuildGenericExpression(const IDatasmithMaterialExpressionGeneric & DatasmithExpression,const UInterchangeShaderNode & ParentNode,TArray<FName> * OutputNames=nullptr)
```

[Разбор связанной реализации](symbols-0242.md#sym-241896)

<a id="sym-241886"></a>

## UE::DatasmithInterchange::MaterialUtils::FPbrMaterialHelper::CreateExpressionNode

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithMaterialNode.cpp, строка 108 · function

```
T * UE::DatasmithInterchange::MaterialUtils::FPbrMaterialHelper::CreateExpressionNode(const IDatasmithMaterialExpression & DatasmithExpression,const FString & ParentNodeUid)
```

AST · строки 108–132

```
110 Объявляет — int32* ExpressionIndexPtr = ExpresionElements.Find(&DatasmithExpression);
111 Если (!ExpressionIndexPtr)
114   Возвращает nullptr
117 Если (ProcessedExpressions[*ExpressionIndexPtr] != nullptr)
119   Возвращает Cast<T>(ProcessedExpressions[*ExpressionIndexPtr])
122 Объявляет — const FString NodeName = FDatasmithUtils::SanitizeObjectName(DatasmithExpression.GetName());
123 Объявляет — const FString NodeUid = NodeUtils::MaterialExpressionPrefix + MaterialID + TEXT("_") + FString::FromInt(*ExpressionIndexPtr) + TEXT("_") + NodeName;
125 Объявляет — UInterchangeShaderNode* ExpressionNode = NewObject< T >(&NodeContainer);
126 Вызывает NodeContainer.SetupNode(ExpressionNode, NodeUid, NodeName, EInterchangeNodeContainerType::TranslatedAsset, ParentNodeUid)
128 Вызывает ExpressionNode->AddInt32Attribute(DefaultOutputIndexAttrName, DatasmithExpression.GetDefaultOutputIndex())
129 Записывает в ProcessedExpressions[*ExpressionIndexPtr] значение ExpressionNode
131 Возвращает Cast<T>(ExpressionNode)
```

<a id="sym-241887"></a>

## UE::DatasmithInterchange::MaterialUtils::FPbrMaterialHelper::GetUEPbrImportBlendMode

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithMaterialNode.cpp, строка 134 · prototype

```
EBlendMode UE::DatasmithInterchange::MaterialUtils::FPbrMaterialHelper::GetUEPbrImportBlendMode()
```

[Разбор связанной реализации](symbols-0242.md#sym-241901)

<a id="sym-241888"></a>

## UE::DatasmithInterchange::MaterialUtils::BuildMaterialNode

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithMaterialNode.cpp, строка 137 · function

```
bool UE::DatasmithInterchange::MaterialUtils::BuildMaterialNode(IDatasmithMaterialInstanceElement & MaterialElement,UInterchangeMaterialInstanceNode & MaterialNode)
```

AST · строки 137–199

```
139 Объявляет — using namespace UE::Interchange::Materials;
141 Вызывает MaterialNode.AddInt32Attribute(MaterialTypeAttrName, int32(MaterialElement.GetMaterialType()))
142 Вызывает MaterialNode.AddInt32Attribute(MaterialQualityAttrName, int32(MaterialElement.GetQuality()))
145 Объявляет — UInterchangeBaseNodeContainer* NodeContainer = Cast<UInterchangeBaseNodeContainer>(MaterialNode.GetOuter());
146 Вызывает check(NodeContainer)
149 Цикл — for (int Index = 0; Index < MaterialElement.GetPropertiesCount(); ++Index)
151   Объявляет — const TSharedPtr< IDatasmithKeyValueProperty > Property = MaterialElement.GetProperty(Index);
152   Объявляет — const FString InputValueKey = FDatasmithUtils::SanitizeObjectName(Property->GetName());
154   Выбор ветви — switch (Property->GetPropertyType())
156     Ветка EDatasmithKeyValuePropertyType::Color
158       Объявляет — FLinearColor LinearColor;
159       Вызывает LinearColor.InitFromString(Property->GetValue())
161       Вызывает MaterialNode.AddVectorParameterValue(InputValueKey, LinearColor)
162       Выходит из ближайшего цикла или switch — break;
165     Ветка EDatasmithKeyValuePropertyType::Float
167       Вызывает MaterialNode.AddScalarParameterValue(InputValueKey, FCString::Atof(Property->GetValue()))
168       Выходит из ближайшего цикла или switch — break;
171     Ветка EDatasmithKeyValuePropertyType::Bool
173       Вызывает MaterialNode.AddStaticSwitchParameterValue(InputValueKey, FString(Property->GetValue()).ToBool())
174       Выходит из ближайшего цикла или switch — break;
177     Ветка EDatasmithKeyValuePropertyType::Integer
179       Вызывает MaterialNode.AddInt32Attribute(UInterchangeShaderPortsAPI::MakeInputValueKey(InputValueKey), FCString::Atoi(Property->GetValue()))
180       Выходит из ближайшего цикла или switch — break;
183     Ветка EDatasmithKeyValuePropertyType::Texture
185       Вызывает MaterialNode.AddTextureParameterValue(InputValueKey, Property->GetValue())
186       Выходит из ближайшего цикла или switch — break;
189     Ветка EDatasmithKeyValuePropertyType::Vector
190     Ветка EDatasmithKeyValuePropertyType::String
191     Ветка default
193       Выходит из ближайшего цикла или switch — break;
198 Возвращает true
```

<a id="sym-241889"></a>

## UE::DatasmithInterchange::MaterialUtils::FPbrMaterialHelper::FPbrMaterialHelper

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithMaterialNode.cpp, строка 201 · function

```
UE::DatasmithInterchange::MaterialUtils::FPbrMaterialHelper::FPbrMaterialHelper(UInterchangeShaderNode & MaterialNode,IDatasmithUEPbrMaterialElement & InMaterialElement)
```

AST · строки 201–216

```
202 Инициализирует — : NodeContainer(*Cast<UInterchangeBaseNodeContainer>(MaterialNode.GetOuter())) , MaterialID(MaterialNode.GetUniqueID()) , MaterialElement(InMaterialElement)
206 Объявляет — const int32 ExpressionsCount = MaterialElement.GetExpressionsCount();
207 Цикл — for (int32 ExpressionIndex = 0; ExpressionIndex < ExpressionsCount; ++ExpressionIndex)
209   Если (const IDatasmithMaterialExpression* MaterialExpression = MaterialElement.GetExpression(ExpressionIndex))
211     Вызывает ExpresionElements.Add(MaterialExpression, ExpressionIndex)
215 Вызывает ProcessedExpressions.AddZeroed(ExpressionsCount)
```

<a id="sym-241890"></a>

## UE::DatasmithInterchange::MaterialUtils::FPbrMaterialHelper::ConnectExpression

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithMaterialNode.cpp, строка 218 · function

```
void UE::DatasmithInterchange::MaterialUtils::FPbrMaterialHelper::ConnectExpression(const IDatasmithMaterialExpressionTexture & DatasmithExpression,const FConnectionData & ConnectionData,int32 OutputIndex)
```

AST · строки 218–270

```
220 Объявляет — using namespace UE::Interchange::Materials::Standard::Nodes;
222 Если (OutputIndex < 0 || OutputIndex > 5)
225   Завершает вызов без значения
228 Объявляет — UInterchangeShaderNode* ExpressionNode = CreateExpressionNode(DatasmithExpression, ConnectionData.InputNode->GetUniqueID());
229 Если (!ensure(ExpressionNode))
232   Завершает вызов без значения
235 Вызывает ExpressionNode->SetCustomShaderType(TextureSample::Name.ToString())
236 Объявляет — const bool bIsAParameter = true;
237 Объявляет — const FString TextureInputParameterName = TextureSample::Inputs::Texture.ToString();
238 Если (FPackageName::IsValidObjectPath(DatasmithExpression.GetTexturePathName()))
240   Вызывает ExpressionNode->AddStringInput(TextureInputParameterName, DatasmithExpression.GetTexturePathName(), bIsAParameter)
242 Иначе
244   Объявляет — const FString TextureUid = NodeUtils::TexturePrefix + FDatasmithUtils::SanitizeObjectName(DatasmithExpression.GetTexturePathName());
245   Если (NodeContainer.GetNode(TextureUid))
247     Вызывает ExpressionNode->AddStringInput(TextureInputParameterName, TextureUid, bIsAParameter)
249   Иначе
251     Вызывает ensure(false)
256 Объявляет — static FName OutputNames[6] = { TextureSample::Outputs::RGB, TextureSample::Outputs::R, TextureSample::Outputs::G, TextureSample::Outputs::B, TextureSample::Outputs::A, TextureSample::Outputs::RGBA };
264 Вызывает ConnectionData.ConnectOuputToInput(ExpressionNode->GetUniqueID(), OutputNames[OutputIndex])
266 Объявляет — FConnectionData CoordConnectionData{ ExpressionNode, TextureSample::Inputs::Coordinates.ToString() };
268 Объявляет — const IDatasmithExpressionInput& ExpressionInput = DatasmithExpression.GetInputCoordinate();
269 Вызывает ConnectExpression(ExpressionInput.GetExpression(), CoordConnectionData, ExpressionInput.GetOutputIndex())
```

<a id="sym-241891"></a>

## UE::DatasmithInterchange::MaterialUtils::FPbrMaterialHelper::ConnectExpression

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithMaterialNode.cpp, строка 272 · function

```
void UE::DatasmithInterchange::MaterialUtils::FPbrMaterialHelper::ConnectExpression(const IDatasmithMaterialExpressionTextureCoordinate & DatasmithExpression,const FConnectionData & ConnectionData)
```

AST · строки 272–301

```
274 Объявляет — using namespace UE::Interchange::Materials::Standard::Nodes;
276 Объявляет — UInterchangeShaderNode* ExpressionNode = CreateExpressionNode(DatasmithExpression, ConnectionData.InputNode->GetUniqueID());
277 Если (!ensure(ExpressionNode))
280   Завершает вызов без значения
283 Вызывает ExpressionNode->SetCustomShaderType(TextureCoordinate::Name.ToString())
286 Объявляет — const FString ValueKey = UInterchangeShaderPortsAPI::MakeInputValueKey(TextureCoordinate::Inputs::Index.ToString());
287 Вызывает ExpressionNode->AddInt32Attribute(ValueKey, DatasmithExpression.GetCoordinateIndex())
291 Объявляет — const FString ValueKey = UInterchangeShaderPortsAPI::MakeInputValueKey(TextureCoordinate::Inputs::UTiling.ToString());
292 Вызывает ExpressionNode->AddFloatAttribute(ValueKey, DatasmithExpression.GetUTiling())
296 Объявляет — const FString ValueKey = UInterchangeShaderPortsAPI::MakeInputValueKey(TextureCoordinate::Inputs::VTiling.ToString());
297 Вызывает ExpressionNode->AddFloatAttribute(ValueKey, DatasmithExpression.GetVTiling())
300 Вызывает ConnectionData.ConnectDefaultOuputToInput(ExpressionNode->GetUniqueID())
```

<a id="sym-241892"></a>

## UE::DatasmithInterchange::MaterialUtils::FPbrMaterialHelper::ConnectExpression

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithMaterialNode.cpp, строка 303 · function

```
void UE::DatasmithInterchange::MaterialUtils::FPbrMaterialHelper::ConnectExpression(const IDatasmithMaterialExpressionFlattenNormal & DatasmithExpression,const FConnectionData & ConnectionData)
```

AST · строки 303–331

```
305 Объявляет — using namespace UE::Interchange::Materials::Standard::Nodes;
307 Объявляет — UInterchangeShaderNode* ExpressionNode = CreateExpressionNode(DatasmithExpression, ConnectionData.InputNode->GetUniqueID());
308 Если (!ensure(ExpressionNode))
311   Завершает вызов без значения
314 Вызывает ExpressionNode->SetCustomShaderType(FlattenNormal::Name.ToString())
317 Объявляет — FConnectionData InputConnectionData{ ExpressionNode, FlattenNormal::Inputs::Normal.ToString() };
319 Объявляет — const IDatasmithExpressionInput& ExpressionInput = DatasmithExpression.GetNormal();
320 Вызывает ConnectExpression(ExpressionInput.GetExpression(), InputConnectionData, ExpressionInput.GetOutputIndex())
324 Объявляет — FConnectionData InputConnectionData{ ExpressionNode, FlattenNormal::Inputs::Flatness.ToString() };
326 Объявляет — const IDatasmithExpressionInput& ExpressionInput = DatasmithExpression.GetFlatness();
327 Вызывает ConnectExpression(ExpressionInput.GetExpression(), InputConnectionData, ExpressionInput.GetOutputIndex())
330 Вызывает ConnectionData.ConnectDefaultOuputToInput(ExpressionNode->GetUniqueID())
```

<a id="sym-241893"></a>

## UE::DatasmithInterchange::MaterialUtils::FPbrMaterialHelper::FindClass

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithMaterialNode.cpp, строка 333 · function

```
UClass * UE::DatasmithInterchange::MaterialUtils::FPbrMaterialHelper::FindClass(const TCHAR * ClassName)
```

AST · строки 333–348

```
335 Вызывает check(ClassName)
337 Если (UClass* Result = FindFirstObject<UClass>(ClassName, EFindFirstObjectOptions::None, ELogVerbosity::Warning, TEXT("Datasmith FindClass")))
339   Возвращает Result
342 Если (UObjectRedirector* RenamedClassRedirector = FindFirstObject<UObjectRedirector>(ClassName, EFindFirstObjectOptions::None, ELogVerbosity::Warning, TEXT("Datasmith FindClass")))
344   Возвращает CastChecked<UClass>(RenamedClassRedirector->DestinationObject)
347 Возвращает nullptr
```

<a id="sym-241894"></a>

## UE::DatasmithInterchange::MaterialUtils::FPbrMaterialHelper::GetGenericExpressionClass

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithMaterialNode.cpp, строка 350 · function

```
UClass * UE::DatasmithInterchange::MaterialUtils::FPbrMaterialHelper::GetGenericExpressionClass(const TCHAR * GenericExpressionname)
```

AST · строки 350–361

```
352 Объявляет — const TCHAR* MaterialExpressionCharPtr = TEXT("MaterialExpression");
353 Объявляет — const int32 MaterialExpressionLength = FCString::Strlen(MaterialExpressionCharPtr);
354 Объявляет — const int32 ExpressionNameLength = FCString::Strlen(GenericExpressionname);
356 Объявляет — FString ClassName;
357 Вызывает ClassName.Reserve(MaterialExpressionLength + ExpressionNameLength)
358 Вызывает ClassName.AppendChars(TEXT("MaterialExpression"), MaterialExpressionLength)
359 Вызывает ClassName.AppendChars(GenericExpressionname, ExpressionNameLength)
360 Возвращает FindClass(*ClassName)
```

<a id="sym-241895"></a>

## UE::DatasmithInterchange::MaterialUtils::FPbrMaterialHelper::GetDefaultMaterialExpression

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithMaterialNode.cpp, строка 363 · function

```
UMaterialExpression * UE::DatasmithInterchange::MaterialUtils::FPbrMaterialHelper::GetDefaultMaterialExpression(const TCHAR * GenericExpressionname)
```

AST · строки 363–373

```
365 Объявляет — UClass* ExpressionClass = GetGenericExpressionClass(GenericExpressionname);
367 Если (!ensure(ExpressionClass))
369   Возвращает nullptr
372 Возвращает ExpressionClass->GetDefaultObject<UMaterialExpression>()
```

<a id="sym-241896"></a>

## UE::DatasmithInterchange::MaterialUtils::FPbrMaterialHelper::BuildGenericExpression

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithMaterialNode.cpp, строка 375 · function

```
UInterchangeShaderNode * UE::DatasmithInterchange::MaterialUtils::FPbrMaterialHelper::BuildGenericExpression(const IDatasmithMaterialExpressionGeneric & DatasmithExpression,const UInterchangeShaderNode & ParentNode,TArray<FName> * OutputNames)
```

AST · строки 375–473

```
377 Объявляет — UInterchangeShaderNode* ExpressionNode = nullptr;
379 Ветка препроцессора — #if WITH_EDITOR
380   Объявляет — UMaterialExpression* MaterialExpression = GetDefaultMaterialExpression(DatasmithExpression.GetExpressionName());
382   Если (!ensure(MaterialExpression))
385     Возвращает nullptr
388   Записывает в ExpressionNode значение CreateExpressionNode(DatasmithExpression, ParentNode.GetUniqueID())
389   Если (!ensure(ExpressionNode))
392     Возвращает nullptr
395   Вызывает ExpressionNode->SetCustomShaderType(DatasmithExpression.GetExpressionName())
400   Цикл — for (int32 PropertyIndex = 0; PropertyIndex < DatasmithExpression.GetPropertiesCount(); ++PropertyIndex)
402     Объявляет — const TSharedPtr<IDatasmithKeyValueProperty> Property = DatasmithExpression.GetProperty(PropertyIndex);
404     Выбор ветви — switch (Property->GetPropertyType())
406       Ветка EDatasmithKeyValuePropertyType::Float
408         Объявляет — const FString PropertyKey = Property->GetName();
409         Объявляет — const float PropertyValue = FCString::Atof(Property->GetValue());
410         Объявляет — const bool bRequiresDelegate = true;
411         Вызывает UInterchangeUserDefinedAttributesAPI::CreateUserDefinedAttribute_Float(ExpressionNode, PropertyKey, PropertyValue,FString(), bRequiresDelegate)
412         Выходит из ближайшего цикла или switch — break;
414       Ветка EDatasmithKeyValuePropertyType::Texture
416         Объявляет — using namespace UE::Interchange::Materials::Standard::Nodes;
417         Объявляет — const FString TextureUid = NodeUtils::TexturePrefix + FDatasmithUtils::SanitizeObjectName(Property->GetValue());
418         Если (NodeContainer.GetNode(TextureUid))
422           Объявляет — const FString TextureFactoryUid = UInterchangeFactoryBaseNode::BuildFactoryNodeUid(TextureUid);
425           Вызывает UInterchangeUserDefinedAttributesAPI::CreateUserDefinedAttribute_FString(ExpressionNode, TextureSample::Inputs::Texture.ToString(), TextureFactoryUid, FString())
427         Иначе
430           Вызывает UInterchangeUserDefinedAttributesAPI::CreateUserDefinedAttribute_FString(ExpressionNode, TextureSample::Inputs::Texture.ToString(), TextureUid, FString())
432         Выходит из ближайшего цикла или switch — break;
435       Ветка EDatasmithKeyValuePropertyType::Bool
436       Ветка EDatasmithKeyValuePropertyType::Vector
437       Ветка EDatasmithKeyValuePropertyType::String
438       Ветка EDatasmithKeyValuePropertyType::Color
439       Ветка EDatasmithKeyValuePropertyType::Integer
440       Ветка default
442         Выходит из ближайшего цикла или switch — break;
448   Цикл — for (int32 InputIndex = 0; InputIndex < DatasmithExpression.GetInputCount(); ++InputIndex)
450     Если (const IDatasmithExpressionInput* ExpressionInput = DatasmithExpression.GetInput(InputIndex))
452       Объявляет — const FString InputName = MaterialExpression->GetInputName(InputIndex).ToString();
453       Объявляет — FConnectionData InputConnectionData{ ExpressionNode, InputName };
455       Вызывает ConnectExpression(ExpressionInput->GetExpression(), InputConnectionData, ExpressionInput->GetOutputIndex())
459   Если (OutputNames != nullptr)
461     Объявляет — TArray<FExpressionOutput>& Outputs = MaterialExpression->GetOutputs();
463     Вызывает OutputNames->Reserve(Outputs.Num())
465     Перебор — for (FExpressionOutput& ExpressionOutput : Outputs)
467       Вызывает OutputNames->Add(ExpressionOutput.OutputName)
472 Возвращает ExpressionNode
```

<a id="sym-241897"></a>

## UE::DatasmithInterchange::MaterialUtils::FPbrMaterialHelper::ConnectExpression

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithMaterialNode.cpp, строка 475 · function

```
void UE::DatasmithInterchange::MaterialUtils::FPbrMaterialHelper::ConnectExpression(const IDatasmithMaterialExpressionGeneric & DatasmithExpression,const FConnectionData & ConnectionData,int32 OutputIndex)
```

AST · строки 475–498

```
477 Ветка препроцессора — #if WITH_EDITOR
478   Объявляет — TArray<FName> OutputNames;
479   Объявляет — UInterchangeShaderNode* ExpressionNode = BuildGenericExpression(DatasmithExpression, *ConnectionData.InputNode, &OutputNames);
480   Если (!ensure(ExpressionNode))
483     Завершает вызов без значения
486   Если (!ensure(OutputNames.IsValidIndex(OutputIndex)))
489     Завершает вызов без значения
492   Объявляет — UMaterialExpression* MaterialExpression = GetDefaultMaterialExpression(DatasmithExpression.GetExpressionName());
495   Объявляет — FExpressionOutput& ExpressionOutput = MaterialExpression->GetOutputs()[OutputIndex];
496   Вызывает ConnectionData.ConnectOuputToInput(ExpressionNode->GetUniqueID(), ExpressionOutput.OutputName)
```

<a id="sym-241898"></a>

## UE::DatasmithInterchange::MaterialUtils::FPbrMaterialHelper::ConnectExpression

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithMaterialNode.cpp, строка 500 · function

```
void UE::DatasmithInterchange::MaterialUtils::FPbrMaterialHelper::ConnectExpression(const IDatasmithMaterialExpressionFunctionCall & DatasmithExpression,const FConnectionData & ConnectionData,int32 OutputIndex)
```

AST · строки 500–593

```
502 Ветка препроцессора — #if WITH_EDITOR
503   Объявляет — using namespace UE::Interchange::Materials::Standard::Nodes;
505   Объявляет — FString MaterialUid;
506   Объявляет — FString FunctionPath = FPackageName::ExportTextPathToObjectPath(DatasmithExpression.GetFunctionPathName());
508   Объявляет — TArray<FString> InputNames;
510   Если (FPackageName::DoesPackageExist(FunctionPath))
512     Объявляет — FSoftObjectPath ObjectPath(TEXT("MaterialFunction'") + FunctionPath + TEXT("'"));
514     Объявляет — UMaterialFunctionInterface* MaterialFunction = Cast<UMaterialFunctionInterface>(ObjectPath.TryLoad());
518     Если (!ensure(MaterialFunction))
521       Завершает вызов без значения
524     Объявляет — TArray<FFunctionExpressionInput> FunctionInputs;
525     Объявляет — TArray<FFunctionExpressionOutput> FunctionOutputs;
527     Вызывает MaterialFunction->UpdateFromFunctionResource()
528     Вызывает MaterialFunction->GetInputsAndOutputs(FunctionInputs, FunctionOutputs)
530     Объявляет — const bool bCanProceed = FunctionInputs.Num() < DatasmithExpression.GetInputCount() || FunctionOutputs.IsValidIndex(OutputIndex);
531     Если (!ensure(bCanProceed))
534       Завершает вызов без значения
537     Вызывает InputNames.Reserve(FunctionInputs.Num())
538     Перебор — for (FFunctionExpressionInput& FunctionInput : FunctionInputs)
540       Вызывает InputNames.Add(FunctionInput.Input.InputName.ToString())
543   Иначе
545     Записывает в MaterialUid значение NodeUtils::MaterialFunctionPrefix + FunctionPath
546     Объявляет — const UInterchangeDatasmithPbrMaterialNode* PbrMaterialNode = Cast<const UInterchangeDatasmithPbrMaterialNode>(NodeContainer.GetNode(MaterialUid));
547     Если (!ensure(PbrMaterialNode))
550       Завершает вызов без значения
553     Вызывает FunctionPath.Empty()
554     Вызывает UInterchangeShaderPortsAPI::GatherInputs(PbrMaterialNode, InputNames)
556     Вызывает MaterialFunctionUids.Add(MaterialUid)
559   Если (FunctionPath.IsEmpty() && MaterialUid.IsEmpty())
562     Завершает вызов без значения
565   Объявляет — UInterchangeFunctionCallShaderNode* FunctionCallExpressionNode = CreateExpressionNode<UInterchangeFunctionCallShaderNode>(DatasmithExpression, ConnectionData.InputNode->GetUniqueID());
566   Если (!ensure(FunctionCallExpressionNode))
569     Завершает вызов без значения
572   Если (!MaterialUid.IsEmpty())
574     Вызывает FunctionCallExpressionNode->SetCustomMaterialFunction(MaterialUid)
576   Иначе
578     Вызывает FunctionCallExpressionNode->SetCustomMaterialFunction(FunctionPath)
581   Вызывает ConnectionData.ConnectOuputToInput(FunctionCallExpressionNode->GetUniqueID(), OutputIndex)
583   Цикл — for (int32 InputIndex = 0; InputIndex < DatasmithExpression.GetInputCount(); ++InputIndex)
585     Если (const IDatasmithExpressionInput* ExpressionInput = DatasmithExpression.GetInput(InputIndex))
587       Объявляет — FConnectionData InputConnectionData{ FunctionCallExpressionNode, InputNames[InputIndex] };
589       Вызывает ConnectExpression(ExpressionInput->GetExpression(), InputConnectionData, ExpressionInput->GetOutputIndex())
```

<a id="sym-241899"></a>

## UE::DatasmithInterchange::MaterialUtils::FPbrMaterialHelper::ConnectExpression

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithMaterialNode.cpp, строка 595 · function

```
void UE::DatasmithInterchange::MaterialUtils::FPbrMaterialHelper::ConnectExpression(const IDatasmithMaterialExpressionCustom & DatasmithExpression,const FConnectionData & ConnectionData,int32 OutputIndex)
```

AST · строки 595–598

```
596 Пустое тело функции.
```

<a id="sym-241900"></a>

## UE::DatasmithInterchange::MaterialUtils::FPbrMaterialHelper::ConnectExpression

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithMaterialNode.cpp, строка 600 · function

```
void UE::DatasmithInterchange::MaterialUtils::FPbrMaterialHelper::ConnectExpression(const IDatasmithMaterialExpression * MaterialExpression,const FConnectionData & ConnectionData,int32 OutputIndex)
```

AST · строки 600–720

```
602 Если (!MaterialExpression)
604   Завершает вызов без значения
607 Объявляет — int32* ExpressionIndexPtr = ExpresionElements.Find(MaterialExpression);
608 Если (ExpressionIndexPtr && ProcessedExpressions[*ExpressionIndexPtr])
610   Объявляет — UInterchangeShaderNode* ExpressionNode = ProcessedExpressions[*ExpressionIndexPtr];
612   Объявляет — int32 DefaultOutputIndex = 0;
613   Вызывает ExpressionNode->GetInt32Attribute(DefaultOutputIndexAttrName, DefaultOutputIndex)
615   Если (OutputIndex == DefaultOutputIndex)
617     Вызывает ConnectionData.ConnectDefaultOuputToInput(ExpressionNode->GetUniqueID())
619   Иначе
621     Вызывает ConnectionData.ConnectOuputToInput(ExpressionNode->GetUniqueID(), OutputIndex)
625 Объявляет — const FString ParameterName(MaterialExpression->GetName());
626 Объявляет — const bool bIsAParameter = !ParameterName.IsEmpty();
628 Если (MaterialExpression->IsSubType(EDatasmithMaterialExpressionType::ConstantBool))
630   Объявляет — using namespace UE::Interchange::Materials::Standard::Nodes;
632   Объявляет — const IDatasmithMaterialExpressionBool* BoolExpression = static_cast<const IDatasmithMaterialExpressionBool*>(MaterialExpression);
634   Вызывает ensure(!ParameterName.IsEmpty())
636   Объявляет — UInterchangeShaderNode* ExpressionNode = CreateExpressionNode(*BoolExpression, ConnectionData.InputNode->GetUniqueID());
637   Если (!ensure(ExpressionNode))
640     Завершает вызов без значения
643   Объявляет — const FString InputName(UInterchangeShaderPortsAPI::MakeInputParameterKey(StaticBoolParameter::Attributes::DefaultValue.ToString()));
644   Вызывает ExpressionNode->AddBooleanAttribute(InputName, BoolExpression->GetBool())
645   Вызывает ExpressionNode->SetCustomShaderType(StaticBoolParameter::Name.ToString())
646   Вызывает UInterchangeShaderPortsAPI::ConnectDefaultOuputToInput(ConnectionData.InputNode, ConnectionData.InputName, ExpressionNode->GetUniqueID())
648 Иначе
648   Если (MaterialExpression->IsSubType(EDatasmithMaterialExpressionType::ConstantScalar))
650     Объявляет — using namespace UE::Interchange::Materials::Standard::Nodes;
652     Объявляет — const IDatasmithMaterialExpressionScalar* ScalarExpression = static_cast<const IDatasmithMaterialExpressionScalar*>(MaterialExpression);
654     Если (bIsAParameter)
656       Объявляет — UInterchangeShaderNode* ExpressionNode = CreateExpressionNode(*ScalarExpression, ConnectionData.InputNode->GetUniqueID());
657       Если (!ensure(ExpressionNode))
660         Завершает вызов без значения
663       Вызывает ExpressionNode->AddFloatInput(ScalarParameter::Attributes::DefaultValue.ToString(), ScalarExpression->GetScalar(), bIsAParameter)
664       Вызывает ExpressionNode->SetCustomShaderType(ScalarParameter::Name.ToString())
665       Вызывает UInterchangeShaderPortsAPI::ConnectDefaultOuputToInput(ConnectionData.InputNode, ConnectionData.InputName, ExpressionNode->GetUniqueID())
667     Иначе
669       Вызывает ConnectionData.InputNode->AddFloatInput(ConnectionData.InputName, ScalarExpression->GetScalar(), bIsAParameter)
672   Иначе
672     Если (MaterialExpression->IsSubType(EDatasmithMaterialExpressionType::ConstantColor))
674       Объявляет — using namespace UE::Interchange::Materials::Standard::Nodes;
676       Объявляет — const IDatasmithMaterialExpressionColor* ColorExpression = static_cast<const IDatasmithMaterialExpressionColor*>(MaterialExpression);
678       Если (bIsAParameter)
680         Объявляет — UInterchangeShaderNode* ExpressionNode = CreateExpressionNode(*ColorExpression, ConnectionData.InputNode->GetUniqueID());
681         Если (!ensure(ExpressionNode))
684           Завершает вызов без значения
687         Вызывает ExpressionNode->AddLinearColorInput(VectorParameter::Attributes::DefaultValue.ToString(), ColorExpression->GetColor(), bIsAParameter)
688         Вызывает ExpressionNode->SetCustomShaderType(VectorParameter::Name.ToString())
689         Вызывает UInterchangeShaderPortsAPI::ConnectDefaultOuputToInput(ConnectionData.InputNode, ConnectionData.InputName, ExpressionNode->GetUniqueID())
691       Иначе
693         Вызывает ConnectionData.InputNode->AddLinearColorInput(ConnectionData.InputName, ColorExpression->GetColor(), bIsAParameter)
696     Иначе
696       Если (MaterialExpression->IsSubType(EDatasmithMaterialExpressionType::Texture))
698         Вызывает ConnectExpression(static_cast<const IDatasmithMaterialExpressionTexture&>(*MaterialExpression), ConnectionData, OutputIndex)
700       Иначе
700         Если (MaterialExpression->IsSubType(EDatasmithMaterialExpressionType::TextureCoordinate))
702           Вызывает ConnectExpression(static_cast<const IDatasmithMaterialExpressionTextureCoordinate&>(*MaterialExpression), ConnectionData)
704         Иначе
704           Если (MaterialExpression->IsSubType(EDatasmithMaterialExpressionType::FlattenNormal))
706             Вызывает ConnectExpression(static_cast<const IDatasmithMaterialExpressionFlattenNormal&>(*MaterialExpression), ConnectionData)
708           Иначе
708             Если (MaterialExpression->IsSubType(EDatasmithMaterialExpressionType::Generic))
710               Вызывает ConnectExpression(static_cast<const IDatasmithMaterialExpressionGeneric&>(*MaterialExpression), ConnectionData, OutputIndex)
712             Иначе
712               Если (MaterialExpression->IsSubType(EDatasmithMaterialExpressionType::FunctionCall))
714                 Вызывает ConnectExpression(static_cast<const IDatasmithMaterialExpressionFunctionCall&>(*MaterialExpression), ConnectionData, OutputIndex)
716               Иначе
716                 Если (MaterialExpression->IsSubType(EDatasmithMaterialExpressionType::Custom))
718                   Вызывает ConnectExpression(static_cast<const IDatasmithMaterialExpressionCustom&>(*MaterialExpression), ConnectionData, OutputIndex)
```

<a id="sym-241901"></a>

## UE::DatasmithInterchange::MaterialUtils::FPbrMaterialHelper::GetUEPbrImportBlendMode

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithMaterialNode.cpp, строка 722 · function

```
EBlendMode UE::DatasmithInterchange::MaterialUtils::FPbrMaterialHelper::GetUEPbrImportBlendMode()
```

AST · строки 722–753

```
724 Объявляет — EBlendMode BlendMode = static_cast<EBlendMode>(MaterialElement.GetBlendMode());
726 Если (MaterialElement.GetOpacity().GetExpression() && BlendMode != BLEND_Translucent && BlendMode != BLEND_Masked)
728   Возвращает EBlendMode::BLEND_Translucent
733 Цикл — for (int32 ExpressionIndex = 0; ExpressionIndex < MaterialElement.GetExpressionsCount(); ExpressionIndex++)
735   Объявляет — IDatasmithMaterialExpression* MaterialExpression = MaterialElement.GetExpression(ExpressionIndex);
736   Если (MaterialExpression && MaterialExpression->IsSubType(EDatasmithMaterialExpressionType::FunctionCall))
738     Объявляет — IDatasmithMaterialExpressionFunctionCall* FunctionCall = static_cast<IDatasmithMaterialExpressionFunctionCall*>(MaterialExpression);
740     Объявляет — FString MaterialFunctionNodeUid = NodeUtils::MaterialFunctionPrefix + FunctionCall->GetFunctionPathName();
741     Если (const UInterchangeDatasmithPbrMaterialNode* MaterialFunctionNode = Cast<const UInterchangeDatasmithPbrMaterialNode>(NodeContainer.GetNode(MaterialFunctionNodeUid)))
743       Объявляет — EBlendMode MaterialFunctionBlendMode;
744       Если (MaterialFunctionNode->GetCustomBlendMode(MaterialFunctionBlendMode) && MaterialFunctionBlendMode == EBlendMode::BLEND_Translucent)
746         Возвращает MaterialFunctionBlendMode
752 Возвращает BlendMode
```

<a id="sym-241902"></a>

## UE::DatasmithInterchange::MaterialUtils::BuildMaterialNode

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithMaterialNode.cpp, строка 755 · function

```
bool UE::DatasmithInterchange::MaterialUtils::BuildMaterialNode(IDatasmithUEPbrMaterialElement & MaterialElement,UInterchangeDatasmithPbrMaterialNode & MaterialNode)
```

AST · строки 755–870

```
757 Объявляет — using namespace UE::Interchange::Materials;
759 Объявляет — FPbrMaterialHelper NodeHelper(MaterialNode, MaterialElement);
761 Объявляет — TFunction<void(IDatasmithExpressionInput&, FName)> ConnectOutputToInput;
762 Записывает в ConnectOutputToInput значение [&NodeHelper, &MaterialNode](const IDatasmithExpressionInput& ExpressionInput, FName InputName) -> void { FPbrMaterialHelper::FConnectionData ConnectionData{ &MaterialNode , InputName.ToString()}; NodeHelper.ConnectExpression(ExpressionInput.GetExpression(), ConnectionData, ExpressionInput.GetOutputIndex()); }
768 Если (MaterialElement.GetUseMaterialAttributes())
771   Вызывает ConnectOutputToInput(MaterialElement.GetMaterialAttributes(), Common::Parameters::BxDF)
773 Иначе
775   Вызывает ConnectOutputToInput(MaterialElement.GetBaseColor(), PBRMR::Parameters::BaseColor)
777   Вызывает ConnectOutputToInput(MaterialElement.GetMetallic(), PBRMR::Parameters::Metallic)
779   Вызывает ConnectOutputToInput(MaterialElement.GetSpecular(), PBRMR::Parameters::Specular)
781   Вызывает ConnectOutputToInput(MaterialElement.GetRoughness(), PBRMR::Parameters::Roughness)
783   Вызывает ConnectOutputToInput(MaterialElement.GetEmissiveColor(), PBRMR::Parameters::EmissiveColor)
785   Вызывает ConnectOutputToInput(MaterialElement.GetAmbientOcclusion(), PBRMR::Parameters::Occlusion)
787   Вызывает ConnectOutputToInput(MaterialElement.GetNormal(), PBRMR::Parameters::Normal)
789   Вызывает ConnectOutputToInput(MaterialElement.GetOpacity(), PBRMR::Parameters::Opacity)
791   Вызывает ConnectOutputToInput(MaterialElement.GetRefraction(), PBRMR::Parameters::IndexOfRefraction)
793   Вызывает ConnectOutputToInput(MaterialElement.GetClearCoat(), ClearCoat::Parameters::ClearCoat)
795   Вызывает ConnectOutputToInput(MaterialElement.GetClearCoatRoughness(), ClearCoat::Parameters::ClearCoatRoughness)
798 Перебор — for (const FString& MaterialFunctionUid : NodeHelper.MaterialFunctionUids)
800   Вызывает MaterialNode.AddMaterialFunctionsDependency(MaterialFunctionUid)
803 Вызывает MaterialNode.SetCustomTwoSided(MaterialElement.GetTwoSided())
804 Вызывает MaterialNode.SetCustomOpacityMaskClipValue(MaterialElement.GetOpacityMaskClipValue())
805 Вызывает MaterialNode.SetCustomTranslucencyLightingMode(static_cast<ETranslucencyLightingMode>(MaterialElement.GetTranslucencyLightingMode()))
806 Вызывает MaterialNode.SetCustomBlendMode(NodeHelper.GetUEPbrImportBlendMode())
808 Выбор ветви — switch (MaterialElement.GetShadingModel())
810   Ветка EDatasmithShadingModel::Subsurface
811     Вызывает MaterialNode.SetCustomShadingModel(MSM_Subsurface)
812     Выходит из ближайшего цикла или switch — break;
814   Ветка EDatasmithShadingModel::ClearCoat
815     Вызывает MaterialNode.SetCustomShadingModel(MSM_ClearCoat)
816     Выходит из ближайшего цикла или switch — break;
818   Ветка EDatasmithShadingModel::ThinTranslucent
819     Вызывает MaterialNode.SetCustomShadingModel(MSM_ThinTranslucent)
820     Если (MaterialElement.GetOpacity().GetExpression())
822       Вызывает MaterialNode.SetCustomTranslucencyLightingMode(ETranslucencyLightingMode::TLM_SurfacePerPixelLighting)
824     Выходит из ближайшего цикла или switch — break;
825   Ветка EDatasmithShadingModel::Unlit
826     Вызывает MaterialNode.SetCustomShadingModel(MSM_Unlit)
827     Выходит из ближайшего цикла или switch — break;
828   Ветка default
829     Выходит из ближайшего цикла или switch — break;
832 Если (MaterialElement.GetMaterialFunctionOnly())
834   Вызывает MaterialNode.SetCustomIsAShaderFunction(true)
838 Цикл — for (int32 ExpressionIndex = 0; ExpressionIndex < MaterialElement.GetExpressionsCount(); ++ExpressionIndex)
840   Если (!NodeHelper.ProcessedExpressions[ExpressionIndex])
842     Если (IDatasmithMaterialExpression* MaterialExpression = MaterialElement.GetExpression(ExpressionIndex))
845       Если (MaterialExpression->IsSubType(EDatasmithMaterialExpressionType::Generic))
847         Объявляет — IDatasmithMaterialExpressionGeneric& GenericExpression = static_cast<IDatasmithMaterialExpressionGeneric&>(*MaterialExpression);
848         Если (!FCString::Strcmp(GenericExpression.GetExpressionName(), TEXT("ThinTranslucentMaterialOutput")))
850           Вызывает ensure(GenericExpression.GetInputCount() == 1)
851           Вызывает ConnectOutputToInput(*GenericExpression.GetInput(0), ThinTranslucent::Parameters::TransmissionColor)
853         Иначе
853           Если (!FCString::Strcmp(GenericExpression.GetExpressionName(), TEXT("ClearCoatNormalCustomOutput")))
855             Вызывает ensure(GenericExpression.GetInputCount() == 1)
856             Вызывает ConnectOutputToInput(*GenericExpression.GetInput(0), ClearCoat::Parameters::ClearCoatNormal)
859       Иначе
861         Вызывает ensure(MaterialExpression->IsSubType(EDatasmithMaterialExpressionType::ConstantBool) || MaterialExpression->IsSubType(EDatasmithMaterialExpressionType::ConstantColor) || MaterialExpression->IsSubType(EDatasmithMaterialExpressionType::ConstantScalar))
869 Возвращает true
```

<a id="sym-241903"></a>

## UE::DatasmithInterchange::MaterialUtils::BuildMaterialNode::__anon56ee4ca60102

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithMaterialNode.cpp, строка 763 · function

```
void UE::DatasmithInterchange::MaterialUtils::BuildMaterialNode::__anon56ee4ca60102(const IDatasmithExpressionInput& ExpressionInput, FName InputName)
```

Лямбда AST · строки 763–766

```
762 Захват лямбды — [&NodeHelper, &MaterialNode]
764 Объявляет — FPbrMaterialHelper::FConnectionData ConnectionData{ &MaterialNode , InputName.ToString()};
765 Вызывает NodeHelper.ConnectExpression(ExpressionInput.GetExpression(), ConnectionData, ExpressionInput.GetOutputIndex())
```

<a id="sym-241904"></a>

## UE::DatasmithInterchange::MaterialUtils::BuildMaterialNode

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithMaterialNode.cpp, строка 872 · function

```
bool UE::DatasmithInterchange::MaterialUtils::BuildMaterialNode(IDatasmithDecalMaterialElement & MaterialElement,UInterchangeDecalMaterialNode & MaterialNode)
```

AST · строки 872–881

```
877 Вызывает MaterialNode.SetCustomDiffuseTexturePath(MaterialElement.GetDiffuseTexturePathName())
878 Вызывает MaterialNode.SetCustomNormalTexturePath(MaterialElement.GetNormalTexturePathName())
880 Возвращает true
```

<a id="sym-241905"></a>

## UE::DatasmithInterchange::MaterialUtils::ProcessDependencies

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithMaterialNode.cpp, строка 883 · function

```
void UE::DatasmithInterchange::MaterialUtils::ProcessDependencies(IDatasmithUEPbrMaterialElement & MaterialElement,TArray<TSharedPtr<IDatasmithBaseMaterialElement>> & OutMaterialElements,TMap<FString,TSharedPtr<IDatasmithBaseMaterialElement>> & MaterialsToSort)
```

AST · строки 883–901

```
885 Цикл — for (int32 ExpressionIndex = 0; ExpressionIndex < MaterialElement.GetExpressionsCount(); ExpressionIndex++)
887   Объявляет — IDatasmithMaterialExpression* MaterialExpression = MaterialElement.GetExpression(ExpressionIndex);
888   Если (MaterialExpression && MaterialExpression->IsSubType(EDatasmithMaterialExpressionType::FunctionCall))
890     Объявляет — IDatasmithMaterialExpressionFunctionCall* MaterialExpressionFunctionCall = static_cast<IDatasmithMaterialExpressionFunctionCall*>(MaterialExpression);
892     Объявляет — TSharedPtr<IDatasmithBaseMaterialElement> MaterialFunction;
893     Если (MaterialsToSort.RemoveAndCopyValue(MaterialExpressionFunctionCall->GetFunctionPathName(), MaterialFunction))
895       Вызывает ProcessDependencies(static_cast<IDatasmithUEPbrMaterialElement&>(*MaterialFunction), OutMaterialElements, MaterialsToSort)
897       Вызывает OutMaterialElements.Add(MaterialFunction)
```

<a id="sym-241906"></a>

## UE::DatasmithInterchange::MaterialUtils::PreLoadReferencedAssets

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithMaterialNode.cpp, строка 906 · function

```
void UE::DatasmithInterchange::MaterialUtils::PreLoadReferencedAssets(const TArray<TSharedPtr<IDatasmithBaseMaterialElement>> & MaterialElements)
```

AST · строки 906–959

```
908 Ветка препроцессора — #if WITH_EDITOR
909   Если (IsInGameThread())
911     Завершает вызов без значения
914   Объявляет — TSet<FString> ProcessedMaterialFunctions;
915   Объявляет — FGraphEventArray ThingsToComplete;
916   Вызывает ThingsToComplete.Reserve(MaterialElements.Num())
918   Перебор — for (const TSharedPtr<IDatasmithBaseMaterialElement>& MaterialElement : MaterialElements)
920     Если (MaterialElement && MaterialElement->IsA(EDatasmithElementType::UEPbrMaterial))
922       Объявляет — IDatasmithUEPbrMaterialElement& PbrMaterialElement = static_cast<IDatasmithUEPbrMaterialElement&>(*MaterialElement);
924       Цикл — for (int32 ExpressionIndex = 0; ExpressionIndex < PbrMaterialElement.GetExpressionsCount(); ExpressionIndex++)
926         Объявляет — IDatasmithMaterialExpression* MaterialExpression = PbrMaterialElement.GetExpression(ExpressionIndex);
927         Если (MaterialExpression && MaterialExpression->IsSubType(EDatasmithMaterialExpressionType::FunctionCall))
929           Объявляет — IDatasmithMaterialExpressionFunctionCall* FunctionCall = static_cast<IDatasmithMaterialExpressionFunctionCall*>(MaterialExpression);
931           Объявляет — FString FunctionPath = FPackageName::ExportTextPathToObjectPath(FunctionCall->GetFunctionPathName());
933           Если (!ProcessedMaterialFunctions.Contains(FunctionPath) && FPackageName::DoesPackageExist(FunctionPath))
935             Вызывает ProcessedMaterialFunctions.Add(FunctionPath)
937             Объявляет — FSoftObjectPath ObjectPath(TEXT("MaterialFunction'") + FunctionPath + TEXT("'"));
938             Если (!ObjectPath.ResolveObject())
940               Объявляет — TFunction<void()> Task = [FunctionPath]() -> void { FSoftObjectPath ObjectPath(TEXT("MaterialFunction'") + FunctionPath + TEXT("'")); ensure(ObjectPath.TryLoad()); };
946               Вызывает ThingsToComplete.Add(FFunctionGraphTask::CreateAndDispatchWhenReady(MoveTemp(Task), TStatId(), nullptr, ENamedThreads::GameThread))
954   Если (ThingsToComplete.Num())
956     Вызывает FTaskGraphInterface::Get().WaitUntilTasksComplete(ThingsToComplete, ENamedThreads::AnyThread)
```

<a id="sym-241907"></a>

## UE::DatasmithInterchange::MaterialUtils::PreLoadReferencedAssets::__anon56ee4ca60202

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithMaterialNode.cpp, строка 941 · function

```
void UE::DatasmithInterchange::MaterialUtils::PreLoadReferencedAssets::__anon56ee4ca60202()
```

Лямбда AST · строки 941–944

```
940 Захват лямбды — [FunctionPath]
942 Объявляет — FSoftObjectPath ObjectPath(TEXT("MaterialFunction'") + FunctionPath + TEXT("'"));
943 Вызывает ensure(ObjectPath.TryLoad())
```

<a id="sym-241908"></a>

## UE::DatasmithInterchange::MaterialUtils::ProcessMaterialElements

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithMaterialNode.cpp, строка 961 · function

```
void UE::DatasmithInterchange::MaterialUtils::ProcessMaterialElements(TArray<TSharedPtr<IDatasmithBaseMaterialElement>> & InOutMaterialElements)
```

AST · строки 961–1011

```
963 Вызывает PreLoadReferencedAssets(InOutMaterialElements)
965 Объявляет — bool bNeedSorting = false;
967 Перебор — for (TSharedPtr<IDatasmithBaseMaterialElement>& MaterialElement : InOutMaterialElements)
969   Если (MaterialElement->IsA(EDatasmithElementType::UEPbrMaterial))
971     Записывает в bNeedSorting значение true
972     Выходит из ближайшего цикла или switch — break;
976 Если (!bNeedSorting)
978   Завершает вызов без значения
981 Объявляет — TMap<FString, TSharedPtr<IDatasmithBaseMaterialElement>> MaterialsToSort;
982 Объявляет — TArray<TSharedPtr<IDatasmithBaseMaterialElement>> MaterialElements(InOutMaterialElements);
984 Вызывает MaterialsToSort.Reserve(MaterialElements.Num())
985 Вызывает InOutMaterialElements.Empty(MaterialElements.Num())
987 Перебор — for (TSharedPtr<IDatasmithBaseMaterialElement>& MaterialElement : MaterialElements)
989   Если (MaterialElement->IsA(EDatasmithElementType::UEPbrMaterial))
991     Вызывает MaterialsToSort.Add(MaterialElement->GetName(), MaterialElement)
992     Переходит к следующей итерации — continue;
995   Вызывает InOutMaterialElements.Add(MaterialElement)
998 Объявляет — TArray<FString> MaterialNames;
999 Вызывает MaterialsToSort.GenerateKeyArray(MaterialNames)
1001 Перебор — for (const FString& MaterialName : MaterialNames)
1003   Объявляет — TSharedPtr<IDatasmithBaseMaterialElement> MaterialFunction;
1004   Если (MaterialsToSort.RemoveAndCopyValue(MaterialName, MaterialFunction))
1006     Вызывает ProcessDependencies(static_cast<IDatasmithUEPbrMaterialElement&>(*MaterialFunction), InOutMaterialElements, MaterialsToSort)
1008     Вызывает InOutMaterialElements.Add(MaterialFunction)
```

<a id="sym-241909"></a>

## UE::DatasmithInterchange::MaterialUtils::AddMaterialNode

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithMaterialNode.cpp, строка 1013 · function

```
UInterchangeBaseNode * UE::DatasmithInterchange::MaterialUtils::AddMaterialNode(const TSharedPtr<IDatasmithBaseMaterialElement> & MaterialElement,UInterchangeBaseNodeContainer & NodeContainer)
```

AST · строки 1013–1072

```
1015 Объявляет — UInterchangeBaseNode* BaseNode = nullptr;
1017 Если (MaterialElement.IsValid())
1019   Если (MaterialElement->IsA(EDatasmithElementType::MaterialInstance))
1021     Объявляет — UInterchangeMaterialInstanceNode* MaterialNode = NewObject<UInterchangeMaterialInstanceNode>(&NodeContainer);
1022     Объявляет — const FString MaterialNodeUid = NodeUtils::MaterialPrefix + FDatasmithUtils::SanitizeObjectName(MaterialElement->GetName());
1023     Вызывает NodeContainer.SetupNode(MaterialNode, MaterialNodeUid, *FDatasmithUtils::SanitizeObjectName(MaterialElement->GetLabel()), EInterchangeNodeContainerType::TranslatedAsset)
1025     Если (!BuildMaterialNode(static_cast<IDatasmithMaterialInstanceElement&>(*MaterialElement), *MaterialNode))
1027       Записывает в MaterialNode значение nullptr
1030     Записывает в BaseNode значение MaterialNode
1032   Иначе
1032     Если (MaterialElement->IsA(EDatasmithElementType::UEPbrMaterial))
1034       Объявляет — IDatasmithUEPbrMaterialElement& PbrMaterialElement = static_cast<IDatasmithUEPbrMaterialElement&>(*MaterialElement);
1036       Объявляет — UInterchangeDatasmithPbrMaterialNode* MaterialNode = NewObject<UInterchangeDatasmithPbrMaterialNode>(&NodeContainer);
1038       Объявляет — const FString& Prefix = PbrMaterialElement.GetMaterialFunctionOnly() ? NodeUtils::MaterialFunctionPrefix : NodeUtils::MaterialPrefix;
1039       Объявляет — const FString MaterialNodeUid = Prefix + FDatasmithUtils::SanitizeObjectName(MaterialElement->GetName());
1040       Вызывает NodeContainer.SetupNode(MaterialNode, MaterialNodeUid, MaterialElement->GetLabel(), EInterchangeNodeContainerType::TranslatedAsset)
1042       Если (!BuildMaterialNode(PbrMaterialElement, *MaterialNode))
1044         Записывает в MaterialNode значение nullptr
1047       Записывает в BaseNode значение MaterialNode
1049     Иначе
1049       Если (MaterialElement->IsA(EDatasmithElementType::DecalMaterial))
1051         Объявляет — IDatasmithDecalMaterialElement& DecalMaterialElement = static_cast<IDatasmithDecalMaterialElement&>(*MaterialElement);
1053         Объявляет — UInterchangeDecalMaterialNode* MaterialNode = NewObject<UInterchangeDecalMaterialNode>(&NodeContainer);
1054         Объявляет — const FString MaterialNodeUid = NodeUtils::DecalMaterialPrefix + FDatasmithUtils::SanitizeObjectName(MaterialElement->GetName());
1055         Вызывает NodeContainer.SetupNode(MaterialNode, MaterialNodeUid, *FDatasmithUtils::SanitizeObjectName(MaterialElement->GetLabel()), EInterchangeNodeContainerType::TranslatedAsset)
1057         Если (!BuildMaterialNode(DecalMaterialElement, *MaterialNode))
1059           Записывает в MaterialNode значение nullptr
1062         Записывает в BaseNode значение MaterialNode
1065   Если (BaseNode)
1067     Вызывает BaseNode->SetAssetName(FDatasmithUtils::SanitizeObjectName(MaterialElement->GetName()))
1071 Возвращает BaseNode
```

<a id="sym-241910"></a>

## UInterchangeDatasmithPbrMaterialNode::UInterchangeDatasmithPbrMaterialNode

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithMaterialNode.h, строка 27 · function

```
UInterchangeDatasmithPbrMaterialNode::UInterchangeDatasmithPbrMaterialNode()
```

Передаёт управление MaterialFunctionsDependencies.Initialize с аргументами Attributes, MaterialFunctionsDependenciesKey. Сам вызов записан как отдельная инструкция.

AST · строки 27–30

```
29 Вызывает MaterialFunctionsDependencies.Initialize(Attributes, MaterialFunctionsDependenciesKey)
```

<a id="sym-241911"></a>

## UInterchangeDatasmithPbrMaterialNode::GetTypeName

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithMaterialNode.h, строка 35 · function

```
FString UInterchangeDatasmithPbrMaterialNode::GetTypeName() const
```

AST · строки 35–39

```
37 Объявляет — const FString TypeName = TEXT("DatasmithPbrMaterialNode");
38 Возвращает TypeName
```

<a id="sym-241912"></a>

## UInterchangeDatasmithPbrMaterialNode::GetCustomShadingModel

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithMaterialNode.h, строка 41 · function

```
bool UInterchangeDatasmithPbrMaterialNode::GetCustomShadingModel(EMaterialShadingModel & AttributeValue) const
```

AST · строки 41–51

```
43 Объявляет — int32 LocalAttributeValue;
44 Если (GetInt32Attribute(ShadingModelAttrName, LocalAttributeValue))
46   Записывает в AttributeValue значение static_cast<EMaterialShadingModel>(LocalAttributeValue)
47   Возвращает true
50 Возвращает false
```

<a id="sym-241913"></a>

## UInterchangeDatasmithPbrMaterialNode::SetCustomShadingModel

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithMaterialNode.h, строка 53 · function

```
bool UInterchangeDatasmithPbrMaterialNode::SetCustomShadingModel(EMaterialShadingModel AttributeValue)
```

AST · строки 53–56

```
55 Возвращает AddInt32Attribute(ShadingModelAttrName, static_cast<int32>(AttributeValue))
```

<a id="sym-241914"></a>

## UInterchangeDatasmithPbrMaterialNode::GetCustomBlendMode

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithMaterialNode.h, строка 58 · function

```
bool UInterchangeDatasmithPbrMaterialNode::GetCustomBlendMode(EBlendMode & AttributeValue) const
```

AST · строки 58–68

```
60 Объявляет — int32 LocalAttributeValue;
61 Если (GetInt32Attribute(BlendModeAttrName, LocalAttributeValue))
63   Записывает в AttributeValue значение static_cast<EBlendMode>(LocalAttributeValue)
64   Возвращает true
67 Возвращает false
```

<a id="sym-241915"></a>

## UInterchangeDatasmithPbrMaterialNode::SetCustomBlendMode

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithMaterialNode.h, строка 70 · function

```
bool UInterchangeDatasmithPbrMaterialNode::SetCustomBlendMode(EBlendMode AttributeValue)
```

AST · строки 70–73

```
72 Возвращает AddInt32Attribute(BlendModeAttrName, static_cast<int32>(AttributeValue))
```

<a id="sym-241916"></a>

## UInterchangeDatasmithPbrMaterialNode::GetCustomOpacityMaskClipValue

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithMaterialNode.h, строка 75 · function

```
bool UInterchangeDatasmithPbrMaterialNode::GetCustomOpacityMaskClipValue(float & AttributeValue) const
```

Возвращает результат GetFloatAttribute с аргументами OpacityMaskClipValueAttrName, AttributeValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–78

```
77 Возвращает GetFloatAttribute(OpacityMaskClipValueAttrName, AttributeValue)
```

<a id="sym-241917"></a>

## UInterchangeDatasmithPbrMaterialNode::SetCustomOpacityMaskClipValue

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithMaterialNode.h, строка 80 · function

```
bool UInterchangeDatasmithPbrMaterialNode::SetCustomOpacityMaskClipValue(float AttributeValue)
```

Возвращает результат AddFloatAttribute с аргументами OpacityMaskClipValueAttrName, AttributeValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–83

```
82 Возвращает AddFloatAttribute(OpacityMaskClipValueAttrName, AttributeValue)
```

<a id="sym-241918"></a>

## UInterchangeDatasmithPbrMaterialNode::GetCustomTranslucencyLightingMode

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithMaterialNode.h, строка 85 · function

```
bool UInterchangeDatasmithPbrMaterialNode::GetCustomTranslucencyLightingMode(ETranslucencyLightingMode & AttributeValue) const
```

AST · строки 85–95

```
87 Объявляет — int32 LocalAttributeValue;
88 Если (GetInt32Attribute(TranslucencyLightingModeAttrName, LocalAttributeValue))
90   Записывает в AttributeValue значение static_cast<ETranslucencyLightingMode>(LocalAttributeValue)
91   Возвращает true
94 Возвращает false
```

<a id="sym-241919"></a>

## UInterchangeDatasmithPbrMaterialNode::SetCustomTranslucencyLightingMode

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithMaterialNode.h, строка 97 · function

```
bool UInterchangeDatasmithPbrMaterialNode::SetCustomTranslucencyLightingMode(ETranslucencyLightingMode AttributeValue)
```

AST · строки 97–100

```
99 Возвращает AddInt32Attribute(TranslucencyLightingModeAttrName, static_cast<int32>(AttributeValue))
```

<a id="sym-241920"></a>

## UInterchangeDatasmithPbrMaterialNode::GetMaterialFunctionsDependencies

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithMaterialNode.h, строка 102 · function

```
void UInterchangeDatasmithPbrMaterialNode::GetMaterialFunctionsDependencies(TArray<FString> & MaterialFunctionUids)
```

Передаёт управление MaterialFunctionsDependencies.GetItems с аргументами MaterialFunctionUids. Сам вызов записан как отдельная инструкция.

AST · строки 102–105

```
104 Вызывает MaterialFunctionsDependencies.GetItems(MaterialFunctionUids)
```

<a id="sym-241921"></a>

## UInterchangeDatasmithPbrMaterialNode::AddMaterialFunctionsDependency

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithMaterialNode.h, строка 107 · function

```
bool UInterchangeDatasmithPbrMaterialNode::AddMaterialFunctionsDependency(const FString & MaterialFunctionUid)
```

Возвращает результат MaterialFunctionsDependencies.AddItem с аргументами MaterialFunctionUid. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 107–110

```
109 Возвращает MaterialFunctionsDependencies.AddItem(MaterialFunctionUid)
```

<a id="sym-241922"></a>

## UInterchangeDatasmithPbrMaterialNode::RemoveAllMaterialFunctionsDependencies

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithMaterialNode.h, строка 112 · function

```
bool UInterchangeDatasmithPbrMaterialNode::RemoveAllMaterialFunctionsDependencies()
```

Возвращает результат MaterialFunctionsDependencies.RemoveAllItems без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 112–115

```
114 Возвращает MaterialFunctionsDependencies.RemoveAllItems()
```

<a id="sym-241923"></a>

## UE::DatasmithInterchange::MaterialUtils::ProcessMaterialElements

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithMaterialNode.h, строка 136 · prototype

```
void UE::DatasmithInterchange::MaterialUtils::ProcessMaterialElements(TArray<TSharedPtr<IDatasmithBaseMaterialElement>> & InOutMaterialElements)
```

[Разбор связанной реализации](symbols-0242.md#sym-241908)

<a id="sym-241924"></a>

## UE::DatasmithInterchange::MaterialUtils::AddMaterialNode

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithMaterialNode.h, строка 137 · prototype

```
UInterchangeBaseNode * UE::DatasmithInterchange::MaterialUtils::AddMaterialNode(const TSharedPtr<IDatasmithBaseMaterialElement> & MaterialElement,UInterchangeBaseNodeContainer & NodeContainer)
```

[Разбор связанной реализации](symbols-0242.md#sym-241909)

<a id="sym-241925"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithMaterialPipeline.cpp, строка 32 · prototype

```
DEFINE_LOG_CATEGORY(LogInterchangeMaterialPipeline)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-241926"></a>

## UE::Interchange::MaterialUtils::FindMaterialExpressionClass

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithMaterialPipeline.cpp, строка 36 · function

```
UClass * UE::Interchange::MaterialUtils::FindMaterialExpressionClass(const TCHAR * ClassName)
```

AST · строки 36–54

```
38 Если (!ensure(ClassName))
40   Возвращает nullptr
43 Если (UClass* Result = FindFirstObject<UClass>(ClassName, EFindFirstObjectOptions::None, ELogVerbosity::Warning, TEXT("Datasmith FindClass")))
45   Возвращает Result
48 Если (UObjectRedirector* RenamedClassRedirector = FindFirstObject<UObjectRedirector>(ClassName, EFindFirstObjectOptions::None, ELogVerbosity::Warning, TEXT("Datasmith FindClass")))
50   Возвращает CastChecked<UClass>(RenamedClassRedirector->DestinationObject)
53 Возвращает nullptr
```

<a id="sym-241927"></a>

## UInterchangeDatasmithMaterialPipeline::UInterchangeDatasmithMaterialPipeline

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithMaterialPipeline.cpp, строка 57 · function

```
UInterchangeDatasmithMaterialPipeline::UInterchangeDatasmithMaterialPipeline()
```

AST · строки 57–61

```
58 Инициализирует — : Super()
60 Записывает в MaterialImport значение EInterchangeMaterialImportOption::ImportAsMaterials
```

<a id="sym-241928"></a>

## UInterchangeDatasmithMaterialPipeline::ExecutePipeline

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithMaterialPipeline.cpp, строка 63 · function

```
void UInterchangeDatasmithMaterialPipeline::ExecutePipeline(UInterchangeBaseNodeContainer * NodeContainer,const TArray<UInterchangeSourceData * > & InSourceDatas,const FString & ContentBasePath)
```

AST · строки 63–101

```
65 Объявляет — using namespace UE::DatasmithInterchange;
67 Объявляет — TArray<UInterchangeMaterialInstanceNode*> InstancedMaterials;
68 Объявляет — TArray<UInterchangeDecalMaterialNode*> DecalMaterials;
69 Объявляет — TArray<UInterchangeShaderNode*> ShaderNodes;
72 Вызывает NodeContainer->IterateNodes([&](const FString& NodeUid, UInterchangeBaseNode* Node) { if (UInterchangeMaterialInstanceNode* MaterialNode = Cast<UInterchangeMaterialInstanceNode>(Node)) { InstancedMaterials.Add(MaterialNode); } else if (UInterchangeDecalMaterialNode* DecalNode = Cast<UInterchangeDecalMaterialNode>(Node)) { DecalMaterials.Add(DecalNode); } else if (UInterchangeShaderNode* ShaderNode = Cast<UInterchangeShaderNode>(Node)) { ShaderNodes.Add(ShaderNode); } })
88 Вызывает Super::ExecutePipeline(NodeContainer, InSourceDatas, ContentBasePath)
90 Вызывает UpdateMaterialFactoryNodes(ShaderNodes)
92 Перебор — for (UInterchangeMaterialInstanceNode* MaterialNode : InstancedMaterials)
94   Вызывает PreImportMaterialNode(NodeContainer, MaterialNode)
97 Перебор — for (UInterchangeDecalMaterialNode* MaterialNode : DecalMaterials)
99   Вызывает PreImportDecalMaterialNode(NodeContainer, MaterialNode)
```

<a id="sym-241929"></a>

## UInterchangeDatasmithMaterialPipeline::ExecutePipeline::__anonfba202160102

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithMaterialPipeline.cpp, строка 73 · function

```
UInterchangeDatasmithMaterialPipeline::ExecutePipeline::__anonfba202160102(const FString& NodeUid, UInterchangeBaseNode* Node)
```

Лямбда AST · строки 73–86

```
72 Захват лямбды — [&]
74 Если (UInterchangeMaterialInstanceNode* MaterialNode = Cast<UInterchangeMaterialInstanceNode>(Node))
76   Вызывает InstancedMaterials.Add(MaterialNode)
78 Иначе
78   Если (UInterchangeDecalMaterialNode* DecalNode = Cast<UInterchangeDecalMaterialNode>(Node))
80     Вызывает DecalMaterials.Add(DecalNode)
82   Иначе
82     Если (UInterchangeShaderNode* ShaderNode = Cast<UInterchangeShaderNode>(Node))
84       Вызывает ShaderNodes.Add(ShaderNode)
```

<a id="sym-241930"></a>

## UInterchangeDatasmithMaterialPipeline::ExecutePostImportPipeline

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithMaterialPipeline.cpp, строка 103 · function

```
void UInterchangeDatasmithMaterialPipeline::ExecutePostImportPipeline(const UInterchangeBaseNodeContainer * NodeContainer,const FString & NodeKey,UObject * CreatedAsset,bool bIsAReimport)
```

AST · строки 103–128

```
105 Если (UMaterialInterface* ImportedMaterial = Cast<UMaterialInterface>(CreatedAsset))
107   Объявляет — UInterchangeMaterialInstanceFactoryNode* InstanceFactoryNode = nullptr;
108   Вызывает NodeContainer->BreakableIterateNodesOfType<UInterchangeMaterialInstanceFactoryNode>([&ImportedMaterial, &InstanceFactoryNode](const FString& NodeUid, UInterchangeMaterialInstanceFactoryNode* Node) { FSoftObjectPath NodeReferenceObject; Node->GetCustomReferenceObject(NodeReferenceObject); if (NodeReferenceObject.TryLoad() == ImportedMaterial) { InstanceFactoryNode = Node; return true; } return false; })
121   Если (InstanceFactoryNode)
123     Вызывает PostImportMaterialInstanceFactoryNode(NodeContainer, InstanceFactoryNode, ImportedMaterial)
126   Завершает вызов без значения
```

<a id="sym-241931"></a>

## UInterchangeDatasmithMaterialPipeline::ExecutePostImportPipeline::__anonfba202160202

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithMaterialPipeline.cpp, строка 109 · function

```
UInterchangeDatasmithMaterialPipeline::ExecutePostImportPipeline::__anonfba202160202(const FString& NodeUid, UInterchangeMaterialInstanceFactoryNode* Node)
```

Лямбда AST · строки 109–119

```
108 Захват лямбды — [&ImportedMaterial, &InstanceFactoryNode]
110 Объявляет — FSoftObjectPath NodeReferenceObject;
111 Вызывает Node->GetCustomReferenceObject(NodeReferenceObject)
112 Если (NodeReferenceObject.TryLoad() == ImportedMaterial)
114   Записывает в InstanceFactoryNode значение Node
115   Возвращает true
118 Возвращает false
```

<a id="sym-241932"></a>

## UInterchangeDatasmithMaterialPipeline::PreImportMaterialNode

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithMaterialPipeline.cpp, строка 130 · function

```
void UInterchangeDatasmithMaterialPipeline::PreImportMaterialNode(UInterchangeBaseNodeContainer * NodeContainer,UInterchangeMaterialInstanceNode * MaterialNode)
```

AST · строки 130–253

```
132 Объявляет — FString ParentPath;
134 Если (!MaterialNode->GetCustomParent(ParentPath) || ParentPath.IsEmpty())
136   Завершает вызов без значения
139 Объявляет — using namespace UE::DatasmithInterchange;
141 Объявляет — FString PackagePath;
143 Объявляет — int32 MaterialType;
144 Если (MaterialNode->GetInt32Attribute(MaterialUtils::MaterialTypeAttrName, MaterialType))
146   Если (EDatasmithReferenceMaterialType(MaterialType) == EDatasmithReferenceMaterialType::Custom && FPackageName::DoesPackageExist(ParentPath))
148     Записывает в PackagePath значение ParentPath
150   Иначе
152     Объявляет — FString Host(FDatasmithReferenceMaterialManager::Get().GetHostFromString(ParentPath));
154     Если (TSharedPtr<FDatasmithReferenceMaterialSelector> MaterialSelector = FDatasmithReferenceMaterialManager::Get().GetSelector(*Host))
156       Записывает в PackagePath значение MaterialSelector->GetMaterialPath(EDatasmithReferenceMaterialType(MaterialType))
158     Иначе
166 Если (PackagePath.IsEmpty())
168   Завершает вызов без значения
171 Объявляет — const FString MaterialNodeUid = UInterchangeMaterialInstanceFactoryNode::GetMaterialFactoryNodeUidFromMaterialNodeUid(MaterialNode->GetUniqueID());
173 Объявляет — UInterchangeMaterialInstanceFactoryNode* MaterialFactoryNode = NodeUtils::FindOrAddFactoryNode<UInterchangeMaterialInstanceFactoryNode>(MaterialNode, NodeContainer, MaterialNodeUid);
177 Вызывает MaterialFactoryNode->SetDisplayLabel(MaterialNode->GetAssetName())
178 Вызывает MaterialFactoryNode->SetCustomParent(PackagePath)
180 Ветка препроцессора — #if WITH_EDITOR
181   Объявляет — const UClass* MaterialClass = FApp::IsGame() ? UMaterialInstanceDynamic::StaticClass() : UMaterialInstanceConstant::StaticClass();
182   Вызывает MaterialFactoryNode->SetCustomInstanceClassName(MaterialClass->GetPathName())
183   Ветка препроцессора — #else
184     Вызывает MaterialFactoryNode->SetCustomInstanceClassName(UMaterialInstanceDynamic::StaticClass()->GetPathName())
187 Объявляет — TArray<FString> Inputs;
188 Вызывает UInterchangeShaderPortsAPI::GatherInputs(MaterialNode, Inputs)
190 Перебор — for (const FString& InputName : Inputs)
192   Объявляет — FString InputValueKey = UInterchangeShaderPortsAPI::MakeInputValueKey(InputName);
194   Выбор ветви — switch (UInterchangeShaderPortsAPI::GetInputType(MaterialNode, InputName))
196     Ветка UE::Interchange::EAttributeTypes::Bool
198       Объявляет — bool AttributeValue = false;
199       Вызывает MaterialNode->GetBooleanAttribute(InputValueKey, AttributeValue)
200       Вызывает MaterialFactoryNode->AddBooleanAttribute(InputValueKey, AttributeValue)
202       Выходит из ближайшего цикла или switch — break;
203     Ветка UE::Interchange::EAttributeTypes::Int32
205       Объявляет — int32 AttributeValue = 0;
206       Вызывает MaterialNode->GetInt32Attribute(InputValueKey, AttributeValue)
207       Вызывает MaterialFactoryNode->AddInt32Attribute(InputValueKey, AttributeValue)
209       Выходит из ближайшего цикла или switch — break;
210     Ветка UE::Interchange::EAttributeTypes::Float
212       Объявляет — float AttributeValue = 0.f;
213       Вызывает MaterialNode->GetFloatAttribute(InputValueKey, AttributeValue)
214       Вызывает MaterialFactoryNode->AddFloatAttribute(InputValueKey, AttributeValue)
216       Выходит из ближайшего цикла или switch — break;
217     Ветка UE::Interchange::EAttributeTypes::LinearColor
219       Объявляет — FLinearColor AttributeValue = FLinearColor::White;
220       Вызывает MaterialNode->GetLinearColorAttribute(InputValueKey, AttributeValue)
221       Вызывает MaterialFactoryNode->AddLinearColorAttribute(InputValueKey, AttributeValue)
223       Выходит из ближайшего цикла или switch — break;
224     Ветка UE::Interchange::EAttributeTypes::String
226       Объявляет — FString TextureName;
227       Вызывает MaterialNode->GetStringAttribute(InputValueKey, TextureName)
229       Если (!FPackageName::IsValidObjectPath(TextureName))
231         Объявляет — const FString TextureUid = UInterchangeTexture2DFactoryNode::GetTextureFactoryNodeUidFromTextureNodeUid(NodeUtils::TexturePrefix + TextureName);
232         Вызывает MaterialFactoryNode->AddStringAttribute(InputValueKey, TextureUid)
233         Вызывает MaterialFactoryNode->AddFactoryDependencyUid(TextureUid)
235       Иначе
237         Вызывает MaterialFactoryNode->AddStringAttribute(InputValueKey, TextureName)
240       Выходит из ближайшего цикла или switch — break;
244 Если (EDatasmithReferenceMaterialType(MaterialType) != EDatasmithReferenceMaterialType::Custom)
246   Вызывает MaterialFactoryNode->AddStringAttribute(MaterialUtils::MaterialParentAttrName, ParentPath)
247   Вызывает MaterialFactoryNode->AddInt32Attribute(MaterialUtils::MaterialTypeAttrName, MaterialType)
248   Если (int32 MaterialQuality; MaterialNode->GetInt32Attribute(MaterialUtils::MaterialQualityAttrName, MaterialQuality))
250     Вызывает MaterialFactoryNode->AddInt32Attribute(MaterialUtils::MaterialQualityAttrName, MaterialQuality)
```

<a id="sym-241933"></a>

## UInterchangeDatasmithMaterialPipeline::PostImportMaterialInstanceFactoryNode

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithMaterialPipeline.cpp, строка 255 · function

```
void UInterchangeDatasmithMaterialPipeline::PostImportMaterialInstanceFactoryNode(const UInterchangeBaseNodeContainer * NodeContainer,UInterchangeMaterialInstanceFactoryNode * FactoryNode,UMaterialInterface * CreatedMaterial)
```

AST с фрагментами · строки 255–322

```
257 Объявляет — using namespace UE::DatasmithInterchange;
259 Ветка препроцессора — #if WITH_EDITOR
260   Объявляет — FString SelectorName;
261   Если (FactoryNode->GetStringAttribute(MaterialUtils::MaterialParentAttrName, SelectorName))
263     Если (!SelectorName.IsEmpty())
265       Объявляет — const FString Host(FDatasmithReferenceMaterialManager::Get().GetHostFromString(SelectorName));
267       Объявляет — int32 MaterialType;
268       Объявляет — int32 MaterialQuality;
270       Вызывает ensure(FactoryNode->GetInt32Attribute(MaterialUtils::MaterialTypeAttrName, MaterialType))
271       Вызывает ensure(FactoryNode->GetInt32Attribute(MaterialUtils::MaterialQualityAttrName, MaterialQuality))
273       Если (TSharedPtr<FDatasmithReferenceMaterialSelector> MaterialSelector = FDatasmithReferenceMaterialManager::Get().GetSelector(*Host))
275         Вызывает MaterialSelector->PostImportProcess((EDatasmithReferenceMaterialType)MaterialType, (EDatasmithReferenceMaterialQuality)MaterialQuality, Cast<UMaterialInstanceConstant>(CreatedMaterial))
282 Объявляет — TArray<FString> Inputs;
283 Вызывает UInterchangeShaderPortsAPI::GatherInputs(FactoryNode, Inputs)
285 Перебор — for (const FString& InputName : Inputs)
287   Объявляет — FString InputValueKey = UInterchangeShaderPortsAPI::MakeInputValueKey(InputName);
289   Если (UInterchangeShaderPortsAPI::GetInputType(FactoryNode, InputName) == UE::Interchange::EAttributeTypes::String)
291     Объявляет — const FName ParameterName = *InputName;
292     Объявляет — UTexture* InstanceValue = nullptr;
294     Если (CreatedMaterial->GetTextureParameterValue(ParameterName, InstanceValue))
296       Объявляет — FString TextureName;
297       Вызывает FactoryNode->GetStringAttribute(InputValueKey, TextureName)
299       Если (FPackageName::IsValidObjectPath(TextureName))
301         Если (UTexture* InputTexture = Cast<UTexture>(FSoftObjectPath(TextureName).TryLoad()))
303           Если (InputTexture != InstanceValue)
305             Ветка препроцессора — #if WITH_EDITOR
306               Если (UMaterialInstanceConstant* MaterialInstanceConstant = Cast<UMaterialInstanceConstant>(CreatedMaterial))
308                 Вызывает MaterialInstanceConstant->SetTextureParameterValueEditorOnly(ParameterName, InputTexture)
310               Фрагмент с неоднозначным синтаксисом — else
312             Если (UMaterialInstanceDynamic* MaterialInstanceDynamic = Cast<UMaterialInstanceDynamic>(CreatedMaterial))
314               Вызывает MaterialInstanceDynamic->SetTextureParameterValue(ParameterName, InputTexture)
```

<a id="sym-241934"></a>

## UInterchangeDatasmithMaterialPipeline::UpdateMaterialFactoryNodes

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithMaterialPipeline.cpp, строка 324 · function

```
void UInterchangeDatasmithMaterialPipeline::UpdateMaterialFactoryNodes(const TArray<UInterchangeShaderNode * > & ShaderNodes)
```

AST · строки 324–403

```
326 Объявляет — using namespace UE::DatasmithInterchange;
328 Перебор — for (UInterchangeShaderNode* ShaderNode : ShaderNodes)
330   Объявляет — const FString FactoryNodeUid = UInterchangeMaterialFactoryNode::GetMaterialFactoryNodeUidFromMaterialNodeUid(ShaderNode->GetUniqueID());
331   Объявляет — UInterchangeFactoryBaseNode* FactoryNode = BaseNodeContainer->GetFactoryNode(FactoryNodeUid);
332   Если (!ensure(FactoryNode || bIdentifyDuplicateMaterials))
334     Переходит к следующей итерации — continue;
338   Если (UInterchangeMaterialExpressionFactoryNode* MaterialExpressionFactoryNode = Cast<UInterchangeMaterialExpressionFactoryNode>(FactoryNode))
340     Объявляет — FString ExpressionClassName;
341     Вызывает MaterialExpressionFactoryNode->GetCustomExpressionClassName(ExpressionClassName)
343     Объявляет — UClass* MaterialExpressionClass = UE::Interchange::MaterialUtils::FindMaterialExpressionClass(*ExpressionClassName);
344     Если (!MaterialExpressionClass)
346       Вызывает UE_LOGF(LogInterchangeMaterialPipeline, Warning, "Invalid Material Expression Class.")
348     Иначе
351       Вызывает UInterchangeUserDefinedAttributesAPI::DuplicateAllUserDefinedAttribute(ShaderNode, MaterialExpressionFactoryNode, false)
352       Вызывает UInterchangeUserDefinedAttributesAPI::AddApplyAndFillDelegatesToFactory(MaterialExpressionFactoryNode, MaterialExpressionClass)
356   Если (UInterchangeDatasmithPbrMaterialNode* PbrMaterialNode = Cast<UInterchangeDatasmithPbrMaterialNode>(ShaderNode))
358     Объявляет — UInterchangeBaseMaterialFactoryNode* BaseMaterialFactoryNode = Cast<UInterchangeBaseMaterialFactoryNode>(FactoryNode);
359     Вызывает ensure(BaseMaterialFactoryNode)
361     Объявляет — TArray<FString> MaterialFunctionUids;
362     Вызывает PbrMaterialNode->GetMaterialFunctionsDependencies(MaterialFunctionUids)
363     Перебор — for (const FString& MaterialFunctionUid : MaterialFunctionUids)
365       Объявляет — const FString MaterialFunctionFactoryNodeUid = UInterchangeMaterialFactoryNode::GetMaterialFactoryNodeUidFromMaterialNodeUid(MaterialFunctionUid);
366       Вызывает ensure(BaseNodeContainer->GetFactoryNode(MaterialFunctionFactoryNodeUid))
367       Вызывает BaseMaterialFactoryNode->AddFactoryDependencyUid(MaterialFunctionFactoryNodeUid)
370     Вызывает PbrMaterialNode->RemoveAllMaterialFunctionsDependencies()
372     Если (UInterchangeMaterialFactoryNode* MaterialFactoryNode = Cast<UInterchangeMaterialFactoryNode>(FactoryNode))
374       Объявляет — EMaterialShadingModel ShadingModel;
375       Если (PbrMaterialNode->GetCustomShadingModel(ShadingModel))
377         Вызывает MaterialFactoryNode->SetCustomShadingModel(ShadingModel)
380       Объявляет — EBlendMode BlendMode;
381       Если (PbrMaterialNode->GetCustomBlendMode(BlendMode))
383         Вызывает MaterialFactoryNode->SetCustomBlendMode(BlendMode)
386       Объявляет — ETranslucencyLightingMode TranslucencyLightingMode;
387       Если (PbrMaterialNode->GetCustomTranslucencyLightingMode(TranslucencyLightingMode))
389         Вызывает MaterialFactoryNode->SetCustomTranslucencyLightingMode(TranslucencyLightingMode)
```

<a id="sym-241935"></a>

## UInterchangeDatasmithMaterialPipeline::PreImportDecalMaterialNode

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithMaterialPipeline.cpp, строка 405 · function

```
void UInterchangeDatasmithMaterialPipeline::PreImportDecalMaterialNode(UInterchangeBaseNodeContainer * NodeContainer,UInterchangeDecalMaterialNode * MaterialNode)
```

AST · строки 405–443

```
407 Объявляет — using namespace UE::DatasmithInterchange;
409 Объявляет — const FString MaterialNodeUid = UInterchangeDecalMaterialFactoryNode::GetMaterialFactoryNodeUidFromMaterialNodeUid(MaterialNode->GetUniqueID());
410 Объявляет — UInterchangeDecalMaterialFactoryNode* MaterialFactoryNode = NodeUtils::FindOrAddFactoryNode<UInterchangeDecalMaterialFactoryNode>(MaterialNode, NodeContainer, MaterialNodeUid);
413 Объявляет — FString DiffuseTexturePath;
414 Если (MaterialNode->GetCustomDiffuseTexturePath(DiffuseTexturePath))
416   Если (!FPackageName::IsValidObjectPath(DiffuseTexturePath))
418     Объявляет — const FString TextureUid = UInterchangeTexture2DFactoryNode::GetTextureFactoryNodeUidFromTextureNodeUid(NodeUtils::TexturePrefix + DiffuseTexturePath);
419     Вызывает MaterialFactoryNode->SetCustomDiffuseTexturePath(TextureUid)
420     Вызывает MaterialFactoryNode->AddFactoryDependencyUid(TextureUid)
423 Иначе
425   Вызывает UE_LOGF(LogInterchangeMaterialPipeline, Warning, "Decal Material Node doesn't have Diffuse Texture Path Attribute set.")
429 Объявляет — FString NormalTexturePath;
430 Если (MaterialNode->GetCustomNormalTexturePath(NormalTexturePath))
432   Если (!FPackageName::IsValidObjectPath(DiffuseTexturePath))
434     Объявляет — const FString TextureUid = UInterchangeTexture2DFactoryNode::GetTextureFactoryNodeUidFromTextureNodeUid(NodeUtils::TexturePrefix + DiffuseTexturePath);
435     Вызывает MaterialFactoryNode->SetCustomNormalTexturePath(TextureUid)
436     Вызывает MaterialFactoryNode->AddFactoryDependencyUid(TextureUid)
439 Иначе
441   Вызывает UE_LOGF(LogInterchangeMaterialPipeline, Warning, "Decal Material Node doesn't have Normal Texture Path Attribute set.")
```

<a id="sym-241936"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithMaterialPipeline.h, строка 20 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogInterchangeMaterialPipeline,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-241937"></a>

## UInterchangeDatasmithMaterialPipeline::UInterchangeDatasmithMaterialPipeline

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithMaterialPipeline.h, строка 27 · prototype

```
UInterchangeDatasmithMaterialPipeline::UInterchangeDatasmithMaterialPipeline()
```

[Разбор связанной реализации](symbols-0242.md#sym-241927)

<a id="sym-241938"></a>

## UInterchangeDatasmithMaterialPipeline::ExecutePipeline

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithMaterialPipeline.h, строка 30 · prototype

```
void UInterchangeDatasmithMaterialPipeline::ExecutePipeline(UInterchangeBaseNodeContainer * BaseNodeContainer,const TArray<UInterchangeSourceData * > & SourceDatas,const FString & ContentBasePath)
```

[Разбор связанной реализации](symbols-0242.md#sym-241928)

<a id="sym-241939"></a>

## UInterchangeDatasmithMaterialPipeline::ExecutePostImportPipeline

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithMaterialPipeline.h, строка 31 · prototype

```
void UInterchangeDatasmithMaterialPipeline::ExecutePostImportPipeline(const UInterchangeBaseNodeContainer * BaseNodeContainer,const FString & NodeKey,UObject * CreatedAsset,bool bIsAReimport)
```

[Разбор связанной реализации](symbols-0242.md#sym-241930)

<a id="sym-241940"></a>

## UInterchangeDatasmithMaterialPipeline::CanExecuteOnAnyThread

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithMaterialPipeline.h, строка 33 · function

```
bool UInterchangeDatasmithMaterialPipeline::CanExecuteOnAnyThread(EInterchangePipelineTask PipelineTask)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 33–37

```
36 Возвращает false
```

<a id="sym-241941"></a>

## UInterchangeDatasmithMaterialPipeline::PreImportMaterialNode

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithMaterialPipeline.h, строка 40 · prototype

```
void UInterchangeDatasmithMaterialPipeline::PreImportMaterialNode(UInterchangeBaseNodeContainer * NodeContainer,UInterchangeMaterialInstanceNode * MaterialNode)
```

[Разбор связанной реализации](symbols-0242.md#sym-241932)

<a id="sym-241942"></a>

## UInterchangeDatasmithMaterialPipeline::PostImportMaterialInstanceFactoryNode

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithMaterialPipeline.h, строка 41 · prototype

```
void UInterchangeDatasmithMaterialPipeline::PostImportMaterialInstanceFactoryNode(const UInterchangeBaseNodeContainer * NodeContainer,UInterchangeMaterialInstanceFactoryNode * FactoryNode,UMaterialInterface * CreatedMaterial)
```

[Разбор связанной реализации](symbols-0242.md#sym-241933)

<a id="sym-241943"></a>

## UInterchangeDatasmithMaterialPipeline::UpdateMaterialFactoryNodes

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithMaterialPipeline.h, строка 42 · prototype

```
void UInterchangeDatasmithMaterialPipeline::UpdateMaterialFactoryNodes(const TArray<UInterchangeShaderNode * > & ShaderNodes)
```

[Разбор связанной реализации](symbols-0242.md#sym-241934)

<a id="sym-241944"></a>

## UInterchangeDatasmithMaterialPipeline::PreImportDecalMaterialNode

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithMaterialPipeline.h, строка 43 · prototype

```
void UInterchangeDatasmithMaterialPipeline::PreImportDecalMaterialNode(UInterchangeBaseNodeContainer * NodeContainer,UInterchangeDecalMaterialNode * MaterialNode)
```

[Разбор связанной реализации](symbols-0242.md#sym-241935)

<a id="sym-241945"></a>

## UE::Interchange::StaticMeshUtils::HasValidTriangleData

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithPipeline.cpp, строка 42 · function

```
bool UE::Interchange::StaticMeshUtils::HasValidTriangleData(const FMeshDescription & MeshDescription,const FMeshBuildSettings & BuildSettings)
```

AST · строки 42–72

```
44 Объявляет — const FVector BuildScale = BuildSettings.BuildScale3D;
45 Объявляет — TVertexAttributesConstRef<FVector3f> VertexPositions = MeshDescription.GetVertexPositions();
46 Объявляет — FVector3f RawNormalScale(BuildScale.Y * BuildScale.Z, BuildScale.X * BuildScale.Z, BuildScale.X * BuildScale.Y);
48 Перебор — for (const FTriangleID TriangleID : MeshDescription.Triangles().GetElementIDs())
50   Объявляет — TArrayView<const FVertexID> VertexIDs = MeshDescription.GetTriangleVertices(TriangleID);
51   Объявляет — FVector3f Corners[3] = { VertexPositions[VertexIDs[0]], VertexPositions[VertexIDs[1]], VertexPositions[VertexIDs[2]] };
58   Объявляет — FVector3f RawNormal = (Corners[1] - Corners[2]) ^ (Corners[0] - Corners[2]);
59   Обновляет RawNormal операцией *= с RawNormalScale
60   Объявляет — float FourSquaredTriangleArea = RawNormal.SizeSquared();
64   Если (FourSquaredTriangleArea > 0.0f)
66     Возвращает true
71 Возвращает false
```

<a id="sym-241946"></a>

## UE::Interchange::StaticMeshUtils::IsMeshValid

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithPipeline.cpp, строка 74 · function

```
bool UE::Interchange::StaticMeshUtils::IsMeshValid(const UStaticMesh * StaticMesh)
```

AST · строки 74–91

```
77 Если (!StaticMesh->IsMeshDescriptionValid(0))
79   Возвращает false
82 Объявляет — const FMeshBuildSettings& BuildSettings = StaticMesh->GetSourceModel(0).BuildSettings;
83 Объявляет — const FMeshDescription& MeshDescription = *StaticMesh->GetMeshDescription(0);
85 Если (HasValidTriangleData(MeshDescription, BuildSettings))
87   Возвращает true
90 Возвращает false
```

<a id="sym-241947"></a>

## UInterchangeDatasmithPipeline::UInterchangeDatasmithPipeline

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithPipeline.cpp, строка 95 · function

```
UInterchangeDatasmithPipeline::UInterchangeDatasmithPipeline()
```

AST · строки 95–113

```
97 Записывает в CommonSkeletalMeshesAndAnimationsProperties значение CreateDefaultSubobject<UInterchangeGenericCommonSkeletalMeshesAndAnimationsProperties>("CommonSkeletalMeshesAndAnimationsProperties")
99 Записывает в CommonMeshesProperties значение CreateDefaultSubobject<UInterchangeGenericCommonMeshesProperties>("CommonMeshesProperties")
100 Записывает в CommonMeshesProperties->bConvertStaticsInBoneHierarchyToSkeletals значение false
101 Записывает в CommonMeshesProperties->bBakeMeshes значение false
103 Записывает в MaterialPipeline значение CreateDefaultSubobject<UInterchangeDatasmithMaterialPipeline>("DatasmithMaterialPipeline")
104 Записывает в MeshPipeline значение CreateDefaultSubobject<UInterchangeDatasmithStaticMeshPipeline>("DatasmithMeshPipeline")
105 Записывает в LevelPipeline значение CreateDefaultSubobject<UInterchangeDatasmithLevelPipeline>("DatasmithLevelPipeline")
106 Записывает в AnimationPipeline значение CreateDefaultSubobject<UInterchangeGenericAnimationPipeline>("AnimationPipeline")
108 Записывает в MeshPipeline->CommonMeshesProperties значение CommonMeshesProperties
109 Записывает в MeshPipeline->CommonSkeletalMeshesAndAnimationsProperties значение CommonSkeletalMeshesAndAnimationsProperties
111 Записывает в AnimationPipeline->CommonMeshesProperties значение CommonMeshesProperties
112 Записывает в AnimationPipeline->CommonSkeletalMeshesAndAnimationsProperties значение CommonSkeletalMeshesAndAnimationsProperties
```

<a id="sym-241948"></a>

## UInterchangeDatasmithPipeline::AdjustSettingsForContext

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithPipeline.cpp, строка 115 · function

```
void UInterchangeDatasmithPipeline::AdjustSettingsForContext(const FInterchangePipelineContextParams & ContextParams)
```

AST · строки 115–140

```
117 Вызывает Super::AdjustSettingsForContext(ContextParams)
119 Если (MaterialPipeline)
121   Вызывает MaterialPipeline->AdjustSettingsForContext(ContextParams)
124 Если (MeshPipeline)
126   Вызывает MeshPipeline->AdjustSettingsForContext(ContextParams)
129 Если (LevelPipeline)
131   Вызывает LevelPipeline->AdjustSettingsForContext(ContextParams)
134 Если (AnimationPipeline)
136   Вызывает AnimationPipeline->AdjustSettingsForContext(ContextParams)
139 Записывает в CacheContextParam значение ContextParams
```

<a id="sym-241949"></a>

## UInterchangeDatasmithPipeline::ExecutePipeline

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithPipeline.cpp, строка 142 · function

```
void UInterchangeDatasmithPipeline::ExecutePipeline(UInterchangeBaseNodeContainer * InBaseNodeContainer,const TArray<UInterchangeSourceData * > & SourceDatas,const FString & ContentBasePath)
```

AST · строки 142–233

```
144 Объявляет — using namespace UE::DatasmithInterchange;
146 Записывает в BaseNodeContainer значение InBaseNodeContainer
148 Вызывает ensure(BaseNodeContainer)
149 Вызывает ensure(Results)
151 Объявляет — auto ExecutePreImportPipelineFunc = [this, &SourceDatas, &ContentBasePath](UInterchangePipelineBase* Pipeline) { if (Pipeline) { Pipeline->AdjustSettingsForContext(CacheContextParam); Pipeline->SetResultsContainer(this->Results); Pipeline->ScriptedExecutePipeline(this->BaseNodeContainer, SourceDatas, ContentBasePath); } };
161 Вызывает ExecutePreImportPipelineFunc(MaterialPipeline)
162 Перебор — for (UInterchangeTextureFactoryNode* TextureFactoryNode : NodeUtils::GetNodes<UInterchangeTextureFactoryNode>(BaseNodeContainer))
164   Вызывает PreImportTextureFactoryNode(TextureFactoryNode)
167 Вызывает ExecutePreImportPipelineFunc(MeshPipeline)
169 Если (CacheContextParam.ContextType == EInterchangePipelineContext::SceneImport || CacheContextParam.ContextType == EInterchangePipelineContext::SceneReimport)
171   Вызывает ExecutePreImportPipelineFunc(LevelPipeline)
172   Вызывает ExecutePreImportPipelineFunc(AnimationPipeline)
174   Объявляет — const FString PackageSubPath = FPaths::GetBaseFilename(SourceDatas[0]->GetFilename());
176   Ветка препроцессора — #if WITH_EDITORONLY_DATA
177     Вызывает LevelPipeline->SceneImportFactoryNode->SetCustomSubPath(PackageSubPath)
181   Перебор — for (UInterchangeTextureFactoryNode* TextureFactoryNode : NodeUtils::GetNodes<UInterchangeTextureFactoryNode>(BaseNodeContainer))
183     Вызывает TextureFactoryNode->SetCustomSubPath(FPaths::Combine(PackageSubPath, "Textures"))
184     Вызывает TextureFactoryNode->SetEnabled(true)
188   Перебор — for (UInterchangeBaseMaterialFactoryNode* MaterialFactoryNode : NodeUtils::GetNodes<UInterchangeBaseMaterialFactoryNode>(BaseNodeContainer))
190     Если (bCreateMaterialReferencesFolders)
192       Если (MaterialFactoryNode->IsA<UInterchangeMaterialFactoryNode>())
194         Вызывает MaterialFactoryNode->SetCustomSubPath(FPaths::Combine(PackageSubPath, "Materials/References"))
196       Иначе
196         Если (MaterialFactoryNode->IsA<UInterchangeMaterialFunctionFactoryNode>())
198           Вызывает MaterialFactoryNode->SetCustomSubPath(FPaths::Combine(PackageSubPath, "Materials/References/Functions"))
200         Иначе
202           Вызывает MaterialFactoryNode->SetCustomSubPath(FPaths::Combine(PackageSubPath, "Materials"))
205     Иначе
207       Вызывает MaterialFactoryNode->SetCustomSubPath(FPaths::Combine(PackageSubPath, "Materials"))
209     Вызывает MaterialFactoryNode->SetEnabled(true)
213   Перебор — for (UInterchangeStaticMeshFactoryNode* StaticMeshFactoryNode : NodeUtils::GetNodes<UInterchangeStaticMeshFactoryNode>(BaseNodeContainer))
215     Вызывает StaticMeshFactoryNode->SetCustomSubPath(FPaths::Combine(PackageSubPath, "Geometries"))
216     Вызывает StaticMeshFactoryNode->SetEnabled(true)
220   Перебор — for (UInterchangeLevelSequenceFactoryNode* AnimationTrackSetFactoryNode : NodeUtils::GetNodes<UInterchangeLevelSequenceFactoryNode>(BaseNodeContainer))
222     Вызывает AnimationTrackSetFactoryNode->SetCustomSubPath(FPaths::Combine(PackageSubPath, "Animations"))
223     Вызывает AnimationTrackSetFactoryNode->SetEnabled(true)
227   Перебор — for (UInterchangeSceneVariantSetsFactoryNode* LevelVariantSetFactoryNode : NodeUtils::GetNodes<UInterchangeSceneVariantSetsFactoryNode>(BaseNodeContainer))
229     Вызывает LevelVariantSetFactoryNode->SetCustomSubPath(FPaths::Combine(PackageSubPath, "Variants"))
230     Вызывает LevelVariantSetFactoryNode->SetEnabled(true)
```

<a id="sym-241950"></a>

## UInterchangeDatasmithPipeline::ExecutePipeline::__anon91af34270102

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithPipeline.cpp, строка 152 · function

```
UInterchangeDatasmithPipeline::ExecutePipeline::__anon91af34270102(UInterchangePipelineBase* Pipeline)
```

Лямбда AST · строки 152–159

```
151 Захват лямбды — [this, &SourceDatas, &ContentBasePath]
153 Если (Pipeline)
155   Вызывает Pipeline->AdjustSettingsForContext(CacheContextParam)
156   Вызывает Pipeline->SetResultsContainer(this->Results)
157   Вызывает Pipeline->ScriptedExecutePipeline(this->BaseNodeContainer, SourceDatas, ContentBasePath)
```

<a id="sym-241951"></a>

## UInterchangeDatasmithPipeline::ExecutePostImportPipeline

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithPipeline.cpp, строка 235 · function

```
void UInterchangeDatasmithPipeline::ExecutePostImportPipeline(const UInterchangeBaseNodeContainer * InBaseNodeContainer,const FString & NodeKey,UObject * CreatedAsset,bool bIsAReimport)
```

AST · строки 235–262

```
237 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UInterchangeDatasmithPipeline::ExecutePostImportPipeline)
239 Если (MaterialPipeline)
241   Вызывает MaterialPipeline->ScriptedExecutePostImportPipeline(InBaseNodeContainer, NodeKey, CreatedAsset, bIsAReimport)
244 Если (MeshPipeline)
246   Вызывает MeshPipeline->ScriptedExecutePostImportPipeline(InBaseNodeContainer, NodeKey, CreatedAsset, bIsAReimport)
249 Объявляет — const bool bSceneImport = CacheContextParam.ContextType == EInterchangePipelineContext::SceneImport || CacheContextParam.ContextType == EInterchangePipelineContext::SceneReimport;
250 Если (bSceneImport)
252   Если (LevelPipeline)
254     Вызывает LevelPipeline->ScriptedExecutePostImportPipeline(InBaseNodeContainer, NodeKey, CreatedAsset, bIsAReimport)
257   Если (AnimationPipeline)
259     Вызывает AnimationPipeline->ScriptedExecutePostImportPipeline(InBaseNodeContainer, NodeKey, CreatedAsset, bIsAReimport)
```

<a id="sym-241952"></a>

## UInterchangeDatasmithPipeline::PreImportTextureFactoryNode

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithPipeline.cpp, строка 264 · function

```
void UInterchangeDatasmithPipeline::PreImportTextureFactoryNode(UInterchangeTextureFactoryNode * TextureFactoryNode) const
```

AST · строки 264–405

```
266 Объявляет — using namespace UE::DatasmithInterchange;
268 Объявляет — TArray<FString> TargetNodes;
269 Вызывает TextureFactoryNode->GetTargetNodeUids(TargetNodes)
270 Если (TargetNodes.Num() == 0)
272   Завершает вызов без значения
275 Объявляет — const UInterchangeBaseNode* TargetNode = BaseNodeContainer->GetNode(TargetNodes[0]);
276 Если (!FInterchangeDatasmithTextureData::HasData(TargetNode))
278   Завершает вызов без значения
281 Объявляет — FInterchangeDatasmithTextureDataConst TextureData(TargetNode);
282 Объявляет — TOptional< bool > bLocalFlipNormalMapGreenChannel;
283 Объявляет — TOptional< TextureMipGenSettings > MipGenSettings;
284 Объявляет — TOptional< TextureGroup > LODGroup;
285 Объявляет — TOptional< TextureCompressionSettings > CompressionSettings;
288 Объявляет — EDatasmithTextureMode TextureMode;
289 Если (TextureData.GetCustomTextureMode(TextureMode))
291   Выбор ветви — switch (TextureMode)
293     Ветка EDatasmithTextureMode::Diffuse
294       Записывает в LODGroup значение TEXTUREGROUP_World
295       Выходит из ближайшего цикла или switch — break;
296     Ветка EDatasmithTextureMode::Specular
297       Записывает в LODGroup значение TEXTUREGROUP_WorldSpecular
298       Выходит из ближайшего цикла или switch — break;
299     Ветка EDatasmithTextureMode::Bump
300     Ветка EDatasmithTextureMode::Normal
301       Записывает в LODGroup значение TEXTUREGROUP_WorldNormalMap
302       Записывает в CompressionSettings значение TC_Normalmap
303       Выходит из ближайшего цикла или switch — break;
304     Ветка EDatasmithTextureMode::NormalGreenInv
305       Записывает в LODGroup значение TEXTUREGROUP_WorldNormalMap
306       Записывает в CompressionSettings значение TC_Normalmap
307       Записывает в bLocalFlipNormalMapGreenChannel значение true
308       Выходит из ближайшего цикла или switch — break;
312 Объявляет — const TOptional< float > RGBCurve = [&TextureData]() -> TOptional< float > { float ElementRGBCurve; if (TextureData.GetCustomRGBCurve(ElementRGBCurve) && FMath::IsNearlyEqual(ElementRGBCurve, 1.0f) == false && ElementRGBCurve > 0.f) { return ElementRGBCurve; } return {}; }();
326 Операция — static_assert(TextureAddress::TA_Wrap == (int)EDatasmithTextureAddress::Wrap && TextureAddress::TA_Mirror == (int)EDatasmithTextureAddress::Mirror, "Texture Address enum doesn't match!");
328 Объявляет — TOptional< TextureFilter > TexFilter;
329 Объявляет — EDatasmithTextureFilter TextureFilter;
330 Если (TextureData.GetCustomTextureFilter(TextureFilter))
332   Выбор ветви — switch (TextureFilter)
334     Ветка EDatasmithTextureFilter::Nearest
335       Записывает в TexFilter значение TextureFilter::TF_Nearest
336       Выходит из ближайшего цикла или switch — break;
337     Ветка EDatasmithTextureFilter::Bilinear
338       Записывает в TexFilter значение TextureFilter::TF_Bilinear
339       Выходит из ближайшего цикла или switch — break;
340     Ветка EDatasmithTextureFilter::Trilinear
341       Записывает в TexFilter значение TextureFilter::TF_Trilinear
342       Выходит из ближайшего цикла или switch — break;
346 Объявляет — TOptional< bool > bSrgb;
347 Объявляет — EDatasmithColorSpace ColorSpace;
348 Если (TextureData.GetCustomSRGB(ColorSpace))
350   Если (ColorSpace == EDatasmithColorSpace::sRGB)
352     Записывает в bSrgb значение true
354   Иначе
354     Если (ColorSpace == EDatasmithColorSpace::Linear)
356       Записывает в bSrgb значение false
360 Объявляет — EDatasmithTextureAddress AddressX;
361 Объявляет — EDatasmithTextureAddress AddressY;
362 Объявляет — UInterchangeTexture2DFactoryNode* Texture2DFactoryNode = Cast<UInterchangeTexture2DFactoryNode>(TextureFactoryNode);
363 Если (Texture2DFactoryNode && TextureData.GetCustomTextureAddressX(AddressX) && TextureData.GetCustomTextureAddressY(AddressY))
367   Вызывает Texture2DFactoryNode->SetCustomAddressX((TextureAddress)AddressX)
368   Вызывает Texture2DFactoryNode->SetCustomAddressY((TextureAddress)AddressY)
371 Если (bSrgb.IsSet())
373   Вызывает TextureFactoryNode->SetCustomSRGB(bSrgb.GetValue())
376 Если (bLocalFlipNormalMapGreenChannel.IsSet())
378   Вызывает TextureFactoryNode->SetCustombFlipGreenChannel(bLocalFlipNormalMapGreenChannel.GetValue())
381 Если (MipGenSettings.IsSet())
383   Вызывает TextureFactoryNode->SetCustomMipGenSettings(MipGenSettings.GetValue())
386 Если (LODGroup.IsSet())
388   Вызывает TextureFactoryNode->SetCustomLODGroup(LODGroup.GetValue())
391 Если (CompressionSettings.IsSet())
393   Вызывает TextureFactoryNode->SetCustomCompressionSettings(CompressionSettings.GetValue())
396 Если (RGBCurve.IsSet())
398   Вызывает TextureFactoryNode->SetCustomAdjustRGBCurve(RGBCurve.GetValue())
401 Если (TexFilter.IsSet())
403   Вызывает TextureFactoryNode->SetCustomFilter(TexFilter.GetValue())
```

<a id="sym-241953"></a>

## UInterchangeDatasmithPipeline::PreImportTextureFactoryNode::__anon91af34270202

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithPipeline.cpp, строка 313 · function

```
TOptional<float> UInterchangeDatasmithPipeline::PreImportTextureFactoryNode::__anon91af34270202()
```

Лямбда AST · строки 313–324

```
312 Захват лямбды — [&TextureData]
314 Объявляет — float ElementRGBCurve;
316 Если (TextureData.GetCustomRGBCurve(ElementRGBCurve) && FMath::IsNearlyEqual(ElementRGBCurve, 1.0f) == false && ElementRGBCurve > 0.f)
320   Возвращает ElementRGBCurve
323 Возвращает {}
```

<a id="sym-241954"></a>

## UInterchangeDatasmithStaticMeshPipeline::ExecutePipeline

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithStaticMeshPipeline.cpp, строка 21 · function

```
void UInterchangeDatasmithStaticMeshPipeline::ExecutePipeline(UInterchangeBaseNodeContainer * NodeContainer,const TArray<UInterchangeSourceData * > & InSourceDatas,const FString & ContentBasePath)
```

AST · строки 21–53

```
23 Объявляет — using namespace UE::DatasmithInterchange;
25 Вызывает Super::ExecutePipeline(NodeContainer, InSourceDatas, ContentBasePath)
28 Перебор — for (UInterchangeStaticMeshFactoryNode* MeshFactoryNode : NodeUtils::GetNodes<UInterchangeStaticMeshFactoryNode>(NodeContainer))
30   Объявляет — TArray<FString> TargetNodes;
31   Вызывает MeshFactoryNode->GetTargetNodeUids(TargetNodes)
32   Если (TargetNodes.Num() == 0)
34     Переходит к следующей итерации — continue;
37   Объявляет — const UInterchangeMeshNode* MeshNode = Cast< UInterchangeMeshNode>(NodeContainer->GetNode(TargetNodes[0]));
38   Если (!MeshNode)
40     Переходит к следующей итерации — continue;
43   Объявляет — FString MaterialUid;
44   Если (!MeshNode->GetStringAttribute(MeshUtils::MeshMaterialAttrName, MaterialUid))
46     Переходит к следующей итерации — continue;
49   Объявляет — const FString MaterialFactoryUid = UInterchangeMaterialFactoryNode::GetMaterialFactoryNodeUidFromMaterialNodeUid(MaterialUid);
50   Вызывает MeshFactoryNode->AddFactoryDependencyUid(MaterialFactoryUid)
51   Вызывает MeshFactoryNode->AddStringAttribute(MeshUtils::MeshMaterialAttrName, MaterialFactoryUid)
```

<a id="sym-241955"></a>

## UInterchangeDatasmithStaticMeshPipeline::ExecutePostImportPipeline

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithStaticMeshPipeline.cpp, строка 55 · function

```
void UInterchangeDatasmithStaticMeshPipeline::ExecutePostImportPipeline(const UInterchangeBaseNodeContainer * NodeContainer,const FString & FactoryNodeKey,UObject * CreatedAsset,bool bIsAReimport)
```

AST · строки 55–81

```
57 Объявляет — using namespace UE::DatasmithInterchange;
59 Если (!NodeContainer || !CreatedAsset)
61   Завершает вызов без значения
64 Вызывает Super::ExecutePostImportPipeline(NodeContainer, FactoryNodeKey, CreatedAsset, bIsAReimport)
67 Объявляет — UStaticMesh* StaticMesh = Cast<UStaticMesh>(CreatedAsset);
68 Если (!StaticMesh)
70   Завершает вызов без значения
73 Объявляет — const UInterchangeStaticMeshFactoryNode* FactoryNode = Cast< UInterchangeStaticMeshFactoryNode>(NodeContainer->GetFactoryNode(FactoryNodeKey));
74 Если (!FactoryNode)
76   Завершает вызов без значения
79 Вызывает ApplyMaterials(NodeContainer, FactoryNode, StaticMesh)
80 Вызывает ApplyAdditionalData(NodeContainer, FactoryNode, StaticMesh)
```

<a id="sym-241956"></a>

## UInterchangeDatasmithStaticMeshPipeline::ApplyMaterials

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithStaticMeshPipeline.cpp, строка 83 · function

```
void UInterchangeDatasmithStaticMeshPipeline::ApplyMaterials(const UInterchangeBaseNodeContainer * NodeContainer,const UInterchangeStaticMeshFactoryNode * FactoryNode,UStaticMesh * StaticMesh) const
```

AST · строки 83–109

```
85 Объявляет — using namespace UE::DatasmithInterchange;
87 Объявляет — FString MaterialFactoryUid;
88 Если (!FactoryNode->GetStringAttribute(MeshUtils::MeshMaterialAttrName, MaterialFactoryUid))
90   Завершает вызов без значения
93 Объявляет — const UInterchangeBaseMaterialFactoryNode* MaterialFactoryNode = Cast< UInterchangeBaseMaterialFactoryNode>(NodeContainer->GetFactoryNode(MaterialFactoryUid));
94 Если (!MaterialFactoryNode)
96   Завершает вызов без значения
99 Объявляет — FSoftObjectPath MaterialFactoryNodeReferenceObject;
100 Вызывает MaterialFactoryNode->GetCustomReferenceObject(MaterialFactoryNodeReferenceObject)
101 Если (UMaterialInterface* MaterialInterface = Cast<UMaterialInterface>(MaterialFactoryNodeReferenceObject.ResolveObject()))
103   Объявляет — TArray<FStaticMaterial>& StaticMaterials = StaticMesh->GetStaticMaterials();
104   Перебор — for (FStaticMaterial& StaticMaterial : StaticMaterials)
106     Записывает в StaticMaterial.MaterialInterface значение MaterialInterface
```

<a id="sym-241957"></a>

## UInterchangeDatasmithStaticMeshPipeline::ApplyAdditionalData

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithStaticMeshPipeline.cpp, строка 111 · function

```
void UInterchangeDatasmithStaticMeshPipeline::ApplyAdditionalData(const UInterchangeBaseNodeContainer * NodeContainer,const UInterchangeStaticMeshFactoryNode * FactoryNode,UStaticMesh * StaticMesh) const
```

AST · строки 111–174

```
113 Ветка препроцессора — #if WITH_EDITORONLY_DATA
114   Объявляет — TArray<FString> TargetNodes;
115   Вызывает FactoryNode->GetTargetNodeUids(TargetNodes)
116   Если (TargetNodes.Num() == 0)
118     Завершает вызов без значения
121   Объявляет — const FString& MeshNodeUid = TargetNodes[0];
123   Объявляет — TArray<UDatasmithInterchangeStaticMeshDataNode*> StaticMeshDataNodes;
124   Вызывает NodeContainer->GetNodesOfType<UDatasmithInterchangeStaticMeshDataNode>(StaticMeshDataNodes)
125   Если (StaticMeshDataNodes.Num() == 0)
127     Завершает вызов без значения
130   Объявляет — const UDatasmithInterchangeStaticMeshDataNode* StaticMeshDataNode = StaticMeshDataNodes[0];
131   Если (!StaticMeshDataNode)
133     Завершает вызов без значения
136   Ветка препроцессора — #ifdef NO_MONOLITHIC_BUILD
137     Если (const TObjectPtr<UDatasmithAdditionalData>* AdditionalDataPtr = StaticMeshDataNode->AdditionalDataMap.Find(MeshNodeUid))
139       Если (UDatasmithParametricSurfaceData* AdditionalData = Cast<UDatasmithParametricSurfaceData>(AdditionalDataPtr->Get()))
141         Объявляет — FDatasmithStaticMeshImportOptions StaticMeshOptions;
142         Объявляет — FDatasmithAssetImportOptions AssetOptions;
144         Объявляет — UDatasmithStaticMeshImportData::DefaultOptionsPair ImportOptions = UDatasmithStaticMeshImportData::DefaultOptionsPair(StaticMeshOptions, AssetOptions);
146         Объявляет — UDatasmithStaticMeshImportData* MeshImportData = UDatasmithStaticMeshImportData::GetImportDataForStaticMesh(StaticMesh, ImportOptions);
148         Если (MeshImportData)
150           Объявляет — FString SourceUri;
151           Объявляет — FMD5Hash SourceHash;
152           Если (SourceDatas.Num() > 0)
154             Записывает в SourceUri значение SourceDatas[0]->GetFilename()
155             Объявляет — TOptional<FMD5Hash> OptHash = SourceDatas[0]->GetFileContentHash();
156             Если (OptHash.IsSet())
158               Записывает в SourceHash значение OptHash.GetValue()
163           Вызывает MeshImportData->Update(SourceUri, &SourceHash)
164           Записывает в MeshImportData->DatasmithImportInfo значение FDatasmithImportInfo(SourceUri, SourceHash)
167           Вызывает AdditionalData->Rename(nullptr, MeshImportData)
168           Вызывает MeshImportData->AdditionalData.Add(AdditionalData)
```

<a id="sym-241958"></a>

## UInterchangeDatasmithStaticMeshPipeline::ExecutePipeline

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithStaticMeshPipeline.h, строка 20 · prototype

```
void UInterchangeDatasmithStaticMeshPipeline::ExecutePipeline(UInterchangeBaseNodeContainer * BaseNodeContainer,const TArray<UInterchangeSourceData * > & SourceDatas,const FString & ContentBasePath)
```

[Разбор связанной реализации](symbols-0242.md#sym-241954)

<a id="sym-241959"></a>

## UInterchangeDatasmithStaticMeshPipeline::ExecutePostImportPipeline

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithStaticMeshPipeline.h, строка 21 · prototype

```
void UInterchangeDatasmithStaticMeshPipeline::ExecutePostImportPipeline(const UInterchangeBaseNodeContainer * BaseNodeContainer,const FString & NodeKey,UObject * CreatedAsset,bool bIsAReimport)
```

[Разбор связанной реализации](symbols-0242.md#sym-241955)

<a id="sym-241960"></a>

## UInterchangeDatasmithStaticMeshPipeline::CanExecuteOnAnyThread

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithStaticMeshPipeline.h, строка 23 · function

```
bool UInterchangeDatasmithStaticMeshPipeline::CanExecuteOnAnyThread(EInterchangePipelineTask PipelineTask)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 23–27

```
26 Возвращает false
```

<a id="sym-241961"></a>

## UInterchangeDatasmithStaticMeshPipeline::ApplyMaterials

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithStaticMeshPipeline.h, строка 30 · prototype

```
void UInterchangeDatasmithStaticMeshPipeline::ApplyMaterials(const UInterchangeBaseNodeContainer * NodeContainer,const UInterchangeStaticMeshFactoryNode * FactoryNode,UStaticMesh * StaticMesh) const
```

[Разбор связанной реализации](symbols-0242.md#sym-241956)

<a id="sym-241962"></a>

## UInterchangeDatasmithStaticMeshPipeline::ApplyAdditionalData

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithStaticMeshPipeline.h, строка 31 · prototype

```
void UInterchangeDatasmithStaticMeshPipeline::ApplyAdditionalData(const UInterchangeBaseNodeContainer * NodeContainer,const UInterchangeStaticMeshFactoryNode * FactoryNode,UStaticMesh * StaticMesh) const
```

[Разбор связанной реализации](symbols-0242.md#sym-241957)

<a id="sym-241963"></a>

## UE::DatasmithInterchange::FInterchangeDatasmithTextureDataConst::FInterchangeDatasmithTextureDataConst

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithTextureData.cpp, строка 24 · function

```
UE::DatasmithInterchange::FInterchangeDatasmithTextureDataConst::FInterchangeDatasmithTextureDataConst(const UInterchangeBaseNode * InNode)
```

AST · строки 24–26

```
25 Инициализирует — : ConstBaseNode(InNode)
26 Пустое тело функции.
```

<a id="sym-241964"></a>

## UE::DatasmithInterchange::FInterchangeDatasmithTextureData::FInterchangeDatasmithTextureData

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithTextureData.cpp, строка 28 · function

```
UE::DatasmithInterchange::FInterchangeDatasmithTextureData::FInterchangeDatasmithTextureData(UInterchangeBaseNode * InNode)
```

AST · строки 28–33

```
29 Инициализирует — : FInterchangeDatasmithTextureDataConst(InNode) , BaseNode(InNode)
32 Вызывает BaseNode->AddBooleanAttribute(DatasmithTextureDataKey, true)
```

<a id="sym-241965"></a>

## UE::DatasmithInterchange::FInterchangeDatasmithTextureDataConst::HasData

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithTextureData.cpp, строка 35 · function

```
bool UE::DatasmithInterchange::FInterchangeDatasmithTextureDataConst::HasData(const UInterchangeBaseNode * Node)
```

AST · строки 35–44

```
37 Объявляет — bool bTextureData;
38 Если (Node && Node->GetAttribute(DatasmithTextureDataKey, bTextureData) && bTextureData)
40   Возвращает true
43 Возвращает false
```

<a id="sym-241966"></a>

## UE::DatasmithInterchange::FInterchangeDatasmithTextureDataConst::GetCustomFile

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithTextureData.cpp, строка 46 · function

```
bool UE::DatasmithInterchange::FInterchangeDatasmithTextureDataConst::GetCustomFile(FString & AttributeValue) const
```

Возвращает результат IMPLEMENT_GET_ATTRIBUTE с аргументами FileKey. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–49

```
48 Возвращает IMPLEMENT_GET_ATTRIBUTE(FileKey)
```

<a id="sym-241967"></a>

## UE::DatasmithInterchange::FInterchangeDatasmithTextureData::SetCustomFile

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithTextureData.cpp, строка 51 · function

```
bool UE::DatasmithInterchange::FInterchangeDatasmithTextureData::SetCustomFile(const FString & AttributeValue)
```

Возвращает результат IMPLEMENT_SET_ATTRIBUTE с аргументами FileKey. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–54

```
53 Возвращает IMPLEMENT_SET_ATTRIBUTE(FileKey)
```

<a id="sym-241968"></a>

## UE::DatasmithInterchange::FInterchangeDatasmithTextureDataConst::GetCustomTextureMode

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithTextureData.cpp, строка 56 · function

```
bool UE::DatasmithInterchange::FInterchangeDatasmithTextureDataConst::GetCustomTextureMode(EDatasmithTextureMode & InAttributeValue) const
```

AST · строки 56–65

```
58 Объявляет — uint8 AttributeValue = 0;
59 Если (IMPLEMENT_GET_ATTRIBUTE(TextureModeKey))
61   Записывает в InAttributeValue значение static_cast<EDatasmithTextureMode>(AttributeValue)
62   Возвращает true
64 Возвращает false
```

<a id="sym-241969"></a>

## UE::DatasmithInterchange::FInterchangeDatasmithTextureData::SetCustomTextureMode

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithTextureData.cpp, строка 67 · function

```
bool UE::DatasmithInterchange::FInterchangeDatasmithTextureData::SetCustomTextureMode(const EDatasmithTextureMode & InAttributeValue)
```

AST · строки 67–71

```
69 Объявляет — uint8 AttributeValue = static_cast<uint8>(InAttributeValue);
70 Возвращает IMPLEMENT_SET_ATTRIBUTE(TextureModeKey)
```

<a id="sym-241970"></a>

## UE::DatasmithInterchange::FInterchangeDatasmithTextureDataConst::GetCustomTextureFilter

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithTextureData.cpp, строка 73 · function

```
bool UE::DatasmithInterchange::FInterchangeDatasmithTextureDataConst::GetCustomTextureFilter(EDatasmithTextureFilter & InAttributeValue) const
```

AST · строки 73–82

```
75 Объявляет — uint8 AttributeValue = 0;
76 Если (IMPLEMENT_GET_ATTRIBUTE(TextureFilterKey))
78   Записывает в InAttributeValue значение static_cast<EDatasmithTextureFilter>(AttributeValue)
79   Возвращает true
81 Возвращает false
```

<a id="sym-241971"></a>

## UE::DatasmithInterchange::FInterchangeDatasmithTextureData::SetCustomTextureFilter

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithTextureData.cpp, строка 84 · function

```
bool UE::DatasmithInterchange::FInterchangeDatasmithTextureData::SetCustomTextureFilter(const EDatasmithTextureFilter & InAttributeValue)
```

AST · строки 84–88

```
86 Объявляет — uint8 AttributeValue = static_cast<uint8>(InAttributeValue);
87 Возвращает IMPLEMENT_SET_ATTRIBUTE(TextureFilterKey)
```

<a id="sym-241972"></a>

## UE::DatasmithInterchange::FInterchangeDatasmithTextureDataConst::GetCustomTextureAddressX

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithTextureData.cpp, строка 90 · function

```
bool UE::DatasmithInterchange::FInterchangeDatasmithTextureDataConst::GetCustomTextureAddressX(EDatasmithTextureAddress & InAttributeValue) const
```

AST · строки 90–99

```
92 Объявляет — uint8 AttributeValue = 0;
93 Если (IMPLEMENT_GET_ATTRIBUTE(TextureAddressXKey))
95   Записывает в InAttributeValue значение static_cast<EDatasmithTextureAddress>(AttributeValue)
96   Возвращает true
98 Возвращает false
```

<a id="sym-241973"></a>

## UE::DatasmithInterchange::FInterchangeDatasmithTextureData::SetCustomTextureAddressX

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithTextureData.cpp, строка 101 · function

```
bool UE::DatasmithInterchange::FInterchangeDatasmithTextureData::SetCustomTextureAddressX(const EDatasmithTextureAddress & InAttributeValue)
```

AST · строки 101–105

```
103 Объявляет — uint8 AttributeValue = static_cast<uint8>(InAttributeValue);
104 Возвращает IMPLEMENT_SET_ATTRIBUTE(TextureAddressXKey)
```

<a id="sym-241974"></a>

## UE::DatasmithInterchange::FInterchangeDatasmithTextureDataConst::GetCustomTextureAddressY

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithTextureData.cpp, строка 107 · function

```
bool UE::DatasmithInterchange::FInterchangeDatasmithTextureDataConst::GetCustomTextureAddressY(EDatasmithTextureAddress & InAttributeValue) const
```

AST · строки 107–116

```
109 Объявляет — uint8 AttributeValue = 0;
110 Если (IMPLEMENT_GET_ATTRIBUTE(TextureAddressYKey))
112   Записывает в InAttributeValue значение static_cast<EDatasmithTextureAddress>(AttributeValue)
113   Возвращает true
115 Возвращает false
```

<a id="sym-241975"></a>

## UE::DatasmithInterchange::FInterchangeDatasmithTextureData::SetCustomTextureAddressY

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithTextureData.cpp, строка 118 · function

```
bool UE::DatasmithInterchange::FInterchangeDatasmithTextureData::SetCustomTextureAddressY(const EDatasmithTextureAddress & InAttributeValue)
```

AST · строки 118–122

```
120 Объявляет — uint8 AttributeValue = static_cast<uint8>(InAttributeValue);
121 Возвращает IMPLEMENT_SET_ATTRIBUTE(TextureAddressYKey)
```

<a id="sym-241976"></a>

## UE::DatasmithInterchange::FInterchangeDatasmithTextureDataConst::GetCustomAllowResize

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithTextureData.cpp, строка 124 · function

```
bool UE::DatasmithInterchange::FInterchangeDatasmithTextureDataConst::GetCustomAllowResize(bool & AttributeValue) const
```

Возвращает результат IMPLEMENT_GET_ATTRIBUTE с аргументами AllowResizeKey. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 124–127

```
126 Возвращает IMPLEMENT_GET_ATTRIBUTE(AllowResizeKey)
```

<a id="sym-241977"></a>

## UE::DatasmithInterchange::FInterchangeDatasmithTextureData::SetCustomAllowResize

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithTextureData.cpp, строка 129 · function

```
bool UE::DatasmithInterchange::FInterchangeDatasmithTextureData::SetCustomAllowResize(const bool & AttributeValue)
```

Возвращает результат IMPLEMENT_SET_ATTRIBUTE с аргументами AllowResizeKey. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 129–132

```
131 Возвращает IMPLEMENT_SET_ATTRIBUTE(AllowResizeKey)
```

<a id="sym-241978"></a>

## UE::DatasmithInterchange::FInterchangeDatasmithTextureDataConst::GetCustomRGBCurve

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithTextureData.cpp, строка 134 · function

```
bool UE::DatasmithInterchange::FInterchangeDatasmithTextureDataConst::GetCustomRGBCurve(float & AttributeValue) const
```

Возвращает результат IMPLEMENT_GET_ATTRIBUTE с аргументами RGBCurveKey. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 134–137

```
136 Возвращает IMPLEMENT_GET_ATTRIBUTE(RGBCurveKey)
```

<a id="sym-241979"></a>

## UE::DatasmithInterchange::FInterchangeDatasmithTextureData::SetCustomRGBCurve

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithTextureData.cpp, строка 139 · function

```
bool UE::DatasmithInterchange::FInterchangeDatasmithTextureData::SetCustomRGBCurve(const float & AttributeValue)
```

Возвращает результат IMPLEMENT_SET_ATTRIBUTE с аргументами RGBCurveKey. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 139–142

```
141 Возвращает IMPLEMENT_SET_ATTRIBUTE(RGBCurveKey)
```

<a id="sym-241980"></a>

## UE::DatasmithInterchange::FInterchangeDatasmithTextureDataConst::GetCustomSRGB

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithTextureData.cpp, строка 144 · function

```
bool UE::DatasmithInterchange::FInterchangeDatasmithTextureDataConst::GetCustomSRGB(EDatasmithColorSpace & InAttributeValue) const
```

AST · строки 144–153

```
146 Объявляет — uint8 AttributeValue = 0;
147 Если (IMPLEMENT_GET_ATTRIBUTE(SRGBKey))
149   Записывает в InAttributeValue значение static_cast<EDatasmithColorSpace>(AttributeValue)
150   Возвращает true
152 Возвращает false
```

<a id="sym-241981"></a>

## UE::DatasmithInterchange::FInterchangeDatasmithTextureData::SetCustomSRGB

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithTextureData.cpp, строка 155 · function

```
bool UE::DatasmithInterchange::FInterchangeDatasmithTextureData::SetCustomSRGB(const EDatasmithColorSpace & InAttributeValue)
```

AST · строки 155–159

```
157 Объявляет — uint8 AttributeValue = static_cast<uint8>(InAttributeValue);
158 Возвращает IMPLEMENT_SET_ATTRIBUTE(SRGBKey)
```

<a id="sym-241982"></a>

## UE::DatasmithInterchange::TextureUtils::ApplyTextureElementToNode

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithTextureData.cpp, строка 163 · function

```
void UE::DatasmithInterchange::TextureUtils::ApplyTextureElementToNode(const TSharedRef<IDatasmithTextureElement> & TextureElement,UInterchangeBaseNode * BaseNode)
```

AST · строки 163–175

```
165 Объявляет — FInterchangeDatasmithTextureData TextureData(BaseNode);
167 Вызывает TextureData.SetCustomFile(TextureElement->GetFile())
168 Вызывает TextureData.SetCustomTextureMode(TextureElement->GetTextureMode())
169 Вызывает TextureData.SetCustomTextureFilter(TextureElement->GetTextureFilter())
170 Вызывает TextureData.SetCustomTextureAddressX(TextureElement->GetTextureAddressX())
171 Вызывает TextureData.SetCustomTextureAddressY(TextureElement->GetTextureAddressY())
172 Вызывает TextureData.SetCustomAllowResize(TextureElement->GetAllowResize())
173 Вызывает TextureData.SetCustomRGBCurve(TextureElement->GetRGBCurve())
174 Вызывает TextureData.SetCustomSRGB(TextureElement->GetSRGB())
```

<a id="sym-241983"></a>

## UE::DatasmithInterchange::FInterchangeDatasmithTextureDataConst::HasData

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithTextureData.h, строка 19 · prototype

```
bool UE::DatasmithInterchange::FInterchangeDatasmithTextureDataConst::HasData(const UInterchangeBaseNode * Node)
```

[Разбор связанной реализации](symbols-0242.md#sym-241965)

<a id="sym-241984"></a>

## UE::DatasmithInterchange::FInterchangeDatasmithTextureDataConst::FInterchangeDatasmithTextureDataConst

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithTextureData.h, строка 21 · prototype

```
UE::DatasmithInterchange::FInterchangeDatasmithTextureDataConst::FInterchangeDatasmithTextureDataConst(const UInterchangeBaseNode * InNode)
```

[Разбор связанной реализации](symbols-0242.md#sym-241963)

<a id="sym-241985"></a>

## UE::DatasmithInterchange::FInterchangeDatasmithTextureDataConst::GetCustomFile

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithTextureData.h, строка 23 · prototype

```
bool UE::DatasmithInterchange::FInterchangeDatasmithTextureDataConst::GetCustomFile(FString & AttributeValue) const
```

[Разбор связанной реализации](symbols-0242.md#sym-241966)

<a id="sym-241986"></a>

## UE::DatasmithInterchange::FInterchangeDatasmithTextureDataConst::GetCustomTextureMode

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithTextureData.h, строка 25 · prototype

```
bool UE::DatasmithInterchange::FInterchangeDatasmithTextureDataConst::GetCustomTextureMode(EDatasmithTextureMode & AttributeValue) const
```

[Разбор связанной реализации](symbols-0242.md#sym-241968)

<a id="sym-241987"></a>

## UE::DatasmithInterchange::FInterchangeDatasmithTextureDataConst::GetCustomTextureFilter

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithTextureData.h, строка 27 · prototype

```
bool UE::DatasmithInterchange::FInterchangeDatasmithTextureDataConst::GetCustomTextureFilter(EDatasmithTextureFilter & AttributeValue) const
```

[Разбор связанной реализации](symbols-0242.md#sym-241970)

<a id="sym-241988"></a>

## UE::DatasmithInterchange::FInterchangeDatasmithTextureDataConst::GetCustomTextureAddressX

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithTextureData.h, строка 29 · prototype

```
bool UE::DatasmithInterchange::FInterchangeDatasmithTextureDataConst::GetCustomTextureAddressX(EDatasmithTextureAddress & AttributeValue) const
```

[Разбор связанной реализации](symbols-0242.md#sym-241972)

<a id="sym-241989"></a>

## UE::DatasmithInterchange::FInterchangeDatasmithTextureDataConst::GetCustomTextureAddressY

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithTextureData.h, строка 31 · prototype

```
bool UE::DatasmithInterchange::FInterchangeDatasmithTextureDataConst::GetCustomTextureAddressY(EDatasmithTextureAddress & AttributeValue) const
```

[Разбор связанной реализации](symbols-0242.md#sym-241974)

<a id="sym-241990"></a>

## UE::DatasmithInterchange::FInterchangeDatasmithTextureDataConst::GetCustomAllowResize

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithTextureData.h, строка 33 · prototype

```
bool UE::DatasmithInterchange::FInterchangeDatasmithTextureDataConst::GetCustomAllowResize(bool & AttributeValue) const
```

[Разбор связанной реализации](symbols-0242.md#sym-241976)

<a id="sym-241991"></a>

## UE::DatasmithInterchange::FInterchangeDatasmithTextureDataConst::GetCustomRGBCurve

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithTextureData.h, строка 35 · prototype

```
bool UE::DatasmithInterchange::FInterchangeDatasmithTextureDataConst::GetCustomRGBCurve(float & AttributeValue) const
```

[Разбор связанной реализации](symbols-0242.md#sym-241978)

<a id="sym-241992"></a>

## UE::DatasmithInterchange::FInterchangeDatasmithTextureDataConst::GetCustomSRGB

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithTextureData.h, строка 37 · prototype

```
bool UE::DatasmithInterchange::FInterchangeDatasmithTextureDataConst::GetCustomSRGB(EDatasmithColorSpace & AttributeValue) const
```

[Разбор связанной реализации](symbols-0242.md#sym-241980)

<a id="sym-241993"></a>

## UE::DatasmithInterchange::FInterchangeDatasmithTextureData::FInterchangeDatasmithTextureData

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithTextureData.h, строка 55 · prototype

```
UE::DatasmithInterchange::FInterchangeDatasmithTextureData::FInterchangeDatasmithTextureData(UInterchangeBaseNode * InNode)
```

[Разбор связанной реализации](symbols-0242.md#sym-241964)

<a id="sym-241994"></a>

## UE::DatasmithInterchange::FInterchangeDatasmithTextureData::SetCustomFile

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithTextureData.h, строка 57 · prototype

```
bool UE::DatasmithInterchange::FInterchangeDatasmithTextureData::SetCustomFile(const FString & AttributeValue)
```

[Разбор связанной реализации](symbols-0242.md#sym-241967)

<a id="sym-241995"></a>

## UE::DatasmithInterchange::FInterchangeDatasmithTextureData::SetCustomTextureMode

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithTextureData.h, строка 59 · prototype

```
bool UE::DatasmithInterchange::FInterchangeDatasmithTextureData::SetCustomTextureMode(const EDatasmithTextureMode & AttributeValue)
```

[Разбор связанной реализации](symbols-0242.md#sym-241969)

<a id="sym-241996"></a>

## UE::DatasmithInterchange::FInterchangeDatasmithTextureData::SetCustomTextureFilter

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithTextureData.h, строка 61 · prototype

```
bool UE::DatasmithInterchange::FInterchangeDatasmithTextureData::SetCustomTextureFilter(const EDatasmithTextureFilter & AttributeValue)
```

[Разбор связанной реализации](symbols-0242.md#sym-241971)

<a id="sym-241997"></a>

## UE::DatasmithInterchange::FInterchangeDatasmithTextureData::SetCustomTextureAddressX

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithTextureData.h, строка 63 · prototype

```
bool UE::DatasmithInterchange::FInterchangeDatasmithTextureData::SetCustomTextureAddressX(const EDatasmithTextureAddress & AttributeValue)
```

[Разбор связанной реализации](symbols-0242.md#sym-241973)

<a id="sym-241998"></a>

## UE::DatasmithInterchange::FInterchangeDatasmithTextureData::SetCustomTextureAddressY

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithTextureData.h, строка 65 · prototype

```
bool UE::DatasmithInterchange::FInterchangeDatasmithTextureData::SetCustomTextureAddressY(const EDatasmithTextureAddress & AttributeValue)
```

[Разбор связанной реализации](symbols-0242.md#sym-241975)

<a id="sym-241999"></a>

## UE::DatasmithInterchange::FInterchangeDatasmithTextureData::SetCustomAllowResize

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithTextureData.h, строка 67 · prototype

```
bool UE::DatasmithInterchange::FInterchangeDatasmithTextureData::SetCustomAllowResize(const bool & AttributeValue)
```

[Разбор связанной реализации](symbols-0242.md#sym-241977)

<a id="sym-242000"></a>

## UE::DatasmithInterchange::FInterchangeDatasmithTextureData::SetCustomRGBCurve

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/Private/InterchangeDatasmithTextureData.h, строка 69 · prototype

```
bool UE::DatasmithInterchange::FInterchangeDatasmithTextureData::SetCustomRGBCurve(const float & AttributeValue)
```

[Разбор связанной реализации](symbols-0242.md#sym-241979)

