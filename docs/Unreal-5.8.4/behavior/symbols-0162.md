# Записи 161001–162000

[По модулям](README.md) · [Предыдущий том](symbols-0161.md) · [Следующий том](symbols-0163.md)

<a id="sym-161001"></a>

## FWorldTypeTraceFilter::GenerateWidget::__anon9390c6450102

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/WorldFilters.cpp, строка 61 · function

```
ECheckBoxState FWorldTypeTraceFilter::GenerateWidget::__anon9390c6450102()
```

Лямбда AST · строки 61–63

```
60 Захват лямбды — [this, TypePair]
62 Возвращает OnGetWorldTypeFilterState(TypePair.Value[0]) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-161002"></a>

## FWorldTypeTraceFilter::GenerateWidget::__anon9390c6450202

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/WorldFilters.cpp, строка 66 · function

```
FWorldTypeTraceFilter::GenerateWidget::__anon9390c6450202(ECheckBoxState State)
```

Лямбда AST · строки 66–74

```
65 Захват лямбды — [this, TypePair]
67 Объявляет — const bool bNewState = State == ECheckBoxState::Checked;
68 Перебор — for (const uint8& Type : TypePair.Value)
70   Вызывает OnSetWorldTypeFilterState(Type, bNewState)
73 Вызывает SaveSettings()
```

<a id="sym-161003"></a>

## FWorldTypeTraceFilter::SaveSettings

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/WorldFilters.cpp, строка 86 · function

```
void FWorldTypeTraceFilter::SaveSettings()
```

AST · строки 86–108

```
88 Объявляет — FString IniSectionName = TEXT("WorldTypeTraceFilter");
89 Объявляет — FString IniDisabledTypesKey = TEXT("DisabledWorldTypes");
91 Объявляет — FString Separator = TEXT("+");
92 Объявляет — FString DisabledWorldTypeString;
93 Перебор — for (const TPair<FText, TArray<uint8>>& WorldTypePair : WorldTypeFilterValues)
95   Перебор — for (uint8 WorldTypeValue : WorldTypePair.Value)
97     Объявляет — const bool bDisabled = !OnGetWorldTypeFilterState(WorldTypeValue);
98     Если (bDisabled)
100       Обновляет DisabledWorldTypeString операцией += с FString::FromInt(WorldTypeValue)
101       Обновляет DisabledWorldTypeString операцией += с Separator
105 Вызывает DisabledWorldTypeString.RemoveFromEnd(Separator)
107 Вызывает GConfig->SetString(*IniSectionName, *IniDisabledTypesKey, *DisabledWorldTypeString, FSourceFilteringEditorModule::SourceFiltersIni)
```

<a id="sym-161004"></a>

## FWorldTypeTraceFilter::LoadSettings

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/WorldFilters.cpp, строка 110 · function

```
void FWorldTypeTraceFilter::LoadSettings()
```

AST · строки 110–141

```
112 Объявляет — FString IniSectionName = TEXT("WorldTypeTraceFilter");
113 Объявляет — FString IniDisabledTypesKey = TEXT("DisabledWorldTypes");
115 Объявляет — FString DisabledTypesString;
116 Вызывает GConfig->GetString(*IniSectionName, *IniDisabledTypesKey, DisabledTypesString, FSourceFilteringEditorModule::SourceFiltersIni)
118 Объявляет — FString Separator = TEXT("+");
119 Объявляет — TArray<FString> DisabledWorldTypeStrings;
120 Вызывает DisabledTypesString.ParseIntoArray(DisabledWorldTypeStrings, *Separator)
122 Объявляет — TArray<uint8> DisabledWorldTypes;
123 Вызывает Algo::Transform(DisabledWorldTypeStrings, DisabledWorldTypes, [](FString Value) { return FCString::Atoi(*Value); })
128 Перебор — for (const TPair<FText, TArray<uint8>>& WorldTypePair : WorldTypeFilterValues)
130   Перебор — for (uint8 WorldTypeValue : WorldTypePair.Value)
132     Объявляет — const bool bState = OnGetWorldTypeFilterState(WorldTypeValue);
133     Объявляет — const bool bIniState = !DisabledWorldTypes.Contains(WorldTypeValue);
135     Если (bState != bIniState)
137       Вызывает OnSetWorldTypeFilterState(WorldTypeValue, bIniState)
```

<a id="sym-161005"></a>

## FWorldTypeTraceFilter::LoadSettings::__anon9390c6450302

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/WorldFilters.cpp, строка 124 · function

```
FWorldTypeTraceFilter::LoadSettings::__anon9390c6450302(FString Value)
```

Лямбда AST · строки 124–126

```
123 Захват лямбды — []
125 Возвращает FCString::Atoi(*Value)
```

<a id="sym-161006"></a>

## FWorldNetModeTraceFilter::FWorldNetModeTraceFilter

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/WorldFilters.cpp, строка 143 · function

```
FWorldNetModeTraceFilter::FWorldNetModeTraceFilter(const TFunction<void (uint8,bool)> & InOnSetWorldNetModeFilterState,const TFunction<bool (uint8)> & InOnGetWorldNetModeFilterState)
```

AST · строки 143–159

```
143 Инициализирует — : OnSetWorldNetModeFilterState(InOnSetWorldNetModeFilterState), OnGetWorldNetModeFilterState(InOnGetWorldNetModeFilterState)
145 Записывает в WorldNetModeFilterName значение LOCTEXT("ByNetModeWorldFilterName", "By Net Mode")
147 Вызывает WorldNetModeFilterValues.Add(TPair<FText, TArray<uint8>>(LOCTEXT("ClientNetModeWorldFilterName", "Client"), TArray<uint8>({ 3 /*NM_Client*/ })))
148 Вызывает WorldNetModeFilterValues.Add(TPair<FText, TArray<uint8>>(LOCTEXT("ServerNetModeWorldFilterName", "Server"), TArray<uint8>({ 1 /*NM_DedicatedServer*/, 2 /*NM_ListenServer*/ })))
149 Вызывает WorldNetModeFilterValues.Add(TPair<FText, TArray<uint8>>(LOCTEXT("StandaloneNetModeWorldFilterName", "Standalone"), TArray<uint8>({ 0 /*NM_Standalone*/ })))
151 Ветка препроцессора — #if WITH_ENGINE
152   Операция — static_assert((uint8)ENetMode::NM_Client == 3, "ENetMode and WorldNetModeFilterValues must be kept in sync");
153   Операция — static_assert((uint8)ENetMode::NM_DedicatedServer == 1, "ENetMode and WorldNetModeFilterValues must be kept in sync");
154   Операция — static_assert((uint8)ENetMode::NM_ListenServer == 2, "ENetMode and WorldNetModeFilterValues must be kept in sync");
155   Операция — static_assert((uint8)ENetMode::NM_Standalone == 0, "ENetMode and WorldNetModeFilterValues must be kept in sync");
158 Вызывает LoadSettings()
```

<a id="sym-161007"></a>

## FWorldNetModeTraceFilter::GetDisplayText

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/WorldFilters.cpp, строка 161 · function

```
FText FWorldNetModeTraceFilter::GetDisplayText()
```

Возвращает результат LOCTEXT с аргументами "WorldNetModeTraceFilterLabel", "Filter by World Net Mode". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 161–164

```
163 Возвращает LOCTEXT("WorldNetModeTraceFilterLabel", "Filter by World Net Mode")
```

<a id="sym-161008"></a>

## FWorldNetModeTraceFilter::GetToolTipText

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/WorldFilters.cpp, строка 166 · function

```
FText FWorldNetModeTraceFilter::GetToolTipText()
```

AST · строки 166–169

```
168 Возвращает LOCTEXT("WorldNetModeTraceFilterToolTip", "Marks World's on the analysis session as Traceable if it is running in (any) of the specified Net Mode(s)")
```

<a id="sym-161009"></a>

## FWorldNetModeTraceFilter::GenerateWidget

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/WorldFilters.cpp, строка 171 · function

```
TSharedRef<SWidget> FWorldNetModeTraceFilter::GenerateWidget()
```

AST · строки 171–207

```
173 Объявляет — TSharedPtr<SHorizontalBox> ToggleButtonBox = SNew(SHorizontalBox);
175 Перебор — for (const TPair<FText, TArray<uint8>>& TypePair : WorldNetModeFilterValues)
177   Операция — ToggleButtonBox->AddSlot() .AutoWidth() .Padding(0, 0, 2.f, 0.f) [ SNew(SCheckBox) .Style(FSourceFilterStyle::Get(), "WorldFilterToggleButton") .IsChecked_Lambda([this, TypePair]() -> ECheckBoxState { return OnGetWorldNetModeFilterState(TypePair.Value[0]) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .Padding(4.f) .OnCheckStateChanged_Lambda([this, TypePair](ECheckBoxState State) { const bool bNewState = State == ECheckBoxState::Checked; for (const uint8& Type : TypePair.Value) { OnSetWorldNetModeFilterState(Type, bNewState); } SaveSettings(); }) [ SNew(STextBlock) .TextStyle(FSourceFilterStyle::Get(), "SourceFilter.TextStyle") .Text(TypePair.Key) ] ]
206 Возвращает ToggleButtonBox.ToSharedRef()
```

<a id="sym-161010"></a>

## FWorldNetModeTraceFilter::GenerateWidget::__anon9390c6450402

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/WorldFilters.cpp, строка 184 · function

```
ECheckBoxState FWorldNetModeTraceFilter::GenerateWidget::__anon9390c6450402()
```

Лямбда AST · строки 184–186

```
183 Захват лямбды — [this, TypePair]
185 Возвращает OnGetWorldNetModeFilterState(TypePair.Value[0]) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-161011"></a>

## FWorldNetModeTraceFilter::GenerateWidget::__anon9390c6450502

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/WorldFilters.cpp, строка 189 · function

```
FWorldNetModeTraceFilter::GenerateWidget::__anon9390c6450502(ECheckBoxState State)
```

Лямбда AST · строки 189–197

```
188 Захват лямбды — [this, TypePair]
190 Объявляет — const bool bNewState = State == ECheckBoxState::Checked;
191 Перебор — for (const uint8& Type : TypePair.Value)
193   Вызывает OnSetWorldNetModeFilterState(Type, bNewState)
196 Вызывает SaveSettings()
```

<a id="sym-161012"></a>

## FWorldNetModeTraceFilter::SaveSettings

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/WorldFilters.cpp, строка 209 · function

```
void FWorldNetModeTraceFilter::SaveSettings()
```

AST · строки 209–231

```
211 Объявляет — FString IniSectionName = TEXT("WorldNetModeTraceFilter");
212 Объявляет — FString IniDisabledTypesKey = TEXT("DisabledNetModeTypes");
214 Объявляет — FString Separator = TEXT("+");
215 Объявляет — FString DisabledWorldNetModeString;
216 Перебор — for (const TPair<FText, TArray<uint8>>& WorldNetModePair : WorldNetModeFilterValues)
218   Перебор — for (uint8 WorldNetModeValue : WorldNetModePair.Value)
220     Объявляет — const bool bDisabled = !OnGetWorldNetModeFilterState(WorldNetModeValue);
221     Если (bDisabled)
223       Обновляет DisabledWorldNetModeString операцией += с FString::FromInt(WorldNetModeValue)
224       Обновляет DisabledWorldNetModeString операцией += с Separator
228 Вызывает DisabledWorldNetModeString.RemoveFromEnd(Separator)
230 Вызывает GConfig->SetString(*IniSectionName, *IniDisabledTypesKey, *DisabledWorldNetModeString, FSourceFilteringEditorModule::SourceFiltersIni)
```

<a id="sym-161013"></a>

## FWorldNetModeTraceFilter::LoadSettings

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/WorldFilters.cpp, строка 233 · function

```
void FWorldNetModeTraceFilter::LoadSettings()
```

AST · строки 233–264

```
235 Объявляет — FString IniSectionName = TEXT("WorldNetModeTraceFilter");
236 Объявляет — FString IniDisabledTypesKey = TEXT("DisabledNetModeTypes");
238 Объявляет — FString DisabledTypesString;
239 Вызывает GConfig->GetString(*IniSectionName, *IniDisabledTypesKey, DisabledTypesString, FSourceFilteringEditorModule::SourceFiltersIni)
241 Объявляет — FString Separator = TEXT("+");
242 Объявляет — TArray<FString> DisabledWorldNetModeStrings;
243 Вызывает DisabledTypesString.ParseIntoArray(DisabledWorldNetModeStrings, *Separator)
245 Объявляет — TArray<uint8> DisabledWorldNetModes;
246 Вызывает Algo::Transform(DisabledWorldNetModeStrings, DisabledWorldNetModes, [](FString Value) { return FCString::Atoi(*Value); })
251 Перебор — for (const TPair<FText, TArray<uint8>>& WorldNetModePair : WorldNetModeFilterValues)
253   Перебор — for (uint8 WorldNetModeValue : WorldNetModePair.Value)
255     Объявляет — const bool bState = OnGetWorldNetModeFilterState(WorldNetModeValue);
256     Объявляет — const bool bIniState = !DisabledWorldNetModes.Contains(WorldNetModeValue);
258     Если (bState != bIniState)
260       Вызывает OnSetWorldNetModeFilterState(WorldNetModeValue, bIniState)
```

<a id="sym-161014"></a>

## FWorldNetModeTraceFilter::LoadSettings::__anon9390c6450602

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/WorldFilters.cpp, строка 247 · function

```
FWorldNetModeTraceFilter::LoadSettings::__anon9390c6450602(FString Value)
```

Лямбда AST · строки 247–249

```
246 Захват лямбды — []
248 Возвращает FCString::Atoi(*Value)
```

<a id="sym-161015"></a>

## FWorldTypeTraceFilter::FWorldTypeTraceFilter

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/WorldFilters.h, строка 13 · prototype

```
FWorldTypeTraceFilter::FWorldTypeTraceFilter(const TFunction<void (uint8,bool)> & InOnSetWorldTypeFilterState,const TFunction<bool (uint8)> & InOnGetWorldTypeFilterState)
```

[Разбор связанной реализации](symbols-0161.md#sym-160997)

<a id="sym-161016"></a>

## FWorldTypeTraceFilter::GetDisplayText

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/WorldFilters.h, строка 16 · prototype

```
FText FWorldTypeTraceFilter::GetDisplayText()
```

[Разбор связанной реализации](symbols-0161.md#sym-160998)

Комментарий исходника

```
Begin IWorldTraceFilter Overrides
```

<a id="sym-161017"></a>

## FWorldTypeTraceFilter::GetToolTipText

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/WorldFilters.h, строка 17 · prototype

```
FText FWorldTypeTraceFilter::GetToolTipText()
```

[Разбор связанной реализации](symbols-0161.md#sym-160999)

<a id="sym-161018"></a>

## FWorldTypeTraceFilter::GenerateWidget

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/WorldFilters.h, строка 18 · prototype

```
TSharedRef<SWidget> FWorldTypeTraceFilter::GenerateWidget()
```

[Разбор связанной реализации](symbols-0161.md#sym-161000)

<a id="sym-161019"></a>

## FWorldTypeTraceFilter::SaveSettings

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/WorldFilters.h, строка 22 · prototype

```
void FWorldTypeTraceFilter::SaveSettings()
```

[Разбор связанной реализации](symbols-0162.md#sym-161003)

Комментарий исходника

```
Load / save any settings to config that should be persistent between editor sessions
```

<a id="sym-161020"></a>

## FWorldTypeTraceFilter::LoadSettings

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/WorldFilters.h, строка 23 · prototype

```
void FWorldTypeTraceFilter::LoadSettings()
```

[Разбор связанной реализации](symbols-0162.md#sym-161004)

<a id="sym-161021"></a>

## FWorldNetModeTraceFilter::FWorldNetModeTraceFilter

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/WorldFilters.h, строка 37 · prototype

```
FWorldNetModeTraceFilter::FWorldNetModeTraceFilter(const TFunction<void (uint8,bool)> & InOnSetWorldNetModeFilterState,const TFunction<bool (uint8)> & InOnGetWorldNetModeFilterState)
```

[Разбор связанной реализации](symbols-0162.md#sym-161006)

<a id="sym-161022"></a>

## FWorldNetModeTraceFilter::GetDisplayText

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/WorldFilters.h, строка 40 · prototype

```
FText FWorldNetModeTraceFilter::GetDisplayText()
```

[Разбор связанной реализации](symbols-0162.md#sym-161007)

Комментарий исходника

```
Begin IWorldTraceFilter Overrides
```

<a id="sym-161023"></a>

## FWorldNetModeTraceFilter::GetToolTipText

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/WorldFilters.h, строка 41 · prototype

```
FText FWorldNetModeTraceFilter::GetToolTipText()
```

[Разбор связанной реализации](symbols-0162.md#sym-161008)

<a id="sym-161024"></a>

## FWorldNetModeTraceFilter::GenerateWidget

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/WorldFilters.h, строка 42 · prototype

```
TSharedRef<SWidget> FWorldNetModeTraceFilter::GenerateWidget()
```

[Разбор связанной реализации](symbols-0162.md#sym-161009)

<a id="sym-161025"></a>

## FWorldNetModeTraceFilter::SaveSettings

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/WorldFilters.h, строка 46 · prototype

```
void FWorldNetModeTraceFilter::SaveSettings()
```

[Разбор связанной реализации](symbols-0162.md#sym-161012)

Комментарий исходника

```
Load / save any settings to config that should be persistent between editor sessions
```

<a id="sym-161026"></a>

## FWorldNetModeTraceFilter::LoadSettings

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/WorldFilters.h, строка 47 · prototype

```
void FWorldNetModeTraceFilter::LoadSettings()
```

[Разбор связанной реализации](symbols-0162.md#sym-161013)

<a id="sym-161027"></a>

## FWorldObject::FWorldObject

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/WorldObject.h, строка 11 · function

```
FWorldObject::FWorldObject(const FString & InName,uint8 InWorldType,bool bState,uint32 InHash)
```

AST · строки 11–11

```
11 Инициализирует — : Name(InName), WorldType(InWorldType), bCanOutputData(bState), Hash(InHash)
11 Пустое тело функции.
```

<a id="sym-161028"></a>

## FWorldObject::GetDisplayText

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/WorldObject.h, строка 13 · function

```
const FText FWorldObject::GetDisplayText() const
```

Возвращает результат FText::FromString с аргументами Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13–13

```
13 Возвращает FText::FromString(Name)
```

<a id="sym-161029"></a>

## FWorldObject::GetName

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/WorldObject.h, строка 14 · function

```
const FString & FWorldObject::GetName() const
```

Границы Ctags · строки 14–14

```
14 Возвращает Name
```

<a id="sym-161030"></a>

## FWorldObject::CanOutputData

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/WorldObject.h, строка 15 · function

```
bool FWorldObject::CanOutputData() const
```

AST · строки 15–15

```
15 Возвращает bCanOutputData
```

<a id="sym-161031"></a>

## FWorldObject::GetHash

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/WorldObject.h, строка 16 · function

```
const uint32 FWorldObject::GetHash() const
```

AST · строки 16–16

```
16 Возвращает Hash
```

<a id="sym-161032"></a>

## FFilteredActorIterator::operator *

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/ActorFiltering.h, строка 15 · function

```
const AActor * FFilteredActorIterator::operator *() const
```

Возвращает результат GetActorChecked без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–18

```
17 Возвращает GetActorChecked()
```

<a id="sym-161033"></a>

## FFilteredActorIterator::Index

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/ActorFiltering.h, строка 20 · function

```
uint32 FFilteredActorIterator::Index() const
```

AST · строки 20–23

```
22 Возвращает CurrentIndex
```

<a id="sym-161034"></a>

## FFilteredActorIterator::operator ->

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/ActorFiltering.h, строка 25 · function

```
const AActor * FFilteredActorIterator::operator ->() const
```

Возвращает результат GetActorChecked без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает GetActorChecked()
```

<a id="sym-161035"></a>

## FFilteredActorIterator::GetActorChecked

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/ActorFiltering.h, строка 30 · function

```
const AActor * FFilteredActorIterator::GetActorChecked() const
```

AST · строки 30–36

```
32 Объявляет — const AActor* Actor = CurrentActor.Get();
33 Вызывает check(Actor)
34 Вызывает checkf(!Actor->IsUnreachable(), TEXT("%s"), *CurrentActor->GetFullName())
35 Возвращает Actor
```

<a id="sym-161036"></a>

## FFilteredActorIterator::operator bool

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/ActorFiltering.h, строка 38 · function

```
FFilteredActorIterator::operator bool() const
```

Границы Ctags · строки 38–41

```
40 Возвращает CurrentActor != nullptr && CurrentIndex < EndIndex
```

<a id="sym-161037"></a>

## FFilteredActorIterator::operator ++

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/ActorFiltering.h, строка 43 · function

```
void FFilteredActorIterator::operator ++()
```

AST · строки 43–54

```
45 Записывает в CurrentActor значение nullptr
46 Цикл с условием — while (++CurrentIndex < EndIndex)
48   Записывает в CurrentActor значение Actors[CurrentIndex]
49   Если (const AActor* Actor = CurrentActor.Get(); IsValid(Actor))
51     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-161038"></a>

## FFilteredActorIterator::FFilteredActorIterator

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/ActorFiltering.h, строка 56 · function

```
FFilteredActorIterator::FFilteredActorIterator(const TArray<TWeakObjectPtr<const AActor>> & InActors,uint32 InStartIndex,uint32 InLength)
```

AST · строки 56–79

```
57 Инициализирует — : StartIndex(InStartIndex), CurrentIndex(InStartIndex), CurrentActor(nullptr), Actors(InActors)
59 Если (InLength == 0)
61   Записывает в EndIndex значение Actors.Num()
63 Иначе
65   Записывает в EndIndex значение FMath::Min(StartIndex + InLength, (uint32)Actors.Num())
68 Записывает в CurrentActor значение nullptr
69 Если (InActors.Num())
71   Вызывает check(InActors.IsValidIndex(StartIndex))
72   Вызывает check(InActors.IsValidIndex(EndIndex - 1))
73   Записывает в CurrentActor значение Actors[StartIndex]
74   Если (const AActor* Actor = CurrentActor.Get(); !IsValid(Actor))
76     Операция — ++(*this)
```

<a id="sym-161039"></a>

## FFilteredActorCollector::FFilteredActorCollector

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/ActorFiltering.h, строка 96 · function

```
FFilteredActorCollector::FFilteredActorCollector(UWorld * InWorld,const TArray<FActorClassFilter> & FilteredClasses)
```

AST · строки 96–105

```
97 Инициализирует — : CurrentWorld(InWorld)
99 Вызывает check(InWorld)
100 Вызывает check(IsInGameThread())
102 Вызывает UpdateFilterClasses(FilteredClasses)
104 Вызывает CollectActors()
```

<a id="sym-161040"></a>

## FFilteredActorCollector::UpdateFilterClasses

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/ActorFiltering.h, строка 108 · function

```
void FFilteredActorCollector::UpdateFilterClasses(const TArray<FActorClassFilter> & FilteredClasses)
```

AST · строки 108–137

```
110 Вызывает AllFilteredClasses.Reset()
112 Если (FilteredClasses.Num())
114   Перебор — for (const FActorClassFilter& FilteredClass : FilteredClasses)
116     Вызывает AllFilteredClasses.Add(FilteredClass.ActorClass.TryLoadClass<AActor>())
117     Если (FilteredClass.bIncludeDerivedClasses)
119       Объявляет — TArray<UClass*> DerivedClasses;
120       Вызывает GetDerivedClasses(FilteredClass.ActorClass.TryLoadClass<AActor>(), DerivedClasses, true)
122       Вызывает AllFilteredClasses.Append(DerivedClasses)
126 Иначе
129   Вызывает AllFilteredClasses.Add(AActor::StaticClass())
130   Ветка препроцессора — #if !WITH_EDITOR
131     Объявляет — TArray<UClass*> DerivedClasses;
132     Вызывает GetDerivedClasses(AActor::StaticClass(), DerivedClasses, true)
133     Вызывает AllFilteredClasses.Append(DerivedClasses)
```

<a id="sym-161041"></a>

## FFilteredActorCollector::CollectActors

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/ActorFiltering.h, строка 140 · function

```
void FFilteredActorCollector::CollectActors()
```

AST · строки 140–193

```
142 Вызывает ActorArray.Reset()
144 Ветка препроцессора — #if WITH_EDITOR
146   Если (AllFilteredClasses.Num() == 1 && AllFilteredClasses[0].Get() == AActor::StaticClass())
149     Объявляет — int32 TotalNumActors = 0;
150     Перебор — for (ULevel* Level : CurrentWorld->GetLevels())
152       Если (Level)
154         Обновляет TotalNumActors операцией += с Level->Actors.Num()
159     Вызывает ActorArray.Reserve(TotalNumActors)
162     Перебор — for (ULevel* Level : CurrentWorld->GetLevels())
164       Если (Level)
166         Вызывает ActorArray.Append(Level->Actors)
170     Завершает вызов без значения
175 Объявляет — EObjectFlags ExcludeFlags = RF_ClassDefaultObject;
176 Объявляет — EInternalObjectFlags InternalExcludeFlags = EInternalObjectFlags::Garbage;
178 Вызывает ForEachObjectOfClasses(GetAllFilteredClasses(), [this](UObject* Object) { // Ensure the actor, level and world are valid const AActor* Actor = static_cast<const AActor*>(Object); const ULevel* ActorLevel = Actor ? Actor->GetLevel() : nullptr; const UWorld* ActorWorld = ActorLevel ? ActorLevel->GetWorld() : nullptr; if (ActorWorld == CurrentWorld) { ActorArray.Add(Actor); } }, ExcludeFlags, InternalExcludeFlags)
192 Вызывает check(ActorArray.Num() <= GUObjectArray.GetObjectArrayNum())
```

<a id="sym-161042"></a>

## FFilteredActorCollector::CollectActors::__anon5f6ee6ce0102

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/ActorFiltering.h, строка 179 · function

```
FFilteredActorCollector::CollectActors::__anon5f6ee6ce0102(UObject* Object)
```

Лямбда AST · строки 179–189

```
178 Захват лямбды — [this]
181 Объявляет — const AActor* Actor = static_cast<const AActor*>(Object);
182 Объявляет — const ULevel* ActorLevel = Actor ? Actor->GetLevel() : nullptr;
183 Объявляет — const UWorld* ActorWorld = ActorLevel ? ActorLevel->GetWorld() : nullptr;
185 Если (ActorWorld == CurrentWorld)
187   Вызывает ActorArray.Add(Actor)
```

<a id="sym-161043"></a>

## FFilteredActorCollector::GetIterator

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/ActorFiltering.h, строка 196 · function

```
FFilteredActorIterator FFilteredActorCollector::GetIterator(uint32 StartIndex=0,uint32 Length=0)
```

Возвращает результат FFilteredActorIterator с аргументами ActorArray, StartIndex, Length. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 196–199

```
198 Возвращает FFilteredActorIterator(ActorArray, StartIndex, Length)
```

<a id="sym-161044"></a>

## FFilteredActorCollector::NumActors

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/ActorFiltering.h, строка 202 · function

```
int32 FFilteredActorCollector::NumActors() const
```

Возвращает результат ActorArray.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 202–205

```
204 Возвращает ActorArray.Num()
```

<a id="sym-161045"></a>

## FFilteredActorCollector::GetAllFilteredClasses

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/ActorFiltering.h, строка 207 · function

```
TArray<const UClass * > FFilteredActorCollector::GetAllFilteredClasses() const
```

AST · строки 207–219

```
209 Объявляет — TArray<const UClass*> RawFilteredClasses;
210 Вызывает RawFilteredClasses.Reserve(AllFilteredClasses.Num())
211 Перебор — for(const TWeakObjectPtr<const UClass>& FilteredClass : AllFilteredClasses)
213   Если (const UClass* RawFilteredClass = FilteredClass.Get())
215     Вызывает RawFilteredClasses.Add(RawFilteredClass)
218 Возвращает RawFilteredClasses
```

<a id="sym-161046"></a>

## UDataSourceFilterSet::SetFilterMode

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/DataSourceFilterSet.cpp, строка 9 · function

```
void UDataSourceFilterSet::SetFilterMode(EFilterSetMode InMode)
```

AST · строки 9–13

```
11 Вызывает TRACE_FILTER_OPERATION(this, ESourceActorFilterOperation::SetFilterMode, (uint64)InMode)
12 Записывает в Mode значение InMode
```

<a id="sym-161047"></a>

## UDataSourceFilterSet::DoesActorPassFilter_Internal

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/DataSourceFilterSet.cpp, строка 15 · function

```
bool UDataSourceFilterSet::DoesActorPassFilter_Internal(const AActor * InActor) const
```

AST · строки 15–76

```
17 Объявляет — bool bPassesFilter = [this]() { if (Filters.Num() == 0) { return true; } switch (Mode) { case EFilterSetMode::OR: return false; case EFilterSetMode::AND: return true; case EFilterSetMode::NOT: return true; default: return false; } }();
37 Перебор — for (const UDataSourceFilter* Filter : Filters)
39   Если (Filter->IsEnabled())
41     Объявляет — const bool bResult = Filter->DoesActorPassFilter(InActor);
44     Если (Mode == EFilterSetMode::OR)
46       Обновляет bPassesFilter операцией |= с bResult
47       Если (bPassesFilter)
49         Выходит из ближайшего цикла или switch — break;
53     Иначе
53       Если (Mode == EFilterSetMode::AND)
55         Обновляет bPassesFilter операцией &= с bResult
57         Если (!bPassesFilter)
59           Выходит из ближайшего цикла или switch — break;
63       Иначе
63         Если (Mode == EFilterSetMode::NOT)
65           Обновляет bPassesFilter операцией &= с !bResult
67           Если (!bPassesFilter)
69             Выходит из ближайшего цикла или switch — break;
75 Возвращает bPassesFilter
```

<a id="sym-161048"></a>

## UDataSourceFilterSet::DoesActorPassFilter_Internal::__anon3daf23a90102

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/DataSourceFilterSet.cpp, строка 18 · function

```
UDataSourceFilterSet::DoesActorPassFilter_Internal::__anon3daf23a90102()
```

Лямбда AST · строки 18–35

```
17 Захват лямбды — [this]
19 Если (Filters.Num() == 0)
21   Возвращает true
24 Выбор ветви — switch (Mode)
26   Ветка EFilterSetMode::OR
27     Возвращает false
28   Ветка EFilterSetMode::AND
29     Возвращает true
30   Ветка EFilterSetMode::NOT
31     Возвращает true
32   Ветка default
33     Возвращает false
```

<a id="sym-161049"></a>

## UDataSourceFilterSet::GetDisplayText_Internal

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/DataSourceFilterSet.cpp, строка 78 · function

```
void UDataSourceFilterSet::GetDisplayText_Internal(FText & OutDisplayText) const
```

AST · строки 78–129

```
80 Объявляет — TArray<FString> PerFilterTextStrings;
81 Перебор — for (const UDataSourceFilter* Filter : Filters)
83   Объявляет — FText FilterText;
84   Вызывает Execute_GetDisplayText(Filter, FilterText)
86   Вызывает PerFilterTextStrings.Add(FilterText.ToString())
89 Объявляет — const FString Prefix = [this]() { if (Mode == EFilterSetMode::NOT) { return TEXT("!"); } return TEXT(""); }();
99 Объявляет — const FString PostFix = [this]() { if (Mode == EFilterSetMode::OR) { return TEXT(" || "); } else if (Mode == EFilterSetMode::AND) { return TEXT(" && "); } else if (Mode == EFilterSetMode::NOT) { return TEXT(" || "); } return TEXT(" "); }();
117 Объявляет — FString ComposedString = TEXT("(");
118 Перебор — for (const FString& FilterString : PerFilterTextStrings)
120   Обновляет ComposedString операцией += с Prefix
121   Обновляет ComposedString операцией += с FilterString
122   Обновляет ComposedString операцией += с PostFix
125 Вызывает ComposedString.RemoveFromEnd(PostFix)
126 Обновляет ComposedString операцией += с TEXT(")")
128 Записывает в OutDisplayText значение FText::FromString(ComposedString)
```

<a id="sym-161050"></a>

## UDataSourceFilterSet::GetDisplayText_Internal::__anon3daf23a90202

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/DataSourceFilterSet.cpp, строка 90 · function

```
UDataSourceFilterSet::GetDisplayText_Internal::__anon3daf23a90202()
```

Лямбда AST · строки 90–97

```
89 Захват лямбды — [this]
91 Если (Mode == EFilterSetMode::NOT)
93   Возвращает TEXT("!")
96 Возвращает TEXT("")
```

<a id="sym-161051"></a>

## UDataSourceFilterSet::GetDisplayText_Internal::__anon3daf23a90302

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/DataSourceFilterSet.cpp, строка 100 · function

```
UDataSourceFilterSet::GetDisplayText_Internal::__anon3daf23a90302()
```

Лямбда AST · строки 100–115

```
99 Захват лямбды — [this]
101 Если (Mode == EFilterSetMode::OR)
103   Возвращает TEXT(" || ")
105 Иначе
105   Если (Mode == EFilterSetMode::AND)
107     Возвращает TEXT(" && ")
109   Иначе
109     Если (Mode == EFilterSetMode::NOT)
111       Возвращает TEXT(" || ")
114 Возвращает TEXT(" ")
```

<a id="sym-161052"></a>

## UDataSourceFilterSet::GetFilterSetMode

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/DataSourceFilterSet.cpp, строка 131 · function

```
EFilterSetMode UDataSourceFilterSet::GetFilterSetMode() const
```

AST · строки 131–134

```
133 Возвращает Mode
```

<a id="sym-161053"></a>

## UDataSourceFilterSet::SetEnabled

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/DataSourceFilterSet.cpp, строка 136 · function

```
void UDataSourceFilterSet::SetEnabled(bool bState)
```

AST · строки 136–144

```
138 Вызывает Super::SetEnabled(bState)
140 Перебор — for (UDataSourceFilter* ChildFilter : Filters)
142   Вызывает ChildFilter->SetEnabled(bState)
```

<a id="sym-161054"></a>

## FResultCache::Reset

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/ResultCache.cpp, строка 7 · function

```
void FResultCache::Reset()
```

AST · строки 7–21

```
9 Записывает в NumActors значение 0
11 Вызывает IntervalFilterResults.Empty()
12 Вызывает SpawnFilterResults.Empty()
14 Ветка препроцессора — #if USE_BITSET_STORAGE
15   Вызывает BitResults.Empty()
16   Ветка препроцессора — #else
17     Вызывает Results.Empty()
20 Вызывает IntervalFilterIndexAndHash.Empty()
```

<a id="sym-161055"></a>

## FResultCache::ResetFrameData

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/ResultCache.cpp, строка 23 · function

```
void FResultCache::ResetFrameData(uint32 InNumActors,uint32 InNumFilterEntries)
```

AST · строки 23–41

```
25 Записывает в NumActors значение InNumActors
27 Ветка препроцессора — #if USE_BITSET_STORAGE
30   Объявляет — const int32 Base = NumActors / 32;
31   Объявляет — const int32 Remainder = NumActors % 32;
32   Объявляет — const int32 Total = (Base + !(Remainder == 0)) * 32;
33   Записывает в NumActorBits значение Total
34   Вызывает BitResults.Init(false, NumActorBits * InNumFilterEntries)
35   Ветка препроцессора — #else
36     Вызывает Results.SetNumZeroed(NumActors * InNumFilterEntries, false)
39 Вызывает IntervalFilterIndexAndHash.Reset()
40 Вызывает ProcessSpawnFilterResults()
```

<a id="sym-161056"></a>

## FResultCache::AddTickedIntervalFilter

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/ResultCache.cpp, строка 43 · function

```
void FResultCache::AddTickedIntervalFilter(const FFilter & Filter)
```

Передаёт управление IntervalFilterIndexAndHash.Add с аргументами Filter.ResultOffset, Filter.FilterHash. Сам вызов записан как отдельная инструкция.

AST · строки 43–46

```
45 Вызывает IntervalFilterIndexAndHash.Add(Filter.ResultOffset, Filter.FilterHash)
```

<a id="sym-161057"></a>

## FResultCache::ProcessIntervalFilterResults

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/ResultCache.cpp, строка 48 · function

```
void FResultCache::ProcessIntervalFilterResults(const TArray<uint32> & ActorHashes)
```

AST · строки 48–87

```
50 Если (ActorHashes.Num())
53   Перебор — for (const TPair<uint32, uint32>& IntervalFilterPair : IntervalFilterIndexAndHash)
55     Объявляет — const uint32 FilterIndex = IntervalFilterPair.Key;
56     Объявляет — const uint32 FilterHash = IntervalFilterPair.Value;
58     Ветка препроцессора — #if USE_BITSET_STORAGE
59       Объявляет — const uint32 Offset = FilterIndex * NumActorBits;
60       Объявляет — TBitArray<FDefaultBitArrayAllocator>::FConstIterator It(BitResults, Offset);
61       Ветка препроцессора — #else
62         Объявляет — const uint32 Offset = FilterIndex * NumActors;
64     Цикл — for (uint32 ActorIndex = 0; ActorIndex < NumActors; ++ActorIndex)
66       Ветка препроцессора — #if USE_BITSET_STORAGE
67         Объявляет — const bool bResult = It.GetValue();
68         Ветка препроцессора — #else
69           Объявляет — const bool bResult = Results[Offset + ActorIndex];
72       Если (bResult)
74         Вызывает IntervalFilterResults.Add(HashCombine(FilterHash, ActorHashes[ActorIndex]))
76       Иначе
78         Вызывает IntervalFilterResults.Remove(HashCombine(FilterHash, ActorHashes[ActorIndex]))
81       Ветка препроцессора — #if USE_BITSET_STORAGE
82         Операция — ++It
```

<a id="sym-161058"></a>

## FResultCache::RetrieveFilterSetResult

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/ResultCache.cpp, строка 89 · function

```
bool FResultCache::RetrieveFilterSetResult(const FFilterSet & FilterSet,const FActorFilterInfo & ActorInfo) const
```

AST · строки 89–96

```
91 Ветка препроцессора — #if USE_BITSET_STORAGE
92   Возвращает BitResults[(FilterSet.ResultOffset * NumActorBits) + ActorInfo.ActorIndex]
93   Ветка препроцессора — #else
94     Возвращает Results[(FilterSet.ResultOffset * NumActors) + ActorInfo.ActorIndex]
```

<a id="sym-161059"></a>

## FResultCache::CacheFilterResult

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/ResultCache.cpp, строка 98 · function

```
void FResultCache::CacheFilterResult(const FFilter & Filter,const FActorFilterInfo & ActorInfo,bool bResult)
```

AST · строки 98–110

```
100 Вызывает ensure(!Filter.bOnSpawnOnly)
102 Если (bResult)
104   Ветка препроцессора — #if USE_BITSET_STORAGE
105     Записывает в BitResults[(Filter.ResultOffset * NumActorBits) + ActorInfo.ActorIndex] значение bResult
106     Ветка препроцессора — #else
107       Записывает в Results[(Filter.ResultOffset * NumActors) + ActorInfo.ActorIndex] значение !!bResult
```

<a id="sym-161060"></a>

## FResultCache::CacheSpawnFilterResult

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/ResultCache.cpp, строка 112 · function

```
void FResultCache::CacheSpawnFilterResult(uint32 FilterHash,const uint32 ActorHash,bool bResult)
```

AST · строки 112–116

```
114 Объявляет — TSet<uint32>& ResultSet = bResult ? NewSpawnFilterPassResults : NewSpawnFilterRejectResults;
115 Вызывает ResultSet.Add(HashCombine(FilterHash, ActorHash))
```

<a id="sym-161061"></a>

## FResultCache::RetrieveCachedResult

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/ResultCache.cpp, строка 118 · function

```
bool FResultCache::RetrieveCachedResult(const FFilter & Filter,const FActorFilterInfo & ActorInfo) const
```

AST · строки 118–139

```
120 Если (!Filter.bOnSpawnOnly && Filter.TickInterval == 1)
122   Ветка препроцессора — #if USE_BITSET_STORAGE
123     Возвращает BitResults[(Filter.ResultOffset * NumActorBits) + ActorInfo.ActorIndex]
124     Ветка препроцессора — #else
125       Возвращает Results[(Filter.ResultOffset * NumActors) + ActorInfo.ActorIndex]
128 Иначе
128   Если (Filter.bOnSpawnOnly)
130     Возвращает SpawnFilterResults.Contains(HashCombine(Filter.FilterHash, ActorInfo.ActorHash))
132   Иначе
132     Если (Filter.TickInterval > 1)
134       Возвращает IntervalFilterResults.Contains(HashCombine(Filter.FilterHash, ActorInfo.ActorHash))
137 Вызывает ensure(true)
138 Возвращает false
```

<a id="sym-161062"></a>

## FResultCache::ProcessSpawnFilterResults

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/ResultCache.cpp, строка 141 · function

```
void FResultCache::ProcessSpawnFilterResults()
```

AST · строки 141–154

```
143 Если (NewSpawnFilterRejectResults.Num() || NewSpawnFilterPassResults.Num())
145   Вызывает SpawnFilterResults.Append(NewSpawnFilterPassResults)
146   Перебор — for (const uint32& Hash : NewSpawnFilterRejectResults)
148     Вызывает SpawnFilterResults.Remove(Hash)
151   Вызывает NewSpawnFilterRejectResults.Empty()
152   Вызывает NewSpawnFilterPassResults.Empty()
```

<a id="sym-161063"></a>

## FResultCache::CacheFilterSetResult

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/ResultCache.cpp, строка 157 · function

```
void FResultCache::CacheFilterSetResult(const FFilterSet & FilterSet,const FActorFilterInfo & ActorInfo,bool bResult)
```

Границы Ctags · строки 157–168

```
160 Если (bResult)
162   Ветка препроцессора — #if USE_BITSET_STORAGE
163     Записывает в BitResults[(FilterSet.ResultOffset * NumActorBits) + ActorInfo.ActorIndex] значение bResult
164     Ветка препроцессора — #else
165       Записывает в Results[(FilterSet.ResultOffset * NumActors) + ActorInfo.ActorIndex] значение bResult
```

<a id="sym-161064"></a>

## FResultCache::CacheFilterSetResult

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/ResultCache.cpp, строка 171 · function

```
void FResultCache::CacheFilterSetResult(const FFilterSet & FilterSet,const FActorFilterInfo & ActorInfo,bool bResult)
```

Границы Ctags · строки 171–201

```
174 Если (FilterSet.bContainsGameThreadFilter)
176   Ветка препроцессора — #if USE_BITSET_STORAGE
178     Объявляет — FBitReference Bit = BitResults[(FilterSet.ResultOffset * NumActorBits) + ActorInfo.ActorIndex];
179     Объявляет — const bool bGameThreadResult = Bit;
182     Объявляет — const bool bActualResult = FilterSet.Mode == EFilterSetMode::AND ? bGameThreadResult && bResult : bGameThreadResult || bResult;
183     Если (bGameThreadResult != bActualResult)
185       Записывает в Bit значение bActualResult
187     Ветка препроцессора — #else
188       Объявляет — const bool bGameThreadResult = Results[(FilterSet.ResultOffset * NumActors) + ActorInfo.ActorIndex];
189       Объявляет — const bool bActualResult = FilterSet.Mode == EFilterSetMode::AND ? bGameThreadResult && bResult : bGameThreadResult || bResult;
190       Если (bGameThreadResult != bActualResult)
192         Записывает в Results[(FilterSet.ResultOffset * NumActors) + ActorInfo.ActorIndex] значение bActualResult
196 Иначе
199   Вызывает CacheFilterSetResult<EFilterType::GameThreadFilters>(FilterSet, ActorInfo, bResult)
```

<a id="sym-161065"></a>

## FResultCache::Reset

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/ResultCache.h, строка 41 · prototype

```
void FResultCache::Reset()
```

[Разбор связанной реализации](symbols-0162.md#sym-161054)

Комментарий исходника

```
Resets all internal data
```

<a id="sym-161066"></a>

## FResultCache::ResetFrameData

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/ResultCache.h, строка 44 · prototype

```
void FResultCache::ResetFrameData(uint32 InNumActors,uint32 InNumFilterEntries)
```

[Разбор связанной реализации](symbols-0162.md#sym-161055)

Комментарий исходника

```
Resets any frame-transient data
```

<a id="sym-161067"></a>

## FResultCache::AddTickedIntervalFilter

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/ResultCache.h, строка 47 · prototype

```
void FResultCache::AddTickedIntervalFilter(const FFilter & Filter)
```

[Разбор связанной реализации](symbols-0162.md#sym-161056)

Комментарий исходника

```
Add an entry for interval-ticked filter
```

<a id="sym-161068"></a>

## FResultCache::ProcessIntervalFilterResults

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/ResultCache.h, строка 50 · prototype

```
void FResultCache::ProcessIntervalFilterResults(const TArray<uint32> & ActorHashes)
```

[Разбор связанной реализации](symbols-0162.md#sym-161057)

Комментарий исходника

```
Processes all interval-ticked filter results from this frame
```

<a id="sym-161069"></a>

## FResultCache::CacheFilterSetResult

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/ResultCache.h, строка 54 · prototype

```
void FResultCache::CacheFilterSetResult(const FFilterSet & FilterSet,const FActorFilterInfo & ActorInfo,bool bResult)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0162.md#sym-161063) · [вариант 2](symbols-0162.md#sym-161064)

Комментарий исходника

```
Caches the result of evaluating a filterset for the provided actor
```

<a id="sym-161070"></a>

## FResultCache::RetrieveFilterSetResult

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/ResultCache.h, строка 57 · prototype

```
bool FResultCache::RetrieveFilterSetResult(const FFilterSet & FilterSet,const FActorFilterInfo & ActorInfo) const
```

[Разбор связанной реализации](symbols-0162.md#sym-161058)

Комментарий исходника

```
Retrieves the, previously cached, result for a filter-set / actor combination
```

<a id="sym-161071"></a>

## FResultCache::CacheFilterResult

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/ResultCache.h, строка 60 · prototype

```
void FResultCache::CacheFilterResult(const FFilter & Filter,const FActorFilterInfo & ActorInfo,bool bResult)
```

[Разбор связанной реализации](symbols-0162.md#sym-161059)

Комментарий исходника

```
Caches the result of evaluating a filter for the provided actor
```

<a id="sym-161072"></a>

## FResultCache::CacheSpawnFilterResult

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/ResultCache.h, строка 63 · prototype

```
void FResultCache::CacheSpawnFilterResult(uint32 FilterHash,const uint32 ActorHash,bool bResult)
```

[Разбор связанной реализации](symbols-0162.md#sym-161060)

Комментарий исходника

```
Caches the result of evaluating a spawn-only filter for the provided actor
```

<a id="sym-161073"></a>

## FResultCache::RetrieveCachedResult

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/ResultCache.h, строка 66 · prototype

```
bool FResultCache::RetrieveCachedResult(const FFilter & Filter,const FActorFilterInfo & ActorInfo) const
```

[Разбор связанной реализации](symbols-0162.md#sym-161061)

Комментарий исходника

```
Retrieves the, previously cached, result for a filter / actor combination
```

<a id="sym-161074"></a>

## FResultCache::ProcessSpawnFilterResults

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/ResultCache.h, строка 69 · prototype

```
void FResultCache::ProcessSpawnFilterResults()
```

[Разбор связанной реализации](symbols-0162.md#sym-161062)

Комментарий исходника

```
Appends this frames spawn filter results to SpawnFilterResults
```

<a id="sym-161075"></a>

## USourceFilterCollection::CreateNewFilter

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterCollection.cpp, строка 13 · function

```
T * USourceFilterCollection::CreateNewFilter(UClass * Class)
```

AST · строки 13–17

```
15 Объявляет — T* NewFilter = NewObject<T>(this, Class, NAME_None, RF_Transactional);
16 Возвращает NewFilter
```

<a id="sym-161076"></a>

## USourceFilterCollection::OnObjectsReplaced

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterCollection.cpp, строка 19 · function

```
void USourceFilterCollection::OnObjectsReplaced(const TMap<UObject *,UObject * > & OldToNewInstanceMap)
```

AST · строки 19–59

```
21 Цикл — for (int32 FilterIndex = 0; FilterIndex < Filters.Num(); ++FilterIndex)
23   Объявляет — UDataSourceFilter* Filter = Filters[FilterIndex];
24   Если (UObject* const * NewObjectPtr = OldToNewInstanceMap.Find(Filter))
26     Вызывает Filters.Insert(Cast<UDataSourceFilter>(*NewObjectPtr), FilterIndex)
27     Вызывает Filters.Remove(Filter)
31 Объявляет — TArray<TObjectPtr<UDataSourceFilter>> KeyFilters;
32 Вызывает ChildToParent.GenerateKeyArray(KeyFilters)
34 Перебор — for (UDataSourceFilter* Filter : KeyFilters)
36   Если (UObject* const * NewObjectPtr = OldToNewInstanceMap.Find(Filter))
38     Объявляет — TObjectPtr<UDataSourceFilterSet> ParentFilterSet = nullptr;
39     Вызывает ChildToParent.RemoveAndCopyValue(Filter, ParentFilterSet)
41     Вызывает ChildToParent.Add(Cast<UDataSourceFilter>(*NewObjectPtr), ParentFilterSet)
45 Объявляет — TArray<FObjectKey> Keys;
46 Вызывает FilterClassMap.GenerateKeyArray(Keys)
48 Перебор — for (const FObjectKey& ObjectKey : Keys)
50   Если (UObject* const* NewObjectPtr = OldToNewInstanceMap.Find(ObjectKey.ResolveObjectPtr()))
52     Объявляет — FString ClassName;
53     Вызывает FilterClassMap.RemoveAndCopyValue(ObjectKey, ClassName)
54     Вызывает FilterClassMap.Add(*NewObjectPtr, ClassName)
58 Вызывает SourceFiltersUpdatedDelegate.Broadcast()
```

<a id="sym-161077"></a>

## USourceFilterCollection::GetParentForFilter

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterCollection.cpp, строка 61 · function

```
UDataSourceFilterSet * USourceFilterCollection::GetParentForFilter(UDataSourceFilter * Filter)
```

Возвращает результат ChildToParent.FindChecked с аргументами Filter. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–64

```
63 Возвращает ChildToParent.FindChecked(Filter)
```

<a id="sym-161078"></a>

## USourceFilterCollection::AddClassFilter

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterCollection.cpp, строка 66 · function

```
void USourceFilterCollection::AddClassFilter(TSubclassOf<AActor> InClass)
```

AST · строки 66–70

```
68 Вызывает ClassFilters.AddUnique({ FSoftClassPath(InClass), false })
69 Вызывает SourceFiltersUpdatedDelegate.Broadcast()
```

<a id="sym-161079"></a>

## USourceFilterCollection::RemoveClassFilter

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterCollection.cpp, строка 72 · function

```
void USourceFilterCollection::RemoveClassFilter(TSubclassOf<AActor> InClass)
```

AST · строки 72–79

```
74 Вызывает ClassFilters.RemoveAll([InClass](FActorClassFilter FilteredClass) { return FilteredClass.ActorClass == FSoftClassPath(InClass); })
78 Вызывает SourceFiltersUpdatedDelegate.Broadcast()
```

<a id="sym-161080"></a>

## USourceFilterCollection::RemoveClassFilter::__anon5214120f0102

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterCollection.cpp, строка 75 · function

```
USourceFilterCollection::RemoveClassFilter::__anon5214120f0102(FActorClassFilter FilteredClass)
```

Лямбда AST · строки 75–77

```
74 Захват лямбды — [InClass]
76 Возвращает FilteredClass.ActorClass == FSoftClassPath(InClass)
```

<a id="sym-161081"></a>

## USourceFilterCollection::UpdateClassFilter

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterCollection.cpp, строка 81 · function

```
void USourceFilterCollection::UpdateClassFilter(TSubclassOf<AActor> InClass,bool bIncludeDerivedClasses)
```

AST · строки 81–94

```
83 Объявляет — FActorClassFilter* Class = ClassFilters.FindByPredicate([InClass](FActorClassFilter FilteredClass) { return FilteredClass.ActorClass == FSoftClassPath(InClass); });
88 Вызывает checkf(Class, TEXT("Invalid class provided"))
89 Если (Class)
91   Записывает в Class->bIncludeDerivedClasses значение bIncludeDerivedClasses
92   Вызывает SourceFiltersUpdatedDelegate.Broadcast()
```

<a id="sym-161082"></a>

## USourceFilterCollection::UpdateClassFilter::__anon5214120f0202

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterCollection.cpp, строка 84 · function

```
USourceFilterCollection::UpdateClassFilter::__anon5214120f0202(FActorClassFilter FilteredClass)
```

Лямбда AST · строки 84–86

```
83 Захват лямбды — [InClass]
85 Возвращает FilteredClass.ActorClass == FSoftClassPath(InClass)
```

<a id="sym-161083"></a>

## USourceFilterCollection::AddFilter

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterCollection.cpp, строка 96 · function

```
void USourceFilterCollection::AddFilter(UDataSourceFilter * NewFilter)
```

AST · строки 96–104

```
98 Вызывает Filters.Add(NewFilter)
99 Вызывает ChildToParent.Add(NewFilter, nullptr)
100 Вызывает AddClassName(NewFilter)
102 Вызывает TRACE_FILTER_INSTANCE(NewFilter)
103 Вызывает SourceFiltersUpdatedDelegate.Broadcast()
```

<a id="sym-161084"></a>

## USourceFilterCollection::AddFilterOfClass

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterCollection.cpp, строка 106 · function

```
UDataSourceFilter * USourceFilterCollection::AddFilterOfClass(const TSubclassOf<UDataSourceFilter> & FilterClass)
```

AST · строки 106–115

```
108 Вызывает checkf(FilterClass.Get(), TEXT("Cannot create filter using a null class"))
110 Объявляет — UDataSourceFilter* NewFilter = CreateNewFilter<UDataSourceFilter>(FilterClass.Get());
111 Вызывает AddFilter(NewFilter)
112 Вызывает AddClassName(NewFilter)
114 Возвращает NewFilter
```

<a id="sym-161085"></a>

## USourceFilterCollection::AddFilterOfClassToSet

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterCollection.cpp, строка 117 · function

```
UDataSourceFilter * USourceFilterCollection::AddFilterOfClassToSet(const TSubclassOf<UDataSourceFilter> & FilterClass,UDataSourceFilterSet * FilterSet)
```

AST · строки 117–129

```
119 Вызывает checkf(FilterClass.Get() && FilterSet, TEXT("Cannot add filter using a null class, or null target set"))
120 Если (FilterSet)
122   Объявляет — UDataSourceFilter* NewFilter = CreateNewFilter<UDataSourceFilter>(FilterClass.Get());
123   Вызывает AddFilterToSet(NewFilter, FilterSet)
125   Возвращает NewFilter
128 Возвращает nullptr
```

<a id="sym-161086"></a>

## USourceFilterCollection::ConvertFilterToSet

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterCollection.cpp, строка 131 · function

```
UDataSourceFilterSet * USourceFilterCollection::ConvertFilterToSet(UDataSourceFilter * ReplacedFilter,EFilterSetMode Mode)
```

AST · строки 131–145

```
133 Вызывает ensure(ReplacedFilter)
135 Объявляет — UDataSourceFilterSet* NewFilterSet = CreateNewFilter<UDataSourceFilterSet>();
136 Вызывает TRACE_FILTER_SET(NewFilterSet)
137 Вызывает AddClassName(NewFilterSet)
139 Вызывает NewFilterSet->SetFilterMode(Mode)
141 Вызывает ReplaceFilter(ReplacedFilter, NewFilterSet)
142 Вызывает AddFilterToSet(ReplacedFilter, NewFilterSet)
144 Возвращает NewFilterSet
```

<a id="sym-161087"></a>

## USourceFilterCollection::MakeFilterSet

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterCollection.cpp, строка 147 · function

```
UDataSourceFilterSet * USourceFilterCollection::MakeFilterSet(UDataSourceFilter * FilterOne,UDataSourceFilter * FilterTwo,EFilterSetMode Mode)
```

AST · строки 147–163

```
149 Вызывает ensure(FilterOne && FilterTwo)
151 Объявляет — UDataSourceFilterSet* NewFilterSet = CreateNewFilter<UDataSourceFilterSet>();
152 Вызывает TRACE_FILTER_SET(NewFilterSet)
153 Вызывает AddClassName(NewFilterSet)
155 Вызывает NewFilterSet->SetFilterMode(Mode)
157 Вызывает ReplaceFilter(FilterOne, NewFilterSet)
159 Вызывает AddFilterToSet(FilterOne, NewFilterSet)
160 Вызывает MoveFilter(FilterTwo, NewFilterSet)
162 Возвращает NewFilterSet
```

<a id="sym-161088"></a>

## USourceFilterCollection::SetFilterSetMode

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterCollection.cpp, строка 165 · function

```
void USourceFilterCollection::SetFilterSetMode(UDataSourceFilterSet * FilterSet,EFilterSetMode Mode)
```

AST · строки 165–177

```
167 Если (FilterSet)
169   Если (FilterSet->GetFilterSetMode() != Mode)
171     Вызывает FilterSet->Modify()
172     Вызывает FilterSet->SetFilterMode(Mode)
174     Вызывает SourceFiltersUpdatedDelegate.Broadcast()
```

<a id="sym-161089"></a>

## USourceFilterCollection::MakeEmptyFilterSet

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterCollection.cpp, строка 179 · function

```
UDataSourceFilterSet * USourceFilterCollection::MakeEmptyFilterSet(EFilterSetMode Mode)
```

AST · строки 179–193

```
181 Объявляет — UDataSourceFilterSet* NewFilterSet = CreateNewFilter<UDataSourceFilterSet>();
182 Вызывает TRACE_FILTER_SET(NewFilterSet)
183 Вызывает AddClassName(NewFilterSet)
185 Вызывает NewFilterSet->SetFilterMode(Mode)
187 Вызывает Filters.Add(NewFilterSet)
188 Записывает в ChildToParent.FindOrAdd(NewFilterSet) значение nullptr
190 Вызывает SourceFiltersUpdatedDelegate.Broadcast()
192 Возвращает NewFilterSet
```

<a id="sym-161090"></a>

## USourceFilterCollection::AddFiltersFromPreset

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterCollection.cpp, строка 195 · function

```
void USourceFilterCollection::AddFiltersFromPreset(const TArray<FString> & ClassNames,const TMap<int32,int32> & ChildToParentIndices)
```

AST · строки 195–268

```
197 Вызывает AsyncTask(ENamedThreads::GameThread, [this, ClassNames, ChildToParentIndices]() { const UEnum* EnumPtr = FindObject<UEnum>(nullptr, TEXT("/Script/SourceFilteringCore.EFilterSetMode"), EFindObjectFlags::ExactClass); TArray<UDataSourceFilter*> CreatedFilters; TArray<bool> MovedFlags; CreatedFilters.SetNumZeroed(ClassNames.Num()); MovedFlags.SetNumZeroed(ClassNames.Num()); for (const TPair<int32, int32>& ChildToParentPair : ChildToParentIndices) { const int32 FilterIndex = ChildToParentPair.Key; const int64 Value = EnumPtr->GetValueByNameString(ClassNames[FilterIndex]); if (Value != INDEX_NONE) { // This is a set, so create one CreatedFilters[FilterIndex] = MakeEmptyFilterSet((EFilterSetMode)Value); } else { #if SOURCE_FILTER_TRACE_ENABLED // This is a filter, so create it according to the class name if (UClass* Class = FSourceFilterTrace::RetrieveClassByName(ClassNames[FilterIndex])) { if (UDataSourceFilter* Filter = CreateNewFilter<UDataSourceFilter>(Class)) { CreatedFilters[FilterIndex] = Filter; AddFilter(Filter); } } #endif // SOURCE_FILTER_TRACE_ENABLED } // In case we were unable to retrieve a Filter instance its class replace it with an empty 'stub' filter instance, indicating to the user that it, and its class, is missing if (CreatedFilters[FilterIndex] == nullptr) { if (UEmptySourceFilter* Filter = CreateNewFilter<UEmptySourceFilter>()) { TRACE_FILTER_CLASS(UEmptySourceFilter::StaticClass()); CreatedFilters[FilterIndex] = Filter; Filter->MissingClassName = ClassNames[FilterIndex]; AddFilter(Filter); } } if (CreatedFilters[FilterIndex] != nullptr && ChildToParentPair.Value == INDEX_NONE) { MovedFlags[FilterIndex] = true; } } // Regenerate the parent child relationship from the preset bool bAnyMoved = true; while (bAnyMoved) { bAnyMoved = false; for (const TPair<int32, int32>& ChildToParentPair : ChildToParentIndices) { if (ChildToParentPair.Value != INDEX_NONE && !MovedFlags[ChildToParentPair.Key] && MovedFlags[ChildToParentPair.Value]) { MoveFilter(CreatedFilters[ChildToParentPair.Key], CastChecked<UDataSourceFilterSet>(CreatedFilters[ChildToParentPair.Value])); MovedFlags[ChildToParentPair.Key] = true; bAnyMoved = true; } } } })
```

<a id="sym-161091"></a>

## USourceFilterCollection::AddFiltersFromPreset::__anon5214120f0302

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterCollection.cpp, строка 199 · function

```
USourceFilterCollection::AddFiltersFromPreset::__anon5214120f0302()
```

Лямбда AST · строки 199–267

```
198 Захват лямбды — [this, ClassNames, ChildToParentIndices]
200 Объявляет — const UEnum* EnumPtr = FindObject<UEnum>(nullptr, TEXT("/Script/SourceFilteringCore.EFilterSetMode"), EFindObjectFlags::ExactClass);
202 Объявляет — TArray<UDataSourceFilter*> CreatedFilters;
203 Объявляет — TArray<bool> MovedFlags;
205 Вызывает CreatedFilters.SetNumZeroed(ClassNames.Num())
206 Вызывает MovedFlags.SetNumZeroed(ClassNames.Num())
208 Перебор — for (const TPair<int32, int32>& ChildToParentPair : ChildToParentIndices)
210   Объявляет — const int32 FilterIndex = ChildToParentPair.Key;
211   Объявляет — const int64 Value = EnumPtr->GetValueByNameString(ClassNames[FilterIndex]);
212   Если (Value != INDEX_NONE)
215     Записывает в CreatedFilters[FilterIndex] значение MakeEmptyFilterSet((EFilterSetMode)Value)
217   Иначе
219     Ветка препроцессора — #if SOURCE_FILTER_TRACE_ENABLED
221       Если (UClass* Class = FSourceFilterTrace::RetrieveClassByName(ClassNames[FilterIndex]))
223         Если (UDataSourceFilter* Filter = CreateNewFilter<UDataSourceFilter>(Class))
225           Записывает в CreatedFilters[FilterIndex] значение Filter
226           Вызывает AddFilter(Filter)
233   Если (CreatedFilters[FilterIndex] == nullptr)
235     Если (UEmptySourceFilter* Filter = CreateNewFilter<UEmptySourceFilter>())
237       Вызывает TRACE_FILTER_CLASS(UEmptySourceFilter::StaticClass())
238       Записывает в CreatedFilters[FilterIndex] значение Filter
240       Записывает в Filter->MissingClassName значение ClassNames[FilterIndex]
241       Вызывает AddFilter(Filter)
246   Если (CreatedFilters[FilterIndex] != nullptr && ChildToParentPair.Value == INDEX_NONE)
248     Записывает в MovedFlags[FilterIndex] значение true
253 Объявляет — bool bAnyMoved = true;
254 Цикл с условием — while (bAnyMoved)
256   Записывает в bAnyMoved значение false
257   Перебор — for (const TPair<int32, int32>& ChildToParentPair : ChildToParentIndices)
259     Если (ChildToParentPair.Value != INDEX_NONE && !MovedFlags[ChildToParentPair.Key] && MovedFlags[ChildToParentPair.Value])
261       Вызывает MoveFilter(CreatedFilters[ChildToParentPair.Key], CastChecked<UDataSourceFilterSet>(CreatedFilters[ChildToParentPair.Value]))
262       Записывает в MovedFlags[ChildToParentPair.Key] значение true
263       Записывает в bAnyMoved значение true
```

<a id="sym-161092"></a>

## USourceFilterCollection::RemoveFilter

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterCollection.cpp, строка 270 · function

```
void USourceFilterCollection::RemoveFilter(UDataSourceFilter * ToRemoveFilter)
```

AST · строки 270–302

```
272 Объявляет — TObjectPtr<UDataSourceFilterSet> OuterFilterSet = nullptr;
273 Вызывает ChildToParent.RemoveAndCopyValue(ToRemoveFilter, OuterFilterSet)
276 Если (UDataSourceFilterSet* FilterSet = Cast<UDataSourceFilterSet>(ToRemoveFilter))
278   Вызывает FilterSet->Modify()
281   Перебор — for (UDataSourceFilter* Filter : FilterSet->Filters)
283     Вызывает RemoveFilterRecursive(Filter)
286   Вызывает FilterSet->Filters.Empty()
289 Вызывает TRACE_FILTER_OPERATION(ToRemoveFilter, ESourceActorFilterOperation::RemoveFilter, TRACE_FILTER_IDENTIFIER(Cast<UDataSourceFilterSet>(ToRemoveFilter)))
291 Если (OuterFilterSet)
293   Вызывает OuterFilterSet->Modify()
294   Вызывает RemoveFilterFromSet(ToRemoveFilter, OuterFilterSet)
296 Иначе
298   Вызывает Filters.RemoveSingle(ToRemoveFilter)
301 Вызывает SourceFiltersUpdatedDelegate.Broadcast()
```

<a id="sym-161093"></a>

## USourceFilterCollection::RemoveFilterFromSet

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterCollection.cpp, строка 304 · function

```
void USourceFilterCollection::RemoveFilterFromSet(UDataSourceFilter * ToRemoveFilter,UDataSourceFilterSet * FilterSet)
```

AST · строки 304–313

```
306 Вызывает FilterSet->Filters.RemoveSingle(ToRemoveFilter)
309 Если (FilterSet->Filters.Num() == 0)
311   Вызывает RemoveFilter(FilterSet)
```

<a id="sym-161094"></a>

## USourceFilterCollection::RemoveFilterRecursive

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterCollection.cpp, строка 315 · function

```
void USourceFilterCollection::RemoveFilterRecursive(UDataSourceFilter * ToRemoveFilter)
```

AST · строки 315–328

```
317 Вызывает ChildToParent.Remove(ToRemoveFilter)
319 Если (UDataSourceFilterSet* FilterSet = Cast<UDataSourceFilterSet>(ToRemoveFilter))
321   Перебор — for (UDataSourceFilter* Filter : FilterSet->Filters)
323     Вызывает RemoveFilterRecursive(Filter)
327 Вызывает TRACE_FILTER_OPERATION(ToRemoveFilter, ESourceActorFilterOperation::RemoveFilter, TRACE_FILTER_IDENTIFIER(Cast<UDataSourceFilterSet>(ToRemoveFilter)))
```

<a id="sym-161095"></a>

## USourceFilterCollection::AddFilterToSet

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterCollection.cpp, строка 330 · function

```
void USourceFilterCollection::AddFilterToSet(UDataSourceFilter * Filter,UDataSourceFilterSet * FilterSet)
```

AST · строки 330–344

```
332 Если (FilterSet)
334   Вызывает FilterSet->Modify()
336   Вызывает FilterSet->Filters.Add(Filter)
337   Вызывает ChildToParent.Add(Filter, FilterSet)
338   Вызывает AddClassName(Filter)
340   Вызывает TRACE_FILTER_INSTANCE(Filter)
341   Вызывает TRACE_FILTER_OPERATION(Filter, ESourceActorFilterOperation::MoveFilter, TRACE_FILTER_IDENTIFIER(FilterSet))
342   Вызывает SourceFiltersUpdatedDelegate.Broadcast()
```

<a id="sym-161096"></a>

## USourceFilterCollection::ReplaceFilter

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterCollection.cpp, строка 346 · function

```
void USourceFilterCollection::ReplaceFilter(UDataSourceFilter * Destination,UDataSourceFilter * Source)
```

AST · строки 346–369

```
348 Вызывает TRACE_FILTER_OPERATION(Source, ESourceActorFilterOperation::ReplaceFilter, TRACE_FILTER_IDENTIFIER(Destination))
350 Объявляет — TObjectPtr<UDataSourceFilterSet> OuterFilterSet = nullptr;
351 Вызывает ChildToParent.RemoveAndCopyValue(Destination, OuterFilterSet)
353 Если (OuterFilterSet)
355   Вызывает OuterFilterSet->Modify()
357   Объявляет — const int32 FilterEntryIndex = OuterFilterSet->Filters.IndexOfByKey(Destination);
358   Записывает в OuterFilterSet->Filters[FilterEntryIndex] значение Source
360 Иначе
362   Объявляет — const int32 FilterEntryIndex = Filters.IndexOfByKey(Destination);
363   Записывает в Filters[FilterEntryIndex] значение Source
366 Записывает в ChildToParent.FindOrAdd(Source) значение OuterFilterSet
368 Вызывает SourceFiltersUpdatedDelegate.Broadcast()
```

<a id="sym-161097"></a>

## USourceFilterCollection::MoveFilter

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterCollection.cpp, строка 371 · function

```
void USourceFilterCollection::MoveFilter(UDataSourceFilter * Filter,UDataSourceFilterSet * Destination)
```

AST · строки 371–400

```
373 Вызывает TRACE_FILTER_OPERATION(Filter, ESourceActorFilterOperation::MoveFilter, Destination ? TRACE_FILTER_IDENTIFIER(Destination) : 0)
375 Объявляет — TObjectPtr<UDataSourceFilterSet>& FilterParent = ChildToParent.FindChecked(Filter);
377 Если (FilterParent)
379   Вызывает RemoveFilterFromSet(Filter, FilterParent)
381 Иначе
384   Вызывает Filters.RemoveSingle(Filter)
387 Если (Destination)
389   Вызывает Destination->Filters.Add(Filter)
391 Иначе
394   Вызывает Filters.Add(Filter)
397 Записывает в FilterParent значение Destination
399 Вызывает SourceFiltersUpdatedDelegate.Broadcast()
```

<a id="sym-161098"></a>

## USourceFilterCollection::SetFilterState

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterCollection.cpp, строка 402 · function

```
void USourceFilterCollection::SetFilterState(UDataSourceFilter * Filter,bool bEnabled)
```

AST · строки 402–411

```
404 Если (Filter)
406   Вызывает Filter->Modify()
407   Вызывает Filter->SetEnabled(bEnabled)
409   Вызывает SourceFiltersUpdatedDelegate.Broadcast()
```

<a id="sym-161099"></a>

## USourceFilterCollection::Reset

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterCollection.cpp, строка 413 · function

```
void USourceFilterCollection::Reset()
```

AST · строки 413–425

```
415 Объявляет — TArray<UDataSourceFilter*> FiltersToRemove = Filters;
416 Перебор — for (UDataSourceFilter* Filter : FiltersToRemove)
418   Вызывает RemoveFilter(Filter)
420 Вызывает FilterClasses.Empty()
421 Вызывает FilterClassMap.Empty()
422 Вызывает ClassFilters.Empty()
424 Вызывает SourceFiltersUpdatedDelegate.Broadcast()
```

<a id="sym-161100"></a>

## USourceFilterCollection::GetFlatFilters

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterCollection.cpp, строка 427 · function

```
void USourceFilterCollection::GetFlatFilters(TArray<TObjectPtr<UDataSourceFilter>> & OutFilters)
```

Передаёт управление ChildToParent.GenerateKeyArray с аргументами OutFilters. Сам вызов записан как отдельная инструкция.

AST · строки 427–430

```
429 Вызывает ChildToParent.GenerateKeyArray(OutFilters)
```

<a id="sym-161101"></a>

## USourceFilterCollection::CopyData

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterCollection.cpp, строка 432 · function

```
void USourceFilterCollection::CopyData(USourceFilterCollection * OtherCollection)
```

AST · строки 432–456

```
434 Вызывает Filters.Empty()
435 Вызывает ChildToParent.Empty()
436 Записывает в FilterClasses значение OtherCollection->FilterClasses
437 Записывает в ClassFilters значение OtherCollection->ClassFilters
439 Объявляет — int32 FilterOffset = 0;
440 Перебор — for (UDataSourceFilter* Filter : OtherCollection->Filters)
442   Объявляет — UDataSourceFilter* FilterCopy = RecursiveCopyFilter(Filter, FilterOffset);
443   Вызывает Filters.Add(FilterCopy)
444   Вызывает ChildToParent.Add(FilterCopy, nullptr)
445   Вызывает AddClassName(FilterCopy)
447 Вызывает FilterClasses.Empty()
450 Вызывает ClassFilters.RemoveAll([](FActorClassFilter& Filter) { return Filter.ActorClass.TryLoadClass<AActor>() == nullptr; })
455 Вызывает SourceFiltersUpdatedDelegate.Broadcast()
```

<a id="sym-161102"></a>

## USourceFilterCollection::CopyData::__anon5214120f0402

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterCollection.cpp, строка 451 · function

```
USourceFilterCollection::CopyData::__anon5214120f0402(FActorClassFilter& Filter)
```

Лямбда AST · строки 451–453

```
450 Захват лямбды — []
452 Возвращает Filter.ActorClass.TryLoadClass<AActor>() == nullptr
```

<a id="sym-161103"></a>

## USourceFilterCollection::RecursiveCopyFilter

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterCollection.cpp, строка 458 · function

```
UDataSourceFilter * USourceFilterCollection::RecursiveCopyFilter(UDataSourceFilter * Filter,int32 & FilterOffset)
```

AST · строки 458–494

```
460 Объявляет — UDataSourceFilter* FilterCopy = nullptr;
461 Если (Filter)
463   Записывает в FilterCopy значение DuplicateObject(Filter, this)
464   Операция — ++FilterOffset
466   Если (UDataSourceFilterSet* FilterSet = Cast<UDataSourceFilterSet>(FilterCopy))
468     Объявляет — TArray<UDataSourceFilter*> NewChildFilters;
469     Перебор — for (UDataSourceFilter* ChildFilter : FilterSet->Filters)
471       Объявляет — UDataSourceFilter* ChildFilterCopy = RecursiveCopyFilter(ChildFilter, FilterOffset);
472       Вызывает ChildToParent.Add(ChildFilterCopy, FilterSet)
473       Вызывает NewChildFilters.Add(ChildFilterCopy)
475       Вызывает AddClassName(ChildFilterCopy)
478     Записывает в FilterSet->Filters значение NewChildFilters
481 Иначе
483   Объявляет — UEmptySourceFilter* EmptyFilter = CreateNewFilter<UEmptySourceFilter>();
484   Если (FilterClasses.IsValidIndex(FilterOffset))
486     Записывает в EmptyFilter->MissingClassName значение FilterClasses[FilterOffset]
489   Записывает в FilterCopy значение EmptyFilter
490   Операция — ++FilterOffset
493 Возвращает FilterCopy
```

<a id="sym-161104"></a>

## USourceFilterCollection::Serialize

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterCollection.cpp, строка 496 · function

```
void USourceFilterCollection::Serialize(FArchive & Ar)
```

AST · строки 496–520

```
498 Если (Ar.IsSaving() && !Ar.IsTransacting())
500   Вызывает FilterClasses.Empty()
503   Перебор — for (UDataSourceFilter* Filter : Filters)
505     Вызывает RecursiveRetrieveFilterClassNames(Filter)
509 Вызывает Super::Serialize(Ar)
511 Если (Ar.IsLoading() && !Ar.IsTransacting())
513   Вызывает FilterClassMap.Empty()
515   Перебор — for (UDataSourceFilter* Filter : Filters)
517     Вызывает RecursiveGenerateFilterClassNames(Filter)
```

<a id="sym-161105"></a>

## USourceFilterCollection::AddClassName

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterCollection.cpp, строка 522 · function

```
void USourceFilterCollection::AddClassName(UDataSourceFilter * Filter)
```

AST · строки 522–525

```
524 Вызывает FilterClassMap.Add(Filter, Filter->GetClass()->GetName())
```

<a id="sym-161106"></a>

## USourceFilterCollection::GetSourceFiltersUpdated

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterCollection.cpp, строка 527 · function

```
FSimpleMulticastDelegate & USourceFilterCollection::GetSourceFiltersUpdated()
```

Границы Ctags · строки 527–530

```
529 Возвращает SourceFiltersUpdatedDelegate
```

<a id="sym-161107"></a>

## USourceFilterCollection::RecursiveGenerateFilterClassNames

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterCollection.cpp, строка 532 · function

```
void USourceFilterCollection::RecursiveGenerateFilterClassNames(UDataSourceFilter * Filter)
```

AST · строки 532–543

```
534 Вызывает AddClassName(Filter)
536 Если ( UDataSourceFilterSet* FilterSet = Cast<UDataSourceFilterSet>(Filter))
538   Перебор — for (UDataSourceFilter* ChildFilter : FilterSet->Filters)
540     Вызывает RecursiveGenerateFilterClassNames(ChildFilter)
```

<a id="sym-161108"></a>

## USourceFilterCollection::RecursiveRetrieveFilterClassNames

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterCollection.cpp, строка 545 · function

```
void USourceFilterCollection::RecursiveRetrieveFilterClassNames(UDataSourceFilter * Filter)
```

AST · строки 545–567

```
547 Если (Filter)
549   Объявляет — const FString ClassName = FilterClassMap.FindChecked(Filter);
550   Вызывает FilterClasses.Add(ClassName)
552   Если (UDataSourceFilterSet* FilterSet = Cast<UDataSourceFilterSet>(Filter))
561     Перебор — for (UDataSourceFilter* ChildFilter : FilterSet->Filters)
563       Вызывает RecursiveRetrieveFilterClassNames(ChildFilter)
```

<a id="sym-161109"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterManager.cpp, строка 20 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(SourceFilterManager,Display,Display)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-161110"></a>

## FSourceFilterManager::FSourceFilterManager

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterManager.cpp, строка 36 · function

```
FSourceFilterManager::FSourceFilterManager(UWorld * InWorld)
```

AST · строки 36–88

```
36 Инициализирует — : World(InWorld), bAreTickFunctionsRegistered(false), ActorCollector(World, {}), FilterSetup(FSourceFilterSetup::GetFilterSetup())
38 Объявляет — auto ActorSpawnLambda = FOnActorSpawned::FDelegate::CreateLambda([this](AActor* InActor) { // Apply filters if the world is marked as trace-able itself if (CAN_TRACE_OBJECT(World)) { // Apply high level class filters bool bClassFilterResult = true; if (FilterSetup.HasAnyClassFilters()) { bClassFilterResult = ApplyClassFilterToActor(InActor); } // Apply spawn-only filters if (FilterSetup.HasAnySpawnFilters()) { if (bClassFilterResult) { DiscardedActorHashes.Remove(GetTypeHash(InActor)); PassedActorsHashes.Remove(GetTypeHash(InActor)); ApplySpawnFiltersToActor(InActor); } } // Otherwise if no other filters are setup either, mark the actor as traceable else { if (!FilterSetup.HasAnyFilters()) { SET_OBJECT_TRACEABLE(InActor, bClassFilterResult); } } } });
71 Записывает в ActorSpawningDelegateHandle значение World->AddOnActorSpawnedHandler(ActorSpawnLambda)
72 Записывает в PreActorSpawningDelegateHandle значение World->AddOnActorPreSpawnInitialization(ActorSpawnLambda)
75 Вызывает World->OnActorsInitialized.AddLambda([this](const UWorld::FActorsInitializedParams& Params) { check(Params.World == World); OnFilterSetupChanged(); })
82 Записывает в Settings значение FTraceSourceFiltering::Get().GetSettings()
83 Вызывает Settings->GetOnSourceFilteringSettingsChanged().AddRaw(this, &FSourceFilterManager::OnSourceFilteringSettingsChanged)
86 Вызывает FilterSetup.GetFilterSetupUpdated().AddRaw(this, &FSourceFilterManager::OnFilterSetupChanged)
87 Вызывает OnFilterSetupChanged()
```

<a id="sym-161111"></a>

## FSourceFilterManager::FSourceFilterManager::__anonfe8e277e0102

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterManager.cpp, строка 39 · function

```
FSourceFilterManager::FSourceFilterManager::__anonfe8e277e0102(AActor* InActor)
```

Лямбда AST · строки 39–69

```
38 Захват лямбды — [this]
41 Если (CAN_TRACE_OBJECT(World))
44   Объявляет — bool bClassFilterResult = true;
45   Если (FilterSetup.HasAnyClassFilters())
47     Записывает в bClassFilterResult значение ApplyClassFilterToActor(InActor)
51   Если (FilterSetup.HasAnySpawnFilters())
53     Если (bClassFilterResult)
55       Вызывает DiscardedActorHashes.Remove(GetTypeHash(InActor))
56       Вызывает PassedActorsHashes.Remove(GetTypeHash(InActor))
57       Вызывает ApplySpawnFiltersToActor(InActor)
61   Иначе
63     Если (!FilterSetup.HasAnyFilters())
65       Вызывает SET_OBJECT_TRACEABLE(InActor, bClassFilterResult)
```

<a id="sym-161112"></a>

## FSourceFilterManager::FSourceFilterManager::__anonfe8e277e0202

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterManager.cpp, строка 76 · function

```
FSourceFilterManager::FSourceFilterManager::__anonfe8e277e0202(const UWorld::FActorsInitializedParams& Params)
```

Лямбда AST · строки 76–79

```
75 Захват лямбды — [this]
77 Вызывает check(Params.World == World)
78 Вызывает OnFilterSetupChanged()
```

<a id="sym-161113"></a>

## FSourceFilterManager::~FSourceFilterManager

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterManager.cpp, строка 90 · function

```
FSourceFilterManager::~FSourceFilterManager()
```

AST · строки 90–114

```
92 Если (World)
94   Вызывает World->RemoveOnActorSpawnedHandler(ActorSpawningDelegateHandle)
95   Вызывает World->RemoveOnActorPreSpawnInitialization(PreActorSpawningDelegateHandle)
98 Вызывает FilterSetup.GetFilterSetupUpdated().RemoveAll(this)
100 Вызывает WaitForAsyncTasks()
102 Если (IsValidRef(DrawTask) && !DrawTask->IsComplete())
105   Вызывает DrawTask->DispatchSubsequents(ENamedThreads::GameThread)
108 Если (Settings)
110   Вызывает Settings->GetOnSourceFilteringSettingsChanged().RemoveAll(this)
113 Вызывает UnregisterTickFunctions()
```

<a id="sym-161114"></a>

## FSourceFilterManager::ApplyFilters

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterManager.cpp, строка 117 · function

```
void FSourceFilterManager::ApplyFilters()
```

AST · строки 117–186

```
119 Если (CAN_TRACE_OBJECT(World))
121   Объявляет — const int32 NumActors = ActorCollector.NumActors();
123   Объявляет — const bool bCacheResult = !FilterSetup.HasGameThreadFilters() == FilterSetup.HasAsyncFilters();
125   Если (FilterType == EFilterType::GameThreadFilters)
127     Вызывает ActorHashes.SetNumZeroed(NumActors, EAllowShrinking::No)
129     Объявляет — const FFilterSet& RootSet = FilterSetup.GetRootSet();
130     Вызывает check(RootSet.bContainsGameThreadFilter)
132     Объявляет — const uint32 Loops = FMath::CeilToInt((float)NumActors / 32.0f);
133     Вызывает ParallelFor(Loops, [&](int32 LoopIndex) { const int32 Start = LoopIndex * 32; const int32 End = FMath::Min((LoopIndex + 1) * 32, NumActors); for (FFilteredActorIterator ActorIt = ActorCollector.GetIterator(Start, End - Start); ActorIt; ++ActorIt) { const AActor* Actor = *ActorIt; const uint32 ActorHash = GetTypeHash(Actor); const uint32 ActorIndex = ActorIt.Index(); if (Actor && !PassedActorsHashes.Contains(ActorHash) && !DiscardedActorHashes.Contains(ActorHash)) { const FHashSet* PassSets = PassedFilterSets.Find(ActorHash); const FHashSet* DiscardSets = DiscardedFilterSets.Find(ActorHash); ActorHashes[ActorIndex] = ActorHash; FActorFilterInfo ActorInfo = { Actor, ActorHash, PassSets, DiscardSets, ActorIndex }; const bool bResult = ApplyFilterSetToActor<FilterType>(RootSet, ActorInfo); if (bCacheResult) { ResultCache.CacheFilterSetResult<FilterType>(RootSet, ActorInfo, bResult); } } } })
162   Иначе
162     Если (FilterType == EFilterType::AsynchronousFilters)
164       Объявляет — const FFilterSet& RootSet = FilterSetup.GetRootSet();
165       Вызывает check(RootSet.bContainsAsyncFilter)
167       Цикл — for (FFilteredActorIterator ActorIt = ActorCollector.GetIterator(); ActorIt; ++ActorIt)
169         Объявляет — const AActor* Actor = *ActorIt;
170         Объявляет — const uint32 ActorHash = GetTypeHash(Actor);
171         Если (Actor && !PassedActorsHashes.Contains(ActorHash) && !DiscardedActorHashes.Contains(ActorHash))
173           Объявляет — const FHashSet* PassSets = PassedFilterSets.Find(ActorHash);
174           Объявляет — const FHashSet* DiscardSets = DiscardedFilterSets.Find(ActorHash);
175           Объявляет — FActorFilterInfo ActorInfo = { Actor, ActorHash, PassSets, DiscardSets, ActorIt.Index() };
176           Объявляет — const bool bResult = ApplyFilterSetToActor<FilterType>(RootSet, ActorInfo);
178           Если (bCacheResult)
180             Вызывает ResultCache.CacheFilterSetResult<FilterType>(RootSet, ActorInfo, bResult)
```

<a id="sym-161115"></a>

## FSourceFilterManager::ApplyFilters::__anonfe8e277e0302

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterManager.cpp, строка 135 · function

```
FSourceFilterManager::ApplyFilters::__anonfe8e277e0302(int32 LoopIndex)
```

Лямбда AST · строки 135–160

```
134 Захват лямбды — [&]
136 Объявляет — const int32 Start = LoopIndex * 32;
137 Объявляет — const int32 End = FMath::Min((LoopIndex + 1) * 32, NumActors);
138 Цикл — for (FFilteredActorIterator ActorIt = ActorCollector.GetIterator(Start, End - Start); ActorIt; ++ActorIt)
140   Объявляет — const AActor* Actor = *ActorIt;
141   Объявляет — const uint32 ActorHash = GetTypeHash(Actor);
142   Объявляет — const uint32 ActorIndex = ActorIt.Index();
143   Если (Actor && !PassedActorsHashes.Contains(ActorHash) && !DiscardedActorHashes.Contains(ActorHash))
145     Объявляет — const FHashSet* PassSets = PassedFilterSets.Find(ActorHash);
146     Объявляет — const FHashSet* DiscardSets = DiscardedFilterSets.Find(ActorHash);
148     Записывает в ActorHashes[ActorIndex] значение ActorHash
150     Объявляет — FActorFilterInfo ActorInfo = { Actor, ActorHash, PassSets, DiscardSets, ActorIndex };
152     Объявляет — const bool bResult = ApplyFilterSetToActor<FilterType>(RootSet, ActorInfo);
154     Если (bCacheResult)
156       Вызывает ResultCache.CacheFilterSetResult<FilterType>(RootSet, ActorInfo, bResult)
```

<a id="sym-161116"></a>

## FSourceFilterManager::ApplyGameThreadFilters

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterManager.cpp, строка 188 · function

```
void FSourceFilterManager::ApplyGameThreadFilters()
```

AST · строки 188–191

```
190 Вызывает ApplyFilters<EFilterType::GameThreadFilters>()
```

<a id="sym-161117"></a>

## FSourceFilterManager::ApplyAsyncFilters

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterManager.cpp, строка 193 · function

```
void FSourceFilterManager::ApplyAsyncFilters()
```

AST · строки 193–196

```
195 Вызывает ApplyFilters<EFilterType::AsynchronousFilters>()
```

<a id="sym-161118"></a>

## FSourceFilterManager::ApplySpawnFilters

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterManager.cpp, строка 198 · function

```
void FSourceFilterManager::ApplySpawnFilters()
```

AST · строки 198–212

```
200 Вызывает DiscardedActorHashes.Empty()
201 Вызывает PassedActorsHashes.Empty()
202 Если (CAN_TRACE_OBJECT(World))
204   Цикл — for (FFilteredActorIterator ActorIt = ActorCollector.GetIterator(); ActorIt; ++ActorIt)
206     Если (const AActor* Actor = *ActorIt)
208       Вызывает ApplySpawnFiltersToActor(Actor)
```

<a id="sym-161119"></a>

## FSourceFilterManager::ApplyFilterSetToActor

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterManager.cpp, строка 215 · function

```
bool FSourceFilterManager::ApplyFilterSetToActor(const FFilterSet & FilterSet,const FActorFilterInfo & ActorInfo)
```

AST · строки 215–315

```
218 Если (ActorInfo.PassSets && ActorInfo.PassSets->Contains(FilterSet.FilterSetHash))
220   Возвращает true
223 Если (ActorInfo.DiscardSets && ActorInfo.DiscardSets->Contains(FilterSet.FilterSetHash))
225   Возвращает false
228 Объявляет — const int32 NumFilters = FilterSet.FilterEntries.Num();
229 Объявляет — int32 ProcessedFilters = 0;
231 Объявляет — const bool bIsANDFilterSet = FilterSet.Mode == EFilterSetMode::AND;
234 Цикл — for (int32 FilterIndex = 0; FilterIndex < NumFilters; ++FilterIndex)
236   Объявляет — const FFilter& FilterEntry = FilterSet.FilterEntries[FilterIndex];
237   Объявляет — const UDataSourceFilter* Filter = FilterEntry.Filter;
238   Объявляет — const uint32& FilterHash = FilterEntry.FilterHash;
240   Объявляет — bool bPassesFilter = false;
243   Объявляет — const bool bShouldTryApplying = ( (FilterType == EFilterType::GameThreadFilters && !FilterEntry.bCanRunAsynchronously) || (FilterType == EFilterType::AsynchronousFilters && FilterEntry.bCanRunAsynchronously) || FilterEntry.bOnSpawnOnly );
250   Если (bShouldTryApplying)
252     Объявляет — const bool bShouldTickForThisFrame = FilterEntry.TickInterval == 1 ? true : WorldData.IntervalFilterShouldTick[FilterEntry.TickFrameOffset];
255     Если (FilterEntry.bOnSpawnOnly || !bShouldTickForThisFrame)
257       Записывает в bPassesFilter значение ResultCache.RetrieveCachedResult(FilterEntry, ActorInfo)
259     Иначе
261       Записывает в bPassesFilter значение !!FilterEntry.bNative ? Filter->DoesActorPassFilter_Internal(ActorInfo.Actor) : Filter->DoesActorPassFilter(ActorInfo.Actor)
263       Записывает в bPassesFilter значение (bPassesFilter == !!FilterEntry.bExpectedValue)
266       Вызывает ResultCache.CacheFilterResult(FilterEntry, ActorInfo, bPassesFilter)
270     Если (FilterEntry.bEarlyOutPass && bPassesFilter)
272       Возвращает true
276     Если (FilterEntry.bEarlyOutDiscard && !bPassesFilter)
278       Возвращает false
281     Операция — ++ProcessedFilters
286 Перебор — for (const FFilterSet& ChildFilterSet : FilterSet.ChildFilterSets)
288   Объявляет — const bool bChildSetResult = ApplyFilterSetToActor<FilterType>(ChildFilterSet, ActorInfo);
290   Если (FilterSetup.RequiresApplyingFilters())
292     Вызывает ResultCache.CacheFilterSetResult<FilterType>(ChildFilterSet, ActorInfo, bChildSetResult)
295   Если (bChildSetResult)
298     Если (!bIsANDFilterSet)
300       Возвращает true
303   Иначе
306     Если (bIsANDFilterSet)
308       Возвращает false
314 Возвращает (ProcessedFilters > 0 || FilterSet.ChildFilterSets.Num()) && bIsANDFilterSet
```

<a id="sym-161120"></a>

## FSourceFilterManager::ApplySpawnFiltersToActor

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterManager.cpp, строка 317 · function

```
void FSourceFilterManager::ApplySpawnFiltersToActor(const AActor * Actor)
```

AST · строки 317–373

```
319 Объявляет — const uint32 ActorHash = GetTypeHash(Actor);
321 Перебор — for (const FFilter& FilterEntry : FilterSetup.GetSpawnFilters())
323   Объявляет — const bool bPassesFilter = [FilterEntry, Actor]() { if (FilterEntry.bNative) { return FilterEntry.Filter->DoesActorPassFilter_Internal(Actor) == FilterEntry.bExpectedValue; } return FilterEntry.Filter->DoesActorPassFilter(Actor) == FilterEntry.bExpectedValue; }();
333   Вызывает ResultCache.CacheSpawnFilterResult(FilterEntry.FilterHash, ActorHash, bPassesFilter)
336   Если (!bPassesFilter && FilterEntry.bEarlyOutDiscard)
338     Вызывает DiscardedActorHashes.Add(ActorHash)
339     Выходит из ближайшего цикла или switch — break;
341   Иначе
341     Если (bPassesFilter && FilterEntry.bEarlyOutPass)
343       Вызывает PassedActorsHashes.Add(ActorHash)
344       Выходит из ближайшего цикла или switch — break;
348   Если (!bPassesFilter)
350     Вызывает DiscardedFilterSets.FindOrAdd(ActorHash).Append(FilterSetup.GetSpawnFilterDiscardableSets(FilterEntry))
352   Иначе
352     Если (bPassesFilter)
354       Вызывает PassedFilterSets.FindOrAdd(ActorHash).Append(FilterSetup.GetSpawnFilterSkippableSets(FilterEntry))
359 Объявляет — const bool bApplyResults = FilterSetup.HasOnlySpawnFilters();
360 Если (bApplyResults)
362   Вызывает ResultCache.ProcessSpawnFilterResults()
365   Объявляет — FActorFilterInfo ActorInfo = { Actor, ActorHash, nullptr, nullptr };
366   Объявляет — const bool bResult = ApplyFilterSetToActor<EFilterType::AsynchronousFilters>(FilterSetup.GetRootSet(), ActorInfo);
368   Ветка препроцессора — #if TRACE_FILTERING_ENABLED
369     Объявляет — FFilterTraceScopeLock Lock;
370     Вызывает ApplyFilterResultsToActor(ActorInfo)
```

<a id="sym-161121"></a>

## FSourceFilterManager::ApplySpawnFiltersToActor::__anonfe8e277e0402

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterManager.cpp, строка 324 · function

```
FSourceFilterManager::ApplySpawnFiltersToActor::__anonfe8e277e0402()
```

Лямбда AST · строки 324–331

```
323 Захват лямбды — [FilterEntry, Actor]
325 Если (FilterEntry.bNative)
327   Возвращает FilterEntry.Filter->DoesActorPassFilter_Internal(Actor) == FilterEntry.bExpectedValue
330 Возвращает FilterEntry.Filter->DoesActorPassFilter(Actor) == FilterEntry.bExpectedValue
```

<a id="sym-161122"></a>

## FSourceFilterManager::OnFilterSetupChanged

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterManager.cpp, строка 375 · function

```
void FSourceFilterManager::OnFilterSetupChanged()
```

AST · строки 375–426

```
378 Вызывает WaitForAsyncTasks()
381 Вызывает ResetFilterData()
383 Вызывает FilterSetup.PopulatePerWorldData(WorldData)
384 Вызывает ActorCollector.UpdateFilterClasses(FilterSetup.GetActorFilters())
387 Вызывает UnregisterTickFunctions()
390 Если (FilterSetup.RequiresApplyingFilters())
392   Вызывает RegisterTickFunctions()
395 Если (FilterSetup.HasAnySpawnFilters())
397   Вызывает ApplySpawnFilters()
400 Если (!FilterSetup.RequiresApplyingFilters() || FilterSetup.HasAnyClassFilters())
403   Если (CAN_TRACE_OBJECT(World))
405     Цикл — for (TActorIterator<AActor> It(World); It; ++It)
407       Если (const AActor* Actor = *It)
409         Объявляет — const bool bCanTrace = FilterSetup.HasAnyClassFilters() ? ApplyClassFilterToActor(Actor) : true;
410         Объявляет — const bool bCouldTrace = CAN_TRACE_OBJECT(Actor);
411         Если (bCanTrace != bCouldTrace)
413           Вызывает SET_OBJECT_TRACEABLE(Actor, bCanTrace)
415           Если (!bCouldTrace)
417             Вызывает TRACE_OBJECT(Actor)
425 Вызывает OnSourceFilteringSettingsChanged()
```

<a id="sym-161123"></a>

## FSourceFilterManager::OnSourceFilteringSettingsChanged

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterManager.cpp, строка 428 · function

```
void FSourceFilterManager::OnSourceFilteringSettingsChanged()
```

AST · строки 428–443

```
431 Объявляет — const bool bShouldRegister = !bAreTickFunctionsRegistered && Settings->bDrawFilteringStates;
432 Объявляет — const bool bShouldUnregister = bAreTickFunctionsRegistered && !Settings->bDrawFilteringStates && !FilterSetup.RequiresApplyingFilters();
434 Если (bShouldRegister)
436   Вызывает RegisterTickFunctions()
439 Если (bShouldUnregister)
441   Вызывает UnregisterTickFunctions()
```

<a id="sym-161124"></a>

## FSourceFilterManager::ResetFilterData

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterManager.cpp, строка 445 · function

```
void FSourceFilterManager::ResetFilterData()
```

AST · строки 445–455

```
447 Вызывает LLM_SCOPED_SINGLE_STAT_TAG(SourceFilterManager)
449 Вызывает ResultCache.Reset()
451 Вызывает DiscardedActorHashes.Empty()
452 Вызывает PassedActorsHashes.Empty()
453 Вызывает PassedFilterSets.Empty()
454 Вызывает DiscardedFilterSets.Empty()
```

<a id="sym-161125"></a>

## FSourceFilterManager::ApplyFilterResults

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterManager.cpp, строка 458 · function

```
void FSourceFilterManager::ApplyFilterResults()
```

AST · строки 458–493

```
460 Если (CAN_TRACE_OBJECT(World))
462   Вызывает SET_DWORD_STAT(STAT_SourceFilterManager_AllActors, Statistics.TotalActors)
463   Вызывает SET_DWORD_STAT(STAT_SourceFilterManager_EvaluatedActors, Statistics.EvaluatedActors)
464   Вызывает SET_DWORD_STAT(STAT_SourceFilterManager_RejectedActors, Statistics.RejectedActors)
465   Вызывает SET_DWORD_STAT(STAT_SourceFilterManager_PassedActors, Statistics.PassedActors)
466   Вызывает SET_DWORD_STAT(STAT_SourceFilterManager_EarlyDiscardedActors, Statistics.EarlyRejectedActors)
467   Вызывает SET_DWORD_STAT(STAT_SourceFilterManager_EarlyPassedActors, Statistics.EarlyPassedActors)
469   Вызывает TRACE_OBJECT(World)
471   Вызывает FMemory::Memzero(Statistics)
473   Вызывает ensure(FilterSetup.RequiresApplyingFilters())
475   Ветка препроцессора — #if TRACE_FILTERING_ENABLED
476     Объявляет — FFilterTraceScopeLock Lock;
477     Цикл — for (FFilteredActorIterator ActorIt = ActorCollector.GetIterator(); ActorIt; ++ActorIt)
479       Объявляет — const AActor* Actor = *ActorIt;
480       Если (Actor)
482         Операция — ++Statistics.TotalActors
484         Объявляет — FActorFilterInfo ActorInfo = { Actor, GetTypeHash(Actor), nullptr, nullptr, ActorIt.Index() };
485         Вызывает ApplyFilterResultsToActor(ActorInfo)
490   Вызывает ResultCache.ProcessIntervalFilterResults(ActorHashes)
```

<a id="sym-161126"></a>

## FSourceFilterManager::ApplyFilterResultsToActor

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterManager.cpp, строка 495 · function

```
void FSourceFilterManager::ApplyFilterResultsToActor(const FActorFilterInfo & ActorInfo)
```

AST · строки 495–536

```
497 Объявляет — bool bPassesFilters = false;
500 Объявляет — const uint32 ActorHash = ActorInfo.ActorHash;
501 Объявляет — const bool bEarlyOutPassed = PassedActorsHashes.Contains(ActorHash);
502 Объявляет — const bool bEarlyOutDiscarded = DiscardedActorHashes.Contains(ActorHash);
504 Если (bEarlyOutPassed)
506   Операция — ++Statistics.EarlyPassedActors
507   Записывает в bPassesFilters значение true
509 Иначе
509   Если (bEarlyOutDiscarded)
511     Операция — ++Statistics.EarlyRejectedActors
512     Записывает в bPassesFilters значение false
514   Иначе
516     Операция — ++Statistics.EvaluatedActors
517     Записывает в bPassesFilters значение DetermineActorFilteringState(ActorInfo)
520 Обновляет Statistics.PassedActors операцией += с !!bPassesFilters
521 Обновляет Statistics.RejectedActors операцией += с !bPassesFilters
524 Ветка препроцессора — #if TRACE_FILTERING_ENABLED
525   Объявляет — const bool bCouldTrace = FTraceFilter::IsObjectTraceable<bForceThreadSafe>(ActorInfo.Actor);
526   Если (bCouldTrace != bPassesFilters)
528     Вызывает FTraceFilter::SetObjectIsTraceable<bForceThreadSafe>(ActorInfo.Actor, bPassesFilters)
530     Если (!bCouldTrace && bPassesFilters)
532       Вызывает TRACE_OBJECT(ActorInfo.Actor)
```

<a id="sym-161127"></a>

## FSourceFilterManager::DetermineActorFilteringState

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterManager.cpp, строка 538 · function

```
bool FSourceFilterManager::DetermineActorFilteringState(const FActorFilterInfo & ActorInfo) const
```

AST · строки 538–568

```
541 Объявляет — const FFilterSet& RootSet = FilterSetup.GetRootSet();
542 Объявляет — const bool bRootSetCached = (!FilterSetup.HasGameThreadFilters() == FilterSetup.HasAsyncFilters());
543 Если (bRootSetCached)
545   Возвращает ResultCache.RetrieveFilterSetResult(RootSet, ActorInfo)
547 Иначе
550   Перебор — for (const FFilter& Filter : RootSet.FilterEntries)
552     Если (ResultCache.RetrieveCachedResult(Filter, ActorInfo))
554       Возвращает true
558   Перебор — for (const FFilterSet& ChildFilterSet : RootSet.ChildFilterSets)
560     Если (ResultCache.RetrieveFilterSetResult(ChildFilterSet, ActorInfo))
562       Возвращает true
567 Возвращает false
```

<a id="sym-161128"></a>

## FSourceFilterManager::ApplyClassFilterToActor

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterManager.cpp, строка 570 · function

```
bool FSourceFilterManager::ApplyClassFilterToActor(const AActor * Actor)
```

AST · строки 570–583

```
572 Перебор — for (const FActorClassFilter& ClassFilter : FilterSetup.GetActorFilters())
574   Объявляет — const UClass* ActorClass = Actor->GetClass();
575   Объявляет — const UClass* FilterClass = ClassFilter.ActorClass.TryLoadClass<AActor>();
576   Если (ActorClass == FilterClass || (ClassFilter.bIncludeDerivedClasses && ActorClass->IsChildOf(FilterClass)))
578     Возвращает true
582 Возвращает false
```

<a id="sym-161129"></a>

## FSourceFilterManager::DrawFilterResults

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterManager.cpp, строка 585 · function

```
void FSourceFilterManager::DrawFilterResults()
```

AST · строки 585–599

```
587 Если (CAN_TRACE_OBJECT(World))
589   Если (!FilterSetup.RequiresApplyingFilters())
591     Вызывает ActorCollector.CollectActors()
594   Цикл — for (FFilteredActorIterator ActorIt = ActorCollector.GetIterator(); ActorIt; ++ActorIt)
596     Вызывает DrawFilterResults(*ActorIt)
```

<a id="sym-161130"></a>

## FSourceFilterManager::DrawFilterResults

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterManager.cpp, строка 601 · function

```
void FSourceFilterManager::DrawFilterResults(const AActor * Actor)
```

AST · строки 601–640

```
604 Если (Settings->bDrawFilteringStates && (World->WorldType == EWorldType::Game || World->WorldType == EWorldType::PIE))
606   Объявляет — const bool bPassesFilters = CAN_TRACE_OBJECT(Actor);
608   Объявляет — FVector Origin, Extent;
609   Вызывает Actor->GetActorBounds(true, Origin, Extent)
610   Если (Settings->bDrawOnlyPassingActors)
612     Если (bPassesFilters)
614       Вызывает DrawDebugBox(World, Origin, Extent, FQuat::Identity, FColor::Green, false, -1.f, 0, 1.f)
617   Иначе
619     Вызывает DrawDebugBox(World, Origin, Extent, FQuat::Identity, bPassesFilters ? FColor::Green : FColor::Red, false, -1.f, 0, 1.f)
621     Если (!bPassesFilters && Settings->bDrawFilterDescriptionForRejectedActors)
623       Объявляет — FString ActorString;
636       Вызывает DrawDebugString(World, FVector::ZeroVector/*Actor->GetActorLocation()*/, ActorString, (AActor*)Actor, FColor::Red, 0.f)
```

<a id="sym-161131"></a>

## FSourceFilterManager::SetupAsyncTasks

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterManager.cpp, строка 642 · function

```
void FSourceFilterManager::SetupAsyncTasks(ENamedThreads::Type CurrentThread)
```

AST · строки 642–691

```
644 Объявляет — static FGraphEventRef LastApplyAsyncTaskEvent;
647 Вызывает UE_CALL_ONCE([] { FCoreDelegates::OnEnginePreExit.AddLambda([] { LastApplyAsyncTaskEvent = nullptr; }); })
649 Если (CAN_TRACE_OBJECT(World))
651   Если (FilterSetup.HasAnyFilters())
654     Вызывает WaitForAsyncTasks()
657     Вызывает ResetPerFrameData()
660     Объявляет — FGraphEventArray PrerequistesApply;
663     Если (LastApplyAsyncTaskEvent != nullptr)
665       Вызывает PrerequistesApply.Add(LastApplyAsyncTaskEvent)
668     Объявляет — FGraphEventArray PrerequistesAsync;
669     Если (FilterSetup.HasGameThreadFilters())
671       Записывает в AsyncTasks[0] значение TGraphTask<FActorFilterAsyncTask>::CreateTask(nullptr, CurrentThread).ConstructAndDispatchWhenReady(this, false)
672       Вызывает PrerequistesApply.Add(AsyncTasks[0])
673       Вызывает PrerequistesAsync.Add(AsyncTasks[0])
676     Если (FilterSetup.HasAsyncFilters())
678       Записывает в AsyncTasks[1] значение TGraphTask<FActorFilterAsyncTask>::CreateTask(&PrerequistesAsync, CurrentThread).ConstructAndDispatchWhenReady(this, true)
679       Вызывает PrerequistesApply.Add(AsyncTasks[1])
682     Записывает в FinishTask значение LastApplyAsyncTaskEvent = TGraphTask<FActorFilterApplyAsyncTask>::CreateTask(&PrerequistesApply, CurrentThread).ConstructAndDispatchWhenReady(this)
685   Если (Settings->bDrawFilteringStates)
687     Объявляет — FGraphEventArray PrerequistesDraw = { FinishTask };
688     Записывает в DrawTask значение TGraphTask<FActorFilterDrawStateAsyncTask>::CreateTask(FinishTask ? &PrerequistesDraw : nullptr, CurrentThread).ConstructAndDispatchWhenReady(this)
```

<a id="sym-161132"></a>

## FSourceFilterManager::SetupAsyncTasks::__anonfe8e277e0502

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterManager.cpp, строка 647 · function

```
FSourceFilterManager::SetupAsyncTasks::__anonfe8e277e0502
```

Комментарий исходника

```
if the static var left alive it can be destroyed after its allocator
```

<a id="sym-161133"></a>

## FSourceFilterManager::SetupAsyncTasks::__anonfe8e277e0502::__anonfe8e277e0602

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterManager.cpp, строка 647 · function

```
FSourceFilterManager::SetupAsyncTasks::__anonfe8e277e0502::__anonfe8e277e0602
```

Комментарий исходника

```
if the static var left alive it can be destroyed after its allocator
```

<a id="sym-161134"></a>

## FSourceFilterManager::ResetPerFrameData

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterManager.cpp, строка 693 · function

```
void FSourceFilterManager::ResetPerFrameData()
```

AST · строки 693–703

```
695 Вызывает QUICK_SCOPE_CYCLE_COUNTER(ResetPerFrameData)
698 Вызывает ActorCollector.CollectActors()
700 Вызывает ResultCache.ResetFrameData(ActorCollector.NumActors(), FilterSetup.NumFilterAndSetEntries())
702 Вызывает SetupIntervalData()
```

<a id="sym-161135"></a>

## FSourceFilterManager::RegisterTickFunctions

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterManager.cpp, строка 705 · function

```
void FSourceFilterManager::RegisterTickFunctions()
```

AST · строки 705–722

```
707 Если (!PrePhysicsTickFunction.IsTickFunctionRegistered())
709   Записывает в PrePhysicsTickFunction.TickGroup значение ETickingGroup::TG_PrePhysics
710   Записывает в PrePhysicsTickFunction.Manager значение this
711   Вызывает PrePhysicsTickFunction.RegisterTickFunction(World->PersistentLevel)
714 Если (!LastDemotableTickFunction.IsTickFunctionRegistered())
716   Записывает в LastDemotableTickFunction.TickGroup значение ETickingGroup::TG_LastDemotable
717   Записывает в LastDemotableTickFunction.Manager значение this
718   Вызывает LastDemotableTickFunction.RegisterTickFunction(World->PersistentLevel)
721 Записывает в bAreTickFunctionsRegistered значение true
```

<a id="sym-161136"></a>

## FSourceFilterManager::UnregisterTickFunctions

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterManager.cpp, строка 724 · function

```
void FSourceFilterManager::UnregisterTickFunctions()
```

AST · строки 724–737

```
726 Если (PrePhysicsTickFunction.IsTickFunctionRegistered())
728   Вызывает PrePhysicsTickFunction.UnRegisterTickFunction()
731 Если (LastDemotableTickFunction.IsTickFunctionRegistered())
733   Вызывает LastDemotableTickFunction.UnRegisterTickFunction()
736 Записывает в bAreTickFunctionsRegistered значение false
```

<a id="sym-161137"></a>

## FSourceFilterManager::WaitForAsyncTasks

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterManager.cpp, строка 739 · function

```
void FSourceFilterManager::WaitForAsyncTasks()
```

AST · строки 739–753

```
741 Вызывает check(IsInGameThread())
742 Если (IsValidRef(FinishTask))
745   Если (IsValidRef(AsyncTasks[0]) && !AsyncTasks[0]->IsComplete())
747     Вызывает ApplyGameThreadFilters()
748     Вызывает AsyncTasks[0]->DispatchSubsequents(ENamedThreads::GameThread)
751   Вызывает FTaskGraphInterface::Get().WaitUntilTaskCompletes(FinishTask)
```

<a id="sym-161138"></a>

## FSourceFilterManager::SetupIntervalData

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterManager.cpp, строка 755 · function

```
void FSourceFilterManager::SetupIntervalData()
```

AST · строки 755–758

```
757 Вызывает SetupIntervalFilterSet(FilterSetup.GetRootSet())
```

<a id="sym-161139"></a>

## FSourceFilterManager::SetupIntervalFilterSet

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterManager.cpp, строка 760 · function

```
void FSourceFilterManager::SetupIntervalFilterSet(const FFilterSet & FilterSet)
```

AST · строки 760–774

```
762 Перебор — for (const FFilter& Filter : FilterSet.FilterEntries)
764   Если (Filter.TickInterval > 1)
766     Вызывает SetupIntervalFilter(Filter)
770 Перебор — for (const FFilterSet& ChildFilterSet : FilterSet.ChildFilterSets)
772   Вызывает SetupIntervalFilterSet(ChildFilterSet)
```

<a id="sym-161140"></a>

## FSourceFilterManager::SetupIntervalFilter

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterManager.cpp, строка 776 · function

```
void FSourceFilterManager::SetupIntervalFilter(const FFilter & Filter)
```

AST · строки 776–789

```
779 Объявляет — uint32& LastTickFrame = WorldData.IntervalFilterFrames[Filter.TickFrameOffset];
780 Объявляет — const uint32 TickDelta = (GFrameNumber - LastTickFrame);
781 Объявляет — const bool bShouldTickForThisFrame = (TickDelta >= Filter.TickInterval);
782 Записывает в WorldData.IntervalFilterShouldTick[Filter.TickFrameOffset] значение bShouldTickForThisFrame
784 Если (bShouldTickForThisFrame)
786   Записывает в LastTickFrame значение GFrameNumber
787   Вызывает ResultCache.AddTickedIntervalFilter(Filter)
```

<a id="sym-161141"></a>

## FSourceFilterManager::FFilterTraceScopeLock::FFilterTraceScopeLock

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterManager.cpp, строка 791 · function

```
FSourceFilterManager::FFilterTraceScopeLock::FFilterTraceScopeLock()
```

Границы Ctags · строки 791–796

```
793 Ветка препроцессора — #if USE_NON_THREADSAFE_TRACE_FILTER_API
794   Вызывает FTraceFilter::Lock()
```

<a id="sym-161142"></a>

## FSourceFilterManager::FFilterTraceScopeLock::~FFilterTraceScopeLock

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterManager.cpp, строка 798 · function

```
FSourceFilterManager::FFilterTraceScopeLock::~FFilterTraceScopeLock()
```

Границы Ctags · строки 798–803

```
800 Ветка препроцессора — #if USE_NON_THREADSAFE_TRACE_FILTER_API
801   Вызывает FTraceFilter::Unlock()
```

<a id="sym-161143"></a>

## FSourceFilterManager::FSourceFilterManager

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterManager.h, строка 35 · prototype

```
FSourceFilterManager::FSourceFilterManager(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0162.md#sym-161110)

<a id="sym-161144"></a>

## FSourceFilterManager::~FSourceFilterManager

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterManager.h, строка 36 · prototype

```
FSourceFilterManager::~FSourceFilterManager()
```

[Разбор связанной реализации](symbols-0162.md#sym-161113)

<a id="sym-161145"></a>

## FSourceFilterManager::OnFilterSetupChanged

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterManager.h, строка 40 · prototype

```
void FSourceFilterManager::OnFilterSetupChanged()
```

[Разбор связанной реализации](symbols-0162.md#sym-161122)

Комментарий исходника

```
Update the internal data based upon the changed filter setup
```

<a id="sym-161146"></a>

## FSourceFilterManager::OnSourceFilteringSettingsChanged

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterManager.h, строка 41 · prototype

```
void FSourceFilterManager::OnSourceFilteringSettingsChanged()
```

[Разбор связанной реализации](symbols-0162.md#sym-161123)

<a id="sym-161147"></a>

## FSourceFilterManager::ResetFilterData

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterManager.h, строка 42 · prototype

```
void FSourceFilterManager::ResetFilterData()
```

[Разбор связанной реализации](symbols-0162.md#sym-161124)

<a id="sym-161148"></a>

## FSourceFilterManager::ApplyFilters

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterManager.h, строка 46 · prototype

```
void FSourceFilterManager::ApplyFilters()
```

[Разбор связанной реализации](symbols-0162.md#sym-161114)

Комментарий исходника

```
Applies all UDataSourceFilters to the specified AActor, and updates it filtering state accordingly
```

<a id="sym-161149"></a>

## FSourceFilterManager::ApplyGameThreadFilters

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterManager.h, строка 48 · prototype

```
void FSourceFilterManager::ApplyGameThreadFilters()
```

[Разбор связанной реализации](symbols-0162.md#sym-161116)

<a id="sym-161150"></a>

## FSourceFilterManager::ApplyAsyncFilters

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterManager.h, строка 49 · prototype

```
void FSourceFilterManager::ApplyAsyncFilters()
```

[Разбор связанной реализации](symbols-0162.md#sym-161117)

<a id="sym-161151"></a>

## FSourceFilterManager::ApplyFilterSetToActor

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterManager.h, строка 52 · prototype

```
bool FSourceFilterManager::ApplyFilterSetToActor(const FFilterSet & FilterSet,const FActorFilterInfo & ActorInfo)
```

[Разбор связанной реализации](symbols-0162.md#sym-161119)

<a id="sym-161152"></a>

## FSourceFilterManager::ApplySpawnFilters

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterManager.h, строка 55 · prototype

```
void FSourceFilterManager::ApplySpawnFilters()
```

[Разбор связанной реализации](symbols-0162.md#sym-161118)

Комментарий исходника

```
Spawn filtering
```

<a id="sym-161153"></a>

## FSourceFilterManager::ApplySpawnFiltersToActor

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterManager.h, строка 56 · prototype

```
void FSourceFilterManager::ApplySpawnFiltersToActor(const AActor * Actor)
```

[Разбор связанной реализации](symbols-0162.md#sym-161120)

<a id="sym-161154"></a>

## FSourceFilterManager::AddOnSpawnFilter

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterManager.h, строка 57 · prototype

```
void FSourceFilterManager::AddOnSpawnFilter(const UDataSourceFilter * Filter,bool bExpectedResult,uint32 RunHash)
```

Реализация для этой записи пока не установлена.

<a id="sym-161155"></a>

## FSourceFilterManager::ApplyFilterResults

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterManager.h, строка 60 · prototype

```
void FSourceFilterManager::ApplyFilterResults()
```

[Разбор связанной реализации](symbols-0162.md#sym-161125)

Комментарий исходника

```
Apply the previously determined results to the Trace filtering state
```

<a id="sym-161156"></a>

## FSourceFilterManager::ApplyFilterResultsToActor

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterManager.h, строка 63 · prototype

```
void FSourceFilterManager::ApplyFilterResultsToActor(const FActorFilterInfo & ActorInfo)
```

[Разбор связанной реализации](symbols-0162.md#sym-161126)

Комментарий исходника

```
Determine the filtering state for an individual Actor
```

<a id="sym-161157"></a>

## FSourceFilterManager::DetermineActorFilteringState

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterManager.h, строка 64 · prototype

```
bool FSourceFilterManager::DetermineActorFilteringState(const FActorFilterInfo & ActorInfo) const
```

[Разбор связанной реализации](symbols-0162.md#sym-161127)

<a id="sym-161158"></a>

## FSourceFilterManager::ApplyClassFilterToActor

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterManager.h, строка 66 · prototype

```
bool FSourceFilterManager::ApplyClassFilterToActor(const AActor * Actor)
```

[Разбор связанной реализации](symbols-0162.md#sym-161128)

<a id="sym-161159"></a>

## FSourceFilterManager::DrawFilterResults

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterManager.h, строка 69 · prototype

```
void FSourceFilterManager::DrawFilterResults()
```

[Разбор связанной реализации](symbols-0162.md#sym-161129)

Комментарий исходника

```
Debug drawing
```

<a id="sym-161160"></a>

## FSourceFilterManager::DrawFilterResults

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterManager.h, строка 70 · prototype

```
void FSourceFilterManager::DrawFilterResults(const AActor * Actor)
```

[Разбор связанной реализации](symbols-0162.md#sym-161130)

<a id="sym-161161"></a>

## FSourceFilterManager::SetupAsyncTasks

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterManager.h, строка 73 · prototype

```
void FSourceFilterManager::SetupAsyncTasks(ENamedThreads::Type CurrentThread)
```

[Разбор связанной реализации](symbols-0162.md#sym-161131)

Комментарий исходника

```
Set and kick-off async tasks
```

<a id="sym-161162"></a>

## FSourceFilterManager::WaitForAsyncTasks

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterManager.h, строка 76 · prototype

```
void FSourceFilterManager::WaitForAsyncTasks()
```

[Разбор связанной реализации](symbols-0162.md#sym-161137)

Комментарий исходника

```
Waits for any previously kicked of async tasks
```

<a id="sym-161163"></a>

## FSourceFilterManager::ResetPerFrameData

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterManager.h, строка 79 · prototype

```
void FSourceFilterManager::ResetPerFrameData()
```

[Разбор связанной реализации](symbols-0162.md#sym-161134)

Комментарий исходника

```
Reset last frame's transient data and setup the next
```

<a id="sym-161164"></a>

## FSourceFilterManager::SetupIntervalData

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterManager.h, строка 82 · prototype

```
void FSourceFilterManager::SetupIntervalData()
```

[Разбор связанной реализации](symbols-0162.md#sym-161138)

Комментарий исходника

```
Setting up per-frame data for any contained interval-based filters
```

<a id="sym-161165"></a>

## FSourceFilterManager::SetupIntervalFilterSet

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterManager.h, строка 83 · prototype

```
void FSourceFilterManager::SetupIntervalFilterSet(const FFilterSet & FilterSet)
```

[Разбор связанной реализации](symbols-0162.md#sym-161139)

<a id="sym-161166"></a>

## FSourceFilterManager::SetupIntervalFilter

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterManager.h, строка 84 · prototype

```
void FSourceFilterManager::SetupIntervalFilter(const FFilter & Filter)
```

[Разбор связанной реализации](symbols-0162.md#sym-161140)

<a id="sym-161167"></a>

## FSourceFilterManager::RegisterTickFunctions

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterManager.h, строка 87 · prototype

```
void FSourceFilterManager::RegisterTickFunctions()
```

[Разбор связанной реализации](symbols-0162.md#sym-161135)

Комментарий исходника

```
Tick functions used to kick-off the individual (async) tasks
```

<a id="sym-161168"></a>

## FSourceFilterManager::UnregisterTickFunctions

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterManager.h, строка 88 · prototype

```
void FSourceFilterManager::UnregisterTickFunctions()
```

[Разбор связанной реализации](symbols-0162.md#sym-161136)

<a id="sym-161169"></a>

## FSourceFilterManager::FFilterTraceScopeLock::FFilterTraceScopeLock

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterManager.h, строка 143 · prototype

```
FSourceFilterManager::FFilterTraceScopeLock::FFilterTraceScopeLock()
```

[Разбор связанной реализации](symbols-0162.md#sym-161141)

<a id="sym-161170"></a>

## FSourceFilterManager::FFilterTraceScopeLock::~FFilterTraceScopeLock

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterManager.h, строка 144 · prototype

```
FSourceFilterManager::FFilterTraceScopeLock::~FFilterTraceScopeLock()
```

[Разбор связанной реализации](symbols-0162.md#sym-161142)

<a id="sym-161171"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterPresets.cpp, строка 33 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(SourceFilterPresets,Display,Display)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-161172"></a>

## FSourceFilterPresets::ListAvailablePresets

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterPresets.cpp, строка 35 · function

```
void FSourceFilterPresets::ListAvailablePresets()
```

AST · строки 35–45

```
37 Объявляет — TArray<FAssetData> PresetAssetData;
38 Вызывает GetPresets(PresetAssetData)
40 Цикл — for (int32 AssetDataIndex = 0; AssetDataIndex < PresetAssetData.Num(); ++AssetDataIndex)
42   Объявляет — const FAssetData& AssetData = PresetAssetData[AssetDataIndex];
43   Вызывает UE_LOGF(SourceFilterPresets, Display, "[%i]: %ls\n", AssetDataIndex, *AssetData.GetExportTextName())
```

<a id="sym-161173"></a>

## FSourceFilterPresets::GetPresets

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterPresets.cpp, строка 47 · function

```
void FSourceFilterPresets::GetPresets(TArray<FAssetData> & InOutPresetAssetData)
```

AST · строки 47–52

```
49 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
50 Объявляет — TMultiMap<FName, FString> TagValues = { { FBlueprintTags::NativeParentClassPath, FObjectPropertyBase::GetExportPath(USourceFilterCollection::StaticClass()) } };
51 Вызывает AssetRegistryModule.Get().GetAssetsByClass(USourceFilterCollection::StaticClass()->GetClassPathName(), InOutPresetAssetData)
```

<a id="sym-161174"></a>

## FSourceFilterPresets::LoadPreset

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterPresets.cpp, строка 54 · function

```
void FSourceFilterPresets::LoadPreset(const FSoftObjectPath & PresetPath)
```

AST · строки 54–67

```
56 Если (USourceFilterCollection* Preset = Cast<USourceFilterCollection>(PresetPath.TryLoad()))
58   Вызывает FTraceSourceFiltering::Get().GetFilterCollection()->CopyData(Preset)
60   Вызывает UE_LOGF(SourceFilterPresets, Display, "Loaded Trace Source Filter preset: %ls\n", *PresetPath.ToString())
62 Иначе
65   Вызывает UE_LOGF(SourceFilterPresets, Display, "Failed to find preset: %ls\n", *PresetPath.ToString())
```

<a id="sym-161175"></a>

## FSourceFilterPresets::LoadPresetCommand

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterPresets.cpp, строка 69 · function

```
void FSourceFilterPresets::LoadPresetCommand(const TArray<FString> & Arguments)
```

AST · строки 69–107

```
72 Если (Arguments.Num() == 1)
74   Объявляет — int32 Index = 0;
75   Если (LexTryParseString(Index, *Arguments[0]))
77     Объявляет — TArray<FAssetData> PresetAssetData;
78     Вызывает GetPresets(PresetAssetData)
81     Если (PresetAssetData.IsValidIndex(Index))
83       Вызывает LoadPreset(PresetAssetData[Index].GetObjectPathString())
85     Иначе
87       Вызывает UE_LOGF(SourceFilterPresets, Display, "Invalid preset index\n")
88       Вызывает ListAvailablePresets()
91   Иначе
93     Объявляет — FSoftObjectPath Path(Arguments[0]);
94     Если (Path.IsValid())
96       Вызывает LoadPreset(Path)
100 Иначе
102   Вызывает UE_LOGF(SourceFilterPresets, Display, "Expecting a single argument:\n" "Integer: index of preset within Trace.ListPresets output\n" "or\n" "String: path to UTraceFilterCollection object\n")
```

<a id="sym-161176"></a>

## FSourceFilterPresets::GetPresets

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterPresets.h, строка 14 · prototype

```
void FSourceFilterPresets::GetPresets(TArray<FAssetData> & InOutPresetAssetData)
```

[Разбор связанной реализации](symbols-0162.md#sym-161173)

Комментарий исходника

```
Return array of FAssetData entries representing load-able filter presets
```

<a id="sym-161177"></a>

## FSourceFilterPresets::LoadPreset

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterPresets.h, строка 17 · prototype

```
void FSourceFilterPresets::LoadPreset(const FSoftObjectPath & PresetPath)
```

[Разбор связанной реализации](symbols-0162.md#sym-161174)

Комментарий исходника

```
Loading and replacing the current filtering state with a preset
```

<a id="sym-161178"></a>

## FSourceFilterPresets::ListAvailablePresets

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterPresets.h, строка 20 · prototype

```
void FSourceFilterPresets::ListAvailablePresets()
```

[Разбор связанной реализации](symbols-0162.md#sym-161172)

Комментарий исходника

```
Logs all available filter preset paths
```

<a id="sym-161179"></a>

## FSourceFilterPresets::LoadPresetCommand

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterPresets.h, строка 22 · prototype

```
void FSourceFilterPresets::LoadPresetCommand(const TArray<FString> & Arguments)
```

[Разбор связанной реализации](symbols-0162.md#sym-161175)

Комментарий исходника

```
Console command functionality for loading a preset my path or index (relative to GetPresets())
```

<a id="sym-161180"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterSetup.cpp, строка 16 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(SourceFilterSetup,Display,Display)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-161181"></a>

## FSourceFilterSetup::GetFilterSetup

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterSetup.cpp, строка 18 · function

```
FSourceFilterSetup & FSourceFilterSetup::GetFilterSetup()
```

Границы Ctags · строки 18–22

```
20 Объявляет — static FSourceFilterSetup FilterSetup;
21 Возвращает FilterSetup
```

<a id="sym-161182"></a>

## FSourceFilterSetup::OnSourceFiltersUpdated

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterSetup.cpp, строка 24 · function

```
void FSourceFilterSetup::OnSourceFiltersUpdated()
```

AST · строки 24–40

```
27 Вызывает Reset()
30 Объявляет — const TArray<UDataSourceFilter*>& TopLevelFilters = FilterCollection->GetFilters();
32 Если (TopLevelFilters.Num())
34   Вызывает SetupUserFilters(TopLevelFilters, FilterSettings->bOutputOptimizedFilterState)
37 Записывает в ActorClassFilters значение FilterCollection->GetClassFilters()
39 Вызывает FilterSetupUpdated.Broadcast()
```

<a id="sym-161183"></a>

## FSourceFilterSetup::FSourceFilterSetup

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterSetup.cpp, строка 43 · function

```
FSourceFilterSetup::FSourceFilterSetup()
```

AST · строки 43–53

```
45 Записывает в FilterCollection значение FTraceSourceFiltering::Get().GetFilterCollection()
46 Записывает в FilterSettings значение FTraceSourceFiltering::Get().GetSettings()
48 Вызывает OnSourceFiltersUpdated()
50 Вызывает FilterCollection->GetSourceFiltersUpdated().AddRaw(this, &FSourceFilterSetup::OnSourceFiltersUpdated)
52 Вызывает FCoreDelegates::OnPreExit.AddRaw(this, &FSourceFilterSetup::ShutdownOnPreExit)
```

<a id="sym-161184"></a>

## FSourceFilterSetup::~FSourceFilterSetup

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterSetup.cpp, строка 55 · function

```
FSourceFilterSetup::~FSourceFilterSetup()
```

Передаёт управление FCoreDelegates::OnPreExit.RemoveAll с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 55–58

```
57 Вызывает FCoreDelegates::OnPreExit.RemoveAll(this)
```

<a id="sym-161185"></a>

## FSourceFilterSetup::ShutdownOnPreExit

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterSetup.cpp, строка 60 · function

```
void FSourceFilterSetup::ShutdownOnPreExit()
```

AST · строки 60–63

```
62 Вызывает FilterCollection->GetSourceFiltersUpdated().RemoveAll(this)
```

<a id="sym-161186"></a>

## FSourceFilterSetup::Reset

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterSetup.cpp, строка 65 · function

```
void FSourceFilterSetup::Reset()
```

AST · строки 65–79

```
67 Записывает в bContainsGameThreadFilters значение false
68 Записывает в bContainsNonGameThreadFilters значение false
69 Записывает в bContainsAnyFilters значение false
70 Записывает в bContainsAnySpawnOnlyFilters значение false
72 Вызывает OnSpawnFilterSetDiscards.Empty()
73 Вызывает OnSpawnFilterSetPass.Empty()
75 Вызывает OnSpawnFilters.Empty()
77 Записывает в TotalNumEntries значение 0
78 Записывает в TotalIntervalEntries значение 0
```

<a id="sym-161187"></a>

## FSourceFilterSetup::SetupUserFilters

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterSetup.cpp, строка 81 · function

```
void FSourceFilterSetup::SetupUserFilters(const TArray<UDataSourceFilter * > & Filters,bool bOutputState)
```

AST · строки 81–144

```
84 Записывает в RootSet значение FFilterSet()
86 Записывает в RootSet.Mode значение EFilterSetMode::OR
87 Записывает в RootSet.bInitialPassingValue значение false
89 Записывает в RootSet.FilterSetHash значение 0
91 Записывает в RootSet.ResultOffset значение TotalNumEntries++
94 Объявляет — bool bResultValue = true;
97 Перебор — for (const UDataSourceFilter* Filter : Filters)
99   Вызывает ProcessFilterRecursively(Filter, RootSet, bResultValue)
102 Если (bOutputState)
104   Объявляет — FString OutputString;
105   Вызывает OutputFilterSetState(RootSet, OutputString)
106   Вызывает UE_LOGF(SourceFilterSetup, Display, "Before optimization:\n%ls", *OutputString)
109 Вызывает OptimizeFiltersInSet(RootSet)
111 Если (bOutputState)
113   Объявляет — FString OutputString;
114   Вызывает OutputFilterSetState(RootSet, OutputString)
115   Вызывает UE_LOGF(SourceFilterSetup, Display, "After optimization:\n%ls", *OutputString)
118 Если (bContainsAnySpawnOnlyFilters)
121   Перебор — for (const TPair<uint32, FHashSet>& RejectFilterSetHashes : OnSpawnFilterSetDiscards)
123     Если (RejectFilterSetHashes.Value.Contains(0))
126       Если (OnSpawnFilters.Num() == 1 && !bContainsGameThreadFilters && !bContainsNonGameThreadFilters)
128         Записывает в GetSpawnFilter(RejectFilterSetHashes.Key).bEarlyOutDiscard значение 1
133   Перебор — for (const TPair<uint32, FHashSet>& PassFilterSetHashes : OnSpawnFilterSetPass)
135     Если (PassFilterSetHashes.Value.Contains(0))
137       Если (OnSpawnFilters.Num() == 1 && !bContainsGameThreadFilters && !bContainsNonGameThreadFilters)
139         Записывает в GetSpawnFilter(PassFilterSetHashes.Key).bEarlyOutPass значение 1
```

<a id="sym-161188"></a>

## FSourceFilterSetup::ProcessFilterRecursively

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterSetup.cpp, строка 146 · function

```
void FSourceFilterSetup::ProcessFilterRecursively(const UDataSourceFilter * InFilter,FFilterSet & InOutFilterSet,bool bResultValue)
```

AST · строки 146–223

```
149 Если (InFilter->IsEnabled())
151   Объявляет — const bool bParentSetHasANDOperation = InOutFilterSet.Mode == EFilterSetMode::AND;
154   Если (const UDataSourceFilterSet* FilterSet = Cast<UDataSourceFilterSet>(InFilter))
157     Объявляет — bool bSetResultValue = bResultValue;
160     Если (FilterSet->GetFilterSetMode() == EFilterSetMode::NOT)
162       Записывает в bSetResultValue значение !bSetResultValue
165     Объявляет — const EFilterSetMode FilterSetOperation = FilterSet->GetFilterSetMode();
166     Объявляет — const bool bSetHasANDOperation = FilterSetOperation == EFilterSetMode::AND;
169     Объявляет — const bool bMatchingSetOperations = bParentSetHasANDOperation == bSetHasANDOperation;
171     Объявляет — const uint32 NumEnabledFilters = Algo::Accumulate(FilterSet->Filters, 0, [](uint32 Value, auto& Filter) { return (Value + !!Filter->IsEnabled()); });
177     Объявляет — const bool bSingleContainedFilterSet = NumEnabledFilters == 1;
178     Если (bMatchingSetOperations || bSingleContainedFilterSet)
180       Перебор — for (const UDataSourceFilter* ChildFilter : FilterSet->Filters)
182         Вызывает ProcessFilterRecursively(ChildFilter, InOutFilterSet, bSetResultValue)
185     Иначе
188       Объявляет — FFilterSet& ChildSet = InOutFilterSet.ChildFilterSets.AddDefaulted_GetRef();
189       Записывает в ChildSet.Mode значение FilterSetOperation
190       Записывает в ChildSet.FilterSetHash значение GetTypeHash(FilterSet)
191       Записывает в ChildSet.bInitialPassingValue значение DetermineDefaultPassingValueForSet(FilterSet)
193       Записывает в ChildSet.ResultOffset значение TotalNumEntries++
196       Перебор — for (const UDataSourceFilter* ChildFilter : FilterSet->Filters)
198         Вызывает ProcessFilterRecursively(ChildFilter, ChildSet, bSetResultValue)
201       Обновляет InOutFilterSet.bContainsAsyncFilter операцией |= с ChildSet.bContainsAsyncFilter
202       Обновляет InOutFilterSet.bContainsGameThreadFilter операцией |= с ChildSet.bContainsGameThreadFilter
205   Иначе
207     Объявляет — const bool bSpawnOnlyFilter = InFilter->Configuration.bOnlyApplyDuringActorSpawn;
208     Объявляет — const bool bGameThreadFilter = !InFilter->Configuration.bCanRunAsynchronously;
211     Обновляет bContainsGameThreadFilters операцией |= с (bGameThreadFilter && !bSpawnOnlyFilter)
212     Обновляет bContainsNonGameThreadFilters операцией |= с (!bGameThreadFilter && !bSpawnOnlyFilter)
213     Обновляет bContainsAnySpawnOnlyFilters операцией |= с bSpawnOnlyFilter
214     Записывает в bContainsAnyFilters значение true
216     Вызывает AddFilterToSet(InOutFilterSet, InFilter, bResultValue)
217     Если (bSpawnOnlyFilter)
219       Вызывает OnSpawnFilters.Add(InOutFilterSet.FilterEntries.Last())
```

<a id="sym-161189"></a>

## FSourceFilterSetup::ProcessFilterRecursively::__anon054e68340102

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterSetup.cpp, строка 172 · function

```
FSourceFilterSetup::ProcessFilterRecursively::__anon054e68340102(uint32 Value, auto& Filter)
```

Лямбда AST · строки 172–174

```
171 Захват лямбды — []
173 Возвращает (Value + !!Filter->IsEnabled())
```

<a id="sym-161190"></a>

## FSourceFilterSetup::DetermineDefaultPassingValueForSet

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterSetup.cpp, строка 225 · function

```
bool FSourceFilterSetup::DetermineDefaultPassingValueForSet(const UDataSourceFilterSet * FilterSet)
```

AST · строки 225–243

```
227 Если (FilterSet->Filters.Num() == 0)
229   Возвращает true
232 Выбор ветви — switch (FilterSet->Mode)
234   Ветка EFilterSetMode::OR
235     Возвращает false
236   Ветка EFilterSetMode::AND
237     Возвращает true
238   Ветка EFilterSetMode::NOT
239     Возвращает true
240   Ветка default
241     Возвращает false
```

<a id="sym-161191"></a>

## FSourceFilterSetup::OutputFilterSetState

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterSetup.cpp, строка 245 · function

```
void FSourceFilterSetup::OutputFilterSetState(const FFilterSet & FilterSet,FString & OutputString,int32 Depth)
```

AST · строки 245–284

```
247 Объявляет — const UEnum* FilterModeEnum = FindObject<UEnum>(nullptr, TEXT("/Script/SourceFilteringCore.EFilterSetMode"));
249 Объявляет — FString NewLineValue = TEXT("\n");
250 Объявляет — FString TabValue = TEXT("\t");
251 Цикл — for (int32 i = 0; i < Depth; ++i)
253   Обновляет NewLineValue операцией += с TEXT("\t")
254   Обновляет TabValue операцией += с TEXT("\t")
257 Обновляет OutputString операцией += с NewLineValue
259 Обновляет OutputString операцией += с TEXT("Filter Set - ")
260 Обновляет OutputString операцией += с FilterModeEnum->GetNameStringByValue((int64)FilterSet.Mode)
261 Обновляет OutputString операцией += с NewLineValue
263 Цикл — for (int32 FilterIndex = 0; FilterIndex < FilterSet.FilterEntries.Num(); ++FilterIndex)
265   Объявляет — const FFilter& FilterEntry = FilterSet.FilterEntries[FilterIndex];
266   Объявляет — const UDataSourceFilter* Filter = FilterEntry.Filter;
268   Обновляет OutputString операцией += с TabValue
269   Объявляет — FText Display;
270   Вызывает Filter->Execute_GetDisplayText(Filter, Display)
271   Если (!FilterEntry.bExpectedValue)
272     Обновляет OutputString операцией += с TEXT("!")
274   Обновляет OutputString операцией += с Display.ToString()
275   Обновляет OutputString операцией += с NewLineValue
278 Перебор — for (const FFilterSet& ChildFilterSet : FilterSet.ChildFilterSets)
280   Вызывает OutputFilterSetState(ChildFilterSet, OutputString, Depth + 1)
283 Обновляет OutputString операцией += с NewLineValue
```

<a id="sym-161192"></a>

## FSourceFilterSetup::GetSpawnFilter

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterSetup.cpp, строка 286 · function

```
FFilter & FSourceFilterSetup::GetSpawnFilter(uint32 FilterHash)
```

Границы Ctags · строки 286–295

```
288 Объявляет — FFilter* Filter = OnSpawnFilters.FindByPredicate([FilterHash](FFilter& Entry) { return Entry.FilterHash == FilterHash; });
292 Вызывает check(Filter)
294 Возвращает *Filter
```

<a id="sym-161193"></a>

## FSourceFilterSetup::GetSpawnFilter::__anon054e68340202

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterSetup.cpp, строка 289 · function

```
FSourceFilterSetup::GetSpawnFilter::__anon054e68340202(FFilter& Entry)
```

Лямбда AST · строки 289–291

```
288 Захват лямбды — [FilterHash]
290 Возвращает Entry.FilterHash == FilterHash
```

<a id="sym-161194"></a>

## FSourceFilterSetup::OptimizeFiltersInSet

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterSetup.cpp, строка 297 · function

```
FSourceFilterSetup::FOptimizationResult FSourceFilterSetup::OptimizeFiltersInSet(FFilterSet & FilterSet)
```

AST · строки 297–432

```
301 Объявляет — FOptimizationResult Result;
303 Объявляет — int32 TotalCost = 0;
305 Операция — struct FSortStruct { int32 Index; FOptimizationResult Result; }
310 Объявляет — TArray<FSortStruct> ChildFiltersCosts;
312 Объявляет — auto GetApproximatedFilterCosts = [](const FFilter& Filter) -> int32 { return Filter.bOnSpawnOnly ? 0 : (Filter.bNative ? 1 : 8); };
318 Вызывает FilterSet.FilterEntries.Sort([GetApproximatedFilterCosts](const FFilter& FilterA, const FFilter& FilterB) { return GetApproximatedFilterCosts(FilterA) < GetApproximatedFilterCosts(FilterB); })
324 Перебор — for (const FFilter& Entry : FilterSet.FilterEntries)
326   Обновляет TotalCost операцией += с GetApproximatedFilterCosts(Entry)
330 Вызывает ChildFiltersCosts.SetNumZeroed(FilterSet.ChildFilterSets.Num())
331 Цикл — for (int32 ChildFilterSetIndex = 0; ChildFilterSetIndex < FilterSet.ChildFilterSets.Num(); ++ChildFilterSetIndex)
333   Объявляет — FFilterSet& ChildSet = FilterSet.ChildFilterSets[ChildFilterSetIndex];
334   Записывает в ChildFiltersCosts[ChildFilterSetIndex].Result значение OptimizeFiltersInSet(ChildSet)
335   Записывает в ChildFiltersCosts[ChildFilterSetIndex].Index значение ChildFilterSetIndex
339 Вызывает ChildFiltersCosts.Sort([](const FSortStruct& SetA, const FSortStruct& SetB) { return SetA.Result.TotalCost < SetB.Result.TotalCost; })
345 Объявляет — TArray<FFilterSet> SortedChildSets;
346 Цикл — for (int32 ChildFilterSetIndex = 0; ChildFilterSetIndex < FilterSet.ChildFilterSets.Num(); ++ChildFilterSetIndex)
348   Вызывает SortedChildSets.Add(FilterSet.ChildFilterSets[ChildFiltersCosts[ChildFilterSetIndex].Index])
352 Записывает в FilterSet.ChildFilterSets значение SortedChildSets
355 Объявляет — const int32 NumSpawnFilters = Algo::Accumulate(FilterSet.FilterEntries, 0, [](int32 Value, const FFilter& Entry) { Value += Entry.bOnSpawnOnly ? 1 : 0; return Value; });
361 Объявляет — const bool bFilterSetHasANDOperation = FilterSet.Mode == EFilterSetMode::AND;
364 Если (NumSpawnFilters)
367   Объявляет — const bool bSingleFilterSet = FilterSet.FilterEntries.Num() == 1;
370   Объявляет — const bool bCanEarlyOutOnPass = !bFilterSetHasANDOperation || bSingleFilterSet;
373   Объявляет — const bool bCanDiscardOnFail = bFilterSetHasANDOperation || bSingleFilterSet;
375   Если (bCanEarlyOutOnPass || bCanDiscardOnFail)
377     Перебор — for (const FFilter& Entry : FilterSet.FilterEntries)
379       Если (Entry.bOnSpawnOnly)
381         Если (bCanEarlyOutOnPass)
383           Вызывает OnSpawnFilterSetPass.FindOrAdd(Entry.FilterHash).Add(FilterSet.FilterSetHash)
386         Если (bCanDiscardOnFail)
388           Вызывает OnSpawnFilterSetDiscards.FindOrAdd(Entry.FilterHash).Add(FilterSet.FilterSetHash)
392         Вызывает Result.OnSpawnFilterHashes.Add(Entry.FilterHash)
399 Цикл — for (int32 ChildFilterSetIndex = 0; ChildFilterSetIndex < FilterSet.ChildFilterSets.Num(); ++ChildFilterSetIndex)
402   Объявляет — const bool bCanEarlyOutSetOnPass = (!bFilterSetHasANDOperation || (FilterSet.ChildFilterSets.Num() == 1 && FilterSet.FilterEntries.Num() == 0));
405   Объявляет — const bool bCanDiscardSetOnFail = ((bFilterSetHasANDOperation && FilterSet.ChildFilterSets.Num() > 1) || (FilterSet.ChildFilterSets.Num() == 1 && FilterSet.FilterEntries.Num() == 0));
407   Объявляет — const uint32 ChildSetHash = FilterSet.ChildFilterSets[ChildFilterSetIndex].FilterSetHash;
409   Объявляет — const FOptimizationResult& OptimizeResult = ChildFiltersCosts[ChildFilterSetIndex].Result;
410   Перебор — for (const uint32& ChildEntryHash : OptimizeResult.OnSpawnFilterHashes)
413     Объявляет — const bool bChildSetCanBePassed = OnSpawnFilterSetPass.Contains(ChildEntryHash) && OnSpawnFilterSetPass.FindChecked(ChildEntryHash).Contains(ChildSetHash);
414     Если (bCanEarlyOutSetOnPass && bChildSetCanBePassed)
416       Вызывает OnSpawnFilterSetPass.FindOrAdd(ChildEntryHash).Add(FilterSet.FilterSetHash)
417       Вызывает Result.OnSpawnFilterHashes.Add(ChildEntryHash)
420     Объявляет — const bool bChildSetCanEarlyOut = (!bFilterSetHasANDOperation || (OnSpawnFilterSetDiscards.Contains(ChildEntryHash) && OnSpawnFilterSetDiscards.FindChecked(ChildEntryHash).Contains(ChildSetHash)));
421     Если (bCanDiscardSetOnFail && bChildSetCanEarlyOut)
423       Вызывает OnSpawnFilterSetDiscards.FindOrAdd(ChildEntryHash).Add(FilterSet.FilterSetHash)
424       Вызывает Result.OnSpawnFilterHashes.Add(ChildEntryHash)
429 Записывает в Result.NumSpawnFilters значение NumSpawnFilters
430 Записывает в Result.TotalCost значение TotalCost
431 Возвращает Result
```

<a id="sym-161195"></a>

## FSourceFilterSetup::OptimizeFiltersInSet::__anon054e68340302

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterSetup.cpp, строка 313 · function

```
int32 FSourceFilterSetup::OptimizeFiltersInSet::__anon054e68340302(const FFilter& Filter)
```

Лямбда AST · строки 313–315

```
312 Захват лямбды — []
314 Возвращает Filter.bOnSpawnOnly ? 0 : (Filter.bNative ? 1 : 8)
```

<a id="sym-161196"></a>

## FSourceFilterSetup::OptimizeFiltersInSet::__anon054e68340402

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterSetup.cpp, строка 319 · function

```
FSourceFilterSetup::OptimizeFiltersInSet::__anon054e68340402(const FFilter& FilterA, const FFilter& FilterB)
```

Лямбда AST · строки 319–321

```
318 Захват лямбды — [GetApproximatedFilterCosts]
320 Возвращает GetApproximatedFilterCosts(FilterA) < GetApproximatedFilterCosts(FilterB)
```

<a id="sym-161197"></a>

## FSourceFilterSetup::OptimizeFiltersInSet::__anon054e68340502

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterSetup.cpp, строка 340 · function

```
FSourceFilterSetup::OptimizeFiltersInSet::__anon054e68340502(const FSortStruct& SetA, const FSortStruct& SetB)
```

Лямбда AST · строки 340–342

```
339 Захват лямбды — []
341 Возвращает SetA.Result.TotalCost < SetB.Result.TotalCost
```

<a id="sym-161198"></a>

## FSourceFilterSetup::OptimizeFiltersInSet::__anon054e68340602

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterSetup.cpp, строка 356 · function

```
FSourceFilterSetup::OptimizeFiltersInSet::__anon054e68340602(int32 Value, const FFilter& Entry)
```

Лямбда AST · строки 356–359

```
355 Захват лямбды — []
357 Обновляет Value операцией += с Entry.bOnSpawnOnly ? 1 : 0
358 Возвращает Value
```

<a id="sym-161199"></a>

## FSourceFilterSetup::PopulatePerWorldData

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterSetup.cpp, строка 434 · function

```
void FSourceFilterSetup::PopulatePerWorldData(FPerWorldData & InData)
```

AST · строки 434–438

```
436 Вызывает InData.IntervalFilterFrames.SetNumZeroed(TotalIntervalEntries)
437 Вызывает InData.IntervalFilterShouldTick.SetNumZeroed(TotalIntervalEntries)
```

<a id="sym-161200"></a>

## FSourceFilterSetup::AddFilterToSet

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterSetup.cpp, строка 440 · function

```
void FSourceFilterSetup::AddFilterToSet(FFilterSet & FilterSet,const UDataSourceFilter * Filter,bool bExpectedResult)
```

AST · строки 440–468

```
442 Объявляет — FFilter& Entry = FilterSet.FilterEntries.AddDefaulted_GetRef();
444 Записывает в Entry.Filter значение Filter
445 Записывает в Entry.FilterHash значение GetTypeHash(Filter)
446 Записывает в Entry.bExpectedValue значение bExpectedResult
447 Записывает в Entry.bNative значение Filter->GetClass()->HasAnyClassFlags(CLASS_Native)
448 Записывает в Entry.bOnSpawnOnly значение Filter->Configuration.bOnlyApplyDuringActorSpawn
449 Записывает в Entry.bCanRunAsynchronously значение Filter->Configuration.bCanRunAsynchronously
450 Записывает в Entry.TickInterval значение Filter->Configuration.FilterApplyingTickInterval
451 Записывает в Entry.FilterSetHash значение FilterSet.FilterSetHash
454 Записывает в Entry.bEarlyOutPass значение FilterSet.Mode == EFilterSetMode::OR || FilterSet.Mode == EFilterSetMode::NOT
456 Записывает в Entry.bEarlyOutDiscard значение FilterSet.Mode == EFilterSetMode::AND
459 Обновляет FilterSet.bContainsAsyncFilter операцией |= с Entry.bCanRunAsynchronously
460 Обновляет FilterSet.bContainsGameThreadFilter операцией |= с !Entry.bCanRunAsynchronously
462 Записывает в Entry.ResultOffset значение TotalNumEntries++
464 Если (Entry.TickInterval > 1)
466   Записывает в Entry.TickFrameOffset значение TotalIntervalEntries++
```

<a id="sym-161201"></a>

## FSourceFilterSetup::GetFilterSetup

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterSetup.h, строка 32 · prototype

```
FSourceFilterSetup & FSourceFilterSetup::GetFilterSetup()
```

[Разбор связанной реализации](symbols-0162.md#sym-161181)

Комментарий исходника

```
Get singleton filter setup instance
```

<a id="sym-161202"></a>

## FSourceFilterSetup::GetFilterSetupUpdated

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterSetup.h, строка 35 · function

```
FSimpleMulticastDelegate & FSourceFilterSetup::GetFilterSetupUpdated()
```

Границы Ctags · строки 35–35

```
35 Возвращает FilterSetupUpdated
```

<a id="sym-161203"></a>

## FSourceFilterSetup::PopulatePerWorldData

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterSetup.h, строка 38 · prototype

```
void FSourceFilterSetup::PopulatePerWorldData(FPerWorldData & InData)
```

[Разбор связанной реализации](symbols-0162.md#sym-161199)

Комментарий исходника

```
Populates per-world data based upon the current setup
```

<a id="sym-161204"></a>

## FSourceFilterSetup::GetRootSet

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterSetup.h, строка 41 · function

```
const FFilterSet & FSourceFilterSetup::GetRootSet() const
```

Границы Ctags · строки 41–41

```
41 Возвращает RootSet
```

<a id="sym-161205"></a>

## FSourceFilterSetup::GetSpawnFilters

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterSetup.h, строка 43 · function

```
const TArray<FFilter> & FSourceFilterSetup::GetSpawnFilters() const
```

Границы Ctags · строки 43–43

```
43 Возвращает OnSpawnFilters
```

<a id="sym-161206"></a>

## FSourceFilterSetup::GetActorFilters

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterSetup.h, строка 45 · function

```
const TArray<FActorClassFilter> & FSourceFilterSetup::GetActorFilters() const
```

Границы Ctags · строки 45–45

```
45 Возвращает ActorClassFilters
```

<a id="sym-161207"></a>

## FSourceFilterSetup::GetSpawnFilterDiscardableSets

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterSetup.h, строка 48 · function

```
FHashSet FSourceFilterSetup::GetSpawnFilterDiscardableSets(const FFilter & SpawnFilter)
```

AST · строки 48–52

```
50 Объявляет — const FHashSet* DiscardHashes = OnSpawnFilterSetDiscards.Find(SpawnFilter.FilterHash);
51 Возвращает DiscardHashes ? *DiscardHashes : FHashSet()
```

<a id="sym-161208"></a>

## FSourceFilterSetup::GetSpawnFilterSkippableSets

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterSetup.h, строка 55 · function

```
FHashSet FSourceFilterSetup::GetSpawnFilterSkippableSets(const FFilter & SpawnFilter)
```

AST · строки 55–59

```
57 Объявляет — const FHashSet* DiscardHashes = OnSpawnFilterSetPass.Find(SpawnFilter.FilterHash);
58 Возвращает DiscardHashes ? *DiscardHashes : FHashSet()
```

<a id="sym-161209"></a>

## FSourceFilterSetup::RequiresApplyingFilters

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterSetup.h, строка 62 · function

```
bool FSourceFilterSetup::RequiresApplyingFilters() const
```

AST · строки 62–62

```
62 Возвращает bContainsGameThreadFilters || bContainsNonGameThreadFilters
```

<a id="sym-161210"></a>

## FSourceFilterSetup::HasAnyFilters

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterSetup.h, строка 64 · function

```
bool FSourceFilterSetup::HasAnyFilters() const
```

AST · строки 64–64

```
64 Возвращает bContainsAnyFilters
```

<a id="sym-161211"></a>

## FSourceFilterSetup::HasAnySpawnFilters

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterSetup.h, строка 66 · function

```
bool FSourceFilterSetup::HasAnySpawnFilters() const
```

AST · строки 66–66

```
66 Возвращает bContainsAnySpawnOnlyFilters
```

<a id="sym-161212"></a>

## FSourceFilterSetup::HasOnlySpawnFilters

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterSetup.h, строка 68 · function

```
bool FSourceFilterSetup::HasOnlySpawnFilters() const
```

AST · строки 68–68

```
68 Возвращает bContainsAnySpawnOnlyFilters && !bContainsGameThreadFilters && !bContainsNonGameThreadFilters
```

<a id="sym-161213"></a>

## FSourceFilterSetup::HasGameThreadFilters

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterSetup.h, строка 70 · function

```
bool FSourceFilterSetup::HasGameThreadFilters() const
```

AST · строки 70–70

```
70 Возвращает bContainsGameThreadFilters
```

<a id="sym-161214"></a>

## FSourceFilterSetup::HasAsyncFilters

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterSetup.h, строка 72 · function

```
bool FSourceFilterSetup::HasAsyncFilters() const
```

AST · строки 72–72

```
72 Возвращает bContainsNonGameThreadFilters
```

<a id="sym-161215"></a>

## FSourceFilterSetup::HasAnyClassFilters

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterSetup.h, строка 74 · function

```
bool FSourceFilterSetup::HasAnyClassFilters() const
```

AST · строки 74–74

```
74 Возвращает !!ActorClassFilters.Num()
```

<a id="sym-161216"></a>

## FSourceFilterSetup::NumFilterAndSetEntries

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterSetup.h, строка 77 · function

```
uint32 FSourceFilterSetup::NumFilterAndSetEntries() const
```

AST · строки 77–77

```
77 Возвращает TotalNumEntries
```

<a id="sym-161217"></a>

## FSourceFilterSetup::FSourceFilterSetup

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterSetup.h, строка 79 · prototype

```
FSourceFilterSetup::FSourceFilterSetup()
```

[Разбор связанной реализации](symbols-0162.md#sym-161183)

<a id="sym-161218"></a>

## FSourceFilterSetup::~FSourceFilterSetup

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterSetup.h, строка 80 · prototype

```
FSourceFilterSetup::~FSourceFilterSetup()
```

[Разбор связанной реализации](symbols-0162.md#sym-161184)

<a id="sym-161219"></a>

## FSourceFilterSetup::Reset

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterSetup.h, строка 83 · prototype

```
void FSourceFilterSetup::Reset()
```

[Разбор связанной реализации](symbols-0162.md#sym-161186)

Комментарий исходника

```
Resets any contained data
```

<a id="sym-161220"></a>

## FSourceFilterSetup::ShutdownOnPreExit

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterSetup.h, строка 86 · prototype

```
void FSourceFilterSetup::ShutdownOnPreExit()
```

[Разбор связанной реализации](symbols-0162.md#sym-161185)

Комментарий исходника

```
FCoreDelegates::OnPreExit shutdown callback
```

<a id="sym-161221"></a>

## FSourceFilterSetup::OnSourceFiltersUpdated

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterSetup.h, строка 89 · prototype

```
void FSourceFilterSetup::OnSourceFiltersUpdated()
```

[Разбор связанной реализации](symbols-0162.md#sym-161182)

Комментарий исходника

```
Callback registered with SourceFilterCollection
```

<a id="sym-161222"></a>

## FSourceFilterSetup::SetupUserFilters

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterSetup.h, строка 92 · prototype

```
void FSourceFilterSetup::SetupUserFilters(const TArray<UDataSourceFilter * > & Filters,bool bOutputState)
```

[Разбор связанной реализации](symbols-0162.md#sym-161187)

Комментарий исходника

```
Generated internal data according to provided filters
```

<a id="sym-161223"></a>

## FSourceFilterSetup::ProcessFilterRecursively

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterSetup.h, строка 93 · prototype

```
void FSourceFilterSetup::ProcessFilterRecursively(const UDataSourceFilter * InFilter,FFilterSet & InOutFilterSet,bool bResultValue)
```

[Разбор связанной реализации](symbols-0162.md#sym-161188)

<a id="sym-161224"></a>

## FSourceFilterSetup::AddFilterToSet

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterSetup.h, строка 94 · prototype

```
void FSourceFilterSetup::AddFilterToSet(FFilterSet & FilterSet,const UDataSourceFilter * Filter,bool bExpectedResult)
```

[Разбор связанной реализации](symbols-0162.md#sym-161200)

<a id="sym-161225"></a>

## FSourceFilterSetup::OptimizeFiltersInSet

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterSetup.h, строка 103 · prototype

```
FOptimizationResult FSourceFilterSetup::OptimizeFiltersInSet(FFilterSet & FilterSet)
```

[Разбор связанной реализации](symbols-0162.md#sym-161194)

Комментарий исходника

```
Used to optimize filtering setup, flattening filter sets where possible and reordering filter evaluation according to their estimated cost
```

<a id="sym-161226"></a>

## FSourceFilterSetup::GetSpawnFilter

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterSetup.h, строка 106 · prototype

```
FFilter & FSourceFilterSetup::GetSpawnFilter(uint32 FilterHash)
```

[Разбор связанной реализации](symbols-0162.md#sym-161192)

Комментарий исходника

```
Find spawn-only filter according to its hash
```

<a id="sym-161227"></a>

## FSourceFilterSetup::DetermineDefaultPassingValueForSet

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterSetup.h, строка 109 · prototype

```
bool FSourceFilterSetup::DetermineDefaultPassingValueForSet(const UDataSourceFilterSet * FilterSet)
```

[Разбор связанной реализации](symbols-0162.md#sym-161190)

Комментарий исходника

```
Determine what the expected boolean return value is when evaluating the filter set
```

<a id="sym-161228"></a>

## FSourceFilterSetup::OutputFilterSetState

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterSetup.h, строка 112 · prototype

```
void FSourceFilterSetup::OutputFilterSetState(const FFilterSet & FilterSet,FString & Output,int32 Depth=0)
```

[Разбор связанной реализации](symbols-0162.md#sym-161191)

Комментарий исходника

```
Recursively outputs the filtering state for the provided filter set
```

<a id="sym-161229"></a>

## UE_TRACE_EVENT_BEGIN

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterTrace.cpp, строка 22 · prototype

```
TraceSourceFiltersChannel UE_TRACE_EVENT_BEGIN(SourceFilters,FilterClass)
```

[Одноимённые определения макроса](macros.md#macro-1990)

<a id="sym-161230"></a>

## FSourceFilterTrace::OutputClass

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterTrace.cpp, строка 70 · function

```
void FSourceFilterTrace::OutputClass(const TSubclassOf<UDataSourceFilter> InClass)
```

AST · строки 70–102

```
72 Если (InClass == nullptr)
74   Завершает вызов без значения
78 Если (InClass->GetName().StartsWith(TEXT("SKEL_")) || InClass->GetName().StartsWith(TEXT("REINST_")))
80   Завершает вызов без значения
83 Если (InClass->HasAnyClassFlags(CLASS_Abstract | CLASS_HideDropDown | CLASS_Deprecated) && InClass != UEmptySourceFilter::StaticClass())
85   Завершает вызов без значения
88 Объявляет — UClass* Class = InClass.Get();
89 Вызывает TRACE_TYPE(Class)
91 Вызывает DataSourceFilterClasses.Add(Class->GetName(), Class)
93 Объявляет — const uint64 Identifier = TRACE_FILTER_IDENTIFIER(Class);
94 Если (!FilterClassIds.Contains(Class))
96   Вызывает FilterClassIds.Add(Class, Identifier)
97   Вызывает IDToFilterClass.Add(Identifier, Class)
99   Операция — UE_TRACE_LOG(SourceFilters, FilterClass, TraceSourceFiltersChannel) << FilterClass.ClassId(Identifier)
```

<a id="sym-161231"></a>

## FSourceFilterTrace::OutputInstance

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterTrace.cpp, строка 104 · function

```
void FSourceFilterTrace::OutputInstance(const UDataSourceFilter * InFilter)
```

AST · строки 104–127

```
106 Если (!FilterInstances.Contains(InFilter))
108   Вызывает TRACE_FILTER_CLASS(InFilter->GetClass())
110   Объявляет — const uint64 ClassId = TRACE_FILTER_IDENTIFIER(InFilter->GetClass());
111   Объявляет — const uint64 InstanceId = TRACE_FILTER_IDENTIFIER(InFilter);
112   Объявляет — const uint64 SetId = 0;
114   Вызывает FilterInstances.Add(InFilter)
115   Вызывает IDToFilter.Add(InstanceId, InFilter)
117   Объявляет — FText DisplayText;
118   Вызывает InFilter->Execute_GetDisplayText(InFilter, DisplayText)
119   Объявляет — FString DisplayString = DisplayText.ToString();
121   Операция — UE_TRACE_LOG(SourceFilters, FilterInstance, TraceSourceFiltersChannel) << FilterInstance.ClassId(ClassId) << FilterInstance.InstanceId(InstanceId) << FilterInstance.SetId(SetId) << FilterInstance.DisplayString(*DisplayString, DisplayString.Len())
```

<a id="sym-161232"></a>

## FSourceFilterTrace::OutputSet

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterTrace.cpp, строка 129 · function

```
void FSourceFilterTrace::OutputSet(const UDataSourceFilterSet * InFilterSet)
```

AST · строки 129–141

```
131 Если (InFilterSet)
133   Объявляет — const uint64 SetId = TRACE_FILTER_IDENTIFIER(InFilterSet);
135   Вызывает IDToFilter.Add(SetId, InFilterSet)
137   Операция — UE_TRACE_LOG(SourceFilters, FilterSet, TraceSourceFiltersChannel) << FilterSet.SetId(SetId) << FilterSet.Mode((uint8)InFilterSet->GetFilterSetMode())
```

<a id="sym-161233"></a>

## FSourceFilterTrace::OutputFilterOperation

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterTrace.cpp, строка 143 · function

```
void FSourceFilterTrace::OutputFilterOperation(const UDataSourceFilter * InFilter,ESourceActorFilterOperation Operation,uint64 Parameter)
```

AST · строки 143–150

```
145 Объявляет — const uint64 InstanceId = TRACE_FILTER_IDENTIFIER(InFilter);
146 Операция — UE_TRACE_LOG(SourceFilters, FilterOperation, TraceSourceFiltersChannel) << FilterOperation.InstanceId(InstanceId) << FilterOperation.Operation((uint8)Operation) << FilterOperation.Parameter(Parameter)
```

<a id="sym-161234"></a>

## FSourceFilterTrace::OutputFilterSettingsValue

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterTrace.cpp, строка 152 · function

```
void FSourceFilterTrace::OutputFilterSettingsValue(const FString & InPropertyName,const uint8 InValue)
```

AST · строки 152–157

```
154 Операция — UE_TRACE_LOG(SourceFilters, SetFilterSettingValue, TraceSourceFiltersChannel) << SetFilterSettingValue.Value(InValue) << SetFilterSettingValue.PropertyName(*InPropertyName, InPropertyName.Len())
```

<a id="sym-161235"></a>

## FSourceFilterTrace::OutputWorld

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterTrace.cpp, строка 159 · function

```
void FSourceFilterTrace::OutputWorld(const UWorld * InWorld)
```

AST · строки 159–184

```
161 Объявляет — const uint64 InstanceId = TRACE_FILTER_IDENTIFIER(InWorld);
163 Если (!IDsToWorldInstance.Contains(InstanceId))
165   Вызывает IDsToWorldInstance.Add(InstanceId, InWorld)
167   Объявляет — FString SendName;
168   Вызывает FTraceWorldFiltering::GetWorldDisplayString(InWorld, SendName)
170   Объявляет — const uint32 AttachmentSize = (SendName.Len() + 1) * sizeof(TCHAR);
171   Объявляет — auto WriteAttachment = [SendName, AttachmentSize](uint8* Out) { TCHAR* StringPtr = (TCHAR*)Out; FMemory::Memcpy(StringPtr, *SendName, AttachmentSize); StringPtr[AttachmentSize / sizeof(TCHAR) - 1] = '\0'; };
178   Операция — UE_TRACE_LOG(WorldSourceFilters, WorldInstance, TraceSourceFiltersChannel) << WorldInstance.InstanceId(InstanceId) << WorldInstance.Type((uint8)InWorld->WorldType) << WorldInstance.State(CAN_TRACE_OBJECT(InWorld) ? 1 : 0) << WorldInstance.SendName(*SendName, SendName.Len())
```

<a id="sym-161236"></a>

## FSourceFilterTrace::OutputWorld::__anon97cc3d720102

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterTrace.cpp, строка 172 · function

```
FSourceFilterTrace::OutputWorld::__anon97cc3d720102(uint8* Out)
```

Лямбда AST · строки 172–176

```
171 Захват лямбды — [SendName, AttachmentSize]
173 Объявляет — TCHAR* StringPtr = (TCHAR*)Out;
174 Вызывает FMemory::Memcpy(StringPtr, *SendName, AttachmentSize)
175 Записывает в StringPtr[AttachmentSize / sizeof(TCHAR) - 1] значение '\0'
```

<a id="sym-161237"></a>

## FSourceFilterTrace::OutputWorldOperation

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterTrace.cpp, строка 186 · function

```
void FSourceFilterTrace::OutputWorldOperation(const UWorld * InWorld,EWorldFilterOperation Operation,uint32 Parameter)
```

AST · строки 186–193

```
188 Объявляет — const uint64 InstanceId = TRACE_FILTER_IDENTIFIER(InWorld);
189 Операция — UE_TRACE_LOG(WorldSourceFilters, WorldOperation, TraceSourceFiltersChannel) << WorldOperation.InstanceId(InstanceId) << WorldOperation.Operation((uint8)Operation) << WorldOperation.Parameter(Parameter)
```

<a id="sym-161238"></a>

## RetrieveTypeById

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterTrace.cpp, строка 196 · function

```
T * RetrieveTypeById(uint64 Id,const TMap<uint64,FObjectKey> & Map)
```

AST · строки 196–205

```
198 Объявляет — T* Object = nullptr;
199 Если (const FObjectKey* ObjectKey = Map.Find(Id))
201   Записывает в Object значение Cast<T>(ObjectKey->ResolveObjectPtr())
204 Возвращает Object
```

<a id="sym-161239"></a>

## FSourceFilterTrace::RetrieveClassById

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterTrace.cpp, строка 207 · function

```
UClass * FSourceFilterTrace::RetrieveClassById(uint64 ClassId)
```

AST · строки 207–210

```
209 Возвращает RetrieveTypeById<UClass>(ClassId, IDToFilterClass)
```

<a id="sym-161240"></a>

## FSourceFilterTrace::RetrieveClassByName

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterTrace.cpp, строка 212 · function

```
UClass * FSourceFilterTrace::RetrieveClassByName(const FString & ClassName)
```

AST · строки 212–220

```
214 Объявляет — UClass* Class = nullptr;
215 Если (const FObjectKey* ObjectKeyPtr = DataSourceFilterClasses.Find(ClassName))
217   Записывает в Class значение Cast<UClass>(ObjectKeyPtr->ResolveObjectPtr())
219 Возвращает Class
```

<a id="sym-161241"></a>

## FSourceFilterTrace::RetrieveFilterbyId

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterTrace.cpp, строка 222 · function

```
UDataSourceFilter * FSourceFilterTrace::RetrieveFilterbyId(uint64 FilterId)
```

AST · строки 222–225

```
224 Возвращает RetrieveTypeById<UDataSourceFilter>(FilterId, IDToFilter)
```

<a id="sym-161242"></a>

## FSourceFilterTrace::RetrieveWorldById

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilterTrace.cpp, строка 227 · function

```
UWorld * FSourceFilterTrace::RetrieveWorldById(uint64 WorldId)
```

AST · строки 227–230

```
229 Возвращает RetrieveTypeById<UWorld>(WorldId, IDsToWorldInstance)
```

<a id="sym-161243"></a>

## FActorFilterAsyncTask::DoTask

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilteringAsyncTasks.cpp, строка 7 · function

```
void FActorFilterAsyncTask::DoTask(ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

AST · строки 7–20

```
9 Вызывает QUICK_SCOPE_CYCLE_COUNTER(FActorFilterAsyncTask)
10 Если (bRunAsAsync)
12   Вызывает check(!IsInGameThread() || IsRunningDedicatedServer())
13   Вызывает Manager->ApplyAsyncFilters()
15 Иначе
17   Вызывает check(IsInGameThread())
18   Вызывает Manager->ApplyGameThreadFilters()
```

<a id="sym-161244"></a>

## FActorFilterApplyAsyncTask::DoTask

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilteringAsyncTasks.cpp, строка 22 · function

```
void FActorFilterApplyAsyncTask::DoTask(ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

AST · строки 22–30

```
24 Вызывает check(!IsInGameThread() || IsRunningDedicatedServer())
25 Если (IsValidChecked(Manager->World) && !Manager->World->IsUnreachable())
27   Вызывает QUICK_SCOPE_CYCLE_COUNTER(FActorFilterApplyAsyncTask)
28   Вызывает Manager->ApplyFilterResults()
```

<a id="sym-161245"></a>

## FActorFilterDrawStateAsyncTask::DoTask

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilteringAsyncTasks.cpp, строка 32 · function

```
void FActorFilterDrawStateAsyncTask::DoTask(ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

AST · строки 32–40

```
34 Вызывает check(IsInGameThread() || IsRunningDedicatedServer())
35 Если (IsValidChecked(Manager->World) && !Manager->World->IsUnreachable())
37   Вызывает QUICK_SCOPE_CYCLE_COUNTER(FActorFilterDrawStateAsyncTask)
38   Вызывает Manager->DrawFilterResults()
```

<a id="sym-161246"></a>

## FActorFilterAsyncTask::FActorFilterAsyncTask

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilteringAsyncTasks.h, строка 15 · function

```
FActorFilterAsyncTask::FActorFilterAsyncTask(FSourceFilterManager * InManager,bool bShouldRunAsAsync)
```

AST · строки 15–15

```
15 Инициализирует — : Manager(InManager), bRunAsAsync(bShouldRunAsAsync)
15 Пустое тело функции.
```

<a id="sym-161247"></a>

## FActorFilterAsyncTask::GetStatId

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilteringAsyncTasks.h, строка 17 · function

```
TStatId FActorFilterAsyncTask::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FActorFilterAsyncTask, STATGROUP_TaskGraphTasks. Сам вызов записан как отдельная инструкция.

AST · строки 17–20

```
19 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FActorFilterAsyncTask, STATGROUP_TaskGraphTasks)
```

<a id="sym-161248"></a>

## FActorFilterAsyncTask::GetDesiredThread

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilteringAsyncTasks.h, строка 22 · function

```
ENamedThreads::Type FActorFilterAsyncTask::GetDesiredThread()
```

Выбирает возвращаемое выражение по условию bRunAsAsync. При истинном условии вычисляется ENamedThreads::AnyBackgroundHiPriTask, при ложном — ENamedThreads::GameThread.

AST · строки 22–25

```
24 Возвращает bRunAsAsync ? ENamedThreads::AnyBackgroundHiPriTask : ENamedThreads::GameThread
```

<a id="sym-161249"></a>

## FActorFilterAsyncTask::GetSubsequentsMode

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilteringAsyncTasks.h, строка 27 · function

```
ESubsequentsMode::Type FActorFilterAsyncTask::GetSubsequentsMode()
```

AST · строки 27–27

```
27 Возвращает ESubsequentsMode::TrackSubsequents
```

<a id="sym-161250"></a>

## FActorFilterAsyncTask::DoTask

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilteringAsyncTasks.h, строка 28 · prototype

```
void FActorFilterAsyncTask::DoTask(ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

[Разбор связанной реализации](symbols-0162.md#sym-161243)

<a id="sym-161251"></a>

## FActorFilterApplyAsyncTask::FActorFilterApplyAsyncTask

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilteringAsyncTasks.h, строка 36 · function

```
FActorFilterApplyAsyncTask::FActorFilterApplyAsyncTask(FSourceFilterManager * InManager)
```

AST · строки 36–36

```
36 Инициализирует — : Manager(InManager)
36 Пустое тело функции.
```

<a id="sym-161252"></a>

## FActorFilterApplyAsyncTask::GetStatId

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilteringAsyncTasks.h, строка 38 · function

```
TStatId FActorFilterApplyAsyncTask::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FActorFilterApplyAsyncTask, STATGROUP_TaskGraphTasks. Сам вызов записан как отдельная инструкция.

AST · строки 38–41

```
40 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FActorFilterApplyAsyncTask, STATGROUP_TaskGraphTasks)
```

<a id="sym-161253"></a>

## FActorFilterApplyAsyncTask::GetDesiredThread

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilteringAsyncTasks.h, строка 43 · function

```
ENamedThreads::Type FActorFilterApplyAsyncTask::GetDesiredThread()
```

AST · строки 43–46

```
45 Возвращает ENamedThreads::AnyBackgroundHiPriTask
```

<a id="sym-161254"></a>

## FActorFilterApplyAsyncTask::GetSubsequentsMode

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilteringAsyncTasks.h, строка 48 · function

```
ESubsequentsMode::Type FActorFilterApplyAsyncTask::GetSubsequentsMode()
```

AST · строки 48–48

```
48 Возвращает ESubsequentsMode::TrackSubsequents
```

<a id="sym-161255"></a>

## FActorFilterApplyAsyncTask::DoTask

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilteringAsyncTasks.h, строка 49 · prototype

```
void FActorFilterApplyAsyncTask::DoTask(ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

[Разбор связанной реализации](symbols-0162.md#sym-161244)

<a id="sym-161256"></a>

## FActorFilterDrawStateAsyncTask::FActorFilterDrawStateAsyncTask

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilteringAsyncTasks.h, строка 58 · function

```
FActorFilterDrawStateAsyncTask::FActorFilterDrawStateAsyncTask(FSourceFilterManager * InManager)
```

AST · строки 58–58

```
58 Инициализирует — : Manager(InManager)
58 Пустое тело функции.
```

<a id="sym-161257"></a>

## FActorFilterDrawStateAsyncTask::GetStatId

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilteringAsyncTasks.h, строка 60 · function

```
TStatId FActorFilterDrawStateAsyncTask::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FActorFilterDrawStateAsyncTask, STATGROUP_TaskGraphTasks. Сам вызов записан как отдельная инструкция.

AST · строки 60–63

```
62 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FActorFilterDrawStateAsyncTask, STATGROUP_TaskGraphTasks)
```

<a id="sym-161258"></a>

## FActorFilterDrawStateAsyncTask::GetDesiredThread

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilteringAsyncTasks.h, строка 65 · function

```
ENamedThreads::Type FActorFilterDrawStateAsyncTask::GetDesiredThread()
```

AST · строки 65–68

```
67 Возвращает ENamedThreads::GameThread
```

<a id="sym-161259"></a>

## FActorFilterDrawStateAsyncTask::GetSubsequentsMode

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilteringAsyncTasks.h, строка 70 · function

```
ESubsequentsMode::Type FActorFilterDrawStateAsyncTask::GetSubsequentsMode()
```

AST · строки 70–70

```
70 Возвращает ESubsequentsMode::TrackSubsequents
```

<a id="sym-161260"></a>

## FActorFilterDrawStateAsyncTask::DoTask

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilteringAsyncTasks.h, строка 71 · prototype

```
void FActorFilterDrawStateAsyncTask::DoTask(ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

[Разбор связанной реализации](symbols-0162.md#sym-161245)

<a id="sym-161261"></a>

## FSourceFilteringTickFunction::ExecuteTick

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilteringTickFunction.cpp, строка 9 · function

```
void FSourceFilteringTickFunction::ExecuteTick(float DeltaTime,ELevelTick TickType,ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

AST · строки 9–25

```
11 Вызывает check(CurrentThread == ENamedThreads::GameThread)
13 Если (TickGroup == ETickingGroup::TG_PrePhysics)
15   Вызывает Manager->SetupAsyncTasks(CurrentThread)
17 Иначе
17   Если (TickGroup == ETickingGroup::TG_LastDemotable)
20     Если (Manager->Settings->bDrawFilteringStates && IsValidRef(Manager->DrawTask))
22       Вызывает MyCompletionGraphEvent->DontCompleteUntil(Manager->DrawTask)
```

<a id="sym-161262"></a>

## FSourceFilteringTickFunction::DiagnosticMessage

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilteringTickFunction.cpp, строка 27 · function

```
FString FSourceFilteringTickFunction::DiagnosticMessage()
```

Возвращает результат TEXT с аргументами "FSourceFilteringTickFunction". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает TEXT("FSourceFilteringTickFunction")
```

<a id="sym-161263"></a>

## FSourceFilteringTickFunction::FSourceFilteringTickFunction

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilteringTickFunction.h, строка 14 · function

```
FSourceFilteringTickFunction::FSourceFilteringTickFunction()
```

AST · строки 14–14

```
14 Инициализирует — : Manager(nullptr)
14 Пустое тело функции.
```

<a id="sym-161264"></a>

## FSourceFilteringTickFunction::ExecuteTick

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilteringTickFunction.h, строка 16 · prototype

```
void FSourceFilteringTickFunction::ExecuteTick(float DeltaTime,ELevelTick TickType,ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

[Разбор связанной реализации](symbols-0162.md#sym-161261)

<a id="sym-161265"></a>

## FSourceFilteringTickFunction::DiagnosticMessage

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilteringTickFunction.h, строка 17 · prototype

```
FString FSourceFilteringTickFunction::DiagnosticMessage()
```

[Разбор связанной реализации](symbols-0162.md#sym-161262)

<a id="sym-161266"></a>

## FSourceFilteringTraceModule::TraceFilterClasses

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilteringTraceModule.cpp, строка 21 · function

```
void FSourceFilteringTraceModule::TraceFilterClasses()
```

AST · строки 21–57

```
23 Вызывает SCOPED_BOOT_TIMING("Trace_SourceFilterClasses")
25 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
27 Объявляет — TArray<FAssetData> Filters;
28 Объявляет — TMultiMap<FName, FString> TagValues = { { FBlueprintTags::NativeParentClassPath, FObjectPropertyBase::GetExportPath(UDataSourceFilter::StaticClass()) } };
29 Вызывает AssetRegistryModule.Get().GetAssetsByTagValues(TagValues, Filters)
31 Перебор — for (const FAssetData& AssetData : Filters)
33   Объявляет — FAssetDataTagMapSharedView::FFindTagResult GeneratedClassPathPtr = AssetData.TagsAndValues.FindTag(TEXT("GeneratedClass"));
34   Если (GeneratedClassPathPtr.IsSet())
36     Объявляет — const FString BPClassObjectPath = FPackageName::ExportTextPathToObjectPath(GeneratedClassPathPtr.GetValue());
37     Объявляет — const FString BPClassName = FPackageName::ObjectPathToObjectName(BPClassObjectPath);
39     Объявляет — UClass* ChildClass = StaticLoadClass(UDataSourceFilter::StaticClass(), nullptr, *BPClassObjectPath);
40     Вызывает TRACE_FILTER_CLASS(ChildClass)
44 Цикл — for (TObjectIterator<UClass> ClassIt; ClassIt; ++ClassIt)
46   Если (ClassIt->IsChildOf(UDataSourceFilter::StaticClass()))
48     Если (UClass* FilterClass = *ClassIt)
50       Если (FilterClass != UDataSourceFilter::StaticClass() && FilterClass != UDataSourceFilterSet::StaticClass())
52         Вызывает TRACE_FILTER_CLASS(FilterClass)
```

<a id="sym-161267"></a>

## FSourceFilteringTraceModule::HandleNewFilterBlueprintCreated

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilteringTraceModule.cpp, строка 59 · function

```
void FSourceFilteringTraceModule::HandleNewFilterBlueprintCreated(UBlueprint * InBlueprint)
```

Передаёт управление TraceFilterClasses без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 59–62

```
61 Вызывает TraceFilterClasses()
```

<a id="sym-161268"></a>

## FSourceFilteringTraceModule::StartupModule

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilteringTraceModule.cpp, строка 65 · function

```
void FSourceFilteringTraceModule::StartupModule()
```

AST · строки 65–82

```
67 Ветка препроцессора — #if SOURCE_FILTER_TRACE_ENABLED
68   Вызывает FTraceWorldFiltering::Initialize()
69   Вызывает FTraceSourceFiltering::Initialize()
71   Ветка препроцессора — #if WITH_EDITOR
73     Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
74     Вызывает AssetRegistryModule.Get().OnFilesLoaded().AddRaw(this, &FSourceFilteringTraceModule::TraceFilterClasses)
77     Вызывает FKismetEditorUtilities::RegisterOnBlueprintCreatedCallback(this, UDataSourceFilter::StaticClass(), FKismetEditorUtilities::FOnBlueprintCreated::CreateRaw(this, &FSourceFilteringTraceModule::HandleNewFilterBlueprintCreated))
79     Вызывает TraceFilterClasses()
```

<a id="sym-161269"></a>

## FSourceFilteringTraceModule::ShutdownModule

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilteringTraceModule.cpp, строка 84 · function

```
void FSourceFilteringTraceModule::ShutdownModule()
```

AST · строки 84–93

```
86 Ветка препроцессора — #if SOURCE_FILTER_TRACE_ENABLED
88   Ветка препроцессора — #if WITH_EDITOR
89     Вызывает FKismetEditorUtilities::UnregisterAutoBlueprintNodeCreation(this)
91   Вызывает FTraceWorldFiltering::Destroy()
```

<a id="sym-161270"></a>

## IMPLEMENT_MODULE

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilteringTraceModule.cpp, строка 96 · prototype

```
IMPLEMENT_MODULE(FSourceFilteringTraceModule,SourceFilteringTrace)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-161271"></a>

## FSourceFilteringTraceModule::StartupModule

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilteringTraceModule.h, строка 11 · prototype

```
void FSourceFilteringTraceModule::StartupModule()
```

[Разбор связанной реализации](symbols-0162.md#sym-161268)

<a id="sym-161272"></a>

## FSourceFilteringTraceModule::ShutdownModule

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilteringTraceModule.h, строка 12 · prototype

```
void FSourceFilteringTraceModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0162.md#sym-161269)

<a id="sym-161273"></a>

## FSourceFilteringTraceModule::TraceFilterClasses

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilteringTraceModule.h, строка 14 · prototype

```
void FSourceFilteringTraceModule::TraceFilterClasses()
```

[Разбор связанной реализации](symbols-0162.md#sym-161266)

<a id="sym-161274"></a>

## FSourceFilteringTraceModule::HandleNewFilterBlueprintCreated

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/SourceFilteringTraceModule.h, строка 16 · prototype

```
void FSourceFilteringTraceModule::HandleNewFilterBlueprintCreated(class UBlueprint * InBlueprint)
```

[Разбор связанной реализации](symbols-0162.md#sym-161267)

<a id="sym-161275"></a>

## FTraceSourceFiltering::FTraceSourceFiltering

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/TraceSourceFiltering.cpp, строка 15 · function

```
FTraceSourceFiltering::FTraceSourceFiltering()
```

AST · строки 15–38

```
17 Вызывает LLM_SCOPE_BYNAME("Debug/Profiling")
18 Записывает в FilterCollection значение NewObject<USourceFilterCollection>(GetTransientPackage(), NAME_None, RF_Transactional | RF_Transient)
19 Записывает в Settings значение DuplicateObject(GetDefault<UTraceSourceFilteringSettings>(), nullptr)
21 Объявляет — FString DefaultPresetPath;
22 Если (FParse::Value(FCommandLine::Get(), TEXT("-TraceSourcePreset="), DefaultPresetPath))
25   Объявляет — FSoftObjectPath ObjectPath(DefaultPresetPath);
26   Если (USourceFilterCollection* Collection = Cast<USourceFilterCollection>(ObjectPath.TryLoad()))
28     Вызывает FilterCollection->CopyData(Collection)
32 Иначе
32   Если (USourceFilterCollection* PresetCollection = GetDefault<UTraceSourceFilteringProjectSettings>()->DefaultFilterPreset.LoadSynchronous())
34     Вызывает FilterCollection->CopyData(PresetCollection)
37 Вызывает PopulateRemoteTraceCommands()
```

<a id="sym-161276"></a>

## FTraceSourceFiltering::Initialize

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/TraceSourceFiltering.cpp, строка 40 · function

```
void FTraceSourceFiltering::Initialize()
```

Передаёт управление FTraceSourceFiltering::Get без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 40–43

```
42 Вызывает FTraceSourceFiltering::Get()
```

<a id="sym-161277"></a>

## FTraceSourceFiltering::Get

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/TraceSourceFiltering.cpp, строка 45 · function

```
FTraceSourceFiltering & FTraceSourceFiltering::Get()
```

Границы Ctags · строки 45–49

```
47 Объявляет — static FTraceSourceFiltering SourceFiltering;
48 Возвращает SourceFiltering
```

<a id="sym-161278"></a>

## FTraceSourceFiltering::GetFilterCollection

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/TraceSourceFiltering.cpp, строка 51 · function

```
USourceFilterCollection * FTraceSourceFiltering::GetFilterCollection()
```

AST · строки 51–54

```
53 Возвращает FilterCollection
```

<a id="sym-161279"></a>

## FTraceSourceFiltering::GetSettings

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/TraceSourceFiltering.cpp, строка 56 · function

```
UTraceSourceFilteringSettings * FTraceSourceFiltering::GetSettings()
```

AST · строки 56–59

```
58 Возвращает Settings
```

<a id="sym-161280"></a>

## ConvertArgumentToClass

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/TraceSourceFiltering.cpp, строка 62 · function

```
UClass * ConvertArgumentToClass(FString Argument)
```

AST · строки 62–69

```
64 Объявляет — const uint64 ClassId = FCString::Atoi64(*Argument);
66 Объявляет — UClass* Class = FSourceFilterTrace::RetrieveClassById(ClassId);
67 Вызывает checkf(Class != nullptr, TEXT("Failed to retrieve Class from command argument"))
68 Возвращает Class
```

<a id="sym-161281"></a>

## ConvertArgumentToFilterSet

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/TraceSourceFiltering.cpp, строка 71 · function

```
UDataSourceFilterSet * ConvertArgumentToFilterSet(FString Argument)
```

AST · строки 71–78

```
73 Объявляет — const uint64 SetId = FCString::Atoi64(*Argument);
75 Объявляет — UDataSourceFilterSet* FilterSet = Cast<UDataSourceFilterSet>(FSourceFilterTrace::RetrieveFilterbyId(SetId));
77 Возвращает FilterSet
```

<a id="sym-161282"></a>

## ConvertArgumentToSetMode

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/TraceSourceFiltering.cpp, строка 80 · function

```
EFilterSetMode ConvertArgumentToSetMode(FString Argument)
```

AST · строки 80–84

```
82 Объявляет — const EFilterSetMode Mode = (EFilterSetMode)FCString::Atoi(*Argument);
83 Возвращает Mode
```

<a id="sym-161283"></a>

## ConvertArgumentToFilter

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/TraceSourceFiltering.cpp, строка 86 · function

```
UDataSourceFilter * ConvertArgumentToFilter(FString Argument)
```

AST · строки 86–94

```
88 Объявляет — const uint64 InstanceId = FCString::Atoi64(*Argument);
90 Объявляет — UDataSourceFilter* Filter = FSourceFilterTrace::RetrieveFilterbyId(InstanceId);
91 Вызывает ensure(Filter != nullptr)
93 Возвращает Filter
```

<a id="sym-161284"></a>

## ConvertArgumentToWorld

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/TraceSourceFiltering.cpp, строка 96 · function

```
UWorld * ConvertArgumentToWorld(FString Argument)
```

AST · строки 96–104

```
98 Объявляет — const uint64 WorldId = FCString::Atoi64(*Argument);
100 Объявляет — UWorld* World = FSourceFilterTrace::RetrieveWorldById(WorldId);
101 Вызывает ensure(World != nullptr)
103 Возвращает World
```

<a id="sym-161285"></a>

## FTraceSourceFiltering::ProcessRemoteCommand

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/TraceSourceFiltering.cpp, строка 107 · function

```
void FTraceSourceFiltering::ProcessRemoteCommand(const FString & Command,const TArray<FString> & Arguments)
```

AST · строки 107–114

```
109 Если (FFilterCommand* FilterCommand = CommandMap.Find(Command))
111   Вызывает ensure(FilterCommand->NumExpectedArguments == Arguments.Num())
112   Вызывает FilterCommand->Function(Arguments)
```

<a id="sym-161286"></a>

## FTraceSourceFiltering::AddReferencedObjects

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/TraceSourceFiltering.cpp, строка 116 · function

```
void FTraceSourceFiltering::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 116–121

```
118 Вызывает LLM_SCOPE_BYNAME("Debug/Profiling")
119 Вызывает Collector.AddReferencedObject(FilterCollection)
120 Вызывает Collector.AddReferencedObject(Settings)
```

<a id="sym-161287"></a>

## FTraceSourceFiltering::PopulateRemoteTraceCommands

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/TraceSourceFiltering.cpp, строка 123 · function

```
void FTraceSourceFiltering::PopulateRemoteTraceCommands()
```

AST · строки 123–250

```
125 Вызывает LLM_SCOPE_BYNAME("Debug/Profiling")
126 Ветка препроцессора — #if SOURCE_FILTER_TRACE_ENABLED
127   Вызывает CommandMap.Add(TEXT("AddFilterById"), { [this](const TArray<FString>& Arguments) -> void { FilterCollection->AddFilterOfClass(ConvertArgumentToClass(Arguments[0])); }, 1 })
129   Вызывает CommandMap.Add(TEXT("AddFilterClassToSet"), { [this](const TArray<FString>& Arguments) -> void { FilterCollection->AddFilterOfClassToSet(ConvertArgumentToClass(Arguments[0]), ConvertArgumentToFilterSet(Arguments[1])); }, 2 })
132   Вызывает CommandMap.Add(TEXT("AddFilterToSet"), { [this](const TArray<FString>& Arguments) -> void { FilterCollection->MoveFilter(ConvertArgumentToFilter(Arguments[0]), ConvertArgumentToFilterSet(Arguments[1])); }, 2 })
135   Вызывает CommandMap.Add(TEXT("MakeFilterSet"), { [this](const TArray<FString>& Arguments) -> void { FilterCollection->MakeFilterSet(ConvertArgumentToFilter(Arguments[0]), ConvertArgumentToFilter(Arguments[1]), EFilterSetMode::AND); }, 2 })
138   Вызывает CommandMap.Add(TEXT("MakeSingleFilterSet"), { [this](const TArray<FString>& Arguments) -> void { FilterCollection->ConvertFilterToSet(ConvertArgumentToFilter(Arguments[0]), ConvertArgumentToSetMode(Arguments[1])); }, 2 })
141   Вызывает CommandMap.Add(TEXT("ResetFilters"), { [this](const TArray<FString>& Arguments) -> void { FilterCollection->Reset(); }, 0 })
144   Вызывает CommandMap.Add(TEXT("MoveFilter"), { [this](const TArray<FString>& Arguments) -> void { FilterCollection->MoveFilter(ConvertArgumentToFilter(Arguments[0]), ConvertArgumentToFilterSet(Arguments[1])); }, 2 })
147   Вызывает CommandMap.Add(TEXT("RemoveFilter"), { [this](const TArray<FString>& Arguments) -> void { FilterCollection->RemoveFilter(ConvertArgumentToFilter(Arguments[0])); }, 1 })
150   Вызывает CommandMap.Add(TEXT("SetFilterMode"), { [](const TArray<FString>& Arguments) -> void { UDataSourceFilterSet* FilterSet = ConvertArgumentToFilterSet(Arguments[0]); EFilterSetMode Mode = ConvertArgumentToSetMode(Arguments[1]); FilterSet->SetFilterMode(Mode); }, 2 } )
161   Вызывает CommandMap.Add(TEXT("SetFilterState"), { [](const TArray<FString>& Arguments) -> void { UDataSourceFilter* Filter = ConvertArgumentToFilter(Arguments[0]); const bool bState = (bool)FCString::Atoi(*Arguments[1]); Filter->SetEnabled(bState); }, 2 } )
172   Вызывает CommandMap.Add(TEXT("SetFilterSetting"), { [this](const TArray<FString>& Arguments) -> void { FCachedPropertyPath PropertyPath(Arguments[0]); const bool bValue = (bool)FCString::Atoi(*Arguments[1]); ensure(PropertyPathHelpers::SetPropertyValue(Settings, PropertyPath, bValue)); TRACE_FILTER_SETTINGS_VALUE(PropertyPath.ToString(), (uint8)bValue); }, 2 } )
184   Вызывает CommandMap.Add(TEXT("SetFiltersFromPreset"), { [this](const TArray<FString>& Arguments) -> void { FString PresetString = Arguments[0]; // Parse out each class + parent index entry from the preset, each entry is stored as ClassName|ParentIndex TArray<FString> ClassIndexStrings; PresetString.ParseIntoArray(ClassIndexStrings, TEXT(";")); TArray<FString> ClassNames; TMap<int32, int32> ChildToParent; for (const FString& ClassIndexString : ClassIndexStrings) { // Separate out the class name from the index TArray<FString> Strings; ClassIndexString.ParseIntoArray(Strings, TEXT("|")); const FString ClassName = Strings[0]; const int32 ParentIndex = FCString::Atoi(*Strings[1]); // Generate mapping from Child to Parent class instances const int32 FilterIndex = ClassNames.Add(ClassName); ChildToParent.Add(FilterIndex, ParentIndex); } FilterCollection->AddFiltersFromPreset(ClassNames, ChildToParent); }, 1 } )
215   Вызывает CommandMap.Add(TEXT("SetWorldTypeFilterState"), { [](const TArray<FString>& Arguments) -> void { const EWorldType::Type WorldType = (EWorldType::Type)FCString::Atoi(*Arguments[0]); const bool bState = (bool)FCString::Atoi(*Arguments[1]); FTraceWorldFiltering::SetStateByWorldType(WorldType, bState); }, 2 } )
227   Вызывает CommandMap.Add(TEXT("SetWorldNetModeFilterState"), { [](const TArray<FString>& Arguments) -> void { const ENetMode NetMode = (ENetMode)FCString::Atoi(*Arguments[0]); const bool bState = (bool)FCString::Atoi(*Arguments[1]); FTraceWorldFiltering::SetStateByWorldNetMode(NetMode, bState); }, 2 } )
239   Вызывает CommandMap.Add(TEXT("SetWorldFilterState"), { [](const TArray<FString>& Arguments) -> void { const UWorld* World = ConvertArgumentToWorld(Arguments[0]); const bool bState = (bool)FCString::Atoi(*Arguments[1]); FTraceWorldFiltering::SetWorldState(World, bState); }, 2 } )
```

<a id="sym-161288"></a>

## FTraceSourceFiltering::PopulateRemoteTraceCommands::__anon91a2ea300102

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/TraceSourceFiltering.cpp, строка 127 · function

```
void FTraceSourceFiltering::PopulateRemoteTraceCommands::__anon91a2ea300102(const TArray<FString>& Arguments)
```

Лямбда AST · строки 127–127

```
127 Захват лямбды — [this]
127 Вызывает FilterCollection->AddFilterOfClass(ConvertArgumentToClass(Arguments[0]))
```

<a id="sym-161289"></a>

## FTraceSourceFiltering::PopulateRemoteTraceCommands::__anon91a2ea300202

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/TraceSourceFiltering.cpp, строка 130 · function

```
void FTraceSourceFiltering::PopulateRemoteTraceCommands::__anon91a2ea300202(const TArray<FString>& Arguments)
```

Лямбда AST · строки 130–130

```
130 Захват лямбды — [this]
130 Вызывает FilterCollection->AddFilterOfClassToSet(ConvertArgumentToClass(Arguments[0]), ConvertArgumentToFilterSet(Arguments[1]))
```

<a id="sym-161290"></a>

## FTraceSourceFiltering::PopulateRemoteTraceCommands::__anon91a2ea300302

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/TraceSourceFiltering.cpp, строка 133 · function

```
void FTraceSourceFiltering::PopulateRemoteTraceCommands::__anon91a2ea300302(const TArray<FString>& Arguments)
```

Лямбда AST · строки 133–133

```
133 Захват лямбды — [this]
133 Вызывает FilterCollection->MoveFilter(ConvertArgumentToFilter(Arguments[0]), ConvertArgumentToFilterSet(Arguments[1]))
```

<a id="sym-161291"></a>

## FTraceSourceFiltering::PopulateRemoteTraceCommands::__anon91a2ea300402

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/TraceSourceFiltering.cpp, строка 136 · function

```
void FTraceSourceFiltering::PopulateRemoteTraceCommands::__anon91a2ea300402(const TArray<FString>& Arguments)
```

Лямбда AST · строки 136–136

```
136 Захват лямбды — [this]
136 Вызывает FilterCollection->MakeFilterSet(ConvertArgumentToFilter(Arguments[0]), ConvertArgumentToFilter(Arguments[1]), EFilterSetMode::AND)
```

<a id="sym-161292"></a>

## FTraceSourceFiltering::PopulateRemoteTraceCommands::__anon91a2ea300502

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/TraceSourceFiltering.cpp, строка 139 · function

```
void FTraceSourceFiltering::PopulateRemoteTraceCommands::__anon91a2ea300502(const TArray<FString>& Arguments)
```

Лямбда AST · строки 139–139

```
139 Захват лямбды — [this]
139 Вызывает FilterCollection->ConvertFilterToSet(ConvertArgumentToFilter(Arguments[0]), ConvertArgumentToSetMode(Arguments[1]))
```

<a id="sym-161293"></a>

## FTraceSourceFiltering::PopulateRemoteTraceCommands::__anon91a2ea300602

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/TraceSourceFiltering.cpp, строка 142 · function

```
void FTraceSourceFiltering::PopulateRemoteTraceCommands::__anon91a2ea300602(const TArray<FString>& Arguments)
```

Лямбда AST · строки 142–142

```
142 Захват лямбды — [this]
142 Вызывает FilterCollection->Reset()
```

<a id="sym-161294"></a>

## FTraceSourceFiltering::PopulateRemoteTraceCommands::__anon91a2ea300702

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/TraceSourceFiltering.cpp, строка 145 · function

```
void FTraceSourceFiltering::PopulateRemoteTraceCommands::__anon91a2ea300702(const TArray<FString>& Arguments)
```

Лямбда AST · строки 145–145

```
145 Захват лямбды — [this]
145 Вызывает FilterCollection->MoveFilter(ConvertArgumentToFilter(Arguments[0]), ConvertArgumentToFilterSet(Arguments[1]))
```

<a id="sym-161295"></a>

## FTraceSourceFiltering::PopulateRemoteTraceCommands::__anon91a2ea300802

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/TraceSourceFiltering.cpp, строка 148 · function

```
void FTraceSourceFiltering::PopulateRemoteTraceCommands::__anon91a2ea300802(const TArray<FString>& Arguments)
```

Лямбда AST · строки 148–148

```
148 Захват лямбды — [this]
148 Вызывает FilterCollection->RemoveFilter(ConvertArgumentToFilter(Arguments[0]))
```

<a id="sym-161296"></a>

## FTraceSourceFiltering::PopulateRemoteTraceCommands::__anon91a2ea300902

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/TraceSourceFiltering.cpp, строка 152 · function

```
void FTraceSourceFiltering::PopulateRemoteTraceCommands::__anon91a2ea300902(const TArray<FString>& Arguments)
```

Лямбда AST · строки 152–156

```
151 Захват лямбды — []
153 Объявляет — UDataSourceFilterSet* FilterSet = ConvertArgumentToFilterSet(Arguments[0]);
154 Объявляет — EFilterSetMode Mode = ConvertArgumentToSetMode(Arguments[1]);
155 Вызывает FilterSet->SetFilterMode(Mode)
```

<a id="sym-161297"></a>

## FTraceSourceFiltering::PopulateRemoteTraceCommands::__anon91a2ea300a02

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/TraceSourceFiltering.cpp, строка 163 · function

```
void FTraceSourceFiltering::PopulateRemoteTraceCommands::__anon91a2ea300a02(const TArray<FString>& Arguments)
```

Лямбда AST · строки 163–167

```
162 Захват лямбды — []
164 Объявляет — UDataSourceFilter* Filter = ConvertArgumentToFilter(Arguments[0]);
165 Объявляет — const bool bState = (bool)FCString::Atoi(*Arguments[1]);
166 Вызывает Filter->SetEnabled(bState)
```

<a id="sym-161298"></a>

## FTraceSourceFiltering::PopulateRemoteTraceCommands::__anon91a2ea300b02

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/TraceSourceFiltering.cpp, строка 174 · function

```
void FTraceSourceFiltering::PopulateRemoteTraceCommands::__anon91a2ea300b02(const TArray<FString>& Arguments)
```

Лямбда AST · строки 174–179

```
173 Захват лямбды — [this]
175 Объявляет — FCachedPropertyPath PropertyPath(Arguments[0]);
176 Объявляет — const bool bValue = (bool)FCString::Atoi(*Arguments[1]);
177 Вызывает ensure(PropertyPathHelpers::SetPropertyValue(Settings, PropertyPath, bValue))
178 Вызывает TRACE_FILTER_SETTINGS_VALUE(PropertyPath.ToString(), (uint8)bValue)
```

<a id="sym-161299"></a>

## FTraceSourceFiltering::PopulateRemoteTraceCommands::__anon91a2ea300c02

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/TraceSourceFiltering.cpp, строка 186 · function

```
void FTraceSourceFiltering::PopulateRemoteTraceCommands::__anon91a2ea300c02(const TArray<FString>& Arguments)
```

Лямбда AST · строки 186–210

```
185 Захват лямбды — [this]
187 Объявляет — FString PresetString = Arguments[0];
190 Объявляет — TArray<FString> ClassIndexStrings;
191 Вызывает PresetString.ParseIntoArray(ClassIndexStrings, TEXT(";"))
193 Объявляет — TArray<FString> ClassNames;
194 Объявляет — TMap<int32, int32> ChildToParent;
195 Перебор — for (const FString& ClassIndexString : ClassIndexStrings)
198   Объявляет — TArray<FString> Strings;
199   Вызывает ClassIndexString.ParseIntoArray(Strings, TEXT("|"))
201   Объявляет — const FString ClassName = Strings[0];
202   Объявляет — const int32 ParentIndex = FCString::Atoi(*Strings[1]);
205   Объявляет — const int32 FilterIndex = ClassNames.Add(ClassName);
206   Вызывает ChildToParent.Add(FilterIndex, ParentIndex)
209 Вызывает FilterCollection->AddFiltersFromPreset(ClassNames, ChildToParent)
```

<a id="sym-161300"></a>

## FTraceSourceFiltering::PopulateRemoteTraceCommands::__anon91a2ea300d02

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/TraceSourceFiltering.cpp, строка 217 · function

```
void FTraceSourceFiltering::PopulateRemoteTraceCommands::__anon91a2ea300d02(const TArray<FString>& Arguments)
```

Лямбда AST · строки 217–222

```
216 Захват лямбды — []
218 Объявляет — const EWorldType::Type WorldType = (EWorldType::Type)FCString::Atoi(*Arguments[0]);
219 Объявляет — const bool bState = (bool)FCString::Atoi(*Arguments[1]);
221 Вызывает FTraceWorldFiltering::SetStateByWorldType(WorldType, bState)
```

<a id="sym-161301"></a>

## FTraceSourceFiltering::PopulateRemoteTraceCommands::__anon91a2ea300e02

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/TraceSourceFiltering.cpp, строка 229 · function

```
void FTraceSourceFiltering::PopulateRemoteTraceCommands::__anon91a2ea300e02(const TArray<FString>& Arguments)
```

Лямбда AST · строки 229–234

```
228 Захват лямбды — []
230 Объявляет — const ENetMode NetMode = (ENetMode)FCString::Atoi(*Arguments[0]);
231 Объявляет — const bool bState = (bool)FCString::Atoi(*Arguments[1]);
233 Вызывает FTraceWorldFiltering::SetStateByWorldNetMode(NetMode, bState)
```

<a id="sym-161302"></a>

## FTraceSourceFiltering::PopulateRemoteTraceCommands::__anon91a2ea300f02

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/TraceSourceFiltering.cpp, строка 241 · function

```
void FTraceSourceFiltering::PopulateRemoteTraceCommands::__anon91a2ea300f02(const TArray<FString>& Arguments)
```

Лямбда AST · строки 241–245

```
240 Захват лямбды — []
242 Объявляет — const UWorld* World = ConvertArgumentToWorld(Arguments[0]);
243 Объявляет — const bool bState = (bool)FCString::Atoi(*Arguments[1]);
244 Вызывает FTraceWorldFiltering::SetWorldState(World, bState)
```

<a id="sym-161303"></a>

## FTraceSourceFilteringTestBase::RunTest

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/TraceSourceFilteringTestBase.cpp, строка 11 · function

```
bool FTraceSourceFilteringTestBase::RunTest(const FString & Parameters)
```

AST · строки 11–21

```
14 Объявляет — TGuardValue<uint32> FrameNumberGuard(GFrameNumber, GFrameNumber);
15 Вызывает Init()
16 Вызывает SetupTest(Parameters)
17 Вызывает TickFiltering()
18 Объявляет — const bool bResult = CompareExpectedResults();
19 Вызывает Cleanup()
20 Возвращает bResult
```

<a id="sym-161304"></a>

## FTraceSourceFilteringTestBase::Init

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/TraceSourceFilteringTestBase.cpp, строка 23 · function

```
void FTraceSourceFilteringTestBase::Init()
```

AST · строки 23–35

```
25 Объявляет — FPreviewScene::ConstructionValues CV;
26 Записывает в CV.bTransactional значение false
27 Записывает в PreviewScene значение new FPreviewScene(CV)
29 Записывает в World значение TStrongObjectPtr<UWorld>(PreviewScene->GetWorld())
30 Записывает в Manager значение const_cast<FSourceFilterManager*>(FTraceWorldFiltering::GetWorldSourceFilterManager(PreviewScene->GetWorld()))
31 Вызывает MARK_OBJECT_TRACEABLE(PreviewScene->GetWorld())
33 Записывает в FilterCollection значение FTraceSourceFiltering::Get().GetFilterCollection()
34 Вызывает FilterCollection->Reset()
```

<a id="sym-161305"></a>

## FTraceSourceFilteringTestBase::Cleanup

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/TraceSourceFilteringTestBase.cpp, строка 37 · function

```
void FTraceSourceFilteringTestBase::Cleanup()
```

AST · строки 37–46

```
39 Вызывает Reset()
41 Вызывает World.Reset()
42 Записывает в Manager значение nullptr
43 Операция — delete PreviewScene
45 Записывает в FilterCollection значение nullptr
```

<a id="sym-161306"></a>

## FTraceSourceFilteringTestBase::Reset

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/TraceSourceFilteringTestBase.cpp, строка 48 · function

```
void FTraceSourceFilteringTestBase::Reset()
```

AST · строки 48–64

```
50 Вызывает FilterSets.Empty()
51 Вызывает Filters.Empty()
53 Вызывает FilterCollection->Reset()
55 Объявляет — TArray<AActor*> SpawnedActors;
56 Вызывает ActorExpectedFilterResults.GenerateKeyArray(SpawnedActors)
58 Перебор — for (AActor* SpawnedActor : SpawnedActors)
60   Вызывает World->RemoveActor(SpawnedActor, false)
63 Вызывает ActorExpectedFilterResults.Empty()
```

<a id="sym-161307"></a>

## FTraceSourceFilteringTestBase::AddFilterSet

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/TraceSourceFilteringTestBase.cpp, строка 66 · function

```
FTraceSourceFilteringTestBase::FFilterSet & FTraceSourceFilteringTestBase::AddFilterSet(EFilterSetMode InMode)
```

Границы Ctags · строки 66–70

```
68 Вызывает FilterSets.Add(new FFilterSet(FilterCollection, InMode))
69 Возвращает FilterSets.Last()
```

<a id="sym-161308"></a>

## FTraceSourceFilteringTestBase::TickFiltering

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/TraceSourceFilteringTestBase.cpp, строка 72 · function

```
void FTraceSourceFilteringTestBase::TickFiltering()
```

AST · строки 72–78

```
74 Цикл — for (uint32 TickIndex = 0; TickIndex <= NumTicks; ++TickIndex)
76   Вызывает ManualTick()
```

<a id="sym-161309"></a>

## FTraceSourceFilteringTestBase::ManualTick

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/TraceSourceFilteringTestBase.cpp, строка 80 · function

```
void FTraceSourceFilteringTestBase::ManualTick()
```

AST · строки 80–101

```
82 Вызывает Manager->ResetPerFrameData()
84 Если (FSourceFilterSetup::GetFilterSetup().HasGameThreadFilters())
86   Вызывает Manager->ApplyGameThreadFilters()
89 Если (FSourceFilterSetup::GetFilterSetup().HasAsyncFilters())
91   Вызывает Manager->ApplyAsyncFilters()
94 Если (FSourceFilterSetup::GetFilterSetup().RequiresApplyingFilters())
96   Вызывает Manager->ApplyFilterResults()
100 Операция — ++GFrameNumber
```

<a id="sym-161310"></a>

## FTraceSourceFilteringTestBase::CompareExpectedResults

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/TraceSourceFilteringTestBase.cpp, строка 103 · function

```
bool FTraceSourceFilteringTestBase::CompareExpectedResults()
```

AST · строки 103–112

```
105 Перебор — for (const TPair<AActor*, bool>& ActorEntry : ActorExpectedFilterResults)
107   Объявляет — const bool bFilterResult = CAN_TRACE_OBJECT(ActorEntry.Key);
108   Вызывает UTEST_EQUAL("Actor filtering state", bFilterResult, ActorEntry.Value)
111 Возвращает true
```

<a id="sym-161311"></a>

## FTraceWorldFiltering::Initialize

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/TraceWorldFiltering.cpp, строка 33 · function

```
void FTraceWorldFiltering::Initialize()
```

AST · строки 33–44

```
35 Записывает в WorldInitHandle значение FWorldDelegates::OnPreWorldInitialization.AddStatic(&FTraceWorldFiltering::OnWorldInit)
36 Записывает в WorldPostInitHandle значение FWorldDelegates::OnPostWorldInitialization.AddStatic(&FTraceWorldFiltering::OnWorldPostInit)
37 Записывает в WorldCleanupHandle значение FWorldDelegates::OnWorldCleanup.AddStatic(&FTraceWorldFiltering::OnWorldCleanup)
38 Записывает в WorldBeginTearDownHandle значение FWorldDelegates::OnWorldBeginTearDown.AddStatic(&FTraceWorldFiltering::RemoveWorld)
39 Записывает в PreWorldFinishDestroyHandle значение FWorldDelegates::OnPreWorldFinishDestroy.AddStatic(&FTraceWorldFiltering::RemoveWorld)
42 Вызывает DISABLE_ENGINE_WORLD_TRACE_FILTERING()
43 Вызывает DISABLE_ENGINE_ACTOR_TRACE_FILTERING()
```

<a id="sym-161312"></a>

## FTraceWorldFiltering::Destroy

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/TraceWorldFiltering.cpp, строка 46 · function

```
void FTraceWorldFiltering::Destroy()
```

AST · строки 46–60

```
48 Вызывает FWorldDelegates::OnPreWorldInitialization.Remove(WorldInitHandle)
49 Вызывает FWorldDelegates::OnWorldCleanup.Remove(WorldCleanupHandle)
50 Вызывает FWorldDelegates::OnWorldBeginTearDown.Remove(WorldBeginTearDownHandle)
51 Вызывает FWorldDelegates::OnPreWorldFinishDestroy.Remove(PreWorldFinishDestroyHandle)
53 Перебор — for (const UWorld* World : Worlds)
55   Если (World)
57     Вызывает SetWorldState(World, true)
```

<a id="sym-161313"></a>

## FTraceWorldFiltering::GetWorldSourceFilterManager

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/TraceWorldFiltering.cpp, строка 62 · function

```
const FSourceFilterManager * FTraceWorldFiltering::GetWorldSourceFilterManager(const UWorld * World)
```

Возвращает результат WorldSourceFilterManagers.FindRef с аргументами World. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–65

```
64 Возвращает WorldSourceFilterManagers.FindRef(World)
```

<a id="sym-161314"></a>

## FTraceWorldFiltering::GetWorlds

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/TraceWorldFiltering.cpp, строка 67 · function

```
const TArray<const UWorld * > & FTraceWorldFiltering::GetWorlds()
```

Границы Ctags · строки 67–70

```
69 Возвращает Worlds
```

<a id="sym-161315"></a>

## FTraceWorldFiltering::IsWorldTypeTraceable

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/TraceWorldFiltering.cpp, строка 72 · function

```
bool FTraceWorldFiltering::IsWorldTypeTraceable(EWorldType::Type InType)
```

AST · строки 72–77

```
74 Объявляет — FScopeLock Lock(&WorldFilterStatesCritical);
75 Объявляет — const bool* bStatePtr = WorldTypeFilterStates.Find(InType);
76 Возвращает bStatePtr ? *bStatePtr : true
```

<a id="sym-161316"></a>

## FTraceWorldFiltering::IsWorldNetModeTraceable

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/TraceWorldFiltering.cpp, строка 79 · function

```
bool FTraceWorldFiltering::IsWorldNetModeTraceable(ENetMode InNetMode)
```

AST · строки 79–84

```
81 Объявляет — FScopeLock Lock(&WorldFilterStatesCritical);
82 Объявляет — const bool* bStatePtr = NetModeFilterStates.Find(InNetMode);
83 Возвращает bStatePtr ? *bStatePtr : true
```

<a id="sym-161317"></a>

## FTraceWorldFiltering::SetStateByWorldType

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/TraceWorldFiltering.cpp, строка 86 · function

```
void FTraceWorldFiltering::SetStateByWorldType(EWorldType::Type WorldType,bool bState)
```

AST · строки 86–102

```
90 Объявляет — FScopeLock Lock(&WorldFilterStatesCritical);
91 Записывает в WorldTypeFilterStates.FindOrAdd(WorldType) значение bState
93 Вызывает UpdateWorldFiltering()
96 Объявляет — uint32 Parameter = 0;
97 Обновляет Parameter операцией |= с ((uint32)WorldType << 16)
98 Обновляет Parameter операцией |= с (uint32)bState
100 Вызывает OnFilterStateChanged().Broadcast()
101 Вызывает TRACE_WORLD_OPERATION(nullptr, EWorldFilterOperation::TypeFilter, Parameter)
```

<a id="sym-161318"></a>

## FTraceWorldFiltering::SetStateByWorldNetMode

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/TraceWorldFiltering.cpp, строка 104 · function

```
void FTraceWorldFiltering::SetStateByWorldNetMode(ENetMode NetMode,bool bState)
```

AST · строки 104–120

```
108 Объявляет — FScopeLock Lock(&WorldFilterStatesCritical);
109 Записывает в NetModeFilterStates.FindOrAdd(NetMode) значение bState
111 Вызывает UpdateWorldFiltering()
114 Объявляет — uint32 Parameter = 0;
115 Обновляет Parameter операцией |= с ((uint32)NetMode << 16)
116 Обновляет Parameter операцией |= с (uint32)bState
118 Вызывает OnFilterStateChanged().Broadcast()
119 Вызывает TRACE_WORLD_OPERATION(nullptr, EWorldFilterOperation::NetModeFilter, Parameter)
```

<a id="sym-161319"></a>

## FTraceWorldFiltering::SetWorldState

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/TraceWorldFiltering.cpp, строка 122 · function

```
void FTraceWorldFiltering::SetWorldState(const UWorld * InWorld,bool bState)
```

AST · строки 122–140

```
125 Вызывает SET_OBJECT_TRACEABLE(InWorld, bState)
128 Если (bState)
130   Цикл — for (FConstLevelIterator Iterator = InWorld->GetLevelIterator(); Iterator; ++Iterator)
132     Вызывает TRACE_OBJECT(*Iterator)
138 Вызывает OnFilterStateChanged().Broadcast()
139 Вызывает TRACE_WORLD_OPERATION(InWorld, EWorldFilterOperation::InstanceFilter, bState)
```

<a id="sym-161320"></a>

## FTraceWorldFiltering::GetWorldDisplayString

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/TraceWorldFiltering.cpp, строка 142 · function

```
void FTraceWorldFiltering::GetWorldDisplayString(const UWorld * InWorld,FString & OutDisplayString)
```

AST · строки 142–175

```
144 Объявляет — const FString WorldName = InWorld->GetName();
146 Объявляет — FString PostFix;
147 Если (InWorld->WorldType == EWorldType::PIE)
149   Выбор ветви — switch (InWorld->GetNetMode())
151     Ветка NM_Client
152       Записывает в PostFix значение FString::Printf(TEXT("Client %i"), InWorld->GetOutermost()->GetPIEInstanceID() - 1)
153       Выходит из ближайшего цикла или switch — break;
154     Ветка NM_DedicatedServer
155     Ветка NM_ListenServer
156       Записывает в PostFix значение LOCTEXT("ServerPostfix", "Server").ToString()
157       Выходит из ближайшего цикла или switch — break;
158     Ветка препроцессора — #if WITH_EDITOR
159       Ветка NM_Standalone
160         Записывает в PostFix значение GEditor->bIsSimulatingInEditor ? LOCTEXT("SimulateInEditorPostfix", "Simulate").ToString() : LOCTEXT("PlayInEditorPostfix", "PIE").ToString()
161         Выходит из ближайшего цикла или switch — break;
165 Иначе
165   Если (InWorld->WorldType == EWorldType::Editor || InWorld->WorldType == EWorldType::EditorPreview)
167     Записывает в PostFix значение LOCTEXT("EditorPostfix", "Editor").ToString()
169   Иначе
169     Если (InWorld->WorldType == EWorldType::Game || InWorld->WorldType == EWorldType::GamePreview || InWorld->WorldType == EWorldType::GameRPC)
171       Записывает в PostFix значение LOCTEXT("GamePostfix", "Game").ToString()
174 Записывает в OutDisplayString значение FString::Printf(TEXT("%s [%s]"), *WorldName, *PostFix)
```

<a id="sym-161321"></a>

## FTraceWorldFiltering::OnFilterStateChanged

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/TraceWorldFiltering.cpp, строка 177 · function

```
FTraceWorldFiltering::FTraceWorldFilterStateChanged & FTraceWorldFiltering::OnFilterStateChanged()
```

Границы Ctags · строки 177–180

```
179 Возвращает FilterStateChangedDelegate
```

<a id="sym-161322"></a>

## FTraceWorldFiltering::OnWorldInit

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/TraceWorldFiltering.cpp, строка 182 · function

```
void FTraceWorldFiltering::OnWorldInit(UWorld * InWorld,const UWorld::InitializationValues IVS)
```

AST · строки 182–206

```
184 Если (InWorld && !Worlds.Contains(InWorld))
186   Объявляет — FScopeLock Lock(&FTraceWorldFiltering::WorldFilterStatesCritical);
189   Объявляет — const bool* bWorldTypeStatePtr = WorldTypeFilterStates.Find(InWorld->WorldType);
190   Объявляет — const bool* bNetModeStatePtr = NetModeFilterStates.Find(InWorld->GetNetMode());
192   Объявляет — const bool bTraceable = (bWorldTypeStatePtr ? *bWorldTypeStatePtr : true) && (bNetModeStatePtr ? *bNetModeStatePtr : true);
193   Вызывает SET_OBJECT_TRACEABLE(InWorld, bTraceable)
196   Объявляет — FSourceFilterManager* Manager = new FSourceFilterManager(InWorld);
197   Вызывает WorldSourceFilterManagers.Add(InWorld, Manager)
199   Вызывает Worlds.Add(InWorld)
201   Вызывает OnFilterStateChanged().Broadcast()
204   Вызывает TRACE_WORLD_INSTANCE(InWorld)
```

<a id="sym-161323"></a>

## FTraceWorldFiltering::OnWorldPostInit

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/TraceWorldFiltering.cpp, строка 208 · function

```
void FTraceWorldFiltering::OnWorldPostInit(UWorld * World,const UWorld::InitializationValues IVS)
```

AST · строки 208–215

```
210 Вызывает UpdateWorldFiltering()
213 Объявляет — FSourceFilterManager* Manager = WorldSourceFilterManagers.FindChecked(World);
214 Вызывает Manager->OnFilterSetupChanged()
```

<a id="sym-161324"></a>

## FTraceWorldFiltering::OnWorldCleanup

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/TraceWorldFiltering.cpp, строка 217 · function

```
void FTraceWorldFiltering::OnWorldCleanup(UWorld * InWorld,bool bSessionEnded,bool bCleanupResources)
```

Передаёт управление RemoveWorld с аргументами InWorld. Сам вызов записан как отдельная инструкция.

AST · строки 217–220

```
219 Вызывает RemoveWorld(InWorld)
```

<a id="sym-161325"></a>

## FTraceWorldFiltering::RemoveWorld

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/TraceWorldFiltering.cpp, строка 222 · function

```
void FTraceWorldFiltering::RemoveWorld(UWorld * InWorld)
```

AST · строки 222–237

```
225 Если (Worlds.Remove(InWorld))
227   Объявляет — FSourceFilterManager* Manager = nullptr;
228   Если (WorldSourceFilterManagers.RemoveAndCopyValue(InWorld, Manager))
230     Операция — delete Manager
233   Вызывает TRACE_WORLD_OPERATION(InWorld, EWorldFilterOperation::RemoveWorld, 0)
235   Вызывает OnFilterStateChanged().Broadcast()
```

<a id="sym-161326"></a>

## FTraceWorldFiltering::UpdateWorldFiltering

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Private/TraceWorldFiltering.cpp, строка 239 · function

```
void FTraceWorldFiltering::UpdateWorldFiltering()
```

AST · строки 239–253

```
241 Объявляет — FScopeLock Lock(&FTraceWorldFiltering::WorldFilterStatesCritical);
244 Перебор — for (const UWorld* World : Worlds)
247   Объявляет — const bool* bWorldTypeStatePtr = WorldTypeFilterStates.Find(World->WorldType);
248   Объявляет — const bool* bNetModeStatePtr = NetModeFilterStates.Find(World->GetNetMode());
250   Объявляет — const bool bTraceable = (bWorldTypeStatePtr ? *bWorldTypeStatePtr : true) && (bNetModeStatePtr ? *bNetModeStatePtr : true);
251   Вызывает SetWorldState(World, bTraceable)
```

<a id="sym-161327"></a>

## UDataSourceFilter::UDataSourceFilter

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Public/DataSourceFilter.cpp, строка 9 · function

```
UDataSourceFilter::UDataSourceFilter()
```

AST · строки 9–12

```
9 Инициализирует — : bIsEnabled(true)
10 Пустое тело функции.
```

<a id="sym-161328"></a>

## UDataSourceFilter::~UDataSourceFilter

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Public/DataSourceFilter.cpp, строка 14 · function

```
UDataSourceFilter::~UDataSourceFilter()
```

AST · строки 14–17

```
15 Пустое тело функции.
```

<a id="sym-161329"></a>

## UDataSourceFilter::DoesActorPassFilter_Implementation

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Public/DataSourceFilter.cpp, строка 19 · function

```
bool UDataSourceFilter::DoesActorPassFilter_Implementation(const AActor * InActor) const
```

Возвращает результат DoesActorPassFilter_Internal с аргументами InActor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает DoesActorPassFilter_Internal(InActor)
```

<a id="sym-161330"></a>

## UDataSourceFilter::SetEnabled

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Public/DataSourceFilter.cpp, строка 24 · function

```
void UDataSourceFilter::SetEnabled(bool bState)
```

AST · строки 24–28

```
26 Вызывает TRACE_FILTER_OPERATION(this, ESourceActorFilterOperation::SetFilterState, (uint64)bState)
27 Записывает в bIsEnabled значение bState
```

<a id="sym-161331"></a>

## UDataSourceFilter::IsEnabled

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Public/DataSourceFilter.cpp, строка 30 · function

```
bool UDataSourceFilter::IsEnabled() const
```

AST · строки 30–33

```
32 Возвращает bIsEnabled
```

<a id="sym-161332"></a>

## UDataSourceFilter::GetConfiguration

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Public/DataSourceFilter.cpp, строка 35 · function

```
const FDataSourceFilterConfiguration & UDataSourceFilter::GetConfiguration() const
```

Границы Ctags · строки 35–38

```
37 Возвращает Configuration
```

<a id="sym-161333"></a>

## UDataSourceFilter::GetDisplayText_Internal

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Public/DataSourceFilter.cpp, строка 40 · function

```
void UDataSourceFilter::GetDisplayText_Internal(FText & OutDisplayText) const
```

AST · строки 40–46

```
42 Если (UClass* Class = GetClass())
44   Записывает в OutDisplayText значение FText::FromString(GetClass()->GetName())
```

<a id="sym-161334"></a>

## UDataSourceFilter::DoesActorPassFilter_Internal

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Public/DataSourceFilter.cpp, строка 48 · function

```
bool UDataSourceFilter::DoesActorPassFilter_Internal(const AActor * InActor) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 48–51

```
50 Возвращает true
```

<a id="sym-161335"></a>

## UDataSourceFilter::UDataSourceFilter

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Public/DataSourceFilter.h, строка 19 · prototype

```
UE_API UDataSourceFilter::UDataSourceFilter()
```

[Разбор связанной реализации](symbols-0162.md#sym-161327)

<a id="sym-161336"></a>

## UDataSourceFilter::~UDataSourceFilter

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Public/DataSourceFilter.h, строка 20 · prototype

```
UE_API UDataSourceFilter::~UDataSourceFilter()
```

[Разбор связанной реализации](symbols-0162.md#sym-161328)

<a id="sym-161337"></a>

## UDataSourceFilter::DoesActorPassFilter

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Public/DataSourceFilter.h, строка 23 · prototype

```
UE_API bool UDataSourceFilter::DoesActorPassFilter(const AActor * InActor) const
```

Явное объявление · строки 23–23

```
23 Событие UDataSourceFilter::DoesActorPassFilter допускает переопределение в Blueprint. Нативная точка реализации — DoesActorPassFilter_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0162.md#sym-161329)

<a id="sym-161338"></a>

## UDataSourceFilter::DoesActorPassFilter_Implementation

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Public/DataSourceFilter.h, строка 24 · prototype

```
UE_API bool UDataSourceFilter::DoesActorPassFilter_Implementation(const AActor * InActor) const
```

[Разбор связанной реализации](symbols-0162.md#sym-161329)

<a id="sym-161339"></a>

## UDataSourceFilter::SetEnabled

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Public/DataSourceFilter.h, строка 27 · prototype

```
UE_API void UDataSourceFilter::SetEnabled(bool bState)
```

[Разбор связанной реализации](symbols-0162.md#sym-161330)

Комментарий исходника

```
Begin IDataSourceFilterInterface overrides
```

<a id="sym-161340"></a>

## UDataSourceFilter::IsEnabled

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Public/DataSourceFilter.h, строка 28 · prototype

```
UE_API bool UDataSourceFilter::IsEnabled() const
```

[Разбор связанной реализации](symbols-0162.md#sym-161331)

<a id="sym-161341"></a>

## UDataSourceFilter::GetConfiguration

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Public/DataSourceFilter.h, строка 29 · prototype

```
UE_API const FDataSourceFilterConfiguration & UDataSourceFilter::GetConfiguration() const
```

[Разбор связанной реализации](symbols-0162.md#sym-161332)

<a id="sym-161342"></a>

## UDataSourceFilter::GetDisplayText_Internal

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Public/DataSourceFilter.h, строка 31 · prototype

```
UE_API void UDataSourceFilter::GetDisplayText_Internal(FText & OutDisplayText) const
```

[Разбор связанной реализации](symbols-0162.md#sym-161333)

<a id="sym-161343"></a>

## UDataSourceFilter::DoesActorPassFilter_Internal

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Public/DataSourceFilter.h, строка 34 · prototype

```
UE_API bool UDataSourceFilter::DoesActorPassFilter_Internal(const AActor * InActor) const
```

[Разбор связанной реализации](symbols-0162.md#sym-161334)

<a id="sym-161344"></a>

## UDataSourceFilterSet::GetFilters

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Public/DataSourceFilterSet.h, строка 22 · function

```
const TArray<TObjectPtr<UDataSourceFilter>> & UDataSourceFilterSet::GetFilters() const
```

Границы Ctags · строки 22–22

```
22 Возвращает Filters
```

<a id="sym-161345"></a>

## UDataSourceFilterSet::SetFilterMode

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Public/DataSourceFilterSet.h, строка 23 · prototype

```
UE_API void UDataSourceFilterSet::SetFilterMode(EFilterSetMode InMode)
```

[Разбор связанной реализации](symbols-0162.md#sym-161046)

<a id="sym-161346"></a>

## UDataSourceFilterSet::GetFilterSetMode

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Public/DataSourceFilterSet.h, строка 26 · prototype

```
UE_API EFilterSetMode UDataSourceFilterSet::GetFilterSetMode() const
```

[Разбор связанной реализации](symbols-0162.md#sym-161052)

Комментарий исходника

```
Begin IDataSourceFilterSetInterface overrides
```

<a id="sym-161347"></a>

## UDataSourceFilterSet::SetEnabled

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Public/DataSourceFilterSet.h, строка 30 · prototype

```
UE_API void UDataSourceFilterSet::SetEnabled(bool bState)
```

[Разбор связанной реализации](symbols-0162.md#sym-161053)

Комментарий исходника

```
Begin UDataSourceFilter overrides
```

<a id="sym-161348"></a>

## UDataSourceFilterSet::DoesActorPassFilter_Internal

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Public/DataSourceFilterSet.h, строка 32 · prototype

```
UE_API bool UDataSourceFilterSet::DoesActorPassFilter_Internal(const AActor * InActor) const
```

[Разбор связанной реализации](symbols-0162.md#sym-161047)

<a id="sym-161349"></a>

## UDataSourceFilterSet::GetDisplayText_Internal

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Public/DataSourceFilterSet.h, строка 33 · prototype

```
UE_API void UDataSourceFilterSet::GetDisplayText_Internal(FText & OutDisplayText) const
```

[Разбор связанной реализации](symbols-0162.md#sym-161049)

<a id="sym-161350"></a>

## UEmptySourceFilter::DoesActorPassFilter_Internal

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Public/EmptySourceFilter.h, строка 20 · function

```
bool UEmptySourceFilter::DoesActorPassFilter_Internal(const AActor * InActor) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 20–23

```
22 Возвращает true
```

<a id="sym-161351"></a>

## UEmptySourceFilter::GetDisplayText_Internal

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Public/EmptySourceFilter.h, строка 25 · function

```
void UEmptySourceFilter::GetDisplayText_Internal(FText & OutDisplayText) const
```

AST · строки 25–28

```
27 Записывает в OutDisplayText значение FText::Format(NSLOCTEXT("UEmptySourceFilter", "DisplayText", "Empty Filter, missing original Filter Class ({0})"), FText::FromString(MissingClassName))
```

<a id="sym-161352"></a>

## USourceFilterCollection::~USourceFilterCollection

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Public/SourceFilterCollection.h, строка 21 · prototype

```
USourceFilterCollection::~USourceFilterCollection()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-161353"></a>

## USourceFilterCollection::Serialize

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Public/SourceFilterCollection.h, строка 24 · prototype

```
UE_API void USourceFilterCollection::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0162.md#sym-161104)

Комментарий исходника

```
Begin UDataAsset overrides
```

<a id="sym-161354"></a>

## USourceFilterCollection::GetSourceFiltersUpdated

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Public/SourceFilterCollection.h, строка 28 · prototype

```
UE_API FSimpleMulticastDelegate & USourceFilterCollection::GetSourceFiltersUpdated()
```

[Разбор связанной реализации](symbols-0162.md#sym-161106)

Комментарий исходника

```
Delegate which is broadcasted any of this collection's state changes
```

<a id="sym-161355"></a>

## USourceFilterCollection::AddFilter

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Public/SourceFilterCollection.h, строка 31 · prototype

```
UE_API void USourceFilterCollection::AddFilter(UDataSourceFilter * NewFilter)
```

[Разбор связанной реализации](symbols-0162.md#sym-161083)

Комментарий исходника

```
Add Filter instance to the collection, will be added at the root level
```

<a id="sym-161356"></a>

## USourceFilterCollection::AddFilterOfClass

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Public/SourceFilterCollection.h, строка 34 · prototype

```
UE_API UDataSourceFilter * USourceFilterCollection::AddFilterOfClass(const TSubclassOf<UDataSourceFilter> & FilterClass)
```

[Разбор связанной реализации](symbols-0162.md#sym-161084)

Комментарий исходника

```
Add a Filter instance of the provided class, will be added at the root level
```

<a id="sym-161357"></a>

## USourceFilterCollection::AddFilterOfClassToSet

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Public/SourceFilterCollection.h, строка 36 · prototype

```
UE_API UDataSourceFilter * USourceFilterCollection::AddFilterOfClassToSet(const TSubclassOf<UDataSourceFilter> & FilterClass,UDataSourceFilterSet * FilterSet)
```

[Разбор связанной реализации](symbols-0162.md#sym-161085)

Комментарий исходника

```
Add a Filter instance of the provided class, added to the provided filter set
```

<a id="sym-161358"></a>

## USourceFilterCollection::RemoveFilter

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Public/SourceFilterCollection.h, строка 39 · prototype

```
UE_API void USourceFilterCollection::RemoveFilter(UDataSourceFilter * ToRemoveFilter)
```

[Разбор связанной реализации](symbols-0162.md#sym-161092)

Комментарий исходника

```
Remove Filter instance, regardless of whether it is a root-level filter or part of a filter set
```

<a id="sym-161359"></a>

## USourceFilterCollection::RemoveFilterFromSet

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Public/SourceFilterCollection.h, строка 41 · prototype

```
UE_API void USourceFilterCollection::RemoveFilterFromSet(UDataSourceFilter * ToRemoveFilter,UDataSourceFilterSet * FilterSet)
```

[Разбор связанной реализации](symbols-0162.md#sym-161093)

Комментарий исходника

```
Remove a Filter Instance from a specific Filter Set
```

<a id="sym-161360"></a>

## USourceFilterCollection::ReplaceFilter

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Public/SourceFilterCollection.h, строка 44 · prototype

```
UE_API void USourceFilterCollection::ReplaceFilter(UDataSourceFilter * Destination,UDataSourceFilter * Source)
```

[Разбор связанной реализации](symbols-0162.md#sym-161096)

Комментарий исходника

```
Replace a Filter Instance with another
```

<a id="sym-161361"></a>

## USourceFilterCollection::MoveFilter

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Public/SourceFilterCollection.h, строка 47 · prototype

```
UE_API void USourceFilterCollection::MoveFilter(UDataSourceFilter * Filter,UDataSourceFilterSet * Destination)
```

[Разбор связанной реализации](symbols-0162.md#sym-161097)

Комментарий исходника

```
Move a Filter instance to a specific Filter Set (moved to root-level if Destination = nullptr)
```

<a id="sym-161362"></a>

## USourceFilterCollection::SetFilterState

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Public/SourceFilterCollection.h, строка 50 · prototype

```
UE_API void USourceFilterCollection::SetFilterState(UDataSourceFilter * Filter,bool bEnabledState)
```

[Разбор связанной реализации](symbols-0162.md#sym-161098)

Комментарий исходника

```
Sets whether or not a filter is enabled
```

<a id="sym-161363"></a>

## USourceFilterCollection::ConvertFilterToSet

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Public/SourceFilterCollection.h, строка 53 · prototype

```
UE_API UDataSourceFilterSet * USourceFilterCollection::ConvertFilterToSet(UDataSourceFilter * ReplacedFilter,EFilterSetMode Mode)
```

[Разбор связанной реализации](symbols-0162.md#sym-161086)

Комментарий исходника

```
Convert a Filter Instance to a Filter Set (with provided mode), this creates set containing the replace filter
```

<a id="sym-161364"></a>

## USourceFilterCollection::MakeFilterSet

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Public/SourceFilterCollection.h, строка 55 · prototype

```
UE_API UDataSourceFilterSet * USourceFilterCollection::MakeFilterSet(UDataSourceFilter * FilterOne,UDataSourceFilter * FilterTwo,EFilterSetMode Mode)
```

[Разбор связанной реализации](symbols-0162.md#sym-161087)

Комментарий исходника

```
Create a Filter set (with provided mode) containing both Filter Instances
```

<a id="sym-161365"></a>

## USourceFilterCollection::SetFilterSetMode

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Public/SourceFilterCollection.h, строка 57 · prototype

```
UE_API void USourceFilterCollection::SetFilterSetMode(UDataSourceFilterSet * FilterSet,EFilterSetMode Mode)
```

[Разбор связанной реализации](symbols-0162.md#sym-161088)

Комментарий исходника

```
Set the filtering mode for the provided filter set
```

<a id="sym-161366"></a>

## USourceFilterCollection::MakeEmptyFilterSet

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Public/SourceFilterCollection.h, строка 60 · prototype

```
UE_API UDataSourceFilterSet * USourceFilterCollection::MakeEmptyFilterSet(EFilterSetMode Mode)
```

[Разбор связанной реализации](symbols-0162.md#sym-161089)

Комментарий исходника

```
Creates an empty Filter Set (with provided mode)
```

<a id="sym-161367"></a>

## USourceFilterCollection::AddFiltersFromPreset

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Public/SourceFilterCollection.h, строка 63 · prototype

```
UE_API void USourceFilterCollection::AddFiltersFromPreset(const TArray<FString> & ClassNames,const TMap<int32,int32> & ChildToParentIndices)
```

[Разбор связанной реализации](symbols-0162.md#sym-161090)

Комментарий исходника

```
Creates a new collection of filter (sets), provided the filter class names and parent/child relationship
```

<a id="sym-161368"></a>

## USourceFilterCollection::Reset

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Public/SourceFilterCollection.h, строка 66 · prototype

```
UE_API void USourceFilterCollection::Reset()
```

[Разбор связанной реализации](symbols-0162.md#sym-161099)

Комментарий исходника

```
Resets all contained filter data
```

<a id="sym-161369"></a>

## USourceFilterCollection::GetFilters

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Public/SourceFilterCollection.h, строка 69 · function

```
const TArray<UDataSourceFilter * > & USourceFilterCollection::GetFilters() const
```

Границы Ctags · строки 69–69

```
69 Возвращает Filters
```

<a id="sym-161370"></a>

## USourceFilterCollection::GetFlatFilters

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Public/SourceFilterCollection.h, строка 72 · prototype

```
UE_API void USourceFilterCollection::GetFlatFilters(TArray<TObjectPtr<UDataSourceFilter>> & OutFilters)
```

[Разбор связанной реализации](symbols-0162.md#sym-161100)

Комментарий исходника

```
Returns flattened Filter instances
```

<a id="sym-161371"></a>

## USourceFilterCollection::CopyData

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Public/SourceFilterCollection.h, строка 75 · prototype

```
UE_API void USourceFilterCollection::CopyData(USourceFilterCollection * OtherCollection)
```

[Разбор связанной реализации](symbols-0162.md#sym-161101)

Комментарий исходника

```
Copies Filter data from other provided Filter Collection
```

<a id="sym-161372"></a>

## USourceFilterCollection::AddClassFilter

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Public/SourceFilterCollection.h, строка 78 · prototype

```
UE_API void USourceFilterCollection::AddClassFilter(TSubclassOf<AActor> InClass)
```

[Разбор связанной реализации](symbols-0162.md#sym-161078)

Комментарий исходника

```
Add a class filter, used to filter AActors on a high-level
```

<a id="sym-161373"></a>

## USourceFilterCollection::RemoveClassFilter

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Public/SourceFilterCollection.h, строка 79 · prototype

```
UE_API void USourceFilterCollection::RemoveClassFilter(TSubclassOf<AActor> InClass)
```

[Разбор связанной реализации](symbols-0162.md#sym-161079)

<a id="sym-161374"></a>

## USourceFilterCollection::GetClassFilters

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Public/SourceFilterCollection.h, строка 81 · function

```
const TArray<FActorClassFilter> & USourceFilterCollection::GetClassFilters() const
```

Границы Ctags · строки 81–81

```
81 Возвращает ClassFilters
```

<a id="sym-161375"></a>

## USourceFilterCollection::UpdateClassFilter

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Public/SourceFilterCollection.h, строка 83 · prototype

```
UE_API void USourceFilterCollection::UpdateClassFilter(TSubclassOf<AActor> InClass,bool bIncludeDerivedClasses)
```

[Разбор связанной реализации](symbols-0162.md#sym-161081)

Комментарий исходника

```
Updating whether or not classes derived from the filter class should be included when applying filtering
```

<a id="sym-161376"></a>

## USourceFilterCollection::OnObjectsReplaced

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Public/SourceFilterCollection.h, строка 86 · prototype

```
UE_API void USourceFilterCollection::OnObjectsReplaced(const TMap<UObject *,UObject * > & OldToNewInstanceMap)
```

[Разбор связанной реализации](symbols-0162.md#sym-161076)

Комментарий исходника

```
Callback for patching up contained UDataSourceFilter blueprint instances which just got re-instanced
```

<a id="sym-161377"></a>

## USourceFilterCollection::GetParentForFilter

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Public/SourceFilterCollection.h, строка 89 · prototype

```
UE_API UDataSourceFilterSet * USourceFilterCollection::GetParentForFilter(UDataSourceFilter * Filter)
```

[Разбор связанной реализации](symbols-0162.md#sym-161077)

Комментарий исходника

```
Returns parent filter set, if any, for provided filter
```

<a id="sym-161378"></a>

## USourceFilterCollection::RemoveFilterRecursive

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Public/SourceFilterCollection.h, строка 92 · prototype

```
UE_API void USourceFilterCollection::RemoveFilterRecursive(UDataSourceFilter * ToRemoveFilter)
```

[Разбор связанной реализации](symbols-0162.md#sym-161094)

Комментарий исходника

```
Recursively removes filter and any contained child filters
```

<a id="sym-161379"></a>

## USourceFilterCollection::AddFilterToSet

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Public/SourceFilterCollection.h, строка 94 · prototype

```
UE_API void USourceFilterCollection::AddFilterToSet(UDataSourceFilter * Filter,UDataSourceFilterSet * FilterSet)
```

[Разбор связанной реализации](symbols-0162.md#sym-161095)

<a id="sym-161380"></a>

## USourceFilterCollection::AddClassName

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Public/SourceFilterCollection.h, строка 97 · prototype

```
UE_API void USourceFilterCollection::AddClassName(UDataSourceFilter * Filter)
```

[Разбор связанной реализации](symbols-0162.md#sym-161105)

Комментарий исходника

```
Adds unique filter class name
```

<a id="sym-161381"></a>

## USourceFilterCollection::RecursiveRetrieveFilterClassNames

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Public/SourceFilterCollection.h, строка 98 · prototype

```
UE_API void USourceFilterCollection::RecursiveRetrieveFilterClassNames(UDataSourceFilter * Filter)
```

[Разбор связанной реализации](symbols-0162.md#sym-161108)

<a id="sym-161382"></a>

## USourceFilterCollection::RecursiveGenerateFilterClassNames

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Public/SourceFilterCollection.h, строка 99 · prototype

```
UE_API void USourceFilterCollection::RecursiveGenerateFilterClassNames(UDataSourceFilter * Filter)
```

[Разбор связанной реализации](symbols-0162.md#sym-161107)

<a id="sym-161383"></a>

## USourceFilterCollection::RecursiveCopyFilter

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Public/SourceFilterCollection.h, строка 100 · prototype

```
UE_API UDataSourceFilter * USourceFilterCollection::RecursiveCopyFilter(UDataSourceFilter * Filter,int32 & FilterOffset)
```

[Разбор связанной реализации](symbols-0162.md#sym-161103)

<a id="sym-161384"></a>

## USourceFilterCollection::CreateNewFilter

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Public/SourceFilterCollection.h, строка 102 · prototype

```
T * USourceFilterCollection::CreateNewFilter(UClass * Class=T::StaticClass ())
```

[Разбор связанной реализации](symbols-0162.md#sym-161075)

<a id="sym-161385"></a>

## USourceFilterCollection::DestroyFilter

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Public/SourceFilterCollection.h, строка 103 · prototype

```
UE_API void USourceFilterCollection::DestroyFilter(UDataSourceFilter * Filter)
```

Реализация для этой записи пока не установлена.

<a id="sym-161386"></a>

## FSourceFilterTrace::OutputClass

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Public/SourceFilterTrace.h, строка 32 · prototype

```
UE_API void FSourceFilterTrace::OutputClass(const TSubclassOf<UDataSourceFilter> InClass)
```

[Разбор связанной реализации](symbols-0162.md#sym-161230)

Комментарий исходника

```
Output trace data for a UDataSourceFilter (sub) class
```

<a id="sym-161387"></a>

## FSourceFilterTrace::OutputInstance

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Public/SourceFilterTrace.h, строка 34 · prototype

```
UE_API void FSourceFilterTrace::OutputInstance(const UDataSourceFilter * InFilter)
```

[Разбор связанной реализации](symbols-0162.md#sym-161231)

Комментарий исходника

```
Output trace data for a UDataSourceFilter object instance
```

<a id="sym-161388"></a>

## FSourceFilterTrace::OutputSet

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Public/SourceFilterTrace.h, строка 36 · prototype

```
UE_API void FSourceFilterTrace::OutputSet(const UDataSourceFilterSet * InFilterSet)
```

[Разбор связанной реализации](symbols-0162.md#sym-161232)

Комментарий исходника

```
Output trace data for a UDataSourceFilterSet object instance
```

<a id="sym-161389"></a>

## FSourceFilterTrace::OutputFilterOperation

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Public/SourceFilterTrace.h, строка 38 · prototype

```
UE_API void FSourceFilterTrace::OutputFilterOperation(const UDataSourceFilter * InFilter,ESourceActorFilterOperation Operation,uint64 Parameter)
```

[Разбор связанной реализации](symbols-0162.md#sym-161233)

Комментарий исходника

```
Output trace data for an operation involving a UDataSourceFilter(Set) instance
```

<a id="sym-161390"></a>

## FSourceFilterTrace::OutputFilterSettingsValue

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Public/SourceFilterTrace.h, строка 41 · prototype

```
UE_API void FSourceFilterTrace::OutputFilterSettingsValue(const FString & InPropertyName,const uint8 InValue)
```

[Разбор связанной реализации](symbols-0162.md#sym-161234)

Комментарий исходника

```
Output trace data for a change in the UTraceSourceFilteringSettings for this running instance
```

<a id="sym-161391"></a>

## FSourceFilterTrace::OutputWorld

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Public/SourceFilterTrace.h, строка 44 · prototype

```
UE_API void FSourceFilterTrace::OutputWorld(const UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0162.md#sym-161235)

Комментарий исходника

```
Output trace data for a UWorld's filtering related information
```

<a id="sym-161392"></a>

## FSourceFilterTrace::OutputWorldOperation

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Public/SourceFilterTrace.h, строка 46 · prototype

```
UE_API void FSourceFilterTrace::OutputWorldOperation(const UWorld * InWorld,EWorldFilterOperation Operation,uint32 Parameter)
```

[Разбор связанной реализации](symbols-0162.md#sym-161237)

Комментарий исходника

```
Output trace data for an operation involving a UWorld instance
```

<a id="sym-161393"></a>

## FSourceFilterTrace::RetrieveClassById

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Public/SourceFilterTrace.h, строка 49 · prototype

```
UE_API UClass * FSourceFilterTrace::RetrieveClassById(uint64 ClassId)
```

[Разбор связанной реализации](symbols-0162.md#sym-161239)

Комментарий исходника

```
Tries to retrieve a UClass instance according to its Object Identifier
```

<a id="sym-161394"></a>

## FSourceFilterTrace::RetrieveClassByName

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Public/SourceFilterTrace.h, строка 51 · prototype

```
UE_API UClass * FSourceFilterTrace::RetrieveClassByName(const FString & ClassName)
```

[Разбор связанной реализации](symbols-0162.md#sym-161240)

Комментарий исходника

```
Tries to retrieve a UClass instance according to its name
```

<a id="sym-161395"></a>

## FSourceFilterTrace::RetrieveFilterbyId

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Public/SourceFilterTrace.h, строка 54 · prototype

```
UE_API UDataSourceFilter * FSourceFilterTrace::RetrieveFilterbyId(uint64 FilterId)
```

[Разбор связанной реализации](symbols-0162.md#sym-161241)

Комментарий исходника

```
Tries to retrieve a UDataSourceFilter instance according to its Object Identifier
```

<a id="sym-161396"></a>

## FSourceFilterTrace::RetrieveWorldById

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Public/SourceFilterTrace.h, строка 56 · prototype

```
UE_API UWorld * FSourceFilterTrace::RetrieveWorldById(uint64 WorldId)
```

[Разбор связанной реализации](symbols-0162.md#sym-161242)

Комментарий исходника

```
Tries to retrieve a UWorld instance according to its Object Identifier
```

<a id="sym-161397"></a>

## FTraceSourceFiltering::Initialize

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Public/TraceSourceFiltering.h, строка 17 · prototype

```
UE_API void FTraceSourceFiltering::Initialize()
```

[Разбор связанной реализации](symbols-0162.md#sym-161276)

<a id="sym-161398"></a>

## FTraceSourceFiltering::Get

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Public/TraceSourceFiltering.h, строка 18 · prototype

```
UE_API FTraceSourceFiltering & FTraceSourceFiltering::Get()
```

[Разбор связанной реализации](symbols-0162.md#sym-161277)

<a id="sym-161399"></a>

## FTraceSourceFiltering::GetFilterCollection

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Public/TraceSourceFiltering.h, строка 21 · prototype

```
UE_API USourceFilterCollection * FTraceSourceFiltering::GetFilterCollection()
```

[Разбор связанной реализации](symbols-0162.md#sym-161278)

Комментарий исходника

```
Returns the running instance its Filter Collection, containing active set of filters
```

<a id="sym-161400"></a>

## FTraceSourceFiltering::GetSettings

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Public/TraceSourceFiltering.h, строка 23 · prototype

```
UE_API UTraceSourceFilteringSettings * FTraceSourceFiltering::GetSettings()
```

[Разбор связанной реализации](symbols-0162.md#sym-161279)

Комментарий исходника

```
Returns the running instance its Filtering Settings
```

<a id="sym-161401"></a>

## FTraceSourceFiltering::ProcessRemoteCommand

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Public/TraceSourceFiltering.h, строка 26 · prototype

```
UE_API void FTraceSourceFiltering::ProcessRemoteCommand(const FString & Command,const TArray<FString> & Arguments)
```

[Разбор связанной реализации](symbols-0162.md#sym-161285)

Комментарий исходника

```
Processes an received filtering command, altering the Filter Collection and or Settings accordingly
```

<a id="sym-161402"></a>

## FTraceSourceFiltering::AddReferencedObjects

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Public/TraceSourceFiltering.h, строка 29 · prototype

```
UE_API void FTraceSourceFiltering::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0162.md#sym-161286)

Комментарий исходника

```
Begin FGCObject overrides
```

<a id="sym-161403"></a>

## FTraceSourceFiltering::GetReferencerName

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Public/TraceSourceFiltering.h, строка 30 · function

```
FString FTraceSourceFiltering::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FTraceSourceFiltering". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает TEXT("FTraceSourceFiltering")
```

<a id="sym-161404"></a>

## FTraceSourceFiltering::FTraceSourceFiltering

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Public/TraceSourceFiltering.h, строка 36 · prototype

```
UE_API FTraceSourceFiltering::FTraceSourceFiltering()
```

[Разбор связанной реализации](symbols-0162.md#sym-161275)

<a id="sym-161405"></a>

## FTraceSourceFiltering::PopulateRemoteTraceCommands

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Public/TraceSourceFiltering.h, строка 37 · prototype

```
UE_API void FTraceSourceFiltering::PopulateRemoteTraceCommands()
```

[Разбор связанной реализации](symbols-0162.md#sym-161287)

<a id="sym-161406"></a>

## FTraceSourceFilteringTestBase::FTraceSourceFilteringTestBase

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Public/TraceSourceFilteringTestBase.h, строка 22 · function

```
FTraceSourceFilteringTestBase::FTraceSourceFilteringTestBase(const FString & InName,bool bIsComplex)
```

AST · строки 22–22

```
22 Инициализирует — : FAutomationTestBase(InName, bIsComplex), NumTicks(1)
22 Пустое тело функции.
```

<a id="sym-161407"></a>

## FTraceSourceFilteringTestBase::~FTraceSourceFilteringTestBase

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Public/TraceSourceFilteringTestBase.h, строка 23 · prototype

```
FTraceSourceFilteringTestBase::~FTraceSourceFilteringTestBase()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-161408"></a>

## FTraceSourceFilteringTestBase::GetTestFlags

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Public/TraceSourceFilteringTestBase.h, строка 26 · function

```
EAutomationTestFlags FTraceSourceFilteringTestBase::GetTestFlags() const
```

AST · строки 26–26

```
26 Возвращает EAutomationTestFlags_ApplicationContextMask | EAutomationTestFlags::EngineFilter
```

<a id="sym-161409"></a>

## FTraceSourceFilteringTestBase::IsStressTest

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Public/TraceSourceFilteringTestBase.h, строка 27 · function

```
bool FTraceSourceFilteringTestBase::IsStressTest() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 27–27

```
27 Возвращает false
```

<a id="sym-161410"></a>

## FTraceSourceFilteringTestBase::GetRequiredDeviceNum

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Public/TraceSourceFilteringTestBase.h, строка 28 · function

```
uint32 FTraceSourceFilteringTestBase::GetRequiredDeviceNum() const
```

AST · строки 28–28

```
28 Возвращает 1
```

<a id="sym-161411"></a>

## FTraceSourceFilteringTestBase::RunTest

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Public/TraceSourceFilteringTestBase.h, строка 29 · prototype

```
bool FTraceSourceFilteringTestBase::RunTest(const FString & Parameters)
```

[Разбор связанной реализации](symbols-0162.md#sym-161303)

<a id="sym-161412"></a>

## FTraceSourceFilteringTestBase::IFilter::~IFilter

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Public/TraceSourceFilteringTestBase.h, строка 37 · prototype

```
FTraceSourceFilteringTestBase::IFilter::~IFilter()
```

Явное объявление · строки 37–37

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-161413"></a>

## FTraceSourceFilteringTestBase::FFilter::operator ->

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Public/TraceSourceFilteringTestBase.h, строка 46 · function

```
T * FTraceSourceFilteringTestBase::FFilter::operator ->() const
```

AST · строки 46–49

```
48 Возвращает Filter
```

<a id="sym-161414"></a>

## FTraceSourceFilteringTestBase::FFilter::operator *

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Public/TraceSourceFilteringTestBase.h, строка 51 · function

```
T * FTraceSourceFilteringTestBase::FFilter::operator *() const
```

AST · строки 51–54

```
53 Возвращает Filter
```

<a id="sym-161415"></a>

## FTraceSourceFilteringTestBase::FFilter::FFilter

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Public/TraceSourceFilteringTestBase.h, строка 57 · function

```
FTraceSourceFilteringTestBase::FFilter::FFilter(T * InFilter)
```

AST · строки 57–60

```
57 Инициализирует — : Filter(InFilter)
58 Пустое тело функции.
```

<a id="sym-161416"></a>

## FTraceSourceFilteringTestBase::FFilter::~FFilter

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Public/TraceSourceFilteringTestBase.h, строка 61 · prototype

```
FTraceSourceFilteringTestBase::FFilter::~FFilter()
```

Явное объявление · строки 61–61

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-161417"></a>

## FTraceSourceFilteringTestBase::FFilterSet::InsertFilter

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Public/TraceSourceFilteringTestBase.h, строка 72 · function

```
FFilterSet & FTraceSourceFilteringTestBase::FFilterSet::InsertFilter(FFilter<T> & Filter)
```

Границы Ctags · строки 72–76

```
74 Вызывает Collection->MoveFilter(*Filter, Set)
75 Возвращает *this
```

<a id="sym-161418"></a>

## FTraceSourceFilteringTestBase::FFilterSet::InsertFilter

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Public/TraceSourceFilteringTestBase.h, строка 78 · function

```
FFilterSet & FTraceSourceFilteringTestBase::FFilterSet::InsertFilter(FFilterSet & FilterSet)
```

Границы Ctags · строки 78–82

```
80 Вызывает Collection->MoveFilter(FilterSet.Set, Set)
81 Возвращает *this
```

<a id="sym-161419"></a>

## FTraceSourceFilteringTestBase::FFilterSet::FFilterSet

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Public/TraceSourceFilteringTestBase.h, строка 85 · function

```
FTraceSourceFilteringTestBase::FFilterSet::FFilterSet(USourceFilterCollection * InCollection,EFilterSetMode InMode)
```

AST · строки 85–88

```
85 Инициализирует — : Collection(InCollection)
87 Записывает в Set значение Collection->MakeEmptyFilterSet(InMode)
```

<a id="sym-161420"></a>

## FTraceSourceFilteringTestBase::SetupTest

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Public/TraceSourceFilteringTestBase.h, строка 102 · prototype

```
void FTraceSourceFilteringTestBase::SetupTest(const FString & Parameters)
```

Явное объявление · строки 102–102

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-161421"></a>

## FTraceSourceFilteringTestBase::AddFilterSet

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Public/TraceSourceFilteringTestBase.h, строка 105 · prototype

```
FFilterSet & FTraceSourceFilteringTestBase::AddFilterSet(EFilterSetMode InMode)
```

[Разбор связанной реализации](symbols-0162.md#sym-161307)

Комментарий исходника

```
Adds a filter set, with the provided mode to the setup
```

<a id="sym-161422"></a>

## FTraceSourceFilteringTestBase::AddFilter

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Public/TraceSourceFilteringTestBase.h, строка 109 · function

```
FFilter<T> & FTraceSourceFilteringTestBase::AddFilter()
```

Границы Ctags · строки 109–116

```
111 Вызывает ensure(T::StaticClass()->template IsChildOf<UDataSourceFilter>())
112 Объявляет — T* FilterObj = CastChecked<T>(FilterCollection->AddFilterOfClass(T::StaticClass()));
113 Объявляет — FFilter<T>* Filter = new FFilter<T>(FilterObj);
114 Вызывает Filters.Add(Filter)
115 Возвращает *Filter
```

<a id="sym-161423"></a>

## FTraceSourceFilteringTestBase::AddActor

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Public/TraceSourceFilteringTestBase.h, строка 120 · function

```
T * FTraceSourceFilteringTestBase::AddActor(bool bExpectedFilteringState)
```

AST · строки 120–126

```
122 Объявляет — T* Actor = World->SpawnActor<T>();
123 Вызывает ActorExpectedFilterResults.Add(Actor, bExpectedFilteringState)
125 Возвращает Actor
```

<a id="sym-161424"></a>

## FTraceSourceFilteringTestBase::Init

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Public/TraceSourceFilteringTestBase.h, строка 129 · prototype

```
void FTraceSourceFilteringTestBase::Init()
```

[Разбор связанной реализации](symbols-0162.md#sym-161304)

<a id="sym-161425"></a>

## FTraceSourceFilteringTestBase::TickFiltering

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Public/TraceSourceFilteringTestBase.h, строка 130 · prototype

```
void FTraceSourceFilteringTestBase::TickFiltering()
```

[Разбор связанной реализации](symbols-0162.md#sym-161308)

<a id="sym-161426"></a>

## FTraceSourceFilteringTestBase::ManualTick

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Public/TraceSourceFilteringTestBase.h, строка 131 · prototype

```
void FTraceSourceFilteringTestBase::ManualTick()
```

[Разбор связанной реализации](symbols-0162.md#sym-161309)

<a id="sym-161427"></a>

## FTraceSourceFilteringTestBase::CompareExpectedResults

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Public/TraceSourceFilteringTestBase.h, строка 132 · prototype

```
bool FTraceSourceFilteringTestBase::CompareExpectedResults()
```

[Разбор связанной реализации](symbols-0162.md#sym-161310)

<a id="sym-161428"></a>

## FTraceSourceFilteringTestBase::Cleanup

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Public/TraceSourceFilteringTestBase.h, строка 133 · prototype

```
void FTraceSourceFilteringTestBase::Cleanup()
```

[Разбор связанной реализации](symbols-0162.md#sym-161305)

<a id="sym-161429"></a>

## FTraceSourceFilteringTestBase::Reset

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Public/TraceSourceFilteringTestBase.h, строка 134 · prototype

```
void FTraceSourceFilteringTestBase::Reset()
```

[Разбор связанной реализации](symbols-0162.md#sym-161306)

<a id="sym-161430"></a>

## FTraceWorldFiltering::DECLARE_MULTICAST_DELEGATE

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Public/TraceWorldFiltering.h, строка 14 · prototype

```
FTraceWorldFiltering::DECLARE_MULTICAST_DELEGATE(FTraceWorldFilterStateChanged)
```

Явное объявление · строки 14–14

```
Объявляет многоадресный делегат. Аргументы объявления — (FTraceWorldFilterStateChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-161431"></a>

## FTraceWorldFiltering::Initialize

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Public/TraceWorldFiltering.h, строка 16 · prototype

```
UE_API void FTraceWorldFiltering::Initialize()
```

[Разбор связанной реализации](symbols-0162.md#sym-161311)

<a id="sym-161432"></a>

## FTraceWorldFiltering::Destroy

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Public/TraceWorldFiltering.h, строка 17 · prototype

```
UE_API void FTraceWorldFiltering::Destroy()
```

[Разбор связанной реализации](symbols-0162.md#sym-161312)

<a id="sym-161433"></a>

## FTraceWorldFiltering::GetWorldSourceFilterManager

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Public/TraceWorldFiltering.h, строка 20 · prototype

```
UE_API const FSourceFilterManager * FTraceWorldFiltering::GetWorldSourceFilterManager(const UWorld * World)
```

[Разбор связанной реализации](symbols-0162.md#sym-161313)

Комментарий исходника

```
Retrieve a FSourceFilterManager instance representing the source filtering for a specific, provided) World instance
```

<a id="sym-161434"></a>

## FTraceWorldFiltering::GetWorlds

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Public/TraceWorldFiltering.h, строка 23 · prototype

```
UE_API const TArray<const UWorld * > & FTraceWorldFiltering::GetWorlds()
```

[Разбор связанной реализации](symbols-0162.md#sym-161314)

Комментарий исходника

```
Return all Worlds currently tracked for Filtering
```

<a id="sym-161435"></a>

## FTraceWorldFiltering::IsWorldTypeTraceable

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Public/TraceWorldFiltering.h, строка 26 · prototype

```
UE_API bool FTraceWorldFiltering::IsWorldTypeTraceable(EWorldType::Type InType)
```

[Разбор связанной реализации](symbols-0162.md#sym-161315)

Комментарий исходника

```
Check whether or not a specific World Type can output Trace Data (not filtered out)
```

<a id="sym-161436"></a>

## FTraceWorldFiltering::IsWorldNetModeTraceable

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Public/TraceWorldFiltering.h, строка 28 · prototype

```
UE_API bool FTraceWorldFiltering::IsWorldNetModeTraceable(ENetMode InNetMode)
```

[Разбор связанной реализации](symbols-0162.md#sym-161316)

Комментарий исходника

```
Check whether or not a specific World's Net Mode can output Trace Data (not filtered out)
```

<a id="sym-161437"></a>

## FTraceWorldFiltering::SetStateByWorldType

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Public/TraceWorldFiltering.h, строка 31 · prototype

```
UE_API void FTraceWorldFiltering::SetStateByWorldType(EWorldType::Type WorldType,bool bState)
```

[Разбор связанной реализации](symbols-0162.md#sym-161317)

Комментарий исходника

```
Set whether or not a specific World Type should be filtered out (or in)
```

<a id="sym-161438"></a>

## FTraceWorldFiltering::SetStateByWorldNetMode

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Public/TraceWorldFiltering.h, строка 33 · prototype

```
UE_API void FTraceWorldFiltering::SetStateByWorldNetMode(ENetMode NetMode,bool bState)
```

[Разбор связанной реализации](symbols-0162.md#sym-161318)

Комментарий исходника

```
Set whether or not a specific World Net Mode should be filtered out (or in)
```

<a id="sym-161439"></a>

## FTraceWorldFiltering::SetWorldState

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Public/TraceWorldFiltering.h, строка 35 · prototype

```
UE_API void FTraceWorldFiltering::SetWorldState(const UWorld * InWorld,bool bState)
```

[Разбор связанной реализации](symbols-0162.md#sym-161319)

Комментарий исходника

```
Set whether or not a specific UWorld instance's filtering state
```

<a id="sym-161440"></a>

## FTraceWorldFiltering::GetWorldDisplayString

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Public/TraceWorldFiltering.h, строка 38 · prototype

```
UE_API void FTraceWorldFiltering::GetWorldDisplayString(const UWorld * InWorld,FString & OutDisplayString)
```

[Разбор связанной реализации](symbols-0162.md#sym-161320)

Комментарий исходника

```
Returns a user facing display string for the provided UWorld instance
```

<a id="sym-161441"></a>

## FTraceWorldFiltering::OnFilterStateChanged

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Public/TraceWorldFiltering.h, строка 41 · prototype

```
UE_API FTraceWorldFilterStateChanged & FTraceWorldFiltering::OnFilterStateChanged()
```

[Разбор связанной реализации](symbols-0162.md#sym-161321)

Комментарий исходника

```
Delegate which will be broadcast whenever the filtering state for any world (type, netmode) changes
```

<a id="sym-161442"></a>

## FTraceWorldFiltering::OnWorldInit

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Public/TraceWorldFiltering.h, строка 45 · prototype

```
UE_API void FTraceWorldFiltering::OnWorldInit(UWorld * World,const UWorld::InitializationValues IVS)
```

[Разбор связанной реализации](symbols-0162.md#sym-161322)

Комментарий исходника

```
Callbacks used to keep tracking of active (alive) UWorld instances
```

<a id="sym-161443"></a>

## FTraceWorldFiltering::OnWorldPostInit

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Public/TraceWorldFiltering.h, строка 46 · prototype

```
UE_API void FTraceWorldFiltering::OnWorldPostInit(UWorld * World,const UWorld::InitializationValues IVS)
```

[Разбор связанной реализации](symbols-0162.md#sym-161323)

<a id="sym-161444"></a>

## FTraceWorldFiltering::OnWorldCleanup

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Public/TraceWorldFiltering.h, строка 47 · prototype

```
UE_API void FTraceWorldFiltering::OnWorldCleanup(UWorld * World,bool bSessionEnded,bool bCleanupResources)
```

[Разбор связанной реализации](symbols-0162.md#sym-161324)

<a id="sym-161445"></a>

## FTraceWorldFiltering::RemoveWorld

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Public/TraceWorldFiltering.h, строка 48 · prototype

```
UE_API void FTraceWorldFiltering::RemoveWorld(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0162.md#sym-161325)

<a id="sym-161446"></a>

## FTraceWorldFiltering::UpdateWorldFiltering

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/Public/TraceWorldFiltering.h, строка 50 · prototype

```
UE_API void FTraceWorldFiltering::UpdateWorldFiltering()
```

[Разбор связанной реализации](symbols-0162.md#sym-161326)

<a id="sym-161447"></a>

## FMyPluginStruct::GENERATED_USTRUCT_BODY

Plugins/Developer/UObjectPlugin/Source/UObjectPlugin/Classes/MyPluginObject.h, строка 17 · prototype

```
FMyPluginStruct::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-161448"></a>

## UMyPluginObject::UMyPluginObject

Plugins/Developer/UObjectPlugin/Source/UObjectPlugin/Private/MyPluginObject.cpp, строка 7 · function

```
UMyPluginObject::UMyPluginObject(const FObjectInitializer & ObjectInitializer)
```

AST · строки 7–10

```
8 Инициализирует — : Super( ObjectInitializer )
9 Пустое тело функции.
```

<a id="sym-161449"></a>

## FUObjectPlugin::StartupModule

Plugins/Developer/UObjectPlugin/Source/UObjectPlugin/Private/UObjectPlugin.cpp, строка 11 · prototype

```
void FUObjectPlugin::StartupModule()
```

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-161450"></a>

## FUObjectPlugin::ShutdownModule

Plugins/Developer/UObjectPlugin/Source/UObjectPlugin/Private/UObjectPlugin.cpp, строка 12 · prototype

```
void FUObjectPlugin::ShutdownModule()
```

[Разбор связанной реализации](symbols-0162.md#sym-161452)

<a id="sym-161451"></a>

## IMPLEMENT_MODULE

Plugins/Developer/UObjectPlugin/Source/UObjectPlugin/Private/UObjectPlugin.cpp, строка 15 · function

```
IMPLEMENT_MODULE(FUObjectPlugin,UObjectPlugin)
```

Границы Ctags · строки 15–22

```
20 Пустое тело функции.
```

<a id="sym-161452"></a>

## FUObjectPlugin::ShutdownModule

Plugins/Developer/UObjectPlugin/Source/UObjectPlugin/Private/UObjectPlugin.cpp, строка 25 · function

```
void FUObjectPlugin::ShutdownModule()
```

AST · строки 25–29

```
26 Пустое тело функции.
```

<a id="sym-161453"></a>

## IUObjectPlugin::Get

Plugins/Developer/UObjectPlugin/Source/UObjectPlugin/Public/IUObjectPlugin.h, строка 24 · function

```
IUObjectPlugin & IUObjectPlugin::Get()
```

Границы Ctags · строки 24–27

```
26 Возвращает FModuleManager::LoadModuleChecked< IUObjectPlugin >( "UObjectPlugin" )
```

<a id="sym-161454"></a>

## IUObjectPlugin::IsAvailable

Plugins/Developer/UObjectPlugin/Source/UObjectPlugin/Public/IUObjectPlugin.h, строка 34 · function

```
bool IUObjectPlugin::IsAvailable()
```

AST · строки 34–37

```
36 Возвращает FModuleManager::Get().IsModuleLoaded( "UObjectPlugin" )
```

<a id="sym-161455"></a>

## LLM_DEFINE_TAG

Plugins/Developer/VisualStudioCodeSourceCodeAccess/Source/VisualStudioCodeSourceCodeAccess/Private/VisualStudioCodeSourceCodeAccessModule.cpp, строка 9 · prototype

```
LLM_DEFINE_TAG(VisualStudioCodeSourceCodeAccess)
```

[Одноимённые определения макроса](macros.md#macro-1525)

<a id="sym-161456"></a>

## IMPLEMENT_MODULE

Plugins/Developer/VisualStudioCodeSourceCodeAccess/Source/VisualStudioCodeSourceCodeAccess/Private/VisualStudioCodeSourceCodeAccessModule.cpp, строка 11 · prototype

```
IMPLEMENT_MODULE(FVisualStudioCodeSourceCodeAccessModule,VisualStudioCodeSourceCodeAccess)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-161457"></a>

## FVisualStudioCodeSourceCodeAccessModule::FVisualStudioCodeSourceCodeAccessModule

Plugins/Developer/VisualStudioCodeSourceCodeAccess/Source/VisualStudioCodeSourceCodeAccess/Private/VisualStudioCodeSourceCodeAccessModule.cpp, строка 15 · function

```
FVisualStudioCodeSourceCodeAccessModule::FVisualStudioCodeSourceCodeAccessModule()
```

AST · строки 15–18

```
16 Инициализирует — : VisualStudioCodeSourceCodeAccessor(MakeShareable(new FVisualStudioCodeSourceCodeAccessor()))
17 Пустое тело функции.
```

<a id="sym-161458"></a>

## FVisualStudioCodeSourceCodeAccessModule::StartupModule

Plugins/Developer/VisualStudioCodeSourceCodeAccess/Source/VisualStudioCodeSourceCodeAccess/Private/VisualStudioCodeSourceCodeAccessModule.cpp, строка 20 · function

```
void FVisualStudioCodeSourceCodeAccessModule::StartupModule()
```

AST · строки 20–28

```
22 Вызывает LLM_SCOPE_BYTAG(VisualStudioCodeSourceCodeAccess)
24 Вызывает VisualStudioCodeSourceCodeAccessor->Startup()
27 Вызывает IModularFeatures::Get().RegisterModularFeature(TEXT("SourceCodeAccessor"), &VisualStudioCodeSourceCodeAccessor.Get() )
```

<a id="sym-161459"></a>

## FVisualStudioCodeSourceCodeAccessModule::ShutdownModule

Plugins/Developer/VisualStudioCodeSourceCodeAccess/Source/VisualStudioCodeSourceCodeAccess/Private/VisualStudioCodeSourceCodeAccessModule.cpp, строка 30 · function

```
void FVisualStudioCodeSourceCodeAccessModule::ShutdownModule()
```

AST · строки 30–36

```
33 Вызывает IModularFeatures::Get().UnregisterModularFeature(TEXT("SourceCodeAccessor"), &VisualStudioCodeSourceCodeAccessor.Get())
35 Вызывает VisualStudioCodeSourceCodeAccessor->Shutdown()
```

<a id="sym-161460"></a>

## FVisualStudioCodeSourceCodeAccessModule::GetAccessor

Plugins/Developer/VisualStudioCodeSourceCodeAccess/Source/VisualStudioCodeSourceCodeAccess/Private/VisualStudioCodeSourceCodeAccessModule.cpp, строка 38 · function

```
FVisualStudioCodeSourceCodeAccessor & FVisualStudioCodeSourceCodeAccessModule::GetAccessor()
```

Возвращает результат VisualStudioCodeSourceCodeAccessor.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 38–41

```
40 Возвращает VisualStudioCodeSourceCodeAccessor.Get()
```

<a id="sym-161461"></a>

## FVisualStudioCodeSourceCodeAccessModule::FVisualStudioCodeSourceCodeAccessModule

Plugins/Developer/VisualStudioCodeSourceCodeAccess/Source/VisualStudioCodeSourceCodeAccess/Private/VisualStudioCodeSourceCodeAccessModule.h, строка 13 · prototype

```
FVisualStudioCodeSourceCodeAccessModule::FVisualStudioCodeSourceCodeAccessModule()
```

[Разбор связанной реализации](symbols-0162.md#sym-161457)

<a id="sym-161462"></a>

## FVisualStudioCodeSourceCodeAccessModule::StartupModule

Plugins/Developer/VisualStudioCodeSourceCodeAccess/Source/VisualStudioCodeSourceCodeAccess/Private/VisualStudioCodeSourceCodeAccessModule.h, строка 16 · prototype

```
void FVisualStudioCodeSourceCodeAccessModule::StartupModule()
```

[Разбор связанной реализации](symbols-0162.md#sym-161458)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-161463"></a>

## FVisualStudioCodeSourceCodeAccessModule::ShutdownModule

Plugins/Developer/VisualStudioCodeSourceCodeAccess/Source/VisualStudioCodeSourceCodeAccess/Private/VisualStudioCodeSourceCodeAccessModule.h, строка 17 · prototype

```
void FVisualStudioCodeSourceCodeAccessModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0162.md#sym-161459)

<a id="sym-161464"></a>

## FVisualStudioCodeSourceCodeAccessModule::GetAccessor

Plugins/Developer/VisualStudioCodeSourceCodeAccess/Source/VisualStudioCodeSourceCodeAccess/Private/VisualStudioCodeSourceCodeAccessModule.h, строка 19 · prototype

```
FVisualStudioCodeSourceCodeAccessor & FVisualStudioCodeSourceCodeAccessModule::GetAccessor()
```

[Разбор связанной реализации](symbols-0162.md#sym-161460)

<a id="sym-161465"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Developer/VisualStudioCodeSourceCodeAccess/Source/VisualStudioCodeSourceCodeAccess/Private/VisualStudioCodeSourceCodeAccessor.cpp, строка 22 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogVSCodeAccessor,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-161466"></a>

## MakePath

Plugins/Developer/VisualStudioCodeSourceCodeAccess/Source/VisualStudioCodeSourceCodeAccess/Private/VisualStudioCodeSourceCodeAccessor.cpp, строка 31 · function

```
FString MakePath(const FString & InPath)
```

AST · строки 31–34

```
33 Возвращает TEXT("\"") + InPath.ReplaceQuotesWithEscapedQuotes() + TEXT("\"")
```

<a id="sym-161467"></a>

## FVisualStudioCodeSourceCodeAccessor::GetSolutionPath

Plugins/Developer/VisualStudioCodeSourceCodeAccess/Source/VisualStudioCodeSourceCodeAccess/Private/VisualStudioCodeSourceCodeAccessor.cpp, строка 36 · function

```
FString FVisualStudioCodeSourceCodeAccessor::GetSolutionPath() const
```

AST · строки 36–65

```
38 Объявляет — FScopeLock Lock(&CachedSolutionPathCriticalSection);
40 Если (IsInGameThread())
42   Объявляет — FString PrimaryProjectPath;
43   Если (!FFileHelper::LoadFileToString(PrimaryProjectPath, *(FPaths::EngineIntermediateDir() / TEXT("ProjectFiles") / TEXT("PrimaryProjectPath.txt"))) || (PrimaryProjectPath.TrimStartAndEndInline(), PrimaryProjectPath.IsEmpty()))
46     Объявляет — const FProjectDescriptor* CurrentProject = IProjectManager::Get().GetCurrentProject();
47     Объявляет — const FString ProjectDir = FPaths::ConvertRelativePathToFull(FPaths::ProjectDir());
49     Если ((CurrentProject == nullptr || CurrentProject->Modules.Num() == 0) || !FUProjectDictionary::GetDefault().IsForeignProject(ProjectDir))
51       Записывает в PrimaryProjectPath значение FPaths::RootDir() / TEXT("UE5")
53     Иначе
55       Объявляет — const FString BaseName = FApp::HasProjectName() ? FApp::GetProjectName() : FPaths::GetBaseFilename(ProjectDir);
56       Записывает в PrimaryProjectPath значение ProjectDir / BaseName
60   Записывает в CachedSolutionPath значение PrimaryProjectPath + GVSCodeWorkspaceExtension
61   Вызывает FPaths::NormalizeFilename(CachedSolutionPath)
64 Возвращает CachedSolutionPath
```

<a id="sym-161468"></a>

## OnModuleCompileStarted

Plugins/Developer/VisualStudioCodeSourceCodeAccess/Source/VisualStudioCodeSourceCodeAccess/Private/VisualStudioCodeSourceCodeAccessor.cpp, строка 68 · function

```
void OnModuleCompileStarted(bool bIsAsyncCompile)
```

AST · строки 68–72

```
70 Объявляет — FVisualStudioCodeSourceCodeAccessModule& VisualStudioCodeSourceCodeAccessModule = FModuleManager::LoadModuleChecked<FVisualStudioCodeSourceCodeAccessModule>(TEXT("VisualStudioCodeSourceCodeAccess"));
71 Вызывает VisualStudioCodeSourceCodeAccessModule.GetAccessor().SaveAllOpenDocuments()
```

<a id="sym-161469"></a>

## FVisualStudioCodeSourceCodeAccessor::Startup

Plugins/Developer/VisualStudioCodeSourceCodeAccess/Source/VisualStudioCodeSourceCodeAccess/Private/VisualStudioCodeSourceCodeAccessor.cpp, строка 74 · function

```
void FVisualStudioCodeSourceCodeAccessor::Startup()
```

AST · строки 74–78

```
76 Вызывает GetSolutionPath()
77 Вызывает RefreshAvailability()
```

<a id="sym-161470"></a>

## FVisualStudioCodeSourceCodeAccessor::RefreshAvailability

Plugins/Developer/VisualStudioCodeSourceCodeAccess/Source/VisualStudioCodeSourceCodeAccess/Private/VisualStudioCodeSourceCodeAccessor.cpp, строка 80 · function

```
void FVisualStudioCodeSourceCodeAccessor::RefreshAvailability()
```

AST с фрагментами · строки 80–126

```
82 Ветка препроцессора — #if PLATFORM_WINDOWS
83   Объявляет — FString IDEPath;
85   Если (!FWindowsPlatformMisc::QueryRegKey(HKEY_CURRENT_USER, TEXT("SOFTWARE\\Classes\\Applications\\Code.exe\\shell\\open\\command\\"), TEXT(""), IDEPath))
87     Вызывает FWindowsPlatformMisc::QueryRegKey(HKEY_LOCAL_MACHINE, TEXT("SOFTWARE\\Classes\\Applications\\Code.exe\\shell\\open\\command\\"), TEXT(""), IDEPath)
90   Объявляет — FString PatternString(TEXT("\"(.*)\" \".*\""));
91   Объявляет — FRegexPattern Pattern(PatternString);
92   Объявляет — FRegexMatcher Matcher(Pattern, IDEPath);
93   Если (Matcher.FindNext())
95     Объявляет — FString URL = Matcher.GetCaptureGroup(1);
96     Если (FPaths::FileExists(URL))
98       Записывает в Location.URL значение URL
101   Ветка препроцессора — #elif PLATFORM_LINUX
102     Объявляет — FString OutURL;
103     Объявляет — int32 ReturnCode = -1;
105     Вызывает FPlatformProcess::ExecProcess(TEXT("/usr/bin/env"), TEXT("bash -c \"type -p code\""), &ReturnCode, &OutURL, nullptr)
106     Если (ReturnCode == 0)
108       Записывает в Location.URL значение OutURL.TrimStartAndEnd()
110     Иначе
113       Объявляет — FString URL = TEXT("/usr/bin/code");
114       Если (FPaths::FileExists(URL))
116         Записывает в Location.URL значение URL
119     Ветка препроцессора — #elif PLATFORM_MAC
120       Объявляет — NSURL* AppURL = [[NSWorkspace sharedWorkspace] URLForApplicationWithBundleIdentifier:@"com.microsoft.VSCode"];
121       Если (AppURL != nullptr)
123         Записывает в Location.URL значение FString([AppURL path])
```

<a id="sym-161471"></a>

## FVisualStudioCodeSourceCodeAccessor::Shutdown

Plugins/Developer/VisualStudioCodeSourceCodeAccess/Source/VisualStudioCodeSourceCodeAccess/Private/VisualStudioCodeSourceCodeAccessor.cpp, строка 128 · function

```
void FVisualStudioCodeSourceCodeAccessor::Shutdown()
```

AST · строки 128–130

```
129 Пустое тело функции.
```

<a id="sym-161472"></a>

## FVisualStudioCodeSourceCodeAccessor::OpenSourceFiles

Plugins/Developer/VisualStudioCodeSourceCodeAccess/Source/VisualStudioCodeSourceCodeAccess/Private/VisualStudioCodeSourceCodeAccessor.cpp, строка 132 · function

```
bool FVisualStudioCodeSourceCodeAccessor::OpenSourceFiles(const TArray<FString> & AbsoluteSourcePaths)
```

AST · строки 132–149

```
134 Если (Location.IsValid())
136   Объявляет — FString SolutionDir = GetSolutionPath();
137   Объявляет — TArray<FString> Args;
138   Вызывает Args.Add(MakePath(SolutionDir))
140   Перебор — for (const FString& SourcePath : AbsoluteSourcePaths)
142     Вызывает Args.Add(MakePath(SourcePath))
145   Возвращает Launch(Args)
148 Возвращает false
```

<a id="sym-161473"></a>

## FVisualStudioCodeSourceCodeAccessor::AddSourceFiles

Plugins/Developer/VisualStudioCodeSourceCodeAccess/Source/VisualStudioCodeSourceCodeAccess/Private/VisualStudioCodeSourceCodeAccessor.cpp, строка 151 · function

```
bool FVisualStudioCodeSourceCodeAccessor::AddSourceFiles(const TArray<FString> & AbsoluteSourcePaths,const TArray<FString> & AvailableModules)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 151–155

```
154 Возвращает true
```

<a id="sym-161474"></a>

## FVisualStudioCodeSourceCodeAccessor::OpenFileAtLine

Plugins/Developer/VisualStudioCodeSourceCodeAccess/Source/VisualStudioCodeSourceCodeAccess/Private/VisualStudioCodeSourceCodeAccessor.cpp, строка 157 · function

```
bool FVisualStudioCodeSourceCodeAccessor::OpenFileAtLine(const FString & FullPath,int32 LineNumber,int32 ColumnNumber)
```

AST · строки 157–174

```
159 Если (Location.IsValid())
162   Записывает в LineNumber значение LineNumber > 0 ? LineNumber : 1
163   Записывает в ColumnNumber значение ColumnNumber > 0 ? ColumnNumber : 1
165   Объявляет — FString SolutionDir = GetSolutionPath();
166   Объявляет — TArray<FString> Args;
167   Вызывает Args.Add(MakePath(SolutionDir))
168   Вызывает Args.Add(TEXT("-g"))
169   Вызывает Args.Add(MakePath(FullPath + FString::Printf(TEXT(":%d:%d"), LineNumber, ColumnNumber)))
170   Возвращает Launch(Args)
173 Возвращает false
```

<a id="sym-161475"></a>

## FVisualStudioCodeSourceCodeAccessor::CanAccessSourceCode

Plugins/Developer/VisualStudioCodeSourceCodeAccess/Source/VisualStudioCodeSourceCodeAccess/Private/VisualStudioCodeSourceCodeAccessor.cpp, строка 176 · function

```
bool FVisualStudioCodeSourceCodeAccessor::CanAccessSourceCode() const
```

Возвращает результат Location.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 176–180

```
179 Возвращает Location.IsValid()
```

<a id="sym-161476"></a>

## FVisualStudioCodeSourceCodeAccessor::GetFName

Plugins/Developer/VisualStudioCodeSourceCodeAccess/Source/VisualStudioCodeSourceCodeAccess/Private/VisualStudioCodeSourceCodeAccessor.cpp, строка 182 · function

```
FName FVisualStudioCodeSourceCodeAccessor::GetFName() const
```

Возвращает результат FName с аргументами "VisualStudioCode". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 182–185

```
184 Возвращает FName("VisualStudioCode")
```

<a id="sym-161477"></a>

## FVisualStudioCodeSourceCodeAccessor::GetNameText

Plugins/Developer/VisualStudioCodeSourceCodeAccess/Source/VisualStudioCodeSourceCodeAccess/Private/VisualStudioCodeSourceCodeAccessor.cpp, строка 187 · function

```
FText FVisualStudioCodeSourceCodeAccessor::GetNameText() const
```

Возвращает результат LOCTEXT с аргументами "VisualStudioDisplayName", "Visual Studio Code". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 187–190

```
189 Возвращает LOCTEXT("VisualStudioDisplayName", "Visual Studio Code")
```

<a id="sym-161478"></a>

## FVisualStudioCodeSourceCodeAccessor::GetDescriptionText

Plugins/Developer/VisualStudioCodeSourceCodeAccess/Source/VisualStudioCodeSourceCodeAccess/Private/VisualStudioCodeSourceCodeAccessor.cpp, строка 192 · function

```
FText FVisualStudioCodeSourceCodeAccessor::GetDescriptionText() const
```

Возвращает результат LOCTEXT с аргументами "VisualStudioDisplayDesc", "Open source code files in Visual Studio Code". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 192–195

```
194 Возвращает LOCTEXT("VisualStudioDisplayDesc", "Open source code files in Visual Studio Code")
```

<a id="sym-161479"></a>

## FVisualStudioCodeSourceCodeAccessor::Tick

Plugins/Developer/VisualStudioCodeSourceCodeAccess/Source/VisualStudioCodeSourceCodeAccess/Private/VisualStudioCodeSourceCodeAccessor.cpp, строка 197 · function

```
void FVisualStudioCodeSourceCodeAccessor::Tick(const float DeltaTime)
```

AST · строки 197–199

```
198 Пустое тело функции.
```

<a id="sym-161480"></a>

## FVisualStudioCodeSourceCodeAccessor::OpenSolution

Plugins/Developer/VisualStudioCodeSourceCodeAccess/Source/VisualStudioCodeSourceCodeAccess/Private/VisualStudioCodeSourceCodeAccessor.cpp, строка 201 · function

```
bool FVisualStudioCodeSourceCodeAccessor::OpenSolution()
```

AST · строки 201–209

```
203 Если (Location.IsValid())
205   Возвращает OpenSolutionAtPath(GetSolutionPath())
208 Возвращает false
```

<a id="sym-161481"></a>

## FVisualStudioCodeSourceCodeAccessor::OpenSolutionAtPath

Plugins/Developer/VisualStudioCodeSourceCodeAccess/Source/VisualStudioCodeSourceCodeAccess/Private/VisualStudioCodeSourceCodeAccessor.cpp, строка 211 · function

```
bool FVisualStudioCodeSourceCodeAccessor::OpenSolutionAtPath(const FString & InSolutionPath)
```

AST · строки 211–228

```
213 Если (Location.IsValid())
215   Объявляет — FString SolutionPath = InSolutionPath;
217   Если (!SolutionPath.EndsWith(GVSCodeWorkspaceExtension))
219     Записывает в SolutionPath значение SolutionPath + GVSCodeWorkspaceExtension
222   Объявляет — TArray<FString> Args;
223   Вызывает Args.Add(MakePath(SolutionPath))
224   Возвращает Launch(Args)
227 Возвращает false
```

<a id="sym-161482"></a>

## FVisualStudioCodeSourceCodeAccessor::DoesSolutionExist

Plugins/Developer/VisualStudioCodeSourceCodeAccess/Source/VisualStudioCodeSourceCodeAccess/Private/VisualStudioCodeSourceCodeAccessor.cpp, строка 230 · function

```
bool FVisualStudioCodeSourceCodeAccessor::DoesSolutionExist() const
```

AST · строки 230–233

```
232 Возвращает FPaths::FileExists(GetSolutionPath())
```

<a id="sym-161483"></a>

## FVisualStudioCodeSourceCodeAccessor::SaveAllOpenDocuments

Plugins/Developer/VisualStudioCodeSourceCodeAccess/Source/VisualStudioCodeSourceCodeAccess/Private/VisualStudioCodeSourceCodeAccessor.cpp, строка 236 · function

```
bool FVisualStudioCodeSourceCodeAccessor::SaveAllOpenDocuments() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 236–239

```
238 Возвращает true
```

<a id="sym-161484"></a>

## FVisualStudioCodeSourceCodeAccessor::Launch

Plugins/Developer/VisualStudioCodeSourceCodeAccess/Source/VisualStudioCodeSourceCodeAccess/Private/VisualStudioCodeSourceCodeAccessor.cpp, строка 241 · function

```
bool FVisualStudioCodeSourceCodeAccessor::Launch(const TArray<FString> & InArgs)
```

AST · строки 241–266

```
243 Если (Location.IsValid())
245   Объявляет — FString ArgsString;
246   Перебор — for (const FString& Arg : InArgs)
248     Вызывает ArgsString.Append(Arg)
249     Вызывает ArgsString.Append(TEXT(" "))
252   Объявляет — uint32 ProcessID;
253   Объявляет — FProcHandle hProcess = FPlatformProcess::CreateProc(*Location.URL, *ArgsString, true, false, false, &ProcessID, 0, nullptr, nullptr, nullptr);
254   Если (hProcess.IsValid())
256     Вызывает FPlatformProcess::CloseProc(hProcess)
257     Возвращает true
259   Иначе
261     Возвращает false
265 Возвращает false
```

<a id="sym-161485"></a>

## FVisualStudioCodeSourceCodeAccessor::FVisualStudioCodeSourceCodeAccessor

Plugins/Developer/VisualStudioCodeSourceCodeAccess/Source/VisualStudioCodeSourceCodeAccess/Private/VisualStudioCodeSourceCodeAccessor.h, строка 9 · function

```
FVisualStudioCodeSourceCodeAccessor::FVisualStudioCodeSourceCodeAccessor()
```

AST · строки 9–11

```
10 Пустое тело функции.
```

<a id="sym-161486"></a>

## FVisualStudioCodeSourceCodeAccessor::Startup

Plugins/Developer/VisualStudioCodeSourceCodeAccess/Source/VisualStudioCodeSourceCodeAccess/Private/VisualStudioCodeSourceCodeAccessor.h, строка 14 · prototype

```
void FVisualStudioCodeSourceCodeAccessor::Startup()
```

[Разбор связанной реализации](symbols-0162.md#sym-161469)

Комментарий исходника

```
Initialise internal systems, register delegates etc.
```

<a id="sym-161487"></a>

## FVisualStudioCodeSourceCodeAccessor::Shutdown

Plugins/Developer/VisualStudioCodeSourceCodeAccess/Source/VisualStudioCodeSourceCodeAccess/Private/VisualStudioCodeSourceCodeAccessor.h, строка 17 · prototype

```
void FVisualStudioCodeSourceCodeAccessor::Shutdown()
```

[Разбор связанной реализации](symbols-0162.md#sym-161471)

Комментарий исходника

```
Shut down internal systems, unregister delegates etc.
```

<a id="sym-161488"></a>

## FVisualStudioCodeSourceCodeAccessor::RefreshAvailability

Plugins/Developer/VisualStudioCodeSourceCodeAccess/Source/VisualStudioCodeSourceCodeAccess/Private/VisualStudioCodeSourceCodeAccessor.h, строка 20 · prototype

```
void FVisualStudioCodeSourceCodeAccessor::RefreshAvailability()
```

[Разбор связанной реализации](symbols-0162.md#sym-161470)

Комментарий исходника

```
ISourceCodeAccessor implementation
```

<a id="sym-161489"></a>

## FVisualStudioCodeSourceCodeAccessor::CanAccessSourceCode

Plugins/Developer/VisualStudioCodeSourceCodeAccess/Source/VisualStudioCodeSourceCodeAccess/Private/VisualStudioCodeSourceCodeAccessor.h, строка 21 · prototype

```
bool FVisualStudioCodeSourceCodeAccessor::CanAccessSourceCode() const
```

[Разбор связанной реализации](symbols-0162.md#sym-161475)

<a id="sym-161490"></a>

## FVisualStudioCodeSourceCodeAccessor::GetFName

Plugins/Developer/VisualStudioCodeSourceCodeAccess/Source/VisualStudioCodeSourceCodeAccess/Private/VisualStudioCodeSourceCodeAccessor.h, строка 22 · prototype

```
FName FVisualStudioCodeSourceCodeAccessor::GetFName() const
```

[Разбор связанной реализации](symbols-0162.md#sym-161476)

<a id="sym-161491"></a>

## FVisualStudioCodeSourceCodeAccessor::GetNameText

Plugins/Developer/VisualStudioCodeSourceCodeAccess/Source/VisualStudioCodeSourceCodeAccess/Private/VisualStudioCodeSourceCodeAccessor.h, строка 23 · prototype

```
FText FVisualStudioCodeSourceCodeAccessor::GetNameText() const
```

[Разбор связанной реализации](symbols-0162.md#sym-161477)

<a id="sym-161492"></a>

## FVisualStudioCodeSourceCodeAccessor::GetDescriptionText

Plugins/Developer/VisualStudioCodeSourceCodeAccess/Source/VisualStudioCodeSourceCodeAccess/Private/VisualStudioCodeSourceCodeAccessor.h, строка 24 · prototype

```
FText FVisualStudioCodeSourceCodeAccessor::GetDescriptionText() const
```

[Разбор связанной реализации](symbols-0162.md#sym-161478)

<a id="sym-161493"></a>

## FVisualStudioCodeSourceCodeAccessor::OpenSolution

Plugins/Developer/VisualStudioCodeSourceCodeAccess/Source/VisualStudioCodeSourceCodeAccess/Private/VisualStudioCodeSourceCodeAccessor.h, строка 25 · prototype

```
bool FVisualStudioCodeSourceCodeAccessor::OpenSolution()
```

[Разбор связанной реализации](symbols-0162.md#sym-161480)

<a id="sym-161494"></a>

## FVisualStudioCodeSourceCodeAccessor::OpenSolutionAtPath

Plugins/Developer/VisualStudioCodeSourceCodeAccess/Source/VisualStudioCodeSourceCodeAccess/Private/VisualStudioCodeSourceCodeAccessor.h, строка 26 · prototype

```
bool FVisualStudioCodeSourceCodeAccessor::OpenSolutionAtPath(const FString & InSolutionPath)
```

[Разбор связанной реализации](symbols-0162.md#sym-161481)

<a id="sym-161495"></a>

## FVisualStudioCodeSourceCodeAccessor::DoesSolutionExist

Plugins/Developer/VisualStudioCodeSourceCodeAccess/Source/VisualStudioCodeSourceCodeAccess/Private/VisualStudioCodeSourceCodeAccessor.h, строка 27 · prototype

```
bool FVisualStudioCodeSourceCodeAccessor::DoesSolutionExist() const
```

[Разбор связанной реализации](symbols-0162.md#sym-161482)

<a id="sym-161496"></a>

## FVisualStudioCodeSourceCodeAccessor::OpenFileAtLine

Plugins/Developer/VisualStudioCodeSourceCodeAccess/Source/VisualStudioCodeSourceCodeAccess/Private/VisualStudioCodeSourceCodeAccessor.h, строка 28 · prototype

```
bool FVisualStudioCodeSourceCodeAccessor::OpenFileAtLine(const FString & FullPath,int32 LineNumber,int32 ColumnNumber=0)
```

[Разбор связанной реализации](symbols-0162.md#sym-161474)

<a id="sym-161497"></a>

## FVisualStudioCodeSourceCodeAccessor::OpenSourceFiles

Plugins/Developer/VisualStudioCodeSourceCodeAccess/Source/VisualStudioCodeSourceCodeAccess/Private/VisualStudioCodeSourceCodeAccessor.h, строка 29 · prototype

```
bool FVisualStudioCodeSourceCodeAccessor::OpenSourceFiles(const TArray<FString> & AbsoluteSourcePaths)
```

[Разбор связанной реализации](symbols-0162.md#sym-161472)

<a id="sym-161498"></a>

## FVisualStudioCodeSourceCodeAccessor::AddSourceFiles

Plugins/Developer/VisualStudioCodeSourceCodeAccess/Source/VisualStudioCodeSourceCodeAccess/Private/VisualStudioCodeSourceCodeAccessor.h, строка 30 · prototype

```
bool FVisualStudioCodeSourceCodeAccessor::AddSourceFiles(const TArray<FString> & AbsoluteSourcePaths,const TArray<FString> & AvailableModules)
```

[Разбор связанной реализации](symbols-0162.md#sym-161473)

<a id="sym-161499"></a>

## FVisualStudioCodeSourceCodeAccessor::SaveAllOpenDocuments

Plugins/Developer/VisualStudioCodeSourceCodeAccess/Source/VisualStudioCodeSourceCodeAccess/Private/VisualStudioCodeSourceCodeAccessor.h, строка 31 · prototype

```
bool FVisualStudioCodeSourceCodeAccessor::SaveAllOpenDocuments() const
```

[Разбор связанной реализации](symbols-0162.md#sym-161483)

<a id="sym-161500"></a>

## FVisualStudioCodeSourceCodeAccessor::Tick

Plugins/Developer/VisualStudioCodeSourceCodeAccess/Source/VisualStudioCodeSourceCodeAccess/Private/VisualStudioCodeSourceCodeAccessor.h, строка 32 · prototype

```
void FVisualStudioCodeSourceCodeAccessor::Tick(const float DeltaTime)
```

[Разбор связанной реализации](symbols-0162.md#sym-161479)

<a id="sym-161501"></a>

## FVisualStudioCodeSourceCodeAccessor::FLocation::IsValid

Plugins/Developer/VisualStudioCodeSourceCodeAccess/Source/VisualStudioCodeSourceCodeAccess/Private/VisualStudioCodeSourceCodeAccessor.h, строка 39 · function

```
bool FVisualStudioCodeSourceCodeAccessor::FLocation::IsValid() const
```

AST · строки 39–42

```
41 Возвращает URL.Len() > 0
```

<a id="sym-161502"></a>

## FVisualStudioCodeSourceCodeAccessor::GetSolutionPath

Plugins/Developer/VisualStudioCodeSourceCodeAccess/Source/VisualStudioCodeSourceCodeAccess/Private/VisualStudioCodeSourceCodeAccessor.h, строка 57 · prototype

```
FString FVisualStudioCodeSourceCodeAccessor::GetSolutionPath() const
```

[Разбор связанной реализации](symbols-0162.md#sym-161467)

Комментарий исходника

```
Accessor for SolutionPath. Will try to update it when called from the game thread, otherwise will use the cached value
```

<a id="sym-161503"></a>

## FVisualStudioCodeSourceCodeAccessor::Launch

Plugins/Developer/VisualStudioCodeSourceCodeAccess/Source/VisualStudioCodeSourceCodeAccess/Private/VisualStudioCodeSourceCodeAccessor.h, строка 60 · prototype

```
bool FVisualStudioCodeSourceCodeAccessor::Launch(const TArray<FString> & InArgs)
```

[Разбор связанной реализации](symbols-0162.md#sym-161484)

Комментарий исходника

```
Helper function for launching the VSCode instance with the given list of arguments
```

<a id="sym-161504"></a>

## ISetupInstance::STDMETHOD

Plugins/Developer/VisualStudioSourceCodeAccess/Source/ThirdParty/VisualStudioSetup/include/Setup.Configuration.h, строка 204 · prototype

```
ISetupInstance::STDMETHOD(GetInstanceId)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Gets the instance identifier (should match the name of the parent instance directory).
</summary>
<param name="pbstrInstanceId">The instance identifier.</param>
<returns>Standard HRESULT indicating success or failure, including E_FILENOTFOUND if the instance state does not exist.</returns>
```

<a id="sym-161505"></a>

## ISetupInstance::STDMETHOD

Plugins/Developer/VisualStudioSourceCodeAccess/Source/ThirdParty/VisualStudioSetup/include/Setup.Configuration.h, строка 213 · prototype

```
ISetupInstance::STDMETHOD(GetInstallDate)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Gets the local date and time when the installation was originally installed.
</summary>
<param name="pInstallDate">The local date and time when the installation was originally installed.</param>
<returns>Standard HRESULT indicating success or failure, including E_FILENOTFOUND if the instance state does not exist and E_NOTFOUND if the property is not defined.</returns>
```

<a id="sym-161506"></a>

## ISetupInstance::STDMETHOD

Plugins/Developer/VisualStudioSourceCodeAccess/Source/ThirdParty/VisualStudioSetup/include/Setup.Configuration.h, строка 222 · prototype

```
ISetupInstance::STDMETHOD(GetInstallationName)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Gets the unique name of the installation, often indicating the branch and other information used for telemetry.
</summary>
<param name="pbstrInstallationName">The unique name of the installation, often indicating the branch and other information used for telemetry.</param>
<returns>Standard HRESULT indicating success or failure, including E_FILENOTFOUND if the instance state does not exist and E_NOTFOUND if the property is not defined.</returns>
```

<a id="sym-161507"></a>

## ISetupInstance::STDMETHOD

Plugins/Developer/VisualStudioSourceCodeAccess/Source/ThirdParty/VisualStudioSetup/include/Setup.Configuration.h, строка 231 · prototype

```
ISetupInstance::STDMETHOD(GetInstallationPath)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Gets the path to the installation root of the product.
</summary>
<param name="pbstrInstallationPath">The path to the installation root of the product.</param>
<returns>Standard HRESULT indicating success or failure, including E_FILENOTFOUND if the instance state does not exist and E_NOTFOUND if the property is not defined.</returns>
```

<a id="sym-161508"></a>

## ISetupInstance::STDMETHOD

Plugins/Developer/VisualStudioSourceCodeAccess/Source/ThirdParty/VisualStudioSetup/include/Setup.Configuration.h, строка 240 · prototype

```
ISetupInstance::STDMETHOD(GetInstallationVersion)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Gets the version of the product installed in this instance.
</summary>
<param name="pbstrInstallationVersion">The version of the product installed in this instance.</param>
<returns>Standard HRESULT indicating success or failure, including E_FILENOTFOUND if the instance state does not exist and E_NOTFOUND if the property is not defined.</returns>
```

<a id="sym-161509"></a>

## ISetupInstance::STDMETHOD

Plugins/Developer/VisualStudioSourceCodeAccess/Source/ThirdParty/VisualStudioSetup/include/Setup.Configuration.h, строка 250 · prototype

```
ISetupInstance::STDMETHOD(GetDisplayName)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Gets the display name (title) of the product installed in this instance.
</summary>
<param name="lcid">The LCID for the display name.</param>
<param name="pbstrDisplayName">The display name (title) of the product installed in this instance.</param>
<returns>Standard HRESULT indicating success or failure, including E_FILENOTFOUND if the instance state does not exist and E_NOTFOUND if the property is not defined.</returns>
```

<a id="sym-161510"></a>

## ISetupInstance::STDMETHOD

Plugins/Developer/VisualStudioSourceCodeAccess/Source/ThirdParty/VisualStudioSetup/include/Setup.Configuration.h, строка 261 · prototype

```
ISetupInstance::STDMETHOD(GetDescription)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Gets the description of the product installed in this instance.
</summary>
<param name="lcid">The LCID for the description.</param>
<param name="pbstrDescription">The description of the product installed in this instance.</param>
<returns>Standard HRESULT indicating success or failure, including E_FILENOTFOUND if the instance state does not exist and E_NOTFOUND if the property is not defined.</returns>
```

<a id="sym-161511"></a>

## ISetupInstance::STDMETHOD

Plugins/Developer/VisualStudioSourceCodeAccess/Source/ThirdParty/VisualStudioSetup/include/Setup.Configuration.h, строка 272 · prototype

```
ISetupInstance::STDMETHOD(ResolvePath)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Resolves the optional relative path to the root path of the instance.
</summary>
<param name="pwszRelativePath">A relative path within the instance to resolve, or NULL to get the root path.</param>
<param name="pbstrAbsolutePath">The full path to the optional relative path within the instance. If the relative path is NULL, the root path will always terminate in a backslash.</param>
<returns>Standard HRESULT indicating success or failure, including E_FILENOTFOUND if the instance state does not exist and E_NOTFOUND if the property is not defined.</returns>
```

<a id="sym-161512"></a>

## ISetupInstance2::STDMETHOD

Plugins/Developer/VisualStudioSourceCodeAccess/Source/ThirdParty/VisualStudioSetup/include/Setup.Configuration.h, строка 292 · prototype

```
ISetupInstance2::STDMETHOD(GetState)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Gets the state of the instance.
</summary>
<param name="pState">The state of the instance.</param>
<returns>Standard HRESULT indicating success or failure, including E_FILENOTFOUND if the instance state does not exist.</returns>
```

<a id="sym-161513"></a>

## ISetupInstance2::STDMETHOD

Plugins/Developer/VisualStudioSourceCodeAccess/Source/ThirdParty/VisualStudioSetup/include/Setup.Configuration.h, строка 301 · prototype

```
ISetupInstance2::STDMETHOD(GetPackages)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Gets an array of package references registered to the instance.
</summary>
<param name="ppsaPackages">Pointer to an array of <see cref="ISetupPackageReference"/>.</param>
<returns>Standard HRESULT indicating success or failure, including E_FILENOTFOUND if the instance state does not exist and E_NOTFOUND if the packages property is not defined.</returns>
```

<a id="sym-161514"></a>

## ISetupInstance2::STDMETHOD

Plugins/Developer/VisualStudioSourceCodeAccess/Source/ThirdParty/VisualStudioSetup/include/Setup.Configuration.h, строка 310 · prototype

```
ISetupInstance2::STDMETHOD(GetProduct)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Gets a pointer to the <see cref="ISetupPackageReference"/> that represents the registered product.
</summary>
<param name="ppPackage">Pointer to an instance of <see cref="ISetupPackageReference"/>. This may be NULL if <see cref="GetState"/> does not return <see cref="eComplete"/>.</param>
<returns>Standard HRESULT indicating success or failure, including E_FILENOTFOUND if the instance state does not exist and E_NOTFOUND if the packages property is not defined.</returns>
```

<a id="sym-161515"></a>

## ISetupInstance2::STDMETHOD

Plugins/Developer/VisualStudioSourceCodeAccess/Source/ThirdParty/VisualStudioSetup/include/Setup.Configuration.h, строка 319 · prototype

```
ISetupInstance2::STDMETHOD(GetProductPath)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Gets the relative path to the product application, if available.
</summary>
<param name="pbstrProductPath">The relative path to the product application, if available.</param>
<returns>Standard HRESULT indicating success or failure, including E_FILENOTFOUND if the instance state does not exist.</returns>
```

<a id="sym-161516"></a>

## ISetupInstance2::STDMETHOD

Plugins/Developer/VisualStudioSourceCodeAccess/Source/ThirdParty/VisualStudioSetup/include/Setup.Configuration.h, строка 328 · prototype

```
ISetupInstance2::STDMETHOD(GetErrors)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Gets the error state of the instance, if available.
</summary>
<param name="pErrorState">The error state of the instance, if available.</param>
<returns>Standard HRESULT indicating success or failure, including E_FILENOTFOUND if the instance state does not exist.</returns>
```

<a id="sym-161517"></a>

## ISetupInstance2::STDMETHOD

Plugins/Developer/VisualStudioSourceCodeAccess/Source/ThirdParty/VisualStudioSetup/include/Setup.Configuration.h, строка 340 · prototype

```
ISetupInstance2::STDMETHOD(IsLaunchable)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Gets a value indicating whether the instance can be launched.
</summary>
<param name="pfIsLaunchable">Whether the instance can be launched.</param>
<returns>Standard HRESULT indicating success or failure.</returns>
<remarks>
An instance could have had errors during install but still be launched. Some features may not work correctly, but others will.
</remarks>
```

<a id="sym-161518"></a>

## ISetupInstance2::STDMETHOD

Plugins/Developer/VisualStudioSourceCodeAccess/Source/ThirdParty/VisualStudioSetup/include/Setup.Configuration.h, строка 352 · prototype

```
ISetupInstance2::STDMETHOD(IsComplete)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Gets a value indicating whether the instance is complete.
</summary>
<param name="pfIsLaunchable">Whether the instance is complete.</param>
<returns>Standard HRESULT indicating success or failure.</returns>
<remarks>
An instance is complete if it had no errors during install, resume, or repair.
</remarks>
```

<a id="sym-161519"></a>

## ISetupInstance2::STDMETHOD

Plugins/Developer/VisualStudioSourceCodeAccess/Source/ThirdParty/VisualStudioSetup/include/Setup.Configuration.h, строка 361 · prototype

```
ISetupInstance2::STDMETHOD(GetProperties)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Gets product-specific properties.
</summary>
<param name="ppPropeties">A pointer to an instance of <see cref="ISetupPropertyStore"/>. This may be NULL if no properties are defined.</param>
<returns>Standard HRESULT indicating success or failure, including E_FILENOTFOUND if the instance state does not exist.</returns>
```

<a id="sym-161520"></a>

## ISetupInstance2::STDMETHOD

Plugins/Developer/VisualStudioSourceCodeAccess/Source/ThirdParty/VisualStudioSetup/include/Setup.Configuration.h, строка 370 · prototype

```
ISetupInstance2::STDMETHOD(GetEnginePath)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Gets the directory path to the setup engine that installed the instance.
</summary>
<param name="pbstrEnginePath">The directory path to the setup engine that installed the instance.</param>
<returns>Standard HRESULT indicating success or failure, including E_FILENOTFOUND if the instance state does not exist.</returns>
```

<a id="sym-161521"></a>

## ISetupInstanceCatalog::STDMETHOD

Plugins/Developer/VisualStudioSourceCodeAccess/Source/ThirdParty/VisualStudioSetup/include/Setup.Configuration.h, строка 389 · prototype

```
ISetupInstanceCatalog::STDMETHOD(GetCatalogInfo)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Gets catalog information properties.
</summary>
<param name="ppCatalogInfo">A pointer to an instance of <see cref="ISetupPropertyStore"/>.</param>
<returns>Standard HRESULT indicating success or failure, including E_FILENOTFOUND if the instance state does not exist and E_NOTFOUND if the property does not exist.</returns>
```

<a id="sym-161522"></a>

## ISetupInstanceCatalog::STDMETHOD

Plugins/Developer/VisualStudioSourceCodeAccess/Source/ThirdParty/VisualStudioSetup/include/Setup.Configuration.h, строка 398 · prototype

```
ISetupInstanceCatalog::STDMETHOD(IsPrerelease)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Gets a value indicating whether the catalog is a prerelease.
</summary>
<param name="pfIsPrerelease">Whether the catalog for the instance is a prerelease version.</param>
<returns>Standard HRESULT indicating success or failure, including E_FILENOTFOUND if the instance state does not exist and E_NOTFOUND if the property does not exist.</returns>
```

<a id="sym-161523"></a>

## ISetupLocalizedProperties::STDMETHOD

Plugins/Developer/VisualStudioSourceCodeAccess/Source/ThirdParty/VisualStudioSetup/include/Setup.Configuration.h, строка 417 · prototype

```
ISetupLocalizedProperties::STDMETHOD(GetLocalizedProperties)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Gets localized product-specific properties.
</summary>
<param name="ppLocalizedProperties">A pointer to an instance of <see cref="ISetupLocalizedPropertyStore"/>. This may be NULL if no properties are defined.</param>
<returns>Standard HRESULT indicating success or failure.</returns>
```

<a id="sym-161524"></a>

## ISetupLocalizedProperties::STDMETHOD

Plugins/Developer/VisualStudioSourceCodeAccess/Source/ThirdParty/VisualStudioSetup/include/Setup.Configuration.h, строка 426 · prototype

```
ISetupLocalizedProperties::STDMETHOD(GetLocalizedChannelProperties)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Gets localized channel-specific properties.
</summary>
<param name="ppLocalizedChannelProperties">A pointer to an instance of <see cref="ISetupLocalizedPropertyStore"/>. This may be NULL if no channel properties are defined.</param>
<returns>Standard HRESULT indicating success or failure.</returns>
```

<a id="sym-161525"></a>

## IEnumSetupInstances::STDMETHOD

Plugins/Developer/VisualStudioSourceCodeAccess/Source/ThirdParty/VisualStudioSetup/include/Setup.Configuration.h, строка 447 · prototype

```
IEnumSetupInstances::STDMETHOD(Next)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Retrieves the next set of product instances in the enumeration sequence.
</summary>
<param name="celt">The number of product instances to retrieve.</param>
<param name="rgelt">A pointer to an array of <see cref="ISetupInstance"/>.</param>
<param name="pceltFetched">A pointer to the number of product instances retrieved. If <paramref name="celt"/> is 1 this parameter may be NULL.</param>
<returns>S_OK if the number of elements were fetched, S_FALSE if nothing was fetched (at end of enumeration), E_INVALIDARG if <paramref name="celt"/> is greater than 1 and pceltFetched is NULL, or E_OUTOFMEMORY if an <see cref="ISetupInstance"/> could not be allocated.</returns>
```

<a id="sym-161526"></a>

## IEnumSetupInstances::STDMETHOD

Plugins/Developer/VisualStudioSourceCodeAccess/Source/ThirdParty/VisualStudioSetup/include/Setup.Configuration.h, строка 458 · prototype

```
IEnumSetupInstances::STDMETHOD(Skip)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Skips the next set of product instances in the enumeration sequence.
</summary>
<param name="celt">The number of product instances to skip.</param>
<returns>S_OK if the number of elements could be skipped; otherwise, S_FALSE;</returns>
```

<a id="sym-161527"></a>

## IEnumSetupInstances::STDMETHOD

Plugins/Developer/VisualStudioSourceCodeAccess/Source/ThirdParty/VisualStudioSetup/include/Setup.Configuration.h, строка 466 · prototype

```
IEnumSetupInstances::STDMETHOD(Reset)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Resets the enumeration sequence to the beginning.
</summary>
<returns>Always returns S_OK;</returns>
```

<a id="sym-161528"></a>

## IEnumSetupInstances::STDMETHOD

Plugins/Developer/VisualStudioSourceCodeAccess/Source/ThirdParty/VisualStudioSetup/include/Setup.Configuration.h, строка 473 · prototype

```
IEnumSetupInstances::STDMETHOD(Clone)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Creates a new enumeration object in the same state as the current enumeration object: the new object points to the same place in the enumeration sequence.
</summary>
<param name="ppenum">A pointer to a pointer to a new <see cref="IEnumSetupInstances"/> interface. If the method fails, this parameter is undefined.</param>
<returns>S_OK if a clone was returned; otherwise, E_OUTOFMEMORY.</returns>
```

<a id="sym-161529"></a>

## ISetupConfiguration::STDMETHOD

Plugins/Developer/VisualStudioSourceCodeAccess/Source/ThirdParty/VisualStudioSetup/include/Setup.Configuration.h, строка 492 · prototype

```
ISetupConfiguration::STDMETHOD(EnumInstances)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Enumerates all launchable product instances installed.
</summary>
<param name="ppEnumInstances">An enumeration of completed, installed product instances.</param>
<returns>Standard HRESULT indicating success or failure.</returns>
```

<a id="sym-161530"></a>

## ISetupConfiguration::STDMETHOD

Plugins/Developer/VisualStudioSourceCodeAccess/Source/ThirdParty/VisualStudioSetup/include/Setup.Configuration.h, строка 507 · prototype

```
ISetupConfiguration::STDMETHOD(GetInstanceForCurrentProcess)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Gets the instance for the current process path.
</summary>
<param name="ppInstance">The instance for the current process path.</param>
<returns>
The instance for the current process path, or E_NOTFOUND if not found.
The <see cref="ISetupInstance::GetState"/> may indicate the instance is invalid.
</returns>
<remarks>
The returned instance may not be launchable.
</remarks>
```

<a id="sym-161531"></a>

## ISetupConfiguration::STDMETHOD

Plugins/Developer/VisualStudioSourceCodeAccess/Source/ThirdParty/VisualStudioSetup/include/Setup.Configuration.h, строка 522 · prototype

```
ISetupConfiguration::STDMETHOD(GetInstanceForPath)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Gets the instance for the given path.
</summary>
<param name="ppInstance">The instance for the given path.</param>
<returns>
The instance for the given path, or E_NOTFOUND if not found.
The <see cref="ISetupInstance::GetState"/> may indicate the instance is invalid.
</returns>
<remarks>
The returned instance may not be launchable.
</remarks>
```

<a id="sym-161532"></a>

## ISetupConfiguration2::STDMETHOD

Plugins/Developer/VisualStudioSourceCodeAccess/Source/ThirdParty/VisualStudioSetup/include/Setup.Configuration.h, строка 542 · prototype

```
ISetupConfiguration2::STDMETHOD(EnumAllInstances)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Enumerates all product instances.
</summary>
<param name="ppEnumInstances">An enumeration of all product instances.</param>
<returns>Standard HRESULT indicating success or failure.</returns>
```

<a id="sym-161533"></a>

## ISetupPackageReference::STDMETHOD

Plugins/Developer/VisualStudioSourceCodeAccess/Source/ThirdParty/VisualStudioSetup/include/Setup.Configuration.h, строка 561 · prototype

```
ISetupPackageReference::STDMETHOD(GetId)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Gets the general package identifier.
</summary>
<param name="pbstrId">The general package identifier.</param>
<returns>Standard HRESULT indicating success or failure.</returns>
```

<a id="sym-161534"></a>

## ISetupPackageReference::STDMETHOD

Plugins/Developer/VisualStudioSourceCodeAccess/Source/ThirdParty/VisualStudioSetup/include/Setup.Configuration.h, строка 570 · prototype

```
ISetupPackageReference::STDMETHOD(GetVersion)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Gets the version of the package.
</summary>
<param name="pbstrVersion">The version of the package.</param>
<returns>Standard HRESULT indicating success or failure.</returns>
```

<a id="sym-161535"></a>

## ISetupPackageReference::STDMETHOD

Plugins/Developer/VisualStudioSourceCodeAccess/Source/ThirdParty/VisualStudioSetup/include/Setup.Configuration.h, строка 579 · prototype

```
ISetupPackageReference::STDMETHOD(GetChip)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Gets the target process architecture of the package.
</summary>
<param name="pbstrChip">The target process architecture of the package.</param>
<returns>Standard HRESULT indicating success or failure.</returns>
```

<a id="sym-161536"></a>

## ISetupPackageReference::STDMETHOD

Plugins/Developer/VisualStudioSourceCodeAccess/Source/ThirdParty/VisualStudioSetup/include/Setup.Configuration.h, строка 588 · prototype

```
ISetupPackageReference::STDMETHOD(GetLanguage)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Gets the language and optional region identifier.
</summary>
<param name="pbstrLanguage">The language and optional region identifier.</param>
<returns>Standard HRESULT indicating success or failure.</returns>
```

<a id="sym-161537"></a>

## ISetupPackageReference::STDMETHOD

Plugins/Developer/VisualStudioSourceCodeAccess/Source/ThirdParty/VisualStudioSetup/include/Setup.Configuration.h, строка 597 · prototype

```
ISetupPackageReference::STDMETHOD(GetBranch)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Gets the build branch of the package.
</summary>
<param name="pbstrBranch">The build branch of the package.</param>
<returns>Standard HRESULT indicating success or failure.</returns>
```

<a id="sym-161538"></a>

## ISetupPackageReference::STDMETHOD

Plugins/Developer/VisualStudioSourceCodeAccess/Source/ThirdParty/VisualStudioSetup/include/Setup.Configuration.h, строка 606 · prototype

```
ISetupPackageReference::STDMETHOD(GetType)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Gets the type of the package.
</summary>
<param name="pbstrType">The type of the package.</param>
<returns>Standard HRESULT indicating success or failure.</returns>
```

<a id="sym-161539"></a>

## ISetupPackageReference::STDMETHOD

Plugins/Developer/VisualStudioSourceCodeAccess/Source/ThirdParty/VisualStudioSetup/include/Setup.Configuration.h, строка 615 · prototype

```
ISetupPackageReference::STDMETHOD(GetUniqueId)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Gets the unique identifier consisting of all defined tokens.
</summary>
<param name="pbstrUniqueId">The unique identifier consisting of all defined tokens.</param>
<returns>Standard HRESULT indicating success or failure, including E_UNEXPECTED if no Id was defined (required).</returns>
```

<a id="sym-161540"></a>

## ISetupPackageReference::STDMETHOD

Plugins/Developer/VisualStudioSourceCodeAccess/Source/ThirdParty/VisualStudioSetup/include/Setup.Configuration.h, строка 624 · prototype

```
ISetupPackageReference::STDMETHOD(GetIsExtension)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Gets a value indicating whether the package refers to an external extension.
</summary>
<param name="pfIsExtension">A value indicating whether the package refers to an external extension.</param>
<returns>Standard HRESULT indicating success or failure, including E_UNEXPECTED if no Id was defined (required).</returns>
```

<a id="sym-161541"></a>

## ISetupProductReference::STDMETHOD

Plugins/Developer/VisualStudioSourceCodeAccess/Source/ThirdParty/VisualStudioSetup/include/Setup.Configuration.h, строка 643 · prototype

```
ISetupProductReference::STDMETHOD(GetIsInstalled)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Gets a value indicating whether the product package is installed.
</summary>
<param name="pfIsInstalled">A value indicating whether the product package is installed.</param>
<returns>Standard HRESULT indicating success or failure, including E_NOTSUPPORTED if the reference is not to a product, or E_UNEXPECTED if the Installed property is the wrong type.</returns>
```

<a id="sym-161542"></a>

## ISetupHelper::STDMETHOD

Plugins/Developer/VisualStudioSourceCodeAccess/Source/ThirdParty/VisualStudioSetup/include/Setup.Configuration.h, строка 666 · prototype

```
ISetupHelper::STDMETHOD(ParseVersion)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Parses a dotted quad version string into a 64-bit unsigned integer.
</summary>
<param name="pwszVersion">The dotted quad version string to parse, e.g. 1.2.3.4.</param>
<param name="pullVersion">A 64-bit unsigned integer representing the version. You can compare this to other versions.</param>
<returns>Standard HRESULT indicating success or failure, including E_INVALIDARG if the version is not valid.</returns>
```

<a id="sym-161543"></a>

## ISetupHelper::STDMETHOD

Plugins/Developer/VisualStudioSourceCodeAccess/Source/ThirdParty/VisualStudioSetup/include/Setup.Configuration.h, строка 678 · prototype

```
ISetupHelper::STDMETHOD(ParseVersionRange)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Parses a dotted quad version string into a 64-bit unsigned integer.
</summary>
<param name="pwszVersionRange">The string containing 1 or 2 dotted quad version strings to parse, e.g. [1.0,) that means 1.0.0.0 or newer.</param>
<param name="pullMinVersion">A 64-bit unsigned integer representing the minimum version, which may be 0. You can compare this to other versions.</param>
<param name="pullMaxVersion">A 64-bit unsigned integer representing the maximum version, which may be MAXULONGLONG. You can compare this to other versions.</param>
<returns>Standard HRESULT indicating success or failure, including E_INVALIDARG if the version range is not valid.</returns>
```

<a id="sym-161544"></a>

## ISetupErrorInfo::STDMETHOD

Plugins/Developer/VisualStudioSourceCodeAccess/Source/ThirdParty/VisualStudioSetup/include/Setup.Configuration.h, строка 702 · prototype

```
ISetupErrorInfo::STDMETHOD(GetErrorHResult)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Gets the HRESULT of the error.
</summary>
<param name="plHResult">The HRESULT of the error.</param>
<returns>Standard HRESULT indicating success or failure.</returns>
```

<a id="sym-161545"></a>

## ISetupErrorInfo::STDMETHOD

Plugins/Developer/VisualStudioSourceCodeAccess/Source/ThirdParty/VisualStudioSetup/include/Setup.Configuration.h, строка 711 · prototype

```
ISetupErrorInfo::STDMETHOD(GetErrorClassName)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Gets the class name of the error (exception).
</summary>
<param name="pbstrClassName">The class name of the error (exception).</param>
<returns>Standard HRESULT indicating success or failure.</returns>
```

<a id="sym-161546"></a>

## ISetupErrorInfo::STDMETHOD

Plugins/Developer/VisualStudioSourceCodeAccess/Source/ThirdParty/VisualStudioSetup/include/Setup.Configuration.h, строка 720 · prototype

```
ISetupErrorInfo::STDMETHOD(GetErrorMessage)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Gets the error message.
</summary>
<param name="pbstrMessage">The error message.</param>
<returns>Standard HRESULT indicating success or failure.</returns>
```

<a id="sym-161547"></a>

## ISetupErrorState::STDMETHOD

Plugins/Developer/VisualStudioSourceCodeAccess/Source/ThirdParty/VisualStudioSetup/include/Setup.Configuration.h, строка 739 · prototype

```
ISetupErrorState::STDMETHOD(GetFailedPackages)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Gets an array of failed package references.
</summary>
<param name="ppsaPackages">Pointer to an array of <see cref="ISetupFailedPackageReference"/>, if packages have failed.</param>
<returns>Standard HRESULT indicating success or failure.</returns>
```

<a id="sym-161548"></a>

## ISetupErrorState::STDMETHOD

Plugins/Developer/VisualStudioSourceCodeAccess/Source/ThirdParty/VisualStudioSetup/include/Setup.Configuration.h, строка 748 · prototype

```
ISetupErrorState::STDMETHOD(GetSkippedPackages)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Gets an array of skipped package references.
</summary>
<param name="ppsaPackages">Pointer to an array of <see cref="ISetupPackageReference"/>, if packages have been skipped.</param>
<returns>Standard HRESULT indicating success or failure.</returns>
```

<a id="sym-161549"></a>

## ISetupErrorState2::STDMETHOD

Plugins/Developer/VisualStudioSourceCodeAccess/Source/ThirdParty/VisualStudioSetup/include/Setup.Configuration.h, строка 767 · prototype

```
ISetupErrorState2::STDMETHOD(GetErrorLogFilePath)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Gets the path to the error log.
</summary>
<param name="pbstrChip">The path to the error log.</param>
<returns>Standard HRESULT indicating success or failure.</returns>
```

<a id="sym-161550"></a>

## ISetupErrorState2::STDMETHOD

Plugins/Developer/VisualStudioSourceCodeAccess/Source/ThirdParty/VisualStudioSetup/include/Setup.Configuration.h, строка 776 · prototype

```
ISetupErrorState2::STDMETHOD(GetLogFilePath)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Gets the path to the main setup log.
</summary>
<param name="pbstrChip">The path to the main setup log.</param>
<returns>Standard HRESULT indicating success or failure.</returns>
```

<a id="sym-161551"></a>

## ISetupErrorState3::STDMETHOD

Plugins/Developer/VisualStudioSourceCodeAccess/Source/ThirdParty/VisualStudioSetup/include/Setup.Configuration.h, строка 795 · prototype

```
ISetupErrorState3::STDMETHOD(GetRuntimeError)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Gets the runtime error that occured during install of an instance.
</summary>
<param name="pbstrChip">The runtime error that occured during install of an instance.</param>
<returns>Standard HRESULT indicating success or failure.</returns>
```

<a id="sym-161552"></a>

## ISetupFailedPackageReference2::STDMETHOD

Plugins/Developer/VisualStudioSourceCodeAccess/Source/ThirdParty/VisualStudioSetup/include/Setup.Configuration.h, строка 826 · prototype

```
ISetupFailedPackageReference2::STDMETHOD(GetLogFilePath)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Gets the path to the optional package log.
</summary>
<param name="pbstrId">The path to the optional package log.</param>
<returns>Standard HRESULT indicating success or failure.</returns>
```

<a id="sym-161553"></a>

## ISetupFailedPackageReference2::STDMETHOD

Plugins/Developer/VisualStudioSourceCodeAccess/Source/ThirdParty/VisualStudioSetup/include/Setup.Configuration.h, строка 835 · prototype

```
ISetupFailedPackageReference2::STDMETHOD(GetDescription)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Gets the description of the package failure.
</summary>
<param name="pbstrId">The description of the package failure.</param>
<returns>Standard HRESULT indicating success or failure.</returns>
```

<a id="sym-161554"></a>

## ISetupFailedPackageReference2::STDMETHOD

Plugins/Developer/VisualStudioSourceCodeAccess/Source/ThirdParty/VisualStudioSetup/include/Setup.Configuration.h, строка 844 · prototype

```
ISetupFailedPackageReference2::STDMETHOD(GetSignature)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Gets the signature to use for feedback reporting.
</summary>
<param name="pbstrId">The signature to use for feedback reporting.</param>
<returns>Standard HRESULT indicating success or failure.</returns>
```

<a id="sym-161555"></a>

## ISetupFailedPackageReference2::STDMETHOD

Plugins/Developer/VisualStudioSourceCodeAccess/Source/ThirdParty/VisualStudioSetup/include/Setup.Configuration.h, строка 853 · prototype

```
ISetupFailedPackageReference2::STDMETHOD(GetDetails)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Gets the array of details for this package failure.
</summary>
<param name="ppsaDetails">Pointer to an array of details as BSTRs.</param>
<returns>Standard HRESULT indicating success or failure.</returns>
```

<a id="sym-161556"></a>

## ISetupFailedPackageReference2::STDMETHOD

Plugins/Developer/VisualStudioSourceCodeAccess/Source/ThirdParty/VisualStudioSetup/include/Setup.Configuration.h, строка 862 · prototype

```
ISetupFailedPackageReference2::STDMETHOD(GetAffectedPackages)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Gets an array of packages affected by this package failure.
</summary>
<param name="ppsaPackages">Pointer to an array of <see cref="ISetupPackageReference"/> for packages affected by this package failure. This may be NULL.</param>
<returns>Standard HRESULT indicating success or failure.</returns>
```

<a id="sym-161557"></a>

## ISetupFailedPackageReference3::STDMETHOD

Plugins/Developer/VisualStudioSourceCodeAccess/Source/ThirdParty/VisualStudioSetup/include/Setup.Configuration.h, строка 882 · prototype

```
ISetupFailedPackageReference3::STDMETHOD(GetAction)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Gets the action attempted when the package failed.
</summary>
<param name="pbstrAction">The action, eg: Install, Download, etc.</param>
<returns>Standard HRESULT indicating success or failure.</returns>
```

<a id="sym-161558"></a>

## ISetupFailedPackageReference3::STDMETHOD

Plugins/Developer/VisualStudioSourceCodeAccess/Source/ThirdParty/VisualStudioSetup/include/Setup.Configuration.h, строка 891 · prototype

```
ISetupFailedPackageReference3::STDMETHOD(GetReturnCode)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Gets the return code of the failure.
</summary>
<param name="pbstrReturnCode">The return code.</param>
<returns>Standard HRESULT indicating success or failure.</returns>
```

<a id="sym-161559"></a>

## ISetupPropertyStore::STDMETHOD

Plugins/Developer/VisualStudioSourceCodeAccess/Source/ThirdParty/VisualStudioSetup/include/Setup.Configuration.h, строка 914 · prototype

```
ISetupPropertyStore::STDMETHOD(GetNames)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Gets an array of property names in this property store.
</summary>
<param name="ppsaNames">Pointer to an array of property names as BSTRs.</param>
<returns>Standard HRESULT indicating success or failure.</returns>
```

<a id="sym-161560"></a>

## ISetupPropertyStore::STDMETHOD

Plugins/Developer/VisualStudioSourceCodeAccess/Source/ThirdParty/VisualStudioSetup/include/Setup.Configuration.h, строка 924 · prototype

```
ISetupPropertyStore::STDMETHOD(GetValue)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Gets the value of a named property in this property store.
</summary>
<param name="pwszName">The name of the property to get.</param>
<param name="pvtValue">The value of the property.</param>
<returns>Standard HRESULT indicating success or failure, including E_NOTFOUND if the property is not defined or E_NOTSUPPORTED if the property type is not supported.</returns>
```

<a id="sym-161561"></a>

## ISetupLocalizedPropertyStore::STDMETHOD

Plugins/Developer/VisualStudioSourceCodeAccess/Source/ThirdParty/VisualStudioSetup/include/Setup.Configuration.h, строка 949 · prototype

```
ISetupLocalizedPropertyStore::STDMETHOD(GetNames)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Gets an array of property names in this property store.
</summary>
<param name="lcid">The LCID for the property names.</param>
<param name="ppsaNames">Pointer to an array of property names as BSTRs.</param>
<returns>Standard HRESULT indicating success or failure.</returns>
```

<a id="sym-161562"></a>

## ISetupLocalizedPropertyStore::STDMETHOD

Plugins/Developer/VisualStudioSourceCodeAccess/Source/ThirdParty/VisualStudioSetup/include/Setup.Configuration.h, строка 961 · prototype

```
ISetupLocalizedPropertyStore::STDMETHOD(GetValue)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Gets the value of a named property in this property store.
</summary>
<param name="pwszName">The name of the property to get.</param>
<param name="lcid">The LCID for the property.</param>
<param name="pvtValue">The value of the property.</param>
<returns>Standard HRESULT indicating success or failure, including E_NOTFOUND if the property is not defined or E_NOTSUPPORTED if the property type is not supported.</returns>
```

<a id="sym-161563"></a>

## GetSetupConfiguration

Plugins/Developer/VisualStudioSourceCodeAccess/Source/ThirdParty/VisualStudioSetup/include/Setup.Configuration.h, строка 989 · prototype

```
STDMETHODIMP GetSetupConfiguration(_Out_ ISetupConfiguration ** ppConfiguration,_Reserved_ LPVOID pReserved)
```

Комментарий исходника

```
Function declarations

<summary>
Gets an <see cref="ISetupConfiguration"/> that provides information about product instances installed on the machine.
</summary>
<param name="ppConfiguration">The <see cref="ISetupConfiguration"/> that provides information about product instances installed on the machine.</param>
<param name="pReserved">Reserved for future use.</param>
<returns>Standard HRESULT indicating success or failure.</returns>
```

<a id="sym-161564"></a>

## IMPLEMENT_MODULE

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessModule.cpp, строка 10 · prototype

```
IMPLEMENT_MODULE(FVisualStudioSourceCodeAccessModule,VisualStudioSourceCodeAccess)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-161565"></a>

## LLM_DEFINE_TAG

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessModule.cpp, строка 14 · prototype

```
LLM_DEFINE_TAG(VisualStudioSourceCodeAccess)
```

[Одноимённые определения макроса](macros.md#macro-1525)

<a id="sym-161566"></a>

## FVisualStudioSourceCodeAccessModule::FVisualStudioSourceCodeAccessModule

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessModule.cpp, строка 16 · function

```
FVisualStudioSourceCodeAccessModule::FVisualStudioSourceCodeAccessModule()
```

AST · строки 16–19

```
17 Инициализирует — : VisualStudioSourceCodeAccessor(MakeShareable(new FVisualStudioSourceCodeAccessor()))
18 Пустое тело функции.
```

<a id="sym-161567"></a>

## FVisualStudioSourceCodeAccessModule::StartupModule

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessModule.cpp, строка 21 · function

```
void FVisualStudioSourceCodeAccessModule::StartupModule()
```

AST · строки 21–46

```
23 Вызывает LLM_SCOPE_BYTAG(VisualStudioSourceCodeAccess)
25 Вызывает VisualStudioSourceCodeAccessor->Startup()
29 Вызывает RegisterWrapper("VisualStudio2022", LOCTEXT("VisualStudio2022", "Visual Studio 2022"), LOCTEXT("UsingVisualStudio2022", "Open source code files in Visual Studio 2022"))
30 Вызывает RegisterWrapper("VisualStudio2026", LOCTEXT("VisualStudio2026", "Visual Studio 2026"), LOCTEXT("UsingVisualStudio2026", "Open source code files in Visual Studio 2026"))
33 Вызывает IModularFeatures::Get().RegisterModularFeature(TEXT("SourceCodeAccessor"), &VisualStudioSourceCodeAccessor.Get() )
36 Объявляет — ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings");
38 Если (SettingsModule != nullptr)
40   Вызывает SettingsModule->RegisterSettings("Editor", "Plugins", "Visual Studio", LOCTEXT("TargetSettingsName", "Visual Studio"), LOCTEXT("TargetSettingsDescription", "Control how Visual Studio accesses source code, when set as the source code accessor."), GetMutableDefault<UVisualStudioSourceCodeAccessSettings>() )
```

<a id="sym-161568"></a>

## FVisualStudioSourceCodeAccessModule::ShutdownModule

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessModule.cpp, строка 48 · function

```
void FVisualStudioSourceCodeAccessModule::ShutdownModule()
```

AST · строки 48–60

```
51 Перебор — for (TSharedRef<FVisualStudioSourceCodeAccessorWrapper> &Wrapper : Wrappers)
53   Вызывает IModularFeatures::Get().UnregisterModularFeature(TEXT("SourceCodeAccessor"), &Wrapper.Get())
57 Вызывает IModularFeatures::Get().UnregisterModularFeature(TEXT("SourceCodeAccessor"), &VisualStudioSourceCodeAccessor.Get())
59 Вызывает VisualStudioSourceCodeAccessor->Shutdown()
```

<a id="sym-161569"></a>

## FVisualStudioSourceCodeAccessModule::GetAccessor

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessModule.cpp, строка 62 · function

```
FVisualStudioSourceCodeAccessor & FVisualStudioSourceCodeAccessModule::GetAccessor()
```

Возвращает результат VisualStudioSourceCodeAccessor.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 62–65

```
64 Возвращает VisualStudioSourceCodeAccessor.Get()
```

<a id="sym-161570"></a>

## FVisualStudioSourceCodeAccessModule::RegisterWrapper

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessModule.cpp, строка 67 · function

```
void FVisualStudioSourceCodeAccessModule::RegisterWrapper(FName Name,FText NameText,FText DescriptionText)
```

AST · строки 67–72

```
69 Объявляет — TSharedRef<FVisualStudioSourceCodeAccessorWrapper> Wrapper = MakeShareable(new FVisualStudioSourceCodeAccessorWrapper(Name, NameText, DescriptionText, VisualStudioSourceCodeAccessor));
70 Вызывает Wrappers.Add(Wrapper)
71 Вызывает IModularFeatures::Get().RegisterModularFeature(TEXT("SourceCodeAccessor"), &Wrapper.Get())
```

<a id="sym-161571"></a>

## FVisualStudioSourceCodeAccessModule::FVisualStudioSourceCodeAccessModule

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessModule.h, строка 13 · prototype

```
FVisualStudioSourceCodeAccessModule::FVisualStudioSourceCodeAccessModule()
```

[Разбор связанной реализации](symbols-0162.md#sym-161566)

<a id="sym-161572"></a>

## FVisualStudioSourceCodeAccessModule::StartupModule

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessModule.h, строка 16 · prototype

```
void FVisualStudioSourceCodeAccessModule::StartupModule()
```

[Разбор связанной реализации](symbols-0162.md#sym-161567)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-161573"></a>

## FVisualStudioSourceCodeAccessModule::ShutdownModule

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessModule.h, строка 17 · prototype

```
void FVisualStudioSourceCodeAccessModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0162.md#sym-161568)

<a id="sym-161574"></a>

## FVisualStudioSourceCodeAccessModule::GetAccessor

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessModule.h, строка 19 · prototype

```
FVisualStudioSourceCodeAccessor & FVisualStudioSourceCodeAccessModule::GetAccessor()
```

[Разбор связанной реализации](symbols-0162.md#sym-161569)

<a id="sym-161575"></a>

## FVisualStudioSourceCodeAccessModule::RegisterWrapper

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessModule.h, строка 22 · prototype

```
void FVisualStudioSourceCodeAccessModule::RegisterWrapper(FName Name,FText NameText,FText DescriptionText)
```

[Разбор связанной реализации](symbols-0162.md#sym-161570)

<a id="sym-161576"></a>

## UVisualStudioSourceCodeAccessSettings::UVisualStudioSourceCodeAccessSettings

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessSettings.cpp, строка 7 · function

```
UVisualStudioSourceCodeAccessSettings::UVisualStudioSourceCodeAccessSettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 7–10

```
8 Инициализирует — : Super(ObjectInitializer)
9 Пустое тело функции.
```

<a id="sym-161577"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessor.cpp, строка 41 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogVSAccessor,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-161578"></a>

## FComBSTR::FComBSTR

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessor.cpp, строка 49 · function

```
FComBSTR::FComBSTR(const FString & Other)
```

AST · строки 49–52

```
51 Записывает в String значение SysAllocString(*Other)
```

<a id="sym-161579"></a>

## FComBSTR::~FComBSTR

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessor.cpp, строка 54 · function

```
FComBSTR::~FComBSTR()
```

Передаёт управление SysFreeString с аргументами String. Сам вызов записан как отдельная инструкция.

AST · строки 54–57

```
56 Вызывает SysFreeString(String)
```

<a id="sym-161580"></a>

## FComBSTR::operator BSTR

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessor.cpp, строка 59 · function

```
FComBSTR::operator BSTR()
```

Границы Ctags · строки 59–62

```
61 Возвращает String
```

<a id="sym-161581"></a>

## FCoInitializeScope::FCoInitializeScope

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessor.cpp, строка 71 · function

```
FCoInitializeScope::FCoInitializeScope()
```

AST · строки 71–75

```
73 Записывает в bInitialized значение FWindowsPlatformMisc::CoInitialize()
74 Вызывает UE_CLOGF(!bInitialized, LogVSAccessor, Error, "ERROR - Could not initialize COM library!")
```

<a id="sym-161582"></a>

## FCoInitializeScope::~FCoInitializeScope

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessor.cpp, строка 77 · function

```
FCoInitializeScope::~FCoInitializeScope()
```

AST · строки 77–83

```
79 Если (bInitialized)
81   Вызывает FWindowsPlatformMisc::CoUninitialize()
```

<a id="sym-161583"></a>

## FCoInitializeScope::IsValid

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessor.cpp, строка 85 · function

```
bool FCoInitializeScope::IsValid() const
```

AST · строки 85–88

```
87 Возвращает bInitialized
```

<a id="sym-161584"></a>

## OnModuleCompileStarted

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessor.cpp, строка 112 · function

```
void OnModuleCompileStarted(bool bIsAsyncCompile)
```

AST · строки 112–116

```
114 Объявляет — ISourceCodeAccessModule& SourceCodeAccessModule = FModuleManager::LoadModuleChecked<ISourceCodeAccessModule>("SourceCodeAccess");
115 Вызывает SourceCodeAccessModule.GetAccessor().SaveAllOpenDocuments()
```

<a id="sym-161585"></a>

## GetVisualStudioVersionForCompiler

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessor.cpp, строка 118 · function

```
int32 GetVisualStudioVersionForCompiler()
```

AST · строки 118–130

```
120 Ветка препроцессора — #if _MSC_VER >= 1950
121   Возвращает 18
122   Ветка препроцессора — #elif _MSC_VER >= 1930
123     Возвращает 17
124     Ветка препроцессора — #elif defined(__clang__)
125       Возвращает 0
126       Ветка препроцессора — #else
127         Операция — #error "FVisualStudioSourceCodeAccessor::RefreshAvailability - Unknown _MSC_VER! Please update this code for this version of MSVC."
128         Возвращает 0
```

<a id="sym-161586"></a>

## IsSolutionFilename

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessor.cpp, строка 148 · function

```
bool IsSolutionFilename(const FString & InFilename)
```

AST · строки 148–159

```
150 Перебор — for (const TCHAR* const Extension : VisualStudioRecognisedSolutionExtensions)
152   Если (InFilename.EndsWith(Extension, ESearchCase::IgnoreCase))
154     Возвращает true
158 Возвращает false
```

<a id="sym-161587"></a>

## StripSolutionExtension

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessor.cpp, строка 162 · function

```
FString StripSolutionExtension(const FString & InSolutionPath)
```

AST · строки 162–173

```
164 Перебор — for (const TCHAR* const Extension : VisualStudioSolutionExtensions)
166   Если (InSolutionPath.EndsWith(Extension, ESearchCase::IgnoreCase))
168     Возвращает InSolutionPath.LeftChop(FCString::Strlen(Extension))
172 Возвращает InSolutionPath
```

<a id="sym-161588"></a>

## AreSameSolution

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessor.cpp, строка 179 · function

```
bool AreSameSolution(const FString & InFirstPath,const FString & InSecondPath)
```

AST · строки 179–203

```
181 Если (InFirstPath.IsEmpty() || InSecondPath.IsEmpty())
183   Возвращает false
186 Если (InFirstPath.Equals(InSecondPath, ESearchCase::IgnoreCase))
188   Возвращает true
195 Объявляет — const FString FirstPathWithoutExtension = StripSolutionExtension(InFirstPath);
196 Объявляет — const FString SecondPathWithoutExtension = StripSolutionExtension(InSecondPath);
197 Если ((FirstPathWithoutExtension.Len() == InFirstPath.Len()) || (SecondPathWithoutExtension.Len() == InSecondPath.Len()))
199   Возвращает false
202 Возвращает FirstPathWithoutExtension.Equals(SecondPathWithoutExtension, ESearchCase::IgnoreCase)
```

<a id="sym-161589"></a>

## DoesCommandLineReferenceSolution

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessor.cpp, строка 209 · function

```
bool DoesCommandLineReferenceSolution(const FString & InCommandLine,const FString & InSolutionPath)
```

AST · строки 209–239

```
211 Если (InSolutionPath.IsEmpty())
213   Возвращает true
216 Если (InCommandLine.Contains(InSolutionPath))
218   Возвращает true
224 Объявляет — const FString SolutionPathWithoutExtension = StripSolutionExtension(InSolutionPath);
225 Если (SolutionPathWithoutExtension.Len() == InSolutionPath.Len())
227   Возвращает false
230 Перебор — for (const TCHAR* const Extension : VisualStudioSolutionExtensions)
232   Если (InCommandLine.Contains(SolutionPathWithoutExtension + Extension))
234     Возвращает true
238 Возвращает false
```

<a id="sym-161590"></a>

## GetSolutionExtensionPreference

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessor.cpp, строка 244 · function

```
int32 GetSolutionExtensionPreference(const FString & InSolutionPath)
```

AST · строки 244–255

```
246 Цикл — for (int32 ExtensionIndex = 0; ExtensionIndex < static_cast<int32>(UE_ARRAY_COUNT(VisualStudioSolutionExtensions)); ++ExtensionIndex)
248   Если (InSolutionPath.EndsWith(VisualStudioSolutionExtensions[ExtensionIndex], ESearchCase::IgnoreCase))
250     Возвращает ExtensionIndex
254 Возвращает static_cast<int32>(UE_ARRAY_COUNT(VisualStudioSolutionExtensions))
```

<a id="sym-161591"></a>

## ResolveSolutionPath

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessor.cpp, строка 262 · function

```
FString ResolveSolutionPath(const FString & InPathWithoutExtension)
```

AST · строки 262–274

```
264 Перебор — for (const TCHAR* const Extension : VisualStudioSolutionExtensions)
266   Объявляет — const FString CandidatePath = InPathWithoutExtension + Extension;
267   Если (FPaths::FileExists(CandidatePath))
269     Возвращает CandidatePath
273 Возвращает InPathWithoutExtension + VisualStudioSolutionExtensions[0]
```

<a id="sym-161592"></a>

## GetVisualStudioVersionForSolution

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessor.cpp, строка 276 · function

```
int32 GetVisualStudioVersionForSolution(const FString & InSolutionFile)
```

AST · строки 276–327

```
278 Если (FPaths::DirectoryExists(InSolutionFile))
281   Возвращает 0
283 Объявляет — static const FString VisualStudioVersionString = TEXT("# Visual Studio ");
289 Объявляет — FString SolutionFileToParse = InSolutionFile;
290 Если (SolutionFileToParse.EndsWith(TEXT(".slnx"), ESearchCase::IgnoreCase))
292   Объявляет — const FString SiblingSolutionFile = StripSolutionExtension(SolutionFileToParse) + TEXT(".sln");
293   Если (FPaths::FileExists(SiblingSolutionFile))
295     Записывает в SolutionFileToParse значение SiblingSolutionFile
299 Объявляет — FString SolutionFileContents;
300 Если (FFileHelper::LoadFileToString(SolutionFileContents, *SolutionFileToParse))
303   Объявляет — const int32 VersionStringStart = SolutionFileContents.Find(VisualStudioVersionString);
304   Если (VersionStringStart != INDEX_NONE)
306     Объявляет — const TCHAR* VersionChar = *SolutionFileContents + VersionStringStart + VisualStudioVersionString.Len();
308     Объявляет — const TCHAR VersionSuffix[] = TEXT("Version ");
309     Если (FCString::Strnicmp(VersionChar, VersionSuffix, UE_ARRAY_COUNT(VersionSuffix) - 1) == 0)
311       Обновляет VersionChar операцией += с UE_ARRAY_COUNT(VersionSuffix) - 1
314     Объявляет — FString VersionString;
315     Цикл — for (; FChar::IsDigit(*VersionChar); ++VersionChar)
317       Вызывает VersionString.AppendChar(*VersionChar)
320     Объявляет — int32 Version = 0;
321     Вызывает LexFromString(Version, *VersionString)
322     Возвращает Version
326 Возвращает 0
```

<a id="sym-161593"></a>

## FVisualStudioSourceCodeAccessor::Startup

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessor.cpp, строка 329 · function

```
void FVisualStudioSourceCodeAccessor::Startup()
```

AST · строки 329–342

```
331 Записывает в VSLaunchTime значение 0.0
333 Ветка препроцессора — #if WITH_EDITOR
335   Записывает в SaveVisualStudioDocumentsDelegateHandle значение IHotReloadModule::Get().OnModuleCompilerStarted().AddStatic( &OnModuleCompileStarted )
339 Вызывает GetSolutionPath()
341 Вызывает RefreshAvailability()
```

<a id="sym-161594"></a>

## FVisualStudioSourceCodeAccessor::RefreshAvailability

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessor.cpp, строка 344 · function

```
void FVisualStudioSourceCodeAccessor::RefreshAvailability()
```

AST · строки 344–356

```
346 Вызывает Locations.Reset()
351 Объявляет — FCoInitializeScope CoInitialze;
352 Если (CoInitialze.IsValid())
354   Вызывает AddVisualStudioVersionUsingVisualStudioSetupAPI(MinimumVisualStudioVersion)
```

<a id="sym-161595"></a>

## FVisualStudioSourceCodeAccessor::Shutdown

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessor.cpp, строка 358 · function

```
void FVisualStudioSourceCodeAccessor::Shutdown()
```

AST · строки 358–367

```
360 Ветка препроцессора — #if WITH_EDITOR
362   Если (IHotReloadModule::IsAvailable())
364     Вызывает IHotReloadModule::Get().OnModuleCompilerStarted().Remove( SaveVisualStudioDocumentsDelegateHandle )
```

<a id="sym-161596"></a>

## IsVisualStudioDTEMoniker

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessor.cpp, строка 371 · function

```
bool IsVisualStudioDTEMoniker(const FString & InName,const TArray<FVisualStudioSourceCodeAccessor::VisualStudioLocation> & InLocations)
```

AST · строки 371–382

```
373 Цикл — for(int32 VSVersion = 0; VSVersion < InLocations.Num(); VSVersion++)
375   Если (InName.StartsWith(InLocations[VSVersion].ROTMoniker))
377     Возвращает true
381 Возвращает false
```

<a id="sym-161597"></a>

## RetrieveOpenedVisualStudioSolutionsViaDTE

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessor.cpp, строка 385 · function

```
TArray<FString> RetrieveOpenedVisualStudioSolutionsViaDTE(const TArray<FVisualStudioSourceCodeAccessor::VisualStudioLocation> & InLocations)
```

AST · строки 385–463

```
387 Объявляет — TArray<FString> OpenedSolutions;
389 Объявляет — IRunningObjectTable* RunningObjectTable;
390 Если (SUCCEEDED(GetRunningObjectTable(0, &RunningObjectTable)) && RunningObjectTable)
392   Объявляет — IEnumMoniker* MonikersTable;
393   Если (SUCCEEDED(RunningObjectTable->EnumRunning(&MonikersTable)))
395     Вызывает MonikersTable->Reset()
398     Объявляет — IMoniker* CurrentMoniker;
399     Цикл с условием — while (MonikersTable->Next(1, &CurrentMoniker, NULL) == S_OK)
401       Объявляет — IBindCtx* BindContext;
402       Объявляет — LPOLESTR OutName;
403       Если (SUCCEEDED(CreateBindCtx(0, &BindContext)) && SUCCEEDED(CurrentMoniker->GetDisplayName(BindContext, NULL, &OutName)))
405         Если (IsVisualStudioDTEMoniker(FString(OutName), InLocations))
407           Объявляет — TComPtr<IUnknown> ComObject;
408           Если (SUCCEEDED(RunningObjectTable->GetObject(CurrentMoniker, &ComObject)))
410             Объявляет — TComPtr<EnvDTE::_DTE> TempDTE;
411             Если (SUCCEEDED(TempDTE.FromQueryInterface(__uuidof(EnvDTE::_DTE), ComObject)))
414               Объявляет — TComPtr<EnvDTE::_Solution> Solution;
415               Объявляет — BSTR OutPath = nullptr;
416               Если (SUCCEEDED(TempDTE->get_Solution(&Solution)) && SUCCEEDED(Solution->get_FullName(&OutPath)))
419                 Объявляет — FString Filename(OutPath);
420                 Вызывает FPaths::NormalizeFilename(Filename)
422                 Вызывает OpenedSolutions.AddUnique(Filename)
424                 Вызывает SysFreeString(OutPath)
426               Иначе
428                 Вызывает UE_LOGF(LogVSAccessor, Log, "Visual Studio is open but could not be queried - it may still be initializing or blocked by a modal operation")
431             Иначе
433               Вызывает UE_LOGF(LogVSAccessor, Warning, "Could not get DTE interface from returned Visual Studio instance")
436           Иначе
438             Вызывает UE_LOGF(LogVSAccessor, Warning, "Couldn't get Visual Studio COM object")
442       Иначе
444         Вызывает UE_LOGF(LogVSAccessor, Warning, "Couldn't get display name")
446       Вызывает BindContext->Release()
447       Вызывает CurrentMoniker->Release()
449     Вызывает MonikersTable->Release()
451   Иначе
453     Вызывает UE_LOGF(LogVSAccessor, Warning, "Couldn't enumerate ROT table")
455   Вызывает RunningObjectTable->Release()
457 Иначе
459   Вызывает UE_LOGF(LogVSAccessor, Warning, "Couldn't get ROT table")
462 Возвращает OpenedSolutions
```

<a id="sym-161598"></a>

## AccessVisualStudioViaDTE

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessor.cpp, строка 466 · function

```
EAccessVisualStudioResult AccessVisualStudioViaDTE(TComPtr<EnvDTE::_DTE> & OutDTE,const FString & InSolutionPath,const TArray<FVisualStudioSourceCodeAccessor::VisualStudioLocation> & InLocations)
```

AST · строки 466–556

```
468 Объявляет — EAccessVisualStudioResult AccessResult = EAccessVisualStudioResult::VSInstanceIsNotOpen;
471 Объявляет — IRunningObjectTable* RunningObjectTable;
472 Если (SUCCEEDED(GetRunningObjectTable(0, &RunningObjectTable)) && RunningObjectTable)
474   Объявляет — IEnumMoniker* MonikersTable;
475   Если (SUCCEEDED(RunningObjectTable->EnumRunning(&MonikersTable)))
477     Вызывает MonikersTable->Reset()
480     Объявляет — IMoniker* CurrentMoniker;
481     Цикл с условием — while(AccessResult != EAccessVisualStudioResult::VSInstanceIsOpen && MonikersTable->Next(1, &CurrentMoniker, NULL) == S_OK)
483       Объявляет — IBindCtx* BindContext;
484       Объявляет — LPOLESTR OutName;
485       Если (SUCCEEDED(CreateBindCtx(0, &BindContext)) && SUCCEEDED(CurrentMoniker->GetDisplayName(BindContext, NULL, &OutName)))
487         Если (IsVisualStudioDTEMoniker(FString(OutName), InLocations))
489           Объявляет — TComPtr<IUnknown> ComObject;
490           Если (SUCCEEDED(RunningObjectTable->GetObject(CurrentMoniker, &ComObject)))
492             Объявляет — TComPtr<EnvDTE::_DTE> TempDTE;
493             Если (SUCCEEDED(TempDTE.FromQueryInterface(__uuidof(EnvDTE::_DTE), ComObject)))
497               Объявляет — TComPtr<EnvDTE::_Solution> Solution;
498               Объявляет — BSTR OutPath = nullptr;
499               Если (SUCCEEDED(TempDTE->get_Solution(&Solution)) && SUCCEEDED(Solution->get_FullName(&OutPath)))
502                 Объявляет — FString Filename(OutPath);
503                 Вызывает FPaths::NormalizeFilename(Filename)
505                 Если (InSolutionPath.IsEmpty() || AreSameSolution(Filename, InSolutionPath))
507                   Записывает в OutDTE значение TempDTE
508                   Записывает в AccessResult значение EAccessVisualStudioResult::VSInstanceIsOpen
511                 Вызывает SysFreeString(OutPath)
513               Иначе
515                 Вызывает UE_LOGF(LogVSAccessor, Log, "Visual Studio is open but could not be queried - it may still be initializing or blocked by a modal operation")
516                 Записывает в AccessResult значение EAccessVisualStudioResult::VSInstanceIsBlocked
519             Иначе
521               Вызывает UE_LOGF(LogVSAccessor, Warning, "Could not get DTE interface from returned Visual Studio instance")
522               Записывает в AccessResult значение EAccessVisualStudioResult::VSInstanceIsBlocked
525           Иначе
527             Вызывает UE_LOGF(LogVSAccessor, Warning, "Couldn't get Visual Studio COM object")
528             Записывает в AccessResult значение EAccessVisualStudioResult::VSInstanceUnknown
532       Иначе
534         Вызывает UE_LOGF(LogVSAccessor, Warning, "Couldn't get display name")
535         Записывает в AccessResult значение EAccessVisualStudioResult::VSInstanceUnknown
537       Вызывает BindContext->Release()
538       Вызывает CurrentMoniker->Release()
540     Вызывает MonikersTable->Release()
542   Иначе
544     Вызывает UE_LOGF(LogVSAccessor, Warning, "Couldn't enumerate ROT table")
545     Записывает в AccessResult значение EAccessVisualStudioResult::VSInstanceUnknown
547   Вызывает RunningObjectTable->Release()
549 Иначе
551   Вызывает UE_LOGF(LogVSAccessor, Warning, "Couldn't get ROT table")
552   Записывает в AccessResult значение EAccessVisualStudioResult::VSInstanceUnknown
555 Возвращает AccessResult
```

<a id="sym-161599"></a>

## FVisualStudioSourceCodeAccessor::OpenVisualStudioSolutionViaDTE

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessor.cpp, строка 558 · function

```
bool FVisualStudioSourceCodeAccessor::OpenVisualStudioSolutionViaDTE()
```

AST · строки 558–606

```
561 Объявляет — FCoInitializeScope CoInitialze;
562 Если (!CoInitialze.IsValid())
564   Возвращает false
567 Объявляет — bool bSuccess = false;
569 Объявляет — TComPtr<EnvDTE::_DTE> DTE;
570 Объявляет — const FString SolutionPath = GetSolutionPath();
571 Выбор ветви — switch (AccessVisualStudioViaDTE(DTE, SolutionPath, GetPrioritizedVisualStudioVersions(SolutionPath)))
573   Ветка EAccessVisualStudioResult::VSInstanceIsOpen
576     Объявляет — TComPtr<EnvDTE::Window> MainWindow;
577     Если (SUCCEEDED(DTE->get_MainWindow(&MainWindow)) && SUCCEEDED(MainWindow->Activate()))
580       Записывает в bSuccess значение true
582     Иначе
584       Вызывает UE_LOGF(LogVSAccessor, Warning, "Couldn't set focus on Visual Studio.")
587     Выходит из ближайшего цикла или switch — break;
589   Ветка EAccessVisualStudioResult::VSInstanceIsNotOpen
592     Если (!IsVSLaunchInProgress())
594       Записывает в bSuccess значение RunVisualStudioAndOpenSolution(SolutionPath)
597     Выходит из ближайшего цикла или switch — break;
599   Ветка default
602     Выходит из ближайшего цикла или switch — break;
605 Возвращает bSuccess
```

<a id="sym-161600"></a>

## FVisualStudioSourceCodeAccessor::OpenVisualStudioFilesInternalViaDTE

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessor.cpp, строка 608 · function

```
bool FVisualStudioSourceCodeAccessor::OpenVisualStudioFilesInternalViaDTE(const TArray<FileOpenRequest> & Requests,bool & bWasDeferred)
```

AST · строки 608–804

```
610 Объявляет — ISourceCodeAccessModule& SourceCodeAccessModule = FModuleManager::LoadModuleChecked<ISourceCodeAccessModule>(TEXT("SourceCodeAccess"));
612 Объявляет — FCoInitializeScope CoInitialze;
613 Если (!CoInitialze.IsValid())
615   Вызывает UE_LOGF(LogVSAccessor, Error, "ERROR - Could not initialize COM library!")
616   Возвращает false
619 Объявляет — FString SolutionPath = GetSolutionPath();
620 Объявляет — TArray<VisualStudioLocation> InstalledLocations = GetPrioritizedVisualStudioVersions(SolutionPath);
623 Объявляет — TArray<FString> CurrentlyOpenedSolutions = RetrieveOpenedVisualStudioSolutionsViaDTE(InstalledLocations);
624 Если (!SolutionPath.IsEmpty())
626   Вызывает CurrentlyOpenedSolutions.Add(SolutionPath)
628 Записывает в SolutionPath значение RetrieveSolutionForFileOpenRequests(Requests, CurrentlyOpenedSolutions)
630 Объявляет — bool bDefer = false, bSuccess = false;
631 Объявляет — TComPtr<EnvDTE::_DTE> DTE;
633 Выбор ветви — switch (AccessVisualStudioViaDTE(DTE, SolutionPath, InstalledLocations))
635   Ветка EAccessVisualStudioResult::VSInstanceIsOpen
638     Объявляет — TComPtr<EnvDTE::Window> MainWindow;
639     Если (SUCCEEDED(DTE->get_MainWindow(&MainWindow)) && SUCCEEDED(MainWindow->Activate()))
643       Объявляет — TComPtr<EnvDTE::ItemOperations> ItemOperations;
644       Если (SUCCEEDED(DTE->get_ItemOperations(&ItemOperations)))
646         Перебор — for ( const FileOpenRequest& Request : Requests )
649           Если ( !FPaths::FileExists(Request.FullPath) )
651             Вызывает SourceCodeAccessModule.OnOpenFileFailed().Broadcast(Request.FullPath)
652             Обновляет bSuccess операцией |= с false
653             Переходит к следующей итерации — continue;
657           Объявляет — FString PlatformFilename = Request.FullPath;
658           Вызывает FPaths::MakePlatformFilename(PlatformFilename)
659           Объявляет — auto ANSIPath = StringCast<ANSICHAR>(*PlatformFilename);
660           Объявляет — FComBSTR COMStrFileName(ANSIPath.Get());
661           Объявляет — FComBSTR COMStrKind(EnvDTE::vsViewKindTextView);
662           Объявляет — TComPtr<EnvDTE::Window> Window;
663           Если ( SUCCEEDED(ItemOperations->OpenFile(COMStrFileName, COMStrKind, &Window)) )
667             Обновляет bSuccess операцией |= с true
670             Объявляет — TComPtr<EnvDTE::Document> Document;
671             Объявляет — TComPtr<IDispatch> SelectionDispatch;
672             Объявляет — TComPtr<EnvDTE::TextSelection> Selection;
674             Объявляет — int32 RetryCount = 5;
675             Тело цикла — do
682               Если (SUCCEEDED(DTE->get_ActiveDocument(&Document)) && Document.IsValid() && SUCCEEDED(Document->get_Selection(&SelectionDispatch)) && SelectionDispatch.IsValid() && SUCCEEDED(SelectionDispatch->QueryInterface(&Selection)) && Selection.IsValid())
686                 Выходит из ближайшего цикла или switch — break;
689               Если (RetryCount == 0)
691                 Вызывает UE_LOGF(LogVSAccessor, Warning, "Couldn't goto line number '%i' in '%ls'.", Request.LineNumber, *Request.FullPath)
693               Иначе
697                 Вызывает Document.Reset()
698                 Вызывает SelectionDispatch.Reset()
699                 Вызывает Selection.Reset()
701                 Вызывает FPlatformProcess::Sleep(0.1f)
675             Условие продолжения — (--RetryCount >= 0)
706             Если (Selection.IsValid() && !SUCCEEDED(Selection->MoveToLineAndOffset(Request.LineNumber, Request.ColumnNumber, VARIANT_FALSE)))
708               Если (!SUCCEEDED(Selection->GotoLine(Request.LineNumber, VARIANT_TRUE)))
710                 Вызывает UE_LOGF(LogVSAccessor, Warning, "Couldn't goto column number '%i' of line '%i' in '%ls'.", Request.ColumnNumber, Request.LineNumber, *Request.FullPath)
714           Иначе
716             Вызывает UE_LOGF(LogVSAccessor, Warning, "Couldn't open file '%ls'.", *Request.FullPath)
720         Вызывает VSLaunchFinished( true )
722       Иначе
724         Вызывает UE_LOGF(LogVSAccessor, Log, "Couldn't get item operations. Visual Studio may still be initializing.")
725         Записывает в bDefer значение true
728     Иначе
730       Вызывает UE_LOGF(LogVSAccessor, Warning, "Couldn't set focus on Visual Studio.")
733     Выходит из ближайшего цикла или switch — break;
735   Ветка EAccessVisualStudioResult::VSInstanceIsNotOpen
737     Записывает в bDefer значение true
740     Если ( IsInGameThread() )
743       Если ( !IsVSLaunchInProgress() )
746         Если ( !RunVisualStudioAndOpenSolution(SolutionPath) )
748           Записывает в bDefer значение false
750         Иначе
752           Вызывает VSLaunchStarted()
757     Выходит из ближайшего цикла или switch — break;
759   Ветка EAccessVisualStudioResult::VSInstanceIsBlocked
763     Записывает в bDefer значение true
765     Выходит из ближайшего цикла или switch — break;
767   Ветка default
770     Записывает в bDefer значение false
771     Выходит из ближайшего цикла или switch — break;
774 Если ( !bSuccess )
777   Если ( IsVSLaunchInProgress() && ( FPlatformTime::Seconds() - VSLaunchTime ) > 300 )
780     Записывает в bDefer значение false
781     Вызывает VSLaunchFinished(false)
784     Перебор — for ( const FileOpenRequest& Request : Requests )
786       Вызывает FPlatformProcess::LaunchFileInDefaultExternalApplication(*Request.FullPath)
791   Если ( bDefer )
793     Объявляет — FScopeLock Lock(&DeferredRequestsCriticalSection);
794     Вызывает DeferredRequests.Append(Requests)
796   Иначе
796     Если ( !bSuccess )
798       Вызывает UE_LOGF(LogVSAccessor, Warning, "Couldn't access Visual Studio")
802 Записывает в bWasDeferred значение bDefer
803 Возвращает bSuccess
```

<a id="sym-161601"></a>

## FVisualStudioSourceCodeAccessor::SaveAllOpenDocuments

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessor.cpp, строка 806 · function

```
bool FVisualStudioSourceCodeAccessor::SaveAllOpenDocuments() const
```

Внешние ветви препроцессора по исходному тексту

```
#if WITH_VISUALSTUDIO_DTE
```

AST · строки 806–838

```
808 Объявляет — FCoInitializeScope CoInitialze;
809 Если (!CoInitialze.IsValid())
811   Возвращает false
814 Объявляет — bool bSuccess = false;
816 Объявляет — TComPtr<EnvDTE::_DTE> DTE;
817 Объявляет — const FString SolutionPath = GetSolutionPath();
818 Если (AccessVisualStudioViaDTE(DTE, SolutionPath, GetPrioritizedVisualStudioVersions(SolutionPath)) == EAccessVisualStudioResult::VSInstanceIsOpen)
821   Объявляет — TComPtr<EnvDTE::Documents> Documents;
822   Если (SUCCEEDED(DTE->get_Documents(&Documents)) && SUCCEEDED(Documents->SaveAll()))
825     Записывает в bSuccess значение true
827   Иначе
829     Вызывает UE_LOGF(LogVSAccessor, Warning, "Couldn't save all documents")
832 Иначе
834   Вызывает UE_LOGF(LogVSAccessor, Warning, "Couldn't access Visual Studio")
837 Возвращает bSuccess
```

<a id="sym-161602"></a>

## FVisualStudioSourceCodeAccessor::VSLaunchStarted

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessor.cpp, строка 840 · function

```
void FVisualStudioSourceCodeAccessor::VSLaunchStarted()
```

Внешние ветви препроцессора по исходному тексту

```
#if WITH_VISUALSTUDIO_DTE
```

AST · строки 840–846

```
843 Объявляет — ISourceCodeAccessModule& SourceCodeAccessModule = FModuleManager::LoadModuleChecked<ISourceCodeAccessModule>(TEXT("SourceCodeAccess"));
844 Вызывает SourceCodeAccessModule.OnLaunchingCodeAccessor().Broadcast()
845 Записывает в VSLaunchTime значение FPlatformTime::Seconds()
```

<a id="sym-161603"></a>

## FVisualStudioSourceCodeAccessor::VSLaunchFinished

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessor.cpp, строка 848 · function

```
void FVisualStudioSourceCodeAccessor::VSLaunchFinished(bool bSuccess)
```

Внешние ветви препроцессора по исходному тексту

```
#if WITH_VISUALSTUDIO_DTE
```

AST · строки 848–854

```
851 Объявляет — ISourceCodeAccessModule& SourceCodeAccessModule = FModuleManager::LoadModuleChecked<ISourceCodeAccessModule>(TEXT("SourceCodeAccess"));
852 Вызывает SourceCodeAccessModule.OnDoneLaunchingCodeAccessor().Broadcast( bSuccess )
853 Записывает в VSLaunchTime значение 0.0
```

<a id="sym-161604"></a>

## FVisualStudioSourceCodeAccessor::SaveAllOpenDocuments

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessor.cpp, строка 859 · function

```
bool FVisualStudioSourceCodeAccessor::SaveAllOpenDocuments() const
```

Внешние ветви препроцессора по исходному тексту

```
#if WITH_VISUALSTUDIO_DTE → #else
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 859–859

```
859 Возвращает false
```

<a id="sym-161605"></a>

## FVisualStudioSourceCodeAccessor::VSLaunchStarted

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessor.cpp, строка 860 · function

```
void FVisualStudioSourceCodeAccessor::VSLaunchStarted()
```

Внешние ветви препроцессора по исходному тексту

```
#if WITH_VISUALSTUDIO_DTE → #else
```

AST · строки 860–860

```
860 Пустое тело функции.
```

<a id="sym-161606"></a>

## FVisualStudioSourceCodeAccessor::VSLaunchFinished

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessor.cpp, строка 861 · function

```
void FVisualStudioSourceCodeAccessor::VSLaunchFinished(bool bSuccess)
```

Внешние ветви препроцессора по исходному тексту

```
#if WITH_VISUALSTUDIO_DTE → #else
```

AST · строки 861–861

```
861 Пустое тело функции.
```

<a id="sym-161607"></a>

## GetProcessCommandLine

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessor.cpp, строка 865 · function

```
bool GetProcessCommandLine(const::DWORD InProcessID,FString & OutCommandLine)
```

AST · строки 865–938

```
867 Вызывает check(InProcessID)
869 Объявляет — FCoInitializeScope CoInitialze;
870 Если (!CoInitialze.IsValid())
872   Возвращает false
875 Объявляет — bool bSuccess = false;
877 Объявляет — ::IWbemLocator *pLoc = nullptr;
878 Если (SUCCEEDED(::CoCreateInstance(CLSID_WbemLocator, 0, CLSCTX_INPROC_SERVER, IID_IWbemLocator, (LPVOID*)&pLoc)))
880   Объявляет — FComBSTR ResourceName(TEXT("ROOT\\CIMV2"));
882   Объявляет — ::IWbemServices *pSvc = nullptr;
883   Если (SUCCEEDED(pLoc->ConnectServer(ResourceName, nullptr, nullptr, nullptr, 0, 0, 0, &pSvc)))
886     Если (SUCCEEDED(::CoSetProxyBlanket(pSvc, RPC_C_AUTHN_WINNT, RPC_C_AUTHZ_NONE, nullptr, RPC_C_AUTHN_LEVEL_CALL, RPC_C_IMP_LEVEL_IMPERSONATE, nullptr, EOAC_NONE)))
888       Объявляет — ::IEnumWbemClassObject* pEnumerator = nullptr;
889       Объявляет — const FString WQLQuery = FString::Printf(TEXT("SELECT ProcessId, CommandLine FROM Win32_Process WHERE ProcessId=%lu"), InProcessID);
891       Объявляет — FComBSTR WQLBstr(TEXT("WQL"));
892       Объявляет — FComBSTR WQLQueryBstr(*WQLQuery);
894       Если (SUCCEEDED(pSvc->ExecQuery(WQLBstr, WQLQueryBstr, WBEM_FLAG_FORWARD_ONLY | WBEM_FLAG_RETURN_IMMEDIATELY, nullptr, &pEnumerator)))
896         Цикл с условием — while (pEnumerator && !bSuccess)
898           Объявляет — ::IWbemClassObject *pclsObj = nullptr;
899           Объявляет — ::ULONG uReturn = 0;
900           Если (SUCCEEDED(pEnumerator->Next(WBEM_INFINITE, 1, &pclsObj, &uReturn)))
902             Если (uReturn == 1)
904               Объявляет — ::VARIANT vtProp;
906               Объявляет — ::DWORD CurProcessID = 0;
907               Если (SUCCEEDED(pclsObj->Get(TEXT("ProcessId"), 0, &vtProp, 0, 0)))
909                 Записывает в CurProcessID значение vtProp.ulVal
910                 Вызывает ::VariantClear(&vtProp)
913               Вызывает check(CurProcessID == InProcessID)
914               Если (SUCCEEDED(pclsObj->Get(TEXT("CommandLine"), 0, &vtProp, 0, 0)))
916                 Записывает в OutCommandLine значение vtProp.bstrVal
917                 Вызывает ::VariantClear(&vtProp)
919                 Записывает в bSuccess значение true
922               Вызывает pclsObj->Release()
927         Вызывает pEnumerator->Release()
931     Вызывает pSvc->Release()
934   Вызывает pLoc->Release()
937 Возвращает bSuccess
```

<a id="sym-161608"></a>

## GetTopWindowForProcess

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessor.cpp, строка 940 · function

```
::HWND GetTopWindowForProcess(const::DWORD InProcessID)
```

AST с фрагментами · строки 940–971

```
942 Вызывает check(InProcessID)
944 Операция — struct EnumWindowsData { ::DWORD InProcessID; ::HWND OutHwnd; static ::BOOL CALLBACK EnumWindowsProc(::HWND Hwnd, ::LPARAM lParam) { EnumWindowsData *const Data = (EnumWindowsData*)lParam; ::DWORD HwndProcessId = 0; ::GetWindowThreadProcessId(Hwnd, &HwndProcessId); if (HwndProcessId == Data->InProcessID) { Data->OutHwnd = Hwnd; return 0; // stop enumeration } return 1; // continue enumeration } }
965 Объявляет — EnumWindowsData Data;
966 Записывает в Data.InProcessID значение InProcessID
967 Записывает в Data.OutHwnd значение nullptr
968 Вызывает ::EnumWindows(&EnumWindowsData::EnumWindowsProc, (LPARAM)&Data)
970 Возвращает Data.OutHwnd
```

<a id="sym-161609"></a>

## GetTopWindowForProcess::EnumWindowsData::EnumWindowsProc

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessor.cpp, строка 949 · function

```
::BOOL CALLBACK GetTopWindowForProcess::EnumWindowsData::EnumWindowsProc(::HWND Hwnd,::LPARAM lParam)
```

AST · строки 949–962

```
951 Объявляет — EnumWindowsData *const Data = (EnumWindowsData*)lParam;
953 Объявляет — ::DWORD HwndProcessId = 0;
954 Вызывает ::GetWindowThreadProcessId(Hwnd, &HwndProcessId)
956 Если (HwndProcessId == Data->InProcessID)
958   Записывает в Data->OutHwnd значение Hwnd
959   Возвращает 0
961 Возвращает 1
```

<a id="sym-161610"></a>

## RetrieveOpenedVisualStudioSolutionsViaProcess

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessor.cpp, строка 974 · function

```
TArray<FString> RetrieveOpenedVisualStudioSolutionsViaProcess(const TArray<FVisualStudioSourceCodeAccessor::VisualStudioLocation> & InLocations)
```

AST · строки 974–1056

```
976 Объявляет — TArray<FString> OpenedSolutions;
978 Объявляет — ::HANDLE hProcessSnap = ::CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
979 Если (hProcessSnap != INVALID_HANDLE_VALUE)
981   Объявляет — MODULEENTRY32 ModuleEntry;
982   Записывает в ModuleEntry.dwSize значение sizeof(MODULEENTRY32)
984   Объявляет — PROCESSENTRY32 ProcEntry;
985   Записывает в ProcEntry.dwSize значение sizeof(PROCESSENTRY32)
989   Перебор — for (const auto& Location : InLocations)
991     Цикл — for (::BOOL bHasProcess = ::Process32First(hProcessSnap, &ProcEntry); bHasProcess; bHasProcess = ::Process32Next(hProcessSnap, &ProcEntry))
993       Объявляет — ::HANDLE hModuleSnap = ::CreateToolhelp32Snapshot(TH32CS_SNAPMODULE, ProcEntry.th32ProcessID);
994       Если (hModuleSnap != INVALID_HANDLE_VALUE)
996         Если (::Module32First(hModuleSnap, &ModuleEntry))
998           Объявляет — FString ProcPath = ModuleEntry.szExePath;
1000           Если (ProcPath == Location.ExecutablePath)
1005             Объявляет — FString CommandLine;
1006             Если (GetProcessCommandLine(ProcEntry.th32ProcessID, CommandLine))
1008               Объявляет — TArray<FString> Tokens;
1009               Вызывает CommandLine.ParseIntoArray(Tokens, TEXT(" "), /*InCullEmpty = */true)
1010               Объявляет — FString SolutionName;
1011               Объявляет — TArray<FString> SolutionNames;
1012               Вызывает Algo::TransformIf(Tokens, SolutionNames, [](const FString& InToken) { return IsSolutionFilename(InToken); }, [](const FString& InToken) { FString Filename = InToken.TrimStartAndEnd(); Filename.RemoveFromStart(TEXT("\"")); Filename.RemoveFromEnd(TEXT("\"")); FPaths::NormalizeFilename(Filename); return Filename; })
1023               Если (!SolutionNames.IsEmpty())
1025                 Вызывает OpenedSolutions.AddUnique(SolutionNames[0])
1028             Иначе
1030               Вызывает UE_LOGF(LogVSAccessor, Warning, "Couldn't access module information")
1034         Иначе
1036           Вызывает UE_LOGF(LogVSAccessor, Warning, "Couldn't access module table")
1039         Вызывает ::CloseHandle(hModuleSnap)
1041       Иначе
1043         Вызывает UE_LOGF(LogVSAccessor, Warning, "Couldn't access module table")
1048   Вызывает ::CloseHandle(hProcessSnap)
1050 Иначе
1052   Вызывает UE_LOGF(LogVSAccessor, Warning, "Couldn't access process table")
1055 Возвращает OpenedSolutions
```

<a id="sym-161611"></a>

## RetrieveOpenedVisualStudioSolutionsViaProcess::__anon9aab98030102

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessor.cpp, строка 1013 · function

```
RetrieveOpenedVisualStudioSolutionsViaProcess::__anon9aab98030102(const FString& InToken)
```

Лямбда AST · строки 1013–1013

```
1013 Захват лямбды — []
1013 Возвращает IsSolutionFilename(InToken)
```

<a id="sym-161612"></a>

## RetrieveOpenedVisualStudioSolutionsViaProcess::__anon9aab98030202

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessor.cpp, строка 1015 · function

```
RetrieveOpenedVisualStudioSolutionsViaProcess::__anon9aab98030202(const FString& InToken)
```

Лямбда AST · строки 1015–1021

```
1014 Захват лямбды — []
1016 Объявляет — FString Filename = InToken.TrimStartAndEnd();
1017 Вызывает Filename.RemoveFromStart(TEXT("\""))
1018 Вызывает Filename.RemoveFromEnd(TEXT("\""))
1019 Вызывает FPaths::NormalizeFilename(Filename)
1020 Возвращает Filename
```

<a id="sym-161613"></a>

## AccessVisualStudioViaProcess

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessor.cpp, строка 1058 · function

```
EAccessVisualStudioResult AccessVisualStudioViaProcess(::DWORD & OutProcessID,FString & OutExecutablePath,const FString & InSolutionPath,const TArray<FVisualStudioSourceCodeAccessor::VisualStudioLocation> & InLocations)
```

AST · строки 1058–1135

```
1060 Записывает в OutProcessID значение 0
1062 Объявляет — EAccessVisualStudioResult AccessResult = EAccessVisualStudioResult::VSInstanceIsNotOpen;
1064 Объявляет — ::HANDLE hProcessSnap = ::CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
1065 Если (hProcessSnap != INVALID_HANDLE_VALUE)
1067   Объявляет — MODULEENTRY32 ModuleEntry;
1068   Записывает в ModuleEntry.dwSize значение sizeof(MODULEENTRY32)
1070   Объявляет — PROCESSENTRY32 ProcEntry;
1071   Записывает в ProcEntry.dwSize значение sizeof(PROCESSENTRY32)
1075   Перебор — for (const auto& Location : InLocations)
1077     Цикл — for (::BOOL bHasProcess = ::Process32First(hProcessSnap, &ProcEntry); bHasProcess && !OutProcessID; bHasProcess = ::Process32Next(hProcessSnap, &ProcEntry))
1079       Объявляет — ::HANDLE hModuleSnap = ::CreateToolhelp32Snapshot(TH32CS_SNAPMODULE, ProcEntry.th32ProcessID);
1080       Если (hModuleSnap != INVALID_HANDLE_VALUE)
1082         Если (::Module32First(hModuleSnap, &ModuleEntry))
1084           Объявляет — FString ProcPath = ModuleEntry.szExePath;
1086           Если (ProcPath == Location.ExecutablePath)
1091             Объявляет — FString CommandLine;
1092             Если (GetProcessCommandLine(ProcEntry.th32ProcessID, CommandLine))
1094               Вызывает FPaths::NormalizeFilename(CommandLine)
1095               Если (DoesCommandLineReferenceSolution(CommandLine, InSolutionPath))
1097                 Записывает в OutProcessID значение ProcEntry.th32ProcessID
1098                 Записывает в OutExecutablePath значение Location.ExecutablePath
1099                 Записывает в AccessResult значение EAccessVisualStudioResult::VSInstanceIsOpen
1100                 Выходит из ближайшего цикла или switch — break;
1103             Иначе
1105               Вызывает UE_LOGF(LogVSAccessor, Warning, "Couldn't access module information")
1106               Записывает в AccessResult значение EAccessVisualStudioResult::VSInstanceUnknown
1110         Иначе
1112           Вызывает UE_LOGF(LogVSAccessor, Warning, "Couldn't access module table")
1113           Записывает в AccessResult значение EAccessVisualStudioResult::VSInstanceUnknown
1116         Вызывает ::CloseHandle(hModuleSnap)
1118       Иначе
1120         Вызывает UE_LOGF(LogVSAccessor, Warning, "Couldn't access module table")
1121         Записывает в AccessResult значение EAccessVisualStudioResult::VSInstanceUnknown
1126   Вызывает ::CloseHandle(hProcessSnap)
1128 Иначе
1130   Вызывает UE_LOGF(LogVSAccessor, Warning, "Couldn't access process table")
1131   Записывает в AccessResult значение EAccessVisualStudioResult::VSInstanceUnknown
1134 Возвращает AccessResult
```

<a id="sym-161614"></a>

## FVisualStudioSourceCodeAccessor::OpenSolution

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessor.cpp, строка 1137 · function

```
bool FVisualStudioSourceCodeAccessor::OpenSolution()
```

AST · строки 1137–1146

```
1139 Ветка препроцессора — #if WITH_VISUALSTUDIO_DTE
1140   Если (OpenVisualStudioSolutionViaDTE())
1142     Возвращает true
1145 Возвращает OpenVisualStudioSolutionViaProcess()
```

<a id="sym-161615"></a>

## FVisualStudioSourceCodeAccessor::OpenSolutionAtPath

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessor.cpp, строка 1148 · function

```
bool FVisualStudioSourceCodeAccessor::OpenSolutionAtPath(const FString & InSolutionPath)
```

AST с фрагментами · строки 1148–1172

```
1150 Объявляет — bool bSuccess = false;
1153 Объявляет — FScopeLock Lock(&CachedSolutionPathCriticalSection);
1154 Записывает в CachedSolutionPathOverride значение InSolutionPath
1156 Ветка препроцессора — #if WITH_VISUALSTUDIO_DTE
1157   Если (OpenVisualStudioSolutionViaDTE())
1159     Записывает в bSuccess значение true
1161   Фрагмент с неоднозначным синтаксисом — else
1164 Записывает в bSuccess значение OpenVisualStudioSolutionViaProcess()
1168 Объявляет — FScopeLock Lock(&CachedSolutionPathCriticalSection);
1169 Записывает в CachedSolutionPathOverride значение TEXT("")
1171 Возвращает bSuccess
```

<a id="sym-161616"></a>

## FVisualStudioSourceCodeAccessor::DoesSolutionExist

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessor.cpp, строка 1174 · function

```
bool FVisualStudioSourceCodeAccessor::DoesSolutionExist() const
```

AST · строки 1174–1178

```
1176 Объявляет — const FString SolutionPath = GetSolutionPath();
1177 Возвращает FPaths::FileExists(SolutionPath) || FPaths::DirectoryExists(SolutionPath)
```

<a id="sym-161617"></a>

## FVisualStudioSourceCodeAccessor::OpenVisualStudioFilesInternal

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessor.cpp, строка 1180 · function

```
bool FVisualStudioSourceCodeAccessor::OpenVisualStudioFilesInternal(const TArray<FileOpenRequest> & Requests)
```

AST · строки 1180–1192

```
1182 Ветка препроцессора — #if WITH_VISUALSTUDIO_DTE
1184   Объявляет — bool bWasDeferred = false;
1185   Если (OpenVisualStudioFilesInternalViaDTE(Requests, bWasDeferred) || bWasDeferred)
1187     Возвращает true
1191 Возвращает OpenVisualStudioFilesInternalViaProcess(Requests)
```

<a id="sym-161618"></a>

## FVisualStudioSourceCodeAccessor::OpenVisualStudioSolutionViaProcess

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessor.cpp, строка 1194 · function

```
bool FVisualStudioSourceCodeAccessor::OpenVisualStudioSolutionViaProcess()
```

AST · строки 1194–1224

```
1196 Объявляет — ::DWORD ProcessID = 0;
1197 Объявляет — FString Path;
1198 Объявляет — const FString SolutionPath = GetSolutionPath();
1199 Выбор ветви — switch (AccessVisualStudioViaProcess(ProcessID, Path, SolutionPath, GetPrioritizedVisualStudioVersions(SolutionPath)))
1201   Ветка EAccessVisualStudioResult::VSInstanceIsOpen
1204     Объявляет — ::HWND VisualStudioHwnd = GetTopWindowForProcess(ProcessID);
1205     Если (VisualStudioHwnd)
1209       Вызывает ::SwitchToThisWindow(VisualStudioHwnd, 0)
1211     Возвращает true
1214   Ветка EAccessVisualStudioResult::VSInstanceIsNotOpen
1215     Возвращает RunVisualStudioAndOpenSolution(SolutionPath)
1217   Ветка default
1220     Выходит из ближайшего цикла или switch — break;
1223 Возвращает false
```

<a id="sym-161619"></a>

## FVisualStudioSourceCodeAccessor::RetrieveSolutionForFileOpenRequests

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessor.cpp, строка 1226 · function

```
FString FVisualStudioSourceCodeAccessor::RetrieveSolutionForFileOpenRequests(const TArray<FileOpenRequest> & Requests,const TArray<FString> & CurrentlyOpenedSolutions) const
```

AST · строки 1226–1345

```
1229 Операция — struct FSolutionInfo { FSolutionInfo(const FString& InSolutionFile) : SolutionFile(InSolutionFile) {} // Describes the state of a solution file wrt the currently opened solutions (ordered by priority) enum class EOpenedSolutionState : uint8 { CurrentlyOpenedExactMatch = 0, // The solution is currently opened in visual studio CurrentlyOpened, // A solution with same file name but not the same absolute path is currently opened in visual studio NotOpened, // The solution is not currently opened in Visual Studio }; EOpenedSolutionState OpenedSolutionState = FSolutionInfo::EOpenedSolutionState::NotOpened; int32 RefCount = 0; FString SolutionFile; }
1247 Объявляет — const bool bUseUProject = GetDefault<UVisualStudioSourceCodeAccessSettings>()->bUproject;
1249 Объявляет — TArray<FSolutionInfo> SolutionFileInfos;
1250 Перебор — for (const FileOpenRequest& Request : Requests)
1252   Объявляет — FString CurrentPath = FPaths::GetPath(Request.FullPath);
1253   Цикл с условием — while (!CurrentPath.IsEmpty())
1255     Если (bUseUProject)
1257       Объявляет — TArray<FString> FilesInDirectory;
1258       Вызывает IFileManager::Get().FindFiles(FilesInDirectory, *CurrentPath, TEXT(".uproject"))
1259       Если (FilesInDirectory.Num() > 0)
1261         Объявляет — FSolutionInfo* SolutionInfo = SolutionFileInfos.FindByPredicate([&CurrentPath](const FSolutionInfo& InSolutionInfo) { return InSolutionInfo.SolutionFile == CurrentPath; });
1262         Если (SolutionInfo == nullptr)
1264           Записывает в SolutionInfo значение &SolutionFileInfos.Add_GetRef(FSolutionInfo(CurrentPath))
1266           Перебор — for (const FString& OpenedSolution : CurrentlyOpenedSolutions)
1268             Если (OpenedSolution.Equals(CurrentPath, ESearchCase::IgnoreCase))
1270               Записывает в SolutionInfo->OpenedSolutionState значение FSolutionInfo::EOpenedSolutionState::CurrentlyOpenedExactMatch
1271               Выходит из ближайшего цикла или switch — break;
1273             Если (FPaths::GetCleanFilename(OpenedSolution).Equals(CurrentPath, ESearchCase::IgnoreCase))
1275               Записывает в SolutionInfo->OpenedSolutionState значение FSolutionInfo::EOpenedSolutionState::CurrentlyOpened
1279         Операция — ++SolutionInfo->RefCount
1282     Иначе
1284       Объявляет — TArray<FString> FilesInDirectory;
1285       Перебор — for (const TCHAR* const Extension : VisualStudioRecognisedSolutionExtensions)
1287         Вызывает IFileManager::Get().FindFiles(FilesInDirectory, *CurrentPath, Extension)
1289       Перебор — for (const FString& FileInDirectory : FilesInDirectory)
1291         Объявляет — FString AbsoluteFileName = CurrentPath / FileInDirectory;
1292         Вызывает FPaths::NormalizeFilename(AbsoluteFileName)
1294         Объявляет — FSolutionInfo* SolutionInfo = SolutionFileInfos.FindByPredicate([&AbsoluteFileName](const FSolutionInfo& InSolutionInfo) { return InSolutionInfo.SolutionFile == AbsoluteFileName; });
1295         Если (SolutionInfo == nullptr)
1297           Записывает в SolutionInfo значение &SolutionFileInfos.Add_GetRef(FSolutionInfo(AbsoluteFileName))
1299           Перебор — for (const FString& OpenedSolution : CurrentlyOpenedSolutions)
1301             Если (AreSameSolution(OpenedSolution, AbsoluteFileName))
1303               Записывает в SolutionInfo->OpenedSolutionState значение FSolutionInfo::EOpenedSolutionState::CurrentlyOpenedExactMatch
1304               Выходит из ближайшего цикла или switch — break;
1306             Если (AreSameSolution(FPaths::GetCleanFilename(OpenedSolution), FileInDirectory))
1308               Записывает в SolutionInfo->OpenedSolutionState значение FSolutionInfo::EOpenedSolutionState::CurrentlyOpened
1312         Операция — ++SolutionInfo->RefCount
1315     Записывает в CurrentPath значение FPaths::GetPath(CurrentPath)
1320 Вызывает SolutionFileInfos.Sort([](const FSolutionInfo& InLHS, const FSolutionInfo& InRHS) { // Sort by ref count first, so that the most requested solution comes out on top : if (InLHS.RefCount < InRHS.RefCount) { return false; } else if (InLHS.RefCount == InRHS.RefCount) { if (InLHS.OpenedSolutionState != InRHS.OpenedSolutionState) { return (static_cast<uint8>(InLHS.OpenedSolutionState) < static_cast<uint8>(InRHS.OpenedSolutionState)); } /** Both serialisations of one solution are found by the search above and rank identically up to * this point, so settle the tie on the preferred serialisation rather than leaving the winner to * the order that the directory happened to be enumerated in. */ return (GetSolutionExtensionPreference(InLHS.SolutionFile) < GetSolutionExtensionPreference(InRHS.SolutionFile)); } return true; })
1344 Возвращает SolutionFileInfos.IsEmpty() ? FString() : SolutionFileInfos[0].SolutionFile
```

<a id="sym-161620"></a>

## FVisualStudioSourceCodeAccessor::RetrieveSolutionForFileOpenRequests::FSolutionInfo::FSolutionInfo

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessor.cpp, строка 1231 · function

```
FVisualStudioSourceCodeAccessor::RetrieveSolutionForFileOpenRequests::FSolutionInfo::FSolutionInfo(const FString & InSolutionFile)
```

AST · строки 1231–1233

```
1232 Инициализирует — : SolutionFile(InSolutionFile)
1233 Пустое тело функции.
```

<a id="sym-161621"></a>

## FVisualStudioSourceCodeAccessor::RetrieveSolutionForFileOpenRequests::__anon9aab98030302

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessor.cpp, строка 1261 · function

```
FVisualStudioSourceCodeAccessor::RetrieveSolutionForFileOpenRequests::__anon9aab98030302(const FSolutionInfo& InSolutionInfo)
```

Лямбда AST · строки 1261–1261

```
1261 Захват лямбды — [&CurrentPath]
1261 Возвращает InSolutionInfo.SolutionFile == CurrentPath
```

<a id="sym-161622"></a>

## FVisualStudioSourceCodeAccessor::RetrieveSolutionForFileOpenRequests::__anon9aab98030402

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessor.cpp, строка 1294 · function

```
FVisualStudioSourceCodeAccessor::RetrieveSolutionForFileOpenRequests::__anon9aab98030402(const FSolutionInfo& InSolutionInfo)
```

Лямбда AST · строки 1294–1294

```
1294 Захват лямбды — [&AbsoluteFileName]
1294 Возвращает InSolutionInfo.SolutionFile == AbsoluteFileName
```

<a id="sym-161623"></a>

## FVisualStudioSourceCodeAccessor::RetrieveSolutionForFileOpenRequests::__anon9aab98030502

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessor.cpp, строка 1321 · function

```
FVisualStudioSourceCodeAccessor::RetrieveSolutionForFileOpenRequests::__anon9aab98030502(const FSolutionInfo& InLHS, const FSolutionInfo& InRHS)
```

Лямбда AST · строки 1321–1342

```
1320 Захват лямбды — []
1323 Если (InLHS.RefCount < InRHS.RefCount)
1325   Возвращает false
1327 Иначе
1327   Если (InLHS.RefCount == InRHS.RefCount)
1329     Если (InLHS.OpenedSolutionState != InRHS.OpenedSolutionState)
1331       Возвращает (static_cast<uint8>(InLHS.OpenedSolutionState) < static_cast<uint8>(InRHS.OpenedSolutionState))
1338     Возвращает (GetSolutionExtensionPreference(InLHS.SolutionFile) < GetSolutionExtensionPreference(InRHS.SolutionFile))
1341 Возвращает true
```

<a id="sym-161624"></a>

## FVisualStudioSourceCodeAccessor::OpenVisualStudioFilesInternalViaProcess

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessor.cpp, строка 1347 · function

```
bool FVisualStudioSourceCodeAccessor::OpenVisualStudioFilesInternalViaProcess(const TArray<FileOpenRequest> & Requests)
```

AST · строки 1347–1382

```
1349 Объявляет — ::DWORD ProcessID = 0;
1350 Объявляет — FString Path;
1351 Объявляет — FString SolutionPath = GetSolutionPath();
1353 Объявляет — TArray<VisualStudioLocation> InstalledLocations = GetPrioritizedVisualStudioVersions(SolutionPath);
1356 Объявляет — TArray<FString> CurrentlyOpenedSolutions = RetrieveOpenedVisualStudioSolutionsViaProcess(InstalledLocations);
1357 Если (!SolutionPath.IsEmpty())
1359   Вызывает CurrentlyOpenedSolutions.Add(SolutionPath)
1361 Записывает в SolutionPath значение RetrieveSolutionForFileOpenRequests(Requests, CurrentlyOpenedSolutions)
1363 Выбор ветви — switch (AccessVisualStudioViaProcess(ProcessID, Path, SolutionPath, InstalledLocations))
1365   Ветка EAccessVisualStudioResult::VSInstanceIsOpen
1366     Возвращает RunVisualStudioAndOpenSolutionAndFiles(Path, "", &Requests)
1368   Ветка EAccessVisualStudioResult::VSInstanceIsNotOpen
1369     Если (CanRunVisualStudio(Path, SolutionPath))
1371       Возвращает RunVisualStudioAndOpenSolutionAndFiles(Path, SolutionPath, &Requests)
1373     Выходит из ближайшего цикла или switch — break;
1375   Ветка default
1378     Выходит из ближайшего цикла или switch — break;
1381 Возвращает false
```

<a id="sym-161625"></a>

## FVisualStudioSourceCodeAccessor::CanRunVisualStudio

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessor.cpp, строка 1384 · function

```
bool FVisualStudioSourceCodeAccessor::CanRunVisualStudio(FString & OutPath,const FString & InSolution) const
```

AST · строки 1384–1394

```
1386 Объявляет — TArray<VisualStudioLocation> PrioritizedLocations = GetPrioritizedVisualStudioVersions(InSolution);
1387 Если (PrioritizedLocations.Num() > 0)
1389   Записывает в OutPath значение PrioritizedLocations[0].ExecutablePath
1390   Возвращает true
1393 Возвращает false
```

<a id="sym-161626"></a>

## FVisualStudioSourceCodeAccessor::RunVisualStudioAndOpenSolution

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessor.cpp, строка 1396 · function

```
bool FVisualStudioSourceCodeAccessor::RunVisualStudioAndOpenSolution(const FString & InSolution) const
```

AST · строки 1396–1405

```
1398 Объявляет — FString Path;
1399 Если (CanRunVisualStudio(Path, InSolution))
1401   Возвращает RunVisualStudioAndOpenSolutionAndFiles(Path, InSolution, nullptr)
1404 Возвращает false
```

<a id="sym-161627"></a>

## FVisualStudioSourceCodeAccessor::OpenSourceFiles

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessor.cpp, строка 1407 · function

```
bool FVisualStudioSourceCodeAccessor::OpenSourceFiles(const TArray<FString> & AbsoluteSourcePaths)
```

AST · строки 1407–1422

```
1410 Если ( !IsVSLaunchInProgress() )
1412   Объявляет — TArray<FileOpenRequest> Requests;
1413   Перебор — for ( const FString& FullPath : AbsoluteSourcePaths )
1415     Вызывает Requests.Add(FileOpenRequest(FullPath, 1, 1))
1418   Возвращает OpenVisualStudioFilesInternal(Requests)
1421 Возвращает false
```

<a id="sym-161628"></a>

## FVisualStudioSourceCodeAccessor::AddSourceFiles

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessor.cpp, строка 1424 · function

```
bool FVisualStudioSourceCodeAccessor::AddSourceFiles(const TArray<FString> & AbsoluteSourcePaths,const TArray<FString> & AvailableModules)
```

AST · строки 1424–1622

```
1426 Объявляет — bool bSuccess = false;
1430 Ветка препроцессора — #if 0
1432   Ветка препроцессора — #if WITH_VISUALSTUDIO_DTE
1433     Записывает в bSuccess значение true
1434     Операция — struct FModuleNameAndPath { FString ModuleBuildFilePath; FString ModulePath; FName ModuleName; }
1441     Объявляет — TArray<FModuleNameAndPath> ModuleNamesAndPaths;
1442     Вызывает ModuleNamesAndPaths.Reserve(AvailableModules.Num())
1443     Перебор — for (const FString& AvailableModule : AvailableModules)
1445       Объявляет — static const int32 BuildFileExtensionLen = FString(TEXT(".Build.cs")).Len();
1448       Объявляет — FModuleNameAndPath ModuleNameAndPath;
1449       Записывает в ModuleNameAndPath.ModuleBuildFilePath значение FPaths::ConvertRelativePathToFull(AvailableModule)
1450       Записывает в ModuleNameAndPath.ModulePath значение FPaths::GetPath(ModuleNameAndPath.ModuleBuildFilePath)
1451       Записывает в ModuleNameAndPath.ModuleName значение *FPaths::GetCleanFilename(ModuleNameAndPath.ModuleBuildFilePath).LeftChop(BuildFileExtensionLen)
1452       Вызывает ModuleNamesAndPaths.Add(ModuleNameAndPath)
1455     Операция — struct FModuleNewSourceFiles { FModuleNameAndPath ModuleNameAndPath; TArray<FString> NewSourceFiles; }
1462     Объявляет — TMap<FName, FModuleNewSourceFiles> ModuleToNewSourceFiles;
1464     Объявляет — const FModuleNameAndPath* LastSourceFilesModule = nullptr;
1465     Перебор — for (const FString& SourceFile : AbsoluteSourcePaths)
1468       Если (LastSourceFilesModule && SourceFile.StartsWith(LastSourceFilesModule->ModulePath + "/"))
1470         Объявляет — FModuleNewSourceFiles& ModuleNewSourceFiles = ModuleToNewSourceFiles.FindChecked(LastSourceFilesModule->ModuleName);
1471         Вызывает ModuleNewSourceFiles.NewSourceFiles.Add(SourceFile)
1472         Переходит к следующей итерации — continue;
1476       Записывает в LastSourceFilesModule значение nullptr
1477       Перебор — for (const FModuleNameAndPath& ModuleNameAndPath : ModuleNamesAndPaths)
1479         Если (SourceFile.StartsWith(ModuleNameAndPath.ModulePath + "/"))
1481           Записывает в LastSourceFilesModule значение &ModuleNameAndPath
1483           Объявляет — FModuleNewSourceFiles& ModuleNewSourceFiles = ModuleToNewSourceFiles.FindOrAdd(ModuleNameAndPath.ModuleName);
1484           Записывает в ModuleNewSourceFiles.ModuleNameAndPath значение ModuleNameAndPath
1485           Вызывает ModuleNewSourceFiles.NewSourceFiles.Add(SourceFile)
1486           Выходит из ближайшего цикла или switch — break;
1491       Если (!LastSourceFilesModule)
1493         Вызывает UE_LOGF(LogVSAccessor, Warning, "Cannot add source file '%ls' as it doesn't belong to a known module", *SourceFile)
1494         Записывает в bSuccess значение false
1499     Объявляет — TComPtr<EnvDTE::_DTE> DTE;
1500     Объявляет — const FString SolutionPath = GetSolutionPath();
1501     Если (AccessVisualStudioViaDTE(DTE, SolutionPath, GetPrioritizedVisualStudioVersions(SolutionPath)) == EAccessVisualStudioResult::VSInstanceIsOpen)
1503       Объявляет — TComPtr<EnvDTE::_Solution> Solution;
1504       Если (SUCCEEDED(DTE->get_Solution(&Solution)) && Solution)
1507         Перебор — for (const auto& ModuleNewSourceFilesKeyValue : ModuleToNewSourceFiles)
1509           Объявляет — const FModuleNewSourceFiles& ModuleNewSourceFiles = ModuleNewSourceFilesKeyValue.Value;
1511           Объявляет — const FString& ModuleBuildFilePath = ModuleNewSourceFiles.ModuleNameAndPath.ModuleBuildFilePath;
1512           Объявляет — auto ANSIModuleBuildFilePath = StringCast<ANSICHAR>(*ModuleBuildFilePath);
1513           Объявляет — FComBSTR COMStrModuleBuildFilePath(ANSIModuleBuildFilePath.Get());
1515           Объявляет — TComPtr<EnvDTE::ProjectItem> BuildFileProjectItem;
1516           Если (SUCCEEDED(Solution->FindProjectItem(COMStrModuleBuildFilePath, &BuildFileProjectItem)) && BuildFileProjectItem)
1519             Объявляет — TComPtr<EnvDTE::ProjectItems> ModuleProjectFolder;
1520             Если (SUCCEEDED(BuildFileProjectItem->get_Collection(&ModuleProjectFolder)) && ModuleProjectFolder)
1522               Перебор — for (const FString& SourceFile : AbsoluteSourcePaths)
1524                 Объявляет — const FString ProjectRelativeSourceFilePath = SourceFile.Mid(ModuleNewSourceFiles.ModuleNameAndPath.ModulePath.Len());
1525                 Объявляет — TArray<FString> SourceFileParts;
1526                 Вызывает ProjectRelativeSourceFilePath.ParseIntoArray(SourceFileParts, TEXT("/"), true)
1528                 Если (SourceFileParts.Num() == 0)
1531                   Записывает в bSuccess значение false
1532                   Переходит к следующей итерации — continue;
1535                 Объявляет — TComPtr<EnvDTE::ProjectItems> CurProjectItems = ModuleProjectFolder;
1538                 Цикл — for (int32 FilePartIndex = 0; FilePartIndex < SourceFileParts.Num() - 1 && CurProjectItems; ++FilePartIndex)
1540                   Объявляет — const FString& SourceFilePart = SourceFileParts[FilePartIndex];
1542                   Объявляет — auto ANSIPart = StringCast<ANSICHAR>(*SourceFilePart);
1543                   Объявляет — FComBSTR COMStrFilePart(ANSIPart.Get());
1545                   Объявляет — ::VARIANT vProjectItemName;
1546                   Записывает в vProjectItemName.vt значение VT_BSTR
1547                   Записывает в vProjectItemName.bstrVal значение COMStrFilePart
1549                   Объявляет — TComPtr<EnvDTE::ProjectItem> ProjectItem;
1550                   Если (SUCCEEDED(CurProjectItems->Item(vProjectItemName, &ProjectItem)) && !ProjectItem)
1553                     Вызывает CurProjectItems->AddFolder(COMStrFilePart, nullptr, &ProjectItem)
1556                   Если (ProjectItem)
1558                     Вызывает ProjectItem->get_ProjectItems(&CurProjectItems)
1560                   Иначе
1562                     Записывает в CurProjectItems значение nullptr
1566                 Если (!CurProjectItems)
1569                   Записывает в bSuccess значение false
1570                   Переходит к следующей итерации — continue;
1574                 Объявляет — auto ANSIPath = StringCast<ANSICHAR>(*SourceFile);
1575                 Объявляет — FComBSTR COMStrFileName(ANSIPath.Get());
1576                 Объявляет — TComPtr<EnvDTE::ProjectItem> FileProjectItem;
1577                 Если (SUCCEEDED(CurProjectItems->AddFromFile(COMStrFileName, &FileProjectItem)))
1579                   Обновляет bSuccess операцией &= с true
1584               Объявляет — TComPtr<EnvDTE::Project> Project;
1585               Если (SUCCEEDED(ModuleProjectFolder->get_ContainingProject(&Project)) && Project)
1587                 Вызывает Project->Save(nullptr)
1590             Иначе
1592               Вызывает UE_LOGF(LogVSAccessor, Warning, "Cannot add source files as we failed to get the parent items container for the '%ls' item", *ModuleBuildFilePath)
1593               Записывает в bSuccess значение false
1596           Иначе
1598             Вызывает UE_LOGF(LogVSAccessor, Warning, "Cannot add source files as we failed to find '%ls' in the solution", *ModuleBuildFilePath)
1599             Записывает в bSuccess значение false
1603       Иначе
1605         Вызывает UE_LOGF(LogVSAccessor, Warning, "Cannot add source files as Visual Studio failed to return a solution when queried")
1606         Записывает в bSuccess значение false
1609     Иначе
1611       Вызывает UE_LOGF(LogVSAccessor, Verbose, "Cannot add source files as Visual Studio is either not open or not responding")
1612       Записывает в bSuccess значение false
1615   Ветка препроцессора — #else
1618     Вызывает OpenSourceFiles(AbsoluteSourcePaths)
1621 Возвращает bSuccess
```

<a id="sym-161629"></a>

## FVisualStudioSourceCodeAccessor::OpenFileAtLine

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessor.cpp, строка 1624 · function

```
bool FVisualStudioSourceCodeAccessor::OpenFileAtLine(const FString & FullPath,int32 LineNumber,int32 ColumnNumber)
```

AST · строки 1624–1643

```
1627 Если (LineNumber == 0)
1629   Операция — LineNumber++
1631 Если (ColumnNumber == 0)
1633   Операция — ColumnNumber++
1637 Если (!IsVSLaunchInProgress())
1639   Возвращает OpenVisualStudioFileAtLineInternal(FullPath, LineNumber, ColumnNumber)
1642 Возвращает false
```

<a id="sym-161630"></a>

## FVisualStudioSourceCodeAccessor::OpenVisualStudioFileAtLineInternal

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessor.cpp, строка 1645 · function

```
bool FVisualStudioSourceCodeAccessor::OpenVisualStudioFileAtLineInternal(const FString & FullPath,int32 LineNumber,int32 ColumnNumber)
```

AST · строки 1645–1651

```
1647 Объявляет — TArray<FileOpenRequest> Requests;
1648 Вызывает Requests.Add(FileOpenRequest(FullPath, LineNumber, ColumnNumber))
1650 Возвращает OpenVisualStudioFilesInternal(Requests)
```

<a id="sym-161631"></a>

## FVisualStudioSourceCodeAccessor::AddVisualStudioVersion

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessor.cpp, строка 1653 · function

```
void FVisualStudioSourceCodeAccessor::AddVisualStudioVersion(const int MajorVersion,const bool bAllowExpress)
```

AST · строки 1653–1694

```
1655 Объявляет — FString CommonToolsPath;
1656 Если (!FPlatformMisc::GetVSComnTools(MajorVersion, CommonToolsPath))
1658   Завершает вызов без значения
1661 Объявляет — FString BaseExecutablePath = FPaths::Combine(*CommonToolsPath, TEXT(".."), TEXT("IDE"));
1662 Вызывает FPaths::NormalizeDirectoryName(BaseExecutablePath)
1663 Вызывает FPaths::CollapseRelativeDirectories(BaseExecutablePath)
1665 Объявляет — VisualStudioLocation NewLocation;
1666 Записывает в NewLocation.VersionNumber значение MajorVersion
1667 Записывает в NewLocation.bPreviewRelease значение false
1668 Записывает в NewLocation.ExecutablePath значение BaseExecutablePath / TEXT("devenv.exe")
1669 Ветка препроцессора — #if WITH_VISUALSTUDIO_DTE
1670   Записывает в NewLocation.ROTMoniker значение FString::Printf(TEXT("!VisualStudio.DTE.%d.0"), MajorVersion)
1674 Объявляет — const bool bDevEnvExists = FPaths::FileExists(NewLocation.ExecutablePath);
1675 Если (bDevEnvExists)
1677   Вызывает Locations.Add(NewLocation)
1680 Если (bAllowExpress)
1682   Записывает в NewLocation.ExecutablePath значение BaseExecutablePath / TEXT("WDExpress.exe")
1683   Ветка препроцессора — #if WITH_VISUALSTUDIO_DTE
1684     Записывает в NewLocation.ROTMoniker значение FString::Printf(TEXT("!WDExpress.DTE.%d.0"), MajorVersion)
1688   Объявляет — const bool bWDExpressExists = FPaths::FileExists(NewLocation.ExecutablePath);
1689   Если (bWDExpressExists)
1691     Вызывает Locations.Add(NewLocation)
```

<a id="sym-161632"></a>

## FVisualStudioSourceCodeAccessor::AddVisualStudioVersionUsingVisualStudioSetupAPI

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessor.cpp, строка 1696 · function

```
void FVisualStudioSourceCodeAccessor::AddVisualStudioVersionUsingVisualStudioSetupAPI(int MinimumVersionNumber)
```

AST · строки 1696–1789

```
1698 Объявляет — FCoInitializeScope CoInitialze;
1699 Если (!CoInitialze.IsValid())
1701   Завершает вызов без значения
1705 Объявляет — TComPtr<ISetupConfiguration2> Query;
1706 Объявляет — HRESULT Result = CoCreateInstance(__uuidof(SetupConfiguration), nullptr, CLSCTX_ALL, __uuidof(ISetupConfiguration2), (LPVOID*)&Query);
1707 Если (FAILED(Result))
1709   Вызывает UE_LOGF(LogVSAccessor, Display, "Unable to create Visual Studio setup instance: %08x", Result)
1710   Завершает вызов без значения
1714 Объявляет — TComPtr<IEnumSetupInstances> EnumSetupInstances;
1715 Записывает в Result значение Query->EnumAllInstances(&EnumSetupInstances)
1716 Если (FAILED(Result))
1718   Вызывает UE_LOGF(LogVSAccessor, Warning, "Unable to query Visual Studio setup instances: %08x", Result)
1719   Завершает вызов без значения
1723 Объявляет — TComPtr<ISetupInstance> Instance;
1724 Цикл — for (;;)
1726   Объявляет — unsigned long NumFetched = 0;
1727   Записывает в Result значение EnumSetupInstances->Next(1, &Instance, &NumFetched)
1728   Если (FAILED(Result) || NumFetched == 0)
1730     Выходит из ближайшего цикла или switch — break;
1733   Объявляет — TComPtr<ISetupInstance2> Instance2;
1734   Записывает в Result значение Instance->QueryInterface(__uuidof(ISetupInstance2), (LPVOID*)&Instance2)
1735   Если (SUCCEEDED(Result))
1737     Объявляет — InstanceState State;
1738     Записывает в Result значение Instance2->GetState(&State)
1739     Если (SUCCEEDED(Result) && (State & eLocal) != 0)
1741       Объявляет — BSTR InstallationVersion;
1742       Записывает в Result значение Instance2->GetInstallationVersion(&InstallationVersion)
1743       Если (SUCCEEDED(Result))
1745         Объявляет — int Major, Minor, Build, Patch;
1746         Объявляет — int ScanResult = swscanf_s(InstallationVersion, TEXT("%d.%d.%d.%d"), &Major, &Minor, &Build, &Patch);
1747         Если (ScanResult == 4 && Major >= MinimumVersionNumber)
1749           Объявляет — BSTR InstallationPath;
1750           Записывает в Result значение Instance2->GetInstallationPath(&InstallationPath)
1751           Если (SUCCEEDED(Result))
1753             Объявляет — BSTR ProductPath;
1754             Записывает в Result значение Instance2->GetProductPath(&ProductPath)
1755             Если (SUCCEEDED(Result))
1757               Объявляет — VisualStudioLocation NewLocation;
1758               Записывает в NewLocation.VersionNumber значение Major
1759               Записывает в NewLocation.bPreviewRelease значение false
1760               Записывает в NewLocation.ExecutablePath значение FString::Printf(TEXT("%s\\%s"), InstallationPath, ProductPath)
1761               Ветка препроцессора — #if WITH_VISUALSTUDIO_DTE
1762                 Записывает в NewLocation.ROTMoniker значение FString::Printf(TEXT("!VisualStudio.DTE.%d.0"), Major)
1765               Объявляет — TComPtr<ISetupInstanceCatalog> Catalog;
1766               Записывает в Result значение Instance2->QueryInterface(__uuidof(ISetupInstanceCatalog), (LPVOID*)&Catalog)
1767               Если (SUCCEEDED(Result) && Catalog != nullptr)
1769                 Объявляет — VARIANT_BOOL PrereleaseFlag;
1770                 Записывает в Result значение Catalog->IsPrerelease(&PrereleaseFlag)
1771                 Если (SUCCEEDED(Result) && PrereleaseFlag == VARIANT_TRUE)
1773                   Записывает в NewLocation.bPreviewRelease значение true
1777               Вызывает Locations.Add(NewLocation)
1779               Вызывает SysFreeString(ProductPath)
1781             Вызывает SysFreeString(InstallationPath)
1784         Вызывает SysFreeString(InstallationVersion)
```

<a id="sym-161633"></a>

## FVisualStudioSourceCodeAccessor::VisualStudioVersionSortWeight

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessor.cpp, строка 1791 · function

```
int32 FVisualStudioSourceCodeAccessor::VisualStudioVersionSortWeight(const VisualStudioLocation & InLocation,const int32 ExactVersion,const bool bPreferPreview) const
```

AST · строки 1791–1798

```
1793 Возвращает // First sort by VersionNumber. If the version matches ExactVersion it should be prioritized (InLocation.VersionNumber == ExactVersion ? InLocation.VersionNumber * 100 : InLocation.VersionNumber * 10) // Then by if a preview release is preferred or not + (InLocation.bPreviewRelease == bPreferPreview ? 1 : 0)
```

<a id="sym-161634"></a>

## FVisualStudioSourceCodeAccessor::GetPrioritizedVisualStudioVersions

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessor.cpp, строка 1800 · function

```
TArray<FVisualStudioSourceCodeAccessor::VisualStudioLocation> FVisualStudioSourceCodeAccessor::GetPrioritizedVisualStudioVersions(const FString & InSolution) const
```

AST · строки 1800–1818

```
1802 Объявляет — TArray<VisualStudioLocation> PrioritizedLocations = Locations;
1804 Объявляет — int32 SolutionVersion = GetVisualStudioVersionForSolution(InSolution);
1805 Если (SolutionVersion == 0)
1807   Записывает в SolutionVersion значение GetVisualStudioVersionForCompiler()
1810 Объявляет — const bool bPreferPreview = GetDefault<UVisualStudioSourceCodeAccessSettings>()->bPreview;
1812 Вызывает PrioritizedLocations.StableSort([&](const VisualStudioLocation& InFirst, const VisualStudioLocation& InSecond) -> bool { return VisualStudioVersionSortWeight(InFirst, SolutionVersion, bPreferPreview) >= VisualStudioVersionSortWeight(InSecond, SolutionVersion, bPreferPreview); })
1817 Возвращает PrioritizedLocations
```

<a id="sym-161635"></a>

## FVisualStudioSourceCodeAccessor::GetPrioritizedVisualStudioVersions::__anon9aab98030602

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessor.cpp, строка 1813 · function

```
bool FVisualStudioSourceCodeAccessor::GetPrioritizedVisualStudioVersions::__anon9aab98030602(const VisualStudioLocation& InFirst, const VisualStudioLocation& InSecond)
```

Лямбда AST · строки 1813–1815

```
1812 Захват лямбды — [&]
1814 Возвращает VisualStudioVersionSortWeight(InFirst, SolutionVersion, bPreferPreview) >= VisualStudioVersionSortWeight(InSecond, SolutionVersion, bPreferPreview)
```

<a id="sym-161636"></a>

## FVisualStudioSourceCodeAccessor::RunVisualStudioAndOpenSolutionAndFiles

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessor.cpp, строка 1820 · function

```
bool FVisualStudioSourceCodeAccessor::RunVisualStudioAndOpenSolutionAndFiles(const FString & ExecutablePath,const FString & SolutionPath,const TArray<FileOpenRequest> * const Requests) const
```

AST · строки 1820–1877

```
1822 Объявляет — ISourceCodeAccessModule& SourceCodeAccessModule = FModuleManager::LoadModuleChecked<ISourceCodeAccessModule>(TEXT("SourceCodeAccess"));
1824 Объявляет — FString Params;
1827 Если (!SolutionPath.IsEmpty())
1829   Если (FPaths::FileExists(SolutionPath) || FPaths::DirectoryExists(SolutionPath))
1831     Обновляет Params операцией += с TEXT("\"")
1832     Обновляет Params операцией += с SolutionPath
1833     Обновляет Params операцией += с TEXT("\"")
1835   Иначе
1837     Вызывает SourceCodeAccessModule.OnOpenFileFailed().Broadcast(SolutionPath)
1838     Возвращает false
1842 Если (Requests)
1844   Объявляет — int32 GoToLine = 0;
1845   Перебор — for (const FileOpenRequest& Request : *Requests)
1848     Если (FPaths::FileExists(Request.FullPath))
1850       Обновляет Params операцией += с TEXT(" \"")
1851       Объявляет — FString PlatformFilename = Request.FullPath;
1852       Вызывает FPaths::MakePlatformFilename(PlatformFilename)
1853       Обновляет Params операцией += с PlatformFilename
1854       Обновляет Params операцией += с TEXT("\"")
1856       Записывает в GoToLine значение Request.LineNumber
1858     Иначе
1860       Вызывает SourceCodeAccessModule.OnOpenFileFailed().Broadcast(Request.FullPath)
1861       Возвращает false
1865   Если (GoToLine > 0)
1867     Обновляет Params операцией += с FString::Printf(TEXT(" /command \"edit.goto %d\""), GoToLine)
1871 Вызывает UE_LOGF(LogVSAccessor, Log, "No running Visual Studio instance could be reused, launching '%ls' with parameters '%ls'", *ExecutablePath, *Params)
1873 Объявляет — FProcHandle WorkerHandle = FPlatformProcess::CreateProc(*ExecutablePath, *Params, true, false, false, nullptr, 0, nullptr, nullptr);
1874 Объявляет — bool bSuccess = WorkerHandle.IsValid();
1875 Вызывает FPlatformProcess::CloseProc(WorkerHandle)
1876 Возвращает bSuccess
```

<a id="sym-161637"></a>

## FVisualStudioSourceCodeAccessor::CanAccessSourceCode

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessor.cpp, строка 1879 · function

```
bool FVisualStudioSourceCodeAccessor::CanAccessSourceCode() const
```

AST · строки 1879–1883

```
1882 Возвращает Locations.Num() > 0
```

<a id="sym-161638"></a>

## FVisualStudioSourceCodeAccessor::GetFName

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessor.cpp, строка 1885 · function

```
FName FVisualStudioSourceCodeAccessor::GetFName() const
```

Возвращает результат FName с аргументами "VisualStudioSourceCodeAccessor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1885–1888

```
1887 Возвращает FName("VisualStudioSourceCodeAccessor")
```

<a id="sym-161639"></a>

## FVisualStudioSourceCodeAccessor::GetNameText

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessor.cpp, строка 1890 · function

```
FText FVisualStudioSourceCodeAccessor::GetNameText() const
```

Возвращает результат LOCTEXT с аргументами "VisualStudioDisplayName", "Visual Studio". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1890–1893

```
1892 Возвращает LOCTEXT("VisualStudioDisplayName", "Visual Studio")
```

<a id="sym-161640"></a>

## FVisualStudioSourceCodeAccessor::GetDescriptionText

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessor.cpp, строка 1895 · function

```
FText FVisualStudioSourceCodeAccessor::GetDescriptionText() const
```

Возвращает результат LOCTEXT с аргументами "VisualStudioDisplayDesc", "Open source code files in Visual Studio". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1895–1898

```
1897 Возвращает LOCTEXT("VisualStudioDisplayDesc", "Open source code files in Visual Studio")
```

<a id="sym-161641"></a>

## FVisualStudioSourceCodeAccessor::GetSolutionPath

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessor.cpp, строка 1900 · function

```
FString FVisualStudioSourceCodeAccessor::GetSolutionPath() const
```

AST · строки 1900–1957

```
1902 Объявляет — FScopeLock Lock(&CachedSolutionPathCriticalSection);
1904 Если (IsInGameThread())
1906   Объявляет — const bool bUseUProject = GetDefault<UVisualStudioSourceCodeAccessSettings>()->bUproject;
1907   Если (CachedSolutionPathOverride.Len() > 0)
1909     Если (bUseUProject)
1911       Записывает в CachedSolutionPath значение FPaths::GetPath(CachedSolutionPathOverride)
1912       Вызывает FPaths::NormalizeDirectoryName(CachedSolutionPath)
1914     Иначе
1916       Записывает в CachedSolutionPath значение ResolveSolutionPath(CachedSolutionPathOverride)
1917       Вызывает FPaths::NormalizeFilename(CachedSolutionPath)
1920   Иначе
1922     Если (bUseUProject)
1924       Объявляет — const FProjectDescriptor* CurrentProject = IProjectManager::Get().GetCurrentProject();
1925       Если (CurrentProject != nullptr)
1928         Записывает в CachedSolutionPath значение FPaths::ConvertRelativePathToFull(FPaths::ProjectDir())
1929         Вызывает FPaths::NormalizeDirectoryName(CachedSolutionPath)
1930         Возвращает CachedSolutionPath
1934     Объявляет — FString PrimaryProjectPath;
1935     Если (!FFileHelper::LoadFileToString(PrimaryProjectPath, *(FPaths::EngineIntermediateDir() / TEXT("ProjectFiles") / TEXT("PrimaryProjectPath.txt"))))
1937       Объявляет — const FProjectDescriptor* CurrentProject = IProjectManager::Get().GetCurrentProject();
1938       Объявляет — const FString ProjectDir = FPaths::ConvertRelativePathToFull(FPaths::ProjectDir());
1940       Если ((CurrentProject == nullptr || CurrentProject->Modules.Num() == 0) || !FUProjectDictionary::GetDefault().IsForeignProject(ProjectDir))
1942         Записывает в PrimaryProjectPath значение FPaths::RootDir() / TEXT("UE5")
1944       Иначе
1946         Объявляет — const FString BaseName = FApp::HasProjectName() ? FApp::GetProjectName() : FPaths::GetBaseFilename(ProjectDir);
1947         Записывает в PrimaryProjectPath значение ProjectDir / BaseName
1950     Записывает в CachedSolutionPath значение ResolveSolutionPath(PrimaryProjectPath)
1951     Вызывает FPaths::NormalizeFilename(CachedSolutionPath)
1956 Возвращает CachedSolutionPath
```

<a id="sym-161642"></a>

## FVisualStudioSourceCodeAccessor::Tick

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessor.cpp, строка 1959 · function

```
void FVisualStudioSourceCodeAccessor::Tick(const float DeltaTime)
```

AST · строки 1959–1975

```
1961 Объявляет — TArray<FileOpenRequest> TmpDeferredRequests;
1963 Объявляет — FScopeLock Lock(&DeferredRequestsCriticalSection);
1966 Записывает в TmpDeferredRequests значение DeferredRequests
1967 Вызывает DeferredRequests.Empty()
1970 Если (TmpDeferredRequests.Num() > 0)
1973   Вызывает OpenVisualStudioFilesInternal(TmpDeferredRequests)
```

<a id="sym-161643"></a>

## FVisualStudioSourceCodeAccessor::GetOpenIconName

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessor.cpp, строка 1977 · function

```
FName FVisualStudioSourceCodeAccessor::GetOpenIconName() const
```

Возвращает результат FName с аргументами "MainFrame.OpenVisualStudio". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1977–1980

```
1979 Возвращает FName("MainFrame.OpenVisualStudio")
```

<a id="sym-161644"></a>

## FVisualStudioSourceCodeAccessor::GetRefreshIconName

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessor.cpp, строка 1982 · function

```
FName FVisualStudioSourceCodeAccessor::GetRefreshIconName() const
```

Возвращает результат FName с аргументами "MainFrame.RefreshVisualStudio". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1982–1985

```
1984 Возвращает FName("MainFrame.RefreshVisualStudio")
```

<a id="sym-161645"></a>

## FVisualStudioSourceCodeAccessor::FVisualStudioSourceCodeAccessor

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessor.h, строка 21 · function

```
FVisualStudioSourceCodeAccessor::FVisualStudioSourceCodeAccessor()
```

AST · строки 21–23

```
22 Пустое тело функции.
```

<a id="sym-161646"></a>

## FVisualStudioSourceCodeAccessor::Startup

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessor.h, строка 26 · prototype

```
void FVisualStudioSourceCodeAccessor::Startup()
```

[Разбор связанной реализации](symbols-0162.md#sym-161593)

Комментарий исходника

```
Initialise internal systems, register delegates etc.
```

<a id="sym-161647"></a>

## FVisualStudioSourceCodeAccessor::Shutdown

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessor.h, строка 29 · prototype

```
void FVisualStudioSourceCodeAccessor::Shutdown()
```

[Разбор связанной реализации](symbols-0162.md#sym-161595)

Комментарий исходника

```
Shut down internal systems, unregister delegates etc.
```

<a id="sym-161648"></a>

## FVisualStudioSourceCodeAccessor::RefreshAvailability

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessor.h, строка 32 · prototype

```
void FVisualStudioSourceCodeAccessor::RefreshAvailability()
```

[Разбор связанной реализации](symbols-0162.md#sym-161594)

Комментарий исходника

```
ISourceCodeAccessor implementation
```

<a id="sym-161649"></a>

## FVisualStudioSourceCodeAccessor::CanAccessSourceCode

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessor.h, строка 33 · prototype

```
bool FVisualStudioSourceCodeAccessor::CanAccessSourceCode() const
```

[Разбор связанной реализации](symbols-0162.md#sym-161637)

<a id="sym-161650"></a>

## FVisualStudioSourceCodeAccessor::GetFName

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessor.h, строка 34 · prototype

```
FName FVisualStudioSourceCodeAccessor::GetFName() const
```

[Разбор связанной реализации](symbols-0162.md#sym-161638)

<a id="sym-161651"></a>

## FVisualStudioSourceCodeAccessor::GetNameText

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessor.h, строка 35 · prototype

```
FText FVisualStudioSourceCodeAccessor::GetNameText() const
```

[Разбор связанной реализации](symbols-0162.md#sym-161639)

<a id="sym-161652"></a>

## FVisualStudioSourceCodeAccessor::GetDescriptionText

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessor.h, строка 36 · prototype

```
FText FVisualStudioSourceCodeAccessor::GetDescriptionText() const
```

[Разбор связанной реализации](symbols-0162.md#sym-161640)

<a id="sym-161653"></a>

## FVisualStudioSourceCodeAccessor::OpenSolution

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessor.h, строка 37 · prototype

```
bool FVisualStudioSourceCodeAccessor::OpenSolution()
```

[Разбор связанной реализации](symbols-0162.md#sym-161614)

<a id="sym-161654"></a>

## FVisualStudioSourceCodeAccessor::OpenSolutionAtPath

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessor.h, строка 38 · prototype

```
bool FVisualStudioSourceCodeAccessor::OpenSolutionAtPath(const FString & InSolutionPath)
```

[Разбор связанной реализации](symbols-0162.md#sym-161615)

<a id="sym-161655"></a>

## FVisualStudioSourceCodeAccessor::DoesSolutionExist

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessor.h, строка 39 · prototype

```
bool FVisualStudioSourceCodeAccessor::DoesSolutionExist() const
```

[Разбор связанной реализации](symbols-0162.md#sym-161616)

<a id="sym-161656"></a>

## FVisualStudioSourceCodeAccessor::OpenFileAtLine

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessor.h, строка 40 · prototype

```
bool FVisualStudioSourceCodeAccessor::OpenFileAtLine(const FString & FullPath,int32 LineNumber,int32 ColumnNumber=0)
```

[Разбор связанной реализации](symbols-0162.md#sym-161629)

<a id="sym-161657"></a>

## FVisualStudioSourceCodeAccessor::OpenSourceFiles

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessor.h, строка 41 · prototype

```
bool FVisualStudioSourceCodeAccessor::OpenSourceFiles(const TArray<FString> & AbsoluteSourcePaths)
```

[Разбор связанной реализации](symbols-0162.md#sym-161627)

<a id="sym-161658"></a>

## FVisualStudioSourceCodeAccessor::AddSourceFiles

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessor.h, строка 42 · prototype

```
bool FVisualStudioSourceCodeAccessor::AddSourceFiles(const TArray<FString> & AbsoluteSourcePaths,const TArray<FString> & AvailableModules)
```

[Разбор связанной реализации](symbols-0162.md#sym-161628)

<a id="sym-161659"></a>

## FVisualStudioSourceCodeAccessor::SaveAllOpenDocuments

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessor.h, строка 43 · prototype

```
bool FVisualStudioSourceCodeAccessor::SaveAllOpenDocuments() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0162.md#sym-161601) · [вариант 2](symbols-0162.md#sym-161604)

<a id="sym-161660"></a>

## FVisualStudioSourceCodeAccessor::Tick

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessor.h, строка 44 · prototype

```
void FVisualStudioSourceCodeAccessor::Tick(const float DeltaTime)
```

[Разбор связанной реализации](symbols-0162.md#sym-161642)

<a id="sym-161661"></a>

## FVisualStudioSourceCodeAccessor::GetOpenIconName

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessor.h, строка 45 · prototype

```
FName FVisualStudioSourceCodeAccessor::GetOpenIconName() const
```

[Разбор связанной реализации](symbols-0162.md#sym-161643)

<a id="sym-161662"></a>

## FVisualStudioSourceCodeAccessor::GetRefreshIconName

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessor.h, строка 46 · prototype

```
FName FVisualStudioSourceCodeAccessor::GetRefreshIconName() const
```

[Разбор связанной реализации](symbols-0162.md#sym-161644)

<a id="sym-161663"></a>

## FVisualStudioSourceCodeAccessor::FileOpenRequest::FileOpenRequest

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessor.h, строка 56 · function

```
FVisualStudioSourceCodeAccessor::FileOpenRequest::FileOpenRequest()
```

AST · строки 56–60

```
57 Инициализирует — : LineNumber(0) , ColumnNumber(0)
59 Пустое тело функции.
```

<a id="sym-161664"></a>

## FVisualStudioSourceCodeAccessor::FileOpenRequest::FileOpenRequest

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessor.h, строка 62 · function

```
FVisualStudioSourceCodeAccessor::FileOpenRequest::FileOpenRequest(const FString & InitFullPath,int32 InitLineNumber,int32 InitColumnNumber)
```

AST · строки 62–67

```
63 Инициализирует — : FullPath(InitFullPath) , LineNumber(InitLineNumber) , ColumnNumber(InitColumnNumber)
66 Пустое тело функции.
```

<a id="sym-161665"></a>

## FVisualStudioSourceCodeAccessor::CanRunVisualStudio

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessor.h, строка 71 · prototype

```
bool FVisualStudioSourceCodeAccessor::CanRunVisualStudio(FString & OutPath,const FString & InSolution) const
```

[Разбор связанной реализации](symbols-0162.md#sym-161625)

Комментарий исходника

```
Checks to see if we can run visual studio, also outputs the executable path if it's needed
```

<a id="sym-161666"></a>

## FVisualStudioSourceCodeAccessor::RunVisualStudioAndOpenSolution

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessor.h, строка 74 · prototype

```
bool FVisualStudioSourceCodeAccessor::RunVisualStudioAndOpenSolution(const FString & InSolution) const
```

[Разбор связанной реализации](symbols-0162.md#sym-161626)

Комментарий исходника

```
Run an instance of visual studio instance if possible.
```

<a id="sym-161667"></a>

## FVisualStudioSourceCodeAccessor::OpenVisualStudioFileAtLineInternal

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessor.h, строка 77 · prototype

```
bool FVisualStudioSourceCodeAccessor::OpenVisualStudioFileAtLineInternal(const FString & FullPath,int32 LineNumber,int32 ColumnNumber=0)
```

[Разбор связанной реализации](symbols-0162.md#sym-161630)

Комментарий исходника

```
Opens a file in the correct running instance of Visual Studio at a line and optionally to a column.
```

<a id="sym-161668"></a>

## FVisualStudioSourceCodeAccessor::OpenVisualStudioFilesInternal

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessor.h, строка 80 · prototype

```
bool FVisualStudioSourceCodeAccessor::OpenVisualStudioFilesInternal(const TArray<FileOpenRequest> & Requests)
```

[Разбор связанной реализации](symbols-0162.md#sym-161617)

Комментарий исходника

```
Opens multiple files in the correct running instance of Visual Studio.
```

<a id="sym-161669"></a>

## FVisualStudioSourceCodeAccessor::VSLaunchStarted

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessor.h, строка 83 · prototype

```
void FVisualStudioSourceCodeAccessor::VSLaunchStarted()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0162.md#sym-161602) · [вариант 2](symbols-0162.md#sym-161605)

Комментарий исходника

```
An instance of VS it attempting to be opened
```

<a id="sym-161670"></a>

## FVisualStudioSourceCodeAccessor::VSLaunchFinished

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessor.h, строка 90 · prototype

```
void FVisualStudioSourceCodeAccessor::VSLaunchFinished(bool bSuccess)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0162.md#sym-161603) · [вариант 2](symbols-0162.md#sym-161606)

Комментарий исходника

```
An instance of VS has finished processing 

@param	bSuccess	Whether VS has finished successfully or not
```

<a id="sym-161671"></a>

## FVisualStudioSourceCodeAccessor::IsVSLaunchInProgress

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessor.h, строка 97 · function

```
bool FVisualStudioSourceCodeAccessor::IsVSLaunchInProgress() const
```

AST · строки 97–97

```
97 Возвращает ( ( VSLaunchTime != 0.0) ? true : false )
```

<a id="sym-161672"></a>

## FVisualStudioSourceCodeAccessor::AddVisualStudioVersion

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessor.h, строка 105 · prototype

```
void FVisualStudioSourceCodeAccessor::AddVisualStudioVersion(const int MajorVersion,const bool bAllowExpress=true)
```

[Разбор связанной реализации](symbols-0162.md#sym-161631)

Комментарий исходника

```
Add a new version of Visual Studio to the supported locations array

@param	MajorVersion	The major version number of Visual Studio (eg, 17 for VS2022)
@param	bAllowExpress	true to also add the express version of Visual Studio to the list of locations
```

<a id="sym-161673"></a>

## FVisualStudioSourceCodeAccessor::AddVisualStudioVersionUsingVisualStudioSetupAPI

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessor.h, строка 112 · prototype

```
void FVisualStudioSourceCodeAccessor::AddVisualStudioVersionUsingVisualStudioSetupAPI(const int MinimumVersionNumber)
```

[Разбор связанной реализации](symbols-0162.md#sym-161632)

Комментарий исходника

```
Add a new version of Visual Studio to the supported locations array using the Visual Studio Setup API

@param	MinimumVersionNumber	The minimum major version number of Visual Studio (eg, 17 for VS2022) to return
```

<a id="sym-161674"></a>

## FVisualStudioSourceCodeAccessor::VisualStudioVersionSortWeight

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessor.h, строка 123 · prototype

```
int32 FVisualStudioSourceCodeAccessor::VisualStudioVersionSortWeight(const VisualStudioLocation & InLocation,const int32 ExactVersion,const bool bPreferPreview) const
```

[Разбор связанной реализации](symbols-0162.md#sym-161633)

Комментарий исходника

```
Get the sort weight of a Visual Studio install when ordering by priority. 

@param	InLocation		The Visual Studio install
@param	ExactVersion	The specific major version number of Visual Studio to prioritize
@param	bPreferPreview	true if preview releases should be prioritized

@return	The sort weight of an install location
```

<a id="sym-161675"></a>

## FVisualStudioSourceCodeAccessor::GetPrioritizedVisualStudioVersions

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessor.h, строка 130 · prototype

```
TArray<VisualStudioLocation> FVisualStudioSourceCodeAccessor::GetPrioritizedVisualStudioVersions(const FString & InSolution) const
```

Комментарий исходника

```
Get the prioritized list of VS install locations based upon the version of the given solution

@return	The sorted array of install locations
```

<a id="sym-161676"></a>

## FVisualStudioSourceCodeAccessor::RunVisualStudioAndOpenSolutionAndFiles

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessor.h, строка 139 · prototype

```
bool FVisualStudioSourceCodeAccessor::RunVisualStudioAndOpenSolutionAndFiles(const FString & ExecutablePath,const FString & SolutionPath,const TArray<FileOpenRequest> * const Requests) const
```

[Разбор связанной реализации](symbols-0162.md#sym-161636)

Комментарий исходника

```
Run a new instance Visual Studio, optionally opening the provided solution and list of files

@param	ExecutablePath	Path to the Visual Studio executable to open
@param	SolutionPath	Path to the solution to open, or an empty string to open no solution
@param	Requests		Array of files to open, or null to open no files
```

<a id="sym-161677"></a>

## FVisualStudioSourceCodeAccessor::RetrieveSolutionForFileOpenRequests

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessor.h, строка 148 · prototype

```
FString FVisualStudioSourceCodeAccessor::RetrieveSolutionForFileOpenRequests(const TArray<FileOpenRequest> & Requests,const TArray<FString> & CurrentlyOpenedSolutions) const
```

[Разбор связанной реализации](symbols-0162.md#sym-161619)

Комментарий исходника

```
Based on the list of file open requests and the list of solutions currently opened, make an educated guess as to which solution might be the most relevant to open them all

@param	Requests					Array of files to open
@param	CurrentlyOpenedSolutions	List of solutions currently opened by running VS instances
@return the absolute file path to the most likely solution or an empty string if no solution was found
```

<a id="sym-161678"></a>

## FVisualStudioSourceCodeAccessor::OpenVisualStudioSolutionViaDTE

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessor.h, строка 152 · prototype

```
bool FVisualStudioSourceCodeAccessor::OpenVisualStudioSolutionViaDTE()
```

[Разбор связанной реализации](symbols-0162.md#sym-161599)

Комментарий исходника

```
DTE specific implementations
```

<a id="sym-161679"></a>

## FVisualStudioSourceCodeAccessor::OpenVisualStudioFilesInternalViaDTE

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessor.h, строка 153 · prototype

```
bool FVisualStudioSourceCodeAccessor::OpenVisualStudioFilesInternalViaDTE(const TArray<FileOpenRequest> & Requests,bool & bWasDeferred)
```

[Разбор связанной реализации](symbols-0162.md#sym-161600)

<a id="sym-161680"></a>

## FVisualStudioSourceCodeAccessor::OpenVisualStudioSolutionViaProcess

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessor.h, строка 156 · prototype

```
bool FVisualStudioSourceCodeAccessor::OpenVisualStudioSolutionViaProcess()
```

[Разбор связанной реализации](symbols-0162.md#sym-161618)

Комментарий исходника

```
Fallback (non-DTE) implementations
```

<a id="sym-161681"></a>

## FVisualStudioSourceCodeAccessor::OpenVisualStudioFilesInternalViaProcess

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessor.h, строка 157 · prototype

```
bool FVisualStudioSourceCodeAccessor::OpenVisualStudioFilesInternalViaProcess(const TArray<FileOpenRequest> & Requests)
```

[Разбор связанной реализации](symbols-0162.md#sym-161624)

<a id="sym-161682"></a>

## FVisualStudioSourceCodeAccessor::GetSolutionPath

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessor.h, строка 186 · prototype

```
FString FVisualStudioSourceCodeAccessor::GetSolutionPath() const
```

[Разбор связанной реализации](symbols-0162.md#sym-161641)

Комментарий исходника

```
Accessor for SolutionPath. Will try to update it when called from the game thread, otherwise will use the cached value
```

<a id="sym-161683"></a>

## FVisualStudioSourceCodeAccessorWrapper::FVisualStudioSourceCodeAccessorWrapper

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessorWrapper.cpp, строка 9 · function

```
FVisualStudioSourceCodeAccessorWrapper::FVisualStudioSourceCodeAccessorWrapper(const FName & InName,const FText & InNameText,const FText & InDescriptionText,const TSharedRef<FVisualStudioSourceCodeAccessor> & InInner)
```

AST · строки 9–15

```
10 Инициализирует — : Name(InName) , NameText(InNameText) , DescriptionText(InDescriptionText) , Inner(InInner)
14 Пустое тело функции.
```

<a id="sym-161684"></a>

## FVisualStudioSourceCodeAccessorWrapper::RefreshAvailability

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessorWrapper.cpp, строка 17 · function

```
void FVisualStudioSourceCodeAccessorWrapper::RefreshAvailability()
```

AST · строки 17–20

```
18 Пустое тело функции.
```

<a id="sym-161685"></a>

## FVisualStudioSourceCodeAccessorWrapper::CanAccessSourceCode

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessorWrapper.cpp, строка 22 · function

```
bool FVisualStudioSourceCodeAccessorWrapper::CanAccessSourceCode() const
```

Возвращает результат Inner->CanAccessSourceCode без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает Inner->CanAccessSourceCode()
```

<a id="sym-161686"></a>

## FVisualStudioSourceCodeAccessorWrapper::GetFName

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessorWrapper.cpp, строка 27 · function

```
FName FVisualStudioSourceCodeAccessorWrapper::GetFName() const
```

AST · строки 27–30

```
29 Возвращает Name
```

<a id="sym-161687"></a>

## FVisualStudioSourceCodeAccessorWrapper::GetNameText

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessorWrapper.cpp, строка 32 · function

```
FText FVisualStudioSourceCodeAccessorWrapper::GetNameText() const
```

AST · строки 32–35

```
34 Возвращает NameText
```

<a id="sym-161688"></a>

## FVisualStudioSourceCodeAccessorWrapper::GetDescriptionText

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessorWrapper.cpp, строка 37 · function

```
FText FVisualStudioSourceCodeAccessorWrapper::GetDescriptionText() const
```

AST · строки 37–40

```
39 Возвращает DescriptionText
```

<a id="sym-161689"></a>

## FVisualStudioSourceCodeAccessorWrapper::OpenSolution

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessorWrapper.cpp, строка 42 · function

```
bool FVisualStudioSourceCodeAccessorWrapper::OpenSolution()
```

Возвращает результат Inner->OpenSolution без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–45

```
44 Возвращает Inner->OpenSolution()
```

<a id="sym-161690"></a>

## FVisualStudioSourceCodeAccessorWrapper::GetOpenIconName

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessorWrapper.cpp, строка 47 · function

```
FName FVisualStudioSourceCodeAccessorWrapper::GetOpenIconName() const
```

Возвращает результат FName с аргументами "MainFrame.OpenVisualStudio". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–50

```
49 Возвращает FName("MainFrame.OpenVisualStudio")
```

<a id="sym-161691"></a>

## FVisualStudioSourceCodeAccessorWrapper::GetRefreshIconName

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessorWrapper.cpp, строка 52 · function

```
FName FVisualStudioSourceCodeAccessorWrapper::GetRefreshIconName() const
```

Возвращает результат FName с аргументами "MainFrame.RefreshVisualStudio". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–55

```
54 Возвращает FName("MainFrame.RefreshVisualStudio")
```

<a id="sym-161692"></a>

## FVisualStudioSourceCodeAccessorWrapper::OpenSolutionAtPath

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessorWrapper.cpp, строка 57 · function

```
bool FVisualStudioSourceCodeAccessorWrapper::OpenSolutionAtPath(const FString & InSolutionPath)
```

Возвращает результат Inner->OpenSolutionAtPath с аргументами InSolutionPath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–60

```
59 Возвращает Inner->OpenSolutionAtPath(InSolutionPath)
```

<a id="sym-161693"></a>

## FVisualStudioSourceCodeAccessorWrapper::DoesSolutionExist

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessorWrapper.cpp, строка 62 · function

```
bool FVisualStudioSourceCodeAccessorWrapper::DoesSolutionExist() const
```

Возвращает результат Inner->DoesSolutionExist без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–65

```
64 Возвращает Inner->DoesSolutionExist()
```

<a id="sym-161694"></a>

## FVisualStudioSourceCodeAccessorWrapper::OpenFileAtLine

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessorWrapper.cpp, строка 67 · function

```
bool FVisualStudioSourceCodeAccessorWrapper::OpenFileAtLine(const FString & FullPath,int32 LineNumber,int32 ColumnNumber)
```

Возвращает результат Inner->OpenFileAtLine с аргументами FullPath, LineNumber, ColumnNumber. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–70

```
69 Возвращает Inner->OpenFileAtLine(FullPath, LineNumber, ColumnNumber)
```

<a id="sym-161695"></a>

## FVisualStudioSourceCodeAccessorWrapper::OpenSourceFiles

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessorWrapper.cpp, строка 72 · function

```
bool FVisualStudioSourceCodeAccessorWrapper::OpenSourceFiles(const TArray<FString> & AbsoluteSourcePaths)
```

Возвращает результат Inner->OpenSourceFiles с аргументами AbsoluteSourcePaths. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–75

```
74 Возвращает Inner->OpenSourceFiles(AbsoluteSourcePaths)
```

<a id="sym-161696"></a>

## FVisualStudioSourceCodeAccessorWrapper::AddSourceFiles

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessorWrapper.cpp, строка 77 · function

```
bool FVisualStudioSourceCodeAccessorWrapper::AddSourceFiles(const TArray<FString> & AbsoluteSourcePaths,const TArray<FString> & AvailableModules)
```

Возвращает результат Inner->AddSourceFiles с аргументами AbsoluteSourcePaths, AvailableModules. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–80

```
79 Возвращает Inner->AddSourceFiles(AbsoluteSourcePaths, AvailableModules)
```

<a id="sym-161697"></a>

## FVisualStudioSourceCodeAccessorWrapper::SaveAllOpenDocuments

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessorWrapper.cpp, строка 82 · function

```
bool FVisualStudioSourceCodeAccessorWrapper::SaveAllOpenDocuments() const
```

Возвращает результат Inner->SaveAllOpenDocuments без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–85

```
84 Возвращает Inner->SaveAllOpenDocuments()
```

<a id="sym-161698"></a>

## FVisualStudioSourceCodeAccessorWrapper::Tick

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessorWrapper.cpp, строка 87 · function

```
void FVisualStudioSourceCodeAccessorWrapper::Tick(const float DeltaTime)
```

Передаёт управление Inner->Tick с аргументами DeltaTime. Сам вызов записан как отдельная инструкция.

AST · строки 87–90

```
89 Вызывает Inner->Tick(DeltaTime)
```

<a id="sym-161699"></a>

## FVisualStudioSourceCodeAccessorWrapper::FVisualStudioSourceCodeAccessorWrapper

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessorWrapper.h, строка 9 · prototype

```
FVisualStudioSourceCodeAccessorWrapper::FVisualStudioSourceCodeAccessorWrapper(const FName & InName,const FText & InNameText,const FText & InDescriptionText,const TSharedRef<FVisualStudioSourceCodeAccessor> & InInner)
```

[Разбор связанной реализации](symbols-0162.md#sym-161683)

<a id="sym-161700"></a>

## FVisualStudioSourceCodeAccessorWrapper::RefreshAvailability

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessorWrapper.h, строка 12 · prototype

```
void FVisualStudioSourceCodeAccessorWrapper::RefreshAvailability()
```

[Разбор связанной реализации](symbols-0162.md#sym-161684)

Комментарий исходника

```
ISourceCodeAccessor implementation
```

<a id="sym-161701"></a>

## FVisualStudioSourceCodeAccessorWrapper::CanAccessSourceCode

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessorWrapper.h, строка 13 · prototype

```
bool FVisualStudioSourceCodeAccessorWrapper::CanAccessSourceCode() const
```

[Разбор связанной реализации](symbols-0162.md#sym-161685)

<a id="sym-161702"></a>

## FVisualStudioSourceCodeAccessorWrapper::GetFName

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessorWrapper.h, строка 14 · prototype

```
FName FVisualStudioSourceCodeAccessorWrapper::GetFName() const
```

[Разбор связанной реализации](symbols-0162.md#sym-161686)

<a id="sym-161703"></a>

## FVisualStudioSourceCodeAccessorWrapper::GetNameText

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessorWrapper.h, строка 15 · prototype

```
FText FVisualStudioSourceCodeAccessorWrapper::GetNameText() const
```

[Разбор связанной реализации](symbols-0162.md#sym-161687)

<a id="sym-161704"></a>

## FVisualStudioSourceCodeAccessorWrapper::GetDescriptionText

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessorWrapper.h, строка 16 · prototype

```
FText FVisualStudioSourceCodeAccessorWrapper::GetDescriptionText() const
```

[Разбор связанной реализации](symbols-0162.md#sym-161688)

<a id="sym-161705"></a>

## FVisualStudioSourceCodeAccessorWrapper::OpenSolution

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessorWrapper.h, строка 17 · prototype

```
bool FVisualStudioSourceCodeAccessorWrapper::OpenSolution()
```

[Разбор связанной реализации](symbols-0162.md#sym-161689)

<a id="sym-161706"></a>

## FVisualStudioSourceCodeAccessorWrapper::OpenSolutionAtPath

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessorWrapper.h, строка 18 · prototype

```
bool FVisualStudioSourceCodeAccessorWrapper::OpenSolutionAtPath(const FString & InSolutionPath)
```

[Разбор связанной реализации](symbols-0162.md#sym-161692)

<a id="sym-161707"></a>

## FVisualStudioSourceCodeAccessorWrapper::DoesSolutionExist

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessorWrapper.h, строка 19 · prototype

```
bool FVisualStudioSourceCodeAccessorWrapper::DoesSolutionExist() const
```

[Разбор связанной реализации](symbols-0162.md#sym-161693)

<a id="sym-161708"></a>

## FVisualStudioSourceCodeAccessorWrapper::OpenFileAtLine

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessorWrapper.h, строка 20 · prototype

```
bool FVisualStudioSourceCodeAccessorWrapper::OpenFileAtLine(const FString & FullPath,int32 LineNumber,int32 ColumnNumber=0)
```

[Разбор связанной реализации](symbols-0162.md#sym-161694)

<a id="sym-161709"></a>

## FVisualStudioSourceCodeAccessorWrapper::OpenSourceFiles

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessorWrapper.h, строка 21 · prototype

```
bool FVisualStudioSourceCodeAccessorWrapper::OpenSourceFiles(const TArray<FString> & AbsoluteSourcePaths)
```

[Разбор связанной реализации](symbols-0162.md#sym-161695)

<a id="sym-161710"></a>

## FVisualStudioSourceCodeAccessorWrapper::AddSourceFiles

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessorWrapper.h, строка 22 · prototype

```
bool FVisualStudioSourceCodeAccessorWrapper::AddSourceFiles(const TArray<FString> & AbsoluteSourcePaths,const TArray<FString> & AvailableModules)
```

[Разбор связанной реализации](symbols-0162.md#sym-161696)

<a id="sym-161711"></a>

## FVisualStudioSourceCodeAccessorWrapper::SaveAllOpenDocuments

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessorWrapper.h, строка 23 · prototype

```
bool FVisualStudioSourceCodeAccessorWrapper::SaveAllOpenDocuments() const
```

[Разбор связанной реализации](symbols-0162.md#sym-161697)

<a id="sym-161712"></a>

## FVisualStudioSourceCodeAccessorWrapper::Tick

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessorWrapper.h, строка 24 · prototype

```
void FVisualStudioSourceCodeAccessorWrapper::Tick(const float DeltaTime)
```

[Разбор связанной реализации](symbols-0162.md#sym-161698)

<a id="sym-161713"></a>

## FVisualStudioSourceCodeAccessorWrapper::GetOpenIconName

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessorWrapper.h, строка 25 · prototype

```
FName FVisualStudioSourceCodeAccessorWrapper::GetOpenIconName() const
```

[Разбор связанной реализации](symbols-0162.md#sym-161690)

<a id="sym-161714"></a>

## FVisualStudioSourceCodeAccessorWrapper::GetRefreshIconName

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/Private/VisualStudioSourceCodeAccessorWrapper.h, строка 26 · prototype

```
FName FVisualStudioSourceCodeAccessorWrapper::GetRefreshIconName() const
```

[Разбор связанной реализации](symbols-0162.md#sym-161691)

<a id="sym-161715"></a>

## IMPLEMENT_MODULE

Plugins/Developer/XCodeSourceCodeAccess/Source/XCodeSourceCodeAccess/Private/XCodeSourceCodeAccessModule.cpp, строка 7 · prototype

```
IMPLEMENT_MODULE(FXCodeSourceCodeAccessModule,XCodeSourceCodeAccess)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-161716"></a>

## FXCodeSourceCodeAccessModule::StartupModule

Plugins/Developer/XCodeSourceCodeAccess/Source/XCodeSourceCodeAccess/Private/XCodeSourceCodeAccessModule.cpp, строка 9 · function

```
void FXCodeSourceCodeAccessModule::StartupModule()
```

AST · строки 9–13

```
12 Вызывает IModularFeatures::Get().RegisterModularFeature(TEXT("SourceCodeAccessor"), &XCodeSourceCodeAccessor )
```

<a id="sym-161717"></a>

## FXCodeSourceCodeAccessModule::ShutdownModule

Plugins/Developer/XCodeSourceCodeAccess/Source/XCodeSourceCodeAccess/Private/XCodeSourceCodeAccessModule.cpp, строка 15 · function

```
void FXCodeSourceCodeAccessModule::ShutdownModule()
```

AST · строки 15–19

```
18 Вызывает IModularFeatures::Get().UnregisterModularFeature(TEXT("SourceCodeAccessor"), &XCodeSourceCodeAccessor)
```

<a id="sym-161718"></a>

## FXCodeSourceCodeAccessModule::StartupModule

Plugins/Developer/XCodeSourceCodeAccess/Source/XCodeSourceCodeAccess/Private/XCodeSourceCodeAccessModule.h, строка 13 · prototype

```
void FXCodeSourceCodeAccessModule::StartupModule()
```

[Разбор связанной реализации](symbols-0162.md#sym-161716)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-161719"></a>

## FXCodeSourceCodeAccessModule::ShutdownModule

Plugins/Developer/XCodeSourceCodeAccess/Source/XCodeSourceCodeAccess/Private/XCodeSourceCodeAccessModule.h, строка 14 · prototype

```
void FXCodeSourceCodeAccessModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0162.md#sym-161717)

<a id="sym-161720"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Developer/XCodeSourceCodeAccess/Source/XCodeSourceCodeAccess/Private/XCodeSourceCodeAccessor.cpp, строка 19 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogXcodeAccessor,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-161721"></a>

## FXCodeSourceCodeAccessor::Startup

Plugins/Developer/XCodeSourceCodeAccess/Source/XCodeSourceCodeAccess/Private/XCodeSourceCodeAccessor.cpp, строка 82 · function

```
void FXCodeSourceCodeAccessor::Startup()
```

Передаёт управление GetSolutionPath без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 82–85

```
84 Вызывает GetSolutionPath()
```

<a id="sym-161722"></a>

## FXCodeSourceCodeAccessor::Shutdown

Plugins/Developer/XCodeSourceCodeAccess/Source/XCodeSourceCodeAccess/Private/XCodeSourceCodeAccessor.cpp, строка 87 · function

```
void FXCodeSourceCodeAccessor::Shutdown()
```

Передаёт управление CachedSolutionPath.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 87–90

```
89 Вызывает CachedSolutionPath.Empty()
```

<a id="sym-161723"></a>

## FXCodeSourceCodeAccessor::GetSolutionPath

Plugins/Developer/XCodeSourceCodeAccess/Source/XCodeSourceCodeAccess/Private/XCodeSourceCodeAccessor.cpp, строка 92 · function

```
FString FXCodeSourceCodeAccessor::GetSolutionPath() const
```

AST · строки 92–120

```
94 Если (IsInGameThread())
96   Если (CachedSolutionPath.Len() <= 0)
98     Записывает в CachedSolutionPath значение FPaths::ProjectDir()
100     Если (!FUProjectDictionary::GetDefault().IsForeignProject(CachedSolutionPath))
102       Записывает в CachedSolutionPath значение FPaths::Combine(FPaths::RootDir(), + TEXT("UE5 (Mac).xcworkspace/contents.xcworkspacedata"))
104     Иначе
106       Объявляет — FString BaseName = FApp::HasProjectName() ? FApp::GetProjectName() : FPaths::GetBaseFilename(CachedSolutionPath);
107       Записывает в CachedSolutionPath значение FPaths::Combine(CachedSolutionPath, BaseName + TEXT(" (Mac).xcworkspace/contents.xcworkspacedata"))
111     Объявляет — const FString FullPath = IFileManager::Get().ConvertToAbsolutePathForExternalAppForRead( *CachedSolutionPath );
112     Если (!FPaths::FileExists( FullPath ))
114       Вызывает CachedSolutionPath.RemoveFromEnd(TEXT(" (Mac).xcworkspace/contents.xcworkspacedata"))
115       Обновляет CachedSolutionPath операцией += с TEXT(".xcworkspace/contents.xcworkspacedata")
119 Возвращает CachedSolutionPath
```

<a id="sym-161724"></a>

## FXCodeSourceCodeAccessor::CanAccessSourceCode

Plugins/Developer/XCodeSourceCodeAccess/Source/XCodeSourceCodeAccess/Private/XCodeSourceCodeAccessor.cpp, строка 122 · function

```
bool FXCodeSourceCodeAccessor::CanAccessSourceCode() const
```

AST · строки 122–125

```
124 Возвращает IFileManager::Get().DirectoryExists(*FPlatformMisc::GetXcodePath())
```

<a id="sym-161725"></a>

## FXCodeSourceCodeAccessor::GetFName

Plugins/Developer/XCodeSourceCodeAccess/Source/XCodeSourceCodeAccess/Private/XCodeSourceCodeAccessor.cpp, строка 127 · function

```
FName FXCodeSourceCodeAccessor::GetFName() const
```

Возвращает результат FName с аргументами "XCodeSourceCodeAccessor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 127–130

```
129 Возвращает FName("XCodeSourceCodeAccessor")
```

<a id="sym-161726"></a>

## FXCodeSourceCodeAccessor::GetNameText

Plugins/Developer/XCodeSourceCodeAccess/Source/XCodeSourceCodeAccess/Private/XCodeSourceCodeAccessor.cpp, строка 132 · function

```
FText FXCodeSourceCodeAccessor::GetNameText() const
```

Возвращает результат LOCTEXT с аргументами "XCodeDisplayName", "Xcode". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 132–135

```
134 Возвращает LOCTEXT("XCodeDisplayName", "Xcode")
```

<a id="sym-161727"></a>

## FXCodeSourceCodeAccessor::GetDescriptionText

Plugins/Developer/XCodeSourceCodeAccess/Source/XCodeSourceCodeAccess/Private/XCodeSourceCodeAccessor.cpp, строка 137 · function

```
FText FXCodeSourceCodeAccessor::GetDescriptionText() const
```

Возвращает результат LOCTEXT с аргументами "XCodeDisplayDesc", "Open source code files in XCode". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 137–140

```
139 Возвращает LOCTEXT("XCodeDisplayDesc", "Open source code files in XCode")
```

<a id="sym-161728"></a>

## FXCodeSourceCodeAccessor::OpenSolution

Plugins/Developer/XCodeSourceCodeAccess/Source/XCodeSourceCodeAccess/Private/XCodeSourceCodeAccessor.cpp, строка 142 · function

```
bool FXCodeSourceCodeAccessor::OpenSolution()
```

AST · строки 142–145

```
144 Возвращает OpenSolutionAtPath(GetSolutionPath())
```

<a id="sym-161729"></a>

## FXCodeSourceCodeAccessor::OpenSolutionAtPath

Plugins/Developer/XCodeSourceCodeAccess/Source/XCodeSourceCodeAccess/Private/XCodeSourceCodeAccessor.cpp, строка 147 · function

```
bool FXCodeSourceCodeAccessor::OpenSolutionAtPath(const FString & InSolutionPath)
```

AST · строки 147–165

```
149 Объявляет — FString SolutionPath = InSolutionPath;
150 Объявляет — FString Extension = FPaths::GetExtension(SolutionPath);
151 Если (!SolutionPath.EndsWith(TEXT("xcworkspacedata")))
153   Записывает в SolutionPath значение SolutionPath + TEXT(".xcworkspace/contents.xcworkspacedata")
156 Объявляет — const FString FullPath = IFileManager::Get().ConvertToAbsolutePathForExternalAppForRead( *SolutionPath );
157 Вызывает UE_LOGF(LogXcodeAccessor, Display, "%ls", *FullPath)
158 Если ( FPaths::FileExists( FullPath ) )
160   Вызывает FPlatformProcess::LaunchFileInDefaultExternalApplication( *FullPath )
161   Возвращает true
164 Возвращает false
```

<a id="sym-161730"></a>

## FXCodeSourceCodeAccessor::DoesSolutionExist

Plugins/Developer/XCodeSourceCodeAccess/Source/XCodeSourceCodeAccess/Private/XCodeSourceCodeAccessor.cpp, строка 167 · function

```
bool FXCodeSourceCodeAccessor::DoesSolutionExist() const
```

AST · строки 167–172

```
169 Объявляет — FString SolutionPath = GetSolutionPath();
170 Объявляет — const FString FullPath = IFileManager::Get().ConvertToAbsolutePathForExternalAppForRead( *SolutionPath );
171 Возвращает FPaths::FileExists( FullPath )
```

<a id="sym-161731"></a>

## FXCodeSourceCodeAccessor::OpenFileAtLine

Plugins/Developer/XCodeSourceCodeAccess/Source/XCodeSourceCodeAccess/Private/XCodeSourceCodeAccessor.cpp, строка 175 · function

```
bool FXCodeSourceCodeAccessor::OpenFileAtLine(const FString & FullPath,int32 LineNumber,int32 ColumnNumber)
```

AST · строки 175–197

```
177 Если (!FPaths::FileExists(FullPath))
179   Вызывает UE_LOGF(LogXcodeAccessor, Warning, "FXCodeSourceCodeAccessor::OpenFileAtLine failed to open non-existent file: %ls", *FullPath)
180   Возвращает false
184 Объявляет — int32 ReturnCode = 0;
185 Объявляет — FString Errors;
186 Объявляет — FString XedCommand = FString::Printf(TEXT("xed -l %d \"%s\""), LineNumber, *FullPath);
187 Вызывает FPlatformProcess::ExecProcess(TEXT("/usr/bin/env"), *XedCommand, &ReturnCode, NULL, &Errors)
189 Если (ReturnCode != 0)
191   Вызывает UE_LOGF(LogXcodeAccessor, Warning, "FXCodeSourceCodeAccessor::OpenFileAtLine failed to open xcode with %ls", *XedCommand)
193   Вызывает FPlatformProcess::LaunchFileInDefaultExternalApplication(*FullPath)
196 Возвращает true
```

<a id="sym-161732"></a>

## FXCodeSourceCodeAccessor::OpenSourceFiles

Plugins/Developer/XCodeSourceCodeAccess/Source/XCodeSourceCodeAccess/Private/XCodeSourceCodeAccessor.cpp, строка 199 · function

```
bool FXCodeSourceCodeAccessor::OpenSourceFiles(const TArray<FString> & AbsoluteSourcePaths)
```

AST · строки 199–207

```
201 Перебор — for ( const FString& SourcePath : AbsoluteSourcePaths )
203   Вызывает FPlatformProcess::LaunchFileInDefaultExternalApplication(*SourcePath)
206 Возвращает true
```

<a id="sym-161733"></a>

## FXCodeSourceCodeAccessor::AddSourceFiles

Plugins/Developer/XCodeSourceCodeAccess/Source/XCodeSourceCodeAccess/Private/XCodeSourceCodeAccessor.cpp, строка 209 · function

```
bool FXCodeSourceCodeAccessor::AddSourceFiles(const TArray<FString> & AbsoluteSourcePaths,const TArray<FString> & AvailableModules)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 209–212

```
211 Возвращает false
```

<a id="sym-161734"></a>

## FXCodeSourceCodeAccessor::SaveAllOpenDocuments

Plugins/Developer/XCodeSourceCodeAccess/Source/XCodeSourceCodeAccess/Private/XCodeSourceCodeAccessor.cpp, строка 214 · function

```
bool FXCodeSourceCodeAccessor::SaveAllOpenDocuments() const
```

AST с фрагментами · строки 214–247

```
216 Объявляет — bool ExecutionSucceeded = false;
218 Объявляет — FString XcodePath = FPlatformMisc::GetXcodePath();
219 Вызывает XcodePath.RemoveFromEnd(TEXT("/Contents/Developer"))
221 Объявляет — NSAppleScript* AppleScript = nil;
223 Объявляет — NSString* AppleScriptString = [NSString stringWithCString:SaveAllXcodeDocuments encoding:NSUTF8StringEncoding]; AppleScriptString = [AppleScriptString stringByReplacingOccurrencesOfString:@"{XCODE_PATH}"
224 Операция — withString:XcodePath.GetNSString()];
225 Операция — AppleScript
227 Объявляет — int PID = [[NSProcessInfo processInfo] processIdentifier]; NSAppleEventDescriptor* ThisApplication = [NSAppleEventDescriptor descriptorWithDescriptorType:typeKernelProcessID bytes:&PID length:sizeof(PID)];
230 Объявляет — NSAppleEventDescriptor* ContainerEvent = [NSAppleEventDescriptor appleEventWithEventClass:'ascr'
230 Операция — eventID:'psbr' targetDescriptor:ThisApplication returnID:kAutoGenerateReturnID transactionID:kAnyTransactionID];
232 Фрагмент с неоднозначным синтаксисом — [ContainerEvent setParamDescriptor:[NSAppleEventDescriptor descriptorWithString:@"SaveAllXcodeDocuments"]
232 Операция — forKeyword:'snam'];
234 Объявляет — NSDictionary* ExecutionError = nil;
235 Фрагмент с неоднозначным синтаксисом — [AppleScript executeAppleEvent:ContainerEvent error:&ExecutionError]
235 Операция — ;
236 Если (ExecutionError == nil)
238   Записывает в ExecutionSucceeded значение true
240 Иначе
242   Вызывает UE_LOGF(LogXcodeAccessor, Error, "%ls", *FString([ExecutionError description]))
245 Фрагмент с неоднозначным синтаксисом — [AppleScript release]
245 Операция — ;
246 Возвращает ExecutionSucceeded
```

<a id="sym-161735"></a>

## FXCodeSourceCodeAccessor::Tick

Plugins/Developer/XCodeSourceCodeAccess/Source/XCodeSourceCodeAccess/Private/XCodeSourceCodeAccessor.cpp, строка 249 · function

```
void FXCodeSourceCodeAccessor::Tick(const float DeltaTime)
```

AST · строки 249–251

```
250 Пустое тело функции.
```

<a id="sym-161736"></a>

## FXCodeSourceCodeAccessor::Startup

Plugins/Developer/XCodeSourceCodeAccess/Source/XCodeSourceCodeAccess/Private/XCodeSourceCodeAccessor.h, строка 12 · prototype

```
void FXCodeSourceCodeAccessor::Startup()
```

[Разбор связанной реализации](symbols-0162.md#sym-161721)

Комментарий исходника

```
Initialise internal systems, register delegates etc.
```

<a id="sym-161737"></a>

## FXCodeSourceCodeAccessor::Shutdown

Plugins/Developer/XCodeSourceCodeAccess/Source/XCodeSourceCodeAccess/Private/XCodeSourceCodeAccessor.h, строка 15 · prototype

```
void FXCodeSourceCodeAccessor::Shutdown()
```

[Разбор связанной реализации](symbols-0162.md#sym-161722)

Комментарий исходника

```
Shut down internal systems, unregister delegates etc.
```

<a id="sym-161738"></a>

## FXCodeSourceCodeAccessor::RefreshAvailability

Plugins/Developer/XCodeSourceCodeAccess/Source/XCodeSourceCodeAccess/Private/XCodeSourceCodeAccessor.h, строка 18 · function

```
void FXCodeSourceCodeAccessor::RefreshAvailability()
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-161739"></a>

## FXCodeSourceCodeAccessor::CanAccessSourceCode

Plugins/Developer/XCodeSourceCodeAccess/Source/XCodeSourceCodeAccess/Private/XCodeSourceCodeAccessor.h, строка 19 · prototype

```
bool FXCodeSourceCodeAccessor::CanAccessSourceCode() const
```

[Разбор связанной реализации](symbols-0162.md#sym-161724)

<a id="sym-161740"></a>

## FXCodeSourceCodeAccessor::GetFName

Plugins/Developer/XCodeSourceCodeAccess/Source/XCodeSourceCodeAccess/Private/XCodeSourceCodeAccessor.h, строка 20 · prototype

```
FName FXCodeSourceCodeAccessor::GetFName() const
```

[Разбор связанной реализации](symbols-0162.md#sym-161725)

<a id="sym-161741"></a>

## FXCodeSourceCodeAccessor::GetNameText

Plugins/Developer/XCodeSourceCodeAccess/Source/XCodeSourceCodeAccess/Private/XCodeSourceCodeAccessor.h, строка 21 · prototype

```
FText FXCodeSourceCodeAccessor::GetNameText() const
```

[Разбор связанной реализации](symbols-0162.md#sym-161726)

<a id="sym-161742"></a>

## FXCodeSourceCodeAccessor::GetDescriptionText

Plugins/Developer/XCodeSourceCodeAccess/Source/XCodeSourceCodeAccess/Private/XCodeSourceCodeAccessor.h, строка 22 · prototype

```
FText FXCodeSourceCodeAccessor::GetDescriptionText() const
```

[Разбор связанной реализации](symbols-0162.md#sym-161727)

<a id="sym-161743"></a>

## FXCodeSourceCodeAccessor::OpenSolution

Plugins/Developer/XCodeSourceCodeAccess/Source/XCodeSourceCodeAccess/Private/XCodeSourceCodeAccessor.h, строка 23 · prototype

```
bool FXCodeSourceCodeAccessor::OpenSolution()
```

[Разбор связанной реализации](symbols-0162.md#sym-161728)

<a id="sym-161744"></a>

## FXCodeSourceCodeAccessor::OpenSolutionAtPath

Plugins/Developer/XCodeSourceCodeAccess/Source/XCodeSourceCodeAccess/Private/XCodeSourceCodeAccessor.h, строка 24 · prototype

```
bool FXCodeSourceCodeAccessor::OpenSolutionAtPath(const FString & InSolutionPath)
```

[Разбор связанной реализации](symbols-0162.md#sym-161729)

<a id="sym-161745"></a>

## FXCodeSourceCodeAccessor::DoesSolutionExist

Plugins/Developer/XCodeSourceCodeAccess/Source/XCodeSourceCodeAccess/Private/XCodeSourceCodeAccessor.h, строка 25 · prototype

```
bool FXCodeSourceCodeAccessor::DoesSolutionExist() const
```

[Разбор связанной реализации](symbols-0162.md#sym-161730)

<a id="sym-161746"></a>

## FXCodeSourceCodeAccessor::OpenFileAtLine

Plugins/Developer/XCodeSourceCodeAccess/Source/XCodeSourceCodeAccess/Private/XCodeSourceCodeAccessor.h, строка 26 · prototype

```
bool FXCodeSourceCodeAccessor::OpenFileAtLine(const FString & FullPath,int32 LineNumber,int32 ColumnNumber=0)
```

[Разбор связанной реализации](symbols-0162.md#sym-161731)

<a id="sym-161747"></a>

## FXCodeSourceCodeAccessor::OpenSourceFiles

Plugins/Developer/XCodeSourceCodeAccess/Source/XCodeSourceCodeAccess/Private/XCodeSourceCodeAccessor.h, строка 27 · prototype

```
bool FXCodeSourceCodeAccessor::OpenSourceFiles(const TArray<FString> & AbsoluteSourcePaths)
```

[Разбор связанной реализации](symbols-0162.md#sym-161732)

<a id="sym-161748"></a>

## FXCodeSourceCodeAccessor::AddSourceFiles

Plugins/Developer/XCodeSourceCodeAccess/Source/XCodeSourceCodeAccess/Private/XCodeSourceCodeAccessor.h, строка 28 · prototype

```
bool FXCodeSourceCodeAccessor::AddSourceFiles(const TArray<FString> & AbsoluteSourcePaths,const TArray<FString> & AvailableModules)
```

[Разбор связанной реализации](symbols-0162.md#sym-161733)

<a id="sym-161749"></a>

## FXCodeSourceCodeAccessor::SaveAllOpenDocuments

Plugins/Developer/XCodeSourceCodeAccess/Source/XCodeSourceCodeAccess/Private/XCodeSourceCodeAccessor.h, строка 29 · prototype

```
bool FXCodeSourceCodeAccessor::SaveAllOpenDocuments() const
```

[Разбор связанной реализации](symbols-0162.md#sym-161734)

<a id="sym-161750"></a>

## FXCodeSourceCodeAccessor::Tick

Plugins/Developer/XCodeSourceCodeAccess/Source/XCodeSourceCodeAccess/Private/XCodeSourceCodeAccessor.h, строка 30 · prototype

```
void FXCodeSourceCodeAccessor::Tick(const float DeltaTime)
```

[Разбор связанной реализации](symbols-0162.md#sym-161735)

<a id="sym-161751"></a>

## FXCodeSourceCodeAccessor::GetSolutionPath

Plugins/Developer/XCodeSourceCodeAccess/Source/XCodeSourceCodeAccess/Private/XCodeSourceCodeAccessor.h, строка 34 · prototype

```
FString FXCodeSourceCodeAccessor::GetSolutionPath() const
```

[Разбор связанной реализации](symbols-0162.md#sym-161723)

<a id="sym-161752"></a>

## FXcodeGPUDebuggerPluginEditorExtension::FXcodeGPUDebuggerPluginEditorExtension

Plugins/Developer/XcodeGPUDebuggerPlugin/Source/XcodeGPUDebuggerPlugin/Private/SXcodeGPUDebuggerPluginEditorExtension.cpp, строка 29 · function

```
FXcodeGPUDebuggerPluginEditorExtension::FXcodeGPUDebuggerPluginEditorExtension(FXcodeGPUDebuggerPluginModule * ThePlugin)
```

AST · строки 29–48

```
30 Инициализирует — : LoadedDelegateHandle() , IsEditorInitialized(false)
34 Если (FModuleManager::Get().IsModuleLoaded("LevelEditor"))
36   Вызывает Initialize(ThePlugin)
38 Иначе
40   Вызывает FModuleManager::Get().OnModulesChanged().AddLambda([this, ThePlugin](FName name, EModuleChangeReason reason) { if ((name == "LevelEditor") && (reason == EModuleChangeReason::ModuleLoaded)) { Initialize(ThePlugin); } })
```

<a id="sym-161753"></a>

## FXcodeGPUDebuggerPluginEditorExtension::FXcodeGPUDebuggerPluginEditorExtension::__anonbeb516740102

Plugins/Developer/XcodeGPUDebuggerPlugin/Source/XcodeGPUDebuggerPlugin/Private/SXcodeGPUDebuggerPluginEditorExtension.cpp, строка 41 · function

```
FXcodeGPUDebuggerPluginEditorExtension::FXcodeGPUDebuggerPluginEditorExtension::__anonbeb516740102(FName name, EModuleChangeReason reason)
```

Лямбда AST · строки 41–46

```
40 Захват лямбды — [this, ThePlugin]
42 Если ((name == "LevelEditor") && (reason == EModuleChangeReason::ModuleLoaded))
44   Вызывает Initialize(ThePlugin)
```

<a id="sym-161754"></a>

## FXcodeGPUDebuggerPluginEditorExtension::~FXcodeGPUDebuggerPluginEditorExtension

Plugins/Developer/XcodeGPUDebuggerPlugin/Source/XcodeGPUDebuggerPlugin/Private/SXcodeGPUDebuggerPluginEditorExtension.cpp, строка 50 · function

```
FXcodeGPUDebuggerPluginEditorExtension::~FXcodeGPUDebuggerPluginEditorExtension()
```

AST · строки 50–55

```
52 Вызывает FXcodeGPUDebuggerPluginStyle::Shutdown()
53 Вызывает FXcodeGPUDebuggerPluginCommands::Unregister()
54 Вызывает UToolMenus::UnregisterOwner(this)
```

<a id="sym-161755"></a>

## FXcodeGPUDebuggerPluginEditorExtension::Initialize

Plugins/Developer/XcodeGPUDebuggerPlugin/Source/XcodeGPUDebuggerPlugin/Private/SXcodeGPUDebuggerPluginEditorExtension.cpp, строка 57 · function

```
void FXcodeGPUDebuggerPluginEditorExtension::Initialize(FXcodeGPUDebuggerPluginModule * ThePlugin)
```

AST · строки 57–82

```
59 Если (GUsingNullRHI)
61   Завершает вызов без значения
65 Вызывает check(!IsRunningCommandlet())
67 Вызывает FXcodeGPUDebuggerPluginStyle::Initialize()
68 Вызывает FXcodeGPUDebuggerPluginCommands::Register()
70 Объявляет — FToolMenuOwnerScoped ScopedOwner(this);
72 Объявляет — UToolMenu* Menu = UToolMenus::Get()->ExtendMenu("LevelEditor.ViewportToolbar");
74 Объявляет — FToolMenuSection& RightSection = Menu->FindOrAddSection("Right");
75 Объявляет — FToolMenuEntry& Entry = RightSection.AddMenuEntry("XCodeCaptureFrame", FXcodeGPUDebuggerPluginCommands::Get().CaptureFrame);
76 Записывает в Entry.ToolBarData.LabelOverride значение FText::GetEmpty()
77 Записывает в Entry.InsertPosition.Position значение EToolMenuInsertType::First
79 Записывает в IsEditorInitialized значение false
80 Объявляет — FSlateRenderer* SlateRenderer = FSlateApplication::Get().GetRenderer();
81 Записывает в LoadedDelegateHandle значение SlateRenderer->OnSlateWindowRendered().AddRaw(this, &FXcodeGPUDebuggerPluginEditorExtension::OnEditorLoaded)
```

<a id="sym-161756"></a>

## FXcodeGPUDebuggerPluginEditorExtension::OnEditorLoaded

Plugins/Developer/XcodeGPUDebuggerPlugin/Source/XcodeGPUDebuggerPlugin/Private/SXcodeGPUDebuggerPluginEditorExtension.cpp, строка 84 · function

```
void FXcodeGPUDebuggerPluginEditorExtension::OnEditorLoaded(SWindow & SlateWindow)
```

AST · строки 84–115

```
87 Если (GEditor == nullptr)
89   Завершает вызов без значения
92 Если (IsInGameThread())
94   Объявляет — FSlateRenderer* SlateRenderer = FSlateApplication::Get().GetRenderer();
95   Вызывает SlateRenderer->OnSlateWindowRendered().Remove(LoadedDelegateHandle)
98 Если (IsEditorInitialized)
100   Завершает вызов без значения
102 Записывает в IsEditorInitialized значение true
104 Если (FPlayWorldCommands::GlobalPlayWorldActions.IsValid())
107   Вызывает FPlayWorldCommands::GlobalPlayWorldActions->MapAction(FXcodeGPUDebuggerPluginCommands::Get().CaptureFrame, FExecuteAction::CreateLambda([]() { FXcodeGPUDebuggerPluginModule& PluginModule = FModuleManager::GetModuleChecked<FXcodeGPUDebuggerPluginModule>("XcodeGPUDebuggerPlugin"); PluginModule.CaptureFrame(nullptr, IRenderCaptureProvider::ECaptureFlags_Launch, FString()); }), FCanExecuteAction())
```

<a id="sym-161757"></a>

## FXcodeGPUDebuggerPluginEditorExtension::OnEditorLoaded::__anonbeb516740202

Plugins/Developer/XcodeGPUDebuggerPlugin/Source/XcodeGPUDebuggerPlugin/Private/SXcodeGPUDebuggerPluginEditorExtension.cpp, строка 109 · function

```
FXcodeGPUDebuggerPluginEditorExtension::OnEditorLoaded::__anonbeb516740202()
```

Лямбда AST · строки 109–112

```
108 Захват лямбды — []
110 Объявляет — FXcodeGPUDebuggerPluginModule& PluginModule = FModuleManager::GetModuleChecked<FXcodeGPUDebuggerPluginModule>("XcodeGPUDebuggerPlugin");
111 Вызывает PluginModule.CaptureFrame(nullptr, IRenderCaptureProvider::ECaptureFlags_Launch, FString())
```

<a id="sym-161758"></a>

## FXcodeGPUDebuggerPluginEditorExtension::FXcodeGPUDebuggerPluginEditorExtension

Plugins/Developer/XcodeGPUDebuggerPlugin/Source/XcodeGPUDebuggerPlugin/Private/SXcodeGPUDebuggerPluginEditorExtension.h, строка 18 · prototype

```
FXcodeGPUDebuggerPluginEditorExtension::FXcodeGPUDebuggerPluginEditorExtension(FXcodeGPUDebuggerPluginModule * ThePlugin)
```

[Разбор связанной реализации](symbols-0162.md#sym-161752)

<a id="sym-161759"></a>

## FXcodeGPUDebuggerPluginEditorExtension::~FXcodeGPUDebuggerPluginEditorExtension

Plugins/Developer/XcodeGPUDebuggerPlugin/Source/XcodeGPUDebuggerPlugin/Private/SXcodeGPUDebuggerPluginEditorExtension.h, строка 19 · prototype

```
FXcodeGPUDebuggerPluginEditorExtension::~FXcodeGPUDebuggerPluginEditorExtension()
```

[Разбор связанной реализации](symbols-0162.md#sym-161754)

<a id="sym-161760"></a>

## FXcodeGPUDebuggerPluginEditorExtension::Initialize

Plugins/Developer/XcodeGPUDebuggerPlugin/Source/XcodeGPUDebuggerPlugin/Private/SXcodeGPUDebuggerPluginEditorExtension.h, строка 22 · prototype

```
void FXcodeGPUDebuggerPluginEditorExtension::Initialize(FXcodeGPUDebuggerPluginModule * ThePlugin)
```

[Разбор связанной реализации](symbols-0162.md#sym-161755)

<a id="sym-161761"></a>

## FXcodeGPUDebuggerPluginEditorExtension::OnEditorLoaded

Plugins/Developer/XcodeGPUDebuggerPlugin/Source/XcodeGPUDebuggerPlugin/Private/SXcodeGPUDebuggerPluginEditorExtension.h, строка 23 · prototype

```
void FXcodeGPUDebuggerPluginEditorExtension::OnEditorLoaded(SWindow & SlateWindow)
```

[Разбор связанной реализации](symbols-0162.md#sym-161756)

<a id="sym-161762"></a>

## FXcodeGPUDebuggerPluginCommands::RegisterCommands

Plugins/Developer/XcodeGPUDebuggerPlugin/Source/XcodeGPUDebuggerPlugin/Private/XcodeGPUDebuggerPluginCommands.cpp, строка 9 · function

```
void FXcodeGPUDebuggerPluginCommands::RegisterCommands()
```

AST · строки 9–12

```
11 Вызывает UI_COMMAND(CaptureFrame, "Capture Frame", "Captures the next frame and launches Xcode (Shift+E)", EUserInterfaceActionType::Button, FInputChord(EKeys::E, EModifierKey::Shift))
```

<a id="sym-161763"></a>

## FXcodeGPUDebuggerPluginCommands::FXcodeGPUDebuggerPluginCommands

Plugins/Developer/XcodeGPUDebuggerPlugin/Source/XcodeGPUDebuggerPlugin/Private/XcodeGPUDebuggerPluginCommands.h, строка 13 · function

```
FXcodeGPUDebuggerPluginCommands::FXcodeGPUDebuggerPluginCommands()
```

AST · строки 13–16

```
14 Инициализирует — : TCommands<FXcodeGPUDebuggerPluginCommands>(TEXT("XcodeGPUDebuggerPlugin"), NSLOCTEXT("Contexts", "XcodeGPUDebuggerPlugin", "XcodeGPUDebugger Plugin"), NAME_None, FXcodeGPUDebuggerPluginStyle::Get()->GetStyleSetName())
15 Пустое тело функции.
```

<a id="sym-161764"></a>

## FXcodeGPUDebuggerPluginCommands::RegisterCommands

Plugins/Developer/XcodeGPUDebuggerPlugin/Source/XcodeGPUDebuggerPlugin/Private/XcodeGPUDebuggerPluginCommands.h, строка 18 · prototype

```
void FXcodeGPUDebuggerPluginCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0162.md#sym-161762)

<a id="sym-161765"></a>

## DEFINE_LOG_CATEGORY

Plugins/Developer/XcodeGPUDebuggerPlugin/Source/XcodeGPUDebuggerPlugin/Private/XcodeGPUDebuggerPluginModule.cpp, строка 30 · prototype

```
DEFINE_LOG_CATEGORY(XcodeGPUDebuggerPlugin)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-161766"></a>

## FXcodeGPUDebuggerAsyncGraphTask::FXcodeGPUDebuggerAsyncGraphTask

Plugins/Developer/XcodeGPUDebuggerPlugin/Source/XcodeGPUDebuggerPlugin/Private/XcodeGPUDebuggerPluginModule.cpp, строка 39 · function

```
FXcodeGPUDebuggerAsyncGraphTask::FXcodeGPUDebuggerAsyncGraphTask(ENamedThreads::Type Thread,TFunction<void ()> && Task)
```

AST · строки 39–39

```
39 Инициализирует — : TargetThread(Thread), TheTask(MoveTemp(Task))
39 Пустое тело функции.
```

<a id="sym-161767"></a>

## FXcodeGPUDebuggerAsyncGraphTask::DoTask

Plugins/Developer/XcodeGPUDebuggerPlugin/Source/XcodeGPUDebuggerPlugin/Private/XcodeGPUDebuggerPluginModule.cpp, строка 40 · function

```
void FXcodeGPUDebuggerAsyncGraphTask::DoTask(ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

Передаёт управление TheTask без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 40–40

```
40 Вызывает TheTask()
```

<a id="sym-161768"></a>

## FXcodeGPUDebuggerAsyncGraphTask::GetDesiredThread

Plugins/Developer/XcodeGPUDebuggerPlugin/Source/XcodeGPUDebuggerPlugin/Private/XcodeGPUDebuggerPluginModule.cpp, строка 41 · function

```
ENamedThreads::Type FXcodeGPUDebuggerAsyncGraphTask::GetDesiredThread()
```

AST · строки 41–41

```
41 Возвращает (TargetThread)
```

<a id="sym-161769"></a>

## FXcodeGPUDebuggerFrameCapturer::MakeXcodeGPUDebuggerCaptureFilePath

Plugins/Developer/XcodeGPUDebuggerPlugin/Source/XcodeGPUDebuggerPlugin/Private/XcodeGPUDebuggerPluginModule.cpp, строка 47 · function

```
FString FXcodeGPUDebuggerFrameCapturer::MakeXcodeGPUDebuggerCaptureFilePath(FString const & InFileName)
```

AST · строки 47–59

```
49 Если (InFileName.IsEmpty())
51   Возвращает InFileName
54 Объявляет — const bool bAbsoluteFileName = !FPaths::IsRelative(InFileName);
55 Объявляет — FString FileName = bAbsoluteFileName ? InFileName : FPaths::ConvertRelativePathToFull(FPaths::ProjectSavedDir() / FString("XcodeGPUTraceCaptures") / InFileName);
56 Записывает в FileName значение FPaths::SetExtension(FileName, "gputrace")
57 Вызывает FPaths::MakePlatformFilename(FileName)
58 Возвращает FileName
```

<a id="sym-161770"></a>

## FXcodeGPUDebuggerFrameCapturer::BeginFrameCapture

Plugins/Developer/XcodeGPUDebuggerPlugin/Source/XcodeGPUDebuggerPlugin/Private/XcodeGPUDebuggerPluginModule.cpp, строка 61 · function

```
void FXcodeGPUDebuggerFrameCapturer::BeginFrameCapture(const FString & CaptureFileName)
```

AST с фрагментами · строки 61–92

```
63 Записывает в UE4_GEmitDrawEvents_BeforeCapture значение GetEmitDrawEvents()
64 Вызывает SetEmitDrawEvents(true)
66 Объявляет — MTL::Device* MetalDevice = GetIMetalDynamicRHI()->RHIGetDevice();
67 Объявляет — MTL::CaptureManager* CaptureManager = MTL::CaptureManager::sharedCaptureManager();
69 Объявляет — MTL::CaptureDescriptor* CaptureDescriptor = MTL::CaptureDescriptor::alloc()->init();
71 Вызывает CaptureDescriptor->setCaptureObject((__bridge id<MTLDevice>)MetalDevice)
73 Ветка препроцессора — #if PLATFORM_IOS || PLATFORM_TVOS
75   Вызывает CaptureDescriptor->setDestination(MTL::CaptureDestinationDeveloperTools)
76   Ветка препроцессора — #else
77     Объявляет — FString SaveURL = FXcodeGPUDebuggerFrameCapturer::MakeXcodeGPUDebuggerCaptureFilePath(CaptureFileName);
78     Объявляет — FTCHARToUTF8 TCUrlStr(*SaveURL);
79     Объявляет — NS::String* NSUrlStr = (NS::String*)SaveURL.GetCFString();
80     Объявляет — NS::URL* Url = NS::URL::alloc()->initFileURLWithPath(NSUrlStr);
82     Вызывает CaptureDescriptor->setDestination(MTL::CaptureDestinationGPUTraceDocument)
83     Вызывает CaptureDescriptor->setOutputURL(Url)
86 Объявляет — NS::Error* Error = nullptr;
87 Если (!CaptureManager->startCapture(CaptureDescriptor,&Error))
89   Объявляет — FString ErrorString((CFStringRef)Error->localizedDescription());
90   Вызывает UE_LOGF(XcodeGPUDebuggerPlugin, Warning, "Failed to start capture (%ls)", *ErrorString)
```

<a id="sym-161771"></a>

## FXcodeGPUDebuggerFrameCapturer::EndFrameCapture

Plugins/Developer/XcodeGPUDebuggerPlugin/Source/XcodeGPUDebuggerPlugin/Private/XcodeGPUDebuggerPluginModule.cpp, строка 94 · function

```
void FXcodeGPUDebuggerFrameCapturer::EndFrameCapture(FRHICommandListImmediate & RHICmdList)
```

AST · строки 94–102

```
96 Вызывает RHICmdList.SubmitAndBlockUntilGPUIdle()
98 Объявляет — MTL::CaptureManager* CaptureManager = MTL::CaptureManager::sharedCaptureManager();
99 Вызывает CaptureManager->stopCapture()
101 Вызывает SetEmitDrawEvents(UE4_GEmitDrawEvents_BeforeCapture)
```

<a id="sym-161772"></a>

## FXcodeGPUDebuggerFrameCapturer::SaveAndLaunch

Plugins/Developer/XcodeGPUDebuggerPlugin/Source/XcodeGPUDebuggerPlugin/Private/XcodeGPUDebuggerPluginModule.cpp, строка 104 · function

```
void FXcodeGPUDebuggerFrameCapturer::SaveAndLaunch(FXcodeGPUDebuggerPluginModule * Plugin,int32 Flags,const FString & InDestPath)
```

AST с фрагментами · строки 104–127

```
106 Ветка препроцессора — #if !(PLATFORM_IOS || PLATFORM_TVOS)
107   Объявляет — FString DestPath = MakeXcodeGPUDebuggerCaptureFilePath(InDestPath);
109   Если (Flags & IRenderCaptureProvider::ECaptureFlags_Launch)
111     Вызывает TGraphTask<FXcodeGPUDebuggerAsyncGraphTask>::CreateTask().ConstructAndDispatchWhenReady(ENamedThreads::GameThread, [DestPath]() { FString XcodePath = FPlatformMisc::GetXcodePath(); XcodePath.RemoveFromEnd(TEXT("/Contents/Developer")); NSURL* GPUTracePath = [NSURL fileURLWithPath:[NSString stringWithFString:DestPath]]; [[NSWorkspace sharedWorkspace] openURLs:[NSArray arrayWithObject: GPUTracePath] withApplicationAtURL:[NSURL URLWithString:XcodePath.GetNSString()] configuration: [NSWorkspaceOpenConfiguration configuration] completionHandler:nil ]; })
```

<a id="sym-161773"></a>

## FXcodeGPUDebuggerFrameCapturer::SaveAndLaunch::__anond9d21fa30102

Plugins/Developer/XcodeGPUDebuggerPlugin/Source/XcodeGPUDebuggerPlugin/Private/XcodeGPUDebuggerPluginModule.cpp, строка 112 · function

```
FXcodeGPUDebuggerFrameCapturer::SaveAndLaunch::__anond9d21fa30102()
```

Лямбда AST с фрагментами · строки 112–124

```
111 Захват лямбды — [DestPath]
113 Объявляет — FString XcodePath = FPlatformMisc::GetXcodePath();
114 Вызывает XcodePath.RemoveFromEnd(TEXT("/Contents/Developer"))
116 Объявляет — NSURL* GPUTracePath = [NSURL fileURLWithPath:[NSString stringWithFString:DestPath]];
118 Операция — [[NSWorkspace sharedWorkspace] openURLs:[NSArray arrayWithObject: GPUTracePath] withApplicationAtURL:[NSURL URLWithString:XcodePath.GetNSString()]
121 Операция — configuration: [NSWorkspaceOpenConfiguration configuration] completionHandler:nil ];
```

<a id="sym-161774"></a>

## FXcodeGPUDebuggerDummyInputDevice::FXcodeGPUDebuggerDummyInputDevice

Plugins/Developer/XcodeGPUDebuggerPlugin/Source/XcodeGPUDebuggerPlugin/Private/XcodeGPUDebuggerPluginModule.cpp, строка 138 · function

```
FXcodeGPUDebuggerDummyInputDevice::FXcodeGPUDebuggerDummyInputDevice(FXcodeGPUDebuggerPluginModule * InPlugin)
```

AST · строки 138–138

```
138 Инициализирует — : ThePlugin(InPlugin)
138 Пустое тело функции.
```

<a id="sym-161775"></a>

## FXcodeGPUDebuggerDummyInputDevice::~FXcodeGPUDebuggerDummyInputDevice

Plugins/Developer/XcodeGPUDebuggerPlugin/Source/XcodeGPUDebuggerPlugin/Private/XcodeGPUDebuggerPluginModule.cpp, строка 139 · function

```
FXcodeGPUDebuggerDummyInputDevice::~FXcodeGPUDebuggerDummyInputDevice()
```

AST · строки 139–139

```
139 Пустое тело функции.
```

<a id="sym-161776"></a>

## FXcodeGPUDebuggerDummyInputDevice::Tick

Plugins/Developer/XcodeGPUDebuggerPlugin/Source/XcodeGPUDebuggerPlugin/Private/XcodeGPUDebuggerPluginModule.cpp, строка 142 · function

```
void FXcodeGPUDebuggerDummyInputDevice::Tick(float DeltaTime)
```

AST · строки 142–146

```
144 Вызывает check(ThePlugin)
145 Вызывает ThePlugin->Tick(DeltaTime)
```

<a id="sym-161777"></a>

## FXcodeGPUDebuggerDummyInputDevice::SendControllerEvents

Plugins/Developer/XcodeGPUDebuggerPlugin/Source/XcodeGPUDebuggerPlugin/Private/XcodeGPUDebuggerPluginModule.cpp, строка 149 · function

```
void FXcodeGPUDebuggerDummyInputDevice::SendControllerEvents()
```

AST · строки 149–149

```
149 Пустое тело функции.
```

<a id="sym-161778"></a>

## FXcodeGPUDebuggerDummyInputDevice::SetMessageHandler

Plugins/Developer/XcodeGPUDebuggerPlugin/Source/XcodeGPUDebuggerPlugin/Private/XcodeGPUDebuggerPluginModule.cpp, строка 150 · function

```
void FXcodeGPUDebuggerDummyInputDevice::SetMessageHandler(const TSharedRef<FGenericApplicationMessageHandler> & InMessageHandler)
```

AST · строки 150–150

```
150 Пустое тело функции.
```

<a id="sym-161779"></a>

## FXcodeGPUDebuggerDummyInputDevice::Exec

Plugins/Developer/XcodeGPUDebuggerPlugin/Source/XcodeGPUDebuggerPlugin/Private/XcodeGPUDebuggerPluginModule.cpp, строка 151 · function

```
bool FXcodeGPUDebuggerDummyInputDevice::Exec(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 151–151

```
151 Возвращает (false)
```

<a id="sym-161780"></a>

## FXcodeGPUDebuggerDummyInputDevice::SetChannelValue

Plugins/Developer/XcodeGPUDebuggerPlugin/Source/XcodeGPUDebuggerPlugin/Private/XcodeGPUDebuggerPluginModule.cpp, строка 152 · function

```
void FXcodeGPUDebuggerDummyInputDevice::SetChannelValue(int32 ControllerId,FForceFeedbackChannelType ChannelType,float Value)
```

AST · строки 152–152

```
152 Пустое тело функции.
```

<a id="sym-161781"></a>

## FXcodeGPUDebuggerDummyInputDevice::SetChannelValues

Plugins/Developer/XcodeGPUDebuggerPlugin/Source/XcodeGPUDebuggerPlugin/Private/XcodeGPUDebuggerPluginModule.cpp, строка 153 · function

```
void FXcodeGPUDebuggerDummyInputDevice::SetChannelValues(int32 ControllerId,const FForceFeedbackValues & values)
```

AST · строки 153–153

```
153 Пустое тело функции.
```

<a id="sym-161782"></a>

## FXcodeGPUDebuggerPluginModule::CreateInputDevice

Plugins/Developer/XcodeGPUDebuggerPlugin/Source/XcodeGPUDebuggerPlugin/Private/XcodeGPUDebuggerPluginModule.cpp, строка 159 · function

```
TSharedPtr<class IInputDevice> FXcodeGPUDebuggerPluginModule::CreateInputDevice(const TSharedRef<FGenericApplicationMessageHandler> & InMessageHandler)
```

AST · строки 159–164

```
161 Вызывает UE_LOGF(XcodeGPUDebuggerPlugin, Log, "Creating dummy input device (for intercepting engine ticks)")
162 Объявляет — FXcodeGPUDebuggerDummyInputDevice* InputDev = new FXcodeGPUDebuggerDummyInputDevice(this);
163 Возвращает MakeShareable((IInputDevice*)InputDev)
```

<a id="sym-161783"></a>

## FXcodeGPUDebuggerPluginModule::StartupModule

Plugins/Developer/XcodeGPUDebuggerPlugin/Source/XcodeGPUDebuggerPlugin/Private/XcodeGPUDebuggerPluginModule.cpp, строка 166 · function

```
void FXcodeGPUDebuggerPluginModule::StartupModule()
```

AST · строки 166–210

```
168 Ветка препроцессора — #if !UE_BUILD_SHIPPING // Disable in shipping builds
169   Ветка препроцессора — #if WITH_EDITOR
170     Записывает в EditorExtensions значение nullptr
174   Вызывает setenv("METAL_CAPTURE_ENABLED", "1", 1)
176   Вызывает InjectDebugExecKeybind()
179   Если (GUsingNullRHI)
181     Вызывает UE_LOGF(XcodeGPUDebuggerPlugin, Display, "Xcode GPU Debugger plugin will not be loaded (headless UE4 instance).")
182     Завершает вызов без значения
185   Вызывает IModularFeatures::Get().RegisterModularFeature(IRenderCaptureProvider::GetModularFeatureName(), (IRenderCaptureProvider*)this)
186   Вызывает IModularFeatures::Get().RegisterModularFeature(IInputDeviceModule::GetModularFeatureName(), (IInputDeviceModule*)this)
188   Записывает в bCaptureInProgress значение false
191   Объявляет — FString XcodeGPUDebuggerCapturePath = FPaths::ProjectSavedDir() / TEXT("XcodeGPUTraceCaptures");
192   Если (!IFileManager::Get().DirectoryExists(*XcodeGPUDebuggerCapturePath))
194     Вызывает IFileManager::Get().MakeDirectory(*XcodeGPUDebuggerCapturePath, true)
198   Объявляет — static FAutoConsoleCommand CCmdXcodeGPUDebuggerCaptureFrame = FAutoConsoleCommand( TEXT("Xcode.CaptureFrame"), TEXT("Captures the rendering commands of the next frame and launches Xcode"), FConsoleCommandDelegate::CreateRaw(this, &FXcodeGPUDebuggerPluginModule::CaptureFrame) );
204   Ветка препроцессора — #if WITH_EDITOR
205     Записывает в EditorExtensions значение new FXcodeGPUDebuggerPluginEditorExtension(this)
208   Вызывает UE_LOGF(XcodeGPUDebuggerPlugin, Log, "Xcode GPU Debugger plugin is ready!")
```

<a id="sym-161784"></a>

## FXcodeGPUDebuggerPluginModule::BeginFrameCapture

Plugins/Developer/XcodeGPUDebuggerPlugin/Source/XcodeGPUDebuggerPlugin/Private/XcodeGPUDebuggerPluginModule.cpp, строка 212 · function

```
void FXcodeGPUDebuggerPluginModule::BeginFrameCapture(const FString & InCaptureFileName)
```

AST · строки 212–222

```
214 Вызывает UE_LOGF(XcodeGPUDebuggerPlugin, Log, "Capturing the frame and running Xcode (to file '%ls.gputrace')", *InCaptureFileName)
216 Вызывает ENQUEUE_RENDER_COMMAND(StartXcodeGPUDebuggerCapture)( [InCaptureFileName](FRHICommandListImmediate& RHICmdList) { FXcodeGPUDebuggerFrameCapturer::BeginFrameCapture(InCaptureFileName); } )
```

<a id="sym-161785"></a>

## FXcodeGPUDebuggerPluginModule::BeginFrameCapture::__anond9d21fa30202

Plugins/Developer/XcodeGPUDebuggerPlugin/Source/XcodeGPUDebuggerPlugin/Private/XcodeGPUDebuggerPluginModule.cpp, строка 218 · function

```
FXcodeGPUDebuggerPluginModule::BeginFrameCapture::__anond9d21fa30202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 218–220

```
217 Захват лямбды — [InCaptureFileName]
219 Вызывает FXcodeGPUDebuggerFrameCapturer::BeginFrameCapture(InCaptureFileName)
```

<a id="sym-161786"></a>

## FXcodeGPUDebuggerPluginModule::InjectDebugExecKeybind

Plugins/Developer/XcodeGPUDebuggerPlugin/Source/XcodeGPUDebuggerPlugin/Private/XcodeGPUDebuggerPluginModule.cpp, строка 224 · function

```
void FXcodeGPUDebuggerPluginModule::InjectDebugExecKeybind()
```

AST · строки 224–227

```
226 Вызывает GConfig->AddUniqueToSection(TEXT("/Script/Engine.PlayerInput"), TEXT("DebugExecBindings"), TEXT("(Key=E,Command=\"Xcode.CaptureFrame\", Shift=true)"), GInputIni)
```

<a id="sym-161787"></a>

## FXcodeGPUDebuggerPluginModule::EndFrameCapture

Plugins/Developer/XcodeGPUDebuggerPlugin/Source/XcodeGPUDebuggerPlugin/Private/XcodeGPUDebuggerPluginModule.cpp, строка 229 · function

```
void FXcodeGPUDebuggerPluginModule::EndFrameCapture(void * HWnd,uint32 Flags,const FString & DestFileName)
```

AST · строки 229–239

```
231 Вызывает ENQUEUE_RENDER_COMMAND(EndXcodeGPUDebuggerCapture)( [Plugin = this, Flags, DestFileName](FRHICommandListImmediate& RHICmdList) { FXcodeGPUDebuggerFrameCapturer::EndFrameCapture(RHICmdList); FXcodeGPUDebuggerFrameCapturer::SaveAndLaunch(Plugin, Flags, DestFileName); })
238 Записывает в bCaptureInProgress значение false
```

<a id="sym-161788"></a>

## FXcodeGPUDebuggerPluginModule::EndFrameCapture::__anond9d21fa30302

Plugins/Developer/XcodeGPUDebuggerPlugin/Source/XcodeGPUDebuggerPlugin/Private/XcodeGPUDebuggerPluginModule.cpp, строка 233 · function

```
FXcodeGPUDebuggerPluginModule::EndFrameCapture::__anond9d21fa30302(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 233–236

```
232 Захват лямбды — [Plugin = this, Flags, DestFileName]
234 Вызывает FXcodeGPUDebuggerFrameCapturer::EndFrameCapture(RHICmdList)
235 Вызывает FXcodeGPUDebuggerFrameCapturer::SaveAndLaunch(Plugin, Flags, DestFileName)
```

<a id="sym-161789"></a>

## FXcodeGPUDebuggerPluginModule::CaptureFrame

Plugins/Developer/XcodeGPUDebuggerPlugin/Source/XcodeGPUDebuggerPlugin/Private/XcodeGPUDebuggerPluginModule.cpp, строка 241 · function

```
void FXcodeGPUDebuggerPluginModule::CaptureFrame(FViewport * InViewport,uint32 InFlags,FString const & InDestFileName)
```

AST · строки 241–252

```
243 Вызывает check(IsInGameThread())
246 Если (bCaptureInProgress)
248   Завершает вызов без значения
251 Вызывает DoFrameCaptureCurrentViewport(InViewport, InFlags, InDestFileName)
```

<a id="sym-161790"></a>

## FXcodeGPUDebuggerPluginModule::CaptureFrame

Plugins/Developer/XcodeGPUDebuggerPlugin/Source/XcodeGPUDebuggerPlugin/Private/XcodeGPUDebuggerPluginModule.cpp, строка 254 · function

```
void FXcodeGPUDebuggerPluginModule::CaptureFrame()
```

AST · строки 254–257

```
256 Вызывает CaptureFrame(nullptr, ECaptureFlags_Launch, FString())
```

<a id="sym-161791"></a>

## FXcodeGPUDebuggerPluginModule::DoFrameCaptureCurrentViewport

Plugins/Developer/XcodeGPUDebuggerPlugin/Source/XcodeGPUDebuggerPlugin/Private/XcodeGPUDebuggerPluginModule.cpp, строка 259 · function

```
void FXcodeGPUDebuggerPluginModule::DoFrameCaptureCurrentViewport(FViewport * InViewport,uint32 InFlags,const FString & InDestFileName)
```

AST · строки 259–299

```
261 Записывает в CaptureFileName значение InDestFileName
264 Если (CaptureFileName.IsEmpty())
266   Записывает в CaptureFileName значение FDateTime::Now().ToString()
269 Вызывает BeginFrameCapture(CaptureFileName)
272 Объявляет — FViewport* Viewport = InViewport;
274 Вызывает check(GEngine)
275 Если (!Viewport && GEngine->GameViewport)
277   Вызывает check(GEngine->GameViewport->Viewport)
278   Если (GEngine->GameViewport->Viewport->HasFocus())
280     Записывает в Viewport значение GEngine->GameViewport->Viewport
284 Ветка препроцессора — #if WITH_EDITOR
285   Если (!Viewport && GEditor)
291     Записывает в Viewport значение GEditor->GetActiveViewport()
295 Вызывает check(Viewport)
296 Вызывает Viewport->Draw(true)
298 Вызывает EndFrameCapture(Viewport->GetWindow(), InFlags, CaptureFileName)
```

<a id="sym-161792"></a>

## FXcodeGPUDebuggerPluginModule::Tick

Plugins/Developer/XcodeGPUDebuggerPlugin/Source/XcodeGPUDebuggerPlugin/Private/XcodeGPUDebuggerPluginModule.cpp, строка 301 · function

```
void FXcodeGPUDebuggerPluginModule::Tick(float DeltaTime)
```

AST · строки 301–307

```
303 Если (bCaptureInProgress)
305   Вызывает EndFrameCapture(nullptr, ECaptureFlags_Launch, FString())
```

<a id="sym-161793"></a>

## FXcodeGPUDebuggerPluginModule::StartXcode

Plugins/Developer/XcodeGPUDebuggerPlugin/Source/XcodeGPUDebuggerPlugin/Private/XcodeGPUDebuggerPluginModule.cpp, строка 309 · function

```
void FXcodeGPUDebuggerPluginModule::StartXcode(FString LaunchPath)
```

AST с фрагментами · строки 309–327

```
311 Если (LaunchPath.IsEmpty())
313   Завершает вызов без значения
316 Объявляет — FString XcodePath = FPlatformMisc::GetXcodePath();
317 Вызывает XcodePath.RemoveFromEnd(TEXT("/Contents/Developer"))
319 Объявляет — NSURL* GPUTracePath = [NSURL fileURLWithPath:[NSString stringWithFString:LaunchPath]];
321 Операция — [[NSWorkspace sharedWorkspace] openURLs:[NSArray arrayWithObject: GPUTracePath] withApplicationAtURL:[NSURL URLWithString:XcodePath.GetNSString()]
324 Операция — configuration: [NSWorkspaceOpenConfiguration configuration] completionHandler:nil ];
```

<a id="sym-161794"></a>

## FXcodeGPUDebuggerPluginModule::ShutdownModule

Plugins/Developer/XcodeGPUDebuggerPlugin/Source/XcodeGPUDebuggerPlugin/Private/XcodeGPUDebuggerPluginModule.cpp, строка 329 · function

```
void FXcodeGPUDebuggerPluginModule::ShutdownModule()
```

AST · строки 329–341

```
331 Если (GUsingNullRHI)
333   Завершает вызов без значения
336 Вызывает IModularFeatures::Get().UnregisterModularFeature(IRenderCaptureProvider::GetModularFeatureName(), (IRenderCaptureProvider*)this)
338 Ветка препроцессора — #if WITH_EDITOR
339   Операция — delete EditorExtensions
```

<a id="sym-161795"></a>

## FXcodeGPUDebuggerPluginModule::BeginCapture

Plugins/Developer/XcodeGPUDebuggerPlugin/Source/XcodeGPUDebuggerPlugin/Private/XcodeGPUDebuggerPluginModule.cpp, строка 343 · function

```
void FXcodeGPUDebuggerPluginModule::BeginCapture(FRHICommandListImmediate * InRHICommandList,uint32 InFlags,FString const & InDestFileName)
```

AST с фрагментами · строки 343–383

```
345 Записывает в CaptureFlags значение InFlags
346 Записывает в CaptureFileName значение InDestFileName
349 Если (CaptureFileName.IsEmpty())
351   Записывает в CaptureFileName значение FDateTime::Now().ToString()
354 Объявляет — MTL::Device* MetalDevice = GetIMetalDynamicRHI()->RHIGetDevice();
356 Вызывает InRHICommandList->SubmitAndBlockUntilGPUIdle()
357 Вызывает InRHICommandList->EnqueueLambda([FileName = CaptureFileName, MetalDevice](FRHICommandListImmediate& RHICommandList) { MTL::CaptureManager* CaptureManager = MTL::CaptureManager::sharedCaptureManager(); MTL::CaptureDescriptor* CaptureDescriptor = MTL::CaptureDescriptor::alloc()->init(); CaptureDescriptor->setCaptureObject((__bridge id<MTLDevice>)MetalDevice); #if PLATFORM_IOS || PLATFORM_TVOS // On iOS/tvOS, assume that Xcode is attached. CaptureDescriptor->setDestination(MTL::CaptureDestinationDeveloperTools); #else FString SaveURL = FXcodeGPUDebuggerFrameCapturer::MakeXcodeGPUDebuggerCaptureFilePath(FileName); NS::String* NSUrlStr = (NS::String*)SaveURL.GetCFString(); NS::URL* Url = NS::URL::fileURLWithPath(NSUrlStr); CaptureDescriptor->setDestination(MTL::CaptureDestinationGPUTraceDocument); CaptureDescriptor->setOutputURL(Url); #endif NS::Error* Error; if (!CaptureManager->startCapture(CaptureDescriptor, &Error)) { FString ErrorString((CFStringRef)Error->localizedDescription()); UE_LOGF(XcodeGPUDebuggerPlugin, Warning, "Failed to start capture (%ls)", *ErrorString); } })
```

<a id="sym-161796"></a>

## FXcodeGPUDebuggerPluginModule::BeginCapture::__anond9d21fa30402

Plugins/Developer/XcodeGPUDebuggerPlugin/Source/XcodeGPUDebuggerPlugin/Private/XcodeGPUDebuggerPluginModule.cpp, строка 358 · function

```
FXcodeGPUDebuggerPluginModule::BeginCapture::__anond9d21fa30402(FRHICommandListImmediate& RHICommandList)
```

Лямбда AST с фрагментами · строки 358–382

```
357 Захват лямбды — [FileName = CaptureFileName, MetalDevice]
359 Объявляет — MTL::CaptureManager* CaptureManager = MTL::CaptureManager::sharedCaptureManager();
361 Объявляет — MTL::CaptureDescriptor* CaptureDescriptor = MTL::CaptureDescriptor::alloc()->init();
362 Вызывает CaptureDescriptor->setCaptureObject((__bridge id<MTLDevice>)MetalDevice)
364 Ветка препроцессора — #if PLATFORM_IOS || PLATFORM_TVOS
366   Вызывает CaptureDescriptor->setDestination(MTL::CaptureDestinationDeveloperTools)
367   Ветка препроцессора — #else
368     Объявляет — FString SaveURL = FXcodeGPUDebuggerFrameCapturer::MakeXcodeGPUDebuggerCaptureFilePath(FileName);
369     Объявляет — NS::String* NSUrlStr = (NS::String*)SaveURL.GetCFString();
370     Объявляет — NS::URL* Url = NS::URL::fileURLWithPath(NSUrlStr);
372     Вызывает CaptureDescriptor->setDestination(MTL::CaptureDestinationGPUTraceDocument)
373     Вызывает CaptureDescriptor->setOutputURL(Url)
376 Объявляет — NS::Error* Error;
377 Если (!CaptureManager->startCapture(CaptureDescriptor, &Error))
379   Объявляет — FString ErrorString((CFStringRef)Error->localizedDescription());
380   Вызывает UE_LOGF(XcodeGPUDebuggerPlugin, Warning, "Failed to start capture (%ls)", *ErrorString)
```

<a id="sym-161797"></a>

## FXcodeGPUDebuggerPluginModule::EndCapture

Plugins/Developer/XcodeGPUDebuggerPlugin/Source/XcodeGPUDebuggerPlugin/Private/XcodeGPUDebuggerPluginModule.cpp, строка 385 · function

```
void FXcodeGPUDebuggerPluginModule::EndCapture(FRHICommandListImmediate * InRHICommandList)
```

AST · строки 385–398

```
387 Вызывает InRHICommandList->SubmitAndBlockUntilGPUIdle()
388 Вызывает InRHICommandList->EnqueueLambda([this](FRHICommandListImmediate& RHICommandList) { MTL::CaptureManager* CaptureManager = MTL::CaptureManager::sharedCaptureManager(); CaptureManager->stopCapture(); FXcodeGPUDebuggerFrameCapturer::SaveAndLaunch(this, CaptureFlags, CaptureFileName); })
396 Записывает в CaptureFlags значение 0
397 Вызывает CaptureFileName.Reset()
```

<a id="sym-161798"></a>

## FXcodeGPUDebuggerPluginModule::EndCapture::__anond9d21fa30502

Plugins/Developer/XcodeGPUDebuggerPlugin/Source/XcodeGPUDebuggerPlugin/Private/XcodeGPUDebuggerPluginModule.cpp, строка 389 · function

```
FXcodeGPUDebuggerPluginModule::EndCapture::__anond9d21fa30502(FRHICommandListImmediate& RHICommandList)
```

Лямбда AST · строки 389–394

```
388 Захват лямбды — [this]
390 Объявляет — MTL::CaptureManager* CaptureManager = MTL::CaptureManager::sharedCaptureManager();
391 Вызывает CaptureManager->stopCapture()
393 Вызывает FXcodeGPUDebuggerFrameCapturer::SaveAndLaunch(this, CaptureFlags, CaptureFileName)
```

<a id="sym-161799"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Developer/XcodeGPUDebuggerPlugin/Source/XcodeGPUDebuggerPlugin/Private/XcodeGPUDebuggerPluginModule.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(XcodeGPUDebuggerPlugin,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-161800"></a>

## FXcodeGPUDebuggerPluginModule::CaptureFrame

Plugins/Developer/XcodeGPUDebuggerPlugin/Source/XcodeGPUDebuggerPlugin/Private/XcodeGPUDebuggerPluginModule.h, строка 18 · prototype

```
void FXcodeGPUDebuggerPluginModule::CaptureFrame(FViewport * InViewport,uint32 InFlags,FString const & InDestFileName)
```

[Разбор связанной реализации](symbols-0162.md#sym-161789)

Комментарий исходника

```
Begin IRenderCaptureProvider interface.
```

<a id="sym-161801"></a>

## FXcodeGPUDebuggerPluginModule::BeginCapture

Plugins/Developer/XcodeGPUDebuggerPlugin/Source/XcodeGPUDebuggerPlugin/Private/XcodeGPUDebuggerPluginModule.h, строка 19 · prototype

```
void FXcodeGPUDebuggerPluginModule::BeginCapture(FRHICommandListImmediate * InRHICommandList,uint32 InFlags,FString const & InDestFileName)
```

[Разбор связанной реализации](symbols-0162.md#sym-161795)

<a id="sym-161802"></a>

## FXcodeGPUDebuggerPluginModule::EndCapture

Plugins/Developer/XcodeGPUDebuggerPlugin/Source/XcodeGPUDebuggerPlugin/Private/XcodeGPUDebuggerPluginModule.h, строка 20 · prototype

```
void FXcodeGPUDebuggerPluginModule::EndCapture(FRHICommandListImmediate * InRHICommandList)
```

[Разбор связанной реализации](symbols-0162.md#sym-161797)

<a id="sym-161803"></a>

## FXcodeGPUDebuggerPluginModule::StartupModule

Plugins/Developer/XcodeGPUDebuggerPlugin/Source/XcodeGPUDebuggerPlugin/Private/XcodeGPUDebuggerPluginModule.h, строка 25 · prototype

```
void FXcodeGPUDebuggerPluginModule::StartupModule()
```

[Разбор связанной реализации](symbols-0162.md#sym-161783)

Комментарий исходника

```
Begin IModuleInterface interface.
```

<a id="sym-161804"></a>

## FXcodeGPUDebuggerPluginModule::ShutdownModule

Plugins/Developer/XcodeGPUDebuggerPlugin/Source/XcodeGPUDebuggerPlugin/Private/XcodeGPUDebuggerPluginModule.h, строка 26 · prototype

```
void FXcodeGPUDebuggerPluginModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0162.md#sym-161794)

<a id="sym-161805"></a>

## FXcodeGPUDebuggerPluginModule::CreateInputDevice

Plugins/Developer/XcodeGPUDebuggerPlugin/Source/XcodeGPUDebuggerPlugin/Private/XcodeGPUDebuggerPluginModule.h, строка 30 · prototype

```
TSharedPtr<class IInputDevice> FXcodeGPUDebuggerPluginModule::CreateInputDevice(const TSharedRef<FGenericApplicationMessageHandler> & InMessageHandler)
```

[Разбор связанной реализации](symbols-0162.md#sym-161782)

Комментарий исходника

```
Begin IInputDeviceModule interface.
```

<a id="sym-161806"></a>

## FXcodeGPUDebuggerPluginModule::Tick

Plugins/Developer/XcodeGPUDebuggerPlugin/Source/XcodeGPUDebuggerPlugin/Private/XcodeGPUDebuggerPluginModule.h, строка 34 · prototype

```
void FXcodeGPUDebuggerPluginModule::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0162.md#sym-161792)

<a id="sym-161807"></a>

## FXcodeGPUDebuggerPluginModule::InjectDebugExecKeybind

Plugins/Developer/XcodeGPUDebuggerPlugin/Source/XcodeGPUDebuggerPlugin/Private/XcodeGPUDebuggerPluginModule.h, строка 37 · prototype

```
void FXcodeGPUDebuggerPluginModule::InjectDebugExecKeybind()
```

[Разбор связанной реализации](symbols-0162.md#sym-161786)

Комментарий исходника

```
Injects a debug key bind into the local player so that the hot key works the same in game
```

<a id="sym-161808"></a>

## FXcodeGPUDebuggerPluginModule::CaptureFrame

Plugins/Developer/XcodeGPUDebuggerPlugin/Source/XcodeGPUDebuggerPlugin/Private/XcodeGPUDebuggerPluginModule.h, строка 40 · prototype

```
void FXcodeGPUDebuggerPluginModule::CaptureFrame()
```

[Разбор связанной реализации](symbols-0162.md#sym-161790)

Комментарий исходника

```
Helper function for CVar command binding.
```

<a id="sym-161809"></a>

## FXcodeGPUDebuggerPluginModule::DoFrameCaptureCurrentViewport

Plugins/Developer/XcodeGPUDebuggerPlugin/Source/XcodeGPUDebuggerPlugin/Private/XcodeGPUDebuggerPluginModule.h, строка 42 · prototype

```
void FXcodeGPUDebuggerPluginModule::DoFrameCaptureCurrentViewport(FViewport * InViewport,uint32 InFlags,FString const & InDestFileName)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 251](symbols-0162.md#sym-161789)

<a id="sym-161810"></a>

## FXcodeGPUDebuggerPluginModule::BeginFrameCapture

Plugins/Developer/XcodeGPUDebuggerPlugin/Source/XcodeGPUDebuggerPlugin/Private/XcodeGPUDebuggerPluginModule.h, строка 44 · prototype

```
void FXcodeGPUDebuggerPluginModule::BeginFrameCapture(const FString & InCaptureFileName)
```

[Разбор связанной реализации](symbols-0162.md#sym-161784)

<a id="sym-161811"></a>

## FXcodeGPUDebuggerPluginModule::EndFrameCapture

Plugins/Developer/XcodeGPUDebuggerPlugin/Source/XcodeGPUDebuggerPlugin/Private/XcodeGPUDebuggerPluginModule.h, строка 45 · prototype

```
void FXcodeGPUDebuggerPluginModule::EndFrameCapture(void * HWnd,uint32 Flags,FString const & DestFileName)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 298](symbols-0162.md#sym-161791) · [строка 305](symbols-0162.md#sym-161792)

<a id="sym-161812"></a>

## FXcodeGPUDebuggerPluginModule::StartXcode

Plugins/Developer/XcodeGPUDebuggerPlugin/Source/XcodeGPUDebuggerPlugin/Private/XcodeGPUDebuggerPluginModule.h, строка 47 · prototype

```
void FXcodeGPUDebuggerPluginModule::StartXcode(FString CapturePath)
```

[Разбор связанной реализации](symbols-0162.md#sym-161793)

<a id="sym-161813"></a>

## FXcodeGPUDebuggerPluginStyle::InContent

Plugins/Developer/XcodeGPUDebuggerPlugin/Source/XcodeGPUDebuggerPlugin/Private/XcodeGPUDebuggerPluginStyle.cpp, строка 11 · function

```
FString FXcodeGPUDebuggerPluginStyle::InContent(const FString & RelativePath,const ANSICHAR * Extension)
```

AST · строки 11–17

```
13 Объявляет — auto myself = IPluginManager::Get().FindPlugin(TEXT("XcodeGPUDebuggerPlugin"));
14 Вызывает check(myself.IsValid())
15 Объявляет — static FString ContentDir = myself->GetBaseDir() / TEXT("Resources");
16 Возвращает (ContentDir / RelativePath) + Extension
```

<a id="sym-161814"></a>

## FXcodeGPUDebuggerPluginStyle::Get

Plugins/Developer/XcodeGPUDebuggerPlugin/Source/XcodeGPUDebuggerPlugin/Private/XcodeGPUDebuggerPluginStyle.cpp, строка 20 · function

```
TSharedPtr<class ISlateStyle> FXcodeGPUDebuggerPluginStyle::Get()
```

AST · строки 20–20

```
20 Возвращает StyleSet
```

<a id="sym-161815"></a>

## FXcodeGPUDebuggerPluginStyle::Initialize

Plugins/Developer/XcodeGPUDebuggerPlugin/Source/XcodeGPUDebuggerPlugin/Private/XcodeGPUDebuggerPluginStyle.cpp, строка 22 · function

```
void FXcodeGPUDebuggerPluginStyle::Initialize()
```

AST · строки 22–50

```
25 Если (StyleSet.IsValid())
27   Завершает вызов без значения
30 Записывает в StyleSet значение MakeShareable(new FSlateStyleSet("XcodeGPUDebuggerPluginStyle"))
32 Объявляет — FString ProjectResourceDir = FPaths::ProjectPluginsDir() / TEXT("XcodeGPUDebuggerPlugin/Resources");
33 Объявляет — FString EngineResourceDir = FPaths::EnginePluginsDir() / TEXT("XcodeGPUDebuggerPlugin/Resources");
35 Если (IFileManager::Get().DirectoryExists(*ProjectResourceDir))
37   Вызывает StyleSet->SetContentRoot(ProjectResourceDir)
38   Вызывает StyleSet->SetCoreContentRoot(ProjectResourceDir)
40 Иначе
42   Вызывает StyleSet->SetContentRoot(EngineResourceDir)
43   Вызывает StyleSet->SetCoreContentRoot(EngineResourceDir)
46 Вызывает StyleSet->Set("XcodeGPUDebuggerPlugin.Icon", new FSlateImageBrush(FXcodeGPUDebuggerPluginStyle::InContent("Icon128", ".png"), FVector2D(128.0f, 128.0f)))
47 Вызывает StyleSet->Set("XcodeGPUDebuggerPlugin.CaptureFrame", new FSlateImageBrush(FXcodeGPUDebuggerPluginStyle::InContent("ViewportIcon16", ".png"), FVector2D(16.0f, 16.0f)))
49 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*StyleSet.Get())
```

<a id="sym-161816"></a>

## FXcodeGPUDebuggerPluginStyle::Shutdown

Plugins/Developer/XcodeGPUDebuggerPlugin/Source/XcodeGPUDebuggerPlugin/Private/XcodeGPUDebuggerPluginStyle.cpp, строка 52 · function

```
void FXcodeGPUDebuggerPluginStyle::Shutdown()
```

AST · строки 52–60

```
54 Если (StyleSet.IsValid())
56   Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*StyleSet.Get())
57   Вызывает ensure(StyleSet.IsUnique())
58   Вызывает StyleSet.Reset()
```

<a id="sym-161817"></a>

## FXcodeGPUDebuggerPluginStyle::Initialize

Plugins/Developer/XcodeGPUDebuggerPlugin/Source/XcodeGPUDebuggerPlugin/Private/XcodeGPUDebuggerPluginStyle.h, строка 12 · prototype

```
void FXcodeGPUDebuggerPluginStyle::Initialize()
```

[Разбор связанной реализации](symbols-0162.md#sym-161815)

<a id="sym-161818"></a>

## FXcodeGPUDebuggerPluginStyle::Shutdown

Plugins/Developer/XcodeGPUDebuggerPlugin/Source/XcodeGPUDebuggerPlugin/Private/XcodeGPUDebuggerPluginStyle.h, строка 13 · prototype

```
void FXcodeGPUDebuggerPluginStyle::Shutdown()
```

[Разбор связанной реализации](symbols-0162.md#sym-161816)

<a id="sym-161819"></a>

## FXcodeGPUDebuggerPluginStyle::Get

Plugins/Developer/XcodeGPUDebuggerPlugin/Source/XcodeGPUDebuggerPlugin/Private/XcodeGPUDebuggerPluginStyle.h, строка 14 · prototype

```
TSharedPtr<class ISlateStyle> FXcodeGPUDebuggerPluginStyle::Get()
```

[Разбор связанной реализации](symbols-0162.md#sym-161814)

<a id="sym-161820"></a>

## FXcodeGPUDebuggerPluginStyle::InContent

Plugins/Developer/XcodeGPUDebuggerPlugin/Source/XcodeGPUDebuggerPlugin/Private/XcodeGPUDebuggerPluginStyle.h, строка 17 · prototype

```
FString FXcodeGPUDebuggerPluginStyle::InContent(const FString & RelativePath,const ANSICHAR * Extension)
```

[Разбор связанной реализации](symbols-0162.md#sym-161813)

<a id="sym-161821"></a>

## IXcodeGPUDebuggerPlugin::Get

Plugins/Developer/XcodeGPUDebuggerPlugin/Source/XcodeGPUDebuggerPlugin/Public/IXcodeGPUDebuggerPlugin.h, строка 11 · function

```
IXcodeGPUDebuggerPlugin & IXcodeGPUDebuggerPlugin::Get()
```

Границы Ctags · строки 11–14

```
13 Возвращает FModuleManager::LoadModuleChecked<IXcodeGPUDebuggerPlugin>("XcodeGPUDebugger")
```

<a id="sym-161822"></a>

## IXcodeGPUDebuggerPlugin::IsAvailable

Plugins/Developer/XcodeGPUDebuggerPlugin/Source/XcodeGPUDebuggerPlugin/Public/IXcodeGPUDebuggerPlugin.h, строка 16 · function

```
bool IXcodeGPUDebuggerPlugin::IsAvailable()
```

AST · строки 16–19

```
18 Возвращает FModuleManager::Get().IsModuleLoaded("XcodeGPUDebugger")
```

<a id="sym-161823"></a>

## FDiscoveryBeaconReceiver::FDiscoveryBeaconReceiver

Plugins/DiscoveryBeaconReceiver/Source/DiscoveryBeaconReceiver/Private/DiscoveryBeaconReceiver.cpp, строка 13 · function

```
FDiscoveryBeaconReceiver::FDiscoveryBeaconReceiver(const FString & InDescription,const TArray<uint8> & InProtocolIdentifier,uint8 InProtocolVersion)
```

AST · строки 13–16

```
14 Инициализирует — : Description(InDescription), ProtocolIdentifier(InProtocolIdentifier), ProtocolVersion(InProtocolVersion), Guid(FGuid::NewGuid())
15 Пустое тело функции.
```

<a id="sym-161824"></a>

## FDiscoveryBeaconReceiver::Startup

Plugins/DiscoveryBeaconReceiver/Source/DiscoveryBeaconReceiver/Private/DiscoveryBeaconReceiver.cpp, строка 18 · function

```
void FDiscoveryBeaconReceiver::Startup()
```

AST · строки 18–87

```
20 Если (bIsRunning)
22   Завершает вызов без значения
25 Объявляет — FIPv4Address DiscoveryAddress;
26 Если (!GetDiscoveryAddress(DiscoveryAddress))
28   Вызывает UE_LOGF(LogDiscoveryBeaconReceiver, Warning, "No discovery address provided for %ls", *Description)
29   Завершает вызов без значения
32 Объявляет — const int32 DiscoveryPort = GetDiscoveryPort();
33 Если (DiscoveryPort < 0)
35   Вызывает UE_LOGF(LogDiscoveryBeaconReceiver, Warning, "No valid discovery port provided for %ls (got %d)", *Description, DiscoveryPort)
36   Завершает вызов без значения
39 Записывает в Socket значение FUdpSocketBuilder(Description) .AsNonBlocking() .AsReusable() .BoundToPort(DiscoveryPort) .WithMulticastLoopback() .WithReceiveBufferSize(256)
46 Если (!Socket)
48   Вызывает UE_LOGF(LogDiscoveryBeaconReceiver, Warning, "%ls failed to create multicast socket", *Description)
49   Завершает вызов без значения
52 Записывает в bIsRunning значение true
57 Объявляет — TSharedRef<FInternetAddr> DiscoveryInternetAddr = FIPv4Endpoint(DiscoveryAddress, 0).ToInternetAddr();
59 Объявляет — TArray<TSharedPtr<FInternetAddr>> LocapIps;
60 Вызывает ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM)->GetLocalAdapterAddresses(LocapIps)
62 Перебор — for (TSharedPtr<FInternetAddr>& LocalIp : LocapIps)
64   Если (!LocalIp.IsValid())
66     Переходит к следующей итерации — continue;
69   Объявляет — const bool bJoinedGroup = Socket->JoinMulticastGroup(*DiscoveryInternetAddr, *LocalIp);
71   Если (bJoinedGroup)
73     Вызывает UE_LOGF(LogDiscoveryBeaconReceiver, Log, "%ls joined multicast group '%ls' on detected local interface '%ls'", *Description, *DiscoveryAddress.ToString(), *LocalIp->ToString(false))
77   Иначе
79     Вызывает UE_LOGF(LogDiscoveryBeaconReceiver, Warning, "%ls failed to join multicast group '%ls' on detected local interface '%ls'", *Description, *DiscoveryAddress.ToString(), *LocalIp->ToString(false))
86 Вызывает Thread.Reset(FRunnableThread::Create(this, *FString::Printf(TEXT("%sResponderThread"), *Description), 0, TPri_Normal, FPlatformAffinity::GetPoolThreadMask()))
```

<a id="sym-161825"></a>

## FDiscoveryBeaconReceiver::Shutdown

Plugins/DiscoveryBeaconReceiver/Source/DiscoveryBeaconReceiver/Private/DiscoveryBeaconReceiver.cpp, строка 89 · function

```
void FDiscoveryBeaconReceiver::Shutdown()
```

AST · строки 89–101

```
91 Если (Thread)
93   Вызывает Thread->Kill()
96 Если (Socket)
98   Вызывает ISocketSubsystem::Get()->DestroySocket(Socket)
99   Записывает в Socket значение nullptr
```

<a id="sym-161826"></a>

## FDiscoveryBeaconReceiver::Init

Plugins/DiscoveryBeaconReceiver/Source/DiscoveryBeaconReceiver/Private/DiscoveryBeaconReceiver.cpp, строка 103 · function

```
bool FDiscoveryBeaconReceiver::Init()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 103–106

```
105 Возвращает true
```

<a id="sym-161827"></a>

## FDiscoveryBeaconReceiver::Run

Plugins/DiscoveryBeaconReceiver/Source/DiscoveryBeaconReceiver/Private/DiscoveryBeaconReceiver.cpp, строка 108 · function

```
uint32 FDiscoveryBeaconReceiver::Run()
```

AST · строки 108–124

```
110 Объявляет — const FTimespan WaitTime = FTimespan::FromSeconds(1.0);
112 Цикл с условием — while (bIsRunning)
114   Если (!Socket)
116     Возвращает 0
119   Вызывает Socket->Wait(ESocketWaitConditions::WaitForRead, WaitTime)
120   Вызывает ReceiveBeaconMessages()
123 Возвращает 0
```

<a id="sym-161828"></a>

## FDiscoveryBeaconReceiver::Stop

Plugins/DiscoveryBeaconReceiver/Source/DiscoveryBeaconReceiver/Private/DiscoveryBeaconReceiver.cpp, строка 126 · function

```
void FDiscoveryBeaconReceiver::Stop()
```

Выполняет присваивание bIsRunning из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 126–129

```
128 Записывает в bIsRunning значение false
```

<a id="sym-161829"></a>

## FDiscoveryBeaconReceiver::ReceiveBeaconMessages

Plugins/DiscoveryBeaconReceiver/Source/DiscoveryBeaconReceiver/Private/DiscoveryBeaconReceiver.cpp, строка 131 · function

```
void FDiscoveryBeaconReceiver::ReceiveBeaconMessages()
```

AST · строки 131–158

```
133 Если (!Socket)
135   Завершает вызов без значения
138 Объявляет — uint32 PendingDataSize;
139 Если (Socket->HasPendingData(PendingDataSize) && PendingDataSize > 0)
141   Объявляет — FArrayReader MessageData = FArrayReader(true);
142   Вызывает MessageData.SetNumUninitialized(PendingDataSize)
144   Объявляет — int32 NumRead;
145   Объявляет — TSharedRef<FInternetAddr> Source = ISocketSubsystem::Get()->CreateInternetAddr();
146   Если (Socket->RecvFrom(MessageData.GetData(), MessageData.Num(), NumRead, *Source) && NumRead > 0)
148     Если (NumRead < MessageData.Num())
153       Вызывает MessageData.SetNum(NumRead, EAllowShrinking::No)
155     Вызывает HandleBeaconMessage(MessageData, Source)
```

<a id="sym-161830"></a>

## FDiscoveryBeaconReceiver::HandleBeaconMessage

Plugins/DiscoveryBeaconReceiver/Source/DiscoveryBeaconReceiver/Private/DiscoveryBeaconReceiver.cpp, строка 160 · function

```
void FDiscoveryBeaconReceiver::HandleBeaconMessage(FArrayReader & MessageData,TSharedRef<FInternetAddr> Source)
```

AST · строки 160–203

```
163 Перебор — for (const uint8 ExpectedByte : ProtocolIdentifier)
165   Объявляет — uint8 AppByte;
166   Операция — MessageData << AppByte
168   Если (AppByte != ExpectedByte)
170     Завершает вызов без значения
175 Объявляет — uint8 BeaconProtocolVersion;
176 Операция — MessageData << BeaconProtocolVersion
178 Объявляет — FArrayWriter Writer(true);
180 Ветка препроцессора — #if !PLATFORM_LITTLE_ENDIAN
182   Вызывает Writer.SetByteSwapping(true)
186 Операция — Writer << (uint8&)ProtocolVersion
187 Операция — Writer << Guid
190 Если (!MakeBeaconResponse(BeaconProtocolVersion, MessageData, Writer))
192   Завершает вызов без значения
196 Если (!MessageData.AtEnd())
198   Завершает вызов без значения
201 Объявляет — int32 Sent;
202 Вызывает Socket->SendTo(Writer.GetData(), Writer.Num(), Sent, *Source)
```

<a id="sym-161831"></a>

## DEFINE_LOG_CATEGORY

Plugins/DiscoveryBeaconReceiver/Source/DiscoveryBeaconReceiver/Private/DiscoveryBeaconReceiverModule.cpp, строка 7 · prototype

```
DEFINE_LOG_CATEGORY(LogDiscoveryBeaconReceiver)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-161832"></a>

## FDiscoveryBeaconReceiver::FDiscoveryBeaconReceiver

Plugins/DiscoveryBeaconReceiver/Source/DiscoveryBeaconReceiver/Public/DiscoveryBeaconReceiver.h, строка 30 · prototype

```
FDiscoveryBeaconReceiver::FDiscoveryBeaconReceiver(const FString & InDescription,const TArray<uint8> & InProtocolIdentifier,uint8 InProtocolVersion)
```

[Разбор связанной реализации](symbols-0162.md#sym-161823)

Комментарий исходника

```
Creates and initializes a new beacon receiver.
@param InDescription A short name for this beacon for debugging purposes.
@param InProtocolIdentifier A series of bytes that uniquely identify messages intended for this beacon receiver.
@param InProtocolVersion The protocol version number with which to reply to beacon messages.
```

<a id="sym-161833"></a>

## FDiscoveryBeaconReceiver::~FDiscoveryBeaconReceiver

Plugins/DiscoveryBeaconReceiver/Source/DiscoveryBeaconReceiver/Public/DiscoveryBeaconReceiver.h, строка 33 · prototype

```
FDiscoveryBeaconReceiver::~FDiscoveryBeaconReceiver()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-161834"></a>

## FDiscoveryBeaconReceiver::Startup

Plugins/DiscoveryBeaconReceiver/Source/DiscoveryBeaconReceiver/Public/DiscoveryBeaconReceiver.h, строка 39 · prototype

```
void FDiscoveryBeaconReceiver::Startup()
```

[Разбор связанной реализации](symbols-0162.md#sym-161824)

Комментарий исходника

```
Open a socket and start a thread listening for beacon messages.
If called multiple times without shutting down, all but the first call will be ignored.
```

<a id="sym-161835"></a>

## FDiscoveryBeaconReceiver::Shutdown

Plugins/DiscoveryBeaconReceiver/Source/DiscoveryBeaconReceiver/Public/DiscoveryBeaconReceiver.h, строка 42 · prototype

```
void FDiscoveryBeaconReceiver::Shutdown()
```

[Разбор связанной реализации](symbols-0162.md#sym-161825)

Комментарий исходника

```
Close the socket and kill the listening thread.
```

<a id="sym-161836"></a>

## FDiscoveryBeaconReceiver::GetDiscoveryAddress

Plugins/DiscoveryBeaconReceiver/Source/DiscoveryBeaconReceiver/Public/DiscoveryBeaconReceiver.h, строка 50 · prototype

```
bool FDiscoveryBeaconReceiver::GetDiscoveryAddress(FIPv4Address & OutAddress) const
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-161837"></a>

## FDiscoveryBeaconReceiver::GetDiscoveryPort

Plugins/DiscoveryBeaconReceiver/Source/DiscoveryBeaconReceiver/Public/DiscoveryBeaconReceiver.h, строка 56 · prototype

```
int32 FDiscoveryBeaconReceiver::GetDiscoveryPort() const
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-161838"></a>

## FDiscoveryBeaconReceiver::MakeBeaconResponse

Plugins/DiscoveryBeaconReceiver/Source/DiscoveryBeaconReceiver/Public/DiscoveryBeaconReceiver.h, строка 65 · prototype

```
bool FDiscoveryBeaconReceiver::MakeBeaconResponse(uint8 BeaconProtocolVersion,FArrayReader & InMessageData,FArrayWriter & OutResponseData) const
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-161839"></a>

## FDiscoveryBeaconReceiver::Init

Plugins/DiscoveryBeaconReceiver/Source/DiscoveryBeaconReceiver/Public/DiscoveryBeaconReceiver.h, строка 69 · prototype

```
bool FDiscoveryBeaconReceiver::Init()
```

[Разбор связанной реализации](symbols-0162.md#sym-161826)

Комментарий исходника

```
~ Begin FRunnable implementation
```

<a id="sym-161840"></a>

## FDiscoveryBeaconReceiver::Run

Plugins/DiscoveryBeaconReceiver/Source/DiscoveryBeaconReceiver/Public/DiscoveryBeaconReceiver.h, строка 70 · prototype

```
uint32 FDiscoveryBeaconReceiver::Run()
```

[Разбор связанной реализации](symbols-0162.md#sym-161827)

<a id="sym-161841"></a>

## FDiscoveryBeaconReceiver::Stop

Plugins/DiscoveryBeaconReceiver/Source/DiscoveryBeaconReceiver/Public/DiscoveryBeaconReceiver.h, строка 71 · prototype

```
void FDiscoveryBeaconReceiver::Stop()
```

[Разбор связанной реализации](symbols-0162.md#sym-161828)

<a id="sym-161842"></a>

## FDiscoveryBeaconReceiver::ReceiveBeaconMessages

Plugins/DiscoveryBeaconReceiver/Source/DiscoveryBeaconReceiver/Public/DiscoveryBeaconReceiver.h, строка 75 · prototype

```
void FDiscoveryBeaconReceiver::ReceiveBeaconMessages()
```

[Разбор связанной реализации](symbols-0162.md#sym-161829)

Комментарий исходника

```
Called regularly to receive beacon messages.
```

<a id="sym-161843"></a>

## FDiscoveryBeaconReceiver::HandleBeaconMessage

Plugins/DiscoveryBeaconReceiver/Source/DiscoveryBeaconReceiver/Public/DiscoveryBeaconReceiver.h, строка 78 · prototype

```
void FDiscoveryBeaconReceiver::HandleBeaconMessage(FArrayReader & MessageData,TSharedRef<FInternetAddr> Source)
```

[Разбор связанной реализации](symbols-0162.md#sym-161830)

Комментарий исходника

```
Handle a message received on the beacon endpoint.
```

<a id="sym-161844"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/DiscoveryBeaconReceiver/Source/DiscoveryBeaconReceiver/Public/DiscoveryBeaconReceiverModule.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogDiscoveryBeaconReceiver,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-161845"></a>

## FAssetManagerEditorCommands::FAssetManagerEditorCommands

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorCommands.cpp, строка 11 · function

```
FAssetManagerEditorCommands::FAssetManagerEditorCommands()
```

AST · строки 11–17

```
11 Инициализирует — : TCommands<FAssetManagerEditorCommands>( "AssetManagerEditorCommands", NSLOCTEXT("Contexts", "AssetManagerEditorCommands", "Asset Management"), NAME_None, FAppStyle::GetAppStyleSetName())
16 Пустое тело функции.
```

<a id="sym-161846"></a>

## FAssetManagerEditorCommands::RegisterCommands

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorCommands.cpp, строка 19 · function

```
void FAssetManagerEditorCommands::RegisterCommands()
```

AST · строки 19–92

```
21 Вызывает UI_COMMAND(CopyAssetReferences, "Copy References", "Copy the selected assets' references to the clipboard", EUserInterfaceActionType::Button, FInputChord())
22 Вызывает UI_COMMAND(CopyAssetPaths, "Copy Paths", "Copy the selected assets' file paths to the clipboard", EUserInterfaceActionType::Button, FInputChord())
23 Вызывает UI_COMMAND(ViewReferences, "Reference Viewer...", "Launches the reference viewer showing the selected assets' references", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Shift | EModifierKey::Alt, EKeys::R))
24 Вызывает UI_COMMAND(ViewSizeMap, "Size Map...", "Displays an interactive map showing the approximate size of this asset and everything it references", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Shift | EModifierKey::Alt, EKeys::M))
25 Вызывает UI_COMMAND(ViewShaderCookStatistics, "Shader Cook Statistics...", "Show Shader CookStatistics", EUserInterfaceActionType::Button, FInputChord())
27 Вызывает UI_COMMAND(ViewAssetAudit, "Audit Assets...", "Opens the Asset Audit UI and displays information about the selected assets", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Shift | EModifierKey::Alt, EKeys::A))
29 Вызывает UI_COMMAND(OpenSelectedInAssetEditor, "Edit...", "Opens the selected asset in the relevant editor.", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control, EKeys::E))
30 Вызывает UI_COMMAND(ZoomToFit, "Zoom to Fit", "Zoom in and center the view on the selected item", EUserInterfaceActionType::Button, FInputChord(EKeys::F))
31 Вызывает UI_COMMAND(ResolveReferencingProperties, "Resolve Referencing Properties", "Resolve and display the property (or properties) referencing this asset", EUserInterfaceActionType::Button, FInputChord())
33 Вызывает UI_COMMAND(IncreaseReferencerSearchDepth, "Increase Referencer Search Depth", "Increase the Referencer Search Depth", EUserInterfaceActionType::Button, FInputChord(EKeys::R))
34 Вызывает UI_COMMAND(DecreaseReferencerSearchDepth, "Decrease Referencer Search Depth", "Decrease the Referencer Search Depth", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Shift, EKeys::R))
35 Вызывает UI_COMMAND(SetReferencerSearchDepth, "Set Referencer Search Depth", "Set the Referencer Search Depth", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control, EKeys::R))
37 Вызывает UI_COMMAND(IncreaseDependencySearchDepth, "Increase Dependency Search Depth", "Increase the Dependency Search Depth", EUserInterfaceActionType::Button, FInputChord(EKeys::D))
38 Вызывает UI_COMMAND(DecreaseDependencySearchDepth, "Decrease Dependency Search Depth", "Decrease the Dependency Search Depth", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Shift, EKeys::D))
39 Вызывает UI_COMMAND(SetDependencySearchDepth, "Set Dependency Search Depth", "Set the Dependency Search Depth", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control, EKeys::D))
41 Вызывает UI_COMMAND(IncreaseBreadth, "Increase Search Breadth", "Increase the Breadth Limit", EUserInterfaceActionType::Button, FInputChord( EKeys::L))
42 Вызывает UI_COMMAND(DecreaseBreadth, "Decrease Search Breadth", "Decrease the Breadth Limit", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Shift, EKeys::L))
43 Вызывает UI_COMMAND(SetBreadth, "Set the Breadth", "Set the Breadth Limit", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control, EKeys::L))
45 Вызывает UI_COMMAND(ShowSoftReferences, "Show Soft References", "Toggles visibility of Soft References", EUserInterfaceActionType::ToggleButton, FInputChord(EKeys::S))
46 Вызывает UI_COMMAND(ShowHardReferences, "Show Hard References", "Toggles visibility of Hard References", EUserInterfaceActionType::ToggleButton, FInputChord(EKeys::H))
47 Вызывает UI_COMMAND(EditorOnlyReferenceFilterTypeGame, "Show Game References", "Only UsedInGame references are displayed. UsedInGame references cause the dependencies to be cooked and" " cause management assignments from the referencer to be propagated to the dependencies.", EUserInterfaceActionType::RadioButton, FInputChord(EKeys::G))
51 Вызывает UI_COMMAND(EditorOnlyReferenceFilterTypePropagation, "Show Propagation References", "UsedInGame and Build references are displayed. Build references are displayed even if they are EditorOnly." " All of these references cause management assignments from the referencer to be propagated to the" " dependencies, but the EditorOnly Build dependencies do not cause the dependencies to be cooked.", EUserInterfaceActionType::RadioButton, FInputChord(EKeys::B))
56 Вызывает UI_COMMAND(EditorOnlyReferenceFilterTypeEditorOnly, "Show EditorOnly References", "UsedInGame, Build, and EditorOnly references are displayed. EditorOnly references do not cause the" " dependencies to be cooked and do not propagate management assignments. Use this mode to see how assets" " interact in the editor.", EUserInterfaceActionType::RadioButton, FInputChord(EKeys::E))
61 Вызывает UI_COMMAND(ShowManagementReferences, "Show Management References","Toggles visibility of Management References (i.e. PrimaryAssetIDs)", EUserInterfaceActionType::ToggleButton, FInputChord(EKeys::M))
62 Вызывает UI_COMMAND(ShowNameReferences, "Show Name References","Toggles visibility of Name References (i.e. Gameplay Tags and Data Table Row Handles)", EUserInterfaceActionType::ToggleButton, FInputChord(EKeys::N))
63 Вызывает UI_COMMAND(ShowCodePackages, "Show C++ Packages","Toggles visibility of C++ Packages", EUserInterfaceActionType::ToggleButton, FInputChord(EKeys::C))
65 Вызывает UI_COMMAND(ShowDuplicates, "Show Duplicate References", "Toggles visibility of Duplicate References", EUserInterfaceActionType::ToggleButton, FInputChord(EKeys::U))
66 Вызывает UI_COMMAND(CompactMode, "Compact Mode", "Toggles Compact View", EUserInterfaceActionType::ToggleButton, FInputChord(EKeys::V))
67 Вызывает UI_COMMAND(ShowExternalReferencers, "Show External Referencers", "Toggles Show External Referencers", EUserInterfaceActionType::ToggleButton, FInputChord(EKeys::X))
68 Вызывает UI_COMMAND(FilterSearch, "Filter Search Results", "Toggles filtering of search results", EUserInterfaceActionType::ToggleButton, FInputChord())
70 Вызывает UI_COMMAND(ShowCommentPath, "Show Asset Path", "Toggles visibility of the Asset Path shown as a comment", EUserInterfaceActionType::ToggleButton, FInputChord(EKeys::P))
71 Вызывает UI_COMMAND(Filters, "Toggle the AssetType Filters", "Toggles the AssetType Filters", EUserInterfaceActionType::ToggleButton, FInputChord(EKeys::A))
72 Вызывает UI_COMMAND(AutoFilters, "Auto Populate Filters", "Toggles autopopulating of AssetType Filters", EUserInterfaceActionType::ToggleButton, FInputChord())
73 Вызывает UI_COMMAND(FindPath, "Enable Find Path Tool", "Toggle the Find Path Tool", EUserInterfaceActionType::ToggleButton, FInputChord())
75 Вызывает UI_COMMAND(CopyPaths, "Copy the Asset Path", "Copies the Asset Path to the Clipboard", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control, EKeys::C))
77 Вызывает UI_COMMAND(ReCenterGraph, "Re-Center Graph", "Re-centers the graph on this node, showing all referencers and references for this asset instead", EUserInterfaceActionType::Button, FInputChord())
78 Вызывает UI_COMMAND(CopyReferencedObjects, "Copy Referenced Objects List", "Copies the list of objects that the selected asset references to the clipboard.", EUserInterfaceActionType::Button, FInputChord())
79 Вызывает UI_COMMAND(CopyReferencingObjects, "Copy Referencing Objects List", "Copies the list of objects that reference the selected asset to the clipboard.", EUserInterfaceActionType::Button, FInputChord())
80 Вызывает UI_COMMAND(ShowReferencedObjects, "Show Referenced Objects List", "Shows a list of objects that the selected asset references.", EUserInterfaceActionType::Button, FInputChord())
81 Вызывает UI_COMMAND(ShowReferencingObjects, "Show Referencing Objects List", "Shows a list of objects that reference the selected asset.", EUserInterfaceActionType::Button, FInputChord())
82 Вызывает UI_COMMAND(ShowReferenceTree, "Show Reference Tree", "Shows a reference tree for the selected asset.", EUserInterfaceActionType::Button, FInputChord())
83 Вызывает UI_COMMAND(AuditReferencedObjects, "Audit References", "Opens the Asset Audit UI and displays information about all assets referenced by selected asset", EUserInterfaceActionType::Button, FInputChord())
84 Вызывает UI_COMMAND(Find, "Find", "Find objects in the reference viewer.", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control, EKeys::F))
86 Вызывает UI_COMMAND(MakeLocalCollectionWithReferencers, "Local", "Local. This collection is only visible to you and is not in revision control.", EUserInterfaceActionType::Button, FInputChord())
87 Вызывает UI_COMMAND(MakePrivateCollectionWithReferencers, "Private", "Private. This collection is only visible to you.", EUserInterfaceActionType::Button, FInputChord())
88 Вызывает UI_COMMAND(MakeSharedCollectionWithReferencers, "Shared", "Shared. This collection is visible to everyone.", EUserInterfaceActionType::Button, FInputChord())
89 Вызывает UI_COMMAND(MakeLocalCollectionWithDependencies, "Local", "Local. This collection is only visible to you and is not in revision control.", EUserInterfaceActionType::Button, FInputChord())
90 Вызывает UI_COMMAND(MakePrivateCollectionWithDependencies, "Private", "Private. This collection is only visible to you.", EUserInterfaceActionType::Button, FInputChord())
91 Вызывает UI_COMMAND(MakeSharedCollectionWithDependencies, "Shared", "Shared. This collection is visible to everyone.", EUserInterfaceActionType::Button, FInputChord())
```

<a id="sym-161847"></a>

## FAssetManagerEditorCommands::FAssetManagerEditorCommands

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorCommands.h, строка 11 · prototype

```
FAssetManagerEditorCommands::FAssetManagerEditorCommands()
```

[Разбор связанной реализации](symbols-0162.md#sym-161845)

<a id="sym-161848"></a>

## FAssetManagerEditorCommands::RegisterCommands

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorCommands.h, строка 14 · prototype

```
void FAssetManagerEditorCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0162.md#sym-161846)

Комментарий исходника

```
TCommands<> interface
```

<a id="sym-161849"></a>

## DEFINE_LOG_CATEGORY

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 76 · prototype

```
DEFINE_LOG_CATEGORY(LogAssetManagerEditor)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-161850"></a>

## FAssetManagerGraphPanelNodeFactory::CreateNode

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 92 · function

```
TSharedPtr<SGraphNode> FAssetManagerGraphPanelNodeFactory::CreateNode(UEdGraphNode * Node) const
```

AST · строки 92–104

```
94 Если (UEdGraphNode_Reference* DependencyNode = Cast<UEdGraphNode_Reference>(Node))
96   Возвращает SNew(SReferenceNode, DependencyNode)
98 Иначе
98   Если (UEdGraphNode_ReferencedProperties* PropertiesNode = Cast<UEdGraphNode_ReferencedProperties>(Node))
100     Возвращает SNew(SReferencedPropertiesNode, PropertiesNode)
103 Возвращает nullptr
```

<a id="sym-161851"></a>

## FAssetManagerGraphPanelPinFactory::CreatePin

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 109 · function

```
TSharedPtr<SGraphPin> FAssetManagerGraphPanelPinFactory::CreatePin(UEdGraphPin * InPin) const
```

AST · строки 109–121

```
111 Если (InPin->PinType.PinCategory == UEdGraphSchema_K2::PC_Struct && InPin->PinType.PinSubCategoryObject == TBaseStructure<FPrimaryAssetId>::Get())
113   Возвращает SNew(SPrimaryAssetIdGraphPin, InPin)
115 Если (InPin->PinType.PinCategory == UEdGraphSchema_K2::PC_Struct && InPin->PinType.PinSubCategoryObject == TBaseStructure<FPrimaryAssetType>::Get())
117   Возвращает SNew(SPrimaryAssetTypeGraphPin, InPin)
120 Возвращает nullptr
```

<a id="sym-161852"></a>

## IAssetManagerEditorModule::MakePrimaryAssetTypeSelector

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 140 · function

```
TSharedRef<SWidget> IAssetManagerEditorModule::MakePrimaryAssetTypeSelector(FOnGetPrimaryAssetDisplayText OnGetDisplayText,FOnSetPrimaryAssetType OnSetType,bool bAllowClear,bool bAllowAll)
```

AST · строки 140–153

```
142 Объявляет — FOnGetPropertyComboBoxStrings GetStrings = FOnGetPropertyComboBoxStrings::CreateStatic(&IAssetManagerEditorModule::GeneratePrimaryAssetTypeComboBoxStrings, bAllowClear, bAllowAll);
143 Объявляет — FOnGetPropertyComboBoxValue GetValue = FOnGetPropertyComboBoxValue::CreateLambda([OnGetDisplayText] { return OnGetDisplayText.Execute().ToString(); });
147 Объявляет — FOnPropertyComboBoxValueSelected SetValue = FOnPropertyComboBoxValueSelected::CreateLambda([OnSetType](const FString& StringValue) { OnSetType.Execute(FPrimaryAssetType(*StringValue)); });
152 Возвращает PropertyCustomizationHelpers::MakePropertyComboBox(nullptr, GetStrings, GetValue, SetValue)
```

<a id="sym-161853"></a>

## IAssetManagerEditorModule::MakePrimaryAssetTypeSelector::__anon96142c910102

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 144 · function

```
IAssetManagerEditorModule::MakePrimaryAssetTypeSelector::__anon96142c910102
```

Лямбда AST · строки 144–146

```
143 Захват лямбды — [OnGetDisplayText]
145 Возвращает OnGetDisplayText.Execute().ToString()
```

<a id="sym-161854"></a>

## IAssetManagerEditorModule::MakePrimaryAssetTypeSelector::__anon96142c910202

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 148 · function

```
IAssetManagerEditorModule::MakePrimaryAssetTypeSelector::__anon96142c910202(const FString& StringValue)
```

Лямбда AST · строки 148–150

```
147 Захват лямбды — [OnSetType]
149 Вызывает OnSetType.Execute(FPrimaryAssetType(*StringValue))
```

<a id="sym-161855"></a>

## IAssetManagerEditorModule::MakePrimaryAssetIdSelector

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 155 · function

```
TSharedRef<SWidget> IAssetManagerEditorModule::MakePrimaryAssetIdSelector(FPrimaryAssetIdSelectorArgs Args)
```

AST · строки 155–206

```
157 Объявляет — FOnGetContent OnCreateMenuContent = FOnGetContent::CreateLambda([ OnSetId = Args.OnSetId, bAllowClear = Args.bAllowClear, AllowedTypes = Args.AllowedTypes, AllowedClasses = Args.AllowedClasses, DisallowedClasses = Args.DisallowedClasses]() { FOnShouldFilterAsset AssetFilter = FOnShouldFilterAsset::CreateStatic(&IAssetManagerEditorModule::OnShouldFilterPrimaryAsset, AllowedTypes); FOnSetObject OnSetObject = FOnSetObject::CreateLambda([OnSetId](const FAssetData& AssetData) { FSlateApplication::Get().DismissAllMenus(); UAssetManager& Manager = UAssetManager::Get(); FPrimaryAssetId AssetId; if (AssetData.IsValid()) { AssetId = Manager.GetPrimaryAssetIdForData(AssetData); ensure(AssetId.IsValid()); } OnSetId.ExecuteIfBound(AssetId); }); TArray<UFactory*> NewAssetFactories; return PropertyCustomizationHelpers::MakeAssetPickerWithMenu( FAssetData(), bAllowClear, AllowedClasses, DisallowedClasses, NewAssetFactories, AssetFilter, OnSetObject, FSimpleDelegate()); });
193 Объявляет — TAttribute<FText> OnGetObjectText = TAttribute<FText>::Create(Args.OnGetDisplayText);
194 Объявляет — TAttribute<FText> OnGetObjectTooltipText = TAttribute<FText>::Create(Args.OnGetTooltipText);
196 Возвращает SNew(SComboButton) .OnGetMenuContent(OnCreateMenuContent) .ContentPadding(FMargin(2.0f, 2.0f)) .ButtonContent() [ SNew(STextBlock) .Text(OnGetObjectText) .ToolTipText(OnGetObjectTooltipText) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) ]
```

<a id="sym-161856"></a>

## IAssetManagerEditorModule::MakePrimaryAssetIdSelector::__anon96142c910302

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 163 · function

```
IAssetManagerEditorModule::MakePrimaryAssetIdSelector::__anon96142c910302()
```

Лямбда AST · строки 163–191

```
157 Захват лямбды — [ OnSetId = Args.OnSetId, bAllowClear = Args.bAllowClear, AllowedTypes = Args.AllowedTypes, AllowedClasses = Args.AllowedClasses, DisallowedClasses = Args.DisallowedClasses]
164 Объявляет — FOnShouldFilterAsset AssetFilter = FOnShouldFilterAsset::CreateStatic(&IAssetManagerEditorModule::OnShouldFilterPrimaryAsset, AllowedTypes);
165 Объявляет — FOnSetObject OnSetObject = FOnSetObject::CreateLambda([OnSetId](const FAssetData& AssetData) { FSlateApplication::Get().DismissAllMenus(); UAssetManager& Manager = UAssetManager::Get(); FPrimaryAssetId AssetId; if (AssetData.IsValid()) { AssetId = Manager.GetPrimaryAssetIdForData(AssetData); ensure(AssetId.IsValid()); } OnSetId.ExecuteIfBound(AssetId); });
180 Объявляет — TArray<UFactory*> NewAssetFactories;
182 Возвращает PropertyCustomizationHelpers::MakeAssetPickerWithMenu( FAssetData(), bAllowClear, AllowedClasses, DisallowedClasses, NewAssetFactories, AssetFilter, OnSetObject, FSimpleDelegate())
```

<a id="sym-161857"></a>

## IAssetManagerEditorModule::MakePrimaryAssetIdSelector::__anon96142c910302::__anon96142c910402

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 166 · function

```
IAssetManagerEditorModule::MakePrimaryAssetIdSelector::__anon96142c910302::__anon96142c910402(const FAssetData& AssetData)
```

Лямбда AST · строки 166–178

```
165 Захват лямбды — [OnSetId]
167 Вызывает FSlateApplication::Get().DismissAllMenus()
168 Объявляет — UAssetManager& Manager = UAssetManager::Get();
170 Объявляет — FPrimaryAssetId AssetId;
171 Если (AssetData.IsValid())
173   Записывает в AssetId значение Manager.GetPrimaryAssetIdForData(AssetData)
174   Вызывает ensure(AssetId.IsValid())
177 Вызывает OnSetId.ExecuteIfBound(AssetId)
```

<a id="sym-161858"></a>

## IAssetManagerEditorModule::MakePrimaryAssetIdSelector

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 208 · function

```
TSharedRef<SWidget> IAssetManagerEditorModule::MakePrimaryAssetIdSelector(FOnGetPrimaryAssetDisplayText OnGetDisplayText,FOnSetPrimaryAssetId OnSetId,bool bAllowClear,TArray<FPrimaryAssetType> AllowedTypes,TArray<const UClass * > AllowedClasses,TArray<const UClass * > DisallowedClasses)
```

Возвращает результат MakePrimaryAssetIdSelector с аргументами  FPrimaryAssetIdSelectorArgs { .OnGetDisplayText = OnGetDisplayText, .OnGetTooltipText = OnGetDisplayText, .OnSetId = OnSetId, .bAllowClear = bAllowClear, .AllowedTypes = AllowedTypes, .AllowedClasses = AllowedClasses, .DisallowedClasses = DisallowedClasses }. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 208–221

```
211 Возвращает MakePrimaryAssetIdSelector( FPrimaryAssetIdSelectorArgs { .OnGetDisplayText = OnGetDisplayText, .OnGetTooltipText = OnGetDisplayText, .OnSetId = OnSetId, .bAllowClear = bAllowClear, .AllowedTypes = AllowedTypes, .AllowedClasses = AllowedClasses, .DisallowedClasses = DisallowedClasses })
```

<a id="sym-161859"></a>

## IAssetManagerEditorModule::GeneratePrimaryAssetTypeComboBoxStrings

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 225 · function

```
void IAssetManagerEditorModule::GeneratePrimaryAssetTypeComboBoxStrings(TArray<TSharedPtr<FString>> & OutComboBoxStrings,TArray<TSharedPtr<SToolTip>> & OutToolTips,TArray<bool> & OutRestrictedItems,bool bAllowClear,bool bAllowAll)
```

AST · строки 225–263

```
227 Объявляет — UAssetManager& AssetManager = UAssetManager::Get();
229 Объявляет — TArray<FPrimaryAssetTypeInfo> TypeInfos;
231 Вызывает AssetManager.GetPrimaryAssetTypeInfoList(TypeInfos)
232 Вызывает TypeInfos.Sort([](const FPrimaryAssetTypeInfo& LHS, const FPrimaryAssetTypeInfo& RHS) { return LHS.PrimaryAssetType.LexicalLess(RHS.PrimaryAssetType); })
235 Если (bAllowClear)
238   Вызывает OutComboBoxStrings.Add(MakeShared<FString>(FPrimaryAssetType().ToString()))
239   Вызывает OutToolTips.Add(SNew(SToolTip).Text(LOCTEXT("NoType", "None")))
240   Вызывает OutRestrictedItems.Add(false)
243 Перебор — for (FPrimaryAssetTypeInfo& Info : TypeInfos)
245   Вызывает OutComboBoxStrings.Add(MakeShared<FString>(Info.PrimaryAssetType.ToString()))
247   Объявляет — FText TooltipText = FText::Format(LOCTEXT("ToolTipFormat", "{0}:{1}{2}"), FText::FromString(Info.PrimaryAssetType.ToString()), Info.bIsEditorOnly ? LOCTEXT("EditorOnly", " EditorOnly") : FText(), Info.bHasBlueprintClasses ? LOCTEXT("Blueprints", " Blueprints") : FText());
252   Вызывает OutToolTips.Add(SNew(SToolTip).Text(TooltipText))
253   Вызывает OutRestrictedItems.Add(false)
256 Если (bAllowAll)
259   Вызывает OutComboBoxStrings.Add(MakeShared<FString>(IAssetManagerEditorModule::AllPrimaryAssetTypes.ToString()))
260   Вызывает OutToolTips.Add(SNew(SToolTip).Text(LOCTEXT("AllTypes", "All Primary Asset Types")))
261   Вызывает OutRestrictedItems.Add(false)
```

<a id="sym-161860"></a>

## IAssetManagerEditorModule::GeneratePrimaryAssetTypeComboBoxStrings::__anon96142c910502

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 232 · function

```
IAssetManagerEditorModule::GeneratePrimaryAssetTypeComboBoxStrings::__anon96142c910502(const FPrimaryAssetTypeInfo& LHS, const FPrimaryAssetTypeInfo& RHS)
```

Лямбда AST · строки 232–232

```
232 Захват лямбды — []
232 Возвращает LHS.PrimaryAssetType.LexicalLess(RHS.PrimaryAssetType)
```

<a id="sym-161861"></a>

## IAssetManagerEditorModule::OnShouldFilterPrimaryAsset

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 265 · function

```
bool IAssetManagerEditorModule::OnShouldFilterPrimaryAsset(const FAssetData & InAssetData,TArray<FPrimaryAssetType> AllowedTypes)
```

AST · строки 265–288

```
268 Объявляет — UAssetManager& Manager = UAssetManager::Get();
270 Если (InAssetData.IsValid())
272   Объявляет — FPrimaryAssetId AssetId = Manager.GetPrimaryAssetIdForData(InAssetData);
273   Если (AssetId.IsValid())
275     Если (AllowedTypes.Num() > 0)
277       Если (!AllowedTypes.Contains(AssetId.PrimaryAssetType))
279         Возвращает true
283     Возвращает false
287 Возвращает true
```

<a id="sym-161862"></a>

## IAssetManagerEditorModule::CreateFakeAssetDataFromChunkId

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 290 · function

```
FAssetData IAssetManagerEditorModule::CreateFakeAssetDataFromChunkId(int32 ChunkID)
```

AST · строки 290–293

```
292 Возвращает CreateFakeAssetDataFromPrimaryAssetId(UAssetManager::CreatePrimaryAssetIdFromChunkId(ChunkID))
```

<a id="sym-161863"></a>

## IAssetManagerEditorModule::ExtractChunkIdFromFakeAssetData

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 295 · function

```
int32 IAssetManagerEditorModule::ExtractChunkIdFromFakeAssetData(const FAssetData & InAssetData)
```

AST · строки 295–298

```
297 Возвращает UAssetManager::ExtractChunkIdFromPrimaryAssetId(ExtractPrimaryAssetIdFromFakeAssetData(InAssetData))
```

<a id="sym-161864"></a>

## IAssetManagerEditorModule::CreateFakeAssetDataFromPrimaryAssetId

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 300 · function

```
FAssetData IAssetManagerEditorModule::CreateFakeAssetDataFromPrimaryAssetId(const FPrimaryAssetId & PrimaryAssetId)
```

AST · строки 300–307

```
302 Объявляет — FString PackageNameString = PrimaryAssetFakeAssetDataPackagePath.ToString() / PrimaryAssetId.PrimaryAssetType.ToString();
305 Объявляет — FTopLevelAssetPath FakeAssetClass(PrimaryAssetId.PrimaryAssetType, PrimaryAssetId.PrimaryAssetType);
306 Возвращает FAssetData(*PackageNameString, PrimaryAssetFakeAssetDataPackagePath, PrimaryAssetId.PrimaryAssetName, FakeAssetClass)
```

<a id="sym-161865"></a>

## IAssetManagerEditorModule::ExtractPrimaryAssetIdFromFakeAssetData

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 309 · function

```
FPrimaryAssetId IAssetManagerEditorModule::ExtractPrimaryAssetIdFromFakeAssetData(const FAssetData & InAssetData)
```

AST · строки 309–317

```
311 Если (InAssetData.PackagePath == PrimaryAssetFakeAssetDataPackagePath)
314   Возвращает FPrimaryAssetId(InAssetData.AssetClassPath.GetAssetName(), InAssetData.AssetName)
316 Возвращает FPrimaryAssetId()
```

<a id="sym-161866"></a>

## IAssetManagerEditorModule::ExtractAssetIdentifiersFromAssetDataList

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 319 · function

```
void IAssetManagerEditorModule::ExtractAssetIdentifiersFromAssetDataList(const TArray<FAssetData> & AssetDataList,TArray<FAssetIdentifier> & OutAssetIdentifiers)
```

AST · строки 319–334

```
321 Перебор — for (const FAssetData& AssetData : AssetDataList)
323   Объявляет — FPrimaryAssetId PrimaryAssetId = IAssetManagerEditorModule::ExtractPrimaryAssetIdFromFakeAssetData(AssetData);
325   Если (PrimaryAssetId.IsValid())
327     Вызывает OutAssetIdentifiers.Add(PrimaryAssetId)
329   Иначе
331     Вызывает OutAssetIdentifiers.Add(AssetData.PackageName)
```

<a id="sym-161867"></a>

## FAssetManagerEditorModule::StartupModule

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 342 · prototype

```
void FAssetManagerEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0162.md#sym-161940)

Комментарий исходника

```
IModuleInterface interface
```

<a id="sym-161868"></a>

## FAssetManagerEditorModule::ShutdownModule

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 343 · prototype

```
void FAssetManagerEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0162.md#sym-161941)

<a id="sym-161869"></a>

## FAssetManagerEditorModule::PerformAuditConsoleCommand

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 346 · prototype

```
void FAssetManagerEditorModule::PerformAuditConsoleCommand(const TArray<FString> & Args)
```

[Разбор связанной реализации](symbols-0163.md#sym-162011)

<a id="sym-161870"></a>

## FAssetManagerEditorModule::PerformDependencyChainConsoleCommand

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 347 · prototype

```
void FAssetManagerEditorModule::PerformDependencyChainConsoleCommand(const TArray<FString> & Args)
```

[Разбор связанной реализации](symbols-0163.md#sym-162013)

<a id="sym-161871"></a>

## FAssetManagerEditorModule::PerformDependencyClassConsoleCommand

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 348 · prototype

```
void FAssetManagerEditorModule::PerformDependencyClassConsoleCommand(const TArray<FString> & Args)
```

[Разбор связанной реализации](symbols-0163.md#sym-162014)

<a id="sym-161872"></a>

## FAssetManagerEditorModule::DumpAssetRegistry

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 349 · prototype

```
void FAssetManagerEditorModule::DumpAssetRegistry(const TArray<FString> & Args)
```

[Разбор связанной реализации](symbols-0163.md#sym-162027)

<a id="sym-161873"></a>

## FAssetManagerEditorModule::DumpAssetDependencies

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 350 · prototype

```
void FAssetManagerEditorModule::DumpAssetDependencies(const TArray<FString> & Args)
```

[Разбор связанной реализации](symbols-0163.md#sym-162028)

<a id="sym-161874"></a>

## FAssetManagerEditorModule::OpenAssetAuditUI

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 352 · prototype

```
void FAssetManagerEditorModule::OpenAssetAuditUI(TArray<FAssetData> SelectedAssets)
```

[Разбор связанной реализации](symbols-0162.md#sym-161951)

<a id="sym-161875"></a>

## FAssetManagerEditorModule::OpenAssetAuditUI

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 353 · prototype

```
void FAssetManagerEditorModule::OpenAssetAuditUI(TArray<FAssetIdentifier> SelectedIdentifiers)
```

[Разбор связанной реализации](symbols-0162.md#sym-161952)

<a id="sym-161876"></a>

## FAssetManagerEditorModule::OpenAssetAuditUI

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 354 · prototype

```
void FAssetManagerEditorModule::OpenAssetAuditUI(TArray<FName> SelectedPackages)
```

[Разбор связанной реализации](symbols-0162.md#sym-161953)

<a id="sym-161877"></a>

## FAssetManagerEditorModule::OnCanOpenReferenceViewerUI

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 355 · prototype

```
FCanOpenReferenceViewerUI & FAssetManagerEditorModule::OnCanOpenReferenceViewerUI()
```

[Разбор связанной реализации](symbols-0162.md#sym-161954)

<a id="sym-161878"></a>

## FAssetManagerEditorModule::OpenReferenceViewerUI

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 356 · prototype

```
void FAssetManagerEditorModule::OpenReferenceViewerUI(const TArray<FAssetIdentifier> SelectedIdentifiers,const FReferenceViewerParams ReferenceViewerParams=FReferenceViewerParams ())
```

[Разбор связанной реализации](symbols-0162.md#sym-161957)

<a id="sym-161879"></a>

## FAssetManagerEditorModule::OpenReferenceViewerUI

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 357 · prototype

```
void FAssetManagerEditorModule::OpenReferenceViewerUI(const TArray<FName> SelectedPackages,const FReferenceViewerParams ReferenceViewerParams=FReferenceViewerParams ())
```

[Разбор связанной реализации](symbols-0162.md#sym-161958)

<a id="sym-161880"></a>

## FAssetManagerEditorModule::GetReferenceViewerUISelectedNodesAssetData

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 358 · prototype

```
bool FAssetManagerEditorModule::GetReferenceViewerUISelectedNodesAssetData(TArray<FAssetData> & OutAssetDatas)
```

[Разбор связанной реализации](symbols-0162.md#sym-161959)

<a id="sym-161881"></a>

## FAssetManagerEditorModule::OpenSizeMapUI

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 359 · prototype

```
void FAssetManagerEditorModule::OpenSizeMapUI(TArray<FAssetIdentifier> SelectedIdentifiers)
```

[Разбор связанной реализации](symbols-0162.md#sym-161961)

<a id="sym-161882"></a>

## FAssetManagerEditorModule::OpenSizeMapUI

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 360 · prototype

```
void FAssetManagerEditorModule::OpenSizeMapUI(TArray<FName> SelectedPackages)
```

[Разбор связанной реализации](symbols-0162.md#sym-161960)

<a id="sym-161883"></a>

## FAssetManagerEditorModule::OpenShaderCookStatistics

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 361 · prototype

```
void FAssetManagerEditorModule::OpenShaderCookStatistics(TArray<FName> SelectedIdentifiers)
```

[Разбор связанной реализации](symbols-0162.md#sym-161962)

<a id="sym-161884"></a>

## FAssetManagerEditorModule::OpenAssetSizeTreeViewUI

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 362 · prototype

```
void FAssetManagerEditorModule::OpenAssetSizeTreeViewUI(const FString & SelectedPlugin)
```

[Разбор связанной реализации](symbols-0162.md#sym-161963)

<a id="sym-161885"></a>

## FAssetManagerEditorModule::GetStringValueForCustomColumn

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 363 · prototype

```
bool FAssetManagerEditorModule::GetStringValueForCustomColumn(const FAssetData & AssetData,FName ColumnName,FString & OutValue,const FAssetManagerEditorRegistrySource * OverrideRegistrySource=nullptr)
```

[Разбор связанной реализации](symbols-0162.md#sym-161997)

<a id="sym-161886"></a>

## FAssetManagerEditorModule::GetDisplayTextForCustomColumn

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 364 · prototype

```
bool FAssetManagerEditorModule::GetDisplayTextForCustomColumn(const FAssetData & AssetData,FName ColumnName,FText & OutValue,const FAssetManagerEditorRegistrySource * OverrideRegistrySource=nullptr)
```

[Разбор связанной реализации](symbols-0162.md#sym-161998)

<a id="sym-161887"></a>

## FAssetManagerEditorModule::GetIntegerValueForCustomColumn

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 365 · prototype

```
bool FAssetManagerEditorModule::GetIntegerValueForCustomColumn(const FAssetData & AssetData,FName ColumnName,int64 & OutValue,const FAssetManagerEditorRegistrySource * OverrideRegistrySource=nullptr)
```

[Разбор связанной реализации](symbols-0162.md#sym-161999)

<a id="sym-161888"></a>

## FAssetManagerEditorModule::GetManagedPackageListForAssetData

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 366 · prototype

```
bool FAssetManagerEditorModule::GetManagedPackageListForAssetData(const FAssetData & AssetData,TSet<FName> & ManagedPackageSet)
```

[Разбор связанной реализации](symbols-0162.md#sym-161996)

<a id="sym-161889"></a>

## FAssetManagerEditorModule::GetAvailableRegistrySources

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 367 · prototype

```
void FAssetManagerEditorModule::GetAvailableRegistrySources(TArray<const FAssetManagerEditorRegistrySource * > & AvailableSources)
```

[Разбор связанной реализации](symbols-0163.md#sym-162001)

<a id="sym-161890"></a>

## FAssetManagerEditorModule::GetCurrentRegistrySource

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 368 · prototype

```
const FAssetManagerEditorRegistrySource * FAssetManagerEditorModule::GetCurrentRegistrySource(bool bNeedManagementData=false)
```

[Разбор связанной реализации](symbols-0163.md#sym-162002)

<a id="sym-161891"></a>

## FAssetManagerEditorModule::SetCurrentRegistrySource

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 369 · prototype

```
void FAssetManagerEditorModule::SetCurrentRegistrySource(const FString & SourceName)
```

[Разбор связанной реализации](symbols-0163.md#sym-162006)

<a id="sym-161892"></a>

## FAssetManagerEditorModule::PopulateRegistrySource

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 370 · prototype

```
bool FAssetManagerEditorModule::PopulateRegistrySource(FAssetManagerEditorRegistrySource * OutRegistrySource,const FString * OptInFilePath=nullptr)
```

[Разбор связанной реализации](symbols-0163.md#sym-162004)

<a id="sym-161893"></a>

## FAssetManagerEditorModule::RefreshRegistryData

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 371 · prototype

```
void FAssetManagerEditorModule::RefreshRegistryData()
```

[Разбор связанной реализации](symbols-0163.md#sym-162007)

<a id="sym-161894"></a>

## FAssetManagerEditorModule::IsPackageInCurrentRegistrySource

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 372 · prototype

```
bool FAssetManagerEditorModule::IsPackageInCurrentRegistrySource(FName PackageName)
```

[Разбор связанной реализации](symbols-0163.md#sym-162008)

<a id="sym-161895"></a>

## FAssetManagerEditorModule::FilterAssetIdentifiersForCurrentRegistrySource

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 373 · prototype

```
bool FAssetManagerEditorModule::FilterAssetIdentifiersForCurrentRegistrySource(TArray<FAssetIdentifier> & AssetIdentifiers,const FAssetManagerDependencyQuery & DependencyQuery=FAssetManagerDependencyQuery::None (),bool bForwardDependency=true)
```

[Разбор связанной реализации](symbols-0163.md#sym-162009)

<a id="sym-161896"></a>

## FAssetManagerEditorModule::WriteCollection

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 374 · prototype

```
bool FAssetManagerEditorModule::WriteCollection(FName CollectionName,ECollectionShareType::Type ShareType,const TArray<FName> & PackageNames,bool bShowFeedback)
```

[Разбор связанной реализации](symbols-0163.md#sym-162033)

<a id="sym-161897"></a>

## FAssetManagerEditorModule::WriteCollection

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 375 · prototype

```
bool FAssetManagerEditorModule::WriteCollection(ICollectionContainer & CollectionContainer,FName CollectionName,ECollectionShareType::Type ShareType,const TArray<FName> & PackageNames,bool bShowFeedback)
```

[Разбор связанной реализации](symbols-0163.md#sym-162034)

<a id="sym-161898"></a>

## FAssetManagerEditorModule::AppendRegisteredCommandsToCommandList

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 377 · prototype

```
void FAssetManagerEditorModule::AppendRegisteredCommandsToCommandList(TSharedRef<FUICommandList> ListToAppendTo)
```

[Разбор связанной реализации](symbols-0163.md#sym-162035)

<a id="sym-161899"></a>

## FAssetManagerEditorModule::OnRegisterAdditionalReferenceViewerCommands

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 378 · function

```
FRegisterAdditionalReferenceViewerCommands & FAssetManagerEditorModule::OnRegisterAdditionalReferenceViewerCommands()
```

Границы Ctags · строки 378–378

```
378 Возвращает RegisteredCommands
```

<a id="sym-161900"></a>

## FAssetManagerEditorModule::GetRegisteredAdditionalReferenceViewerCommands

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 379 · function

```
const TArray<TSharedPtr<FUICommandInfo>> & FAssetManagerEditorModule::GetRegisteredAdditionalReferenceViewerCommands()
```

Границы Ctags · строки 379–379

```
379 Возвращает AdditionalCommandsInfoList
```

<a id="sym-161901"></a>

## FAssetManagerEditorModule::CreateAssetSourceControlContextMenu

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 380 · prototype

```
TSharedRef<SWidget> FAssetManagerEditorModule::CreateAssetSourceControlContextMenu(const TArray<FAssetData> & SelectedAssets)
```

[Разбор связанной реализации](symbols-0163.md#sym-162036)

<a id="sym-161902"></a>

## FAssetManagerEditorModule::GetDependencyTypeArg

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 384 · prototype

```
bool FAssetManagerEditorModule::GetDependencyTypeArg(const FString & Arg,UE::AssetRegistry::EDependencyQuery & OutRequiredFlags)
```

[Разбор связанной реализации](symbols-0163.md#sym-162012)

<a id="sym-161903"></a>

## FAssetManagerEditorModule::OpenReferenceViewerTab

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 390 · prototype

```
void FAssetManagerEditorModule::OpenReferenceViewerTab(const TArray<FAssetIdentifier> & InAssetIdentifiers,const FReferenceViewerParams & ReferenceViewerParams)
```

[Разбор связанной реализации](symbols-0162.md#sym-161955)

Комментарий исходника

```
Tries to open a separate Reference Viewer for the specified Asset Identifiers.
If a Reference Viewer Tab is already showing the same Assets selection, it will be focused and no new Tab will be created
```

<a id="sym-161904"></a>

## FAssetManagerEditorModule::FindReferenceChains

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 393 · prototype

```
void FAssetManagerEditorModule::FindReferenceChains(FName TargetPackageName,FName RootSearchPath,UE::AssetRegistry::EDependencyQuery RequiredDependencyFlags)
```

[Разбор связанной реализации](symbols-0163.md#sym-162017)

Комментарий исходника

```
Prints all dependency chains from assets in the search path to the target package.
```

<a id="sym-161905"></a>

## FAssetManagerEditorModule::FindClassDependencies

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 397 · prototype

```
void FAssetManagerEditorModule::FindClassDependencies(FName PackagePath,const TArray<FTopLevelAssetPath> & TargetClasses,UE::AssetRegistry::EDependencyQuery RequiredDependencyFlags)
```

[Разбор связанной реализации](symbols-0163.md#sym-162018)

Комментарий исходника

```
Prints all dependency chains from the PackageName to any dependency of one of the given class names.
If the package name is a path rather than a package, then it will do this for each package in the path.
```

<a id="sym-161906"></a>

## FAssetManagerEditorModule::CopyPackageReferences

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 399 · prototype

```
void FAssetManagerEditorModule::CopyPackageReferences(const TArray<FAssetData> SelectedPackages)
```

[Разбор связанной реализации](symbols-0163.md#sym-162019)

<a id="sym-161907"></a>

## FAssetManagerEditorModule::CopyPackagePaths

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 400 · prototype

```
void FAssetManagerEditorModule::CopyPackagePaths(const TArray<FAssetData> SelectedPackages)
```

[Разбор связанной реализации](symbols-0163.md#sym-162022)

<a id="sym-161908"></a>

## FAssetManagerEditorModule::GetPackageDependencyChain

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 402 · prototype

```
bool FAssetManagerEditorModule::GetPackageDependencyChain(FName SourcePackage,FName TargetPackage,TArray<FName> & VisitedPackages,TArray<FName> & OutDependencyChain,UE::AssetRegistry::EDependencyQuery RequiredFlags)
```

[Разбор связанной реализации](symbols-0163.md#sym-162015)

<a id="sym-161909"></a>

## FAssetManagerEditorModule::GetPackageDependenciesPerClass

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 403 · prototype

```
void FAssetManagerEditorModule::GetPackageDependenciesPerClass(FName SourcePackage,const TArray<FTopLevelAssetPath> & TargetClasses,TArray<FName> & VisitedPackages,TArray<FName> & OutDependentPackages,UE::AssetRegistry::EDependencyQuery RequiredDependencyFlags)
```

[Разбор связанной реализации](symbols-0163.md#sym-162016)

<a id="sym-161910"></a>

## FAssetManagerEditorModule::LogAssetsWithMultipleLabels

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 405 · prototype

```
void FAssetManagerEditorModule::LogAssetsWithMultipleLabels()
```

[Разбор связанной реализации](symbols-0163.md#sym-162026)

<a id="sym-161911"></a>

## FAssetManagerEditorModule::CreateOrEmptyCollection

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 406 · prototype

```
bool FAssetManagerEditorModule::CreateOrEmptyCollection(ICollectionContainer & CollectionContainer,FName CollectionName,ECollectionShareType::Type ShareType,FText & OutError)
```

[Разбор связанной реализации](symbols-0163.md#sym-162032)

<a id="sym-161912"></a>

## FAssetManagerEditorModule::WriteProfileFile

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 407 · prototype

```
void FAssetManagerEditorModule::WriteProfileFile(const FString & Extension,const FString & FileContents)
```

[Разбор связанной реализации](symbols-0163.md#sym-162025)

<a id="sym-161913"></a>

## FAssetManagerEditorModule::GetSavedAssetRegistryPath

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 409 · prototype

```
FString FAssetManagerEditorModule::GetSavedAssetRegistryPath(ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-0162.md#sym-162000)

<a id="sym-161914"></a>

## FAssetManagerEditorModule::GetAssetDataInPaths

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 410 · prototype

```
void FAssetManagerEditorModule::GetAssetDataInPaths(const TArray<FString> & Paths,TArray<FAssetData> & OutAssetData)
```

[Разбор связанной реализации](symbols-0162.md#sym-161964)

<a id="sym-161915"></a>

## FAssetManagerEditorModule::AreLevelEditorPackagesSelected

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 411 · prototype

```
bool FAssetManagerEditorModule::AreLevelEditorPackagesSelected()
```

[Разбор связанной реализации](symbols-0162.md#sym-161965)

<a id="sym-161916"></a>

## FAssetManagerEditorModule::GetLevelEditorSelectedAssetPackages

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 412 · prototype

```
TArray<FName> FAssetManagerEditorModule::GetLevelEditorSelectedAssetPackages()
```

[Разбор связанной реализации](symbols-0162.md#sym-161966)

<a id="sym-161917"></a>

## FAssetManagerEditorModule::GetContentBrowserSelectedAssetPackages

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 413 · prototype

```
TArray<FName> FAssetManagerEditorModule::GetContentBrowserSelectedAssetPackages(FOnContentBrowserGetSelection GetSelectionDelegate)
```

[Разбор связанной реализации](symbols-0162.md#sym-161967)

<a id="sym-161918"></a>

## FAssetManagerEditorModule::InitializeRegistrySources

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 414 · prototype

```
void FAssetManagerEditorModule::InitializeRegistrySources(bool bNeedManagementData)
```

[Разбор связанной реализации](symbols-0163.md#sym-162010)

<a id="sym-161919"></a>

## FAssetManagerEditorModule::UpdateReferenceViewerTabHashAndLabel

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 468 · prototype

```
void FAssetManagerEditorModule::UpdateReferenceViewerTabHashAndLabel(const TArray<FAssetIdentifier> & InPreviousSelection,const TArray<FAssetIdentifier> & InCurrentSelection)
```

[Разбор связанной реализации](symbols-0162.md#sym-161968)

Комментарий исходника

```
When currently selected assets are changed for an already opened Reference Viewer Tab,
this function can be called to properly update Tab Hash and Label
```

<a id="sym-161920"></a>

## FAssetManagerEditorModule::GetHashFromAssetsSelection

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 471 · prototype

```
uint32 FAssetManagerEditorModule::GetHashFromAssetsSelection(const TArray<FAssetIdentifier> & InAssetIdentifiers,FName * OutLabel=nullptr)
```

[Разбор связанной реализации](symbols-0162.md#sym-161969)

Комментарий исходника

```
Returns a unique Hash for the specified list of Asset Identifiers, and an optional Label to represent them
```

<a id="sym-161921"></a>

## FAssetManagerEditorModule::OnReferenceViewerSelectionChanged

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 473 · prototype

```
void FAssetManagerEditorModule::OnReferenceViewerSelectionChanged(const TArray<FAssetIdentifier> & InPreviousSelection,const TArray<FAssetIdentifier> & InNewSelection)
```

[Разбор связанной реализации](symbols-0162.md#sym-161971)

<a id="sym-161922"></a>

## FAssetManagerEditorModule::CreateAssetContextMenu

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 475 · prototype

```
void FAssetManagerEditorModule::CreateAssetContextMenu(FToolMenuSection & InSection)
```

[Разбор связанной реализации](symbols-0162.md#sym-161972)

<a id="sym-161923"></a>

## FAssetManagerEditorModule::OnExtendContentBrowserCommands

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 476 · prototype

```
void FAssetManagerEditorModule::OnExtendContentBrowserCommands(TSharedRef<FUICommandList> CommandList,FOnContentBrowserGetSelection GetSelectionDelegate)
```

[Разбор связанной реализации](symbols-0162.md#sym-161973)

<a id="sym-161924"></a>

## FAssetManagerEditorModule::OnExtendLevelEditorCommands

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 477 · prototype

```
void FAssetManagerEditorModule::OnExtendLevelEditorCommands(TSharedRef<FUICommandList> CommandList)
```

[Разбор связанной реализации](symbols-0162.md#sym-161978)

<a id="sym-161925"></a>

## FAssetManagerEditorModule::RegisterMenus

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 478 · prototype

```
void FAssetManagerEditorModule::RegisterMenus()
```

[Разбор связанной реализации](symbols-0162.md#sym-161983)

<a id="sym-161926"></a>

## FAssetManagerEditorModule::ExtendContentBrowserAssetSelectionMenu

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 479 · prototype

```
void FAssetManagerEditorModule::ExtendContentBrowserAssetSelectionMenu()
```

[Разбор связанной реализации](symbols-0162.md#sym-161984)

<a id="sym-161927"></a>

## FAssetManagerEditorModule::ExtendContentBrowserPathSelectionMenu

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 480 · prototype

```
void FAssetManagerEditorModule::ExtendContentBrowserPathSelectionMenu()
```

[Разбор связанной реализации](symbols-0162.md#sym-161986)

<a id="sym-161928"></a>

## FAssetManagerEditorModule::OnExtendAssetEditor

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 481 · prototype

```
TSharedRef<FExtender> FAssetManagerEditorModule::OnExtendAssetEditor(const TSharedRef<FUICommandList> CommandList,const TArray<UObject * > ContextSensitiveObjects)
```

[Разбор связанной реализации](symbols-0162.md#sym-161988)

<a id="sym-161929"></a>

## FAssetManagerEditorModule::ExtendAssetEditorMenu

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 482 · prototype

```
void FAssetManagerEditorModule::ExtendAssetEditorMenu()
```

[Разбор связанной реализации](symbols-0162.md#sym-161989)

<a id="sym-161930"></a>

## FAssetManagerEditorModule::ExtendLevelEditorActorContextMenu

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 483 · prototype

```
void FAssetManagerEditorModule::ExtendLevelEditorActorContextMenu()
```

[Разбор связанной реализации](symbols-0162.md#sym-161991)

<a id="sym-161931"></a>

## FAssetManagerEditorModule::OnReloadComplete

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 484 · prototype

```
void FAssetManagerEditorModule::OnReloadComplete(EReloadCompleteReason Reason)
```

[Разбор связанной реализации](symbols-0162.md#sym-161992)

<a id="sym-161932"></a>

## FAssetManagerEditorModule::OnMarkPackageDirty

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 485 · prototype

```
void FAssetManagerEditorModule::OnMarkPackageDirty(UPackage * Pkg,bool bWasDirty)
```

[Разбор связанной реализации](symbols-0162.md#sym-161993)

<a id="sym-161933"></a>

## FAssetManagerEditorModule::OnEditAssetIdentifiers

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 486 · prototype

```
void FAssetManagerEditorModule::OnEditAssetIdentifiers(TArray<FAssetIdentifier> AssetIdentifiers)
```

[Разбор связанной реализации](symbols-0162.md#sym-161994)

<a id="sym-161934"></a>

## FAssetManagerEditorModule::OnReferenceViewerTabClosed

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 487 · prototype

```
void FAssetManagerEditorModule::OnReferenceViewerTabClosed(TSharedRef<SDockTab> InClosedTab)
```

[Разбор связанной реализации](symbols-0162.md#sym-161995)

<a id="sym-161935"></a>

## FAssetManagerEditorModule::SpawnAssetAuditTab

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 489 · prototype

```
TSharedRef<SDockTab> FAssetManagerEditorModule::SpawnAssetAuditTab(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0162.md#sym-161945)

<a id="sym-161936"></a>

## FAssetManagerEditorModule::SpawnAssetDiskSizeTab

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 490 · prototype

```
TSharedRef<SDockTab> FAssetManagerEditorModule::SpawnAssetDiskSizeTab(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0162.md#sym-161947)

<a id="sym-161937"></a>

## FAssetManagerEditorModule::SpawnReferenceViewerTab

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 491 · prototype

```
TSharedRef<SDockTab> FAssetManagerEditorModule::SpawnReferenceViewerTab(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0162.md#sym-161949)

<a id="sym-161938"></a>

## FAssetManagerEditorModule::SpawnSizeMapTab

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 492 · prototype

```
TSharedRef<SDockTab> FAssetManagerEditorModule::SpawnSizeMapTab(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0162.md#sym-161950)

<a id="sym-161939"></a>

## IMPLEMENT_MODULE

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 505 · prototype

```
IMPLEMENT_MODULE(FAssetManagerEditorModule,AssetManagerEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-161940"></a>

## FAssetManagerEditorModule::StartupModule

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 508 · function

```
void FAssetManagerEditorModule::StartupModule()
```

AST · строки 508–642

```
510 Записывает в CookedSandbox значение nullptr
511 Записывает в EditorCookedSandbox значение nullptr
512 Записывает в CurrentRegistrySource значение nullptr
515 Вызывает FModuleManager::Get().LoadModuleChecked<ISourceControlModule>(TEXT("SourceControl"))
518 Вызывает FModuleManager::Get().LoadModule(TEXT("TreeMap"))
520 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
521 Записывает в AssetRegistry значение &AssetRegistryModule.Get()
523 Вызывает FAssetManagerEditorCommands::Register()
525 Если (GIsEditor && !IsRunningCommandlet())
527   Вызывает AuditCmds.Add(IConsoleManager::Get().RegisterConsoleCommand( TEXT("AssetManager.AssetAudit"), TEXT("Dumps statistics about assets to the log."), FConsoleCommandWithArgsDelegate::CreateRaw(this, &FAssetManagerEditorModule::PerformAuditConsoleCommand), ECVF_Default ))
534   Вызывает AuditCmds.Add(IConsoleManager::Get().RegisterConsoleCommand( TEXT("AssetManager.FindDepChain"), FindDepChainHelpText, FConsoleCommandWithArgsDelegate::CreateRaw(this, &FAssetManagerEditorModule::PerformDependencyChainConsoleCommand), ECVF_Default ))
541   Вызывает AuditCmds.Add(IConsoleManager::Get().RegisterConsoleCommand( TEXT("AssetManager.FindDepClasses"), FindClassDepHelpText, FConsoleCommandWithArgsDelegate::CreateRaw(this, &FAssetManagerEditorModule::PerformDependencyClassConsoleCommand), ECVF_Default ))
548   Ветка препроцессора — #if ASSET_REGISTRY_STATE_DUMPING_ENABLED
549     Вызывает AuditCmds.Add(IConsoleManager::Get().RegisterConsoleCommand( TEXT("AssetManager.DumpAssetRegistry"), TEXT("Prints entries in the asset registry. Arguments are required: ObjectPath, PackageName, Path, Class, Tag, Dependencies, PackageData."), FConsoleCommandWithArgsDelegate::CreateRaw(this, &FAssetManagerEditorModule::DumpAssetRegistry), ECVF_Default ))
557   Вызывает AuditCmds.Add(IConsoleManager::Get().RegisterConsoleCommand( TEXT("AssetManager.DumpAssetDependencies"), TEXT("Shows a list of all primary assets and the secondary assets that they depend on. Also writes out a .graphviz file"), FConsoleCommandWithArgsDelegate::CreateRaw(this, &FAssetManagerEditorModule::DumpAssetDependencies), ECVF_Default ))
565   Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
566   Вызывает PropertyModule.RegisterCustomPropertyTypeLayout("PrimaryAssetType", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FPrimaryAssetTypeCustomization::MakeInstance))
567   Вызывает PropertyModule.RegisterCustomPropertyTypeLayout("PrimaryAssetId", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FPrimaryAssetIdCustomization::MakeInstance))
568   Вызывает PropertyModule.NotifyCustomizationModuleChanged()
571   Записывает в AssetManagerGraphPanelPinFactory значение MakeShareable(new FAssetManagerGraphPanelPinFactory())
572   Вызывает FEdGraphUtilities::RegisterVisualPinFactory(AssetManagerGraphPanelPinFactory)
574   Записывает в AssetManagerGraphPanelNodeFactory значение MakeShareable(new FAssetManagerGraphPanelNodeFactory())
575   Вызывает FEdGraphUtilities::RegisterVisualNodeFactory(AssetManagerGraphPanelNodeFactory)
578   Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser"));
580   Объявляет — TArray<FContentBrowserCommandExtender>& CBCommandExtenderDelegates = ContentBrowserModule.GetAllContentBrowserCommandExtenders();
581   Вызывает CBCommandExtenderDelegates.Add(FContentBrowserCommandExtender::CreateRaw(this, &FAssetManagerEditorModule::OnExtendContentBrowserCommands))
582   Записывает в ContentBrowserCommandExtenderDelegateHandle значение CBCommandExtenderDelegates.Last().GetHandle()
585   Объявляет — TArray<FAssetEditorExtender>& AssetEditorMenuExtenderDelegates = FAssetEditorToolkit::GetSharedMenuExtensibilityManager()->GetExtenderDelegates();
586   Вызывает AssetEditorMenuExtenderDelegates.Add(FAssetEditorExtender::CreateRaw(this, &FAssetManagerEditorModule::OnExtendAssetEditor))
587   Записывает в AssetEditorExtenderDelegateHandle значение AssetEditorMenuExtenderDelegates.Last().GetHandle()
588   Вызывает ExtendAssetEditorMenu()
591   Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::Get().LoadModuleChecked<FLevelEditorModule>("LevelEditor");
593   Объявляет — TSharedRef<FUICommandList> CommandList = LevelEditorModule.GetGlobalLevelEditorActions();
594   Вызывает OnExtendLevelEditorCommands(CommandList)
597   Вызывает FGlobalTabmanager::Get()->RegisterNomadTabSpawner(AssetAuditTabName, FOnSpawnTab::CreateRaw(this, &FAssetManagerEditorModule::SpawnAssetAuditTab)) .SetDisplayName(LOCTEXT("AssetAuditTitle", "Asset Audit")) .SetTooltipText(LOCTEXT("AssetAuditTooltip", "Open Asset Audit window, allows viewing detailed information about assets.")) .SetGroup(WorkspaceMenu::GetMenuStructure().GetDeveloperToolsAuditCategory()) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Audit"))
602   Вызывает FGlobalTabmanager::Get()->RegisterDefaultTabWindowSize(AssetAuditTabName, FVector2D(1080, 600))
604   Вызывает FGlobalTabmanager::Get()->RegisterNomadTabSpawner(AssetDiskSizeTabName, FOnSpawnTab::CreateRaw(this, &FAssetManagerEditorModule::SpawnAssetDiskSizeTab)) .SetDisplayName(LOCTEXT("AssetDiskSize1Title", "Asset Disk Size 1")) .SetTooltipText(LOCTEXT("AssetDiskSize1Tooltip", "Open Asset Disk Size window, allows to analyze disk size for assets.")) .SetGroup(WorkspaceMenu::GetMenuStructure().GetDeveloperToolsAuditCategory()) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Audit"))
609   Вызывает FGlobalTabmanager::Get()->RegisterDefaultTabWindowSize(AssetDiskSizeTabName, FVector2D(1080, 600))
611   Вызывает FGlobalTabmanager::Get()->RegisterNomadTabSpawner(AssetDiskSize2TabName, FOnSpawnTab::CreateRaw(this, &FAssetManagerEditorModule::SpawnAssetDiskSizeTab)) .SetDisplayName(LOCTEXT("AssetDiskSize2Title", "Asset Disk Size 2")) .SetTooltipText(LOCTEXT("AssetDiskSize2Tooltip", "Open Asset Disk Size window, allows to analyze disk size for assets.")) .SetGroup(WorkspaceMenu::GetMenuStructure().GetDeveloperToolsAuditCategory()) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Audit"))
616   Вызывает FGlobalTabmanager::Get()->RegisterDefaultTabWindowSize(AssetDiskSize2TabName, FVector2D(1080, 600))
618   Вызывает FGlobalTabmanager::Get()->RegisterNomadTabSpawner(ReferenceViewerTabName, FOnSpawnTab::CreateRaw(this, &FAssetManagerEditorModule::SpawnReferenceViewerTab)) .SetDisplayName(FText::Format(LOCTEXT("ReferenceViewerTitle", "{0}"), FText::FromName(UE::AssetManagerEditor::Private::ReferenceViewerLabel))) .SetMenuType(ETabSpawnerMenuType::Hidden) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "ContentBrowser.ReferenceViewer"))
623   Вызывает FGlobalTabmanager::Get()->RegisterNomadTabSpawner(SizeMapTabName, FOnSpawnTab::CreateRaw(this, &FAssetManagerEditorModule::SpawnSizeMapTab)) .SetDisplayName(LOCTEXT("SizeMapTitle", "Size Map")) .SetMenuType(ETabSpawnerMenuType::Hidden)
628   Вызывает FCoreUObjectDelegates::ReloadCompleteDelegate.AddRaw(this, &FAssetManagerEditorModule::OnReloadComplete)
630   Вызывает UPackage::PackageMarkedDirtyEvent.AddRaw(this, &FAssetManagerEditorModule::OnMarkPackageDirty)
633   Вызывает FEditorDelegates::OnOpenReferenceViewer.AddRaw(this, &FAssetManagerEditorModule::OpenReferenceViewerUI)
634   Вызывает FEditorDelegates::OnOpenSizeMap.AddRaw(this, &FAssetManagerEditorModule::OpenSizeMapUI)
635   Вызывает FEditorDelegates::OnOpenAssetAudit.AddRaw(this, &FAssetManagerEditorModule::OpenAssetAuditUI)
636   Вызывает FEditorDelegates::OnEditAssetIdentifiers.AddRaw(this, &FAssetManagerEditorModule::OnEditAssetIdentifiers)
639   Вызывает UToolMenus::RegisterStartupCallback( FSimpleMulticastDelegate::FDelegate::CreateRaw(this, &FAssetManagerEditorModule::RegisterMenus))
```

<a id="sym-161941"></a>

## FAssetManagerEditorModule::ShutdownModule

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 644 · function

```
void FAssetManagerEditorModule::ShutdownModule()
```

AST · строки 644–734

```
646 Вызывает CookedSandbox.Reset()
647 Вызывает EditorCookedSandbox.Reset()
649 Перебор — for (IConsoleObject* AuditCmd : AuditCmds)
651   Вызывает IConsoleManager::Get().UnregisterConsoleObject(AuditCmd)
653 Вызывает AuditCmds.Empty()
655 Если ((GIsEditor && !IsRunningCommandlet()) && UObjectInitialized() && FSlateApplication::IsInitialized())
657   Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser"));
659   Объявляет — TArray<FContentBrowserCommandExtender>& CBCommandExtenderDelegates = ContentBrowserModule.GetAllContentBrowserCommandExtenders();
660   Вызывает CBCommandExtenderDelegates.RemoveAll([this](const FContentBrowserCommandExtender& Delegate) { return Delegate.GetHandle() == ContentBrowserCommandExtenderDelegateHandle; })
662   Объявляет — FGraphEditorModule& GraphEdModule = FModuleManager::LoadModuleChecked<FGraphEditorModule>(TEXT("GraphEditor"));
664   Объявляет — TArray<FGraphEditorModule::FGraphEditorMenuExtender_SelectedNode>& ReferenceViewerMenuExtenderDelegates = GraphEdModule.GetAllGraphEditorContextMenuExtender();
665   Вызывает ReferenceViewerMenuExtenderDelegates.RemoveAll([this](const FGraphEditorModule::FGraphEditorMenuExtender_SelectedNode& Delegate) { return Delegate.GetHandle() == ReferenceViewerDelegateHandle; })
667   Объявляет — TArray<FAssetEditorExtender>& AssetEditorMenuExtenderDelegates = FAssetEditorToolkit::GetSharedMenuExtensibilityManager()->GetExtenderDelegates();
668   Вызывает AssetEditorMenuExtenderDelegates.RemoveAll([this](const FAssetEditorExtender& Delegate) { return Delegate.GetHandle() == AssetEditorExtenderDelegateHandle; })
670   Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::Get().LoadModuleChecked<FLevelEditorModule>("LevelEditor");
672   Объявляет — TSharedRef<FUICommandList> CommandList = LevelEditorModule.GetGlobalLevelEditorActions();
673   Вызывает CommandList->UnmapAction(FAssetManagerEditorCommands::Get().ViewReferences)
674   Вызывает CommandList->UnmapAction(FAssetManagerEditorCommands::Get().ViewSizeMap)
675   Вызывает CommandList->UnmapAction(FAssetManagerEditorCommands::Get().ViewAssetAudit)
676   Вызывает CommandList->UnmapAction(FAssetManagerEditorCommands::Get().ViewShaderCookStatistics)
678   Если (AssetManagerGraphPanelNodeFactory.IsValid())
680     Вызывает FEdGraphUtilities::UnregisterVisualNodeFactory(AssetManagerGraphPanelNodeFactory)
683   Если (AssetManagerGraphPanelPinFactory.IsValid())
685     Вызывает FEdGraphUtilities::UnregisterVisualPinFactory(AssetManagerGraphPanelPinFactory)
688   Вызывает FGlobalTabmanager::Get()->UnregisterNomadTabSpawner(AssetAuditTabName)
689   Вызывает FGlobalTabmanager::Get()->UnregisterNomadTabSpawner(AssetDiskSizeTabName)
690   Вызывает FGlobalTabmanager::Get()->UnregisterNomadTabSpawner(ReferenceViewerTabName)
691   Вызывает FGlobalTabmanager::Get()->UnregisterNomadTabSpawner(SizeMapTabName)
693   Если (AssetAuditTab.IsValid())
695     Вызывает AssetAuditTab.Pin()->RequestCloseTab()
698   Если (!ReferenceViewerTabs.IsEmpty())
700     Перебор — for (const TPair<FName, TWeakPtr<SDockTab>>& Pair : ReferenceViewerTabs)
702       Если (const TSharedPtr<SDockTab>& Tab = Pair.Value.Pin())
704         Если (const TSharedPtr<SReferenceViewer>& ReferenceViewer = StaticCastSharedRef<SReferenceViewer>(Tab->GetContent()))
706           Вызывает ReferenceViewer->OnReferenceViewerSelectionChanged().RemoveAll(this)
709         Вызывает Tab->RequestCloseTab()
713     Вызывает ReferenceViewerTabs.Empty()
714     Вызывает AssetsHashToTabID.Empty()
717   Если (SizeMapTab.IsValid())
719     Вызывает SizeMapTab.Pin()->RequestCloseTab()
722   Вызывает FCoreUObjectDelegates::ReloadCompleteDelegate.RemoveAll(this)
724   Вызывает UPackage::PackageMarkedDirtyEvent.RemoveAll(this)
725   Вызывает FEditorDelegates::OnOpenReferenceViewer.RemoveAll(this)
726   Вызывает FEditorDelegates::OnOpenSizeMap.RemoveAll(this)
727   Вызывает FEditorDelegates::OnOpenAssetAudit.RemoveAll(this)
728   Вызывает FEditorDelegates::OnEditAssetIdentifiers.RemoveAll(this)
731   Вызывает UToolMenus::UnRegisterStartupCallback(this)
732   Вызывает UToolMenus::UnregisterOwner(this)
```

<a id="sym-161942"></a>

## FAssetManagerEditorModule::ShutdownModule::__anon96142c910602

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 660 · function

```
FAssetManagerEditorModule::ShutdownModule::__anon96142c910602(const FContentBrowserCommandExtender& Delegate)
```

Лямбда AST · строки 660–660

```
660 Захват лямбды — [this]
660 Возвращает Delegate.GetHandle() == ContentBrowserCommandExtenderDelegateHandle
```

<a id="sym-161943"></a>

## FAssetManagerEditorModule::ShutdownModule::__anon96142c910702

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 665 · function

```
FAssetManagerEditorModule::ShutdownModule::__anon96142c910702(const FGraphEditorModule::FGraphEditorMenuExtender_SelectedNode& Delegate)
```

Лямбда AST · строки 665–665

```
665 Захват лямбды — [this]
665 Возвращает Delegate.GetHandle() == ReferenceViewerDelegateHandle
```

<a id="sym-161944"></a>

## FAssetManagerEditorModule::ShutdownModule::__anon96142c910802

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 668 · function

```
FAssetManagerEditorModule::ShutdownModule::__anon96142c910802(const FAssetEditorExtender& Delegate)
```

Лямбда AST · строки 668–668

```
668 Захват лямбды — [this]
668 Возвращает Delegate.GetHandle() == AssetEditorExtenderDelegateHandle
```

<a id="sym-161945"></a>

## FAssetManagerEditorModule::SpawnAssetAuditTab

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 736 · function

```
TSharedRef<SDockTab> FAssetManagerEditorModule::SpawnAssetAuditTab(const FSpawnTabArgs & Args)
```

AST · строки 736–755

```
738 Вызывает check(UAssetManager::IsInitialized())
740 Объявляет — TSharedRef<SDockTab> DockTab = SAssignNew(AssetAuditTab, SDockTab) .TabRole(ETabRole::NomadTab) [ SAssignNew(AssetAuditUI, SAssetAuditBrowser) ];
746 Вызывает DockTab->SetOnTabClosed(SDockTab::FOnTabClosedCallback::CreateLambda([this](TSharedRef<SDockTab>) { if (AssetAuditUI.IsValid()) { AssetAuditUI.Pin()->OnClose(); } }))
754 Возвращает DockTab
```

<a id="sym-161946"></a>

## FAssetManagerEditorModule::SpawnAssetAuditTab::__anon96142c910902

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 747 · function

```
FAssetManagerEditorModule::SpawnAssetAuditTab::__anon96142c910902(TSharedRef<SDockTab>)
```

Лямбда AST · строки 747–752

```
746 Захват лямбды — [this]
748 Если (AssetAuditUI.IsValid())
750   Вызывает AssetAuditUI.Pin()->OnClose()
```

<a id="sym-161947"></a>

## FAssetManagerEditorModule::SpawnAssetDiskSizeTab

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 757 · function

```
TSharedRef<SDockTab> FAssetManagerEditorModule::SpawnAssetDiskSizeTab(const FSpawnTabArgs & Args)
```

AST · строки 757–780

```
759 Вызывает check(UAssetManager::IsInitialized())
761 Объявляет — TSharedRef<FAssetTable> AssetTable = MakeShared<FAssetTable>();
762 Вызывает AssetTable->Reset()
763 Вызывает AssetTable->SetDisplayName(FText::FromString(TEXT("AssetTable")))
765 Объявляет — TSharedRef<SDockTab> DockTab = SAssignNew(AssetDiskSizeTab, SDockTab) .TabRole(ETabRole::NomadTab) [ SAssignNew(AssetDiskSizeUI, SAssetTableTreeView, AssetTable) ];
771 Вызывает DockTab->SetOnTabClosed(SDockTab::FOnTabClosedCallback::CreateLambda([this](TSharedRef<SDockTab>) { if (AssetDiskSizeUI.IsValid()) { AssetDiskSizeUI.Pin()->OnClose(); } }))
779 Возвращает DockTab
```

<a id="sym-161948"></a>

## FAssetManagerEditorModule::SpawnAssetDiskSizeTab::__anon96142c910a02

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 772 · function

```
FAssetManagerEditorModule::SpawnAssetDiskSizeTab::__anon96142c910a02(TSharedRef<SDockTab>)
```

Лямбда AST · строки 772–777

```
771 Захват лямбды — [this]
773 Если (AssetDiskSizeUI.IsValid())
775   Вызывает AssetDiskSizeUI.Pin()->OnClose()
```

<a id="sym-161949"></a>

## FAssetManagerEditorModule::SpawnReferenceViewerTab

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 782 · function

```
TSharedRef<SDockTab> FAssetManagerEditorModule::SpawnReferenceViewerTab(const FSpawnTabArgs & Args)
```

AST · строки 782–799

```
784 Объявляет — TSharedRef<SDockTab> NewTab = SNew(SDockTab) .TabRole(NomadTab) .OnTabClosed_Raw(this, &FAssetManagerEditorModule::OnReferenceViewerTabClosed);
788 Объявляет — TSharedRef<SReferenceViewer> ReferenceViewerWidget = SNew(SReferenceViewer).ParentTab(NewTab);
789 Записывает в ReferenceViewerUI значение ReferenceViewerWidget
790 Вызывает NewTab->SetContent(ReferenceViewerWidget)
792 Если (!ReferenceViewerTabs.Contains(ReferenceViewerTabName))
795   Вызывает ReferenceViewerTabs.Emplace(ReferenceViewerTabName, NewTab)
798 Возвращает NewTab
```

<a id="sym-161950"></a>

## FAssetManagerEditorModule::SpawnSizeMapTab

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 801 · function

```
TSharedRef<SDockTab> FAssetManagerEditorModule::SpawnSizeMapTab(const FSpawnTabArgs & Args)
```

AST · строки 801–809

```
803 Объявляет — TSharedRef<SDockTab> NewTab = SAssignNew(SizeMapTab, SDockTab) .TabRole(ETabRole::NomadTab);
806 Вызывает NewTab->SetContent(SAssignNew(SizeMapUI, SSizeMap))
808 Возвращает NewTab
```

<a id="sym-161951"></a>

## FAssetManagerEditorModule::OpenAssetAuditUI

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 811 · function

```
void FAssetManagerEditorModule::OpenAssetAuditUI(TArray<FAssetData> SelectedAssets)
```

AST · строки 811–819

```
813 Вызывает FGlobalTabmanager::Get()->TryInvokeTab(AssetAuditTabName)
815 Если (AssetAuditUI.IsValid())
817   Вызывает AssetAuditUI.Pin()->AddAssetsToList(SelectedAssets, false)
```

<a id="sym-161952"></a>

## FAssetManagerEditorModule::OpenAssetAuditUI

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 821 · function

```
void FAssetManagerEditorModule::OpenAssetAuditUI(TArray<FAssetIdentifier> SelectedIdentifiers)
```

AST · строки 821–829

```
823 Вызывает FGlobalTabmanager::Get()->TryInvokeTab(AssetAuditTabName)
825 Если (AssetAuditUI.IsValid())
827   Вызывает AssetAuditUI.Pin()->AddAssetsToList(SelectedIdentifiers, false)
```

<a id="sym-161953"></a>

## FAssetManagerEditorModule::OpenAssetAuditUI

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 831 · function

```
void FAssetManagerEditorModule::OpenAssetAuditUI(TArray<FName> SelectedPackages)
```

AST · строки 831–839

```
833 Вызывает FGlobalTabmanager::Get()->TryInvokeTab(AssetAuditTabName)
835 Если (AssetAuditUI.IsValid())
837   Вызывает AssetAuditUI.Pin()->AddAssetsToList(SelectedPackages, false)
```

<a id="sym-161954"></a>

## FAssetManagerEditorModule::OnCanOpenReferenceViewerUI

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 841 · function

```
IAssetManagerEditorModule::FCanOpenReferenceViewerUI & FAssetManagerEditorModule::OnCanOpenReferenceViewerUI()
```

Границы Ctags · строки 841–844

```
843 Возвращает CanOpenReferenceViewerUIDelegate
```

<a id="sym-161955"></a>

## FAssetManagerEditorModule::OpenReferenceViewerTab

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 846 · function

```
void FAssetManagerEditorModule::OpenReferenceViewerTab(const TArray<FAssetIdentifier> & InAssetIdentifiers,const FReferenceViewerParams & ReferenceViewerParams)
```

AST · строки 846–956

```
848 Объявляет — FName TabLabel;
849 Объявляет — uint32 SelectionHash = GetHashFromAssetsSelection(InAssetIdentifiers, &TabLabel);
851 Объявляет — FName TabID;
854 Если (const FName* TabIDPtr = AssetsHashToTabID.Find(SelectionHash))
856   Записывает в TabID значение *TabIDPtr
859   Если (const TWeakPtr<SDockTab>* ExistingTabWeak = ReferenceViewerTabs.Find(TabID))
861     Если (const TSharedPtr<SDockTab>& ExistingTab = ExistingTabWeak->Pin())
863       Вызывает FGlobalTabmanager::Get()->DrawAttention(ExistingTab.ToSharedRef())
864       Завершает вызов без значения
869 Объявляет — TSharedPtr<SDockTab> ReferenceViewerDefaultTab;
872 Если (const TWeakPtr<SDockTab>* ReferenceViewerDefaultTabWeak = ReferenceViewerTabs.Find(ReferenceViewerTabName))
874   Записывает в ReferenceViewerDefaultTab значение ReferenceViewerDefaultTabWeak->Pin()
878 Если (!ReferenceViewerDefaultTab.IsValid())
880   Записывает в ReferenceViewerDefaultTab значение FGlobalTabmanager::Get()->FindExistingLiveTab(ReferenceViewerTabName)
886 Если (!ReferenceViewerDefaultTab.IsValid())
888   Если (!AssetsHashToTabID.IsEmpty())
891     Объявляет — TArray<FName> TabNames;
892     Вызывает AssetsHashToTabID.GenerateValueArray(TabNames)
893     Вызывает TabNames.Sort( [](const FName A, const FName B) { return A.ToString() < B.ToString(); } )
899     Записывает в ReferenceViewerDefaultTab значение ReferenceViewerTabs.FindRef(TabNames.Last()).Pin()
901   Иначе
904     Записывает в ReferenceViewerDefaultTab значение FGlobalTabmanager::Get()->TryInvokeTab(ReferenceViewerTabName)
908 Объявляет — TSharedPtr<SDockTab> CurrentAssetTab;
909 Если (ReferenceViewerDefaultTab && AssetsHashToTabID.IsEmpty())
911   Записывает в TabID значение ReferenceViewerTabName
912   Записывает в CurrentAssetTab значение ReferenceViewerDefaultTab
913   Вызывает FGlobalTabmanager::Get()->DrawAttention(ReferenceViewerDefaultTab.ToSharedRef())
916 Если (!CurrentAssetTab)
919   Записывает в CurrentAssetTab значение SNew(SDockTab) .TabRole(ETabRole::NomadTab)
923   Записывает в TabID значение FName(ReferenceViewerTabName.ToString() + "_" + FString::FromInt(++GlobalTabCount))
926   Объявляет — const FName PlacementRefTabName = ReferenceViewerDefaultTab ? ReferenceViewerDefaultTab->GetLayoutIdentifier().TabType : ReferenceViewerTabName;
931   Вызывает FGlobalTabmanager::Get()->InsertNewDocumentTab( PlacementRefTabName, TabID, FTabManager::FLastMajorOrNomadTab(PlacementRefTabName), CurrentAssetTab.ToSharedRef())
938 Если (CurrentAssetTab)
941   Объявляет — TSharedRef<SReferenceViewer> ReferenceViewerWidget = SNew(SReferenceViewer).ParentTab(CurrentAssetTab.ToSharedRef());
942   Записывает в ReferenceViewerUI значение ReferenceViewerWidget
943   Вызывает CurrentAssetTab->SetContent(ReferenceViewerWidget)
944   Вызывает CurrentAssetTab->SetOnTabClosed(SDockTab::FOnTabClosedCallback::CreateRaw(this, &FAssetManagerEditorModule::OnReferenceViewerTabClosed))
945   Вызывает CurrentAssetTab->SetTabIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "ContentBrowser.ReferenceViewer").GetIcon())
946   Вызывает CurrentAssetTab->SetLabel(FText::FromName(TabLabel))
948   Вызывает ReferenceViewerTabs.Emplace(TabID, CurrentAssetTab)
949   Вызывает AssetsHashToTabID.Emplace(SelectionHash, TabID)
951   Объявляет — const TSharedPtr<SReferenceViewer>& ReferenceViewer = StaticCastSharedRef<SReferenceViewer>(CurrentAssetTab->GetContent());
952   Вызывает ReferenceViewer->SetGraphRootIdentifiers(InAssetIdentifiers, ReferenceViewerParams)
954   Вызывает ReferenceViewer->OnReferenceViewerSelectionChanged().AddRaw(this, &FAssetManagerEditorModule::OnReferenceViewerSelectionChanged)
```

<a id="sym-161956"></a>

## FAssetManagerEditorModule::OpenReferenceViewerTab::__anon96142c910b02

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 895 · function

```
FAssetManagerEditorModule::OpenReferenceViewerTab::__anon96142c910b02(const FName A, const FName B)
```

Лямбда AST · строки 895–897

```
894 Захват лямбды — []
896 Возвращает A.ToString() < B.ToString()
```

<a id="sym-161957"></a>

## FAssetManagerEditorModule::OpenReferenceViewerUI

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 958 · function

```
void FAssetManagerEditorModule::OpenReferenceViewerUI(const TArray<FAssetIdentifier> SelectedIdentifiers,const FReferenceViewerParams ReferenceViewerParams)
```

AST · строки 958–994

```
962 Объявляет — bool bOpenInNewTab = true;
963 Вызывает UE::AssetManagerEditor::Private::CVarUseMultipleReferenceViewerTabs->GetValue(bOpenInNewTab)
965 Если (!SelectedIdentifiers.IsEmpty())
967   Объявляет — FText ErrorMessage;
968   Если (OnCanOpenReferenceViewerUI().IsBound() && !OnCanOpenReferenceViewerUI().Execute(SelectedIdentifiers, &ErrorMessage))
970     Если (!ErrorMessage.IsEmpty())
972       Объявляет — FNotificationInfo Info(ErrorMessage);
973       Записывает в Info.ExpireDuration значение 5.0f
974       Если (TSharedPtr<SNotificationItem> InfoItem = FSlateNotificationManager::Get().AddNotification(Info))
976         Вызывает InfoItem->SetCompletionState(SNotificationItem::CS_Fail)
980   Иначе
980     Если (!bOpenInNewTab)
982       Если (const TSharedPtr<SDockTab>& InvokedTab = FGlobalTabmanager::Get()->TryInvokeTab(ReferenceViewerTabName))
984         Объявляет — TSharedPtr<SReferenceViewer> ReferenceViewer = StaticCastSharedRef<SReferenceViewer>(InvokedTab->GetContent());
985         Вызывает ReferenceViewer->SetGraphRootIdentifiers(SelectedIdentifiers, ReferenceViewerParams)
986         Вызывает InvokedTab->SetLabel(FText::FromName(UE::AssetManagerEditor::Private::ReferenceViewerLabel))
989     Иначе
991       Вызывает OpenReferenceViewerTab(SelectedIdentifiers, ReferenceViewerParams)
```

<a id="sym-161958"></a>

## FAssetManagerEditorModule::OpenReferenceViewerUI

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 996 · function

```
void FAssetManagerEditorModule::OpenReferenceViewerUI(const TArray<FName> SelectedPackages,const FReferenceViewerParams ReferenceViewerParams)
```

AST · строки 996–1005

```
998 Объявляет — TArray<FAssetIdentifier> Identifiers;
999 Перебор — for (FName Name : SelectedPackages)
1001   Вызывает Identifiers.Add(FAssetIdentifier(Name))
1004 Вызывает OpenReferenceViewerUI(Identifiers, ReferenceViewerParams)
```

<a id="sym-161959"></a>

## FAssetManagerEditorModule::GetReferenceViewerUISelectedNodesAssetData

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 1007 · function

```
bool FAssetManagerEditorModule::GetReferenceViewerUISelectedNodesAssetData(TArray<FAssetData> & OutAssetDatas)
```

AST · строки 1007–1039

```
1009 Объявляет — bool ValidAssetDataFound = false;
1010 Перебор — for (auto TabPair : ReferenceViewerTabs)
1012   Если (TabPair.Value.IsValid())
1014     Объявляет — const TSharedPtr<SDockTab> Tab = TabPair.Value.Pin();
1017     Если (Tab->IsForeground())
1019       Объявляет — TSharedPtr<SWidget> TabContent = Tab->GetContent();
1021       Если (TabContent->GetWidgetClass().GetWidgetType() != SReferenceViewer::StaticWidgetClass().GetWidgetType())
1023         Переходит к следующей итерации — continue;
1026       Объявляет — TSharedPtr<SReferenceViewer> ActiveReferenceViewer = StaticCastSharedPtr<SReferenceViewer>(TabContent);
1028       Объявляет — TArray<FAssetData> SelectedAssets;
1029       Вызывает ActiveReferenceViewer->GetSelectedNodeAssetData(SelectedAssets)
1032       Вызывает OutAssetDatas.Append(SelectedAssets)
1033       Записывает в ValidAssetDataFound значение true
1038 Возвращает ValidAssetDataFound
```

<a id="sym-161960"></a>

## FAssetManagerEditorModule::OpenSizeMapUI

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 1041 · function

```
void FAssetManagerEditorModule::OpenSizeMapUI(TArray<FName> SelectedPackages)
```

AST · строки 1041–1050

```
1043 Объявляет — TArray<FAssetIdentifier> Identifiers;
1044 Перебор — for (FName Name : SelectedPackages)
1046   Вызывает Identifiers.Add(FAssetIdentifier(Name))
1049 Вызывает OpenSizeMapUI(Identifiers)
```

<a id="sym-161961"></a>

## FAssetManagerEditorModule::OpenSizeMapUI

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 1052 · function

```
void FAssetManagerEditorModule::OpenSizeMapUI(TArray<FAssetIdentifier> SelectedIdentifiers)
```

AST · строки 1052–1062

```
1054 Если (SelectedIdentifiers.Num() > 0)
1056   Если (TSharedPtr<SDockTab> NewTab = FGlobalTabmanager::Get()->TryInvokeTab(SizeMapTabName))
1058     Объявляет — TSharedRef<SSizeMap> SizeMap = StaticCastSharedRef<SSizeMap>(NewTab->GetContent());
1059     Вызывает SizeMap->SetRootAssetIdentifiers(SelectedIdentifiers)
```

<a id="sym-161962"></a>

## FAssetManagerEditorModule::OpenShaderCookStatistics

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 1064 · function

```
void FAssetManagerEditorModule::OpenShaderCookStatistics(TArray<FName> SelectedPackages)
```

AST · строки 1064–1099

```
1066 Объявляет — FString SubPath;
1067 Объявляет — FString CommonPath = "";
1068 Если (SelectedPackages.Num())
1071   Записывает в CommonPath значение SelectedPackages[0].ToString()
1072   Объявляет — uint32 CommonIdentical = CommonPath.Len();
1073   Перебор — for (FName Name : SelectedPackages)
1075     Объявляет — FString Path = Name.ToString();
1076     Объявляет — uint32 Identical = 0;
1077     Объявляет — uint32 NumCharacters = FMath::Min((uint32)Path.Len(), CommonIdentical);
1078     Цикл — for(Identical = 0; Identical < NumCharacters; ++Identical)
1080       Если (CommonPath[Identical] != Path[Identical])
1082         Выходит из ближайшего цикла или switch — break;
1085     Записывает в CommonIdentical значение FMath::Min(Identical, CommonIdentical)
1087   Вызывает CommonPath.LeftInline(CommonIdentical)
1089 Объявляет — static const FName LevelEditorModuleName("LevelEditor");
1090 Объявляет — static const FName LevelEditorStatsViewerTab("LevelEditorStatsViewer");
1091 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>(LevelEditorModuleName);
1092 Объявляет — TSharedPtr<FTabManager> TabManager = LevelEditorModule.GetLevelEditorTabManager();
1093 Если (TSharedPtr<SDockTab> Tab = TabManager->TryInvokeTab(LevelEditorStatsViewerTab))
1095   Объявляет — TSharedRef<SWidget> Content = Tab->GetContent();
1096   Объявляет — IStatsViewer* StatsView = (IStatsViewer*)&*Content;
1097   Вызывает StatsView->SwitchAndFilterPage(EStatsPage::ShaderCookerStats, CommonPath, FString("Path"))
```

<a id="sym-161963"></a>

## FAssetManagerEditorModule::OpenAssetSizeTreeViewUI

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 1101 · function

```
void FAssetManagerEditorModule::OpenAssetSizeTreeViewUI(const FString & SearchTerm)
```

AST · строки 1101–1109

```
1103 Если (TSharedPtr<SDockTab> NewTab = FGlobalTabmanager::Get()->TryInvokeTab(AssetDiskSizeTabName))
1105   Объявляет — TSharedRef<SAssetTableTreeView> AssetTableTreeView = StaticCastSharedRef<SAssetTableTreeView>(NewTab->GetContent());
1107   Вызывает AssetTableTreeView->SetFilterToName(SearchTerm)
```

<a id="sym-161964"></a>

## FAssetManagerEditorModule::GetAssetDataInPaths

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 1111 · function

```
void FAssetManagerEditorModule::GetAssetDataInPaths(const TArray<FString> & Paths,TArray<FAssetData> & OutAssetData)
```

AST · строки 1111–1123

```
1114 Объявляет — FARFilter Filter;
1115 Записывает в Filter.bRecursivePaths значение true
1116 Перебор — for (const FString& Path : Paths)
1118   Операция — new (Filter.PackagePaths) FName(*Path)
1122 Вызывает AssetRegistry->GetAssets(Filter, OutAssetData)
```

<a id="sym-161965"></a>

## FAssetManagerEditorModule::AreLevelEditorPackagesSelected

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 1125 · function

```
bool FAssetManagerEditorModule::AreLevelEditorPackagesSelected()
```

AST · строки 1125–1128

```
1127 Возвращает GetLevelEditorSelectedAssetPackages().Num() > 0
```

<a id="sym-161966"></a>

## FAssetManagerEditorModule::GetLevelEditorSelectedAssetPackages

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 1130 · function

```
TArray<FName> FAssetManagerEditorModule::GetLevelEditorSelectedAssetPackages()
```

AST · строки 1130–1144

```
1132 Объявляет — TArray<FName> OutAssetPackages;
1133 Объявляет — TArray<UObject*> ReferencedAssets;
1134 Вызывает GEditor->GetReferencedAssetsForEditorSelection(ReferencedAssets)
1136 Перебор — for (UObject* EditedAsset : ReferencedAssets)
1138   Если (IsValid(EditedAsset) && EditedAsset->IsAsset())
1140     Вызывает OutAssetPackages.AddUnique(EditedAsset->GetOutermost()->GetFName())
1143 Возвращает OutAssetPackages
```

<a id="sym-161967"></a>

## FAssetManagerEditorModule::GetContentBrowserSelectedAssetPackages

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 1146 · function

```
TArray<FName> FAssetManagerEditorModule::GetContentBrowserSelectedAssetPackages(FOnContentBrowserGetSelection GetSelectionDelegate)
```

AST · строки 1146–1176

```
1148 Объявляет — TArray<FAssetData> SelectedAssets;
1149 Объявляет — TArray<FString> SelectedPaths;
1151 Если (GetSelectionDelegate.IsBound())
1153   Объявляет — TArray<FString> SelectedVirtualPaths;
1154   Вызывает GetSelectionDelegate.Execute(SelectedAssets, SelectedVirtualPaths)
1156   Перебор — for (const FString& VirtualPath : SelectedVirtualPaths)
1158     Объявляет — FString InvariantPath;
1159     Если (IContentBrowserDataModule::Get().GetSubsystem()->TryConvertVirtualPath(VirtualPath, InvariantPath) == EContentBrowserPathType::Internal)
1161       Вызывает SelectedPaths.Add(InvariantPath)
1166 Вызывает GetAssetDataInPaths(SelectedPaths, SelectedAssets)
1168 Объявляет — TSet<FName> PackageNames;
1169 Вызывает PackageNames.Reserve(SelectedAssets.Num())
1170 Перебор — for (const FAssetData& AssetData : SelectedAssets)
1172   Вызывает PackageNames.Add(AssetData.PackageName)
1175 Возвращает PackageNames.Array()
```

<a id="sym-161968"></a>

## FAssetManagerEditorModule::UpdateReferenceViewerTabHashAndLabel

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 1178 · function

```
void FAssetManagerEditorModule::UpdateReferenceViewerTabHashAndLabel(const TArray<FAssetIdentifier> & InPreviousSelection,const TArray<FAssetIdentifier> & InCurrentSelection)
```

AST · строки 1178–1203

```
1180 Объявляет — uint32 HashToChange = GetHashFromAssetsSelection(InPreviousSelection);
1182 Объявляет — FName TabLabel;
1183 Объявляет — uint32 NewHash = GetHashFromAssetsSelection(InCurrentSelection, &TabLabel);
1185 Если (!AssetsHashToTabID.Contains(HashToChange))
1187   Завершает вызов без значения
1190 Объявляет — FName TabId;
1191 Вызывает AssetsHashToTabID.RemoveAndCopyValue(HashToChange, TabId)
1192 Вызывает AssetsHashToTabID.Emplace(NewHash, TabId)
1194 Если (const TWeakPtr<SDockTab>* TabWeak = ReferenceViewerTabs.Find(TabId))
1196   Если (const TSharedPtr<SDockTab> Tab = TabWeak->Pin())
1198     Вызывает Tab->SetLabel(FText::FromName(TabLabel))
1202 Завершает вызов без значения
```

<a id="sym-161969"></a>

## FAssetManagerEditorModule::GetHashFromAssetsSelection

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 1205 · function

```
uint32 FAssetManagerEditorModule::GetHashFromAssetsSelection(const TArray<FAssetIdentifier> & InAssetIdentifiers,FName * OutLabel)
```

AST · строки 1205–1282

```
1207 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FAssetManagerEditorModule::GetHashFromAssetsSelection)
1209 Объявляет — uint32 SelectionHash = 0;
1210 Объявляет — FString TabLabel;
1212 Если (InAssetIdentifiers.Num() > 0)
1214   Объявляет — TArray<FName> PackageNames;
1215   Перебор — for (const FAssetIdentifier& AssetIdentifier : InAssetIdentifiers)
1217     Вызывает PackageNames.Add(AssetIdentifier.PackageName)
1220   Объявляет — TMap<FName, FAssetData> PackageToAssetDataMap;
1221   Вызывает UE::AssetRegistry::GetAssetForPackages(PackageNames, PackageToAssetDataMap)
1223   Если (!PackageToAssetDataMap.IsEmpty())
1225     Записывает в TabLabel значение PackageToAssetDataMap[PackageNames[0]].AssetName.ToString()
1228   Объявляет — bool bNoAsset = false;
1232   Если (!PackageToAssetDataMap.Contains(PackageNames[0]))
1234     Записывает в bNoAsset значение true
1235     Если (TabLabel.IsEmpty())
1237       Записывает в TabLabel значение PackageNames[0].ToString()
1239       Если (!InAssetIdentifiers[0].ValueName.IsNone())
1241         Обновляет TabLabel операцией += с TEXT(":") + InAssetIdentifiers[0].ValueName.ToString()
1247   Если (InAssetIdentifiers.Num() > 1)
1249     Обновляет TabLabel операцией += с TEXT(" and ") + FString::FromInt(InAssetIdentifiers.Num() - 1) + TEXT(" others")
1256   Вызывает PackageNames.Sort([](const FName& NameA, const FName& NameB) { return NameA.FastLess(NameB); })
1261   Перебор — for (const FName PackageName : PackageNames)
1265     Если (bNoAsset)
1267       Обновляет SelectionHash операцией ^= с GetTypeHash(TabLabel)
1269     Иначе
1271       Обновляет SelectionHash операцией ^= с GetTypeHash(PackageName)
1276 Если (OutLabel)
1278   Записывает в *OutLabel значение FName(TabLabel)
1281 Возвращает SelectionHash
```

<a id="sym-161970"></a>

## FAssetManagerEditorModule::GetHashFromAssetsSelection::__anon96142c910c02

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 1257 · function

```
FAssetManagerEditorModule::GetHashFromAssetsSelection::__anon96142c910c02(const FName& NameA, const FName& NameB)
```

Лямбда AST · строки 1257–1259

```
1256 Захват лямбды — []
1258 Возвращает NameA.FastLess(NameB)
```

<a id="sym-161971"></a>

## FAssetManagerEditorModule::OnReferenceViewerSelectionChanged

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 1284 · function

```
void FAssetManagerEditorModule::OnReferenceViewerSelectionChanged(const TArray<FAssetIdentifier> & InPreviousSelection,const TArray<FAssetIdentifier> & InNewSelection)
```

Передаёт управление UpdateReferenceViewerTabHashAndLabel с аргументами InPreviousSelection, InNewSelection. Сам вызов записан как отдельная инструкция.

AST · строки 1284–1287

```
1286 Вызывает UpdateReferenceViewerTabHashAndLabel(InPreviousSelection, InNewSelection)
```

<a id="sym-161972"></a>

## FAssetManagerEditorModule::CreateAssetContextMenu

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 1289 · function

```
void FAssetManagerEditorModule::CreateAssetContextMenu(FToolMenuSection & InSection)
```

AST · строки 1289–1317

```
1291 Вызывает InSection.AddMenuEntry( FAssetManagerEditorCommands::Get().ViewReferences, TAttribute<FText>(), // Use command Label TAttribute<FText>(), // Use command tooltip FSlateIcon(FAppStyle::GetAppStyleSetName(), "ContentBrowser.ReferenceViewer") )
1297 Вызывает InSection.AddMenuEntry( FAssetManagerEditorCommands::Get().ViewSizeMap, TAttribute<FText>(), // Use command Label TAttribute<FText>(), // Use command tooltip FSlateIcon(FAppStyle::GetAppStyleSetName(), "ContentBrowser.SizeMap") )
1303 Вызывает InSection.AddMenuEntry( FAssetManagerEditorCommands::Get().ViewAssetAudit, TAttribute<FText>(), // Use command Label TAttribute<FText>(), // Use command tooltip FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Audit") )
1309 Вызывает InSection.AddMenuEntry( FAssetManagerEditorCommands::Get().ViewShaderCookStatistics, TAttribute<FText>(), // Use command Label TAttribute<FText>(), // Use command tooltip FSlateIcon(FAppStyle::GetAppStyleSetName(), "MainFrame.CookContent") )
1316 Вызывает AssetSourceControlContextMenu.MakeContextMenu(InSection)
```

<a id="sym-161973"></a>

## FAssetManagerEditorModule::OnExtendContentBrowserCommands

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 1319 · function

```
void FAssetManagerEditorModule::OnExtendContentBrowserCommands(TSharedRef<FUICommandList> CommandList,FOnContentBrowserGetSelection GetSelectionDelegate)
```

AST · строки 1319–1350

```
1322 Вызывает CommandList->MapAction(FAssetManagerEditorCommands::Get().ViewReferences, FExecuteAction::CreateLambda([this, GetSelectionDelegate] { OpenReferenceViewerUI(GetContentBrowserSelectedAssetPackages(GetSelectionDelegate)); }) )
1329 Вызывает CommandList->MapAction(FAssetManagerEditorCommands::Get().ViewSizeMap, FExecuteAction::CreateLambda([this, GetSelectionDelegate] { OpenSizeMapUI(GetContentBrowserSelectedAssetPackages(GetSelectionDelegate)); }) )
1337 Вызывает CommandList->MapAction(FAssetManagerEditorCommands::Get().ViewShaderCookStatistics, FExecuteAction::CreateLambda([this, GetSelectionDelegate] { OpenShaderCookStatistics(GetContentBrowserSelectedAssetPackages(GetSelectionDelegate)); }) )
1344 Вызывает CommandList->MapAction(FAssetManagerEditorCommands::Get().ViewAssetAudit, FExecuteAction::CreateLambda([this, GetSelectionDelegate] { OpenAssetAuditUI(GetContentBrowserSelectedAssetPackages(GetSelectionDelegate)); }) )
```

<a id="sym-161974"></a>

## FAssetManagerEditorModule::OnExtendContentBrowserCommands::__anon96142c910d02

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 1324 · function

```
FAssetManagerEditorModule::OnExtendContentBrowserCommands::__anon96142c910d02
```

Лямбда AST · строки 1324–1326

```
1323 Захват лямбды — [this, GetSelectionDelegate]
1325 Вызывает OpenReferenceViewerUI(GetContentBrowserSelectedAssetPackages(GetSelectionDelegate))
```

<a id="sym-161975"></a>

## FAssetManagerEditorModule::OnExtendContentBrowserCommands::__anon96142c910e02

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 1331 · function

```
FAssetManagerEditorModule::OnExtendContentBrowserCommands::__anon96142c910e02
```

Лямбда AST · строки 1331–1333

```
1330 Захват лямбды — [this, GetSelectionDelegate]
1332 Вызывает OpenSizeMapUI(GetContentBrowserSelectedAssetPackages(GetSelectionDelegate))
```

<a id="sym-161976"></a>

## FAssetManagerEditorModule::OnExtendContentBrowserCommands::__anon96142c910f02

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 1339 · function

```
FAssetManagerEditorModule::OnExtendContentBrowserCommands::__anon96142c910f02
```

Лямбда AST · строки 1339–1341

```
1338 Захват лямбды — [this, GetSelectionDelegate]
1340 Вызывает OpenShaderCookStatistics(GetContentBrowserSelectedAssetPackages(GetSelectionDelegate))
```

<a id="sym-161977"></a>

## FAssetManagerEditorModule::OnExtendContentBrowserCommands::__anon96142c911002

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 1346 · function

```
FAssetManagerEditorModule::OnExtendContentBrowserCommands::__anon96142c911002
```

Лямбда AST · строки 1346–1348

```
1345 Захват лямбды — [this, GetSelectionDelegate]
1347 Вызывает OpenAssetAuditUI(GetContentBrowserSelectedAssetPackages(GetSelectionDelegate))
```

<a id="sym-161978"></a>

## FAssetManagerEditorModule::OnExtendLevelEditorCommands

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 1352 · function

```
void FAssetManagerEditorModule::OnExtendLevelEditorCommands(TSharedRef<FUICommandList> CommandList)
```

AST · строки 1352–1387

```
1354 Вызывает CommandList->MapAction(FAssetManagerEditorCommands::Get().ViewReferences, FExecuteAction::CreateLambda([this] { OpenReferenceViewerUI(GetLevelEditorSelectedAssetPackages()); }), FCanExecuteAction::CreateRaw(this, &FAssetManagerEditorModule::AreLevelEditorPackagesSelected) )
1362 Вызывает CommandList->MapAction(FAssetManagerEditorCommands::Get().ViewSizeMap, FExecuteAction::CreateLambda([this] { OpenSizeMapUI(GetLevelEditorSelectedAssetPackages()); }), FCanExecuteAction::CreateRaw(this, &FAssetManagerEditorModule::AreLevelEditorPackagesSelected) )
1370 Вызывает CommandList->MapAction(FAssetManagerEditorCommands::Get().ViewShaderCookStatistics, FExecuteAction::CreateLambda([this] { OpenShaderCookStatistics(GetLevelEditorSelectedAssetPackages()); }), FCanExecuteAction::CreateRaw(this, &FAssetManagerEditorModule::AreLevelEditorPackagesSelected) )
1380 Вызывает CommandList->MapAction(FAssetManagerEditorCommands::Get().ViewAssetAudit, FExecuteAction::CreateLambda([this] { OpenAssetAuditUI(GetLevelEditorSelectedAssetPackages()); }), FCanExecuteAction::CreateRaw(this, &FAssetManagerEditorModule::AreLevelEditorPackagesSelected) )
```

<a id="sym-161979"></a>

## FAssetManagerEditorModule::OnExtendLevelEditorCommands::__anon96142c911102

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 1356 · function

```
FAssetManagerEditorModule::OnExtendLevelEditorCommands::__anon96142c911102
```

Лямбда AST · строки 1356–1358

```
1355 Захват лямбды — [this]
1357 Вызывает OpenReferenceViewerUI(GetLevelEditorSelectedAssetPackages())
```

<a id="sym-161980"></a>

## FAssetManagerEditorModule::OnExtendLevelEditorCommands::__anon96142c911202

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 1364 · function

```
FAssetManagerEditorModule::OnExtendLevelEditorCommands::__anon96142c911202
```

Лямбда AST · строки 1364–1366

```
1363 Захват лямбды — [this]
1365 Вызывает OpenSizeMapUI(GetLevelEditorSelectedAssetPackages())
```

<a id="sym-161981"></a>

## FAssetManagerEditorModule::OnExtendLevelEditorCommands::__anon96142c911302

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 1372 · function

```
FAssetManagerEditorModule::OnExtendLevelEditorCommands::__anon96142c911302
```

Лямбда AST · строки 1372–1374

```
1371 Захват лямбды — [this]
1373 Вызывает OpenShaderCookStatistics(GetLevelEditorSelectedAssetPackages())
```

<a id="sym-161982"></a>

## FAssetManagerEditorModule::OnExtendLevelEditorCommands::__anon96142c911402

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 1382 · function

```
FAssetManagerEditorModule::OnExtendLevelEditorCommands::__anon96142c911402
```

Лямбда AST · строки 1382–1384

```
1381 Захват лямбды — [this]
1383 Вызывает OpenAssetAuditUI(GetLevelEditorSelectedAssetPackages())
```

<a id="sym-161983"></a>

## FAssetManagerEditorModule::RegisterMenus

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 1389 · function

```
void FAssetManagerEditorModule::RegisterMenus()
```

AST · строки 1389–1396

```
1391 Объявляет — FToolMenuOwnerScoped OwnerScoped(this);
1393 Вызывает ExtendContentBrowserAssetSelectionMenu()
1394 Вызывает ExtendContentBrowserPathSelectionMenu()
1395 Вызывает ExtendLevelEditorActorContextMenu()
```

<a id="sym-161984"></a>

## FAssetManagerEditorModule::ExtendContentBrowserAssetSelectionMenu

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 1398 · function

```
void FAssetManagerEditorModule::ExtendContentBrowserAssetSelectionMenu()
```

AST · строки 1398–1410

```
1400 Объявляет — UToolMenu* Menu = UToolMenus::Get()->ExtendMenu("ContentBrowser.AssetContextMenu");
1401 Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection("AssetContextReferences");
1402 Объявляет — FToolMenuEntry& Entry = Section.AddDynamicEntry("AssetManagerEditorViewCommands", FNewToolMenuSectionDelegate::CreateLambda([this](FToolMenuSection& InSection) { UContentBrowserAssetContextMenuContext* Context = InSection.FindContext<UContentBrowserAssetContextMenuContext>(); if (Context && Context->SelectedAssets.Num() > 0) { CreateAssetContextMenu(InSection); } }));
```

<a id="sym-161985"></a>

## FAssetManagerEditorModule::ExtendContentBrowserAssetSelectionMenu::__anon96142c911502

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 1403 · function

```
FAssetManagerEditorModule::ExtendContentBrowserAssetSelectionMenu::__anon96142c911502(FToolMenuSection& InSection)
```

Лямбда AST · строки 1403–1409

```
1402 Захват лямбды — [this]
1404 Объявляет — UContentBrowserAssetContextMenuContext* Context = InSection.FindContext<UContentBrowserAssetContextMenuContext>();
1405 Если (Context && Context->SelectedAssets.Num() > 0)
1407   Вызывает CreateAssetContextMenu(InSection)
```

<a id="sym-161986"></a>

## FAssetManagerEditorModule::ExtendContentBrowserPathSelectionMenu

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 1412 · function

```
void FAssetManagerEditorModule::ExtendContentBrowserPathSelectionMenu()
```

AST · строки 1412–1424

```
1414 Объявляет — UToolMenu* Menu = UToolMenus::Get()->ExtendMenu("ContentBrowser.FolderContextMenu");
1415 Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection("PathContextBulkOperations");
1416 Объявляет — FToolMenuEntry& Entry = Section.AddDynamicEntry("AssetManagerEditorViewCommands", FNewToolMenuSectionDelegate::CreateLambda([this](FToolMenuSection& InSection) { UContentBrowserFolderContext* Context = InSection.FindContext<UContentBrowserFolderContext>(); if (Context && Context->NumAssetPaths > 0) { CreateAssetContextMenu(InSection); } }));
```

<a id="sym-161987"></a>

## FAssetManagerEditorModule::ExtendContentBrowserPathSelectionMenu::__anon96142c911602

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 1417 · function

```
FAssetManagerEditorModule::ExtendContentBrowserPathSelectionMenu::__anon96142c911602(FToolMenuSection& InSection)
```

Лямбда AST · строки 1417–1423

```
1416 Захват лямбды — [this]
1418 Объявляет — UContentBrowserFolderContext* Context = InSection.FindContext<UContentBrowserFolderContext>();
1419 Если (Context && Context->NumAssetPaths > 0)
1421   Вызывает CreateAssetContextMenu(InSection)
```

<a id="sym-161988"></a>

## FAssetManagerEditorModule::OnExtendAssetEditor

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 1426 · function

```
TSharedRef<FExtender> FAssetManagerEditorModule::OnExtendAssetEditor(const TSharedRef<FUICommandList> CommandList,const TArray<UObject * > ContextSensitiveObjects)
```

AST · строки 1426–1470

```
1428 Объявляет — TArray<FName> PackageNames;
1429 Объявляет — TArray<FAssetData> PackageAssets;
1430 Перебор — for (UObject* EditedAsset : ContextSensitiveObjects)
1432   Если (IsValid(EditedAsset) && EditedAsset->IsAsset())
1434     Вызывает PackageNames.AddUnique(EditedAsset->GetOutermost()->GetFName())
1435     Вызывает PackageAssets.AddUnique(FAssetData(EditedAsset))
1439 Объявляет — TSharedRef<FExtender> Extender(new FExtender());
1441 Если (PackageNames.Num() > 0)
1444   Вызывает CommandList->MapAction( FAssetManagerEditorCommands::Get().CopyAssetReferences, FExecuteAction::CreateRaw(this, &FAssetManagerEditorModule::CopyPackageReferences, PackageAssets))
1448   Вызывает CommandList->MapAction( FAssetManagerEditorCommands::Get().CopyAssetPaths, FExecuteAction::CreateRaw(this, &FAssetManagerEditorModule::CopyPackagePaths, PackageAssets))
1452   Вызывает CommandList->MapAction( FAssetManagerEditorCommands::Get().ViewReferences, FExecuteAction::CreateRaw(this, &FAssetManagerEditorModule::OpenReferenceViewerUI, PackageNames, FReferenceViewerParams()))
1456   Вызывает CommandList->MapAction( FAssetManagerEditorCommands::Get().ViewSizeMap, FExecuteAction::CreateRaw(this, &FAssetManagerEditorModule::OpenSizeMapUI, PackageNames))
1460   Вызывает CommandList->MapAction( FAssetManagerEditorCommands::Get().ViewShaderCookStatistics, FExecuteAction::CreateRaw(this, &FAssetManagerEditorModule::OpenShaderCookStatistics, PackageNames))
1464   Вызывает CommandList->MapAction( FAssetManagerEditorCommands::Get().ViewAssetAudit, FExecuteAction::CreateRaw(this, &FAssetManagerEditorModule::OpenAssetAuditUI, PackageNames))
1469 Возвращает Extender
```

<a id="sym-161989"></a>

## FAssetManagerEditorModule::ExtendAssetEditorMenu

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 1472 · function

```
void FAssetManagerEditorModule::ExtendAssetEditorMenu()
```

AST · строки 1472–1505

```
1474 Объявляет — UToolMenu* Menu = UToolMenus::Get()->ExtendMenu("MainFrame.MainMenu.Asset");
1475 Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection("AssetEditorActions");
1476 Объявляет — FToolMenuEntry& Entry = Section.AddDynamicEntry("AssetManagerEditorViewCommands", FNewToolMenuSectionDelegate::CreateLambda([this](FToolMenuSection& InSection) { UAssetEditorToolkitMenuContext* MenuContext = InSection.FindContext<UAssetEditorToolkitMenuContext>(); if (MenuContext && MenuContext->Toolkit.IsValid() && MenuContext->Toolkit.Pin()->IsActuallyAnAsset()) { for (const UObject* EditedAsset : *MenuContext->Toolkit.Pin()->GetObjectsCurrentlyBeingEdited()) { if (IsValid(EditedAsset) && EditedAsset->IsAsset()) { InSection.AddMenuEntry( FAssetManagerEditorCommands::Get().CopyAssetReferences, TAttribute<FText>(), // Use command Label TAttribute<FText>(), // Use command tooltip FSlateIcon(FAppStyle::GetAppStyleSetName(), "GenericCommands.Copy") ); InSection.AddMenuEntry( FAssetManagerEditorCommands::Get().CopyAssetPaths, TAttribute<FText>(), // Use command Label TAttribute<FText>(), // Use command tooltip FSlateIcon(FAppStyle::GetAppStyleSetName(), "GenericCommands.Copy") ); CreateAssetContextMenu(InSection); break; } } } }));
1504 Записывает в Entry.InsertPosition значение FToolMenuInsert("FindInContentBrowser", EToolMenuInsertType::After)
```

<a id="sym-161990"></a>

## FAssetManagerEditorModule::ExtendAssetEditorMenu::__anon96142c911702

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 1477 · function

```
FAssetManagerEditorModule::ExtendAssetEditorMenu::__anon96142c911702(FToolMenuSection& InSection)
```

Лямбда AST · строки 1477–1503

```
1476 Захват лямбды — [this]
1478 Объявляет — UAssetEditorToolkitMenuContext* MenuContext = InSection.FindContext<UAssetEditorToolkitMenuContext>();
1479 Если (MenuContext && MenuContext->Toolkit.IsValid() && MenuContext->Toolkit.Pin()->IsActuallyAnAsset())
1481   Перебор — for (const UObject* EditedAsset : *MenuContext->Toolkit.Pin()->GetObjectsCurrentlyBeingEdited())
1483     Если (IsValid(EditedAsset) && EditedAsset->IsAsset())
1485       Вызывает InSection.AddMenuEntry( FAssetManagerEditorCommands::Get().CopyAssetReferences, TAttribute<FText>(), // Use command Label TAttribute<FText>(), // Use command tooltip FSlateIcon(FAppStyle::GetAppStyleSetName(), "GenericCommands.Copy") )
1491       Вызывает InSection.AddMenuEntry( FAssetManagerEditorCommands::Get().CopyAssetPaths, TAttribute<FText>(), // Use command Label TAttribute<FText>(), // Use command tooltip FSlateIcon(FAppStyle::GetAppStyleSetName(), "GenericCommands.Copy") )
1498       Вызывает CreateAssetContextMenu(InSection)
1499       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-161991"></a>

## FAssetManagerEditorModule::ExtendLevelEditorActorContextMenu

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 1507 · function

```
void FAssetManagerEditorModule::ExtendLevelEditorActorContextMenu()
```

AST · строки 1507–1513

```
1509 Объявляет — UToolMenu* Menu = UToolMenus::Get()->ExtendMenu("LevelEditor.ActorContextMenu.AssetToolsSubMenu");
1511 Объявляет — FToolMenuSection& Section = Menu->AddSection("AssetManagerEditorViewCommands", TAttribute<FText>(), FToolMenuInsert(NAME_None, EToolMenuInsertType::First));
1512 Вызывает CreateAssetContextMenu(Section)
```

<a id="sym-161992"></a>

## FAssetManagerEditorModule::OnReloadComplete

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 1515 · function

```
void FAssetManagerEditorModule::OnReloadComplete(EReloadCompleteReason Reason)
```

AST · строки 1515–1520

```
1518 Вызывает check(UAssetManager::IsInitialized())
1519 Вызывает UAssetManager::Get().InvalidatePrimaryAssetDirectory()
```

<a id="sym-161993"></a>

## FAssetManagerEditorModule::OnMarkPackageDirty

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 1522 · function

```
void FAssetManagerEditorModule::OnMarkPackageDirty(UPackage * Pkg,bool bWasDirty)
```

AST · строки 1522–1538

```
1524 Если (!UAssetManager::IsInitialized())
1527   Завершает вызов без значения
1529 Объявляет — UAssetManager& AssetManager = UAssetManager::Get();
1532 Объявляет — FPrimaryAssetId AssetId = AssetManager.GetPrimaryAssetIdForPackage(Pkg->GetFName());
1534 Если (AssetId.IsValid())
1536   Вызывает AssetManager.InvalidatePrimaryAssetDirectory()
```

<a id="sym-161994"></a>

## FAssetManagerEditorModule::OnEditAssetIdentifiers

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 1540 · function

```
void FAssetManagerEditorModule::OnEditAssetIdentifiers(TArray<FAssetIdentifier> AssetIdentifiers)
```

AST · строки 1540–1609

```
1542 Объявляет — UAssetManager& AssetManager = UAssetManager::Get();
1545 Объявляет — TArray<FAssetData> AssetsToLoad;
1546 Перебор — for (FAssetIdentifier AssetIdentifier : AssetIdentifiers)
1548   Объявляет — TArray<FAssetData> AssetDataArray;
1549   Если (AssetIdentifier.IsPackage())
1552     Вызывает AssetRegistry->GetAssetsByPackageName(AssetIdentifier.PackageName, AssetDataArray)
1554   Иначе
1557     Объявляет — FPrimaryAssetId AssetId = AssetIdentifier.GetPrimaryAssetId();
1558     Если (AssetId.IsValid())
1561       Объявляет — FSoftObjectPath AssetPath = AssetManager.GetPrimaryAssetPath(AssetId);
1562       Объявляет — FAssetData AssetData;
1563       Если (AssetManager.GetAssetDataForPath(AssetPath, /*out*/ AssetData))
1565         Вызывает AssetDataArray.Add(AssetData)
1570   Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools");
1572   Перебор — for (const FAssetData& AssetData : AssetDataArray)
1574     Объявляет — TWeakPtr<IAssetTypeActions> AssetTypeActionsWeak = AssetToolsModule.Get().GetAssetTypeActionsForClass(AssetData.GetClass());
1576     Если (AssetTypeActionsWeak.IsValid())
1578       Объявляет — TArray<FAssetData> AssetArray = {AssetData};
1579       Объявляет — constexpr bool bIsPreview = false;
1583       Записывает в AssetArray значение AssetTypeActionsWeak.Pin()->GetValidAssetsForPreviewOrEdit(AssetArray, bIsPreview)
1585       Если (!AssetArray.IsEmpty())
1587         Вызывает AssetsToLoad.Append(AssetArray)
1594 Если (AssetsToLoad.Num() > 0)
1596   Объявляет — FScopedSlowTask SlowTask(0, LOCTEXT("LoadingSelectedObject", "Editing assets..."));
1597   Вызывает SlowTask.MakeDialogDelayed(.1f)
1598   Объявляет — UAssetEditorSubsystem* AssetEditorSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>();
1600   Перебор — for (const FAssetData& AssetData : AssetsToLoad)
1602     Объявляет — UObject* EditObject = AssetData.GetAsset();
1603     Если (EditObject)
1605       Вызывает AssetEditorSubsystem->OpenEditorForAsset(EditObject)
```

<a id="sym-161995"></a>

## FAssetManagerEditorModule::OnReferenceViewerTabClosed

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 1611 · function

```
void FAssetManagerEditorModule::OnReferenceViewerTabClosed(TSharedRef<SDockTab> InClosedTab)
```

AST · строки 1611–1632

```
1613 Объявляет — FName TabID = FName(InClosedTab->GetLayoutIdentifier().ToString());
1615 Объявляет — uint32 PairToRemove = INDEX_NONE;
1616 Перебор — for (const TPair<uint32, FName>& Pair : AssetsHashToTabID)
1618   Если (Pair.Value == TabID)
1620     Записывает в PairToRemove значение Pair.Key
1621     Выходит из ближайшего цикла или switch — break;
1625 Если (const TSharedPtr<SReferenceViewer>& ReferenceViewer = StaticCastSharedRef<SReferenceViewer>(InClosedTab->GetContent()))
1627   Вызывает ReferenceViewer->OnReferenceViewerSelectionChanged().RemoveAll(this)
1630 Вызывает AssetsHashToTabID.Remove(PairToRemove)
1631 Вызывает ReferenceViewerTabs.Remove(FName(InClosedTab->GetLayoutIdentifier().ToString()))
```

<a id="sym-161996"></a>

## FAssetManagerEditorModule::GetManagedPackageListForAssetData

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 1634 · function

```
bool FAssetManagerEditorModule::GetManagedPackageListForAssetData(const FAssetData & AssetData,TSet<FName> & ManagedPackageSet)
```

AST · строки 1634–1701

```
1636 Вызывает InitializeRegistrySources(true)
1638 Объявляет — TSet<FPrimaryAssetId> PrimaryAssetSet;
1639 Объявляет — bool bFoundAny = false;
1640 Объявляет — int32 ChunkId = IAssetManagerEditorModule::ExtractChunkIdFromFakeAssetData(AssetData);
1641 Если (ChunkId != INDEX_NONE)
1644   Объявляет — const FAssetManagerChunkInfo* FoundChunkInfo = CurrentRegistrySource->ChunkAssignments.Find(ChunkId);
1646   Если (!FoundChunkInfo)
1648     Возвращает false
1651   Перебор — for (const FAssetIdentifier& AssetIdentifier : FoundChunkInfo->AllAssets)
1653     Если (AssetIdentifier.PackageName != NAME_None)
1655       Записывает в bFoundAny значение true
1656       Вызывает ManagedPackageSet.Add(AssetIdentifier.PackageName)
1660 Иначе
1662   Объявляет — FPrimaryAssetId FoundPrimaryAssetId = IAssetManagerEditorModule::ExtractPrimaryAssetIdFromFakeAssetData(AssetData);
1663   Если (FoundPrimaryAssetId.IsValid())
1666     Вызывает PrimaryAssetSet.Add(FoundPrimaryAssetId)
1668   Иначе
1671     Записывает в FoundPrimaryAssetId значение UAssetManager::Get().GetPrimaryAssetIdForData(AssetData)
1673     Если (!FoundPrimaryAssetId.IsValid())
1675       Возвращает false
1678     Вызывает PrimaryAssetSet.Add(FoundPrimaryAssetId)
1682 Объявляет — TArray<FAssetIdentifier> FoundDependencies;
1684 Если (CurrentRegistrySource->HasRegistry())
1686   Перебор — for (const FPrimaryAssetId& PrimaryAssetId : PrimaryAssetSet)
1688     Вызывает CurrentRegistrySource->GetDependencies(PrimaryAssetId, FoundDependencies, UE::AssetRegistry::EDependencyCategory::Manage)
1692 Перебор — for (const FAssetIdentifier& Identifier : FoundDependencies)
1694   Если (Identifier.PackageName != NAME_None)
1696     Записывает в bFoundAny значение true
1697     Вызывает ManagedPackageSet.Add(Identifier.PackageName)
1700 Возвращает bFoundAny
```

<a id="sym-161997"></a>

## FAssetManagerEditorModule::GetStringValueForCustomColumn

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 1703 · function

```
bool FAssetManagerEditorModule::GetStringValueForCustomColumn(const FAssetData & AssetData,FName ColumnName,FString & OutValue,const FAssetManagerEditorRegistrySource * OverrideRegistrySource)
```

AST · строки 1703–1792

```
1705 Объявляет — const FAssetManagerEditorRegistrySource* RegistrySource = (OverrideRegistrySource == nullptr) ? CurrentRegistrySource : OverrideRegistrySource;
1707 Если (!RegistrySource || !RegistrySource->HasRegistry())
1709   Возвращает false
1712 Объявляет — UAssetManager& AssetManager = UAssetManager::Get();
1714 Если (ColumnName == ManagedResourceSizeName || ColumnName == ManagedDiskSizeName || ColumnName == DiskSizeName || ColumnName == TotalUsageName)
1717   Объявляет — int64 IntegerValue = 0;
1718   Если (GetIntegerValueForCustomColumn(AssetData, ColumnName, IntegerValue))
1720     Записывает в OutValue значение LexToString(IntegerValue)
1721     Возвращает true
1724 Иначе
1724   Если (ColumnName == CookRuleName)
1726     Объявляет — EPrimaryAssetCookRule CookRule;
1728     Записывает в CookRule значение AssetManager.GetPackageCookRule(AssetData.PackageName)
1730     Выбор ветви — switch (CookRule)
1732       Ветка EPrimaryAssetCookRule::AlwaysCook
1733         Записывает в OutValue значение TEXT("Always")
1734         Возвращает true
1735       Ветка EPrimaryAssetCookRule::DevelopmentAlwaysProductionUnknownCook
1736         Записывает в OutValue значение TEXT("DevelopmentAlwaysProductionUnknown")
1737         Возвращает true
1738       Ветка EPrimaryAssetCookRule::DevelopmentAlwaysProductionNeverCook
1739         Записывает в OutValue значение TEXT("DevelopmentAlwaysProductionNever")
1740         Возвращает true
1741       Ветка EPrimaryAssetCookRule::ProductionNeverCook
1742         Записывает в OutValue значение TEXT("ProductionNeverCook")
1743         Возвращает true
1744       Ветка EPrimaryAssetCookRule::NeverCook
1745         Записывает в OutValue значение TEXT("Never")
1746         Возвращает true
1749   Иначе
1749     Если (ColumnName == ChunksName)
1751       Объявляет — TArray<int32> FoundChunks;
1752       Вызывает OutValue.Reset()
1754       Если (RegistrySource->bIsEditor)
1757         Вызывает AssetManager.GetPackageChunkIds(AssetData.PackageName, RegistrySource->TargetPlatform, AssetData.GetChunkIDs(), FoundChunks)
1759       Иначе
1761         Объявляет — FAssetData PlatformData = RegistrySource->GetAssetByObjectPath(AssetData.GetSoftObjectPath());
1762         Если (PlatformData.IsValid())
1764           Записывает в FoundChunks значение PlatformData.GetChunkIDs()
1768       Вызывает FoundChunks.Sort()
1770       Перебор — for (int32 Chunk : FoundChunks)
1772         Если (!OutValue.IsEmpty())
1774           Обновляет OutValue операцией += с TEXT("+")
1776         Обновляет OutValue операцией += с LexToString(Chunk)
1778       Возвращает true
1780     Иначе
1780       Если (ColumnName == PluginName)
1782         Записывает в OutValue значение FPackageName::SplitPackageNameRoot(AssetData.PackageName, nullptr)
1783         Возвращает OutValue.Len() > 0
1785       Иначе
1788         Возвращает RegistrySource->GetAssetTagByObjectPath(AssetData.GetSoftObjectPath(), ColumnName, OutValue)
1791 Возвращает false
```

<a id="sym-161998"></a>

## FAssetManagerEditorModule::GetDisplayTextForCustomColumn

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 1794 · function

```
bool FAssetManagerEditorModule::GetDisplayTextForCustomColumn(const FAssetData & AssetData,FName ColumnName,FText & OutValue,const FAssetManagerEditorRegistrySource * OverrideRegistrySource)
```

AST · строки 1794–1865

```
1796 Объявляет — const FAssetManagerEditorRegistrySource* RegistrySource = (OverrideRegistrySource == nullptr) ? CurrentRegistrySource : OverrideRegistrySource;
1798 Если (!RegistrySource || !RegistrySource->HasRegistry())
1800   Возвращает false
1803 Объявляет — UAssetManager& AssetManager = UAssetManager::Get();
1805 Если (ColumnName == ManagedResourceSizeName || ColumnName == ManagedDiskSizeName || ColumnName == DiskSizeName || ColumnName == TotalUsageName || ColumnName == UE::AssetRegistry::Stage_ChunkSizeFName || ColumnName == UE::AssetRegistry::Stage_ChunkCompressedSizeFName)
1808   Объявляет — int64 IntegerValue = 0;
1809   Если (GetIntegerValueForCustomColumn(AssetData, ColumnName, IntegerValue))
1811     Если (ColumnName == TotalUsageName)
1813       Записывает в OutValue значение FText::AsNumber(IntegerValue)
1815     Иначе
1818       Записывает в OutValue значение FText::AsMemory(IntegerValue)
1820     Возвращает true
1823 Иначе
1823   Если (ColumnName == CookRuleName)
1825     Объявляет — EPrimaryAssetCookRule CookRule;
1827     Записывает в CookRule значение AssetManager.GetPackageCookRule(AssetData.PackageName)
1829     Выбор ветви — switch (CookRule)
1831       Ветка EPrimaryAssetCookRule::AlwaysCook
1832         Записывает в OutValue значение LOCTEXT("AlwaysCook", "Always")
1833         Возвращает true
1834       Ветка EPrimaryAssetCookRule::DevelopmentAlwaysProductionUnknownCook
1835         Записывает в OutValue значение LOCTEXT("DevelopmentAlwaysProductionUnknownCook", "DevelopmentAlwaysProductionUnknown")
1836         Возвращает true
1837       Ветка EPrimaryAssetCookRule::DevelopmentAlwaysProductionNeverCook
1838         Записывает в OutValue значение LOCTEXT("DevelopmentAlwaysProductionNeverCook", "DevelopmentAlwaysProductionNever")
1839         Возвращает true
1840       Ветка EPrimaryAssetCookRule::ProductionNeverCook
1841         Записывает в OutValue значение LOCTEXT("ProductionNeverCook", "ProductionNever")
1842         Возвращает true
1843       Ветка EPrimaryAssetCookRule::NeverCook
1844         Записывает в OutValue значение LOCTEXT("NeverCook", "Never")
1845         Возвращает true
1848   Иначе
1848     Если (ColumnName == ChunksName || ColumnName == PluginName)
1850       Объявляет — FString OutString;
1852       Если (GetStringValueForCustomColumn(AssetData, ColumnName, OutString))
1854         Записывает в OutValue значение FText::AsCultureInvariant(OutString)
1855         Возвращает true
1858     Иначе
1861       Возвращает RegistrySource->GetAssetTagByObjectPath(AssetData.GetSoftObjectPath(), ColumnName, OutValue)
1864 Возвращает false
```

<a id="sym-161999"></a>

## FAssetManagerEditorModule::GetIntegerValueForCustomColumn

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 1867 · function

```
bool FAssetManagerEditorModule::GetIntegerValueForCustomColumn(const FAssetData & AssetData,FName ColumnName,int64 & OutValue,const FAssetManagerEditorRegistrySource * OverrideRegistrySource)
```

AST · строки 1867–1976

```
1869 Объявляет — const FAssetManagerEditorRegistrySource* RegistrySource = (OverrideRegistrySource == nullptr) ? CurrentRegistrySource : OverrideRegistrySource;
1871 Если (!RegistrySource || !RegistrySource->HasRegistry())
1873   Возвращает false
1876 Объявляет — UAssetManager& AssetManager = UAssetManager::Get();
1878 Если (ColumnName == ManagedResourceSizeName || ColumnName == ManagedDiskSizeName)
1880   Объявляет — FName SizeTag = (ColumnName == ManagedResourceSizeName) ? ResourceSizeName : DiskSizeName;
1881   Объявляет — TSet<FName> AssetPackageSet;
1883   Если (!GetManagedPackageListForAssetData(AssetData, AssetPackageSet))
1886     Возвращает GetIntegerValueForCustomColumn(AssetData, SizeTag, OutValue)
1889   Объявляет — int64 TotalSize = 0;
1890   Объявляет — bool bFoundAny = false;
1892   Перебор — for (FName PackageName : AssetPackageSet)
1894     Объявляет — TArray<FAssetData> FoundData;
1895     Объявляет — FARFilter AssetFilter;
1896     Вызывает AssetFilter.PackageNames.Add(PackageName)
1897     Записывает в AssetFilter.bIncludeOnlyOnDiskAssets значение true
1899     Если (AssetRegistry->GetAssets(AssetFilter, FoundData) && FoundData.Num() > 0)
1902       Объявляет — FAssetData& ManagedAssetData = FoundData[0];
1904       Объявляет — int64 PackageSize = 0;
1905       Если (GetIntegerValueForCustomColumn(ManagedAssetData, SizeTag, PackageSize))
1907         Записывает в bFoundAny значение true
1908         Обновляет TotalSize операцией += с PackageSize
1913   Если (bFoundAny)
1915     Записывает в OutValue значение TotalSize
1916     Возвращает true
1919 Иначе
1919   Если (ColumnName == DiskSizeName)
1923     Если (RegistrySource->GetAssetTagByObjectPath(AssetData.GetSoftObjectPath(), UE::AssetRegistry::Stage_ChunkSizeFName, OutValue))
1925       Возвращает true
1929     Объявляет — TOptional<FAssetPackageData> FoundData = RegistrySource->GetAssetPackageDataCopy(AssetData.PackageName);
1931     Если (FoundData && FoundData->DiskSize >= 0)
1933       Записывает в OutValue значение FoundData->DiskSize
1934       Возвращает true
1937   Иначе
1937     Если (ColumnName == ResourceSizeName)
1940       Объявляет — UObject* Asset = AssetData.GetAsset();
1942       Если (Asset)
1944         Записывает в OutValue значение Asset->GetResourceSizeBytes(EResourceSizeMode::EstimatedTotal)
1945         Возвращает true
1948     Иначе
1948       Если (ColumnName == TotalUsageName)
1950         Объявляет — int64 TotalWeight = 0;
1952         Объявляет — TSet<FPrimaryAssetId> ReferencingPrimaryAssets;
1954         Вызывает AssetManager.GetPackageManagers(AssetData.PackageName, false, ReferencingPrimaryAssets)
1956         Перебор — for (const FPrimaryAssetId& PrimaryAssetId : ReferencingPrimaryAssets)
1958           Объявляет — FPrimaryAssetRules Rules = AssetManager.GetPrimaryAssetRules(PrimaryAssetId);
1960           Если (!Rules.IsDefault())
1962             Обновляет TotalWeight операцией += с Rules.Priority
1966         Записывает в OutValue значение TotalWeight
1967         Возвращает true
1969       Иначе
1972         Возвращает RegistrySource->GetAssetTagByObjectPath(AssetData.GetSoftObjectPath(), ColumnName, OutValue)
1975 Возвращает false
```

<a id="sym-162000"></a>

## FAssetManagerEditorModule::GetSavedAssetRegistryPath

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/Private/AssetManagerEditorModule.cpp, строка 1978 · function

```
FString FAssetManagerEditorModule::GetSavedAssetRegistryPath(ITargetPlatform * TargetPlatform)
```

AST · строки 1978–2041

```
1980 Если (!TargetPlatform)
1982   Возвращает FString()
1985 Объявляет — FString PlatformName = TargetPlatform->PlatformName();
1988 Если (!CookedSandbox)
1990   Записывает в CookedSandbox значение FSandboxPlatformFile::Create(false)
1992   Объявляет — FString OutputDirectory = FPaths::Combine(*FPaths::ProjectDir(), TEXT("Saved"), TEXT("Cooked"), TEXT("[Platform]"));
1993   Вызывает FPaths::NormalizeDirectoryName(OutputDirectory)
1995   Вызывает CookedSandbox->Initialize(&FPlatformFileManager::Get().GetPlatformFile(), *FString::Printf(TEXT("-sandbox=\"%s\""), *OutputDirectory))
1998 Если (!EditorCookedSandbox)
2000   Записывает в EditorCookedSandbox значение FSandboxPlatformFile::Create(false)
2002   Объявляет — FString OutputDirectory = FPaths::Combine(*FPaths::ProjectDir(), TEXT("Saved"), TEXT("EditorCooked"), TEXT("[Platform]"));
2003   Вызывает FPaths::NormalizeDirectoryName(OutputDirectory)
2005   Вызывает EditorCookedSandbox->Initialize(&FPlatformFileManager::Get().GetPlatformFile(), *FString::Printf(TEXT("-sandbox=\"%s\""), *OutputDirectory))
2008 Объявляет — FString CommandLinePath;
2009 Вызывает FParse::Value(FCommandLine::Get(), TEXT("AssetRegistryFile="), CommandLinePath)
2010 Вызывает CommandLinePath.ReplaceInline(TEXT("[Platform]"), *PlatformName)
2013 Объявляет — FString CookedDevelopmentAssetRegistry = FPaths::ProjectDir() / TEXT("Metadata") / GetDevelopmentAssetRegistryFilename();
2015 Объявляет — FString DevCookedPath = CookedSandbox->ConvertToAbsolutePathForExternalAppForWrite(*CookedDevelopmentAssetRegistry).Replace(TEXT("[Platform]"), *PlatformName);
2016 Объявляет — FString DevEditorCookedPath = EditorCookedSandbox->ConvertToAbsolutePathForExternalAppForWrite(*CookedDevelopmentAssetRegistry).Replace(TEXT("[Platform]"), *PlatformName);
2017 Объявляет — FString DevSharedCookedPath = FPaths::Combine(*FPaths::ProjectSavedDir(), TEXT("SharedIterativeBuild"), PlatformName, TEXT("Metadata"), GetDevelopmentAssetRegistryFilename());
2020 Если (!CommandLinePath.IsEmpty() && IFileManager::Get().FileExists(*CommandLinePath))
2022   Возвращает CommandLinePath
2025 Если (IFileManager::Get().FileExists(*DevCookedPath))
2027   Возвращает DevCookedPath
2030 Если (IFileManager::Get().FileExists(*DevEditorCookedPath))
2032   Возвращает DevEditorCookedPath
2035 Если (IFileManager::Get().FileExists(*DevSharedCookedPath))
2037   Возвращает DevSharedCookedPath
2040 Возвращает FString()
```

